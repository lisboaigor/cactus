# Clientes

Cadastro de clientes PF e PJ, consentimentos, limite de crédito e crédito na loja.

- Id do módulo: `clientes`
- Tipo: Contratável
- Depende de: `plataforma`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                     | Camada                                             | Depende de                                                                        |
| ------------------------- | -------------------------------------------------- | --------------------------------------------------------------------------------- |
| `clientes-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                   |
| `clientes-application`    | Comandos, consultas, portas, políticas             | `clientes-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration`  |
| `clientes-infrastructure` | Adaptadores, projeções, migrations, provider       | `clientes-application`, `clientes-domain`, `mandacaru-db`, `mandacaru-eventstore` |

## Agregados

| Agregado                                   | Campos principais                                                                                                                 |
| ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------- |
| Cliente (`cliente`)                        | Tipo (PF ou PJ), CPF ou CNPJ, nome, contatos, endereços, IE e regime, limite de crédito, tabela de preço, consentimentos, estado. |
| Crédito na loja [Validar] (`credito_loja`) | Saldo a favor do cliente vindo de devolução ou de pagamento a maior em cripto.                                                    |

## Portas para sistemas externos

| Porta         | Para quê                                        |
| ------------- | ----------------------------------------------- |
| `cnpj_lookup` | Consulta de dados cadastrais de CNPJ [Validar]. |

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
