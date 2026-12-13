# PDV

Caixas, sessões de caixa e vendas de balcão online e offline. O caixa é um nó Mandacaru pequeno e dono dos seus agregados.

- Id do módulo: `pdv`
- Tipo: Contratável
- Depende de: `catalogo`, `fiscal`, `estoque`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                | Camada                                             | Depende de                                                                  |
| -------------------- | -------------------------------------------------- | --------------------------------------------------------------------------- |
| `pdv-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                             |
| `pdv-application`    | Comandos, consultas, portas, políticas             | `pdv-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration` |
| `pdv-infrastructure` | Adaptadores, projeções, migrations, provider       | `pdv-application`, `pdv-domain`, `mandacaru-db`, `mandacaru-eventstore`     |

## Agregados

| Agregado                         | Campos principais                                                                                                                                          |
| -------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Caixa (terminal) (`caixa`)       | Estabelecimento, dispositivo vinculado, série de NFC-e exclusiva, faixa de numeração local, formas de pagamento, periféricos, estado.                      |
| Sessão de caixa (`sessao_caixa`) | Caixa, operador, fundo de troco, abertura, fechamento, movimentos (sangria, suprimento), contagem, diferenças, estado.                                     |
| Venda PDV (`venda_pdv`)          | Sessão, número sequencial local, cliente, itens, descontos, pagamentos, tributos com versão da tabela, documento fiscal, origem (online, offline), estado. |

Não há lote de sincronização: quando a rede volta, o nó do caixa replica o seu log com os outros nós do tenant (`mandacaru-p2p`). A NFC-e é emitida pelo próprio nó, online na SEFAZ ou em contingência offline. Periféricos (impressora, gaveta, balança, TEF) ficam na casca Tauri.

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
