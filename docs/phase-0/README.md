# FASE 0 — Auditoria e Planejamento

Entrega de planejamento do AGENTFLOW, produzida antes de qualquer código da
aplicação, conforme o Prompt Mestre de Desenvolvimento. Nenhum item aqui deve
ser lido como funcionalidade implementada.

## Fontes analisadas

1. Apresentação do projeto, visão e diretrizes de desenvolvimento (documento
   do mantenedor).
2. Contexto e diretrizes estratégicas (smart home, interoperabilidade,
   open-source, documentação).
3. Prompt Mestre de Arquitetura e Desenvolvimento (17 seções, fases 0–12).
4. Conversa de planejamento com o ChatGPT ("Plano para plataforma de agentes
   IA", 4 rodadas) — origem dos documentos acima e do prompt visual.
5. Projeto Google Stitch "AgentFlow UI/UX Design System" (24 telas) e sua
   exportação: 23 HTMLs, 1 design system em Markdown e 1 imagem de referência.
6. Conta GitHub do mantenedor (`clodoaldosilva608`), verificada somente em
   leitura: não existia repositório `agentflow`.

## Índice da entrega

| # | Documento | Conteúdo |
| --- | --- | --- |
| 01 | [Auditoria de requisitos](01-auditoria-requisitos.md) | Escopo real, conflitos, lacunas e decisões pendentes |
| 02 | [Arquitetura proposta](02-arquitetura.md) | Diagramas geral, gateway, interoperabilidade e permissão; contratos |
| 03 | [Matrizes](03-matrizes.md) | Plataformas × limitações; protocolos e dispositivos × compatibilidade |
| 04 | [Integrações com agentes](04-integracoes-agentes.md) | Estratégia Muse, OpenBot, Dots, MCP, AG-UI, REST e webhooks |
| 05 | [Segurança, ameaças e permissões](05-seguranca-ameacas-permissoes.md) | Modelo de ameaças, níveis de autonomia e controles |
| 06 | [Estrutura do repositório](06-estrutura-repositorio.md) | Árvore definitiva e regra de criação progressiva |
| 07 | [Plano de documentação](07-plano-documentacao.md) | README-manual, tutoriais e regra de qualidade |
| 08 | [Backlog e critérios de aceitação](08-backlog-criterios-aceitacao.md) | Fases 1–12, fatias verticais e portões de qualidade |
| 09 | [Riscos, dependências e complexidade](09-riscos-dependencias-complexidade.md) | Riscos técnicos, dependências externas e ordem de implementação |
| 10 | [Decisão de licença](10-licenca-decisao.md) | Alternativas, consequências e recomendação |
| 11 | [Inventário do design (Stitch)](11-design-stitch-inventario.md) | 24 telas, imagens extraídas e ressalvas sobre dados fictícios |

Decisões arquiteturais registradas em [`../decisions/`](../decisions/).

## Veredito da auditoria

O projeto é viável como plataforma de longo prazo, mas o escopo descrito
equivale a **cinco produtos** (agente desktop, agente mobile, assistente de
voz, central smart home com gateway e plataforma de interoperabilidade, além
de serviços remotos). Tentar construí-los em paralelo é o maior risco do
projeto. A recomendação central desta Fase 0 é sequenciar por **fatias
verticais verificáveis**, começando por um desktop local-first mínimo com uma
ferramenta real de baixo risco, aprovação humana e auditoria — e só então
expandir para casa inteligente, controle remoto, interoperabilidade e mobile.

## Decisões que aguardam o mantenedor

1. Aprovar esta Fase 0 (arquitetura, ordem e portões) para iniciar a Fase 1.
2. Escolher a licença (recomendação: Apache-2.0 — ver documento 10).
3. Confirmar o nome AGENTFLOW após busca de marca (o nome é genérico e já é
   usado por outros projetos; o repositório pode nascer com ele, mas a marca
   pública exige verificação).
4. Decidir se algum código dos repositórios anteriores do mantenedor
   (ex.: projetos "jarvis" e "openbot") será reaproveitado — a recomendação é
   começar limpo e importar apenas trechos auditados, com licença e segredos
   verificados.
5. Definir a primeira plataforma desktop de referência para o MVP
   (recomendação: Windows e Linux no desenvolvimento; macOS em seguida, por
   exigir assinatura/notarização).
