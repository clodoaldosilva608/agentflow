# Crates (núcleo Rust)

| Crate | Responsabilidade | Estado |
| --- | --- | --- |
| `shared-contracts` | Tipos de fronteira: ferramentas, permissões, tarefas, aprovações, auditoria | Fase 1 |
| `policy-engine` | Decide permitir, exigir aprovação ou negar cada ação proposta | Fase 1 |
| `tool-registry` | Somente ferramentas com manifesto válido existem para o agente | Fase 1 |
| `agent-core` | SQLite local, migrações, perfil sem conta, tarefas e auditoria | Fase 1 |

Planner, memória, execução, verificação, voz, smart home e interoperabilidade
entram nas fases seguintes como crates próprios, conforme
`docs/phase-0/06-estrutura-repositorio.md`.
