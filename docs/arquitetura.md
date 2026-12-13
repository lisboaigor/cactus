# Arquitetura

Monólito modular em Rust: um workspace Cargo (resolver 3), um contexto delimitado
por módulo, cada um em três crates (domínio, aplicação, infraestrutura), e um
`app` que é a casca HTTP em Laravel Rust. Persistência com SeaORM 2 e event
sourcing, um nó dono por agregado. As decisões estão nas [ADRs](adr).

## Visão geral

Cada tenant mora num nó: numa célula da nuvem ou numa máquina própria. Os nós
trocam eventos entre si, e a nuvem é só mais um deles. O diagrama mostra o
desenho pretendido; linhas tracejadas são o que ainda não foi implementado.

```mermaid
%%{init: {"theme":"base","themeVariables":{"fontFamily":"ui-sans-serif, system-ui, sans-serif","primaryColor":"#d8f3dc","primaryTextColor":"#081c15","primaryBorderColor":"#2d6a4f","secondaryColor":"#b7e4c7","tertiaryColor":"#f1faee","clusterBkg":"#f1faee","clusterBorder":"#95d5b2","titleColor":"#1b4332","edgeLabelBackground":"#f1faee","lineColor":"#40916c","actorBkg":"#d8f3dc","actorBorder":"#2d6a4f","actorTextColor":"#081c15","actorLineColor":"#95d5b2","signalColor":"#40916c","signalTextColor":"#40916c","noteBkgColor":"#fff3b0","noteTextColor":"#3d2c00","noteBorderColor":"#e09f3e","sequenceNumberColor":"#ffffff"}}}%%
flowchart TB
    subgraph loja["Loja"]
        front["App Tauri + Next.js"]
        pdv["PDV (nó pequeno)"]
        no["Nó soberano<br/>SQLite ou Postgres"]
        front -.-> no
        pdv -.-> no
    end

    subgraph nuvem["Nuvem"]
        dir["Diretório<br/>tenant → célula"]
        subgraph celula["Célula"]
            api["Nós de aplicação"]
            pg[("Postgres com RLS")]
            redis[("Redis")]
            api --> pg
            api -.-> redis
        end
        dir -.-> api
    end

    no <-. "eventos assinados (iroh)" .-> api
    no -. "raiz Merkle" .-> btc["OpenTimestamps / Bitcoin"]
```

## Camadas

Monólito modular: um contexto delimitado por módulo, cada um em três crates. As
setas são dependências e apontam para dentro. O diagrama mostra as principais; a
tabela tem a regra completa.

```mermaid
%%{init: {"theme":"base","themeVariables":{"fontFamily":"ui-sans-serif, system-ui, sans-serif","primaryColor":"#d8f3dc","primaryTextColor":"#081c15","primaryBorderColor":"#2d6a4f","secondaryColor":"#b7e4c7","tertiaryColor":"#f1faee","clusterBkg":"#f1faee","clusterBorder":"#95d5b2","titleColor":"#1b4332","edgeLabelBackground":"#f1faee","lineColor":"#40916c","actorBkg":"#d8f3dc","actorBorder":"#2d6a4f","actorTextColor":"#081c15","actorLineColor":"#95d5b2","signalColor":"#40916c","signalTextColor":"#40916c","noteBkgColor":"#fff3b0","noteTextColor":"#3d2c00","noteBorderColor":"#e09f3e","sequenceNumberColor":"#ffffff"}}}%%
flowchart TB
    app["app<br/>composition root (Laravel Rust)"]

    subgraph modulo["modules/&lt;contexto&gt;"]
        infra["infrastructure<br/>adaptadores"]
        appl["application<br/>casos de uso e portas"]
        dom["domain<br/>agregados (decider)"]
        infra --> appl --> dom
    end

    subgraph tecnicos["crates técnicos"]
        es["mandacaru-eventstore"]
        node["mandacaru-node"]
        db["mandacaru-db"]
        ten["mandacaru-tenancy"]
        es --> node
        es --> db
        db --> ten
        node --> ten
    end

    kernel["shared-kernel"]

    app --> infra
    app --> es
    infra --> es
    infra --> db
    dom --> kernel
    ten --> kernel
```

Ninguém depende de `app`; domínio não depende de nada além do `shared-kernel`.

| Crate                     | Pode depender de                                                                                                  |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `<ctx>-domain`            | `shared-kernel`                                                                                                   |
| `<ctx>-application`       | `<ctx>-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`                                     |
| `<ctx>-infrastructure`    | `<ctx>-application`, `<ctx>-domain`, `shared-kernel`, `mandacaru-tenancy`, `mandacaru-db`, `mandacaru-eventstore` |
| `mandacaru-node`          | `shared-kernel`, `mandacaru-tenancy`                                                                              |
| `mandacaru-eventstore`    | `shared-kernel`, `mandacaru-tenancy`, `mandacaru-db`, `mandacaru-node`                                            |
| `mandacaru-p2p`           | `mandacaru-node`, `mandacaru-eventstore`, `mandacaru-tenancy`, `mandacaru-integration`                            |
| `mandacaru-anchor`        | `mandacaru-eventstore`                                                                                            |
| `mandacaru-extensions`    | `mandacaru-modules`, `mandacaru-tenancy`, `mandacaru-integration`, `mandacaru-eventstore`                         |
| `mandacaru-extension-sdk` | nada do Mandacaru (só `public/wit/`)                                                                              |
| `mandacaru-directory`     | `shared-kernel`                                                                                                   |
| `mandacaru-relocation`    | `mandacaru-node`, `mandacaru-eventstore`, `mandacaru-directory`                                                   |
| `mandacaru-app`           | tudo                                                                                                              |

Um módulo nunca depende de crate de outro módulo. A comunicação entre módulos é
só por eventos de integração (`mandacaru-integration`), gravados no outbox e
entregues pela fila; entre nós, pela replicação do log.

## Caminho de um comando

Um agregado é um _decider_: `decide` e `evolve` são funções puras, e quem toca o
banco são o `load` e o `append`. Tudo o que o `append` grava vai numa transação
só.

```mermaid
%%{init: {"theme":"base","themeVariables":{"fontFamily":"ui-sans-serif, system-ui, sans-serif","primaryColor":"#d8f3dc","primaryTextColor":"#081c15","primaryBorderColor":"#2d6a4f","secondaryColor":"#b7e4c7","tertiaryColor":"#f1faee","clusterBkg":"#f1faee","clusterBorder":"#95d5b2","titleColor":"#1b4332","edgeLabelBackground":"#f1faee","lineColor":"#40916c","actorBkg":"#d8f3dc","actorBorder":"#2d6a4f","actorTextColor":"#081c15","actorLineColor":"#95d5b2","signalColor":"#40916c","signalTextColor":"#40916c","noteBkgColor":"#fff3b0","noteTextColor":"#3d2c00","noteBorderColor":"#e09f3e","sequenceNumberColor":"#ffffff"}}}%%
sequenceDiagram
    autonumber
    participant C as Cliente
    participant A as app
    participant H as Caso de uso
    participant D as Agregado
    participant S as Event store
    participant B as Banco

    C->>A: requisição
    A->>A: abre o escopo do tenant
    A->>H: comando
    H->>S: load
    S->>B: lê os eventos do agregado
    B-->>S: eventos
    S-->>H: estado (fold com evolve)
    H->>D: decide(estado, comando)
    D-->>H: novos eventos
    H->>S: append(versão esperada, eventos, outbox)
    rect rgba(127, 127, 127, 0.12)
        Note over S,B: uma transação
        S->>B: trava a ponta da cadeia
        S->>B: confere congelamento, dono e versão
        S->>S: encadeia e assina (seal)
        S->>B: grava eventos, ponta e outbox
    end
    S-->>H: nova versão
    H-->>A: resultado
    A-->>C: resposta (erro em RFC 9457)
```

O event store e as funções `load` e `append` existem; as rotas de comando dos
módulos ainda não.

## Log assinado e encadeado

Cada par (tenant, nó) tem a sua cadeia. Todo evento leva o hash do anterior e a
assinatura do nó que o gravou, então quem recebe confere a cadeia sem precisar
confiar em quem enviou.

```mermaid
%%{init: {"theme":"base","themeVariables":{"fontFamily":"ui-sans-serif, system-ui, sans-serif","primaryColor":"#d8f3dc","primaryTextColor":"#081c15","primaryBorderColor":"#2d6a4f","secondaryColor":"#b7e4c7","tertiaryColor":"#f1faee","clusterBkg":"#f1faee","clusterBorder":"#95d5b2","titleColor":"#1b4332","edgeLabelBackground":"#f1faee","lineColor":"#40916c","actorBkg":"#d8f3dc","actorBorder":"#2d6a4f","actorTextColor":"#081c15","actorLineColor":"#95d5b2","signalColor":"#40916c","signalTextColor":"#40916c","noteBkgColor":"#fff3b0","noteTextColor":"#3d2c00","noteBorderColor":"#e09f3e","sequenceNumberColor":"#ffffff"}}}%%
flowchart LR
    g["gênese<br/>(tenant, nó)"] --> e1["evento 1<br/>assinado"]
    e1 -- "hash" --> e2["evento 2<br/>assinado"]
    e2 -- "hash" --> e3["evento 3<br/>assinado"]
    e3 -. "raiz Merkle" .-> ots["âncora"]
```

Cada agregado tem um único nó dono. Um comando no nó errado é recusado, o que
evita conflito de escrita na federação
([ADR 0003](adr/0003-nos-soberanos-e-log-assinado.md)).

## Modos de implantação

|        | Nuvem multitenant                   | Nó de tenant único                             |
| ------ | ----------------------------------- | ---------------------------------------------- |
| Banco  | Postgres compartilhado com RLS      | Postgres ou SQLite, sem RLS                    |
| Fila   | Laravel Rust com Redis              | Laravel Rust com driver database (SQLite)      |
| Rede   | P2P (iroh); a nuvem é só mais um nó | P2P (iroh), direto ou por relay                |
| Fiscal | Certificado de cada tenant          | Certificado do próprio tenant, direto na SEFAZ |

A nuvem é dividida em células (nós de aplicação + Postgres + Redis próprios). O
diretório diz em qual célula cada tenant mora; mudar de plano é replay do log
([ADR 0006](adr/0006-celulas-e-mudanca-de-plano.md)).

## API e idioma

Todo 4xx e 5xx segue a RFC 9457 (`application/problem+json`); os padrões
adotados estão na [ADR 0009](adr/0009-rfcs-da-api.md). O negócio é escrito
em português e a engenharia em inglês
([ADR 0008](adr/0008-idioma-do-codigo.md)).

## Dependências entre módulos

Cada módulo declara de quais depende. São dependências de produto, não de crate:
a conversa entre módulos continua sendo só por eventos de integração.

```mermaid
%%{init: {"theme":"base","themeVariables":{"fontFamily":"ui-sans-serif, system-ui, sans-serif","primaryColor":"#d8f3dc","primaryTextColor":"#081c15","primaryBorderColor":"#2d6a4f","secondaryColor":"#b7e4c7","tertiaryColor":"#f1faee","clusterBkg":"#f1faee","clusterBorder":"#95d5b2","titleColor":"#1b4332","edgeLabelBackground":"#f1faee","lineColor":"#40916c","actorBkg":"#d8f3dc","actorBorder":"#2d6a4f","actorTextColor":"#081c15","actorLineColor":"#95d5b2","signalColor":"#40916c","signalTextColor":"#40916c","noteBkgColor":"#fff3b0","noteTextColor":"#3d2c00","noteBorderColor":"#e09f3e","sequenceNumberColor":"#ffffff"}}}%%
flowchart BT
    catalogo --> plataforma
    clientes --> plataforma
    financeiro --> plataforma
    painel --> plataforma
    estoque --> catalogo
    fiscal --> catalogo
    vendas --> catalogo
    vendas --> fiscal
    pdv --> catalogo
    pdv --> fiscal
    pdv --> estoque
    compras --> estoque
    mandacaru_pay --> financeiro
    carteiras --> mandacaru_pay
    relatorios
```

## Layout

```
mandacaru/
├── Cargo.toml                   workspace, versões e lints
├── app/                         mandacaru-app: composition root em Laravel Rust, modo escolhido no boot
├── modules/
│   ├── README.md                índice dos contextos
│   └── <contexto>/
│       ├── domain/              <contexto>-domain
│       ├── application/         <contexto>-application
│       ├── infrastructure/      <contexto>-infrastructure
│       └── README.md
├── crates/                      transversais (AGPL)
│   ├── base/
│   │   ├── shared-kernel        agregado, evento, ids (inclui NodeId), Dinheiro, CPF/CNPJ, bus, modo, portas genéricas
│   │   ├── tenancy              escopo do tenant, hierarquia, delegação assinada, assinaturas de fluxo, elevação
│   │   ├── modules              ids, origem (compilado ou WASM), manifesto, permissões, contribuições, capacidades
│   │   └── testkit              adaptadores em memória, cenários given/when/then
│   ├── storage/
│   │   ├── db                   pool por modo (Postgres com RLS ou Postgres/SQLite), SeaORM 2, migrator
│   │   ├── eventstore           log assinado e encadeado, donos, cursores, âncoras, outbox, inbox, projeções
│   │   └── anchor               raiz Merkle do log e OpenTimestamps
│   ├── federation/
│   │   ├── node                 modo, chave do nó, lista de nós assinada, dono por agregado, encaminhamento
│   │   └── p2p                  iroh, descoberta, relays, replicação por cursor, fluxos
│   ├── cloud/
│   │   ├── directory            diretório da nuvem: tenant → célula
│   │   └── relocation           mudança de plano entre células e nós (replay)
│   └── extensions/
│       └── host                 host wasmtime, permissões, cotas, registro de extensões
├── public/                      MIT OR Apache-2.0: não depende de nada de crates/ ou modules/
│   ├── contracts                DTOs da API v1, pareamento de nó local, contribuições
│   ├── integration              linguagem publicada: envelope assinado e eventos de integração
│   ├── extension-sdk            lado da extensão, wasm32-wasip2
│   └── wit/                     pacotes WIT mandacaru:host e mandacaru:events
├── frontend/                    Next.js + Tauri 2 (fora do workspace Cargo)
└── docs/adr/                    decisões de arquitetura
```

O nome de cada crate é `mandacaru-<pasta>`, menos o `shared-kernel` e o
`crates/extensions/host`, que é o `mandacaru-extensions`
([ADR 0010](adr/0010-topologia-de-diretorios.md)).

Dentro de um módulo: um arquivo por caso de uso, com o nome do doc de regras
(`commands/abrir_caixa.rs`); agregado grande vira `caixa.rs` mais a pasta
`caixa/`; o adaptador tem o mesmo nome de arquivo da porta.

## Princípios

- **DDD:** um contexto delimitado por módulo, nomes na linguagem do negócio
  (comandos no imperativo, eventos no passado), agregado como fronteira de
  consistência, com um único nó dono.
- **Ports and Adapters:** `application/ports` declara o que o caso de uso precisa;
  `infrastructure` implementa; `app` liga os dois conforme o modo.
- **Rust, não orientação a objetos:** agregado no padrão _decider_ (funções
  puras `decide` e `evolve` sobre um estado que é dado, de preferência um
  `enum`); carga e gravação por funções livres (`load`, `append`); cadeia do
  nó por funções puras (`seal`, `verify_next`). Traits só como portas e
  capacidades, sem objetos-serviço com estado nem getters e setters à toa.
- **SOLID:** um crate por responsabilidade; portas pequenas e específicas;
  casos de uso dependem de traits, nunca de SeaORM, Laravel, iroh ou wasmtime.
