import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface FoundationStatus {
  appVersion: string;
  phase: string;
  schemaVersion: number;
  coreReady: boolean;
}

type LoadState =
  | { kind: "loading" }
  | { kind: "ready"; status: FoundationStatus }
  | { kind: "browser" }
  | { kind: "error"; message: string };

const ROADMAP = [
  { phase: "Fase 0", label: "Auditoria e planejamento", state: "concluída" },
  { phase: "Fase 1", label: "Fundação: monorepo, contratos, SQLite, UI base", state: "em andamento" },
  { phase: "Fase 2", label: "Agent Core com provedor de IA e primeira ferramenta real", state: "planejada" },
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
export function App() {
  const [load, setLoad] = useState<LoadState>({ kind: "loading" });

  useEffect(() => {
    let cancelled = false;
    invoke<FoundationStatus>("foundation_status")
      .then((status) => {
        if (!cancelled) setLoad({ kind: "ready", status });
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
            Casa inteligente <em>Fase 6</em>
          </span>
          <span className="nav-item nav-item-disabled" aria-disabled="true">
            Agentes conectados <em>Fase 8</em>
          </span>
          <span className="nav-item nav-item-disabled" aria-disabled="true">
            Permissões e aprovações <em>Fase 2</em>
          </span>
          <span className="nav-item nav-item-disabled" aria-disabled="true">
            Memória e rotinas <em>Fase 5</em>
          </span>
        </nav>
        <p className="sidebar-foot">Seu dispositivo. Seu agente. Seu controle.</p>
      </aside>

      <main className="content">
        <header>
          <h1>Central de comando</h1>
          <p className="subtitle">
            Fundação local-first em construção. O agente ainda não executa
            tarefas — esta é a base verificável sobre a qual ele será construído.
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
