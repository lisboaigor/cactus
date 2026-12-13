# Carteiras e soberania

Carteiras do tenant por modelo de custódia, derivação de endereços de recebimento, movimentos de saída e permissões por carteira.

- Id do módulo: `carteiras`
- Tipo: Contratável
- Depende de: `mandacaru_pay`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                      | Camada                                             | Depende de                                                                          |
| -------------------------- | -------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `carteiras-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                     |
| `carteiras-application`    | Comandos, consultas, portas, políticas             | `carteiras-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`   |
| `carteiras-infrastructure` | Adaptadores, projeções, migrations, provider       | `carteiras-application`, `carteiras-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                                         | Campos principais                                                                                                                                                                                                                                                           |
| ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Carteira (`carteira`)                            | Nome, modelo de custódia, ativos e redes, origem (xpub ou descritor, nó Lightning, nó Liquid, provedor sem custódia), escopos, estabelecimentos, próximo índice de derivação, estado. O índice tem um único nó dono, para dois nós nunca gerarem o mesmo endereço.          |
| Endereço de recebimento (`endereco_recebimento`) | Carteira, rede, índice de derivação ou invoice, cobrança vinculada, data. Invariante de uso único: vinculado a uma cobrança, nunca volta a ser oferecido, mesmo que ela expire; pagamento em endereço já usado é registrado e sinalizado, nunca atribuído a outra cobrança. |
| Política de custódia [V2] (`politica_custodia`)  | Destino por valor, multiassinatura, limites diários de envio, aprovadores.                                                                                                                                                                                                  |
| Movimento de saída (`movimento_saida`)           | Carteira, destino, ativo, rede, valor, taxa, motivo, aprovações, txid, estado.                                                                                                                                                                                              |
| Permissão de carteira (`permissao_carteira`)     | Usuário, carteira, ação (ver saldo, receber, enviar).                                                                                                                                                                                                                       |

## Portas para sistemas externos

| Porta             | Para quê                                                              |
| ----------------- | --------------------------------------------------------------------- |
| `address_deriver` | Derivação de endereços a partir de xpub ou descritor.                 |
| `lightning_node`  | Criação de invoices e consulta ao nó Lightning.                       |
| `liquid_node`     | Endereços confidenciais e consulta ao nó Liquid.                      |
| `evm_account`     | Endereços de recebimento de USDT e USDC na HyperLiquid e no Ethereum. |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
