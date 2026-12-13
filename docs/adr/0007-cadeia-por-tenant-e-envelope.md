# ADR 0007: cadeia por tenant e envelope do evento

Data: 13/12/2026. Estado: proposta, implementada em `mandacaru-eventstore`.

## Contexto

A ADR 0003 pede um log encadeado por nó. Numa célula, o mesmo nó grava para
muitos tenants: uma cadeia só intercalaria todos. O log de um tenant, sozinho,
teria lacunas na sequência (que a verificação recusa), e ler a cabeça da cadeia
cruzaria tenants (que a RLS nega e a ADR 0006 proíbe).

## Decisão

1. Há uma cadeia por par **(tenant, nó)**. `node_seq` e `prev_hash` contam
   dentro dela, e a verificação recusa evento de outro tenant.
2. O envelope ganha o que o doc de regras exige e faltava: `on_behalf_of`
   (delegação ou elevação), `origin` (online, pdv-offline, import, job) e o
   ator `Device`. Os três entram no hash.
3. As horas são gravadas em microssegundos (`BIGINT`), para o hash conferir
   igual no Postgres e no SQLite.
4. Na nuvem, `events` só tem políticas de leitura e inserção: a aplicação não
   altera nem apaga eventos.

## Consequências

- Exportar ou replicar um tenant leva cadeias completas.
- As gravações de um tenant num nó são serializadas.
- Delegação com recorte de fluxos (contador que só recebe o fiscal) terá de
  enviar, dos eventos omitidos, só sequência, hashes e assinatura.
- Apagar a origem depois de uma mudança de célula precisa do usuário dono das
  tabelas.

## Em aberto

O doc de regras de negócio pede SHA-256 no hash do evento; o código usa BLAKE3.
Trocar é barato enquanto não houver log em produção.
