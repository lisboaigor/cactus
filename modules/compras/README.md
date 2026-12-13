# Compras e fornecedores

Fornecedores, sugestão de compra, pedidos de compra e recebimento por NF-e do fornecedor.

- Id do módulo: `compras`
- Tipo: Contratável
- Depende de: `estoque`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                    | Camada                                             | Depende de                                                                      |
| ------------------------ | -------------------------------------------------- | ------------------------------------------------------------------------------- |
| `compras-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                 |
| `compras-application`    | Comandos, consultas, portas, políticas             | `compras-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration` |
| `compras-infrastructure` | Adaptadores, projeções, migrations, provider       | `compras-application`, `compras-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                               | Campos principais                                                                                         |
| -------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| Fornecedor (`fornecedor`)              | CNPJ ou CPF, razão social, IE, UF, regime tributário (define o crédito de IBS/CBS), prazos e contatos.    |
| Sugestão de compra (`sugestao_compra`) | Produtos abaixo do mínimo, quantidade sugerida até o máximo, fornecedor preferido.                        |
| Pedido de compra (`pedido_compra`)     | Fornecedor, itens com quantidade e custo negociado, condições, previsão de entrega, aprovação, estado.    |
| Recebimento (`recebimento`)            | Chave da NF-e do fornecedor, pedido vinculado, itens conferidos, divergências, custos acessórios, estado. |

## Portas para sistemas externos

| Porta              | Para quê                                                                                          |
| ------------------ | ------------------------------------------------------------------------------------------------- |
| `dfe_distribution` | Busca de NF-e emitidas contra o CNPJ (distribuição DF-e da SEFAZ) e manifestação do destinatário. |
| `nfe_reader`       | Leitura do XML da NF-e de entrada.                                                                |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
