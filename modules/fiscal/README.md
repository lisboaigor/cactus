# Fiscal

Perfil fiscal, séries, emissão de NF-e, NFC-e e NFS-e (inclusive em contingência), tabelas fiscais versionadas, créditos de IBS/CBS e apuração.

- Id do módulo: `fiscal`
- Tipo: Sempre ligado
- Depende de: `catalogo`

Dependência entre módulos é de contrato (eventos de integração em `mandacaru-integration`), nunca de crate.

## Crates

| Crate                   | Camada                                             | Depende de                                                                     |
| ----------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------ |
| `fiscal-domain`         | Agregados, eventos, objetos de valor, regras puras | `shared-kernel`                                                                |
| `fiscal-application`    | Comandos, consultas, portas, políticas             | `fiscal-domain`, `shared-kernel`, `mandacaru-modules`, `mandacaru-integration` |
| `fiscal-infrastructure` | Adaptadores, projeções, migrations, provider       | `fiscal-application`, `fiscal-domain`, `mandacaru-db`, `mandacaru-eventstore`  |

## Agregados

| Agregado                                           | Campos principais                                                                                                                       |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| Perfil fiscal do estabelecimento (`perfil_fiscal`) | Regime, anexo e Fator R, RBT12, UF, município, IE, IM, CRT, sublimite, certificado A1, ambiente, CSC.                                   |
| Série fiscal (`serie_fiscal`)                      | Modelo (55 NF-e, 65 NFC-e), série, estabelecimento, caixa, próximo número, faixas reservadas.                                           |
| Documento fiscal (`documento_fiscal`)              | Tipo, série e número, chave, operação de origem, itens com tributos, tpEmis, XML, protocolo, versão da tabela e da calculadora, estado. |
| Tabela fiscal (`tabela_fiscal`)                    | Vigência, NCM, NBS, CST, cClassTrib, alíquotas de referência, percentuais de transição, origem (calculadora RTC).                       |
| Crédito de IBS/CBS (`credito_ibs_cbs`)             | Documento de entrada, item, valor, regime do fornecedor, estado (a apropriar, apropriado, glosado).                                     |
| Apuração (`apuracao`)                              | Período, débitos, créditos, retido no split payment, saldo, estado.                                                                     |
| Pendência fiscal (`pendencia_fiscal`)              | Documento, motivo (rejeição, prazo de contingência, divergência de cálculo), responsável.                                               |

## Portas para sistemas externos

| Porta            | Para quê                                                                                     |
| ---------------- | -------------------------------------------------------------------------------------------- |
| `sefaz`          | Autorização, consulta, cancelamento e inutilização de NF-e e NFC-e nos webservices da SEFAZ. |
| `xml_signer`     | Assinatura XML com o certificado A1 do estabelecimento.                                      |
| `rtc_calculator` | Sincronização de tabelas e cálculo de referência da Reforma Tributária (IBS, CBS, IS).       |
| `municipal_nfse` | Emissão de NFS-e pelo padrão nacional.                                                       |

Cada nó emite com o certificado do tenant, direto na SEFAZ; a nuvem não é intermediária obrigatória. As regras fiscais são versionadas por vigência e distribuídas assinadas.

Regras de negócio, comandos e eventos: seção do módulo no doc de regras (Event Storming).
