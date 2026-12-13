# ADR 0008: idioma do código

Data: 13/12/2026. Estado: aceita. Amplia o item 6 da ADR 0001.

## Decisão

**Português para o negócio, inglês para a engenharia.** A pergunta que separa:
um comerciante ou contador usaria essa palavra? Se sim, português; se é
vocabulário de quem programa, inglês.

| Português                                                     | Inglês                                                               |
| ------------------------------------------------------------- | -------------------------------------------------------------------- |
| Módulos e contextos (`pdv`, `estoque`)                        | Crates técnicos e camadas (`domain`, `infrastructure`)               |
| Agregados, comandos e eventos de negócio (`AbrirCaixa`)       | Padrões (`CaixaState`, `CaixaCommand`, `CaixaEvent`, `CaixaError`)   |
| Tipos e atributos de negócio (`Dinheiro`, `valor`, `unidade`) | Operações genéricas e variantes de erro (`checked_add`, `Overflow`)  |
| Ids do negócio (`EstabelecimentoId`)                          | Ids técnicos (`TenantId`, `UserId`, `DeviceId`, `NodeId`)            |
|                                                               | Portas e adaptadores (`nfe_reader`, `password_hasher`)               |
|                                                               | Envelope (`actor`, `origin`, `on_behalf_of`)                         |
|                                                               | Configuração, comandos de console, rotas técnicas e colunas técnicas |
|                                                               | Nós e federação (`OwnershipTransferred`)                             |
|                                                               | Nomes de testes e fixtures                                           |

Continuam em português a documentação, os doc comments, os comentários, as
mensagens que chegam a pessoas e as mensagens de commit.

## Consequências

- O evento de troca de dono é `OwnershipTransferred`, no lugar do
  `PosseTransferida` da ADR 0003 e dos `DonoLiberado` e `DonoAssumido` do doc de
  regras, que ainda precisa ser ajustado.
- Nomes de sistemas externos ficam como são (`sefaz`, `nfse`, `dfe`).
