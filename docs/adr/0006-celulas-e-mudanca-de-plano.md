# ADR 0006: células e mudança de plano

Data: 13/12/2026. Estado: aceita.

## Decisão

1. A nuvem é organizada em **células**: nós de aplicação com Postgres e Redis
   próprios. Uma célula que cai afeta só os seus tenants.
2. | Plano           | Onde o tenant mora                                       |
   | --------------- | -------------------------------------------------------- |
   | Mandacaru Nuvem | Célula compartilhada, com RLS por tenant                 |
   | Nó gerenciado   | Célula de um tenant só, operada por nós                  |
   | Nó soberano     | Mesmo modelo, numa máquina do cliente, fora do diretório |
3. Um **diretório** (`mandacaru-directory`) guarda só tenant, célula, estado (ativo,
   migrando, congelado) e versão do apontamento. O app o consulta no login e de
   novo quando recebe "tenant mudou de célula".
4. **Mudar de plano** (`mandacaru-relocation`) é uma operação só: copiar o log e
   reconstruir projeções, acompanhar até alcançar, congelar escritas e transferir
   a posse, trocar o apontamento, manter a origem somente leitura e apagá-la.
5. Regras de esquema: `tenant_id` em todo dado, toda chave e todo índice único;
   ids UUIDv7, nunca sequências; numeração fiscal como estado de agregado.
   Nenhuma consulta, job ou projeção cruza tenants dentro de uma célula.
6. Contador e redes espalhados por células recebem, pela federação, os fluxos
   delegados e consolidam numa projeção própria.

## Consequências

- Tenant grande vai para uma célula própria sem mudar código.
- Implantação gradual célula por célula; métricas e cobrança somadas fora delas.
- O diretório aumenta o custo fixo da nuvem.
