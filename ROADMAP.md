# Roadmap

Visão de longo prazo, sem datas prometidas. Cada fase só fecha com
funcionalidade real, testes e documentação — detalhes e critérios em
[`docs/phase-0/08-backlog-criterios-aceitacao.md`](docs/phase-0/08-backlog-criterios-aceitacao.md).

- [x] **Fase 0 — Auditoria e planejamento** (aprovada em 2026-12-13, licença Apache-2.0)
- [x] **Fase 1 — Fundação**: monorepo, CI, contratos, UI base, SQLite
- [ ] **Fase 2 — Agent Core** (em andamento): provedor de IA compatível com
      OpenAI (chave no cofre do sistema), planner, ferramenta `files.list`
      somente leitura com aprovação, verificação e auditoria; memória e
      novas ferramentas na sequência
- [ ] **Fase 3 — Desktop nativo** (em andamento): `files.list`, `files.read_text`, `files.write_text` com backup e `system.info`, com escopo e risco testados
- [ ] **Fase 4 — Segurança** (em andamento): cofre do SO, auditoria, Kill Switch, revogação e anti-injection; sandbox de plugins na Fase 10
- [x] **Fase 5 — Assistente**: chat contínuo, voz por botão
      (falar/ouvir), rotinas, tarefas e notificações do sistema
- [x] **Fase 6 — Smart home local**: Home Assistant, dispositivos
      com estado real confirmado, cenas e aprovação por ação; gateway
      dedicado e cômodos na sequência
- [ ] **Fase 7 — Controle remoto** (em andamento): gateway com comandos
      assinados, pareamento, revogação, Emergency Lock e broker de saída
- [ ] **Fase 8 — Interoperabilidade**: MCP, AG-UI, Muse, OpenBot, Dots
- [ ] **Fase 9 — Mobile** Android e iOS
- [ ] **Fase 10 — Sync seletiva, SDKs e plugins**
- [ ] **Fase 11 — Homologação** completa
- [ ] **Fase 12 — Release** assinada com atualização e rollback
