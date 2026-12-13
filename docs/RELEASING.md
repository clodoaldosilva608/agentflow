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

O workflow de release já aceita os segredos de assinatura
(`APPLE_CERTIFICATE`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`,
`APPLE_PASSWORD`, `APPLE_TEAM_ID` para macOS/notarização e
`TAURI_SIGNING_PRIVATE_KEY` para artefatos de atualização). Enquanto os
certificados do mantenedor não forem cadastrados nos segredos do
repositório, as builds saem **não assinadas** (Windows/macOS podem alertar
na primeira abertura) e nenhuma release deve ser anunciada como assinada.

## Atualização e rollback

- Cada release nasce em rascunho com instaladores dos três sistemas;
  publicar é decisão do mantenedor após revisar os artefatos.
- Rollback: republicar a release anterior como "latest" e orientar a
  reinstalação; o banco local usa migrações versionadas e nunca é apagado
  por atualização.
- Atualização automática dentro do app entra com a chave pública do
  updater configurada junto da assinatura.
