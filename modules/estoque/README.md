# Estoque

Depósitos, posição de estoque por produto e depósito, movimentos, transferências, inventários e reservas.

- Id do módulo: `estoque`
- Tipo: Contratável
- Depende de: `catalogo`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                    | Camada                                             | Depende de                                                                      |
| ------------------------ | -------------------------------------------------- | ------------------------------------------------------------------------------- |
| `estoque-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                 |
| `estoque-application`    | Comandos, consultas, portas, políticas             | `estoque-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration` |
| `estoque-infrastructure` | Adaptadores, projeções, migrations, provider       | `estoque-application`, `estoque-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                               | Campos principais                                                                                                   |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Depósito (`deposito`)                  | Estabelecimento, nome, tipo (loja, almoxarifado, produção, em trânsito), permite saldo negativo.                    |
| Posição de estoque (`posicao_estoque`) | Produto × depósito: saldo, reservado, disponível, custo médio, último custo, mínimo, máximo; movimentos e reservas. |
| Transferência (`transferencia`)        | Origem, destino, itens, NF-e de transferência quando entre CNPJs, estado.                                           |
| Inventário (`inventario`)              | Depósito, escopo (total, categoria, lista), contagens, divergências, estado.                                        |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
