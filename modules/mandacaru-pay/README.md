# Mandacaru Pay

Cobranças sem custódia em BTC (on-chain e Lightning), L-BTC, USDT (HyperLiquid por padrão, Ethereum, Liquid) e USDC (HyperLiquid, Ethereum): cotação travada, endereço novo por cobrança e confirmação na rede. DePIX não é aceito.

- Id do módulo: `mandacaru_pay`
- Tipo: Contratável
- Depende de: `financeiro`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                          | Camada                                             | Depende de                                                                                  |
| ------------------------------ | -------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `mandacaru-pay-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                             |
| `mandacaru-pay-application`    | Comandos, consultas, portas, políticas             | `mandacaru-pay-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`       |
| `mandacaru-pay-infrastructure` | Adaptadores, projeções, migrations, provider       | `mandacaru-pay-application`, `mandacaru-pay-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                                         | Campos principais                                                                                                                                                                                         |
| ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Cobrança (`cobranca`)                            | Sem custódia: o Mandacaru nunca guarda fundos. Número, origem, valor em R$, ativo e rede, valor no ativo, cotação travada, validade, endereço ou invoice, carteira de destino, política aplicada, estado. |
| Transação de rede (`transacao_rede`)             | Cobrança, txid ou payment hash, valor recebido, taxa, confirmações, rede detectada, horário.                                                                                                              |
| Política de confirmação (`politica_confirmacao`) | Ativo, rede, faixas de valor, confirmações exigidas, liberação em Detectado, tolerância de pago a menor.                                                                                                  |
| Fonte de cotação (`fonte_cotacao`)               | Provedor, par, prazo de trava, spread.                                                                                                                                                                    |

## Portas para sistemas externos

| Porta             | Para quê                                                                                        |
| ----------------- | ----------------------------------------------------------------------------------------------- |
| `quote_provider`  | Cotação do ativo em reais com horário e fonte.                                                  |
| `network_monitor` | Observação de pagamentos on-chain, Lightning, Liquid, HyperLiquid e Ethereum até a confirmação. |
| `address_source`  | Pedido de endereço ou invoice novo à carteira de destino (nunca reutilizado).                   |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
