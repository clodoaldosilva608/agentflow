# 08 — Backlog por fase e critérios de aceitação

## Portões gerais (valem para todas as fases)

Uma fase só fecha com: funcionalidade real demonstrável, testes automatizados
verdes, documentação atualizada, changelog, revisão de segurança do que foi
tocado e lista explícita do que ficou parcial ou bloqueado. Teste simulado,
teste de integração e teste com hardware real são categorias distintas e são
relatadas separadamente.

## Fases

| Fase | Entrega | Critério de aceitação resumido |
| --- | --- | --- |
| 0 | Auditoria e planejamento | Este pacote aprovado pelo mantenedor |
| 1 | Fundação: monorepo, CI, contratos, UI base, runtime vazio, SQLite, docs | Build limpo em CI; app abre; migrações aplicam; nenhum recurso fingido na UI |
| 2 | Agent Core: planner, memória, políticas, ferramentas, execução, verificação, um provedor de IA | Tarefa de baixo risco ponta a ponta com aprovação e auditoria |
| 3 | Desktop nativo: ferramentas locais por SO | Ferramentas declaram plataforma/risco; permissão negada e revogada testadas |
| 4 | Segurança: cofre, auditoria, sandbox, aprovações, Kill Switch, anti-injection | Testes de abuso registrados; segredo nunca em log/repo |
| 5 | Assistente: chat, voz por botão, histórico, tarefas, notificações, rotinas | Comando de voz e texto executam e verificam; cancelamento imediato |
| 6 | Smart home local: Home Assistant, dispositivos, cômodos, cenas, gateway local | Luz real liga/desliga com estado confirmado; dispositivo offline falha com clareza |
| 7 | Controle remoto: canal seguro, autenticação do gateway, reconexão | Comando fora de casa verificado; gateway desconectado e revogação testados |
| 8 | Interoperabilidade: MCP, AG-UI, adaptadores Muse/OpenBot/Dots | Compatibilidade testada por integração ou limitação documentada |
| 9 | Mobile Android/iOS | Voz, chat, casa, aprovações e notificações nas lojas ou build assinada de teste |
| 10 | Sync seletiva, SDKs, plugins, docs públicas | Plugin de exemplo em sandbox; sync sem dados sensíveis por padrão |
| 11 | Homologação completa | Matriz de testes de aceitação executada e relatada por categoria |
| 12 | Release | Builds assinadas, atualização e rollback testados, notas de versão |

## Primeira fatia vertical recomendada (Fases 1–2 mínimas)

Para não construir fundação infinita sem produto, a primeira entrega de código
deve ser uma fatia estreita e completa:

1. App desktop abre, cria perfil local sem conta e guarda dados em SQLite.
2. Usuário conecta **um** provedor de IA com a própria chave (cofre do SO).
3. Chat propõe um plano para uma tarefa real de baixo risco
   (ex.: listar e resumir arquivos de uma pasta autorizada, somente leitura).
4. Policy Engine exige aprovação mostrando escopo exato.
5. Ferramenta executa, Verification Engine confere, auditoria registra.
6. Cancelar no meio funciona; negar a aprovação não executa nada.

Só depois dessa fatia provada entram escrita em arquivos, voz, casa
inteligente e os demais módulos — nessa ordem de risco crescente.

## Testes de aceitação obrigatórios (consolidado)

Instalação limpa por plataforma; execução local sem internet onde aplicável;
voz e texto; permissões concedidas, negadas e revogadas; cancelamento; estado
real de dispositivos; controle local e fora de casa; gateway
desconectado/reconectado; internet residencial indisponível; dispositivo
indisponível; acesso não autorizado; comando crítico sem confirmação deve ser
bloqueado; conectar/desconectar Muse, OpenBot e Dots; compatibilidade MCP e
AG-UI; atualização e rollback; recuperação de falhas; auditoria de todas as
ações relevantes.
