# Vendas e orçamentos

Orçamentos, pedidos de venda, vendas concluídas (do PDV ou de pedido), devoluções e comissões.

- Id do módulo: `vendas`
- Tipo: Contratável
- Depende de: `catalogo`, `fiscal`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                   | Camada                                             | Depende de                                                                     |
| ----------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------ |
| `vendas-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                |
| `vendas-application`    | Comandos, consultas, portas, políticas             | `vendas-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration` |
| `vendas-infrastructure` | Adaptadores, projeções, migrations, provider       | `vendas-application`, `vendas-domain`, `mandacaru-db`, `mandacaru-eventstore`  |

## Agregados

| Agregado                              | Campos principais                                                                                                   |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Orçamento (`orcamento`)               | Número, cliente (cadastrado ou avulso), itens, descontos, validade em dias, tributos do momento, estado.            |
| Pedido de venda [V1] (`pedido_venda`) | Cliente identificado, itens, reservas, condições de pagamento, entrega, tabela de preço, NF-e, estado.              |
| Venda (`venda`)                       | A venda concluída, vinda do PDV ou de um pedido; pagamentos, documento fiscal, CMV registrado.                      |
| Devolução (`devolucao`)               | Venda de origem, itens e quantidades, motivo, destino do item, forma de restituição, documento fiscal de devolução. |
| Comissão [V1] (`comissao`)            | Vendedor, base, percentual, competência.                                                                            |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
