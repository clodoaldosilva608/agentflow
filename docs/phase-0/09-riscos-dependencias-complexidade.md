# 09 — Riscos, dependências externas e complexidade

Complexidade é relativa (P/M/G/GG) para uma equipe pequena; prazos dependem
de quantas pessoas e horas reais o projeto tiver e não são prometidos aqui.

| Fase | Complexidade | Principal risco |
| --- | --- | --- |
| 0 Planejamento | P | — |
| 1 Fundação | M | Fundação genérica demais, sem fatia de produto |
| 2 Agent Core | G | Planner imprevisível; mitigar com ferramentas estreitas e verificação |
| 3 Desktop nativo | GG | Diferenças por SO e permissões; automação de UI frágil |
| 4 Segurança | G | Subestimar sandbox e cofre; tratar como fase, não como polimento |
| 5 Assistente/voz | G | STT/TTS, latência, palavra de ativação e privacidade do áudio |
| 6 Smart home | GG | Hardware real, hubs e protocolos; sem laboratório não há prova |
| 7 Controle remoto | GG | Segurança do canal, custo do broker, push e revogação |
| 8 Interoperabilidade | G | APIs de terceiros inexistentes ou instáveis (Muse, Dots) |
| 9 Mobile | GG | Lojas, sandbox, segundo plano e revisão de políticas |
| 10 Sync/plugins | G | Conflitos de sincronização; isolamento de plugins |
| 11 Homologação | G | Matriz enorme de plataformas × hardware |
| 12 Release | M | Assinatura, notarização, atualização e rollback por SO |

## Dependências externas críticas

- **Provedores de IA**: preço, limites, termos e disponibilidade; mitigação é
  o Provider Gateway e, futuramente, modelos locais.
- **Apple/Google**: contas de desenvolvedor, revisão de loja e políticas de
  acessibilidade/segundo plano podem bloquear recursos.
- **Home Assistant e hubs**: mudanças de API entre versões; fixar versões
  testadas por adaptador.
- **Muse, OpenBot e Dots**: mecanismos oficiais podem não existir para o
  uso desejado; o plano já prevê limitação documentada.
- **Infraestrutura remota**: broker, push (APNs/FCM) e identidade têm custo e
  operação contínuos; auto-hospedagem reduz dependência.
- **Marca AGENTFLOW**: nome genérico com uso prévio por terceiros; verificar
  registro e disponibilidade antes de investir em identidade pública.
- **Hardware de teste**: gateway, dispositivos reais e aparelhos Apple/Android
  são pré-requisito das Fases 6, 7, 9 e 11 — sem eles, só há simulação.

## Ordem de implementação recomendada

Fatia vertical desktop (doc. 08) → ferramentas locais de escrita com aprovação
→ voz por botão → Home Assistant local (luzes/sensores) → gateway e remoto →
MCP/AG-UI → adaptadores de agentes → mobile de controle → sync/plugins →
homologação e release. Cada etapa só começa com a anterior verificada.
