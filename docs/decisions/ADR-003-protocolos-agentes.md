# ADR-003 — Protocolos de interoperabilidade entre agentes

Status: aceito em 2026-12-13 (aprovação da Fase 0)

## Contexto

O AGENTFLOW deve trabalhar com Muse, OpenBot, Dots e outros agentes sem
inventar APIs e sem conceder acesso irrestrito a terceiros.

## Decisão

MCP para descoberta e chamada de ferramentas; AG-UI para eventos entre agente
e interface; REST/OpenAPI e webhooks assinados para adaptadores sob medida.
Delegação agente↔agente será avaliada na Fase 8, incluindo A2A, porque o
AG-UI não cobre esse papel. Cada integração nomeada (Muse, OpenBot, Dots)
só é anunciada após verificação do mecanismo oficial e teste registrado;
antes disso, seu status é planejada, experimental ou bloqueada.

## Consequências

- Acesso de agente externo é por ferramenta, com escopo, validade e auditoria.
- Instrução externa nunca eleva permissões nem substitui política do usuário.
- Servidores MCP locais são tratados como código não confiável em execução.
