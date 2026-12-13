# AGENTFLOW

**Your Device. Your Agent. Your Control.**

AGENTFLOW is a long-term open-source project to build a personal AI agent
ecosystem: an installable assistant that understands goals, plans tasks,
asks for permission when needed, executes real operations through validated
tools, verifies the result and keeps the user informed throughout.

It combines a voice/text personal assistant, a local agent that runs
authorized tasks on computers and phones, a smart-home hub with secure local
and remote control, an interoperability platform for other agents and open
protocols, and an extensible ecosystem of plugins and community contributions.

## Current status

> **Phase 0 — Audit and Planning (complete, awaiting approval).**
> There is **no installable application yet**. Nothing described here is
> implemented or tested unless explicitly stated. Images under
> `docs/design/concepts/` are visual concepts with fictional data, not
> screenshots of a working product. The open-source license is being decided
> (see `docs/phase-0/10-licenca-decisao.md`); until `LICENSE` is published,
> reuse by third parties is not granted.

## Core principles

No fictional features; the AI never executes arbitrary code or accesses the
operating system except through registered tools, validated schemas and a
permission policy; no action is reported done without verification;
local-first data with optional, selective, encrypted sync; vendor-independent
AI providers and integrations; documentation as part of the product.

## Planned platforms and stack

Windows, macOS, Linux, Android and iOS, with honestly documented capability
differences per operating system. Proposed base stack: Tauri 2, Rust,
React + TypeScript, Kotlin, Swift and local SQLite, with optional remote
services behind the project's own contracts.

## Documentation

The canonical documentation is in Brazilian Portuguese: start with
[`docs/phase-0/`](docs/phase-0/README.md) (audit, architecture, matrices,
threat model, backlog, risks and license decision) and
[`docs/decisions/`](docs/decisions/) (ADRs). See also
[CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md),
[ROADMAP.md](ROADMAP.md) and the [Portuguese README](README.pt-BR.md).
