# AGENTFLOW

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

> **Fase atual: FASE 0 — Auditoria e Planejamento (concluída, aguardando aprovação).**
> Ainda **não existe aplicação instalável**. Nenhuma funcionalidade descrita
> neste repositório está implementada ou testada, salvo indicação explícita em
> contrário. As imagens em `docs/design/concepts/` são **conceitos visuais**
> gerados no Google Stitch, com dados fictícios — não são capturas de um
> produto funcionando.

| Item | Estado |
| --- | --- |
| Visão, requisitos e diretrizes | Definidos |
| Auditoria e arquitetura (Fase 0) | Concluída, aguardando aprovação |
| Design system e telas conceituais | 24 telas no Google Stitch, exportadas e inventariadas |
| Código da aplicação | Não iniciado (Fase 1) |
| Licença open-source | Em decisão — ver `docs/phase-0/10-licenca-decisao.md` |
| Releases | Nenhuma |

Enquanto o arquivo `LICENSE` não for publicado, o conteúdo deste repositório
não está liberado para reutilização por terceiros, apesar da intenção
open-source do projeto. A decisão de licença faz parte da aprovação da Fase 0.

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

Stack-base proposta (a confirmar na Fase 1): Tauri 2, Rust, React +
TypeScript, Kotlin (Android), Swift (Apple), SQLite local e serviços remotos
opcionais.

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
