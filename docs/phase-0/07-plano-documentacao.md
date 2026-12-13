# 07 — Plano de documentação

A documentação é parte do produto. O README final será um manual completo,
ilustrado e didático — construído **junto** com cada funcionalidade real.
Tutorial de recurso inexistente é proibido pela regra de não criar
funcionalidades fictícias.

## Estrutura alvo do manual

1. O que é o AGENTFLOW, status de cada funcionalidade e arquitetura ilustrada.
2. Instalação passo a passo por plataforma, com requisitos e verificação.
3. Primeiros passos: conta local, provedor de IA, permissões, voz.
4. Guia do assistente: chat, voz, tarefas, aprovações, memória, rotinas.
5. Casa inteligente: gateway, Home Assistant, pareamento, cenas e automações.
6. Controle remoto seguro: ativação, revogação e diagnóstico de falhas.
7. Integrações com Muse, OpenBot e Dots, diferenciando disponível,
   experimental e planejado.
8. Criação de plugins, conectores, ferramentas e adaptadores (SDKs).
9. Desenvolvimento: ambiente, build, testes, depuração e release.
10. Contribuição pelo GitHub: issues, PRs, revisão e versões.
11. FAQ, solução de problemas, changelog e roadmap.

## Regra de qualidade de cada tutorial

- Pré-requisitos explícitos, incluindo versões testadas.
- Passos numerados com comandos exatos e reproduzíveis.
- Capturas de tela **reais** da versão documentada ou diagramas — nunca
  mockup apresentado como tela real.
- Resultado esperado ao fim de cada etapa.
- Seção de erros comuns e como sair deles.
- Atualização obrigatória no mesmo PR que muda o comportamento documentado.

## Idiomas

Português (BR) é o idioma principal; inglês acompanha nos arquivos
`README.en.md` e, progressivamente, nos guias. Divergência entre idiomas é
defeito de documentação.
