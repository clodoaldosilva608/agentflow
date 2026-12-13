# Homologação (Fase 11)

Matriz de validação por categoria. Cada linha declara **como** foi provada:
teste automatizado, CI, servidor simulado ou ambiente real. O que depende
de hardware, conta ou certificado do mantenedor fica marcado como pendente
de ambiente — nunca como aprovado.

| Fase | O que validar | Prova | Estado |
| --- | --- | --- | --- |
| 0 | Planejamento e ADRs | docs publicados | ✅ |
| 1 | Fundação, SQLite, CI | testes + CI | ✅ |
| 2 | Planner, provedor, aprovação, verificação | testes + homologação ponta a ponta | ✅ |
| 3 | Ferramentas desktop com escopo e backup | testes | ✅ |
| 4 | Kill Switch, revogação, anti-injection | testes | ✅ |
| 5 | Chat, voz por botão, rotinas, notificações | testes + build; voz depende do SO | ✅/ambiente |
| 6 | Home Assistant, estado real confirmado | servidor simulado da API | ✅ simulado; hardware real pendente |
| 7 | Gateway assinado, anti-replay, revogação | testes criptográficos | ✅; broker real pendente |
| 8 | MCP/AG-UI/webhook | testes de protocolo | ✅ |
| 9 | Mobile Android/iOS | base documentada | ⏳ binário pendente de SDK/Xcode |
| 10 | Plugins isolados, sync seletiva | testes | ✅ |
| 11 | Validação completa | `scripts/validate.sh` + CI | ✅ |
| 12 | Release assinada, update, rollback | workflow + rascunhos | ⏳ assinatura pendente de certificado |

## Como rodar

```bash
bash scripts/validate.sh
```

Executa fmt, clippy com `-D warnings`, todos os testes Rust (incluindo a
homologação ponta a ponta), typecheck e build do frontend. A compilação do
app Tauri e os instaladores são validados pelo CI/release no GitHub.
