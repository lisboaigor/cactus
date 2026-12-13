# Financeiro

Contas financeiras, títulos a receber e a pagar, parcelas e baixas, extratos, conciliação, plano de contas, competências e metas.

- Id do módulo: `financeiro`
- Tipo: Contratável
- Depende de: `plataforma`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                       | Camada                                             | Depende de                                                                            |
| --------------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `financeiro-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                       |
| `financeiro-application`    | Comandos, consultas, portas, políticas             | `financeiro-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`    |
| `financeiro-infrastructure` | Adaptadores, projeções, migrations, provider       | `financeiro-application`, `financeiro-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                                | Campos principais                                                                                                                    |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Conta financeira (`conta_financeira`)   | Tipo (banco, caixa físico, cofre, carteira cripto, adquirente, PSP), estabelecimento, moeda ou ativo, saldo inicial, conta contábil. |
| Título a receber (`titulo_receber`)     | Origem, cliente, valor original, parcelas (com baixas), categoria, centro de custo, competência, estado.                             |
| Título a pagar (`titulo_pagar`)         | Origem, fornecedor, valor original, parcelas (com baixas), categoria, centro de custo, competência, natureza, estado.                |
| Extrato importado (`extrato_importado`) | Conta, linhas (data, valor, descrição, id), origem (OFX, CNAB, Open Finance, nó ou explorador).                                      |
| Conciliação (`conciliacao`)             | Linha de extrato ou transação de rede ↔ baixas, regra usada, quem confirmou.                                                         |
| Plano de contas (`plano_contas`)        | Árvore de categorias com grupo da DRE.                                                                                               |
| Centro de custo (`centro_custo`)        | Nome, estabelecimento, ativo; rateio por percentual.                                                                                 |
| Competência (`competencia`)             | Mês, estado (Aberta, Fechada), quem fechou.                                                                                          |
| Meta do mês (`meta_mes`)                | Faturamento, lucro, custos fixos item a item, ponto de equilíbrio.                                                                   |

## Portas para sistemas externos

| Porta                | Para quê                                                  |
| -------------------- | --------------------------------------------------------- |
| `statement_importer` | Leitura de extratos OFX e CNAB e coleta via Open Finance. |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
