# 03 — Matrizes de plataformas, protocolos e dispositivos

> Matriz de planejamento. "Planejado" não é "funcionando". Cada célula só muda
> de status com teste registrado na plataforma real.

## 1. Plataformas × capacidades e limitações

| Capacidade | Windows | macOS | Linux | Android | iOS |
| --- | --- | --- | --- | --- | --- |
| App instalável (Tauri 2) | Planejado | Planejado | Planejado | Planejado | Planejado |
| Chat, memória, tarefas | Planejado | Planejado | Planejado | Planejado | Planejado |
| Arquivos autorizados | Planejado | Planejado (sandbox/TCC) | Planejado | Limitado (SAF) | Limitado (documentos do app) |
| Abrir aplicativos | Planejado | Planejado | Planejado | Intents | URL schemes / App Intents |
| Automação de UI de outros apps | UI Automation | Accessibility (consentimento) | X11 parcial; Wayland restrito | Accessibility (política da loja) | Não disponível |
| Captura de tela | Planejado | Permissão de gravação de tela | Portais XDG (Wayland) | MediaProjection (consentimento) | ReplayKit (só no app) |
| Voz por botão | Planejado | Planejado | Planejado | Planejado | Planejado |
| Palavra de ativação contínua | Avaliar | Avaliar | Avaliar | Serviço em primeiro plano + bateria/política | Não em segundo plano |
| Execução em segundo plano | Planejado | Planejado | Planejado | WorkManager / FGS | Background Tasks limitadas |
| Smart home local | Planejado | Planejado | Planejado | Planejado | Planejado |
| Controle remoto da casa | Planejado | Planejado | Planejado | Planejado | Planejado |
| Notificações / aprovações push | Planejado | Planejado | Planejado | FCM ou equivalente | APNs |
| Assinatura e distribuição | Certificado de código | Developer ID + notarização; App Store tem regras próprias | Pacotes por distro / AppImage | Play Store / APK | App Store (revisão) |

Consequências práticas:

- **Desktop primeiro** (Fases 1–5), porque é onde o agente tem capacidade real
  de executar tarefas; mobile entra como controle, voz e aprovações (Fase 9),
  sem promessa de autonomia equivalente.
- **macOS custa mais** (conta de desenvolvedor, notarização, permissões TCC) e
  **iOS é o mais restrito**; ambos precisam de hardware Apple para build/teste.
- **Linux/Wayland** limita automação de entrada e captura; o produto deve
  detectar e declarar a limitação em vez de falhar em silêncio.

## 2. Protocolos e integrações smart home

| Integração | Papel no AGENTFLOW | Status |
| --- | --- | --- |
| Home Assistant (REST/WebSocket, OAuth ou token de longa duração) | Controlador central prioritário; entidades, serviços e eventos | Planejado — Fase 6 |
| MQTT | Dispositivos e hubs que publicam estado/comandos | Planejado — Fase 6/7 |
| Matter / Thread | Via hub/controlador compatível primeiro | Planejado — avaliar controlador próprio depois |
| Zigbee / Z-Wave | Via hub (ex.: Home Assistant + dongle), sem pilha própria inicial | Planejado via hub |
| Bluetooth / Wi-Fi | Descoberta e dispositivos específicos, caso a caso | Experimental futuro |
| APIs de fabricantes | Adaptadores oficiais, um por vez, com matriz própria | Planejado, sob demanda |
| HomeKit / Google Home / Alexa / SmartThings | Somente por mecanismos oficiais disponíveis; sem alegar compatibilidade universal | A investigar por plataforma |

Cada adaptador publica: pré-requisitos, versões testadas, categorias
suportadas, comandos com verificação de estado e limitações conhecidas.

## 3. Categorias de dispositivos (ordem de prioridade)

1. Luzes e interruptores, tomadas — baixo risco, verificação simples.
2. Sensores (presença, abertura, temperatura, umidade) — somente leitura.
3. Climatização, TVs/mídia, cortinas — risco médio.
4. Robôs aspiradores e eletrodomésticos compatíveis — caso a caso.
5. Câmeras/campainhas — privacidade reforçada, acesso auditado.
6. Fechaduras, portões e alarmes — **críticos**: confirmação específica,
   autenticação reforçada, nunca por voz ambígua ou agente externo sozinho.

## 4. Protocolos de agentes

| Protocolo | Serve para | Status |
| --- | --- | --- |
| MCP | Descobrir e chamar ferramentas de servidores externos; expor ferramentas do AGENTFLOW | Planejado — Fase 8 |
| AG-UI | Eventos padronizados entre agente e interface (streaming, estado, aprovações) | Planejado — Fase 8 |
| REST / OpenAPI | Integrações e adaptadores sob medida | Planejado |
| Webhooks | Eventos de entrada/saída com assinatura e anti-replay | Planejado |
| A2A (avaliar) | Delegação agente↔agente, papel que o AG-UI não cobre | A investigar na Fase 8 |
