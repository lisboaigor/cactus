# Painel (dashboard e alertas)

Indicadores do dia e alertas priorizados, lidos das projeções dos outros módulos.

- Id do módulo: `painel`
- Tipo: Sempre ligado
- Depende de: `plataforma`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                   | Camada                                             | Depende de                                                                     |
| ----------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------ |
| `painel-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                |
| `painel-application`    | Comandos, consultas, portas, políticas             | `painel-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration` |
| `painel-infrastructure` | Adaptadores, projeções, migrations, provider       | `painel-application`, `painel-domain`, `mandacaru-db`, `mandacaru-eventstore`  |

## Agregados

| Agregado                         | Campos principais                                                                                |
| -------------------------------- | ------------------------------------------------------------------------------------------------ |
| Alerta (`alerta`)                | Regra, gravidade, objeto, frase de contexto, destino (tela que resolve), estado, silenciado até. |
| Regra de alerta (`regra_alerta`) | Gatilho, gravidade padrão, perfis destinatários, peso de prioridade.                             |

## Portas para sistemas externos

| Porta      | Para quê                                      |
| ---------- | --------------------------------------------- |
| `notifier` | Entrega de alertas por push, e-mail e Reverb. |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
