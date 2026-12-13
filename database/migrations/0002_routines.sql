-- AGENTFLOW — migração 0002: rotinas (Fase 5)
CREATE TABLE IF NOT EXISTS routines (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    objective   TEXT NOT NULL,
    folder      TEXT NOT NULL,
    schedule    TEXT NOT NULL DEFAULT 'manual',
    enabled     INTEGER NOT NULL DEFAULT 1,
    created_at  TEXT NOT NULL,
    last_run_at TEXT
);
