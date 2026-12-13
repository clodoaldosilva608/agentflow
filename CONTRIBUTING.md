# Como contribuir

Obrigado pelo interesse no AGENTFLOW. O projeto está na Fase 1 (fundação),
licenciado sob Apache-2.0. Contribuições seguem o DCO: assine seus commits
com `git commit -s`.

## Antes de começar

1. Leia o [README](README.md), a [Fase 0](docs/phase-0/README.md) e os
   [ADRs](docs/decisions/).
2. Procure uma issue existente antes de abrir outra.
3. Para mudanças grandes, abra uma issue de proposta e aguarde alinhamento —
   não invista semanas num PR que contraria a arquitetura.

## Regras do projeto

- Nada de funcionalidade fictícia: se não está implementado e testado, o
  status é parcial, experimental, planejado ou bloqueado.
- Segurança primeiro: nenhuma contribuição pode enfraquecer permissões,
  auditoria ou isolamento de plugins para "facilitar" automação.
- Nunca inclua segredos, tokens, dados pessoais ou capturas com dados reais
  em código, issues ou PRs. Vulnerabilidades seguem o [SECURITY.md](SECURITY.md).
- Toda mudança de comportamento atualiza a documentação no mesmo PR.
- Testes acompanham o código; integração com hardware declara o que foi
  simulado e o que foi testado em dispositivo real.

## Fluxo de Pull Request

1. Fork e branch a partir da principal (`feat/...`, `fix/...`, `docs/...`).
2. Commits claros e assinados com DCO (`git commit -s`).
3. PR usando o template, com testes executados e evidências.
4. Revisão de mantenedor e CI verde são obrigatórios para merge.

## Código de conduta

Participar implica aceitar o [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
