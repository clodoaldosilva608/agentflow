# Ambiente de desenvolvimento

Pré-requisitos testados na Fase 1:

- Rust estável (via [rustup](https://rustup.rs)), com `rustfmt` e `clippy`.
- Node.js 20+ e npm.
- Para compilar o app desktop no Linux: WebKitGTK 4.1 e dependências do
  Tauri 2 (ver `.github/workflows/ci.yml`, job `tauri`). No Windows, WebView2;
  no macOS, Xcode Command Line Tools.

## Comandos

```bash
# Núcleo Rust: formatação, lint e testes
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Frontend: instalar, verificar tipos e compilar
npm ci
npm run typecheck
npm run build:desktop

# Interface no navegador (sem núcleo Tauri)
npm run dev:desktop

# Aplicativo desktop completo (Tauri)
npm run tauri --workspace @agentflow/desktop -- dev
```

## Estrutura

- `crates/` — núcleo Rust: contratos, policy engine, registro de ferramentas
  e Agent Core com SQLite.
- `apps/desktop/` — interface React + TypeScript e casca Tauri 2.
- `packages/design-system/` — tokens visuais.
- `database/migrations/` — migrações SQLite versionadas. Nunca edite uma
  migração publicada; crie a próxima e registre em `crates/agent-core`.

## Regras

- Nenhum segredo no repositório. Chaves de provedores de IA vivem no cofre do
  sistema operacional (Fase 2), nunca em `.env` commitado.
- Funcionalidade nova entra com teste e documentação no mesmo PR.
- O que não está implementado aparece na interface como planejado, com a fase
  correspondente — nunca como botão que finge funcionar.
