# ADR 0003: nós soberanos e log assinado

Data: 13/12/2026. Estado: aceita.

## Decisão

1. **Mesmo binário, dois modos:** nuvem multitenant (Postgres com RLS, fila em
   Redis) ou nó de tenant único (Postgres ou SQLite, sem RLS, fila database).
   O modo é escolhido por configuração no boot (`mandacaru-node::mode`).
2. **Offline primeiro:** todo nó aceita comandos, grava eventos e emite
   documentos fiscais sem internet. O PDV é o menor nó.
3. **Um nó dono por agregado** (`aggregate_owners`). Comando no nó errado é
   encaminhado ou recusado. Mudar o dono é o evento auditado `PosseTransferida`.
4. **Log assinado e encadeado:** cada evento leva nó autor, sequência do nó,
   hash do anterior e assinatura Ed25519. Quem recebe verifica e recusa o que falhar.
5. **Identidade por chave:** cada nó tem uma chave Ed25519; o tenant assina, com o
   certificado ICP-Brasil do CNPJ, a lista de nós que falam por ele.
6. **Federação P2P com iroh:** replicação por cursor (`peer_cursors`), limitada
   pelas assinaturas de fluxo e delegações.
7. **Ancoragem:** de hora em hora, a raiz Merkle dos eventos novos é carimbada via
   OpenTimestamps (`anchors`). Nenhum dado de negócio sai do nó.
8. **Fases:** nó único e replicação dentro do tenant primeiro; malha entre empresas
   depois. O formato do evento assinado e o dono por agregado entram desde o primeiro commit.

## Consequências

- Saída livre entre nuvem e nó próprio: exportar o log e transferir a posse.
- Esquema do domínio portável entre Postgres e SQLite; o que é só da nuvem fica
  em migrations marcadas.
- Agregado com dono offline por muito tempo exige transferência forçada auditada.
