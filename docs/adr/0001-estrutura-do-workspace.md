# ADR 0001: estrutura do workspace

Data: 13/12/2026. Estado: aceita, ampliada pelas ADRs 0002 a 0006.
Os caminhos das pastas foram revistos pela [ADR 0010](0010-topologia-de-diretorios.md).

## Decisão

1. Workspace Cargo com `resolver = "3"` e edição 2024, versões e lints centralizados
   em `[workspace.package]`, `[workspace.dependencies]` e `[workspace.lints]`.
2. Um contexto delimitado por módulo de negócio, em `modules/<contexto>`, com três
   crates: `domain`, `application` e `infrastructure` (layout do projeto stable).
3. Crates transversais em `crates/`: `shared-kernel`, `mandacaru-tenancy`,
   `mandacaru-modules`, `mandacaru-integration`, `mandacaru-contracts`, `mandacaru-db`,
   `mandacaru-eventstore`, `mandacaru-testkit`; e, pelas ADRs 0003 e 0004,
   `mandacaru-node`, `mandacaru-p2p`, `mandacaru-anchor`, `mandacaru-extensions`,
   `mandacaru-extension-sdk`; e, pela ADR 0006, `mandacaru-directory` e `mandacaru-relocation`.
4. `app` é o composition root em Laravel Rust. O Laravel Rust é usado só para HTTP,
   validação, auth, filas, Reverb e workflows; o banco é acessado só por SeaORM 2.
5. Módulos não dependem de crates de outros módulos. Integração é por eventos de
   `mandacaru-integration` (linguagem publicada), via outbox e fila.
6. Nomes de módulos e agregados em português, na linguagem do negócio; nomes de
   crates técnicos e de camadas em inglês.
7. Frontend Next.js + Tauri 2 em `frontend/`, com `src-tauri` fora do workspace.

## Consequências

- A direção das dependências é verificada pelo compilador: um `domain` que tentar
  importar SeaORM ou Laravel não compila sem mudar o `Cargo.toml`, o que aparece na revisão.
- Muitos crates (3 por módulo): compilação incremental melhor, mais `Cargo.toml` para manter.
- A beta do Laravel Rust fica isolada em `app` e nos `provider.rs` de cada `infrastructure`.
