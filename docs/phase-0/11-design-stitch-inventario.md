# 11 — Inventário do design (Google Stitch)

Fonte: projeto "AgentFlow UI/UX Design System" no Google Stitch, exportado
pelo mantenedor em ZIP com 23 HTMLs, 1 design system em Markdown e 1 imagem
de referência. Conferido no projeto: são **24 telas** — a tela "Design
System" foi exportada como Markdown, não como HTML, o que fecha a conta.

## Telas (24)

Desktop (13): Dashboard Principal; Central de Comando (ChatGPT/Apple); Modo
Voz; Permissões & Aprovações; Casa Inteligente & Automação; Configurações &
Integrações; Gateway, Protocolos & Segurança Residencial; Execução em Tempo
Real; Arquivos, Apps & Browser; Memória Contextual & Rotinas; Onboarding &
Boas-vindas; Central de Agentes (Muse, OpenBot, Dots & MCP); Editor Visual
de Cenas & Rotinas.

Mobile (6): Modo Voz (Globo em Gel); Casa Inteligente; Controle Remoto Fora
de Casa; Chat & Execução; Aprovações & Dispositivos; Agentes (Muse, OpenBot,
Dots).

Gerais (5): Design System; Autenticação & Perfil; Documentação & Comunidade
Open Source; Landing Page Pública; Modais, Alertas & Estados.

Ainda não criadas (sugeridas no histórico do Stitch): Splash/Onboarding
Mobile, Histórico & Auditoria Mobile, Configurações & Diagnóstico Mobile e
uma tela dedicada de Planejamento de Tarefas.

## Imagens extraídas

As 23 páginas HTML foram renderizadas em imagens (desktop 1440×1000, mobile
430×932) e estão em [`../design/concepts/`](../design/concepts/), com folhas
de contato para visão geral. As imagens embutidas nos HTMLs são apenas duas,
repetidas: o ícone conceitual (rede de nós azuis) e o globo de voz em gel.
A imagem JPG do ZIP é uma **referência externa** (tela de voz de outro
aplicativo) e não foi incluída no repositório.

## Direção visual aprovada no conceito

- Superfícies claras estilo Apple: branco puro e prata perolado, vidro fosco,
  sombras suaves, cantos arredondados; azul Apple como ação primária, ciano e
  violeta como acentos de IA.
- Inter para interface e JetBrains Mono para logs/código.
- Modo voz escuro com globo em gel azul luminoso — contraste intencional com
  o restante claro.
- Acessibilidade declarada: contraste AA, foco visível, alvos de 44px,
  VoiceOver/TalkBack, reduzir movimento e texto dinâmico — tudo a validar na
  implementação real, não herdado do mockup.

## Ressalvas obrigatórias

1. São **conceitos**, não capturas: dados fictícios (usuário "Rafael Mendes",
   MacBook Pro M3, 42 arquivos, 14 dispositivos), versão "v0.9.4" inexistente,
   licença "Apache-2.0" ainda não decidida e endereço de repositório
   (`agentflow-oss/agentflow`) que não é este projeto.
2. Os HTMLs usam Tailwind via CDN e avatar hospedado externamente: servem
   como referência visual, **não** como código de produção.
3. Nenhuma tela prova funcionalidade; estados de erro/vazio/offline existem
   como conceito e precisam ser implementados e testados por módulo.
