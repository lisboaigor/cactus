# ADR 0004: extensões WASM e marketplace

Data: 13/12/2026. Estado: aceita.

Os pacotes WIT ficam hoje em `public/wit/`
([ADR 0010](0010-topologia-de-diretorios.md)).

## Decisão

1. Extensões de terceiros são componentes WebAssembly no Component Model,
   executados pelo wasmtime em `mandacaru-extensions`. Rust não tem ABI estável, e
   bibliotecas nativas de terceiros seriam frágeis e inseguras.
2. O contrato é WIT versionado em `wit/`: `mandacaru:host` e `mandacaru:events`. O host
   suporta duas versões maiores ao mesmo tempo.
3. Sem acesso direto a banco, arquivos, chaves ou certificado. Permissões declaradas
   no manifesto, aprovadas pelo administrador; cotas de fuel e memória por chamada.
4. Pacotes assinados pelo publicador e contra-assinados pelo marketplace. Um nó
   soberano pode aceitar outras fontes, sob a responsabilidade do dono.
5. Interface no modelo do VS Code: lógica isolada no nó, pontos de contribuição
   declarativos desenhados pelo app com o Design System, e iframe com sandbox só
   como exceção, nunca no fluxo crítico do PDV.
6. `mandacaru-extension-sdk` é o lado da extensão, sob MIT OR Apache-2.0.

## Consequências

- A maior parte das extensões não carrega código de interface próprio.
- Manter o WIT estável e revisar a segurança das extensões listadas é custo permanente.
