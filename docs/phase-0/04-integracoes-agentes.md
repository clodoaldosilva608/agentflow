# 04 — Estratégia de integração com outros agentes

Regra geral: **nenhuma integração é anunciada antes de existir mecanismo
oficial verificado e teste de compatibilidade registrado.** Status possíveis:
disponível, experimental, planejada, bloqueada por dependência externa.

## 1. OpenBot

- Hipótese de trabalho (a confirmar na versão real instalada): compatibilidade
  com AG-UI para comunicação com agentes e MCP para ferramentas.
- Adaptador dedicado: delegação de tarefas, status/eventos/resultados,
  aprovação humana, prevenção de duplicação e de execução concorrente sem
  coordenação.
- Antes de codificar: identificar versão, documentação e endpoints reais do
  OpenBot em uso — inclusive se é o projeto do próprio mantenedor — e registrar
  o resultado em ADR.
- Status: **planejada** (Fase 8), dependente dessa verificação.

## 2. Muse

"Muse" pode significar produtos diferentes (aplicativo do usuário, APIs de
modelos, ferramentas de desenvolvimento). Eles **não** são intercambiáveis.

- Primeiro passo obrigatório: identificar exatamente qual produto, versão e
  ambiente serão integrados.
- Integrar somente por mecanismos documentados: API, CLI, conectores oficiais
  ou MCP, conforme o produto identificado.
- Não inventar endpoints nem presumir que um aplicativo de consumo exponha API
  de controle para terceiros.
- Se não houver integração direta, o adaptador documenta a limitação e oferece
  o caminho alternativo real (por exemplo, troca de tarefas por arquivo,
  webhook ou ferramenta MCP exposta pelo AGENTFLOW), marcado como experimental.
- Status: **planejada/bloqueada** até a identificação do produto-alvo.

## 3. Dots

- Dots trabalha com plugins e conexões autorizadas; isso não equivale a uma
  API pública genérica para controlar qualquer dot.
- Estratégia: investigar mecanismos oficiais de plugin/conector; integrar só
  pelo caminho autorizado, respeitando permissões e aprovações da conta.
- Serviços intermediários ou webhooks só quando permitidos pelos termos.
- Status: **planejada**, com limitação externa explícita.

## 4. Protocolos gerais

- **MCP**: cliente para consumir ferramentas externas e servidor para expor
  ferramentas do AGENTFLOW — sempre com consentimento por servidor/ferramenta,
  porque um servidor MCP local executa código com acesso do usuário.
- **AG-UI**: eventos agente↔interface (mensagens, chamadas de ferramenta,
  estado, aprovações). Não é protocolo de delegação entre agentes.
- **A2A**: avaliar na Fase 8 para delegação agente↔agente, comparando com
  REST/webhooks próprios.
- **REST/OpenAPI e webhooks**: adaptadores sob medida, com autenticação,
  assinatura, expiração e anti-replay.

## 5. Contratos de interoperabilidade

Identidade do agente, capacidades, ferramentas, permissões, delegação, estado
de execução, aprovações, resultados, erros, cancelamento e auditoria — sempre
com escopo e validade. Um agente externo nunca recebe acesso irrestrito a
computador, memória, arquivos, credenciais ou casa inteligente, e nenhuma
instrução externa substitui as políticas do usuário.
