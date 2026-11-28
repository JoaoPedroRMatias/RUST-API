# Rust API

**API REST minimalista em Rust com Axum.**

Estrutura base para construção de APIs com arquitetura em camadas (controllers → services), tratamento de erros padronizado e suporte a Docker.

## Features

- Roteamento com [Axum](https://github.com/tokio-rs/axum)
- Runtime assíncrono com Tokio
- Respostas JSON com Serde
- Tratamento de erros centralizado via `AppError`
- Estado compartilhado via `AppState`
- Logging estruturado com `tracing` (respeita `RUST_LOG`)
- CORS habilitado via `tower-http`
- Graceful shutdown (Ctrl+C)
- Testes de integração em `tests/`
- Pronto para Docker (multi-stage build, usuário não-root, healthcheck)

## Quick Start

```bash
cargo run
```

API disponível em `http://localhost:3000`.

### Variáveis de ambiente

| Variável | Default | Descrição |
|----------|---------|-----------|
| `PORT` | `3000` | Porta do servidor |
| `RUST_LOG` | `info` | Nível de log (`tracing`) |

## Com Docker

```bash
docker compose up --build
```

## Requirements

- Rust 1.82+
- Cargo
- Docker (opcional)

## Tech Stack

| Camada | Tecnologia |
|--------|------------|
| Framework | Axum 0.7 |
| Runtime | Tokio 1.x |
| Serialização | Serde 1.x |
| Logging | tracing + tracing-subscriber |
| Middleware HTTP | tower-http (trace, cors) |
| Container | Docker + Compose |

## Estrutura

```
src/
├── main.rs                 # binário: bootstrap, logging, bind
├── lib.rs                  # expõe app/ e config/ para o binário e os testes
├── config/
│   ├── mod.rs
│   └── routes.rs          # definição de rotas, middlewares
└── app/
    ├── mod.rs
    ├── state.rs            # AppState compartilhado
    ├── errors.rs           # AppError → resposta HTTP
    ├── controllers/
    │   └── index/          # handlers HTTP
    └── services/
        └── index/          # lógica de negócio
tests/
└── api.rs                  # testes de integração (router completo via tower::oneshot)
```

## Endpoints

| Método | Rota | Descrição |
|--------|------|-----------|
| GET | `/` | Retorna mensagem de status |

**Resposta:**

```json
{
  "status": "success",
  "message": "Hello from Rust API!"
}
```

## Testes

```bash
cargo test
```

## Build de produção

```bash
cargo build --release
./target/release/RustAPI
```