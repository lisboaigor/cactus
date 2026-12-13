# ADR 0002: licença AGPL-3.0

Data: 13/12/2026. Estado: aceita.

## Contexto

O Mandacaru é software aberto e roda também em nós soberanos, na máquina do
cliente. A receita vem de operação (nuvem, nós gerenciados, fiscal garantido,
relay e backup, marketplace), não de código fechado.

## Decisão

- Servidor, módulos e app sob **AGPL-3.0-only**, sem CLA: quem oferecer o Mandacaru
  modificado como serviço publica as mudanças, e nenhum contribuidor cede direitos
  que só nós teríamos.
- SDKs, tipos e protocolo sob **MIT OR Apache-2.0**: `mandacaru-contracts`,
  `mandacaru-integration` e `mandacaru-extension-sdk`, para que clientes de API,
  implementações do protocolo e extensões possam ter qualquer licença.
- `license` fica em `[workspace.package]` e é sobrescrito no `Cargo.toml` desses crates.

## Consequências

- Sem CLA, a licença não pode ser trocada depois sem o aceite de todos os autores.
- Extensões WASM conversam com o nó só pela interface WIT; a fronteira de licença
  entre elas e o servidor precisa ser confirmada em parecer jurídico.
