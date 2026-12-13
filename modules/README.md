# Módulos

Um contexto delimitado por pasta, cada um em três crates: `domain` (agregados e
regras puras), `application` (casos de uso e portas) e `infrastructure`
(adaptadores, projeções, migrations).

| Grupo    | Contexto                                            | Tipo          | Depende de                      |
| -------- | --------------------------------------------------- | ------------- | ------------------------------- |
| Base     | [Plataforma](plataforma/README.md)                  | Sempre ligado | nenhum                          |
| Vender   | [PDV](pdv/README.md)                                | Contratável   | `catalogo`, `fiscal`, `estoque` |
| Vender   | [Vendas e orçamentos](vendas/README.md)             | Contratável   | `catalogo`, `fiscal`            |
| Vender   | [Clientes](clientes/README.md)                      | Contratável   | `plataforma`                    |
| Gerir    | [Catálogo de produtos](catalogo/README.md)          | Sempre ligado | `plataforma`                    |
| Gerir    | [Estoque](estoque/README.md)                        | Contratável   | `catalogo`                      |
| Gerir    | [Compras e fornecedores](compras/README.md)         | Contratável   | `estoque`                       |
| Gerir    | [Financeiro](financeiro/README.md)                  | Contratável   | `plataforma`                    |
| Cumprir  | [Fiscal](fiscal/README.md)                          | Sempre ligado | `catalogo`                      |
| Receber  | [Mandacaru Pay](mandacaru-pay/README.md)            | Contratável   | `financeiro`                    |
| Guardar  | [Carteiras e soberania](carteiras/README.md)        | Contratável   | `mandacaru_pay`                 |
| Entender | [Painel (dashboard e alertas)](painel/README.md)    | Sempre ligado | `plataforma`                    |
| Entender | [Relatórios e BI prescritivo](relatorios/README.md) | Contratável   | nenhum                          |

As dependências acima são de produto, não de crate: um módulo nunca depende do
crate de outro, e a conversa é só por eventos de integração
([`public/integration`](../public/integration)). O grafo está em
[`docs/arquitetura.md`](../docs/arquitetura.md#dependências-entre-módulos).

## Onde procurar

| O que você procura           | Onde está                                             |
| ---------------------------- | ----------------------------------------------------- |
| Regra, agregado, evento      | `<contexto>/domain/src/<agregado>.rs`                 |
| Caso de uso                  | `<contexto>/application/src/commands/` ou `queries/`  |
| O que o módulo exige de fora | `<contexto>/application/src/ports/`                   |
| Implementação de uma porta   | `<contexto>/infrastructure/src/adapters/`, mesmo nome |
| Rotas, jobs e migrations     | `<contexto>/infrastructure/src/provider.rs`           |

As convenções de arquivo estão na
[ADR 0010](../docs/adr/0010-topologia-de-diretorios.md).
