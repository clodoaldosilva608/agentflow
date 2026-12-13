# Versionamento e releases

O AGENTFLOW usa [versionamento semântico](https://semver.org/lang/pt-BR/):
`MAJOR.MINOR.PATCH`. Enquanto estiver em `0.x`, funcionalidades novas sobem o
MINOR e correções sobem o PATCH; quebras de contrato são registradas no
changelog mesmo em `0.x`.

## Onde a versão vive (sempre juntas)

- `Cargo.toml` (workspace) e `apps/desktop/src-tauri/Cargo.toml`
- `package.json` da raiz, `apps/desktop/package.json` e
  `packages/design-system/package.json`
- `apps/desktop/src-tauri/tauri.conf.json`
- `CHANGELOG.md` (seção da versão, com data)

## Como publicar uma release

1. Atualize a versão nos arquivos acima e feche a seção no `CHANGELOG.md`.
2. Abra PR `release: vX.Y.Z`, aguarde o CI verde e faça merge na `main`.
3. Crie a tag `vX.Y.Z` apontando para o merge. O workflow
   `.github/workflows/release.yml` compila instaladores para Windows, macOS
   (universal) e Linux e cria a release como **rascunho**.
4. Revise os artefatos do rascunho, complete as notas e publique.

## Assinatura

Builds ainda não são assinadas (Windows/macOS podem alertar na primeira
abertura). Assinatura, notarização e atualização automática com rollback são
critérios da Fase 12 do plano e serão registradas aqui quando existirem —
até lá, nenhuma release deve ser anunciada como assinada.
