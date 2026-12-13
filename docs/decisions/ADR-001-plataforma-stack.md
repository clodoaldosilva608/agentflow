# ADR-001 — Plataforma e stack

Status: aceito em 2026-12-13 (aprovação da Fase 0)

## Contexto

O AGENTFLOW precisa ser instalável em Windows, macOS, Linux, Android e iOS,
com núcleo seguro de execução local e interface rica, sem manter cinco
aplicativos independentes.

## Decisão

Tauri 2 como casca multiplataforma, Rust para Agent Core e runtime, React +
TypeScript para interface, Kotlin e Swift para recursos nativos móveis,
SQLite como armazenamento local primário. Serviços remotos ficam atrás de
contratos próprios; nenhum SaaS específico é dependência obrigatória.

## Consequências

- Um núcleo e uma interface compartilhados, com adaptadores nativos por SO.
- O suporte mobile do Tauri 2 é mais novo que o desktop: cada plugin precisa
  ser validado por plataforma antes de ser prometido.
- WebView varia por sistema operacional; testes visuais por plataforma são
  obrigatórios.
- Builds Apple exigem hardware e conta de desenvolvedor; isso entra no
  planejamento de release, não como surpresa.
