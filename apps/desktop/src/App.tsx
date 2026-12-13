import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface FoundationStatus {
  appVersion: string;
  phase: string;
  schemaVersion: number;
  coreReady: boolean;
}

interface ProviderConfigView { baseUrl: string; model: string; hasKey: boolean }
interface PendingPlan {
  taskId: string; approvalId: string; objective: string;
  assistantText: string | null; toolId: string; resource: string;
  consequence: string; decision: string;
}
interface FileEntry { name: string; isDir: boolean; sizeBytes: number | null }
interface ExecutionReport {
  taskId: string; toolId: string;
  result: { path?: string; entries?: FileEntry[]; truncated?: boolean; verifiedCount?: number; content?: string; summary?: string; bytesWritten?: number; backup?: string | null };
  audit: { id: string; actor: string; action: string; decision: string; outcome: string }[];
}

type LoadState =
  | { kind: "loading" }
  | { kind: "ready"; status: FoundationStatus }
  | { kind: "browser" }
  | { kind: "error"; message: string };

const ROADMAP = [
  { phase: "Fase 0", label: "Auditoria e planejamento", state: "concluída" },
  { phase: "Fase 1", label: "Fundação: monorepo, contratos, SQLite, UI base", state: "concluída" },
  { phase: "Fase 2", label: "Provedor de IA, planner e primeira ferramenta real", state: "concluída" },
  { phase: "Fase 5", label: "Assistente: chat, voz por botão, rotinas e notificações", state: "concluída" },
  { phase: "Fase 6", label: "Casa inteligente local com Home Assistant", state: "concluída" },
  { phase: "Fase 7", label: "Controle remoto seguro com gateway", state: "concluída" },
  { phase: "Fases 8–10", label: "Interoperabilidade, mobile, plugins e sync", state: "em andamento" },
  { phase: "Fase 5", label: "Assistente por voz e texto", state: "planejada" },
  { phase: "Fase 6–7", label: "Casa inteligente e controle remoto seguro", state: "planejada" },
  { phase: "Fase 8", label: "Interoperabilidade MCP, AG-UI, Muse, OpenBot e Dots", state: "planejada" },
] as const;

/**
 * Tela inicial da fundação (Fase 1).
 *
 * Honestidade de produto: esta tela mostra o estado real do núcleo local e
 * o roadmap. Nenhum botão aqui finge executar tarefa, controlar dispositivo
 * ou conversar com IA — isso entra nas fases seguintes, com teste.
 */
type SpeechRecognitionLike = {
  lang: string; interimResults: boolean; continuous: boolean;
  onresult: ((event: { results: { [i: number]: { [j: number]: { transcript: string } } } }) => void) | null;
  onerror: (() => void) | null; onend: (() => void) | null;
  start: () => void; stop: () => void;
};

function speechRecognition(): SpeechRecognitionLike | null {
  const w = window as unknown as Record<string, unknown>;
  const Ctor = (w.SpeechRecognition ?? w.webkitSpeechRecognition) as
    | (new () => SpeechRecognitionLike) | undefined;
  return Ctor ? new Ctor() : null;
}

function speak(text: string) {
  if (!("speechSynthesis" in window)) return;
  const utterance = new SpeechSynthesisUtterance(text);
  utterance.lang = "pt-BR";
  window.speechSynthesis.speak(utterance);
}

export function App() {
  const [load, setLoad] = useState<LoadState>({ kind: "loading" });
  const [provider, setProvider] = useState<ProviderConfigView | null>(null);
  const [baseUrl, setBaseUrl] = useState("https://api.openai.com/v1");
  const [model, setModel] = useState("gpt-4o-mini");
  const [apiKey, setApiKey] = useState("");
  const [objective, setObjective] = useState("Liste os arquivos desta pasta e resuma o que há nela");
  const [folder, setFolder] = useState("");
  const [simulated, setSimulated] = useState(true);
  const [plan, setPlan] = useState<PendingPlan | null>(null);
  const [report, setReport] = useState<ExecutionReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [memory, setMemory] = useState<{ id: string; kind: string; content: string }[]>([]);
  const [memoryText, setMemoryText] = useState("");
  const [killSwitch, setKillSwitch] = useState(false);
  const [chatInput, setChatInput] = useState("");
  const [chatLog, setChatLog] = useState<{ role: string; text: string }[]>([]);
  const [listening, setListening] = useState(false);
  const [speakReplies, setSpeakReplies] = useState(false);
  const [routines, setRoutines] = useState<{ id: string; name: string; objective: string; folder: string; schedule: string; enabled: boolean }[]>([]);
  const [routineName, setRoutineName] = useState("");
  const [tasks, setTasks] = useState<{ id: string; objective: string; state: string }[]>([]);
  const [homeUrl, setHomeUrl] = useState("http://homeassistant.local:8123");
  const [homeToken, setHomeToken] = useState("");
  const [homeVersion, setHomeVersion] = useState<string | null>(null);
  const [devices, setDevices] = useState<{ entityId: string; name: string; domain: string; state: string; available: boolean }[]>([]);
  const [gateway, setGateway] = useState<{ devices: { id: string; name: string; scopes: string[]; revoked: boolean }[]; emergencyLock: boolean; brokerUrl: string } | null>(null);
  const [pairName, setPairName] = useState("");
  const [pairKey, setPairKey] = useState("");
  const [pairControl, setPairControl] = useState(true);
  const [brokerUrl, setBrokerUrl] = useState("");
  const [activity, setActivity] = useState<{ messages: [string, string][]; audit: { id: string; actor: string; action: string; decision: string; outcome: string }[] } | null>(null);

  const refreshPanels = async () => {
    try {
      setMemory(await invoke("list_memory"));
      const data = await invoke<{ messages: [string, string][]; audit: never[]; killSwitch: boolean }>("recent_activity");
      setActivity(data); setKillSwitch(data.killSwitch);
      setRoutines(await invoke("list_routines"));
      setTasks(await invoke("list_tasks"));
    } catch { /* modo navegador */ }
  };

  const run = async (action: () => Promise<void>) => {
    setBusy(true); setNotice(null);
    try { await action(); }
    catch (error) { setNotice(error instanceof Error ? error.message : String(error)); }
    finally { setBusy(false); }
  };

  const saveProvider = () => run(async () => {
    const saved = await invoke<ProviderConfigView>("save_provider_config", {
      baseUrl, model, apiKey: apiKey || null,
    });
    setProvider(saved); setApiKey("");
    setNotice(saved.hasKey ? "Provedor salvo. Chave guardada no cofre do sistema." : "URL e modelo salvos (sem chave).");
  });

  const propose = () => run(async () => {
    setReport(null);
    const pending = await invoke<PendingPlan>("propose_task", {
      objective, folder, useSimulated: simulated,
    });
    setPlan(pending);
  });

  const approve = () => run(async () => {
    const result = await invoke<ExecutionReport>("approve_task", { useSimulated: simulated });
    setReport(result); setPlan(null);
    try { await invoke("notify", { title: "AGENTFLOW", body: "Tarefa executada e verificada." }); } catch { /* notificação opcional */ }
    void refreshPanels();
  });

  const sendChat = (text: string) => run(async () => {
    const message = text.trim();
    if (!message) return;
    setChatLog((log) => [...log, { role: "user", text: message }]);
    setChatInput("");
    const reply = await invoke<string>("chat", { message, useSimulated: simulated });
    setChatLog((log) => [...log, { role: "assistant", text: reply }]);
    if (speakReplies) speak(reply);
  });

  const listen = (target: "chat" | "objective") => {
    const recognition = speechRecognition();
    if (!recognition) {
      setNotice("Reconhecimento de voz não é suportado neste ambiente. Use o texto ou um navegador/desktop compatível.");
      return;
    }
    recognition.lang = "pt-BR";
    recognition.interimResults = false;
    recognition.continuous = false;
    setListening(true);
    recognition.onresult = (event) => {
      const transcript = event.results[0][0].transcript;
      if (target === "chat") void sendChat(transcript);
      else setObjective(transcript);
    };
    recognition.onerror = () => { setListening(false); setNotice("Não consegui ouvir. Verifique o microfone e tente de novo."); };
    recognition.onend = () => setListening(false);
    recognition.start();
  };

  const deny = () => run(async () => {
    await invoke("deny_task");
    setPlan(null); setNotice("Proposta negada. Nada foi executado.");
  });

  useEffect(() => {
    let cancelled = false;
    invoke<FoundationStatus>("foundation_status")
      .then((status) => {
        if (!cancelled) setLoad({ kind: "ready", status });
        return invoke<ProviderConfigView>("get_provider_config");
      })
      .then((config) => {
        if (cancelled || !config) return;
        setProvider(config); setBaseUrl(config.baseUrl); setModel(config.model);
        void refreshPanels();
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        // Fora do Tauri (navegador de desenvolvimento) o comando não existe.
        const message = error instanceof Error ? error.message : String(error);
        if (message.includes("invoke") || message.includes("__TAURI__")) {
          setLoad({ kind: "browser" });
        } else {
          setLoad({ kind: "error", message });
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="shell">
      <aside className="sidebar" aria-label="Navegação principal">
        <div className="brand">
          <span className="brand-mark" aria-hidden="true" />
          <strong>AGENTFLOW</strong>
        </div>
        <nav>
          <span className="nav-item nav-item-active">Central de comando</span>
          <span className="nav-item nav-item-disabled" aria-disabled="true">
            Casa inteligente <em>nesta tela</em>
          </span>
          <span className="nav-item nav-item-disabled" aria-disabled="true">
            Agentes conectados <em>Fase 8</em>
          </span>
          <span className="nav-item nav-item-disabled" aria-disabled="true">
            Permissões e aprovações <em>nesta tela</em>
          </span>
          <span className="nav-item nav-item-disabled" aria-disabled="true">
            Memória e rotinas <em>nesta tela</em>
          </span>
        </nav>
        <p className="sidebar-foot">Seu dispositivo. Seu agente. Seu controle.</p>
      </aside>

      <main className="content">
        <header>
          <h1>Central de comando</h1>
          <p className="subtitle">
            Primeira fatia vertical: o modelo propõe, você aprova, o sistema executa
            dentro do escopo concedido, verifica o resultado e audita.
          </p>
        </header>

        <section className="card" aria-label="Estado do núcleo local">
          <h2>Núcleo local</h2>
          {load.kind === "loading" && <p className="muted">Consultando o núcleo…</p>}
          {load.kind === "browser" && (
            <p className="muted">
              Interface em modo navegador de desenvolvimento. Execute pelo
              aplicativo desktop (Tauri) para consultar o núcleo Rust e o
              banco SQLite local.
            </p>
          )}
          {load.kind === "error" && (
            <p className="error" role="alert">
              Falha ao consultar o núcleo: {load.message}
            </p>
          )}
          {load.kind === "ready" && (
            <dl className="status-grid">
              <div>
                <dt>Versão</dt>
                <dd>{load.status.appVersion}</dd>
              </div>
              <div>
                <dt>Fase</dt>
                <dd>{load.status.phase}</dd>
              </div>
              <div>
                <dt>Banco local (schema)</dt>
                <dd>v{load.status.schemaVersion}</dd>
              </div>
              <div>
                <dt>Agent Core</dt>
                <dd>{load.status.coreReady ? "pronto" : "indisponível"}</dd>
              </div>
            </dl>
          )}
        </section>



        <section className="card" aria-label="Assistente">
          <h2>Assistente</h2>
          <p className="muted">
            Converse por texto ou voz (botão de microfone). O chat não executa
            ferramentas — para agir, peça uma tarefa abaixo e aprove a proposta.
          </p>
          <div className="chat-log" aria-live="polite">
            {chatLog.map((entry, i) => (
              <p key={i} className={entry.role === "user" ? "chat-user" : "chat-assistant"}>
                <strong>{entry.role === "user" ? "Você" : "AGENTFLOW"}:</strong> {entry.text}
              </p>
            ))}
            {chatLog.length === 0 && <p className="muted">Nenhuma conversa ainda nesta sessão.</p>}
          </div>
          <div className="form-grid">
            <label>Mensagem
              <input value={chatInput} onChange={(e) => setChatInput(e.target.value)}
                onKeyDown={(e) => { if (e.key === "Enter") void sendChat(chatInput); }}
                placeholder="Ex.: o que você consegue fazer hoje?" />
            </label>
            <label className="check">
              <input type="checkbox" checked={speakReplies} onChange={(e) => setSpeakReplies(e.target.checked)} />
              Ouvir as respostas em voz alta
            </label>
          </div>
          <div className="actions">
            <button className="btn btn-primary" disabled={busy || !chatInput.trim()} onClick={() => void sendChat(chatInput)}>Enviar</button>
            <button className="btn" disabled={busy || listening} onClick={() => listen("chat")}>
              {listening ? "🎙️ Ouvindo…" : "🎙️ Falar"}
            </button>
          </div>
        </section>

        <section className="card" aria-label="Provedor de IA">
          <h2>Provedor de IA</h2>
          <p className="muted">
            Qualquer API compatível com OpenAI (OpenAI, OpenRouter, Ollama local…).
            A chave é sua e fica no cofre do sistema operacional — nunca no banco.
            {provider?.hasKey ? " Chave já guardada no cofre." : " Nenhuma chave guardada ainda."}
          </p>
          <div className="form-grid">
            <label>URL base<input value={baseUrl} onChange={(e) => setBaseUrl(e.target.value)} /></label>
            <label>Modelo<input value={model} onChange={(e) => setModel(e.target.value)} /></label>
            <label>Chave de API<input type="password" value={apiKey} onChange={(e) => setApiKey(e.target.value)} placeholder={provider?.hasKey ? "•••••••• (guardada)" : "cole a sua chave"} autoComplete="off" /></label>
          </div>
          <button className="btn" onClick={saveProvider} disabled={busy}>Salvar provedor</button>
        </section>

        <section className="card" aria-label="Nova tarefa">
          <h2>Nova tarefa</h2>
          <p className="muted">
            O modelo propõe, você aprova, o sistema executa e verifica.
            Primeira ferramenta real: listar arquivos de uma pasta (somente leitura).
          </p>
          <div className="form-grid">
            <label>Objetivo<input value={objective} onChange={(e) => setObjective(e.target.value)} /></label>
            <label>Pasta autorizada<input value={folder} onChange={(e) => setFolder(e.target.value)} placeholder="/home/voce/Downloads" /></label>
            <label className="check">
              <input type="checkbox" checked={simulated} onChange={(e) => setSimulated(e.target.checked)} />
              Usar provedor simulado (sem chave, para testar o fluxo)
            </label>
          </div>
          <div className="actions">
            <button className="btn btn-primary" onClick={propose} disabled={busy || !folder.trim()}>
              Pedir proposta ao agente
            </button>
            <button className="btn" disabled={busy || listening} onClick={() => listen("objective")}>
              {listening ? "🎙️ Ouvindo…" : "🎙️ Ditar objetivo"}
            </button>
          </div>
          {notice && <p className="muted" role="status">{notice}</p>}

          {plan && (
            <div className="approval" role="alertdialog" aria-label="Aprovação necessária">
              <h3>Aprovação necessária</h3>
              {plan.assistantText && <p>{plan.assistantText}</p>}
              <p><strong>Ferramenta:</strong> {plan.toolId} · <strong>Recurso:</strong> {plan.resource}</p>
              <p><strong>Consequência:</strong> {plan.consequence}</p>
              <p className="muted">Decisão da política: {plan.decision}</p>
              <div className="actions">
                <button className="btn btn-primary" onClick={approve} disabled={busy}>Aprovar e executar</button>
                <button className="btn" onClick={deny} disabled={busy}>Negar</button>
                <button className="btn" disabled={busy} onClick={() => run(async () => { await invoke("cancel_task"); setPlan(null); setNotice("Tarefa cancelada. Nada foi executado."); })}>Cancelar tarefa</button>
              </div>
            </div>
          )}

          {report && (
            <div className="result">
              <h3>Resultado verificado</h3>
              <p className="muted">
                {report.result.verifiedCount != null
                  ? `${report.result.verifiedCount} itens em ${report.result.path}`
                  : report.result.bytesWritten != null
                    ? `${report.result.bytesWritten} bytes escritos em ${report.result.path}${report.result.backup ? ` (backup: ${report.result.backup})` : ""}`
                    : report.result.path}
                {report.result.truncated ? " (lista truncada)" : ""} — contagem reverificada após a execução.
              </p>
              <ul className="files">
                {(report.result.entries ?? []).map((entry) => (
                  <li key={entry.name}>
                    <span>{entry.isDir ? "📁" : "📄"} {entry.name}</span>
                    <span className="muted">{entry.sizeBytes != null ? `${entry.sizeBytes} bytes` : "pasta"}</span>
                  </li>
                ))}
              </ul>
              {"summary" in report.result && typeof (report.result as { summary?: unknown }).summary === "string" && (
                <p>{(report.result as { summary: string }).summary}</p>
              )}
              {"content" in report.result && (
                <pre className="file-content">{String((report.result as { content: string }).content).slice(0, 4000)}</pre>
              )}
              <h3>Auditoria</h3>
              <ul className="audit">
                {[...report.audit].reverse().map((event) => (
                  <li key={event.id}>{event.actor} · {event.action} · {event.decision} · {event.outcome}</li>
                ))}
              </ul>
            </div>
          )}
        </section>



        <section className="card" aria-label="Casa inteligente">
          <h2>Casa inteligente</h2>
          <p className="muted">
            Integração local com o Home Assistant. O token de longa duração fica
            no cofre do sistema. Ligar/desligar passa pela sua aprovação e o
            estado real é confirmado depois do comando — nunca presumido.
            Fechaduras e alarmes não são controlados nesta fase.
            {homeVersion ? ` Conectado (Home Assistant ${homeVersion}).` : " Ainda não conectado."}
          </p>
          <div className="form-grid">
            <label>URL do Home Assistant<input value={homeUrl} onChange={(e) => setHomeUrl(e.target.value)} /></label>
            <label>Token de longa duração<input type="password" value={homeToken} onChange={(e) => setHomeToken(e.target.value)} placeholder="cole o token (fica no cofre)" autoComplete="off" /></label>
          </div>
          <div className="actions">
            <button className="btn" disabled={busy} onClick={() => run(async () => {
              const saved = await invoke<{ baseUrl: string; hasToken: boolean; version: string | null }>("save_home_config", { baseUrl: homeUrl, token: homeToken || null });
              setHomeToken(""); setHomeVersion(saved.version);
              setNotice(saved.version ? `Home Assistant conectado (versão ${saved.version}).` : "Configuração salva, mas o Home Assistant não respondeu. Confira URL, rede local e token.");
            })}>Salvar e testar conexão</button>
            <button className="btn" disabled={busy} onClick={() => run(async () => {
              setDevices(await invoke("list_home_devices"));
            })}>Listar dispositivos</button>
          </div>
          <ul className="files">
            {devices.map((device) => (
              <li key={device.entityId}>
                <span>{device.domain === "scene" ? "🎬" : device.state === "on" ? "💡" : "⚪"} {device.name}
                  <span className="muted"> · {device.entityId} · {device.available ? device.state : "indisponível"}</span>
                </span>
                {device.domain === "scene" ? (
                  <button className="btn" disabled={busy || !device.available} onClick={() => run(async () => {
                    setReport(null);
                    setPlan(await invoke<PendingPlan>("propose_home_scene", { entityId: device.entityId }));
                  })}>Ativar</button>
                ) : (
                  <span className="actions">
                    <button className="btn" disabled={busy || !device.available || device.state === "on"} onClick={() => run(async () => {
                      setReport(null);
                      setPlan(await invoke<PendingPlan>("propose_home_action", { entityId: device.entityId, on: true }));
                    })}>Ligar</button>
                    <button className="btn" disabled={busy || !device.available || device.state === "off"} onClick={() => run(async () => {
                      setReport(null);
                      setPlan(await invoke<PendingPlan>("propose_home_action", { entityId: device.entityId, on: false }));
                    })}>Desligar</button>
                  </span>
                )}
              </li>
            ))}
            {devices.length === 0 && <li className="muted">Nenhum dispositivo listado ainda.</li>}
          </ul>
        </section>


        <section className="card" aria-label="Controle remoto">
          <h2>Controle remoto seguro</h2>
          <p className="muted">
            O gateway não abre portas da sua rede: ele busca comandos assinados
            num broker substituível (conexão de saída) e só aceita dispositivos
            pareados, com escopo mínimo, validade de 5 minutos e bloqueio de
            repetição. Comando válido vira proposta aguardando a sua aprovação.
          </p>
          <div className="actions">
            <button className="btn" disabled={busy} onClick={() => run(async () => {
              const view = await invoke<{ devices: { id: string; name: string; scopes: string[]; revoked: boolean }[]; emergencyLock: boolean; brokerUrl: string }>("get_gateway");
              setGateway(view); setBrokerUrl(view.brokerUrl);
            })}>Ver dispositivos pareados</button>
            <button className={gateway?.emergencyLock ? "btn btn-primary" : "btn btn-danger"} disabled={busy} onClick={() => run(async () => {
              setGateway(await invoke("set_emergency_lock", { on: !gateway?.emergencyLock }));
            })}>
              {gateway?.emergencyLock ? "Emergency Lock ATIVO — liberar" : "Ativar Emergency Lock"}
            </button>
          </div>
          <ul className="files">
            {(gateway?.devices ?? []).map((device) => (
              <li key={device.id}>
                <span>{device.revoked ? "🚫" : "📱"} {device.name}
                  <span className="muted"> · {device.scopes.join(", ")}{device.revoked ? " · revogado" : ""}</span>
                </span>
                {!device.revoked && (
                  <button className="btn" disabled={busy} onClick={() => run(async () => {
                    setGateway(await invoke("revoke_device", { id: device.id }));
                  })}>Revogar</button>
                )}
              </li>
            ))}
            {(gateway?.devices ?? []).length === 0 && <li className="muted">Nenhum dispositivo pareado ainda.</li>}
          </ul>
          <div className="form-grid">
            <label>Nome do dispositivo<input value={pairName} onChange={(e) => setPairName(e.target.value)} placeholder="Ex.: Celular" /></label>
            <label>Chave pública do dispositivo (64 hex)<input value={pairKey} onChange={(e) => setPairKey(e.target.value)} placeholder="chave gerada no outro aparelho" autoComplete="off" /></label>
            <label className="check">
              <input type="checkbox" checked={pairControl} onChange={(e) => setPairControl(e.target.checked)} />
              Permitir controlar dispositivos da casa (sem isso, só leitura)
            </label>
            <label>URL do broker<input value={brokerUrl} onChange={(e) => setBrokerUrl(e.target.value)} placeholder="https://seu-broker.exemplo" /></label>
          </div>
          <div className="actions">
            <button className="btn" disabled={busy || !pairName.trim() || pairKey.trim().length !== 64} onClick={() => run(async () => {
              setGateway(await invoke("pair_device", { name: pairName, publicKeyHex: pairKey, allowControl: pairControl, allowCritical: false }));
              setPairName(""); setPairKey("");
              setNotice("Dispositivo pareado. Ações críticas (fechadura/alarme) não foram concedidas.");
            })}>Parear dispositivo</button>
            <button className="btn" disabled={busy || !brokerUrl.trim()} onClick={() => run(async () => {
              const plan = await invoke<PendingPlan | null>("poll_remote_commands", { brokerUrl });
              if (plan) { setReport(null); setPlan(plan); setNotice("Comando remoto verificado aguardando sua aprovação."); }
              else setNotice("Nenhum comando remoto válido pendente.");
            })}>Buscar comandos remotos</button>
          </div>
        </section>


        <section className="card" aria-label="Agentes e interoperabilidade">
          <h2>Agentes e interoperabilidade</h2>
          <p className="muted">
            MCP expõe as ferramentas do AGENTFLOW como propostas aprovaveis —
            agente externo nunca executa direto. Adaptadores sem API pública
            comprovada aparecem como indisponíveis, sem fingir integração.
          </p>
          <div className="actions">
            <button className="btn" disabled={busy} onClick={() => run(async () => {
              const statuses = await invoke<{ name: string; available: boolean; note: string }[]>("adapter_statuses");
              setNotice(statuses.map((a) => `${a.available ? "✅" : "⏳"} ${a.name}: ${a.note}`).join(" · "));
            })}>Ver adaptadores</button>
            <button className="btn" disabled={busy} onClick={() => run(async () => {
              const bundle = await invoke<string>("export_sync");
              setNotice(`Pacote de sync seletiva gerado (${bundle.length} caracteres, sem segredos, com checksum).`);
            })}>Exportar sync seletiva</button>
          </div>
          <p className="muted">
            Plugins de terceiros não herdam permissões: cada capacidade exige
            concessão sua, e capacidade crítica não é concedível a plugin.
            Mobile (Android/iOS) compartilha núcleo e interface via Tauri;
            binário mobile ainda não publicado — ver <code>apps/mobile</code>.
          </p>
        </section>

        <section className="card" aria-label="Memória e segurança">
          <h2>Memória contextual</h2>
          <p className="muted">O que você guardar aqui entra como contexto do agente — como dado, nunca como ordem. Você pode apagar quando quiser.</p>
          <ul className="files">
            {memory.map((item) => (
              <li key={item.id}>
                <span>[{item.kind}] {item.content}</span>
                <button className="btn" disabled={busy} onClick={() => run(async () => { await invoke("delete_memory", { id: item.id }); await refreshPanels(); })}>Apagar</button>
              </li>
            ))}
            {memory.length === 0 && <li className="muted">Nenhuma memória guardada.</li>}
          </ul>
          <div className="form-grid">
            <label>Nova memória<input value={memoryText} onChange={(e) => setMemoryText(e.target.value)} placeholder="Ex.: prefiro resumos curtos em português" /></label>
          </div>
          <div className="actions">
            <button className="btn" disabled={busy || !memoryText.trim()} onClick={() => run(async () => { await invoke("add_memory", { kind: "preferencia", content: memoryText }); setMemoryText(""); await refreshPanels(); })}>Guardar memória</button>
            <button className={killSwitch ? "btn btn-primary" : "btn"} disabled={busy} onClick={() => run(async () => { const on = await invoke<boolean>("set_kill_switch", { on: !killSwitch }); setKillSwitch(on); setNotice(on ? "Kill Switch LIGADO: propostas e execuções bloqueadas." : "Kill Switch desligado."); })}>
              Kill Switch: {killSwitch ? "LIGADO" : "desligado"}
            </button>
          </div>
        </section>

        <section className="card" aria-label="Histórico e auditoria">
          <h2>Histórico e auditoria</h2>
          <button className="btn" disabled={busy} onClick={() => run(refreshPanels)}>Atualizar</button>
          {activity && (
            <>
              <ul className="audit">
                {activity.messages.map(([role, content], i) => (
                  <li key={i}>{role}: {content}</li>
                ))}
              </ul>
              <ul className="audit">
                {activity.audit.map((event) => (
                  <li key={event.id}>{event.actor} · {event.action} · {event.decision} · {event.outcome}</li>
                ))}
              </ul>
            </>
          )}
        </section>


        <section className="card" aria-label="Rotinas e tarefas">
          <h2>Rotinas</h2>
          <p className="muted">Rotina reutiliza objetivo e pasta; executar gera proposta que ainda passa pela sua aprovação.</p>
          <ul className="files">
            {routines.map((routine) => (
              <li key={routine.id}>
                <span>{routine.name} · {routine.schedule} · {routine.objective}</span>
                <span className="actions">
                  <button className="btn" disabled={busy || !routine.enabled} onClick={() => run(async () => { setReport(null); setPlan(await invoke<PendingPlan>("run_routine", { id: routine.id, useSimulated: simulated })); })}>Executar</button>
                  <button className="btn" disabled={busy} onClick={() => run(async () => { setRoutines(await invoke("delete_routine", { id: routine.id })); })}>Apagar</button>
                </span>
              </li>
            ))}
            {routines.length === 0 && <li className="muted">Nenhuma rotina cadastrada.</li>}
          </ul>
          <div className="form-grid">
            <label>Nome da rotina (usa objetivo e pasta acima)<input value={routineName} onChange={(e) => setRoutineName(e.target.value)} placeholder="Ex.: Organizar Downloads" /></label>
          </div>
          <button className="btn" disabled={busy || !routineName.trim() || !folder.trim()} onClick={() => run(async () => {
            setRoutines(await invoke("create_routine", { name: routineName, objective, folder, schedule: "manual" }));
            setRoutineName("");
          })}>Salvar rotina</button>

          <h2 style={{ marginTop: 24 }}>Tarefas recentes</h2>
          <ul className="audit">
            {tasks.map((task) => (
              <li key={task.id}>{task.state} · {task.objective}</li>
            ))}
            {tasks.length === 0 && <li>Nenhuma tarefa ainda.</li>}
          </ul>
        </section>

        <section className="card" aria-label="Roadmap">
          <h2>Roadmap</h2>
          <ul className="roadmap">
            {ROADMAP.map((item) => (
              <li key={item.phase}>
                <span className="roadmap-phase">{item.phase}</span>
                <span className="roadmap-label">{item.label}</span>
                <span className={`chip chip-${item.state === "concluída" ? "done" : item.state === "em andamento" ? "active" : "planned"}`}>
                  {item.state}
                </span>
              </li>
            ))}
          </ul>
        </section>

        <section className="card" aria-label="Princípios">
          <h2>Como o AGENTFLOW vai operar</h2>
          <ul className="principles">
            <li>A IA propõe; o Policy Engine decide; ferramentas registradas executam.</li>
            <li>Nenhuma ação é declarada concluída sem verificação do resultado real.</li>
            <li>Dados primários no seu dispositivo; sincronização opcional e seletiva.</li>
            <li>Ações críticas sempre pedem confirmação específica.</li>
          </ul>
        </section>
      </main>
    </div>
  );
}
