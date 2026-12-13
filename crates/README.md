# Crates (núcleo Rust)

| Crate | Responsabilidade | Estado |
| --- | --- | --- |
| `shared-contracts` | Tipos de fronteira: ferramentas, permissões, tarefas, aprovações, auditoria | Fase 1 |
| `policy-engine` | Decide permitir, exigir aprovação ou negar cada ação proposta | Fase 1 |
| `tool-registry` | Somente ferramentas com manifesto válido existem para o agente | Fase 1 |
| `agent-core` | SQLite local, migrações, perfil sem conta, tarefas e auditoria | Fase 1 |
| `ai-provider` | Cliente compatível com OpenAI (BYOK) e provedor simulado | Fase 2 |
| `tool-runtime` | Execução dentro do escopo concedido, com verificação (`files.list`) | Fase 2 |
| `planner` | Objetivo → proposta → política → aprovação → execução → auditoria | Fase 2 |

Planner, memória, execução, verificação, voz, smart home e interoperabilidade
entram nas fases seguintes como crates próprios, conforme
`docs/phase-0/06-estrutura-repositorio.md`.
