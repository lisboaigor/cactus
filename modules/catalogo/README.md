# Catálogo de produtos

Produtos, variações, códigos de barras, dados fiscais do item, categorias, tabelas de preço e promoções.

- Id do módulo: `catalogo`
- Tipo: Sempre ligado
- Depende de: `plataforma`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                     | Camada                                             | Depende de                                                                        |
| ------------------------- | -------------------------------------------------- | --------------------------------------------------------------------------------- |
| `catalogo-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                   |
| `catalogo-application`    | Comandos, consultas, portas, políticas             | `catalogo-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`  |
| `catalogo-infrastructure` | Adaptadores, projeções, migrations, provider       | `catalogo-application`, `catalogo-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                         | Campos principais                                                                                                                                                   |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Produto (`produto`)              | Nome, categoria, tipo (bem, serviço, kit, insumo), origem, unidade, controla estoque; variações, ficha técnica, vínculos de fornecedor e dados fiscais versionados. |
| Categoria (`categoria`)          | Nome, pai, lucro desejado, perdas, comissão, classificação fiscal padrão sugerida.                                                                                  |
| Tabela de preço (`tabela_preco`) | Nome (varejo, atacado), estabelecimentos, vigência e preços por produto ou variação.                                                                                |
| Promoção (`promocao`)            | Produtos, preço ou percentual, início, fim e piso.                                                                                                                  |

## Portas para sistemas externos

| Porta         | Para quê                                                           |
| ------------- | ------------------------------------------------------------------ |
| `gtin_lookup` | Enriquecimento por GTIN (GS1 Brasil, Open Food Facts).             |
| `nfe_reader`  | Leitura de XML de NF-e para cadastro de produtos a partir da nota. |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
