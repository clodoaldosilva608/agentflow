import { useEffect, useRef, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";

/**
 * AGENTFLOW — interface no padrão visual aprovado no Google Stitch
 * (Apple-clean claro; modo voz escuro com globo em gel).
 *
 * Honestidade de produto: nenhum dado fictício do conceito aparece aqui.
 * Tudo que a tela mostra vem dos comandos do núcleo local; onde não há
 * dado real, aparece estado vazio explícito. A IA propõe, você aprova,
 * o sistema executa dentro do escopo, verifica e audita.
 */

interface FoundationStatus {
  appVersion: string;
  phase: string;
  schemaVersion: number;
  coreReady: boolean;
}

interface ProviderProfileView {
  id: string; name: string; provider: string; baseUrl: string;
  model: string; active: boolean; hasKey: boolean;
}
interface SaveProviderResult {
  profiles: ProviderProfileView[]; savedId: string; storage: string;
}
interface SecretStorageStatus { method: string; verified: boolean; detail: string }
interface ProviderPreset {
  id: string; name: string; baseUrl: string; defaultModel: string;
  keyUrl: string; requiresKey: boolean; steps: string[];
}

/* Provedores aceitos: Gemini pela API nativa do Google (as chaves
   novas AQ.… não funcionam no endpoint compatível), os demais pela
   API compatível com OpenAI. Passo a passo e link oficiais. */
const PROVIDER_PRESETS: ProviderPreset[] = [
  {
    id: "gemini", name: "Google Gemini",
    baseUrl: "https://generativelanguage.googleapis.com/v1beta",
    defaultModel: "gemini-3.5-flash-lite",
    keyUrl: "https://aistudio.google.com/apikey", requiresKey: true,
    steps: [
      "Toque em “Gerar chave” para abrir o Google AI Studio e entre com sua conta Google.",
      "Toque em “Create API key” (Criar chave de API) e escolha ou crie um projeto.",
      "Copie a chave gerada (os formatos novos AQ.… e os antigos AIza… são aceitos).",
      "Volte aqui e cole a chave no campo em destaque: o app reconhece o Gemini, configura tudo e testa a conexão sozinho.",
    ],
  },
  {
    id: "openai", name: "OpenAI",
    baseUrl: "https://api.openai.com/v1", defaultModel: "gpt-4o-mini",
    keyUrl: "https://platform.openai.com/api-keys", requiresKey: true,
    steps: [
      "Toque em “Gerar chave” para abrir a plataforma da OpenAI e entre na sua conta.",
      "Toque em “Create new secret key”, dê um nome (ex.: AGENTFLOW) e confirme.",
      "Copie a chave na hora — ela só aparece uma vez. É preciso ter créditos na conta.",
      "Volte aqui e cole a chave no campo em destaque: o app reconhece o provedor, configura tudo e testa a conexão sozinho.",
    ],
  },
  {
    id: "anthropic", name: "Anthropic Claude",
    baseUrl: "https://api.anthropic.com/v1/", defaultModel: "claude-sonnet-4-5",
    keyUrl: "https://console.anthropic.com/settings/keys", requiresKey: true,
    steps: [
      "Toque em “Gerar chave” para abrir o Console da Anthropic e entre na sua conta.",
      "Em “API Keys”, toque em “Create Key”, dê um nome (ex.: AGENTFLOW) e confirme.",
      "Copie a chave gerada (é preciso ter créditos na conta).",
      "Volte aqui e cole a chave no campo em destaque: o app reconhece o provedor, configura tudo e testa a conexão sozinho.",
    ],
  },
  {
    id: "openrouter", name: "OpenRouter",
    baseUrl: "https://openrouter.ai/api/v1", defaultModel: "openai/gpt-4o-mini",
    keyUrl: "https://openrouter.ai/keys", requiresKey: true,
    steps: [
      "Toque em “Gerar chave” para abrir o OpenRouter e entre na sua conta.",
      "Toque em “Create Key”, dê um nome (ex.: AGENTFLOW) e confirme.",
      "Copie a chave gerada. Com uma chave só você acessa vários modelos.",
      "Volte aqui e cole a chave no campo em destaque: o app reconhece o provedor, configura tudo e testa a conexão sozinho.",
    ],
  },
  {
    id: "groq", name: "Groq",
    baseUrl: "https://api.groq.com/openai/v1", defaultModel: "llama-3.3-70b-versatile",
    keyUrl: "https://console.groq.com/keys", requiresKey: true,
    steps: [
      "Toque em “Gerar chave” para abrir o Console da Groq e entre na sua conta.",
      "Toque em “Create API Key”, dê um nome (ex.: AGENTFLOW) e confirme.",
      "Copie a chave gerada (ela começa com gsk_).",
      "Volte aqui e cole a chave no campo em destaque: o app reconhece a Groq, configura tudo e testa a conexão sozinho.",
    ],
  },
  {
    id: "ollama", name: "Ollama (local)",
    baseUrl: "http://localhost:11434/v1", defaultModel: "llama3.2",
    keyUrl: "https://ollama.com/download", requiresKey: false,
    steps: [
      "Toque em “Baixar o Ollama”, instale no computador e abra o programa.",
      "Baixe um modelo, por exemplo: ollama pull llama3.2",
      "Aqui não precisa de chave: é o modelo rodando no seu próprio aparelho.",
      "Toque em Salvar e testar com o Ollama aberto.",
    ],
  },
  {
    id: "custom", name: "Personalizado",
    baseUrl: "", defaultModel: "",
    keyUrl: "", requiresKey: true,
    steps: [
      "Use qualquer serviço com API compatível com OpenAI (chat completions).",
      "Gere a chave no painel do serviço escolhido e copie.",
      "Preencha a URL base (terminando em /v1, em geral), o modelo e cole a chave.",
      "Toque em Salvar e testar para confirmar a conexão.",
    ],
  },
];
/* Reconhece o provedor pelo formato da chave colada (espelho da função
   pura em crates/ai-provider). null = desconhecido: não bloqueia, mantém
   o provedor selecionado/personalizado. */
function detectProviderFromKey(raw: string): string | null {
  const key = raw.trim();
  if (key.startsWith("AQ.") || key.startsWith("AIza")) return "gemini";
  if (key.startsWith("sk-ant-")) return "anthropic";
  if (key.startsWith("sk-or-")) return "openrouter";
  if (key.startsWith("gsk_")) return "groq";
  if (key.startsWith("sk-")) return "openai";
  return null;
}

interface HomeConfigView { baseUrl: string; hasToken: boolean; version: string | null }
interface PendingPlan {
  taskId: string; approvalId: string; objective: string;
  assistantText: string | null; toolId: string; resource: string;
  consequence: string; decision: string;
}
interface FileEntry { name: string; isDir: boolean; sizeBytes: number | null }
interface ExecutionReport {
  taskId: string; toolId: string;
  result: { path?: string; entries?: FileEntry[]; truncated?: boolean; verifiedCount?: number; content?: string; summary?: string; bytesWritten?: number; opened?: string; backup?: string | null; embedUrl?: string; externalUrl?: string; title?: string; mode?: string; note?: string; query?: string };
  audit: { id: string; actor: string; action: string; decision: string; outcome: string }[];
}
interface Device { entityId: string; name: string; domain: string; state: string; available: boolean }
interface ExecutionView {
  title: string; url: string; externalUrl: string;
  status: "loading" | "loaded"; reloadKey: number;
  mode: "iframe" | "search" | "start"; query?: string;
}
interface SpeechAudio { audioBase64: string; mimeType: string }
interface GatewayView {
  devices: { id: string; name: string; scopes: string[]; revoked: boolean }[];
  emergencyLock: boolean; brokerUrl: string;
}
interface AdapterStatus { name: string; available: boolean; note: string }

type LoadState =
  | { kind: "loading" }
  | { kind: "ready"; status: FoundationStatus }
  | { kind: "browser" }
  | { kind: "error"; message: string };

type Screen =
  | "dashboard" | "chat" | "voice" | "home" | "approvals"
  | "agents" | "memory" | "gateway" | "settings" | "more";

const ROADMAP = [
  { phase: "Fase 0", label: "Auditoria e planejamento", state: "concluída" },
  { phase: "Fase 1", label: "Fundação: monorepo, contratos, SQLite, UI base", state: "concluída" },
  { phase: "Fase 2", label: "Provedor de IA, planner e ferramentas reais com aprovação", state: "concluída" },
  { phase: "Fases 3–4", label: "Ferramentas locais e segurança (cofre, auditoria, Kill Switch)", state: "concluída" },
  { phase: "Fase 5", label: "Assistente: chat, voz por botão, rotinas e notificações", state: "concluída" },
  { phase: "Fase 6", label: "Casa inteligente local com Home Assistant", state: "concluída" },
  { phase: "Fase 7", label: "Controle remoto seguro com gateway assinado", state: "concluída" },
  { phase: "Fases 8–10", label: "Interoperabilidade, mobile, plugins e sync seletiva", state: "concluída" },
  { phase: "Fases 11–12", label: "Homologação e release (assinatura pendente de certificados)", state: "concluída" },
] as const;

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

/* Gravação de voz real: o WebView Android não transcreve sozinho,
   então o app captura o microfone (Web Audio), monta um WAV mono
   16 kHz e manda transcrever no provedor (Gemini). */
function encodeWavBase64(chunks: Float32Array[], sampleRate: number): string {
  const total = chunks.reduce((sum, chunk) => sum + chunk.length, 0);
  const merged = new Float32Array(total);
  let offset = 0;
  for (const chunk of chunks) { merged.set(chunk, offset); offset += chunk.length; }
  const targetRate = 16000;
  const ratio = sampleRate / targetRate;
  const outLength = Math.floor(merged.length / ratio);
  const pcm = new Int16Array(outLength);
  for (let i = 0; i < outLength; i += 1) {
    const start = Math.floor(i * ratio);
    const end = Math.min(merged.length, Math.floor((i + 1) * ratio));
    let sum = 0;
    for (let j = start; j < end; j += 1) sum += merged[j];
    const sample = Math.max(-1, Math.min(1, sum / Math.max(1, end - start)));
    pcm[i] = Math.round(sample * 32767);
  }
  const buffer = new ArrayBuffer(44 + pcm.length * 2);
  const view = new DataView(buffer);
  const writeText = (pos: number, text: string) => {
    for (let i = 0; i < text.length; i += 1) view.setUint8(pos + i, text.charCodeAt(i));
  };
  writeText(0, "RIFF"); view.setUint32(4, 36 + pcm.length * 2, true);
  writeText(8, "WAVE"); writeText(12, "fmt ");
  view.setUint32(16, 16, true); view.setUint16(20, 1, true);
  view.setUint16(22, 1, true); view.setUint32(24, targetRate, true);
  view.setUint32(28, targetRate * 2, true); view.setUint16(32, 2, true);
  view.setUint16(34, 16, true); writeText(36, "data");
  view.setUint32(40, pcm.length * 2, true);
  pcm.forEach((sample, i) => view.setInt16(44 + i * 2, sample, true));
  return bytesToBase64(new Uint8Array(buffer));
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = "";
  const step = 0x8000;
  for (let i = 0; i < bytes.length; i += step) {
    binary += String.fromCharCode(...bytes.subarray(i, i + step));
  }
  return btoa(binary);
}

let speakingListener: ((speaking: boolean) => void) | null = null;

function speakFallback(text: string) {
  if (!("speechSynthesis" in window)) return;
  const utterance = new SpeechSynthesisUtterance(text);
  utterance.lang = "pt-BR";
  utterance.onstart = () => speakingListener?.(true);
  utterance.onend = () => speakingListener?.(false);
  utterance.onerror = () => speakingListener?.(false);
  window.speechSynthesis.speak(utterance);
}

function greeting(): string {
  const hour = new Date().getHours();
  if (hour < 6) return "Boa madrugada";
  if (hour < 12) return "Bom dia";
  if (hour < 18) return "Boa tarde";
  return "Boa noite";
}

/* Ícones SVG inline simples (traço, estilo SF Symbols). */
function Icon({ d, size = 22 }: { d: string; size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true"
      stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
      <path d={d} />
    </svg>
  );
}
const ICONS = {
  dashboard: "M4 4h7v7H4zM13 4h7v4h-7zM13 10h7v10h-7zM4 13h7v7H4z",
  chat: "M21 12a8 8 0 0 1-8 8H4l2-3a8 8 0 1 1 15-5z",
  voice: "M4 10v4M8 7v10M12 4v16M16 7v10M20 10v4",
  home: "M3 11l9-8 9 8M5 10v10h14V10M10 20v-6h4v6",
  shield: "M12 3l7 3v6c0 4-3 7-7 9-4-2-7-5-7-9V6zM9 12l2 2 4-4",
  agents: "M8 12a4 4 0 1 0 8 0 4 4 0 0 0-8 0zM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2",
  memory: "M12 3a7 7 0 0 1 7 7c0 2-1 3-2 4v4a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2v-4C6 13 5 12 5 10a7 7 0 0 1 7-7z",
  devices: "M4 5h16v11H4zM2 20h20",
  settings: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M19.1 4.9L17 7M7 17l-2.1 2.1",
  more: "M5 12h.01M12 12h.01M19 12h.01",
  mic: "M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM5 11a7 7 0 0 0 14 0M12 18v3",
  send: "M12 19V5M5 12l7-7 7 7",
  plus: "M12 5v14M5 12h14",
  bulb: "M9 18h6M10 21h4M12 3a6 6 0 0 1 3.5 10.9c-.7.5-1 1.3-1 2.1h-5c0-.8-.3-1.6-1-2.1A6 6 0 0 1 12 3z",
  scene: "M12 3v2M5.6 5.6l1.4 1.4M18.4 5.6L17 7M3 18h18M6 18a6 6 0 0 1 12 0",
  fan: "M12 12h.01M12 12c-1-3 0-7 3-8 2 2 0 6-3 8zM12 12c3-1 7 0 8 3-2 2-6 0-8-3zM12 12c1 3 0 7-3 8-2-2 0-6 3-8zM12 12c-3 1-7 0-8-3 2-2 6 0 8 3z",
  plug: "M9 3v6M15 3v6M6 9h12v3a6 6 0 0 1-12 0zM12 18v3",
} as const;

function deviceIcon(domain: string): string {
  if (domain === "scene") return ICONS.scene;
  if (domain === "fan") return ICONS.fan;
  if (domain === "switch" || domain === "input_boolean") return ICONS.plug;
  return ICONS.bulb;
}

interface WebSearchResult {
  query: string; answer: string | null;
  sources: { title: string; url: string }[]; engine: string;
}

/* Resultados de busca executados pelo núcleo e mostrados dentro do
   app (buscadores bloqueiam iframe). Tocar numa fonte abre a página
   no mini navegador. */
function SearchResults({ query, simulated, onOpen, onStatus }: {
  query: string; simulated: boolean;
  onOpen: (url: string, title: string) => void;
  onStatus: (status: "loading" | "loaded") => void;
}) {
  const [result, setResult] = useState<WebSearchResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    onStatus("loading");
    invoke<WebSearchResult>("web_search", { query, useSimulated: simulated })
      .then((data) => { if (!cancelled) { setResult(data); onStatus("loaded"); } })
      .catch((err: unknown) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : String(err));
          onStatus("loaded");
        }
      });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [query]);
  if (error) {
    return (
      <div className="execution-body">
        <p className="banner banner-error" role="alert">
          A busca dentro do app falhou: {error.slice(0, 200)}. Toque em
          “Abrir fora” para pesquisar no navegador do aparelho.
        </p>
      </div>
    );
  }
  if (!result) {
    return <div className="execution-body"><p className="muted">Buscando “{query}” dentro do AGENTFLOW…</p></div>;
  }
  return (
    <div className="execution-body">
      <p className="muted small">Resultados de {result.engine} · executado dentro do app</p>
      {result.answer && <p className="search-answer">{result.answer}</p>}
      {result.sources.length === 0 && !result.answer && (
        <p className="muted">
          Sem resultado direto para “{query}”. Toque em “Abrir fora” para a
          busca completa no navegador do aparelho.
        </p>
      )}
      <ul className="search-sources">
        {result.sources.map((source) => (
          <li key={source.url}>
            <button className="search-source" onClick={() => onOpen(source.url, source.title)}>
              <strong>{source.title}</strong>
              <span className="muted small">{source.url}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

/* Página inicial do mini navegador ("abre meu navegador"). */
function BrowserStart({ onSearch }: { onSearch: (query: string) => void }) {
  const [term, setTerm] = useState("");
  return (
    <div className="execution-body execution-start">
      <h2>Mini navegador do AGENTFLOW</h2>
      <p className="muted">
        Pesquise sem sair do app: os resultados aparecem aqui dentro.
        Sites abrem nesta tela; se um site bloquear a incorporação,
        “Abrir fora” leva ao navegador do aparelho.
      </p>
      <div className="composer">
        <input value={term} onChange={(e) => setTerm(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter" && term.trim()) onSearch(term.trim()); }}
          placeholder="Pesquisar na web…" aria-label="Pesquisar na web" />
        <button className="send-btn" aria-label="Pesquisar" disabled={!term.trim()}
          onClick={() => onSearch(term.trim())}>
          <Icon d={ICONS.send} size={20} />
        </button>
      </div>
    </div>
  );
}

export function App() {
  const [screen, setScreen] = useState<Screen>(
    () => (typeof window !== "undefined" && window.innerWidth < 860 ? "chat" : "dashboard"),
  );
  const [load, setLoad] = useState<LoadState>({ kind: "loading" });
  const [profiles, setProfiles] = useState<ProviderProfileView[]>([]);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [presetId, setPresetId] = useState("gemini");
  const [profileName, setProfileName] = useState("Google Gemini");
  const [baseUrl, setBaseUrl] = useState(PROVIDER_PRESETS[0].baseUrl);
  const [model, setModel] = useState(PROVIDER_PRESETS[0].defaultModel);
  const [apiKey, setApiKey] = useState("");
  const [quickKey, setQuickKey] = useState("");
  const [makeActive, setMakeActive] = useState(true);
  const [testResult, setTestResult] = useState<string | null>(null);
  const [storageStatus, setStorageStatus] = useState<SecretStorageStatus | null>(null);
  const [objective, setObjective] = useState("Liste os arquivos desta pasta e resuma o que há nela");
  const [folder, setFolder] = useState("");
  const [simulated, setSimulated] = useState(true);
  const [showTask, setShowTask] = useState(false);
  const [plan, setPlan] = useState<PendingPlan | null>(null);
  const [report, setReport] = useState<ExecutionReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [memory, setMemory] = useState<{ id: string; kind: string; content: string }[]>([]);
  const [memoryText, setMemoryText] = useState("");
  const [killSwitch, setKillSwitch] = useState(false);
  const [chatInput, setChatInput] = useState("");
  const [chatLog, setChatLog] = useState<{ role: string; text: string }[]>([]);
  const [voicePhase, setVoicePhase] = useState<"idle" | "recording" | "transcribing">("idle");
  const listening = voicePhase === "recording";
  const [transcript, setTranscript] = useState<string | null>(null);
  const [speaking, setSpeaking] = useState(false);
  const [micLive, setMicLive] = useState(false);
  const [execution, setExecution] = useState<ExecutionView | null>(null);
  const orbRef = useRef<HTMLDivElement | null>(null);
  const meterRef = useRef<{ stream: MediaStream; ctx: AudioContext; raf: number } | null>(null);
  const recognitionRef = useRef<SpeechRecognitionLike | null>(null);
  const recordingRef = useRef<{
    target: "chat" | "objective";
    chunks: Float32Array[];
    sampleRate: number;
    processor: ScriptProcessorNode | null;
    recorder: MediaRecorder | null;
    recorded: Blob[];
    timer: number;
  } | null>(null);
  const audioRef = useRef<HTMLAudioElement | null>(null);
  const frameRef = useRef<HTMLIFrameElement | null>(null);
  const [speakReplies, setSpeakReplies] = useState(true);
  const [routines, setRoutines] = useState<{ id: string; name: string; objective: string; folder: string; schedule: string; enabled: boolean }[]>([]);
  const [routineName, setRoutineName] = useState("");
  const [tasks, setTasks] = useState<{ id: string; objective: string; state: string }[]>([]);
  const [homeUrl, setHomeUrl] = useState("http://homeassistant.local:8123");
  const [homeToken, setHomeToken] = useState("");
  const [homeVersion, setHomeVersion] = useState<string | null>(null);
  const [homeHasToken, setHomeHasToken] = useState(false);
  const [showHomeConfig, setShowHomeConfig] = useState(false);
  const [devices, setDevices] = useState<Device[]>([]);
  const [gateway, setGateway] = useState<GatewayView | null>(null);
  const [pairName, setPairName] = useState("");
  const [pairKey, setPairKey] = useState("");
  const [pairControl, setPairControl] = useState(true);
  const [brokerUrl, setBrokerUrl] = useState("");
  const [adapters, setAdapters] = useState<AdapterStatus[]>([]);
  const [activity, setActivity] = useState<{ messages: [string, string][]; audit: { id: string; actor: string; action: string; decision: string; outcome: string }[] } | null>(null);

  const refreshPanels = async () => {
    try {
      setMemory(await invoke("list_memory"));
      const data = await invoke<{ messages: [string, string][]; audit: never[]; killSwitch: boolean }>("recent_activity");
      setActivity(data); setKillSwitch(data.killSwitch);
      setRoutines(await invoke("list_routines"));
      setTasks(await invoke("list_tasks"));
    } catch { /* modo navegador */ }
    try {
      const home = await invoke<HomeConfigView>("get_home_config");
      setHomeUrl(home.baseUrl); setHomeVersion(home.version); setHomeHasToken(home.hasToken);
      if (home.version) setDevices(await invoke("list_home_devices"));
    } catch { /* Home Assistant ainda não configurado */ }
    try {
      const view = await invoke<GatewayView>("get_gateway");
      setGateway(view); setBrokerUrl(view.brokerUrl);
    } catch { /* modo navegador */ }
    try {
      setAdapters(await invoke<AdapterStatus[]>("adapter_statuses"));
    } catch { /* modo navegador */ }
  };

  const run = async (action: () => Promise<void>) => {
    setBusy(true); setNotice(null);
    try { await action(); }
    catch (error) { setNotice(error instanceof Error ? error.message : String(error)); }
    finally { setBusy(false); }
  };

  const preset = PROVIDER_PRESETS.find((p) => p.id === presetId) ?? PROVIDER_PRESETS[0];
  const activeProfile = profiles.find((p) => p.active) ?? profiles[0] ?? null;

  const choosePreset = (id: string) => {
    const chosen = PROVIDER_PRESETS.find((p) => p.id === id) ?? PROVIDER_PRESETS[0];
    setPresetId(chosen.id);
    if (!editingId) setProfileName(chosen.name);
    setBaseUrl(chosen.baseUrl);
    setModel(chosen.defaultModel);
  };

  const newProfile = () => {
    setEditingId(null); setApiKey(""); setTestResult(null);
    choosePreset("gemini");
  };

  const editProfile = (profile: ProviderProfileView) => {
    setEditingId(profile.id);
    setPresetId(PROVIDER_PRESETS.some((p) => p.id === profile.provider) ? profile.provider : "custom");
    setProfileName(profile.name);
    setBaseUrl(profile.baseUrl);
    setModel(profile.model);
    setApiKey("");
    setTestResult(null);
  };

  const detectedQuick = detectProviderFromKey(quickKey);
  const detectedForm = detectProviderFromKey(apiKey);

  /* Colar a chave no formulário manual também reconhece e configura. */
  const handleApiKeyChange = (value: string) => {
    setApiKey(value);
    const detected = detectProviderFromKey(value);
    if (detected && detected !== presetId) choosePreset(detected);
  };

  const testSavedProfile = async (profile: ProviderProfileView): Promise<boolean> => {
    setTestResult(`Salvo — chave guardada em ${profile.name}. Testando a conexão (${profile.model})…`);
    try {
      const message = await invoke<string>("test_provider_profile", { id: profile.id });
      setTestResult(`✅ ${message}`);
      if (profile.active) setSimulated(false);
      return true;
    } catch (error) {
      const raw = error instanceof Error ? error.message : String(error);
      const message = raw.length > 240 ? `${raw.slice(0, 240)}…` : raw;
      const hint = profile.provider === "gemini"
        ? " Confira se a chave foi copiada inteira (sem espaços no meio) e gerada no Google AI Studio — os formatos AQ.… e AIza… são aceitos. Se persistir, gere uma chave nova no AI Studio e cole de novo."
        : " Confira se a chave foi copiada inteira e se a conta do provedor está ativa/com créditos.";
      setTestResult(`⚠️ Perfil salvo, mas o teste falhou: ${message}.${hint}`);
      return false;
    }
  };

  /* Salvar já testa a conexão automaticamente — sem toque separado.
     O backend devolve savedId: testamos o perfil CERTO, sem adivinhar
     pela posição na lista. */
  const saveAndTest = (input: {
    id: string | null; name: string; provider: string;
    baseUrl: string; model: string; key: string;
  }) => run(async () => {
    const result = await invoke<SaveProviderResult>("save_provider_profile", {
      id: input.id, name: input.name, provider: input.provider,
      baseUrl: input.baseUrl, model: input.model,
      apiKey: input.key.trim() || null, activate: makeActive,
    });
    setProfiles(result.profiles);
    setStorageStatus({
      method: result.storage, verified: true,
      detail: "chave gravada e relida com sucesso",
    });
    const current = result.profiles.find((profile) => profile.id === result.savedId);
    if (!current) {
      setTestResult("⚠️ O perfil salvo não foi encontrado na lista. Feche e abra o app e tente de novo.");
      return;
    }
    setEditingId(current.id);
    editProfile(current);
    const ok = await testSavedProfile(current);
    if (ok) {
      // Limpeza segura: duplicados antigos SEM chave do mesmo provedor
      // (sobras de colagens anteriores) saem; com chave, nunca.
      try {
        const cleanup = await invoke<{ profiles: ProviderProfileView[]; removed: number }>(
          "cleanup_keyless_duplicates",
          { provider: current.provider, keepId: current.id },
        );
        if (cleanup.removed > 0) {
          setProfiles(cleanup.profiles);
          setNotice(`${cleanup.removed} perfil(is) duplicado(s) sem chave removido(s).`);
        }
      } catch { /* limpeza é acessória; o salvamento já foi confirmado */ }
    }
  });

  const saveProfile = () => {
    setApiKey("");
    saveAndTest({
      id: editingId, name: profileName, provider: presetId,
      baseUrl, model, key: apiKey,
    });
  };

  /* Fluxo em destaque: colar a chave → reconhecer → configurar → testar.
     Reutiliza o perfil existente do mesmo provedor (o ativo primeiro)
     em vez de criar um duplicado a cada colagem. */
  const saveQuickKey = () => {
    const chosen = PROVIDER_PRESETS.find((presetItem) => presetItem.id === (detectedQuick ?? presetId))
      ?? PROVIDER_PRESETS[0];
    const existing = profiles.find((profile) => profile.provider === chosen.id && profile.active)
      ?? profiles.find((profile) => profile.provider === chosen.id);
    const key = quickKey;
    setQuickKey("");
    saveAndTest({
      id: existing?.id ?? null,
      name: existing?.name ?? chosen.name,
      provider: chosen.id,
      baseUrl: chosen.baseUrl, model: chosen.defaultModel, key,
    });
  };

  const testProfile = (profile: ProviderProfileView) => run(async () => {
    await testSavedProfile(profile);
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
    if (result.result.embedUrl) {
      // Execução visível: mini navegador dentro do próprio app.
      setExecution({
        title: result.result.title ?? "Mini navegador",
        url: result.result.embedUrl,
        externalUrl: result.result.externalUrl ?? result.result.embedUrl,
        status: result.result.mode === "start" ? "loaded" : "loading", reloadKey: 0,
        mode: result.result.mode === "search" ? "search"
          : result.result.mode === "start" ? "start" : "iframe",
        query: result.result.query,
      });
      setChatLog((log) => [...log, {
        role: "assistant",
        text: `Executando no mini navegador dentro do app: ${result.result.title ?? result.result.embedUrl}`,
      }]);
    }
    try { await invoke("notify", { title: "AGENTFLOW", body: "Tarefa executada e verificada." }); } catch { /* notificação opcional */ }
    void refreshPanels();
  });

  const deny = () => run(async () => {
    await invoke("deny_task");
    setPlan(null); setNotice("Proposta negada. Nada foi executado.");
    void refreshPanels();
  });

  const cancel = () => run(async () => {
    await invoke("cancel_task");
    setPlan(null); setNotice("Tarefa cancelada. Nada foi executado.");
    void refreshPanels();
  });

  /* Resposta falada de verdade: Gemini TTS pelo núcleo (chave no
     cofre); se falhar, tenta a voz do aparelho e avisa — o texto
     sempre fica na tela, o chat nunca trava por causa da voz. */
  const speakReply = async (text: string) => {
    audioRef.current?.pause();
    if ("speechSynthesis" in window) window.speechSynthesis.cancel();
    if (!simulated) {
      try {
        const speech = await invoke<SpeechAudio>("synthesize_speech", {
          text, useSimulated: simulated,
        });
        const audio = new Audio(`data:${speech.mimeType};base64,${speech.audioBase64}`);
        audioRef.current = audio;
        audio.onplay = () => setSpeaking(true);
        audio.onended = () => setSpeaking(false);
        audio.onerror = () => setSpeaking(false);
        await audio.play();
        return;
      } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        if (!("speechSynthesis" in window)) {
          setNotice(`Não consegui gerar a voz da resposta (${message.slice(0, 160)}). A resposta está na tela.`);
          setSpeaking(false);
          return;
        }
        setNotice("A voz do provedor falhou; usando a voz do aparelho.");
      }
    }
    if ("speechSynthesis" in window) {
      speakFallback(text);
    } else if (simulated) {
      setNotice("O provedor simulado não fala. Ative um perfil Google Gemini para ouvir as respostas.");
    }
  };

  const sendChat = (text: string, fromVoice = false) => run(async () => {
    const message = text.trim();
    if (!message) return;
    setChatLog((log) => [...log, { role: "user", text: message }]);
    setChatInput("");
    const outcome = await invoke<{ reply: string; plan: PendingPlan | null }>(
      "chat", { message, useSimulated: simulated });
    setChatLog((log) => [...log, { role: "assistant", text: outcome.reply }]);
    if (outcome.plan) { setReport(null); setPlan(outcome.plan); }
    if (speakReplies || fromVoice) void speakReply(outcome.reply);
  });

  const stopMeter = () => {
    const meter = meterRef.current;
    if (!meter) return;
    cancelAnimationFrame(meter.raf);
    meter.stream.getTracks().forEach((track) => track.stop());
    void meter.ctx.close().catch(() => undefined);
    meterRef.current = null;
    setMicLive(false);
    orbRef.current?.style.setProperty("--level", "0");
  };

  /** Reconhecimento do aparelho, quando existe (reserva honesta). */
  const listenWithRecognition = (target: "chat" | "objective"): boolean => {
    const recognition = speechRecognition();
    if (!recognition) return false;
    recognitionRef.current = recognition;
    recognition.lang = "pt-BR";
    recognition.interimResults = false;
    recognition.continuous = false;
    setVoicePhase("recording");
    recognition.onresult = (event) => {
      const text = event.results[0][0].transcript;
      setTranscript(text);
      if (target === "chat") void sendChat(text, true);
      else setObjective(text);
    };
    recognition.onerror = () => {
      setVoicePhase("idle");
      setNotice("Não consegui ouvir. Verifique a permissão de microfone do AGENTFLOW nas configurações do Android e tente de novo.");
    };
    recognition.onend = () => setVoicePhase("idle");
    recognition.start();
    return true;
  };

  /**
   * Botão de voz: grava o microfone de verdade (globo reagindo ao
   * nível), e ao parar transcreve no provedor e envia ao agente.
   */
  const listen = async (target: "chat" | "objective") => {
    if (voicePhase !== "idle") return;
    setNotice(null);
    setTranscript(null);
    if (simulated) {
      if (!listenWithRecognition(target)) {
        setNotice("Voz precisa de um provedor com áudio: ative um perfil Google Gemini com a sua chave em Mais → Provedores de IA. O simulado não ouve nem fala.");
      }
      return;
    }
    let stream: MediaStream;
    try {
      if (!navigator.mediaDevices?.getUserMedia) throw new Error("sem microfone");
      stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    } catch {
      if (!listenWithRecognition(target)) {
        setNotice("Microfone não disponível ou permissão negada. Autorize o microfone do AGENTFLOW nas configurações do Android, ou use o texto.");
      }
      return;
    }
    const ctx = new AudioContext();
    const source = ctx.createMediaStreamSource(stream);
    const analyser = ctx.createAnalyser();
    analyser.fftSize = 512;
    source.connect(analyser);
    const data = new Uint8Array(analyser.fftSize);
    const tick = () => {
      analyser.getByteTimeDomainData(data);
      let sum = 0;
      for (const value of data) {
        const centered = (value - 128) / 128;
        sum += centered * centered;
      }
      const level = Math.min(1, Math.sqrt(sum / data.length) * 4);
      orbRef.current?.style.setProperty("--level", level.toFixed(3));
      if (meterRef.current) meterRef.current.raf = requestAnimationFrame(tick);
    };
    meterRef.current = { stream, ctx, raf: requestAnimationFrame(tick) };
    setMicLive(true);

    const recording: NonNullable<typeof recordingRef.current> = {
      target, chunks: [], sampleRate: ctx.sampleRate,
      processor: null, recorder: null, recorded: [], timer: 0,
    };
    if (typeof ctx.createScriptProcessor === "function") {
      const processor = ctx.createScriptProcessor(4096, 1, 1);
      const mute = ctx.createGain();
      mute.gain.value = 0;
      processor.onaudioprocess = (event) => {
        recording.chunks.push(new Float32Array(event.inputBuffer.getChannelData(0)));
      };
      source.connect(processor);
      processor.connect(mute);
      mute.connect(ctx.destination);
      recording.processor = processor;
    } else if (typeof MediaRecorder !== "undefined") {
      const recorder = new MediaRecorder(stream);
      recorder.ondataavailable = (event) => {
        if (event.data.size > 0) recording.recorded.push(event.data);
      };
      recorder.start();
      recording.recorder = recorder;
    } else {
      stopMeter();
      if (!listenWithRecognition(target)) {
        setNotice("Este aparelho não oferece gravação de áudio no app. Use o texto no Chat.");
      }
      return;
    }
    recording.timer = window.setTimeout(() => { void stopListening(); }, 60_000);
    recordingRef.current = recording;
    setVoicePhase("recording");
  };

  /** Parar: transcreve a gravação e entrega ao agente. */
  const stopListening = async () => {
    if (recognitionRef.current) {
      recognitionRef.current.stop();
      recognitionRef.current = null;
      setVoicePhase("idle");
      return;
    }
    const recording = recordingRef.current;
    if (!recording) { setVoicePhase("idle"); return; }
    recordingRef.current = null;
    window.clearTimeout(recording.timer);
    recording.processor?.disconnect();
    let audioBase64 = "";
    let mimeType = "audio/wav";
    if (recording.recorder) {
      const recorder = recording.recorder;
      const stopped = new Promise<void>((resolve) => { recorder.onstop = () => resolve(); });
      recorder.stop();
      await stopped;
      const blob = new Blob(recording.recorded, { type: recorder.mimeType || "audio/webm" });
      mimeType = blob.type || "audio/webm";
      audioBase64 = bytesToBase64(new Uint8Array(await blob.arrayBuffer()));
    } else {
      audioBase64 = encodeWavBase64(recording.chunks, recording.sampleRate);
    }
    stopMeter();
    setVoicePhase("transcribing");
    try {
      const text = await invoke<string>("transcribe_audio", {
        audioBase64, mimeType, useSimulated: simulated,
      });
      setTranscript(text);
      setVoicePhase("idle");
      if (recording.target === "chat") void sendChat(text, true);
      else setObjective(text);
    } catch (error) {
      setVoicePhase("idle");
      const message = error instanceof Error ? error.message : String(error);
      setNotice(`Não consegui transcrever a sua fala: ${message.slice(0, 200)}`);
    }
  };

  /** Sair da tela no meio da gravação descarta o áudio. */
  const cancelListening = () => {
    recognitionRef.current?.stop();
    recognitionRef.current = null;
    const recording = recordingRef.current;
    if (recording) {
      window.clearTimeout(recording.timer);
      recording.processor?.disconnect();
      try { recording.recorder?.stop(); } catch { /* já parado */ }
      recordingRef.current = null;
    }
    stopMeter();
    setVoicePhase("idle");
  };


  useEffect(() => {
    speakingListener = setSpeaking;
    return () => { speakingListener = null; };
  }, []);

  useEffect(() => {
    if (screen !== "voice" && voicePhase === "recording") cancelListening();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [screen]);

  useEffect(() => {
    let cancelled = false;
    invoke<FoundationStatus>("foundation_status")
      .then((status) => {
        if (!cancelled) setLoad({ kind: "ready", status });
        return invoke<ProviderProfileView[]>("list_provider_profiles");
      })
      .then((saved) => {
        if (cancelled || !saved) return;
        setProfiles(saved);
        void invoke<SecretStorageStatus>("secret_storage_status")
          .then((status) => { if (!cancelled) setStorageStatus(status); })
          .catch(() => { /* diagnóstico acessório */ });
        const active = saved.find((p) => p.active) ?? saved[0];
        if (active) editProfile(active);
        void refreshPanels();
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        const raw = error instanceof Error ? error.message : String(error);
      const message = raw.length > 240 ? `${raw.slice(0, 240)}…` : raw;
        if (message.includes("invoke") || message.includes("__TAURI__")) {
          setLoad({ kind: "browser" });
        } else {
          setLoad({ kind: "error", message });
        }
      });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const coreReady = load.kind === "ready" && load.status.coreReady;
  const scenes = devices.filter((d) => d.domain === "scene");
  const accessories = devices.filter((d) => d.domain !== "scene");
  const lastAssistant = [...chatLog].reverse().find((e) => e.role === "assistant");
  const lastUser = [...chatLog].reverse().find((e) => e.role === "user");

  /* Painel de execução: o mini navegador dentro do próprio app.
     A página carrega de verdade aqui (iframe); site que bloqueia
     incorporação (X-Frame-Options/CSP) fica em branco — a barra
     avisa e oferece abrir fora, sem fingir que carregou. */
  const closeExecution = () => {
    if (execution) {
      setChatLog((log) => [...log, {
        role: "assistant",
        text: `Execução encerrada no mini navegador: ${execution.title}. O resultado e a auditoria estão no cartão acima.`,
      }]);
    }
    setExecution(null);
    setScreen("chat");
  };
  const openExternal = async (url: string) => {
    try {
      await invoke("open_external", { url });
    } catch {
      window.open(url, "_blank", "noreferrer");
    }
  };
  const executionPanel = execution && (
    <div className="execution" role="dialog" aria-label={`Executando: ${execution.title}`}>
      <header className="execution-bar">
        <button className="icon-btn" aria-label="Voltar"
          onClick={() => { try { frameRef.current?.contentWindow?.history.back(); } catch { /* histórico da página */ } }}>
          ‹
        </button>
        <div className="execution-title">
          <strong>{execution.title}</strong>
          <span className="muted small execution-url">{execution.url}</span>
        </div>
        <span className={`chip ${execution.status === "loaded" ? "chip-done" : "chip-wait"}`}>
          {execution.status === "loaded" ? "Carregado" : "Abrindo…"}
        </span>
        <button className="icon-btn" aria-label="Recarregar"
          onClick={() => setExecution({ ...execution, status: "loading", reloadKey: execution.reloadKey + 1 })}>
          ↻
        </button>
        <button className="btn btn-small" onClick={() => void openExternal(execution.externalUrl)}>
          Abrir fora
        </button>
        <button className="icon-btn" aria-label="Fechar execução" onClick={closeExecution}>✕</button>
      </header>
      <div className={`execution-progress ${execution.status === "loading" ? "execution-progress-live" : ""}`} aria-hidden="true" />
      {execution.mode === "search" && execution.query ? (
        <SearchResults
          key={`${execution.query}-${execution.reloadKey}`}
          query={execution.query}
          simulated={simulated}
          onStatus={(status) => setExecution((current) => (current ? { ...current, status } : current))}
          onOpen={(url, title) => setExecution({
            title, url, externalUrl: url, status: "loading", reloadKey: 0, mode: "iframe",
          })}
        />
      ) : execution.mode === "start" ? (
        <BrowserStart onSearch={(query) => setExecution({
          title: `Busca · ${query}`,
          url: `https://www.google.com/search?q=${encodeURIComponent(query)}`,
          externalUrl: `https://www.google.com/search?q=${encodeURIComponent(query)}`,
          status: "loading", reloadKey: 0, mode: "search", query,
        })} />
      ) : (
        <iframe
          key={execution.reloadKey}
          ref={frameRef}
          className="execution-frame"
          title={execution.title}
          src={execution.url}
          sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-popups-to-escape-sandbox"
          allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
          onLoad={() => setExecution((current) => (current ? { ...current, status: "loaded" } : current))}
        />
      )}
      {execution.mode === "iframe" && (
        <p className="execution-hint">
          Executando dentro do AGENTFLOW. Se a página ficar em branco, o site
          bloqueia a incorporação — toque em “Abrir fora” para ver no
          navegador do aparelho.
        </p>
      )}
    </div>
  );

  const approvalCard = plan && (
    <div className="approval" role="alertdialog" aria-label="Aprovação necessária">
      <div className="approval-head">
        <span className="approval-title">Aprovação necessária</span>
        <span className="chip chip-wait">Aguardando aprovação</span>
      </div>
      {plan.assistantText && <p className="approval-text">{plan.assistantText}</p>}
      <div className="approval-tool">
        <span className="mono">{plan.toolId}</span>
        <span className="muted">{plan.resource}</span>
      </div>
      <p><strong>Consequência:</strong> {plan.consequence}</p>
      <p className="muted small">Objetivo: {plan.objective} · Decisão da política: {plan.decision}</p>
      <div className="actions actions-end">
        <button className="btn btn-ghost" onClick={deny} disabled={busy}>Rejeitar</button>
        <button className="btn btn-ghost" onClick={cancel} disabled={busy}>Cancelar</button>
        <button className="btn btn-primary" onClick={approve} disabled={busy}>Aprovar</button>
      </div>
    </div>
  );

  const reportCard = report && (
    <div className="result" aria-label="Resultado verificado">
      <div className="approval-head">
        <span className="approval-title">Resultado verificado</span>
        <span className="chip chip-done">concluída</span>
      </div>
      <p className="muted">
        {report.result.verifiedCount != null
          ? `${report.result.verifiedCount} itens em ${report.result.path}`
          : report.result.bytesWritten != null
            ? `${report.result.bytesWritten} bytes escritos em ${report.result.path}${report.result.backup ? ` (backup: ${report.result.backup})` : ""}`
            : report.result.embedUrl
              ? `Executado no mini navegador dentro do app: ${report.result.title ?? report.result.embedUrl}`
              : typeof report.result.opened === "string"
                ? `Aberto no aplicativo de destino do aparelho: ${report.result.opened}`
              : report.result.path}
        {report.result.truncated ? " (lista truncada)" : ""} — verificado após a execução.
      </p>
      {report.result.embedUrl && !execution && (
        <div className="actions">
          <button className="btn btn-primary" onClick={() => setExecution({
            title: report.result.title ?? "Mini navegador",
            url: report.result.embedUrl!,
            externalUrl: report.result.externalUrl ?? report.result.embedUrl!,
            status: report.result.mode === "start" ? "loaded" : "loading", reloadKey: 0,
            mode: report.result.mode === "search" ? "search"
              : report.result.mode === "start" ? "start" : "iframe",
            query: report.result.query,
          })}>
            Ver execução no mini navegador
          </button>
        </div>
      )}
      {(report.result.entries ?? []).length > 0 && (
        <ul className="files">
          {(report.result.entries ?? []).map((entry) => (
            <li key={entry.name}>
              <span>{entry.isDir ? "📁" : "📄"} {entry.name}</span>
              <span className="muted">{entry.sizeBytes != null ? `${entry.sizeBytes} bytes` : "pasta"}</span>
            </li>
          ))}
        </ul>
      )}
      {typeof report.result.summary === "string" && <p>{report.result.summary}</p>}
      {typeof report.result.content === "string" && (
        <pre className="file-content">{report.result.content.slice(0, 4000)}</pre>
      )}
      {report.audit.length > 0 && (
        <>
          <h3>Auditoria</h3>
          <ul className="audit">
            {[...report.audit].reverse().map((event) => (
              <li key={event.id}>{event.actor} · {event.action} · {event.decision} · {event.outcome}</li>
            ))}
          </ul>
        </>
      )}
    </div>
  );

  const browserNotice = load.kind === "browser" && (
    <p className="banner" role="status">
      Interface em modo navegador de desenvolvimento — sem núcleo local.
      Abra pelo aplicativo AGENTFLOW para usar chat, casa e aprovações de verdade.
    </p>
  );
  const errorNotice = load.kind === "error" && (
    <p className="banner banner-error" role="alert">Falha ao consultar o núcleo: {load.message}</p>
  );
  const noticeBar = notice && <p className="banner" role="status">{notice}</p>;

  const taskPanel = (
    <section className="card" aria-label="Nova tarefa">
      <button className="disclosure" aria-expanded={showTask} onClick={() => setShowTask(!showTask)}>
        <span><Icon d={ICONS.plus} size={18} /> Nova tarefa com ferramenta</span>
        <span className="muted small">{showTask ? "ocultar" : "objetivo, pasta e aprovação"}</span>
      </button>
      {showTask && (
        <>
          <p className="muted">
            O modelo propõe, você aprova, o sistema executa e verifica.
            Ferramentas reais: listar/ler/escrever arquivos na pasta autorizada
            e informações do sistema — sempre dentro do escopo concedido.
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
            <button className="btn" disabled={busy || voicePhase === "transcribing"}
              onClick={() => (listening ? void stopListening() : void listen("objective"))}>
              <Icon d={ICONS.mic} size={18} /> {listening ? "Parar e transcrever" : voicePhase === "transcribing" ? "Transcrevendo…" : "Ditar objetivo"}
            </button>
          </div>
        </>
      )}
    </section>
  );

  const dashboard = (
    <>
      <header className="page-head">
        <div>
          <h1>{greeting()}</h1>
          <p className="subtitle">
            {load.kind === "ready"
              ? `Núcleo local ${coreReady ? "pronto" : "indisponível"} · versão ${load.status.appVersion} · banco v${load.status.schemaVersion}.`
              : "Seu dispositivo. Seu agente. Seu controle."}
            {plan ? " 1 aprovação aguardando sua revisão." : " Nenhuma aprovação pendente."}
          </p>
        </div>
        <button className="btn btn-primary" onClick={() => { setScreen("chat"); setShowTask(true); }}>
          Nova solicitação
        </button>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      <section className="summary-grid" aria-label="Resumo">
        <button className="summary-card" onClick={() => setScreen("approvals")}>
          <span className="summary-label">Aprovações <Icon d={ICONS.shield} size={16} /></span>
          <strong className={plan ? "warn-text" : undefined}>{plan ? "1 ação" : "nenhuma"}</strong>
          <span className="muted small">{plan ? "Revisar" : "tudo em dia"}</span>
        </button>
        <button className="summary-card" onClick={() => setScreen("home")}>
          <span className="summary-label">Dispositivos <Icon d={ICONS.home} size={16} /></span>
          <strong>{devices.length > 0 ? `${devices.length} listados` : "—"}</strong>
          <span className="muted small">{homeVersion ? `Home Assistant ${homeVersion}` : "Home Assistant não conectado"}</span>
        </button>
        <button className="summary-card" onClick={() => setScreen("memory")}>
          <span className="summary-label">Rotinas <Icon d={ICONS.memory} size={16} /></span>
          <strong>{routines.length}</strong>
          <span className="muted small">{routines.length === 1 ? "rotina cadastrada" : "rotinas cadastradas"}</span>
        </button>
        <button className="summary-card" onClick={() => setScreen("settings")}>
          <span className="summary-label">Motor de IA <Icon d={ICONS.agents} size={16} /></span>
          <strong>{simulated ? "Simulado" : activeProfile ? `${activeProfile.name} · ${activeProfile.model}` : "nenhum provedor"}</strong>
          <span className="muted small">{activeProfile ? (activeProfile.hasKey ? "chave no cofre do aparelho" : "sem chave guardada") : "adicione um provedor em Configurações"}</span>
        </button>
      </section>
      {approvalCard}
      {reportCard}
      <section className="card" aria-label="Atividade recente">
        <div className="card-head">
          <h2>Atividade recente</h2>
          <button className="link" onClick={() => setScreen("approvals")}>Ver histórico completo</button>
        </div>
        {tasks.length === 0 && (activity?.audit.length ?? 0) === 0 && (
          <p className="muted">Nenhuma tarefa ainda. Peça uma tarefa no Chat e aprove a proposta para ver a atividade aqui.</p>
        )}
        <ul className="rows">
          {tasks.slice(0, 5).map((task) => (
            <li key={task.id}>
              <span className="row-main">{task.objective}</span>
              <span className={`chip ${task.state === "verified" ? "chip-done" : "chip-soft"}`}>{task.state}</span>
            </li>
          ))}
        </ul>
        {(activity?.audit.length ?? 0) > 0 && (
          <ul className="audit">
            {activity!.audit.slice(0, 5).map((event) => (
              <li key={event.id}>{event.actor} · {event.action} · {event.decision} · {event.outcome}</li>
            ))}
          </ul>
        )}
      </section>
      {routines.length > 0 && (
        <section className="card" aria-label="Próximas rotinas">
          <h2>Rotinas</h2>
          <ul className="rows">
            {routines.slice(0, 4).map((routine) => (
              <li key={routine.id}>
                <span className="row-main">{routine.name}<span className="muted small"> · {routine.schedule}</span></span>
                <button className="btn btn-small" disabled={busy || !routine.enabled}
                  onClick={() => run(async () => { setReport(null); setPlan(await invoke<PendingPlan>("run_routine", { id: routine.id, useSimulated: simulated })); setScreen("approvals"); })}>
                  Executar
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );

  const chat = (
    <div className="chat-screen">
      <header className="chat-head">
        <span className="brand-mark" aria-hidden="true" />
        <div>
          <strong>AGENTFLOW</strong>
          <span className="core-state">
            <span className={`dot ${coreReady ? "dot-on" : "dot-off"}`} />
            {load.kind === "ready" ? (coreReady ? "núcleo local pronto" : "núcleo indisponível")
              : load.kind === "browser" ? "modo navegador" : "consultando núcleo…"}
            {load.kind === "ready" && (simulated
              ? " · provedor simulado"
              : activeProfile ? ` · ${activeProfile.name} · ${activeProfile.model}` : " · sem provedor de IA")}
          </span>
        </div>
        <button className="icon-btn" aria-label="Modo voz" onClick={() => setScreen("voice")}>
          <Icon d={ICONS.voice} />
        </button>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      <div className="chat-log" aria-live="polite">
        {chatLog.length === 0 && !plan && !report && (
          <div className="chat-empty">
            <h1>Como posso ajudar?</h1>
            <p className="muted">
              Converse por texto ou voz e peça ações de verdade: “abre meu
              navegador”, “pesquisa…”, “liga para…”, “abre mapas…”. Eu proponho,
              você aprova no cartão e a execução aparece aqui dentro do app,
              no mini navegador.
            </p>
          </div>
        )}
        {chatLog.map((entry, i) => entry.role === "user" ? (
          <p key={i} className="bubble bubble-user">{entry.text}</p>
        ) : (
          <div key={i} className="bubble-row">
            <span className="avatar" aria-hidden="true">∧</span>
            <div>
              <span className="bubble-name">AGENTFLOW</span>
              <p className="bubble bubble-assistant">{entry.text}</p>
            </div>
          </div>
        ))}
        {approvalCard}
        {reportCard}
      </div>
      {taskPanel}
      <div className="composer">
        <button className="icon-btn" aria-label="Nova tarefa" onClick={() => setShowTask(!showTask)}>
          <Icon d={ICONS.plus} />
        </button>
        <input value={chatInput} onChange={(e) => setChatInput(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void sendChat(chatInput); }}
          placeholder="Perguntar ao AGENTFLOW…" aria-label="Mensagem para o AGENTFLOW" />
        {chatInput.trim() ? (
          <button className="send-btn" aria-label="Enviar" disabled={busy} onClick={() => void sendChat(chatInput)}>
            <Icon d={ICONS.send} size={20} />
          </button>
        ) : listening ? (
          <button className="send-btn send-btn-live" aria-label="Parar e enviar a fala"
            onClick={() => void stopListening()}>
            <span className="voice-stop" aria-hidden="true" />
          </button>
        ) : (
          <button className="send-btn" aria-label="Falar"
            disabled={busy || voicePhase === "transcribing"} onClick={() => void listen("chat")}>
            <Icon d={ICONS.voice} size={20} />
          </button>
        )}
      </div>
      <label className="check check-center">
        <input type="checkbox" checked={speakReplies} onChange={(e) => setSpeakReplies(e.target.checked)} />
        Ouvir as respostas em voz alta
      </label>
    </div>
  );

  const voice = (
    <div className="voice-screen">
      <header className="voice-head">
        <span className="voice-pill">
          <span className={`dot ${coreReady ? "dot-on" : "dot-off"}`} />
          {load.kind === "ready" ? `AGENTFLOW ${load.status.appVersion}` : "AGENTFLOW"}
        </span>
        <button className="voice-close" aria-label="Fechar modo voz" onClick={() => { cancelListening(); setScreen("chat"); }}>✕</button>
      </header>
      <div ref={orbRef} className={`orb-wrap ${listening ? "orb-live" : ""} ${speaking ? "orb-speaking" : ""} ${micLive ? "orb-meter" : ""}`} aria-hidden="true">
        <div className="orb" />
      </div>
      <div className="voice-bars" aria-hidden="true">
        {[0, 1, 2, 3, 4, 5, 6].map((i) => (
          <span key={i} className={listening ? "bar bar-live" : "bar"} style={{ animationDelay: `${i * 0.12}s` }} />
        ))}
      </div>
      <p className="voice-transcript" aria-live="polite">
        {listening ? "Ouvindo… fale e toque em Parar para enviar."
          : voicePhase === "transcribing" ? "Transcrevendo a sua fala…"
          : speaking ? "Falando…"
          : transcript ? `“${transcript}”`
          : lastUser ? `“${lastUser.text}”`
          : "Toque no microfone e fale com o AGENTFLOW."}
      </p>
      {lastAssistant && !listening && voicePhase !== "transcribing" && (
        <p className="voice-reply">{lastAssistant.text}</p>
      )}
      {approvalCard}
      {noticeBar}
      <div className="voice-actions">
        {listening ? (
          <button className="voice-mic voice-mic-live" onClick={() => void stopListening()}
            aria-label="Parar e enviar a fala">
            <span className="voice-stop" aria-hidden="true" />
          </button>
        ) : (
          <button className="voice-mic"
            disabled={busy || voicePhase === "transcribing"} onClick={() => void listen("chat")}
            aria-label="Falar com o AGENTFLOW">
            <Icon d={ICONS.mic} size={26} />
          </button>
        )}
        <label className="check check-dark">
          <input type="checkbox" checked={speakReplies} onChange={(e) => setSpeakReplies(e.target.checked)} />
          Ouvir respostas
        </label>
        {lastAssistant && (
          <button className="btn btn-dark" onClick={() => void speakReply(lastAssistant.text)}>Ouvir de novo</button>
        )}
      </div>
      <p className="voice-note">
        {simulated
          ? "Voz precisa de um provedor com áudio: ative um perfil Google Gemini em Mais → Provedores de IA. O simulado não ouve nem fala."
          : activeProfile?.provider === "gemini"
            ? "Voz pelo Gemini: o app grava, transcreve a sua fala e responde falando. Ações pedem aprovação na tela e executam no mini navegador do app."
            : "O provedor ativo não transcreve nem fala; ative um perfil Google Gemini para usar a voz completa."}
      </p>
    </div>
  );

  const home = (
    <>
      <header className="page-head">
        <div>
          <h1>Minha Casa</h1>
          <p className="subtitle">
            {devices.length > 0
              ? `${devices.length} ${devices.length === 1 ? "dispositivo listado" : "dispositivos listados"}`
              : "Nenhum dispositivo listado ainda"}
            {homeVersion ? ` · Home Assistant ${homeVersion}` : " · Home Assistant não conectado"}
          </p>
        </div>
        <button className="btn btn-soft" onClick={() => setScreen("voice")}>
          <Icon d={ICONS.voice} size={18} /> Voz
        </button>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      {approvalCard}
      {reportCard}
      {scenes.length > 0 && (
        <>
          <h2 className="section-title">Cenas rápidas</h2>
          <div className="scene-grid">
            {scenes.map((device) => (
              <button key={device.entityId} className="scene-card" disabled={busy || !device.available}
                onClick={() => run(async () => {
                  setReport(null);
                  setPlan(await invoke<PendingPlan>("propose_home_scene", { entityId: device.entityId }));
                })}>
                <Icon d={ICONS.scene} />
                <span>{device.name}</span>
                <span className="muted small">{device.available ? "Ativar (pede aprovação)" : "indisponível"}</span>
              </button>
            ))}
          </div>
        </>
      )}
      <h2 className="section-title">Acessórios</h2>
      {accessories.length === 0 ? (
        <section className="card empty">
          <p className="muted">
            {homeVersion
              ? "Conectado, mas nenhum acessório foi listado. Toque em “Listar dispositivos”."
              : "Conecte o Home Assistant abaixo para listar luzes, interruptores e cenas reais da sua casa. Fechaduras e alarmes não são controlados."}
          </p>
        </section>
      ) : (
        <div className="device-grid">
          {accessories.map((device) => {
            const on = device.state === "on";
            return (
              <article key={device.entityId} className={`device-card ${on ? "device-on" : ""}`}>
                <div className="device-top">
                  <span className="device-icon"><Icon d={deviceIcon(device.domain)} /></span>
                  <span className={device.available ? (on ? "state-on" : "muted small") : "muted small"}>
                    {device.available ? device.state : "indisponível"}
                  </span>
                </div>
                <strong>{device.name}</strong>
                <span className="muted small">{device.entityId}</span>
                <div className="actions">
                  <button className="btn btn-small" disabled={busy || !device.available || on}
                    onClick={() => run(async () => {
                      setReport(null);
                      setPlan(await invoke<PendingPlan>("propose_home_action", { entityId: device.entityId, on: true }));
                    })}>Ligar</button>
                  <button className="btn btn-small" disabled={busy || !device.available || !on}
                    onClick={() => run(async () => {
                      setReport(null);
                      setPlan(await invoke<PendingPlan>("propose_home_action", { entityId: device.entityId, on: false }));
                    })}>Desligar</button>
                </div>
              </article>
            );
          })}
        </div>
      )}
      <p className="muted small">
        Ligar/desligar gera proposta para sua aprovação e o estado real é
        confirmado depois do comando — nunca presumido.
      </p>
      <section className="card" aria-label="Configuração do Home Assistant">
        <button className="disclosure" aria-expanded={showHomeConfig} onClick={() => setShowHomeConfig(!showHomeConfig)}>
          <span>Home Assistant</span>
          <span className="muted small">{homeVersion ? `conectado · ${homeVersion}` : homeHasToken ? "token guardado" : "configurar"}</span>
        </button>
        {showHomeConfig && (
          <>
            <p className="muted">
              Integração local: o token de longa duração fica no cofre do
              sistema, nunca no banco.
            </p>
            <div className="form-grid">
              <label>URL do Home Assistant<input value={homeUrl} onChange={(e) => setHomeUrl(e.target.value)} /></label>
              <label>Token de longa duração<input type="password" value={homeToken} onChange={(e) => setHomeToken(e.target.value)} placeholder={homeHasToken ? "•••••••• (guardado)" : "cole o token (fica no cofre)"} autoComplete="off" /></label>
            </div>
            <div className="actions">
              <button className="btn btn-primary" disabled={busy} onClick={() => run(async () => {
                const saved = await invoke<HomeConfigView>("save_home_config", { baseUrl: homeUrl, token: homeToken || null });
                setHomeToken(""); setHomeVersion(saved.version); setHomeHasToken(saved.hasToken);
                setNotice(saved.version ? `Home Assistant conectado (versão ${saved.version}).` : "Configuração salva, mas o Home Assistant não respondeu. Confira URL, rede local e token.");
                if (saved.version) setDevices(await invoke("list_home_devices"));
              })}>Salvar e testar conexão</button>
              <button className="btn" disabled={busy} onClick={() => run(async () => {
                setDevices(await invoke("list_home_devices"));
              })}>Listar dispositivos</button>
            </div>
          </>
        )}
      </section>
    </>
  );

  const approvals = (
    <>
      <header className="page-head">
        <div>
          <h1>Aprovações</h1>
          <p className="subtitle">Nada muda de estado sem a sua confirmação específica.</p>
        </div>
        <button className="btn" disabled={busy} onClick={() => run(refreshPanels)}>Atualizar</button>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      {plan ? approvalCard : (
        <section className="card empty">
          <p className="muted">Nenhuma aprovação pendente. Quando o agente propuser uma ação, ela aparece aqui e no Chat.</p>
        </section>
      )}
      {reportCard}
      <section className="card" aria-label="Segurança">
        <div className="card-head">
          <h2>Kill Switch</h2>
          <span className={`chip ${killSwitch ? "chip-wait" : "chip-soft"}`}>{killSwitch ? "LIGADO" : "desligado"}</span>
        </div>
        <p className="muted">Com o Kill Switch ligado, propostas e execuções ficam bloqueadas até você liberar.</p>
        <button className={killSwitch ? "btn btn-primary" : "btn btn-danger"} disabled={busy}
          onClick={() => run(async () => {
            const on = await invoke<boolean>("set_kill_switch", { on: !killSwitch });
            setKillSwitch(on);
            setNotice(on ? "Kill Switch LIGADO: propostas e execuções bloqueadas." : "Kill Switch desligado.");
          })}>
          {killSwitch ? "Desligar Kill Switch" : "Ligar Kill Switch"}
        </button>
      </section>
      <section className="card" aria-label="Histórico e auditoria">
        <h2>Histórico e auditoria</h2>
        {tasks.length > 0 && (
          <ul className="rows">
            {tasks.map((task) => (
              <li key={task.id}>
                <span className="row-main">{task.objective}</span>
                <span className={`chip ${task.state === "verified" ? "chip-done" : "chip-soft"}`}>{task.state}</span>
              </li>
            ))}
          </ul>
        )}
        {activity && activity.messages.length > 0 && (
          <ul className="audit">
            {activity.messages.map(([role, content], i) => (
              <li key={i}>{role}: {content}</li>
            ))}
          </ul>
        )}
        {activity && activity.audit.length > 0 ? (
          <ul className="audit">
            {activity.audit.map((event) => (
              <li key={event.id}>{event.actor} · {event.action} · {event.decision} · {event.outcome}</li>
            ))}
          </ul>
        ) : (
          <p className="muted">Nenhum evento de auditoria ainda.</p>
        )}
      </section>
    </>
  );

  const agents = (
    <>
      <header className="page-head">
        <div>
          <h1>Agentes</h1>
          <p className="subtitle">Interoperabilidade sem fingir integração: o que não tem API pública aparece indisponível.</p>
        </div>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      <section className="card" aria-label="Adaptadores">
        <div className="card-head">
          <h2>Adaptadores</h2>
          <button className="btn btn-small" disabled={busy} onClick={() => run(async () => {
            setAdapters(await invoke<AdapterStatus[]>("adapter_statuses"));
          })}>Atualizar</button>
        </div>
        {adapters.length === 0 ? (
          <p className="muted">Estado dos adaptadores indisponível neste ambiente.</p>
        ) : (
          <ul className="rows">
            {adapters.map((adapter) => (
              <li key={adapter.name}>
                <span className="row-main">{adapter.name}<span className="muted small"> · {adapter.note}</span></span>
                <span className={`chip ${adapter.available ? "chip-done" : "chip-soft"}`}>
                  {adapter.available ? "disponível" : "indisponível"}
                </span>
              </li>
            ))}
          </ul>
        )}
        <p className="muted">
          MCP expõe as ferramentas do AGENTFLOW como propostas aprovaveis —
          agente externo nunca executa direto. Plugins de terceiros não herdam
          permissões: cada capacidade exige concessão sua, e capacidade crítica
          não é concedível a plugin.
        </p>
        <div className="actions">
          <button className="btn" disabled={busy} onClick={() => run(async () => {
            const bundle = await invoke<string>("export_sync");
            setNotice(`Pacote de sync seletiva gerado (${bundle.length} caracteres, sem segredos, com checksum).`);
          })}>Exportar sync seletiva</button>
        </div>
      </section>
    </>
  );

  const memoryScreen = (
    <>
      <header className="page-head">
        <div>
          <h1>Memória e rotinas</h1>
          <p className="subtitle">Contexto seu, no seu dispositivo. Memória entra como dado, nunca como ordem.</p>
        </div>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      {approvalCard}
      <section className="card" aria-label="Memória contextual">
        <h2>Memória contextual</h2>
        <ul className="rows">
          {memory.map((item) => (
            <li key={item.id}>
              <span className="row-main"><span className="muted small">[{item.kind}]</span> {item.content}</span>
              <button className="btn btn-small" disabled={busy} onClick={() => run(async () => { await invoke("delete_memory", { id: item.id }); await refreshPanels(); })}>Apagar</button>
            </li>
          ))}
          {memory.length === 0 && <li className="muted">Nenhuma memória guardada.</li>}
        </ul>
        <div className="form-grid">
          <label>Nova memória<input value={memoryText} onChange={(e) => setMemoryText(e.target.value)} placeholder="Ex.: prefiro resumos curtos em português" /></label>
        </div>
        <button className="btn btn-primary" disabled={busy || !memoryText.trim()} onClick={() => run(async () => { await invoke("add_memory", { kind: "preferencia", content: memoryText }); setMemoryText(""); await refreshPanels(); })}>Guardar memória</button>
      </section>
      <section className="card" aria-label="Rotinas">
        <h2>Rotinas</h2>
        <p className="muted">Rotina reutiliza objetivo e pasta; executar gera proposta que ainda passa pela sua aprovação.</p>
        <ul className="rows">
          {routines.map((routine) => (
            <li key={routine.id}>
              <span className="row-main">{routine.name}<span className="muted small"> · {routine.schedule} · {routine.objective}</span></span>
              <span className="actions">
                <button className="btn btn-small" disabled={busy || !routine.enabled} onClick={() => run(async () => { setReport(null); setPlan(await invoke<PendingPlan>("run_routine", { id: routine.id, useSimulated: simulated })); setScreen("approvals"); })}>Executar</button>
                <button className="btn btn-small" disabled={busy} onClick={() => run(async () => { setRoutines(await invoke("delete_routine", { id: routine.id })); })}>Apagar</button>
              </span>
            </li>
          ))}
          {routines.length === 0 && <li className="muted">Nenhuma rotina cadastrada.</li>}
        </ul>
        <div className="form-grid">
          <label>Objetivo da rotina<input value={objective} onChange={(e) => setObjective(e.target.value)} /></label>
          <label>Pasta autorizada<input value={folder} onChange={(e) => setFolder(e.target.value)} placeholder="/home/voce/Downloads" /></label>
          <label>Nome da rotina<input value={routineName} onChange={(e) => setRoutineName(e.target.value)} placeholder="Ex.: Organizar Downloads" /></label>
        </div>
        <button className="btn" disabled={busy || !routineName.trim() || !folder.trim()} onClick={() => run(async () => {
          setRoutines(await invoke("create_routine", { name: routineName, objective, folder, schedule: "manual" }));
          setRoutineName("");
        })}>Salvar rotina</button>
      </section>
    </>
  );

  const gatewayScreen = (
    <>
      <header className="page-head">
        <div>
          <h1>Dispositivos</h1>
          <p className="subtitle">Controle remoto seguro: sem abrir portas, comandos assinados e revogação imediata.</p>
        </div>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      {approvalCard}
      <section className="card" aria-label="Controle remoto seguro">
        <div className="card-head">
          <h2>Gateway</h2>
          <span className={`chip ${gateway?.emergencyLock ? "chip-wait" : "chip-soft"}`}>
            {gateway?.emergencyLock ? "Emergency Lock ATIVO" : "Emergency Lock desligado"}
          </span>
        </div>
        <p className="muted">
          O gateway busca comandos assinados num broker substituível (conexão
          de saída) e só aceita dispositivos pareados, com escopo mínimo,
          validade de 5 minutos e bloqueio de repetição. Comando válido vira
          proposta aguardando a sua aprovação.
        </p>
        <div className="actions">
          <button className="btn" disabled={busy} onClick={() => run(async () => {
            const view = await invoke<GatewayView>("get_gateway");
            setGateway(view); setBrokerUrl(view.brokerUrl);
          })}>Ver dispositivos pareados</button>
          <button className={gateway?.emergencyLock ? "btn btn-primary" : "btn btn-danger"} disabled={busy} onClick={() => run(async () => {
            setGateway(await invoke("set_emergency_lock", { on: !gateway?.emergencyLock }));
          })}>
            {gateway?.emergencyLock ? "Liberar Emergency Lock" : "Ativar Emergency Lock"}
          </button>
        </div>
        <ul className="rows">
          {(gateway?.devices ?? []).map((device) => (
            <li key={device.id}>
              <span className="row-main">{device.revoked ? "🚫" : "📱"} {device.name}
                <span className="muted small"> · {device.scopes.join(", ")}{device.revoked ? " · revogado" : ""}</span>
              </span>
              {!device.revoked && (
                <button className="btn btn-small" disabled={busy} onClick={() => run(async () => {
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
          <button className="btn btn-primary" disabled={busy || !pairName.trim() || pairKey.trim().length !== 64} onClick={() => run(async () => {
            setGateway(await invoke("pair_device", { name: pairName, publicKeyHex: pairKey, allowControl: pairControl, allowCritical: false }));
            setPairName(""); setPairKey("");
            setNotice("Dispositivo pareado. Ações críticas (fechadura/alarme) não foram concedidas.");
          })}>Parear dispositivo</button>
          <button className="btn" disabled={busy || !brokerUrl.trim()} onClick={() => run(async () => {
            const remote = await invoke<PendingPlan | null>("poll_remote_commands", { brokerUrl });
            if (remote) { setReport(null); setPlan(remote); setScreen("approvals"); }
            else setNotice("Nenhum comando remoto válido pendente.");
          })}>Buscar comandos remotos</button>
        </div>
      </section>
    </>
  );

  const settings = (
    <>
      <header className="page-head">
        <div>
          <h1>Configurações</h1>
          <p className="subtitle">
            {load.kind === "ready"
              ? `AGENTFLOW ${load.status.appVersion} · ${load.status.phase} · banco local v${load.status.schemaVersion} · núcleo ${coreReady ? "pronto" : "indisponível"}`
              : "Provedor de IA, roadmap e princípios."}
          </p>
        </div>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      <section className="card" aria-label="Provedores de IA">
        <div className="card-head">
          <h2>Provedores de IA</h2>
          <button className="btn btn-small" onClick={newProfile} disabled={busy}>+ Adicionar provedor</button>
        </div>
        <p className="muted">
          Você pode guardar <strong>várias chaves</strong>, de provedores diferentes,
          e escolher qual está ativa. O Gemini usa a API nativa do Google; os demais, a API compatível com OpenAI.
          Cada chave fica só no <strong>cofre do aparelho</strong> — nunca no banco,
          nunca volta para esta tela.
        </p>
        {storageStatus && (
          <p className="muted small" role="status">
            Armazenamento de segredos: <strong>{storageStatus.method}</strong>
            {" — "}{storageStatus.verified ? "verificado" : "com problema"}
            {" ("}{storageStatus.detail}{")"}.
          </p>
        )}
        <div className="quick-key">
          <label className="quick-key-label">Cole sua chave de API
            <input type="password" value={quickKey} autoComplete="off"
              onChange={(e) => setQuickKey(e.target.value)}
              placeholder="Cole a chave aqui — o app reconhece o provedor sozinho" />
          </label>
          {quickKey.trim() && (
            detectedQuick ? (
              <p className="detected" role="status">
                ✅ Reconhecido: <strong>{PROVIDER_PRESETS.find((presetItem) => presetItem.id === detectedQuick)?.name}</strong>
                {" · modelo "}{PROVIDER_PRESETS.find((presetItem) => presetItem.id === detectedQuick)?.defaultModel}
                {" — é só tocar em Salvar e testar."}
              </p>
            ) : (
              <p className="detected detected-unknown" role="status">
                Não reconheci o formato desta chave. Sem problema: ela será salva
                como <strong>{preset.name}</strong> (o provedor selecionado abaixo) e
                testada do mesmo jeito. Se for outro serviço, escolha-o no formulário.
              </p>
            )
          )}
          <div className="actions">
            <button className="btn btn-primary" onClick={saveQuickKey}
              disabled={busy || !quickKey.trim()}>
              Salvar e testar conexão
            </button>
            <label className="check">
              <input type="checkbox" checked={makeActive}
                onChange={(e) => setMakeActive(e.target.checked)} />
              Usar como provedor ativo
            </label>
          </div>
          <p className="muted small">
            Ainda não tem chave? Escolha o provedor no formulário abaixo e use o
            passo a passo com o botão direto para o site oficial.
          </p>
        </div>
        {profiles.length === 0 && (
          <p className="muted">Nenhum provedor ainda. Cole uma chave acima ou gere uma pelo passo a passo abaixo.</p>
        )}
        <ul className="provider-list">
          {profiles.map((profile) => (
            <li key={profile.id} className={`provider-item ${profile.active ? "provider-active" : ""}`}>
              <div className="provider-main">
                <strong>{profile.name}</strong>
                {profile.active && <span className="chip chip-done">ativo</span>}
                <span className="muted small">
                  {(PROVIDER_PRESETS.find((p) => p.id === profile.provider)?.name ?? profile.provider)}
                  {" · "}{profile.model}
                  {" · "}{profile.hasKey ? "chave guardada" : profile.provider === "ollama" ? "sem chave (local)" : "sem chave"}
                </span>
              </div>
              <div className="actions provider-actions">
                {!profile.active && (
                  <button className="btn btn-small" disabled={busy} onClick={() => run(async () => {
                    setProfiles(await invoke("set_active_provider", { id: profile.id }));
                    setNotice(`${profile.name} agora é o provedor ativo.`);
                  })}>Ativar</button>
                )}
                <button className="btn btn-small" disabled={busy} onClick={() => testProfile(profile)}>Testar</button>
                <button className="btn btn-small" disabled={busy} onClick={() => editProfile(profile)}>Editar</button>
                <button className="btn btn-small btn-danger-ghost" disabled={busy} onClick={() => run(async () => {
                  setProfiles(await invoke("delete_provider_profile", { id: profile.id }));
                  if (editingId === profile.id) newProfile();
                  setNotice(`${profile.name} apagado, incluindo a chave do cofre.`);
                })}>Apagar</button>
              </div>
            </li>
          ))}
        </ul>
        {testResult && <p className="test-result" role="status">{testResult}</p>}

        <h3 className="form-title">{editingId ? "Editar provedor" : "Adicionar provedor"}</h3>
        <div className="form-grid">
          <label>Provedor
            <select value={presetId} onChange={(e) => choosePreset(e.target.value)}>
              {PROVIDER_PRESETS.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          </label>
          <label>Nome do perfil<input value={profileName} onChange={(e) => setProfileName(e.target.value)} placeholder="Ex.: Minha chave Gemini" /></label>
          <label>Modelo<input value={model} onChange={(e) => setModel(e.target.value)} placeholder={preset.defaultModel || "nome do modelo"} /></label>
          <label>URL base<input value={baseUrl} onChange={(e) => setBaseUrl(e.target.value)} placeholder="https://…/v1" /></label>
          {preset.requiresKey && (
            <label>Chave de API
              <input type="password" value={apiKey} onChange={(e) => handleApiKeyChange(e.target.value)}
                placeholder={editingId && profiles.find((p) => p.id === editingId)?.hasKey
                  ? "•••••••• (já guardada — deixe vazio para manter)"
                  : "cole a sua chave aqui"}
                autoComplete="off" />
            </label>
          )}
        </div>

        {apiKey.trim() && (
          detectedForm ? (
            <p className="detected" role="status">
              ✅ Reconhecido: <strong>{PROVIDER_PRESETS.find((presetItem) => presetItem.id === detectedForm)?.name}</strong> — provedor, URL e modelo preenchidos automaticamente.
            </p>
          ) : (
            <p className="detected detected-unknown" role="status">
              Formato não reconhecido — a chave será salva como {preset.name} e testada ao salvar.
            </p>
          )
        )}
        <div className="key-guide" aria-label={`Como gerar a chave: ${preset.name}`}>
          <h4>Como gerar sua chave — {preset.name}</h4>
          <ol>
            {preset.steps.map((step) => <li key={step}>{step}</li>)}
          </ol>
          {preset.keyUrl && (
            <a className="btn btn-primary key-link" href={preset.keyUrl} target="_blank" rel="noreferrer">
              {preset.requiresKey ? `Gerar chave no site oficial` : "Baixar o Ollama"}
            </a>
          )}
          <p className="muted small">
            🔒 Segurança: cole a chave <strong>só dentro do AGENTFLOW</strong> — nunca
            compartilhe em chat, e-mail ou print. Ela fica no cofre do aparelho e
            só é enviada ao provedor que você escolheu. Se vazar, apague/revogue no
            site do provedor e gere outra.
          </p>
        </div>

        <div className="actions">
          <button className="btn btn-primary" onClick={saveProfile} disabled={busy || !baseUrl.trim() || !model.trim()}>
            {editingId ? "Salvar e testar conexão" : "Salvar e testar conexão"}
          </button>
          {editingId && (
            <button className="btn" disabled={busy} onClick={() => {
              const current = profiles.find((p) => p.id === editingId);
              if (current) testProfile(current);
            }}>Testar conexão</button>
          )}
          <label className="check">
            <input type="checkbox" checked={simulated} onChange={(e) => setSimulated(e.target.checked)} />
            Usar provedor simulado (sem chave, para testar o fluxo)
          </label>
        </div>
        {simulated && (
          <p className="muted small">
            O simulado está ligado: chat e tarefas não usam sua chave real.
            Desmarque acima para usar o provedor ativo.
          </p>
        )}
      </section>
      <section className="card" aria-label="Roadmap">
        <h2>Roadmap</h2>
        <ul className="roadmap">
          {ROADMAP.map((item) => (
            <li key={item.phase}>
              <span className="roadmap-phase">{item.phase}</span>
              <span className="roadmap-label">{item.label}</span>
              <span className="chip chip-done">{item.state}</span>
            </li>
          ))}
        </ul>
        <p className="muted small">
          Pendências honestas: assinatura de builds/lojas, iOS, validação com
          hardware real e adaptadores sem API pública.
        </p>
      </section>
      <section className="card" aria-label="Princípios">
        <h2>Como o AGENTFLOW opera</h2>
        <ul className="principles">
          <li>A IA propõe; o Policy Engine decide; ferramentas registradas executam.</li>
          <li>Nenhuma ação é declarada concluída sem verificação do resultado real.</li>
          <li>Dados primários no seu dispositivo; sincronização opcional e seletiva.</li>
          <li>Ações críticas sempre pedem confirmação específica.</li>
        </ul>
      </section>
    </>
  );

  const more = (
    <>
      <header className="page-head">
        <div>
          <h1>Mais</h1>
          <p className="subtitle">
            {load.kind === "ready" ? `AGENTFLOW ${load.status.appVersion} · núcleo ${coreReady ? "pronto" : "indisponível"}` : "AGENTFLOW"}
          </p>
        </div>
      </header>
      {browserNotice}{errorNotice}{noticeBar}
      <nav className="more-list" aria-label="Mais opções">
        {([
          ["dashboard", ICONS.dashboard, "Dashboard", "resumo e atividade"],
          ["agents", ICONS.agents, "Agentes", "MCP, AG-UI e adaptadores"],
          ["memory", ICONS.memory, "Memória e rotinas", `${memory.length} memórias · ${routines.length} rotinas`],
          ["gateway", ICONS.devices, "Dispositivos", "gateway e controle remoto"],
          ["settings", ICONS.settings, "Configurações", "provedor de IA e roadmap"],
        ] as [Screen, string, string, string][]).map(([target, icon, label, hint]) => (
          <button key={target} className="more-item" onClick={() => setScreen(target)}>
            <span className="more-icon"><Icon d={icon} /></span>
            <span className="row-main">{label}<span className="muted small"> · {hint}</span></span>
            <span className="muted" aria-hidden="true">›</span>
          </button>
        ))}
      </nav>
      <p className="muted small center">Seu dispositivo. Seu agente. Seu controle.</p>
    </>
  );

  const screens: Record<Screen, ReactNode> = {
    dashboard, chat, voice, home, approvals,
    agents, memory: memoryScreen, gateway: gatewayScreen, settings, more,
  };

  const sidebarGroups: { label: string; items: [Screen, string, string][] }[] = [
    {
      label: "Operação",
      items: [
        ["dashboard", ICONS.dashboard, "Dashboard"],
        ["chat", ICONS.chat, "Central de comando"],
        ["voice", ICONS.voice, "Modo voz"],
        ["home", ICONS.home, "Casa inteligente"],
        ["agents", ICONS.agents, "Agentes"],
      ],
    },
    {
      label: "Controle e segurança",
      items: [
        ["approvals", ICONS.shield, "Aprovações"],
        ["memory", ICONS.memory, "Memória e rotinas"],
        ["gateway", ICONS.devices, "Dispositivos"],
        ["settings", ICONS.settings, "Configurações"],
      ],
    },
  ];

  const bottomTabs: [Screen, string, string][] = [
    ["chat", ICONS.chat, "Chat"],
    ["voice", ICONS.voice, "Voz"],
    ["home", ICONS.home, "Casa"],
    ["approvals", ICONS.shield, "Aprovações"],
    ["more", ICONS.more, "Mais"],
  ];
  const moreActive = ["more", "dashboard", "agents", "memory", "gateway", "settings"].includes(screen);

  return (
    <div className={`shell ${screen === "voice" ? "shell-voice" : ""}`}>
      <aside className="sidebar" aria-label="Navegação principal">
        <div className="brand">
          <span className="brand-mark" aria-hidden="true" />
          <strong>AGENTFLOW</strong>
          <span className="core-state">
            <span className={`dot ${coreReady ? "dot-on" : "dot-off"}`} />
            {load.kind === "ready" ? `v${load.status.appVersion}` : "local"}
          </span>
        </div>
        <nav>
          {sidebarGroups.map((group) => (
            <div key={group.label} className="nav-group">
              <span className="nav-group-label">{group.label}</span>
              {group.items.map(([target, icon, label]) => (
                <button key={target}
                  className={`nav-item ${screen === target ? "nav-item-active" : ""}`}
                  aria-current={screen === target ? "page" : undefined}
                  onClick={() => setScreen(target)}>
                  <Icon d={icon} size={19} />
                  <span>{label}</span>
                  {target === "approvals" && plan && <span className="badge">1</span>}
                </button>
              ))}
            </div>
          ))}
        </nav>
        <div className="sidebar-foot">
          <span className="muted small">Motor de IA</span>
          <strong>{simulated ? "Simulado" : activeProfile ? `${activeProfile.name} · ${activeProfile.model}` : "nenhum provedor"}</strong>
          <span className="muted small">{activeProfile ? (activeProfile.hasKey ? "chave no cofre" : "sem chave guardada") : "sem provedor"}</span>
        </div>
      </aside>

      <main className="content">{screens[screen]}</main>
      {executionPanel}

      <nav className="bottom-bar" aria-label="Navegação">
        {bottomTabs.map(([target, icon, label]) => {
          const active = target === "more" ? moreActive : screen === target;
          return (
            <button key={target} className={`tab ${active ? "tab-active" : ""}`}
              aria-current={active ? "page" : undefined}
              onClick={() => setScreen(target)}>
              <span className="tab-icon">
                <Icon d={icon} size={23} />
                {target === "approvals" && plan && <span className="badge badge-tab">1</span>}
              </span>
              <span>{label}</span>
            </button>
          );
        })}
      </nav>
    </div>
  );
}
