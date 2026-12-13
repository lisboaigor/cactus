# Frontend: Next.js + Tauri 2

Ainda vazio. Um único app Next.js com `output: 'export'` (sem SSR, Server Actions
nem rotas de API), empacotado pelo Tauri 2 para Windows, macOS, Linux, iOS e
Android e servido também no navegador. O app fala com um nó por HTTP e
WebSocket; na nuvem ou num nó próprio, só muda o endereço do servidor.

Estrutura prevista, no padrão do geofencer:

```
frontend/
├── src/
│   ├── domain/          regras puras de tela
│   ├── application/     casos de uso
│   ├── infrastructure/  cliente da API gerado de mandacaru-contracts, WebSocket, ponte Tauri
│   ├── extensions/      registro e renderização dos pontos de contribuição; host de iframe
│   └── features/<tela>/
└── src-tauri/           casca nativa: impressora, gaveta, balança, leitor serial, TEF, chaveiro
```

## Extensões no app

- **Contribuições declarativas:** o app recebe dados e rótulos das extensões
  (`mandacaru-contracts::v1::contributions`) e desenha com os componentes do Design
  System. Uma contribuição que estoura o prazo é omitida e o resto da tela segue.
- **Webview em iframe:** só para telas inteiras próprias, com `sandbox`, CSP
  restrita, sem acesso ao token do usuário e mensagens tipadas sob as mesmas
  permissões do manifesto. Nunca no fluxo crítico do PDV.

## Nó embarcado

`src-tauri` é um projeto Cargo separado, excluído do workspace raiz. No desktop,
uma feature opcional (`node`) embarca um nó inteiro: depende de `mandacaru-app` como
biblioteca e sobe o servidor em modo nó com SQLite, para a loja de um caixa só.
