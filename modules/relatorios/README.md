# Relatórios e BI prescritivo

Relatórios salvos, agendamentos, exportações e análises guiadas sobre as projeções dos outros módulos.

- Id do módulo: `relatorios`
- Tipo: Contratável
- Depende de: nenhum

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                       | Camada                                             | Depende de                                                                            |
| --------------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `relatorios-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                       |
| `relatorios-application`    | Comandos, consultas, portas, políticas             | `relatorios-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`    |
| `relatorios-infrastructure` | Adaptadores, projeções, migrations, provider       | `relatorios-application`, `relatorios-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                               | Campos principais                                                                                                 |
| -------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Relatório salvo (`relatorio_salvo`)    | Nome, base (vendas, estoque, financeiro, fiscal, cripto), filtros, agrupamentos, colunas, dono, compartilhamento. |
| Agendamento (`agendamento`)            | Relatório, periodicidade, destinatários internos, formato.                                                        |
| Exportação (`exportacao`)              | Relatório ou lista, formato (CSV, JSON, XLSX, PDF, XML fiscal), solicitante, filtros, arquivo, validade do link.  |
| Análise guiada [V1] (`analise_guiada`) | Pergunta, regra (ABC×XYZ, RFM, margem abaixo da meta), resposta e ação sugerida.                                  |

## Portas para sistemas externos

| Porta            | Para quê                                                   |
| ---------------- | ---------------------------------------------------------- |
| `file_generator` | Geração de CSV, XLSX e PDF.                                |
| `file_storage`   | Guarda dos arquivos exportados com link de validade curta. |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
