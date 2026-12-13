# Changelog

Todas as mudanças relevantes do projeto são registradas aqui, seguindo
versionamento semântico a partir da primeira release.

## Não lançado

## 0.9.9 — 2026-12-13

- **Execução visível dentro do app (mini navegador)**: aprovar "abre
  meu navegador", uma busca, um site ou mapas abre um **painel de
  execução em tela cheia dentro do próprio AGENTFLOW**, com barra
  (voltar, título/endereço, recarregar, abrir fora, fechar),
  indicador "Abrindo…/Carregado" e a página carregando de verdade na
  tela — não é mais só um link para clicar. Como buscadores bloqueiam
  incorporação em iframe, a **busca executa com resultados nativos**
  no painel (Google Search via Gemini, com fontes; reserva pública
  DuckDuckGo sem chave) e "abre meu navegador" abre a página inicial
  do mini navegador com campo de pesquisa. Mapas usam o embed oficial
  do Google Maps; site que bloqueia incorporação
  (`X-Frame-Options`/CSP) pode ficar em branco, e aí o botão
  **Abrir fora** é a reserva honesta.
  Ligação, WhatsApp e e-mail continuam abrindo o aplicativo de
  destino, com isso explicado no cartão de aprovação.
- **Botão de voz funcionando de verdade**: o app **grava o
  microfone** (globo reagindo ao nível real), e ao parar
  **transcreve a fala** com o provedor ativo (Gemini, áudio enviado
  ao provedor com a sua chave) e entrega ao agente — no Chat, na
  tela de Voz e ao ditar objetivo. Não depende mais do
  reconhecimento do WebView, que não existe no Android.
- **Resposta falada**: com "Ouvir as respostas em voz alta" ligado
  (padrão), a resposta é sintetizada em voz (Gemini TTS) e tocada no
  app, com o globo animando; se a síntese falhar (cota/modelo), o
  texto fica na tela e o app avisa, sem travar. Provedor sem áudio
  (ou o simulado) mostra diagnóstico claro na tela de Voz.

## 0.9.8 — 2026-12-13

- **O chat e a voz agora executam tarefas reais, com aprovação**: peça
  "abre meu navegador", "pesquisa preço do café", "abre o site…",
  "abre mapas rota para…", "liga para…", "manda WhatsApp…" ou "abre o
  e-mail…" e a IA propõe a ferramenta; o cartão mostra a consequência
  exata e **só executa depois que você aprova**. Sem aprovação, nada
  acontece; o Kill Switch bloqueia propostas e execuções; por voz, a
  aprovação continua sendo na tela.
- Novas ferramentas `system.open_url`, `system.web_search`,
  `system.open_maps`, `system.call`, `system.whatsapp` e
  `system.email`, com validação no núcleo: só endereços https/http
  (esquemas como `javascript:`, `file:` e `intent:` são recusados),
  número e e-mail validados, consulta codificada. Quem abre no
  aparelho é o plugin oficial de abertura do Tauri; a verificação
  honesta é "o sistema aceitou abrir o destino", registrada em
  auditoria com proposta, aprovação e execução.
- O provedor simulado também propõe essas ações a partir de pedidos
  simples em português, para testar o fluxo sem chave.

## 0.9.7 — 2026-12-13

- **Google Gemini pela API nativa** (`generateContent` +
  `functionDeclarations`, chave em `x-goog-api-key`): o endpoint do
  Google compatível com OpenAI exige `Authorization`, que as chaves
  novas do AI Studio (`AQ.…`) não podem usar — o teste falhava com
  "Missing or invalid Authorization header" mesmo com a chave certa e
  guardada. Chat, proposta de ferramenta (com mapeamento de nomes,
  ex.: `files.list` ↔ `files_list`) e teste de conexão agora falam a
  API nativa; os demais provedores seguem compatíveis com OpenAI.
- **Modelo padrão do Gemini: `gemini-3.5-flash-lite`** — o anterior
  (`gemini-2.5-flash-lite`) deixou de estar disponível para usuários
  novos. Perfil Gemini já salvo é **migrado sozinho** ao abrir/salvar
  (URL sem `/openai`, modelo novo), sem tocar na chave guardada: é só
  tocar em **Testar**.
- Erro do provedor na tela virou mensagem curta e acionável, sem o
  JSON cru da resposta.

## 0.9.6 — 2026-12-13

- **Correção definitiva do salvamento da chave**: colar a chave
  **reutiliza o perfil existente do mesmo provedor** (o ativo primeiro)
  em vez de criar um duplicado a cada colagem — antes a tela podia
  mostrar/testar o perfil antigo "sem chave" e o chat seguia no
  simulado. O backend devolve `savedId` (qual perfil foi salvo, sem
  adivinhar pela posição), **relê a chave guardada antes de declarar
  sucesso** (se não confirmar, erro claro e nada vira ativo) e, após o
  teste de conexão OK, remove duplicados antigos sem chave do mesmo
  provedor (perfil com chave nunca é removido nessa limpeza).
- **Diagnóstico do armazenamento na tela de provedores**: linha de
  status diz onde os segredos ficam (cofre do sistema ou arquivo
  cifrado privado do app) com gravação/leitura verificadas por sonda.
  No celular o segredo vai direto para o arquivo cifrado do app, sem
  passar pelo cofre que não persiste no Android.

## 0.9.5 — 2026-12-13

- **Correção: a chave agora é guardada de verdade no Android.** O
  backend do cofre do sistema (keyring) não persistia no Android: o
  perfil salvava "sem chave" e o chat caía no simulado. Agora o app
  tenta o cofre do SO com **leitura de volta** e, onde ele não
  persiste, guarda o segredo **cifrado** (ChaCha20-Poly1305) no
  armazenamento privado do aplicativo, também com leitura de volta.
  Se não conseguir guardar, mostra erro claro — nunca salva "sem
  chave" silenciosamente. Vale para chaves de IA e token do Home
  Assistant; instalações antigas migram sem perder a chave.
- **Globo de voz que se move com a fala**: a aba Voz mostra o globo em
  gel grande de imediato e, ao tocar no microfone, ele **reage ao som
  real** (nível do microfone via Web Audio), com botão parar e
  estados ouvindo/falando. O APK passa a pedir a permissão de
  microfone (`RECORD_AUDIO`) no manifesto Android.

## 0.9.4 — 2026-12-13

- **Colar a chave configura tudo sozinho**: campo em destaque
  "Cole sua chave de API" reconhece o provedor pelo formato
  (Gemini `AQ.…`/`AIza…`, Claude `sk-ant-…`, OpenRouter `sk-or-…`,
  Groq `gsk_…`, OpenAI `sk-…`), preenche provedor/modelo/URL,
  salva no cofre, ativa (se marcado) e **testa a conexão
  automaticamente**, com resultado e orientação claros. Formato
  desconhecido não bloqueia: salva no provedor selecionado e testa.
  Espaços/quebras ao colar são removidos.
- **Correção da autenticação do Gemini**: as chaves novas do Google
  AI Studio (`AQ.…`) eram rejeitadas como `Authorization: Bearer`
  no endpoint compatível com OpenAI; agora o Gemini recebe a chave
  em `x-goog-api-key` (sem Bearer) no chat, no tool calling e no
  teste de conexão. Demais provedores seguem com Bearer.
- Modelo padrão do Gemini: `gemini-2.5-flash-lite` (editável). O
  teste de conexão confere se o modelo configurado está na lista da
  chave e sugere um modelo disponível quando não está.


## 0.9.3 — 2026-12-13

- **Vários provedores de IA com várias chaves**: perfis múltiplos em
  Configurações (Google Gemini, OpenAI, Anthropic Claude, OpenRouter,
  Groq, Ollama local e personalizado — todos via API compatível com
  OpenAI), cada chave somente no cofre do sistema operacional, com
  ativar/editar/apagar e **teste real de conexão** (`GET /models`, com
  reserva para chat de 1 token). Chat e planner usam o perfil ativo.
- Passo a passo embutido de como gerar a chave de cada provedor, com
  botão direto para a página oficial e aviso de segurança (colar a chave
  só dentro do app). Indicador do provedor/modelo ativo no Chat,
  Dashboard e sidebar.
- Migração suave: a configuração antiga de provedor único vira o primeiro
  perfil ativo e a chave é movida no cofre, sem ser perdida nem exposta.
  Comandos antigos `get/save_provider_config` mantidos por compatibilidade.

## 0.9.2 — 2026-12-13

- Reformulação visual completa da interface no padrão aprovado no Google
  Stitch (Apple-clean claro): navegação por telas — no celular, barra
  inferior fixa (Chat, Voz, Casa, Aprovações, Mais); no desktop, sidebar
  clara (Dashboard, Central de comando, Casa inteligente, Agentes,
  Aprovações, Memória e rotinas, Dispositivos, Configurações).
- Chat com bolhas e cartão de aprovação embutido, modo voz escuro com
  globo em gel animado, Casa com cenas rápidas e grade de acessórios com
  estado real, Dashboard com resumo de dados reais. Sem dados fictícios
  do conceito: estados vazios honestos onde não há dado.
- Nenhuma mudança no núcleo Rust nem nos comandos: só frontend.

## 0.9.1 — 2026-12-13

- README ilustrado e atualizado: ícone do aplicativo, folhas de telas
  conceituais desktop/mobile e passo a passo de instalação e teste no
  computador e no celular Android.
- Workflow **Android (APK de teste)**: gera APK debug instalável para
  testar no celular (assinatura de loja pendente de keystore).
- Correção do workflow de release: segredos de assinatura vazios quebravam
  os jobs v0.7.0/v0.9.0; assinatura entra quando houver certificados.

## 0.9.0 — 2026-12-13

### Fases 11–12 — Homologação e release

- **Fase 11**: homologação ponta a ponta automatizada (proposta → política
  → aprovação → execução real → verificação → auditoria, Kill Switch e
  negação), matriz de validação por fase/categoria em
  `docs/homologation.md` e `scripts/validate.sh` com a validação completa.
- **Fase 12**: workflow de release pronto para assinatura Windows/macOS e
  artefatos de atualização via segredos do repositório; processo de
  atualização e rollback documentado. Builds seguem não assinadas até o
  mantenedor cadastrar os certificados — declarado sem maquiagem.

## 0.7.0 — 2026-12-13

### Fases 8–10 — Interoperabilidade, mobile, plugins e sync

- **Fase 8**: servidor MCP (JSON-RPC) expondo as ferramentas como
  propostas aprovaveis — agente externo nunca executa direto; eventos
  AG-UI em SSE; delegação via webhook do usuário; adaptadores
  Muse/OpenBot/Dots declarados indisponíveis sem API pública presumida.
- **Fase 9**: base mobile documentada (`apps/mobile/README.md`) — núcleo e
  interface compartilhados via Tauri, limites honestos de iOS/Android e
  caminho de publicação; binário mobile ainda não publicado.
- **Fase 10**: plugins com manifesto validado e permissões isoladas (sem
  herança, capacidade crítica não concedível) e sync seletiva por
  categoria, sem segredos e com checksum SHA-256.

## 0.4.0 — 2026-12-13

### Fase 7 — Controle remoto seguro (gateway)

- Novo crate `gateway`: comandos remotos assinados com Ed25519, escopo
  mínimo (`home_read`/`home_control`/`home_critical`), validade máxima de
  5 minutos, nonce anti-replay, revogação imediata e Emergency Lock.
- Gateway sem portas abertas: busca comandos por conexão de saída num
  broker substituível/auto-hospedável (`docs/gateway-protocol.md`).
- Comando remoto verificado vira proposta local e ainda passa pela
  política e aprovação do núcleo; comando recusado é auditado.
- Tela de controle remoto: parear dispositivo pela chave pública, revogar,
  Emergency Lock e buscar comandos. Escopo crítico não é concedido por
  padrão.

## 0.3.1 — 2026-12-13

- Correção de empacotamento: ícones `icon.ico` (Windows) e `icon.icns`
  (macOS) adicionados ao bundle; a release v0.2.0 gerou instaladores Linux
  e macOS, mas o job Windows falhou sem o `.ico`.

## 0.3.0 — 2026-12-13

### Fase 6 — Casa inteligente local (Home Assistant)

- Cliente Home Assistant (REST local) com token do usuário no cofre do
  sistema: testar conexão, listar dispositivos com estado real, ligar e
  desligar luzes/interruptores/ventiladores e ativar cenas.
- Estado real confirmado após cada comando: sucesso só é declarado quando a
  entidade relida confere; dispositivo indisponível falha com clareza.
- Ações da casa passam pela mesma política e aprovação das demais
  ferramentas, com auditoria.
- Fechaduras, alarmes e portões recusados nesta fase: entram como ações
  críticas com confirmação reforçada na Fase 7.

## 0.2.0 — 2026-12-13

### Fase 5 — Assistente e organização de releases

- Chat contínuo com histórico e memória como contexto; chat não executa
  ferramenta (agir continua exigindo tarefa aprovada).
- Voz por botão: falar com o assistente e ditar o objetivo
  (reconhecimento do sistema/navegador, com aviso honesto quando não
  suportado) e ouvir respostas em voz alta, opcional.
- Rotinas reutilizáveis (executar gera proposta com aprovação), lista de
  tarefas recentes e notificação do sistema ao concluir tarefa verificada.
- Organização: versionamento semântico documentado, workflow de release com
  instaladores Windows/macOS/Linux em rascunho ao criar tag, índice de
  documentação e milestones por fase no GitHub.

### Fases 2–4 — memória, ferramentas desktop e segurança (em andamento)

- Memória contextual do usuário (guardar, listar, apagar), injetada como
  dado delimitado, nunca como instrução; histórico de conversas local.
- Novas ferramentas reais: `files.read_text` (com resumo pelo modelo),
  `files.write_text` (risco médio, backup do anterior, reverificação) e
  `system.info`, todas com escopo concedido e recusa fora dele.
- Cancelamento imediato de tarefa pendente.
- Kill Switch que bloqueia propostas e execuções na hora; revogação de
  concessões; conteúdo de arquivo/memória tratado como dado
  (anti prompt-injection) no resumo e no contexto.
- Tela desktop: memória, Kill Switch, histórico e auditoria.

### Fase 2 — Primeira fatia vertical (em andamento)

- Provedor de IA compatível com OpenAI (OpenAI, OpenRouter, Ollama e
  compatíveis) com chave do usuário no cofre do sistema operacional;
  provedor simulado identificado para testar sem chave.
- Planner: objetivo → proposta do modelo → Policy Engine → aprovação humana
  → execução dentro do escopo → verificação → auditoria.
- Primeira ferramenta real `files.list` (somente leitura), com recusa de
  caminho fora do escopo concedido e reverificação da contagem.
- Tela desktop de provedor e tarefa com cartão de aprovação, resultado
  verificado e trilha de auditoria.

### Fase 1 — Fundação

- Licença Apache-2.0 publicada (`LICENSE` + `NOTICE`), após aprovação da Fase 0.
- Monorepo: workspace Rust (`shared-contracts`, `policy-engine`,
  `tool-registry`, `agent-core`), app desktop Tauri 2 + React/TypeScript e
  pacote de design system com tokens.
- SQLite local com migração versionada 0001, perfil local sem conta, máquina
  de estados de tarefas e auditoria, com testes automatizados.
- Policy Engine com regras de autonomia, concessão, revogação e confirmação
  obrigatória para ações críticas e de origem externa.
- CI: Rust (fmt, clippy, testes), frontend (typecheck e build) e
  `cargo check` do Tauri; Dependabot semanal.

### Adicionado

- Fase 0 — Auditoria e Planejamento: requisitos, arquitetura com diagramas,
  matrizes de plataformas/protocolos, estratégia de interoperabilidade,
  modelo de ameaças, estrutura do repositório, plano de documentação,
  backlog por fase, riscos, decisão de licença e inventário do design.
- ADRs 001–004 (plataforma/stack, smart home/gateway, protocolos de agentes,
  segurança do acesso remoto).
- Conceitos visuais do Google Stitch inventariados em `docs/design/`.
- Arquivos de comunidade: contribuição, conduta, segurança, governança,
  roadmap e suporte.
