# 06 — Estrutura definitiva do repositório

A árvore abaixo é o destino. Ela **não** é criada de uma vez com pastas
vazias: cada diretório nasce junto com o primeiro módulo real que o ocupa,
com README próprio. Pasta vazia com `.gitkeep` não é arquitetura — é ruído
para quem chega para contribuir.

```text
agentflow/
├── README.md / README.pt-BR.md / README.en.md
├── LICENSE                     # após decisão (doc. 10)
├── CONTRIBUTING.md · CODE_OF_CONDUCT.md · SECURITY.md
├── GOVERNANCE.md · CHANGELOG.md · ROADMAP.md · SUPPORT.md
├── .github/                    # templates de issue/PR e workflows
├── apps/
│   ├── desktop/                # Windows, macOS, Linux (Tauri 2)
│   ├── mobile/                 # Android e iOS
│   └── web-console/            # somente se necessário
├── crates/
│   ├── agent-core/ · planner/ · memory/ · policy-engine/
│   ├── tool-registry/ · execution-engine/ · verification/
│   ├── local-runtime/ · voice-engine/ · notification-engine/
│   ├── device-registry/ · smart-home-core/ · agent-interop-core/
│   └── shared-contracts/
├── native/                     # windows · macos · linux · android · ios
├── gateways/home-gateway/      # agente, descoberta, ponte, canal seguro,
│                               # automações locais, saúde, instalador
├── integrations/
│   ├── smart-home/             # home-assistant, matter, mqtt, zigbee,
│   │                           # zwave, thread, bluetooth, wifi, fabricantes
│   ├── agents/                 # Muse, openbot, dots, mcp, ag-ui,
│   │                           # rest-openapi, webhooks
│   └── services/               # github, supabase, conectores próprios
├── services/                   # identidade, pareamento, acesso remoto,
│                               # sync, eventos, push, broker de integração
├── packages/                   # ui, design-system, sdk, api-client,
│                               # plugin-sdk, agent-sdk, smart-home-sdk, contracts
├── database/                   # sqlite, migrações, seed, schemas
├── supabase/                   # migrações, funções, políticas, testes
├── docs/
│   ├── phase-0/                # esta entrega
│   ├── decisions/              # ADRs
│   ├── design/                 # conceitos e design system
│   ├── architecture/ · development/ · integrations/
│   ├── tutorials/ · diagrams/ · images/
├── examples/                   # smart-home, adaptadores, MCP, plugins
├── tests/                      # unit, integration, e2e, security,
│                               # smart-home, remote-access, interoperability
├── scripts/ · tools/ · assets/
```

## Regras

- Monorepo com workspaces Rust (Cargo) e TypeScript; lockfiles versionados.
- Contratos compartilhados em `crates/shared-contracts` e
  `packages/contracts`, gerados de uma única fonte quando possível.
- Nenhum segredo no repositório: `.env` ignorado, exemplos com nomes de
  variáveis, secret scanning e push protection ativados.
- Branch principal protegida: PR com revisão e CI verde para merge.
- Versionamento semântico a partir da primeira release; changelog por versão.
