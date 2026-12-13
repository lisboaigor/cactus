<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/mandacaru-mark-light.svg">
    <img src="docs/brand/mandacaru-mark.svg" alt="Símbolo do Mandacaru" width="120">
  </picture>
</p>

<h1 align="center">Mandacaru</h1>

<p align="center"><strong>Tecnologia com raízes. Liberdade sem fronteiras.</strong></p>

O Mandacaru é uma plataforma aberta de gestão comercial e financeira para o negócio
que quer ser dono da própria operação: vender, gerir, receber e guardar valor no
mesmo lugar, sem depender de um único intermediário.

> [!WARNING]
> O projeto está no começo. Este texto descreve para onde ele vai; hoje existe
> apenas a base técnica. Veja [em que pé está](#em-que-pé-está).

## Por que existe

Quem toca uma loja costuma juntar cinco sistemas e várias planilhas que não
conversam, depender de internet para vender e deixar os próprios dados e o
próprio dinheiro nas mãos de terceiros. Trocar de fornecedor vira um projeto.

O Mandacaru parte de outra ideia: a operação é sua. Os dados saem quando você
quiser, o sistema roda na nuvem ou na sua máquina, o caixa continua vendendo sem
internet e, se o negócio receber em cripto, as chaves podem ser suas.

A promessa que guia o produto: **um comerciante sem nenhum conhecimento de cripto
opera o caixa e a gestão no primeiro dia, e quem é avançado controla carteiras,
custódia e conciliação sem sair do mesmo sistema.**

## Para quem

| Quem                     | O que precisa resolver                                |
| ------------------------ | ----------------------------------------------------- |
| Quem é dono              | Saber se o dia foi bom e onde está o dinheiro         |
| Quem opera o caixa       | Fechar a venda em segundos, com ou sem internet       |
| Quem gerencia            | Aprovar desconto, estorno e sangria sem virar gargalo |
| Quem cuida do financeiro | Fechar o mês e conciliar cada recebimento             |
| Quem cuida do estoque    | Bipar e confirmar, com o mínimo de digitação          |
| Quem administra          | Dar a cada pessoa só o acesso que ela precisa         |

## O que ele vai fazer

| Área         | Módulos                                                                                                                                                        |
| ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Vender**   | [PDV](modules/pdv/README.md) que funciona sem internet, [vendas e orçamentos](modules/vendas/README.md), [clientes](modules/clientes/README.md)                |
| **Gerir**    | [Catálogo](modules/catalogo/README.md), [estoque](modules/estoque/README.md), [compras](modules/compras/README.md), [financeiro](modules/financeiro/README.md) |
| **Cumprir**  | [Fiscal](modules/fiscal/README.md): NF-e, NFC-e e NFS-e, inclusive em contingência, já pensando na reforma tributária (IBS e CBS)                              |
| **Receber**  | [Mandacaru Pay](modules/mandacaru-pay/README.md): cobranças em Bitcoin (on-chain e Lightning), Liquid, USDT e USDC, sem custódia                               |
| **Guardar**  | [Carteiras](modules/carteiras/README.md): sempre claro quem controla cada chave                                                                                |
| **Entender** | [Painel](modules/painel/README.md) do dia com alertas e [relatórios](modules/relatorios/README.md) que sugerem o que fazer                                     |

A [plataforma](modules/plataforma/README.md) reúne empresas, lojas, usuários e
permissões. Você contrata só os módulos que usa, e terceiros podem criar
extensões que rodam isoladas.

## Onde ele vai rodar

O mesmo sistema atende quem não quer cuidar de servidor e quem quer ter tudo em
casa. Mudar de um para o outro faz parte do desenho: os dados vão junto.

```mermaid
%%{init: {"theme":"base","themeVariables":{"fontFamily":"ui-sans-serif, system-ui, sans-serif","primaryColor":"#d8f3dc","primaryTextColor":"#081c15","primaryBorderColor":"#2d6a4f","secondaryColor":"#b7e4c7","tertiaryColor":"#f1faee","clusterBkg":"#f1faee","clusterBorder":"#95d5b2","titleColor":"#1b4332","edgeLabelBackground":"#f1faee","lineColor":"#40916c","actorBkg":"#d8f3dc","actorBorder":"#2d6a4f","actorTextColor":"#081c15","actorLineColor":"#95d5b2","signalColor":"#40916c","signalTextColor":"#40916c","noteBkgColor":"#fff3b0","noteTextColor":"#3d2c00","noteBorderColor":"#e09f3e","sequenceNumberColor":"#ffffff"}}}%%
flowchart LR
    negocio(["Seu negócio"])
    negocio --> nuvem["Mandacaru na nuvem<br/>sem servidor para cuidar"]
    negocio --> proprio["Seu próprio servidor<br/>dados e chaves com você"]
    nuvem <-- "mudança com os dados" --> proprio
    nuvem <-. "troca de informações assinadas" .-> parceiros(["Contador, rede, fornecedores"])
    proprio <-.-> parceiros
```

## Como o Mandacaru deve se comportar

- **O trabalho vem primeiro.** Cada tela responde a uma tarefa do negócio:
  vender, repor, pagar, conciliar. Termo técnico só aparece a quem pedir.
- **Nunca mente sobre dinheiro.** Nada fica verde antes da confirmação real.
  Valor pedido, valor recebido, taxa e cotação aparecem separados.
- **Diz quem controla as chaves.** A sua empresa, uma carteira conectada ou um
  terceiro: o sistema nunca presume custódia.
- **Seus dados são portáveis.** Sair com eles é uma funcionalidade, não um favor.
- **Cripto é um meio de pagamento**, não o assunto da tela. O Mandacaru não é
  corretora, não faz especulação e não guarda o seu dinheiro.

## Em que pé está

| Etapa                                                    | Situação  |
| -------------------------------------------------------- | --------- |
| Base: eventos assinados, banco, isolamento entre tenants | Feito     |
| Servidor sobe na nuvem ou em máquina própria             | Feito     |
| Usuários, dispositivos e login                           | Próximo   |
| Troca de dados entre nós                                 | Depois    |
| Primeiro módulo completo: catálogo com entrada por NF-e  | Depois    |
| Caixa (PDV) vendendo sem internet                        | Depois    |
| Demais módulos e telas                                   | Planejado |

**Ainda não dá para usar o Mandacaru numa loja.** Se você quer acompanhar ou
ajudar, este é um bom momento: as decisões estão abertas e documentadas.

## Para quem desenvolve

O app usa Next.js e Tauri. No código, o negócio é escrito em português e a
engenharia em inglês.

```sh
cp .env.example .env
cargo run -p mandacaru-app        # http://127.0.0.1:8000, saúde em /up
curl http://127.0.0.1:8000/v1/node
```

- [Arquitetura, com diagramas](docs/arquitetura.md)
- [Como rodar, inclusive na nuvem](docs/operacao.md)
- [Decisões de arquitetura](docs/adr)
- [Guia de contribuição para pessoas e agentes](CLAUDE.md)

## Licença

Servidor, módulos e app: [AGPL-3.0-only](LICENSE), sem CLA. SDKs, tipos e
protocolo (`mandacaru-contracts`, `mandacaru-integration`, `mandacaru-extension-sdk`):
[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), à escolha. Ver
[ADR 0002](docs/adr/0002-licenca.md).
