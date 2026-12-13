# 05 — Segurança, modelo de ameaças e permissões

## 1. Níveis de autonomia

| Nível | Nome | Comportamento |
| --- | --- | --- |
| 0 | Observação | Lê e relata; não altera nada |
| 1 | Assistido | Propõe cada ação e aguarda aprovação |
| 2 | Autonomia delimitada | Executa dentro de escopo previamente concedido (ferramenta + recurso + validade) |
| 3 | Ação crítica | Confirmação específica sempre, mesmo com escopo concedido |

São sempre nível 3, entre outras: excluir definitivamente, pagar/comprar,
enviar mensagem em nome do usuário, destrancar fechadura/portão, desativar
alarme, acessar câmera, alterar permissões e revogar acessos de terceiros.

## 2. Modelo de ameaças (resumo)

| Ameaça | Exemplo | Controle principal |
| --- | --- | --- |
| Prompt injection | Página/documento manda o agente apagar arquivos | Conteúdo externo é dado, não instrução; política decide; aprovação para impacto |
| Agente externo malicioso ou comprometido | Muse/OpenBot/Dots/plugin pede ação fora do escopo | Acesso por ferramenta, escopo, validade, auditoria; instrução externa não eleva permissão |
| Plugin malicioso | Extensão lê credenciais | Sandbox/isolamento, permissões próprias, consentimento de instalação, assinatura de pacotes |
| Servidor MCP arbitrário | Processo local com acesso total do usuário | Consentimento explícito, aviso de risco, escopo por ferramenta, logs |
| Roubo de celular/gateway | Controle remoto da casa | Sessões revogáveis, autenticação reforçada para críticos, Kill Switch, Emergency Lock |
| Replay de comando | Reenvio de "destrancar" capturado | Assinatura, nonce, expiração curta |
| Broker comprometido | Leitura de comandos remotos | Canal autenticado, minimização de metadados, proteção de ponta a ponta quando possível, auto-hospedagem |
| Vazamento de segredo no repo | Token commitado por contribuidor | Secret scanning, push protection, revisão, `.gitignore`, segredos só pelo nome em docs/issues |
| Modelo de IA alucinando sucesso | "Luz apagada" sem ter apagado | Verification Engine confere estado real antes de concluir |
| Escalada pelo próprio agente | Agente concede permissão a si mesmo | Somente o usuário concede; agente nunca aprova a própria ação crítica |
| Cadeia de suprimentos | Dependência comprometida | Lockfiles, auditoria de dependências, CI com permissões mínimas, releases assinadas |

## 3. Controles obrigatórios

- Permissões granulares por usuário, dispositivo, ferramenta, recurso,
  finalidade e validade; revogação imediata e visível.
- Cofre de credenciais do SO; criptografia em trânsito e em repouso.
- MFA quando aplicável; sessões revogáveis; dispositivos confiáveis.
- Auditoria protegida contra adulteração, consultável e exportável.
- Isolamento de plugins e sandbox de execução.
- Verificação de origem de comandos externos; limites de taxa; anti-replay.
- Kill Switch global e por módulo; Emergency Lock.
- Backup, recuperação, retenção e exclusão de dados (LGPD).
- Não contornar sandbox, UAC, permissões de acessibilidade ou controles de
  privacidade de nenhum sistema operacional.

## 4. Segurança residencial

Fechaduras, portões, alarmes, câmeras e equipamentos com risco físico exigem
autenticação reforçada, confirmação específica e log auditável. Voz ambígua ou
mensagem de outro agente nunca autoriza sozinha uma operação crítica. Modos
ausência, férias, noite e emergência são políticas explícitas, não apenas
cenas visuais.
