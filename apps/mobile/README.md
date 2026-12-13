# AGENTFLOW Mobile (Fase 9)

O aplicativo móvel compartilha o núcleo Rust e a interface React do desktop
via Tauri 2 (Android/iOS), com o papel de **voz, chat, casa inteligente,
aprovações e notificações** — sem promessa de autonomia equivalente à do
desktop, respeitando o sandbox de cada sistema:

- **iOS**: sem controle de outros apps; voz/chat/casa/aprovações dentro do
  app e notificações. Build exige macOS + Xcode e conta de desenvolvedor.
- **Android**: idem; Accessibility só com consentimento explícito e
  finalidade legítima declarada, nunca para contornar proteções.

## Estado honesto

- A interface desktop já é responsiva e serve de base visual mobile.
- Os projetos nativos Android/iOS são gerados com `tauri android init` /
  `tauri ios init` no ambiente do mantenedor (exigem Android SDK/NDK e
  Xcode, indisponíveis no CI atual) — por isso ainda **não há binário
  mobile publicado**. Nada aqui finge o contrário.
- O pareamento com o gateway (Fase 7) é o caminho do celular para comandar
  a casa fora de casa: identidade Ed25519 no aparelho, escopo mínimo e
  revogação imediata.

## Próximos passos para publicar

1. `npm run tauri android init` / `tauri ios init` em `apps/desktop`.
2. Ícones e permissões mínimas (microfone, notificações).
3. CI mobile com Android SDK; iOS em runner macOS com assinatura.
