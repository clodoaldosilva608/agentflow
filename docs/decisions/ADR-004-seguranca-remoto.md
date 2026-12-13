# ADR-004 — Segurança do acesso remoto

Status: aceito em 2026-12-13 (aprovação da Fase 0)

## Contexto

O controle remoto da residência e dos dispositivos é a superfície de maior
risco do produto: um comprometimento pode afetar fechaduras, alarmes e
câmeras.

## Decisão

Comandos remotos são assinados, com escopo mínimo, validade curta e nonce
anti-replay. O gateway autentica o canal de saída com credencial própria do
dispositivo, revogável. Ações críticas exigem confirmação específica e
autenticação reforçada, mesmo com sessão válida. Kill Switch e Emergency Lock
interrompem automações, agentes externos e comandos remotos imediatamente.
O broker é substituível e auto-hospedável; metadados são minimizados e o
conteúdo do comando é protegido de ponta a ponta sempre que possível.

## Consequências

- Nenhuma porta doméstica é aberta para a internet.
- Roubo de celular ou gateway tem resposta operacional: revogar e bloquear.
- Segurança remota é testada com tentativas de acesso não autorizado e
  replay antes de qualquer release que a exponha.
