# ADR 0005: pagamentos cripto sem custódia

Data: 13/12/2026. Estado: aceita (parecer jurídico sobre BCB 519 a 521 pendente).

## Decisão

1. O Mandacaru PAY recebe sem custódia: chaves e saldo são do comerciante; o Mandacaru
   nunca guarda nem converte fundos.
2. Ativos e redes aceitos: BTC (on-chain e Lightning), L-BTC (Liquid), USDT
   (HyperLiquid por padrão, Ethereum, Liquid) e USDC (HyperLiquid, Ethereum).
   DePIX não é aceito. A rede aparece sempre ao lado do ativo.
3. Endereço nunca é reutilizado: invariante de uso único no agregado
   `EnderecoRecebimento`; pagamento em endereço já usado é sinalizado, nunca
   atribuído a outra cobrança.
4. O índice de derivação da carteira tem um único nó dono, para dois nós nunca
   gerarem o mesmo endereço.
5. Nenhum pagamento aparece como concluído antes da confirmação definida pela
   política de confirmação.

## Consequências

- Sem rede, o caixa aceita só dinheiro e cartão.
- Trocar endereço, xpub ou política de custódia exige segundo fator.
