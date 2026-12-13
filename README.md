# AGENTFLOW

<p align="center">
  <img src="apps/desktop/src-tauri/icons/icon.png" alt="AGENTFLOW" width="120">
</p>

**Your Device. Your Agent. Your Control.**
**Seu dispositivo. Seu agente. Seu controle.**

O AGENTFLOW é um projeto open-source de longo prazo para construir um
ecossistema de agentes pessoais de inteligência artificial: um assistente
instalável nos dispositivos do usuário, capaz de compreender objetivos,
planejar tarefas, pedir permissão quando necessário, executar operações reais
por meio de ferramentas validadas, verificar o resultado e manter o usuário
informado durante todo o processo.

Ele não é um chatbot convencional nem uma simples ferramenta de automação. A
visão completa combina:

1. **Assistente pessoal** por voz e texto, semelhante a uma Alexa avançada.
2. **Agente local** que executa tarefas autorizadas no computador e no celular.
3. **Central de automação residencial**, com controle local e remoto seguro.
4. **Plataforma de interoperabilidade** com outros agentes e protocolos abertos.
5. **Ecossistema extensível** por plugins, ferramentas e contribuições da comunidade.

## Status atual — leia antes de qualquer coisa

> **Versão atual: v0.9.0 — plano de implementação (Fases 0–12) concluído.**
> Instaladores desktop são gerados a cada tag para Windows, macOS e Linux
> (releases em rascunho no GitHub, ainda **não assinadas** — o sistema pode
> pedir confirmação na primeira abertura). O APK Android de teste é gerado
> pelo workflow **Android (APK de teste)**. As imagens em
> `docs/design/concepts/` são **conceitos visuais** do Google Stitch, com
> dados fictícios — não são capturas do produto.

| Item | Estado |
| --- | --- |
| Fases 0–12 do plano | Concluídas e mergeadas na `main` com CI verde |
| Testes | 50 testes Rust + homologação ponta a ponta (`scripts/validate.sh`) |
| Desktop Windows/macOS/Linux | Instaladores por tag (rascunho, não assinados) |
| Android | APK debug de teste via workflow; loja pendente de keystore |
| iOS | Pendente de macOS/Xcode e conta de desenvolvedor |
| Licença open-source | Apache-2.0 (ver `LICENSE` e `NOTICE`) |

## Ícone do aplicativo

<p align="center">
  <img src="apps/desktop/src-tauri/icons/icon.png" alt="Ícone do AGENTFLOW" width="160">
</p>

Rede de nós azuis sobre vidro fosco: agentes, dispositivos e a casa
conectados sob o controle do usuário. É este ícone que aparece na área de
trabalho, no menu de aplicativos e na tela inicial do celular após a
instalação (gerado em todos os tamanhos: `.ico`, `.icns` e PNGs).

## Ilustrações

Conceitos visuais das telas (desktop e mobile), criados no Google Stitch:

![Telas desktop conceituais](docs/design/concepts/contact-sheet-desktop.jpg)

![Telas mobile conceituais](docs/design/concepts/contact-sheet-mobile.jpg)

Todas as 23 telas individuais estão em
[`docs/design/concepts/`](docs/design/concepts/), rotuladas como conceito.

## Passo a passo — instalar e testar

### No computador (Windows, macOS ou Linux)

1. Abra a aba **Releases** do repositório e baixe o instalador da versão
   mais recente para o seu sistema (`.exe`/`.msi`, `.dmg` ou
   `.deb`/`.rpm`/`.AppImage`).
2. Instale normalmente. Como a build ainda não é assinada, o Windows pode
   mostrar o SmartScreen ("Mais informações" → "Executar assim mesmo") e o
   macOS pode pedir clique com o botão direito → "Abrir".
3. Abra o **AGENTFLOW** pelo ícone da rede de nós azuis.
4. Na tela, configure o **provedor de IA** com a sua chave (fica no cofre
   do sistema) — ou use o provedor simulado identificado para conhecer o
   fluxo sem chave.
5. Peça uma tarefa indicando uma pasta autorizada, confira a proposta e a
   consequência, **aprove** e veja o resultado verificado e a auditoria.
6. Opcional: conecte o **Home Assistant** (URL + token de longa duração) e
   controle dispositivos com estado real confirmado.

### No celular Android (APK de teste)

1. No GitHub, abra **Actions → Android (APK de teste)** e baixe o artefato
   `agentflow-android-debug-apk` da execução mais recente (ou peça ao
   mantenedor o arquivo `.apk`).
2. Transfira o `.apk` para o celular e toque para instalar; o Android vai
   pedir permissão para instalar de fonte desconhecida — autorize apenas
   para este arquivo.
3. Abra o **AGENTFLOW** pelo ícone na tela inicial e teste chat, voz por
   botão e as telas da casa inteligente.

> iOS ainda não tem binário: exige macOS/Xcode e conta de desenvolvedor
> Apple. Nada aqui finge o contrário.

### Pedir ações no chat e por voz

O AGENTFLOW executa tarefas reais no aparelho — sempre com a sua
aprovação antes. Peça no **Chat** ou na tela de **Voz**, por exemplo:

- "Abre meu navegador" / "Pesquisa preço do café" / "Abre o site exemplo.com"
- "Abre mapas, rota para a praia" / "Liga para 81 99999-0000"
- "Manda WhatsApp para 5581999990000 dizendo oi" / "Abre o e-mail"

A IA propõe a ação, o cartão mostra **exatamente o que vai acontecer**
(endereço, número, destino) e nada executa sem você tocar em
**Aprovar**. Rejeitar/cancelar não executa nada, e o Kill Switch
bloqueia tudo.

**Navegador, busca e mapas executam dentro do próprio app**: ao
aprovar, abre um **mini navegador em tela cheia** (voltar, endereço,
recarregar, fechar) mostrando a execução acontecendo sem sair do
AGENTFLOW. A **busca mostra os resultados dentro do painel** (com
Gemini, Google Search com fontes; sem ele, respostas instantâneas
públicas do DuckDuckGo) porque buscadores bloqueiam incorporação em
iframe; mapas usam o embed oficial do Google Maps. Um site que
bloqueia incorporação pode ficar em branco, e o botão **Abrir fora**
abre no navegador do aparelho. Ligação, WhatsApp e e-mail abrem o aplicativo de destino
(o envio final é sempre seu). Abrir um aplicativo arbitrário pelo
nome ainda não é suportado (no Android isso exige intent/pacote
específico).

**Voz de verdade** (com um perfil Google Gemini ativo): toque no
microfone, fale — o globo reage à sua voz — e toque em parar. O app
grava o áudio, **transcreve** com o Gemini e entrega ao agente; a
resposta é **falada** no app (Gemini TTS) quando "Ouvir as respostas
em voz alta" está ligado. O áudio gravado é enviado ao provedor para
transcrição com a sua chave; nada é gravado em disco pelo app. O
provedor simulado e provedores sem áudio não ouvem nem falam — a
tela de Voz avisa.

### Provedores de IA e chaves de API

Em **Configurações → Provedores de IA** você pode guardar **várias chaves**,
de provedores diferentes, e escolher qual está ativa. O **Google
Gemini usa a API nativa do Google** (as chaves novas `AQ.…` não
funcionam no endpoint compatível); os demais usam a API compatível com
OpenAI (*chat completions*). Cada chave fica somente no
aparelho — nunca no banco, nunca compartilhada. Cole a chave só dentro
do aplicativo; nunca envie em chat ou print.

**Onde a chave fica (por plataforma, sem fingimento):** o aplicativo
tenta o cofre do sistema operacional e confirma com leitura de volta;
onde ele não persiste (Android), guarda a chave **cifrada**
(ChaCha20-Poly1305) no armazenamento privado do aplicativo (sandbox do
Android), com arquivo restrito ao app. Não é o Android Keystore: quem
tiver acesso root ao aparelho desbloqueado pode extrair segredos — por
isso, revogue chaves que vazarem e prefira chaves com limite de uso.

**Jeito mais fácil:** cole a chave no campo em destaque **"Cole sua chave
de API"** — o aplicativo **reconhece o provedor pelo formato** (Gemini
`AQ.…`/`AIza…`, Claude `sk-ant-…`, OpenRouter `sk-or-…`, Groq `gsk_…`,
OpenAI `sk-…`), preenche modelo e URL, salva, ativa e **testa a conexão
automaticamente**. As chaves novas do Google AI Studio (formato `AQ.…`)
são aceitas normalmente.

| Provedor | Modelo sugerido | Gerar a chave |
| --- | --- | --- |
| Google Gemini | `gemini-3.5-flash-lite` | <https://aistudio.google.com/apikey> |
| OpenAI | `gpt-4o-mini` | <https://platform.openai.com/api-keys> |
| Anthropic Claude | `claude-sonnet-4-5` | <https://console.anthropic.com/settings/keys> |
| OpenRouter | `openai/gpt-4o-mini` | <https://openrouter.ai/keys> |
| Groq | `llama-3.3-70b-versatile` | <https://console.groq.com/keys> |
| Ollama (local, sem chave) | `llama3.2` | <https://ollama.com/download> |
| Personalizado | URL livre compatível com OpenAI | painel do serviço |

Passo a passo resumido (o aplicativo mostra o de cada provedor, com botão
direto para o site oficial):

1. Abra **Configurações → Provedores de IA**. Se ainda não tem chave,
   escolha o provedor no formulário e toque em **Gerar chave no site
   oficial**; entre na sua conta e crie a chave (ex.: nome `AGENTFLOW`).
2. Copie a chave, volte ao AGENTFLOW e cole no campo em destaque
   **"Cole sua chave de API"** — o provedor é reconhecido na hora.
3. Toque em **Salvar e testar conexão**: o aplicativo guarda a chave no
   cofre, ativa o perfil e confirma a conexão sozinho. Depois é só
   conversar no Chat (o simulado é desligado ao ativar um perfil válido).

### Para desenvolvedores

```bash
npm ci
npm run build:desktop        # frontend
bash scripts/validate.sh     # fmt, clippy, testes, typecheck e build
```

Detalhes em [`docs/development/setup.md`](docs/development/setup.md),
[`docs/homologation.md`](docs/homologation.md) e
[`docs/RELEASING.md`](docs/RELEASING.md).

## Princípios inegociáveis

1. Sem funcionalidades fictícias: o que não foi implementado e testado é
   rotulado como parcial, experimental, planejado ou bloqueado.
2. A IA nunca executa código arbitrário nem acessa o sistema operacional sem
   passar por ferramentas registradas, schemas validados e política de permissão.
3. Nenhuma ação é declarada concluída sem verificação do resultado real.
4. Segurança não é sacrificada para ampliar automação.
5. Local-first: os dados primários vivem no dispositivo; sincronização é
   opcional, seletiva e criptografada.
6. Independência de fornecedor: modelos de IA, protocolos e integrações são
   substituíveis por adaptadores.
7. Documentação é parte do produto, atualizada a cada entrega.
8. Contribuições externas são bem-vindas, com revisão e testes — nunca com
   acesso automático às permissões do núcleo.

## Arquitetura em uma imagem

```mermaid
flowchart TB
    U[Usuário] --> EXP[Experience<br/>voz · chat · aprovações · notificações]
    EXP --> CORE[Agent Core<br/>planner · memória · policy engine · orquestração]
    CORE --> PROV[Provider Gateway<br/>modelos de IA intercambiáveis]
    CORE --> TOOLS[Tool Registry<br/>ferramentas validadas]
    TOOLS --> NATIVE[Native Runtime<br/>Windows · macOS · Linux · Android · iOS]
    TOOLS --> SH[Smart Home Core]
    SH --> GW[Home Gateway<br/>na residência]
    GW --> HA[Home Assistant / Matter / MQTT / hubs]
    CORE --> INTEROP[Agent Interop<br/>MCP · AG-UI · REST · webhooks]
    CORE --> DB[(SQLite local)]
    CORE -. opcional .-> CLOUD[Identidade · sync seletiva · broker remoto]
```

Detalhes, diagramas do gateway e da interoperabilidade, matrizes de
plataformas e protocolos, modelo de ameaças e backlog por fase estão em
[`docs/phase-0/`](docs/phase-0/README.md).

## Plataformas planejadas

Windows, macOS, Linux, Android e iOS — com capacidades diferentes por sistema
operacional, documentadas sem promessas impossíveis. Desktop terá a maior
capacidade de automação; iOS e Android têm sandboxes que limitam o controle de
outros aplicativos. Ver a matriz em
[`docs/phase-0/03-matrizes.md`](docs/phase-0/03-matrizes.md).

Stack-base adotada (ADR-001): Tauri 2, Rust, React + TypeScript, Kotlin
(Android), Swift (Apple), SQLite local e serviços remotos opcionais.

## Desenvolvimento

Pré-requisitos e comandos em
[`docs/development/setup.md`](docs/development/setup.md). Resumo:

```bash
cargo test --workspace        # núcleo Rust
npm ci && npm run build:desktop
```

## Como acompanhar e contribuir

- Leia a [Fase 0](docs/phase-0/README.md) e as
  [decisões arquiteturais](docs/decisions/).
- Veja o [roadmap](ROADMAP.md) e o [guia de contribuição](CONTRIBUTING.md).
- Relate problemas pelos templates de issue; vulnerabilidades seguem o
  [SECURITY.md](SECURITY.md) — nunca abra issue pública com segredo ou falha
  explorável.
- Código de conduta: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
  Governança: [GOVERNANCE.md](GOVERNANCE.md).

## Documentação

- [Fase 0 — Auditoria e Planejamento](docs/phase-0/README.md)
- [Design conceitual (Stitch)](docs/design/README.md)
- [Decisões arquiteturais (ADRs)](docs/decisions/)
- [Changelog](CHANGELOG.md) · [Suporte](SUPPORT.md)

Versões deste README: [English](README.en.md) ·
[Português (BR)](README.pt-BR.md). O `README.md` é a versão canônica em
português; o manual completo e ilustrado de instalação/uso será construído
junto com cada funcionalidade real, sem tutoriais de recursos inexistentes.
