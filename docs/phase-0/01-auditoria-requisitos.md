# 01 — Auditoria de requisitos

## 1. O que está bem definido

- **Visão e posicionamento**: ecossistema de agentes pessoais, não chatbot.
- **Princípios de segurança**: IA sem acesso direto ao SO; ferramentas
  registradas; permissões granulares e revogáveis; confirmação para ações
  críticas; verificação do resultado; auditoria.
- **Local-first com nuvem opcional**: SQLite primário; sincronização seletiva.
- **Smart home via gateway residencial** com canal de saída seguro, sem abrir
  portas domésticas; Home Assistant como integração prioritária, não obrigatória.
- **Interoperabilidade honesta**: nada de APIs inventadas; cada integração é
  classificada como disponível, experimental, planejada ou bloqueada.
- **Open-source com governança**: README-manual, guias, templates, ADRs.
- **Fases 0–12 e testes de aceitação** já enumerados no Prompt Mestre.

## 2. Conflitos e tensões identificados

| Tensão | Análise | Resolução proposta |
| --- | --- | --- |
| Escopo "all" × entrega verificável | 5 produtos em um; paralelizar tudo gera telas sem função real | Fatias verticais sequenciais (doc. 08); cada fatia fecha com teste e documentação |
| Local-first × controle remoto | Remoto exige broker, identidade e push — infraestrutura e custo contínuos | Broker mínimo e substituível; modo local completo sem conta; auto-hospedagem documentada |
| Open-source × Supabase/Vercel | Dependência de SaaS proprietário contradiz a filosofia se for obrigatória | Serviços remotos atrás de contratos próprios; Supabase é uma implementação, não o contrato |
| "Alexa avançada" × limites mobile | iOS não permite escuta contínua em segundo plano nem controle livre de apps; Android restringe acessibilidade e serviços em primeiro plano | Voz por botão primeiro; palavra de ativação só onde o SO e a loja permitirem; capacidades por plataforma explícitas |
| Plugins da comunidade × segurança | Plugin nativo arbitrário anula o modelo de permissões | Plugins em sandbox (WASM) ou processos isolados com permissões próprias; nunca herdam permissões do núcleo |
| MCP × segurança | Servidor MCP local é um processo arbitrário com acesso do usuário | Tratar MCP como ferramenta externa não confiável: consentimento por servidor/ferramenta, escopo e auditoria |
| AG-UI × delegação entre agentes | AG-UI padroniza agente↔interface, não agente↔agente | Usar AG-UI para eventos na UI; avaliar A2A/REST/webhooks para delegação (doc. 04) |
| README "extremamente completo" já | Tutorial de recurso inexistente é funcionalidade fictícia documental | README cresce com cada entrega real; estrutura completa, conteúdo honesto por status |
| Nome AGENTFLOW | Nome genérico, usado por terceiros; telas do Stitch citam `github.com/agentflow-oss/agentflow`, que não é este repositório | Manter como nome de trabalho; busca de marca/domínio/lojas antes da divulgação pública |
| Licença citada nas telas | A tela de configurações do conceito já exibe "Apache-2.0" e versão "v0.9.4" fictícias | Tratar como dado de mockup; decisão real no doc. 10 |

## 3. Lacunas que a Fase 1 precisa fechar

1. **Provedor de IA inicial**: qual modelo/serviço no MVP, quem paga a chave
   (BYOK recomendado), e comportamento sem internet (modelo local é fase
   posterior, não promessa do MVP).
2. **Identidade sem conta**: o modo local precisa funcionar sem cadastro;
   conta só para sync/remoto.
3. **Atualização do app desktop**: canal, assinatura de builds e rollback por
   SO (custos de certificado Windows/Apple).
4. **Voz**: motores STT/TTS iniciais (nativos do SO × serviço), idiomas
   (pt-BR primeiro) e privacidade do áudio.
5. **Hardware do gateway**: onde ele roda (Raspberry Pi, mini-PC, o próprio
   Home Assistant?) e como é instalado/atualizado.
6. **Telemetria**: padrão desligado, opt-in, sem conteúdo de conversas.
7. **Acessibilidade e i18n**: pt-BR e en desde a fundação, com catálogos de
   strings — retrofitar depois é caro.
8. **Modelo de dados e migrações**: SQLite com migrações versionadas desde o
   primeiro schema.

## 4. Fora de escopo até nova decisão

- Implementar pilhas próprias de Zigbee/Z-Wave/Matter/Thread (usar hubs e
  Home Assistant; protocolo direto só com justificativa e hardware de teste).
- Controle irrestrito de outros aplicativos no iOS (impossível no sandbox).
- Autonomia financeira (pagamentos/compras) além de preparar e pedir confirmação.
- Marketplace de plugins com pagamento.
- Hardware próprio.

## 5. Requisitos não funcionais mínimos

- Instalação limpa e desinstalação sem resíduos por plataforma suportada.
- Funcionamento local sem internet para chat com provedor local, ferramentas
  locais e automações locais compatíveis.
- Cancelamento imediato de tarefa e Kill Switch global e por módulo.
- Logs de auditoria consultáveis e exportáveis pelo usuário.
- Desempenho: interface responsiva durante execução; tarefas longas fora da
  thread de UI.
- Privacidade/LGPD: minimização, retenção configurável, exclusão completa e
  exportação dos dados do usuário.
