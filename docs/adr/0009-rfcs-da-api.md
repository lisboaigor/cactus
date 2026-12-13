# ADR 0009: padrões da API (RFCs)

Data: 13/12/2026. Estado: aceita.

## Decisão

Onde houver um padrão da IETF para o problema, o Mandacaru o segue em vez de
inventar um formato.

## Erros (RFC 9457)

- Todo 4xx e 5xx é `application/problem+json`, com `type`, `title`, `status` e
  `instance`. O tipo está em `mandacaru_contracts::v1::errors`.
- `type` é `about:blank` quando o status basta; aí `title` é a frase do status.
  Quando há significado a mais, é um dos valores de `problem_type`.
- Os tipos próprios são referências relativas com o caminho inteiro
  (`/problems/...`). A RFC recomenda URI absoluta, mas o projeto ainda não tem
  domínio e um nó soberano não tem endereço fixo. O cliente compara o valor como
  texto, sem resolver contra o endereço do nó.
- Extensões: `errors` (`detail` e `pointer`) e `owner`.
- `instance` é `urn:uuid:` de um UUIDv7, registrado no log nas falhas 5xx.
- `detail` só sai de erro do Mandacaru ou de validação; nunca numa falha 5xx.

## Adotados agora

| RFC         | Onde                                                         |
| ----------- | ------------------------------------------------------------ |
| 9457        | Respostas de erro                                            |
| 6901        | `pointer` dos campos recusados                               |
| 9110        | Semântica de métodos e status; 401 só com `WWW-Authenticate` |
| 9111        | `Cache-Control: no-store` nos erros                          |
| 9562        | UUIDv7 (ADR 0006) e `urn:uuid:`                              |
| 8259 e 3339 | JSON; datas e horas com fuso                                 |
| 8032        | Assinatura Ed25519 dos eventos                               |

## Adotar junto com a funcionalidade

| Padrão                   | Quando                                                       |
| ------------------------ | ------------------------------------------------------------ |
| 6750 (`Bearer`), 9700    | Identidade e acesso; a recusa sem credencial passa a ser 401 |
| 8628                     | Pareamento de dispositivo (PDV) sem teclado                  |
| 9106 (Argon2id)          | Hash de senha e PIN                                          |
| 6238 (TOTP)              | Segundo fator                                                |
| 6585 (428, 429)          | Escrita condicional e limite de requisições                  |
| 9110 (`ETag`,`If-Match`) | Edição de recurso com controle de versão (412)               |
| 8288 (`Link`)            | Paginação                                                    |
| 9745 e 8594              | Depreciação e retirada de rota (`Deprecation`, `Sunset`)     |
| 3161                     | Carimbo de tempo, se as âncoras precisarem além do OTS       |
| 9116 (`security.txt`)    | Quando a nuvem tiver endereço público                        |

`Idempotency-Key` ainda é rascunho da IETF
(`draft-ietf-httpapi-idempotency-key-header`), não RFC. O Mandacaru vai segui-lo,
sabendo que pode mudar.

## Consequências

- Sem autenticação, o nó e a nuvem recusam com 403, não mais 401.
- As mensagens de validação geradas pelo framework ainda saem em inglês.
- Quando houver domínio, trocar os tipos para URIs absolutas. Isso muda o
  identificador, então tem de ser antes do primeiro cliente externo.
