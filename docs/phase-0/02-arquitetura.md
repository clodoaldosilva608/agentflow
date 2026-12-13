# 02 — Arquitetura proposta

## 1. Visão geral

Três camadas com fronteiras rígidas: **Experience** (interface), **Agent Core**
(inteligência e políticas) e **Native Runtime** (execução no sistema
operacional). A IA propõe; o Policy Engine decide; ferramentas registradas
executam; o Verification Engine confirma.

```mermaid
flowchart TB
    subgraph EXP[Experience]
        UI[Desktop / Mobile UI<br/>React + TypeScript]
        VOICE[Voz<br/>STT · TTS · ativação]
        APPROVAL[Aprovações e notificações]
    end
    subgraph CORE[Agent Core — Rust]
        INTENT[Intent Parser]
        PLANNER[Planner / Task Decomposer]
        MEMORY[Memory + Context Manager]
        POLICY[Policy Engine + Permission Manager]
        REGISTRY[Tool Registry]
        ORCH[Execution Orchestrator]
        VERIFY[Verification Engine]
        PROVIDER[Provider Gateway]
        EVENTS[Event Bus]
        AUDIT[Audit Logger]
    end
    subgraph RUNTIME[Native Runtime]
        FS[filesystem]:::tool
        PROC[process / app_launcher]:::tool
        UIA[ui_automation / input]:::tool
        BROWSER[browser]:::tool
        SYS[system_info / scheduler / clipboard]:::tool
    end
    subgraph HOME[Smart Home]
        SHCORE[Smart Home Core]
        GATEWAY[Home Gateway]
        HUBS[Home Assistant · Matter · MQTT · hubs]
    end
    subgraph INTEROP[Agent Interop]
        MCP[MCP client/server]
        AGUI[AG-UI events]
        REST[REST / OpenAPI / webhooks]
        ADAPTERS[Adaptadores Muse · OpenBot · Dots]
    end
    UI --> INTENT --> PLANNER --> POLICY
    PLANNER --> PROVIDER
    PLANNER --> MEMORY
    POLICY --> REGISTRY --> ORCH
    ORCH --> RUNTIME
    ORCH --> SHCORE --> GATEWAY --> HUBS
    ORCH --> INTEROP
    ORCH --> VERIFY --> AUDIT
    VERIFY --> APPROVAL
    CORE --> DB[(SQLite local)]
    GATEWAY -. canal seguro de saída .-> BROKER[Broker remoto opcional]
    UI -. fora de casa .-> BROKER
    classDef tool fill:#F5F5F7,stroke:#86868B;
```

Regras de fronteira:

- A UI nunca executa ação diretamente; ela emite intenções e exibe eventos.
- O modelo de IA nunca recebe credenciais, caminhos irrestritos ou acesso ao
  SO; ele recebe descrições de ferramentas e devolve propostas estruturadas.
- Toda execução passa por: schema validado → política → (aprovação) →
  execução → verificação → auditoria.
- Conteúdo externo (web, documentos, mensagens de outros agentes, plugins) é
  dado não confiável, nunca instrução com autoridade.

## 2. Gateway residencial e controle remoto

```mermaid
sequenceDiagram
    participant App as App (fora de casa)
    participant Broker as Broker remoto
    participant GW as Home Gateway (em casa)
    participant HA as Home Assistant / hub
    participant Dev as Dispositivo
    GW->>Broker: conexão de saída autenticada (mTLS / chave do dispositivo)
    App->>Broker: comando assinado (escopo, validade, nonce)
    Broker->>GW: entrega pelo canal já aberto
    GW->>GW: valida identidade, escopo, expiração e anti-replay
    alt ação crítica (fechadura, alarme, câmera)
        GW-->>App: exige confirmação específica / autenticação reforçada
    end
    GW->>HA: executa pela integração local
    HA->>Dev: comando
    Dev-->>HA: estado real
    HA-->>GW: estado confirmado
    GW-->>Broker: resultado verificado
    Broker-->>App: "apagado e confirmado" ou falha explícita
```

Decisões:

- **Sem portas abertas em casa**: o gateway inicia a conexão de saída.
- **Comandos assinados e com validade curta**, nonce anti-replay e escopo por
  dispositivo/categoria.
- **Estado real ou falha**: nunca "comando enviado" disfarçado de sucesso.
- **Offline local**: automações locais continuam sem internet; remoto degrada
  com mensagem clara.
- **Revogação imediata** de gateway, celular ou agente externo.
- O broker vê metadados de roteamento; o conteúdo do comando deve ser
  protegido de ponta a ponta sempre que a arquitetura permitir, e a opção de
  broker auto-hospedado faz parte do desenho.

## 3. Interoperabilidade entre agentes

```mermaid
flowchart LR
    subgraph AF[AGENTFLOW]
        POLICY[Policy Engine]
        CAP[Registro de capacidades]
        DELEG[Delegação e acompanhamento]
    end
    POLICY --> CAP
    DELEG --> MCP[MCP<br/>ferramentas]
    DELEG --> AGUI[AG-UI<br/>eventos para a interface]
    DELEG --> REST[REST / OpenAPI / webhooks]
    MCP --> EXT[Agentes e ferramentas externas]
    AGUI --> EXT
    REST --> EXT
    EXT -. proposta, nunca ordem .-> POLICY
```

Um agente externo recebe acesso **ferramenta por ferramenta**, com escopo e
validade. Nenhuma instrução externa eleva permissões. Detalhes e status de
cada integração no documento 04.

## 4. Fluxo de permissão

```mermaid
flowchart TD
    A[Proposta de ação] --> B{Schema válido?}
    B -- não --> R[Rejeitar e auditar]
    B -- sim --> C{Política permite?}
    C -- proibido --> R
    C -- exige aprovação --> D[Mostrar ação, recurso, escopo e consequência]
    D -- usuário nega --> R
    D -- usuário aprova --> E[Executar]
    C -- permitido --> E
    E --> F{Verificação confirma?}
    F -- sim --> G[Concluir e auditar]
    F -- não --> H[Falha explícita, rollback quando aplicável, auditar]
```

## 5. Contratos centrais (a especificar na Fase 1)

| Contrato | Campos essenciais |
| --- | --- |
| `ToolManifest` | id, versão, descrição, schema de entrada/saída, plataformas, nível de risco, permissões exigidas, idempotência, verificação |
| `PermissionGrant` | sujeito, ferramenta, recurso, escopo, finalidade, validade, revogação |
| `Task` / `TaskStep` | objetivo, plano, estado (proposto, aguardando aprovação, executando, verificado, falhou, cancelado), evidências |
| `ApprovalRequest` | ação exata, consequência, recurso, validade da aprovação |
| `DeviceCapability` | categoria, comandos, atributos, estado, fonte da verdade, última confirmação |
| `CommandEnvelope` | emissor, destino, escopo, nonce, expiração, assinatura |
| `AgentCapability` | identidade, ferramentas oferecidas/aceitas, protocolos, limites |
| `AuditEvent` | quem, o quê, quando, decisão de política, resultado verificado |

Estados de tarefa são uma máquina de estados explícita; transições inválidas
são erro, não silêncio.

## 6. Dados

SQLite local é a fonte primária. Entidades previstas: `profiles`, `devices`,
`homes`, `rooms`, `smart_devices`, `device_capabilities`, `device_states`,
`automations`, `scenes`, `conversations`, `messages`, `tasks`, `task_steps`,
`tool_registry`, `agent_connections`, `agent_capabilities`, `permissions`,
`approvals`, `audit_logs`, `memory_items`, `integrations`,
`gateway_registry`, `gateway_events`, `scheduled_tasks`, `sync_queue`,
`agent_settings`.

Segredos **não** ficam no SQLite em texto puro: cofre do sistema operacional
(Keychain, Credential Manager, Secret Service) ou cofre criptografado com
chave derivada e bloqueio. Sincronização remota é seletiva, criptografada e
nunca inclui credenciais, tela, gravações ou memória sensível por padrão.

## 7. Stack e justificativas

| Escolha | Por quê | Risco / alternativa |
| --- | --- | --- |
| Tauri 2 + Rust | Binário leve, núcleo seguro, desktop e mobile no mesmo projeto, plugins Kotlin/Swift | Ecossistema mobile mais novo que o desktop; validar cada plugin por plataforma |
| React + TypeScript | Comunidade ampla, reaproveita design system | WebView varia por SO; testes visuais por plataforma |
| SQLite | Local-first, embutido, migrações versionadas | Sync multi-dispositivo exige desenho próprio (fila + conflitos) |
| Serviços remotos atrás de contratos | Evita aprisionamento a Supabase/Vercel | Mais trabalho inicial que usar o SaaS direto |
| WASM para plugins (avaliar) | Sandbox real para código de terceiros | Nem toda ferramenta cabe em WASM; processos isolados como alternativa |

Decisões formais em [`../decisions/`](../decisions/).
