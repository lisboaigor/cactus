# Mandacaru: guia para agentes

Plataforma de gestão comercial e financeira (PDV, ERP, fiscal, financeiro,
pagamentos cripto sem custódia), em Rust. Leia este arquivo inteiro antes de
mudar qualquer coisa. O projeto é escrito em português:
responda, documente e escreva mensagens de commit em português.

## Fontes de verdade

| O quê                                         | Onde                                                            |
| --------------------------------------------- | --------------------------------------------------------------- |
| Arquitetura técnica (decisões e ajustes)      | [Claude Doc](https://claude.ai/artifact/25zXdeyKqkv95Qn8fPj8fn) |
| Regras de negócio por módulo (Event Storming) | [Claude Doc](https://claude.ai/artifact/UTCTLXfjUf3j4T2ma6fv6y) |
| Decisões já tomadas                           | [`docs/adr/`](docs/adr) (0001 a 0010)                           |
| Layout, regra de dependência, modos           | [`docs/arquitetura.md`](docs/arquitetura.md)                    |
| Cada contexto (agregados, portas)             | `modules/<contexto>/README.md`                                  |
| Índice dos contextos e suas dependências      | [`modules/README.md`](modules/README.md)                        |

Comandos no imperativo (`AbrirCaixa`), eventos no passado (`CaixaAberto`),
nomes do mesmo jeito que no doc de regras.

## Idioma do código (ADR 0008)

**Negócio em português, engenharia em inglês.**

- Português: módulos, agregados, comandos, eventos, tipos e atributos de
  negócio (`Dinheiro`, `AbrirCaixa`, `valor`, `estabelecimento`).
- Inglês: tudo o que é tecnologia, engenharia de software ou padrão de projeto:
  crates técnicos, camadas, portas e adaptadores, sufixos de padrão
  (`CaixaState`, `CaixaCommand`), variantes de erro, envelope, nós e federação,
  configuração, comandos de console, rotas e colunas técnicas, nomes de testes.
- Prosa (doc, comentários, mensagens ao usuário, commits) continua em português.

## Regras que não se negociam

1. **Sem orientação a objetos.** Não poluir o Rust com orientação a objetos.
   - Agregado é um _decider_: `impl Aggregate for Caixa` num marcador
     (`struct Caixa;`) com as funções puras `decide(&estado, &command)` e
     `evolve(estado, &evento)`. O estado é dado (de preferência um `enum` com
     uma variante por fase), nunca um objeto que se altera por dentro.
   - Carga e gravação por funções livres: `shared_kernel::load` e
     `shared_kernel::append`. Não crie "repositórios" ou "serviços" com estado.
   - Traits só como portas e capacidades (`EventStore`, `Clock`,
     `OwnershipLookup`...). Nada de getters e setters à toa, builders sem
     necessidade, hierarquias ou `dyn` para simular herança.
   - Value objects são tipos que só existem válidos (`Dinheiro`, `Cpf`, `Cnpj`):
     o campo privado protege a regra, não "encapsula".
2. **Erros com `thiserror` 2.** Nada de `Display` escrito à mão para erros.
   `anyhow`, se entrar, só na casca do `app`.
3. **Dependências apontam para dentro.** `<ctx>-domain` só depende do
   `shared-kernel`; módulo nunca depende de crate de outro módulo (integração só
   por eventos de `mandacaru-integration`). A tabela completa está em
   `docs/arquitetura.md`.
4. **Licenças.** Workspace AGPL-3.0-only. `mandacaru-contracts`,
   `mandacaru-integration` e `mandacaru-extension-sdk` são MIT OR Apache-2.0 e por
   isso **não podem depender** do `shared-kernel` nem de nada AGPL.
5. **Dinheiro nunca é float.** `Dinheiro` (decimal + moeda) para reais; cripto
   como inteiro na menor unidade e sempre com a rede.
6. **Ids são UUIDv7 gerados pela aplicação**, nunca `SERIAL`/sequência do banco;
   `tenant_id` em toda tabela e todo índice único (ADR 0006).
7. **Um nó dono por agregado**; todo evento gravado é selado na cadeia do nó
   (`mandacaru_eventstore::seal`) e verificado ao receber (`verify_chain`,
   `ensure_owner`).
8. **Cripto:** nunca reutilizar endereço de recebimento, em nenhuma rede; nunca
   mostrar pagamento como concluído antes da confirmação; sem custódia (ADR 0005).
9. **Lints:** `unsafe` proibido; `unwrap`/`expect` negados fora dos testes
   (`clippy.toml` libera nos testes). Todo item público tem doc comment.
10. **Erros da API em RFC 9457** (ADR 0009): handler devolve
    `http::errors::reject(erro)`, nunca um corpo de erro próprio. Antes de
    criar um formato ou cabeçalho, veja se há RFC para ele.
11. **Laravel Rust só na casca** (`app` e `provider.rs` de cada
    `infrastructure`): HTTP, validação, auth, filas, Reverb, workflows. Banco
    sempre por SeaORM 2, nunca pelo ORM do Laravel.

## Estado da implementação (13/12/2026)

| Crate                       | Estado                                                                                                                                                                                                                          |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `shared-kernel`             | **Implementado**: ids, `Dinheiro`, CPF/CNPJ alfanumérico, `Quantidade`, `Aggregate` + `fold`, envelope, bus, validação, paginação, erros, portas, `load`/`append`                                                               |
| `mandacaru-node`            | **Implementado**: chave Ed25519, posse (`decide`, `route`), `CellGuard`, `Roster`. Falta verificar a assinatura ICP-Brasil do roster                                                                                            |
| `mandacaru-eventstore`      | **Parcial**: cadeia por (tenant, nó), verificação, `SqlEventStore` (SeaORM; `EventStore` e `OwnershipLookup`), outbox, inbox e congelamento. Projeções, âncoras, cursores, snapshots, export e transferência de posse são stubs |
| `mandacaru-db`              | **Implementado**: `connect_node` (SQLite ou Postgres), `connect_cloud` (ganchos de tenant), `migrate_node`, `migrate_cloud` (com RLS)                                                                                           |
| `mandacaru-tenancy`         | **Parcial**: escopo do tenant (`with_tenant`, `current_tenant`); o resto é stub                                                                                                                                                 |
| `app`                       | **Parcial**: boot por modo (`bootstrap::boot`), configuração `MANDACARU_*`, escopo do tenant, `GET /v1/node`, `mandacaru:migrate`. Sem autenticação: o nó só atende loopback e a nuvem responde 403                             |
| `mandacaru-testkit`         | **Implementado**: `InMemoryEventStore`, `FixedClock`, `assert_decides`, `assert_rejects`; exemplo em `tests/decider.rs`                                                                                                         |
| Demais crates e `modules/*` | **Stubs**: só módulos com `//!` dizendo o que vai em cada arquivo                                                                                                                                                               |
| `frontend/`                 | Só README (Next.js + Tauri 2, fora do workspace)                                                                                                                                                                                |

Dependências externas como `iroh` e `wasmtime` estão declaradas em
`[workspace.dependencies]` mas nenhum crate as usa ainda. O `laravel-rust` entra
sem features; `database-sqlite` (fila do nó) resolve junto com o `sqlx` sem
conflito de `libsqlite3-sys`.

## Próximos passos (na ordem do doc de arquitetura)

1. **Plataforma: identidade e acesso** (usuário, dispositivo, token), que
   libera a nuvem e o acesso ao nó pela rede da loja. Depois, `module_enabled` e
   `Idempotency-Key`.
2. **Inbox de eventos de outro nó**: importar com `verify_chain` e
   `ensure_owner`, gravando `peer_cursors`.
3. Prova de conceito: dois nós SQLite replicando via iroh (`mandacaru-p2p`) e
   ancorando a raiz no OpenTimestamps (`mandacaru-anchor`).
4. Primeiro módulo vertical: **Catálogo** com entrada por NF-e, do comando à
   tela, nos dois modos.
5. PDV como nó: venda offline, NFC-e em contingência simulada, replicação.

Pontos em aberto: verificação ICP-Brasil do roster; o crate `opentimestamps`
publicado é antigo (0.2, 2023) e talvez seja preciso escrever o cliente; o
service provider do Laravel Rust ainda não foi testado para registrar rotas,
migrations e jobs por módulo.

## Onde fica cada coisa (ADR 0010)

- `app/`: a casca. `modules/<contexto>/`: o negócio.
- `crates/{base,storage,federation,cloud,extensions}/`: os transversais. A pasta
  dispensa o prefixo (`crates/storage/db` é o `mandacaru-db`).
- `public/`: o que é MIT OR Apache-2.0 (`contracts`, `integration`,
  `extension-sdk`, `wit/`).
- Um arquivo por caso de uso, com o nome do doc de regras
  (`application/src/commands/abrir_caixa.rs`); agregado grande vira `caixa.rs`
  mais a pasta `caixa/`; o adaptador tem o mesmo nome de arquivo da porta.

## Como escrever um agregado

Siga `crates/base/testkit/tests/decider.rs`:

```rust
pub struct Caixa;

impl Aggregate for Caixa {
    const TYPE: &'static str = "pdv.Caixa";
    type State = CaixaState; // enum: Inexistente, Ativo { .. }, Bloqueado { .. }
    type Command = CaixaCommand; // enum
    type Event = CaixaEvent; // enum, Serialize + Deserialize, DomainEvent
    type Error = CaixaError; // thiserror

    fn decide(state: &CaixaState, command: &CaixaCommand) -> Result<Vec<CaixaEvent>, CaixaError> { .. }
    fn evolve(state: CaixaState, event: &CaixaEvent) -> CaixaState { .. }
}

// No handler da aplicação:
let current = load::<Caixa>(&store, ctx.tenant, id).await?;
let events = Caixa::decide(&current.state, &command)?;
append::<Caixa>(&store, &ctx, clock.now(), id, current.version, &events, outbox).await?;
```

`DomainEvent::event_type` devolve um nome estável (`"pdv.CaixaAberto"`) que
nunca muda; mudança de formato sobe `schema_version` e ganha upcaster.

## Comandos

```sh
cargo check --workspace
cargo clippy --workspace --all-targets   # deve sair sem nenhum aviso
cargo test --workspace                   # 51 testes hoje
cp .env.example .env && cargo run -p mandacaru-app   # sobe um nó em 127.0.0.1:8000
# RLS em Postgres real (precisa de Docker ou Podman; com Podman, defina DOCKER_HOST)
cargo test -p mandacaru-eventstore --test postgres -- --ignored
cargo fmt --all
npx prettier --write "**/*.md"           # Markdown sempre formatado com Prettier
```

## Git

- Branch `master`, remoto `origin` no GitHub (repositório público). Conventional Commits em português, um commit por
  contexto (`feat(shared-kernel): ...`, `chore(pdv): ...`), dizendo na mensagem
  o que ainda é stub.
- Sem coautoria: as mensagens de commit não levam `Co-Authored-By`,
  `Claude-Session` nem qualquer outra linha de atribuição a agente. O autor é a
  identidade configurada no git deste repositório.
- Não commitar: `target/`, `.claude/settings.local.json`,
  `.impeccable/config.local.json`, `cactus-impeccable.tgz` (já no `.gitignore`).
- Não mexer em `.claude/` nem `.impeccable/`: são do Impeccable (skill de
  design usada no Design System e no front).
- Não fazer push nem commit sem pedido explícito.
- O repositório é público: nunca commitar chaves, certificados, senhas, `.env`
  nem dados pessoais.
