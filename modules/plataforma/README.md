# Plataforma

Tenants e sua hierarquia, estabelecimentos, assinatura, usuários, perfis, delegação e elevação de suporte.

- Id do módulo: `plataforma`
- Tipo: Sempre ligado
- Depende de: nenhum

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                       | Camada                                             | Depende de                                                                            |
| --------------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `plataforma-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                       |
| `plataforma-application`    | Comandos, consultas, portas, políticas             | `plataforma-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`    |
| `plataforma-infrastructure` | Adaptadores, projeções, migrations, provider       | `plataforma-application`, `plataforma-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                                 | Campos principais                                                                                                                   |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Tenant (`tenant`)                        | Tipo (empresa, grupo, escritório contábil), pai na árvore, estado (Ativo, Suspenso, Encerrado).                                     |
| Estabelecimento (`estabelecimento`)      | Tenant, CNPJ, IE, endereço, fuso, perfil fiscal, depósitos, caixas.                                                                 |
| Assinatura (`assinatura`)                | Plano, módulos ligados, trial, limites (estabelecimentos, caixas, usuários), datas, estado.                                         |
| Usuário (`usuario`)                      | Pessoa, e-mail, 2FA, dispositivos, PIN de aprovação, estado.                                                                        |
| Vínculo (`vinculo`)                      | Usuário × tenant: perfis, escopo de filiais, limites de alçada.                                                                     |
| Perfil (`perfil`)                        | Modelo (Proprietário, Administrador, Gerente, Operador, Financeiro, Estoquista) ou personalizado; conjunto de pares (módulo, ação). |
| Delegação (`delegacao`)                  | Tenant concedente, tenant ou usuário delegado, escopo (fiscal, financeiro, leitura), prazo, estado.                                 |
| Elevação de suporte (`elevacao_suporte`) | Atendente, tenant, finalidade da lista fechada, prazo, aceite do cliente.                                                           |

## Portas para sistemas externos

| Porta             | Para quê                                                               |
| ----------------- | ---------------------------------------------------------------------- |
| `notifier`        | Envio de convites, códigos de 2FA e avisos de segurança (e-mail, SMS). |
| `password_hasher` | Hash e verificação de senha e PIN de aprovação.                        |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
