# Como rodar

Precisa do Rust 1.85 ou mais novo (edição 2024).

```sh
cp .env.example .env
cargo run -p mandacaru-app        # http://127.0.0.1:8000, saúde em /up
curl http://127.0.0.1:8000/v1/node
```

O banco é migrado no boot e a chave do nó é criada na primeira subida. Faça
backup dos dois juntos: com o banco cheio e sem a chave, o nó não sobe. Sem
autenticação ainda, o nó só atende a própria máquina.

Numa célula (`MANDACARU_MODE=cloud`), provisione a chave (32 bytes, a mesma em
todas as instâncias), crie um usuário sem superusuário nem `BYPASSRLS` para a
aplicação e aplique as migrations com o usuário dono:

```sh
cargo run -p mandacaru-app -- mandacaru:migrate
```

```sql
GRANT SELECT, INSERT, UPDATE, DELETE
ON events, chain_heads, aggregate_owners, frozen_tenants, outbox, inbox
TO mandacaru_app;
```

## Verificar

```sh
cargo check --workspace
cargo clippy --workspace --all-targets
cargo test --workspace
# RLS num Postgres real (precisa de Docker ou Podman)
cargo test -p mandacaru-eventstore --test postgres -- --ignored
```
