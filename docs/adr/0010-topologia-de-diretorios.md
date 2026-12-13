# ADR 0010: topologia de diretórios

Data: 13/12/2026. Estado: aceita, revisa o layout da ADR 0001.

## Contexto

Com 15 crates lado a lado em `crates/`, não dava para distinguir pelo caminho a
fundação, a persistência, a federação e o que só existe na nuvem. A fronteira de
licença (ADR 0002) também não aparecia: os crates MIT OR Apache-2.0 ficavam
misturados com os AGPL.

## Decisão

1. `crates/` é agrupado por assunto:

   | Pasta         | Crates                                           |
   | ------------- | ------------------------------------------------ |
   | `base/`       | `shared-kernel`, `tenancy`, `modules`, `testkit` |
   | `storage/`    | `db`, `eventstore`, `anchor`                     |
   | `federation/` | `node`, `p2p`                                    |
   | `cloud/`      | `directory`, `relocation`                        |
   | `extensions/` | `host` (crate `mandacaru-extensions`)            |

2. O que é MIT OR Apache-2.0 vive em `public/`: `contracts`, `integration`,
   `extension-sdk` e os pacotes `wit/`.
3. Os nomes dos crates não mudam. Dentro de `crates/` e `public/`, a pasta
   dispensa o prefixo `mandacaru-`.
4. `modules/<contexto>/{domain,application,infrastructure}` continua como está,
   com um índice em `modules/README.md`.
5. Convenções dentro de um módulo:
   - um arquivo por caso de uso, com o nome do doc de regras
     (`application/src/commands/abrir_caixa.rs`), e o mesmo para consultas;
   - agregado grande vira `caixa.rs` mais a pasta `caixa/`
     (`command.rs`, `event.rs`, `state.rs`), só quando o tamanho pedir;
   - o adaptador tem o mesmo nome de arquivo da porta que implementa.
6. As funções `load` e `append` saem de `application/ports/repository.rs` para
   `application/load_append.rs`: não são uma porta nem um repositório.

## Consequências

- A licença de um crate aparece no caminho: nada em `public/` pode depender de
  `crates/` ou `modules/`.
- Um crate novo em `crates/<grupo>/` ou um módulo novo entra no workspace pelos
  globs; um crate novo em `public/` precisa ser listado em `members`.
- O nome da pasta deixa de ser igual ao nome do crate em `crates/` e `public/`.
