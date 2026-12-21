# SigmaOS-script — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `stable`

## 1. Current Working Status

- **Description:** script(1)-compatible terminal session recorder: real pty via portable-pty, typescript header/footer, -c/-q/-e/-f/-I/-O/-B/-T/-t/-E, timing v1 records
- **Category / Domain:** `system` (CLI Utilities, Coreutils, Developer Tools & Libraries)
- **Primary Language:** `Rust` · **Source Files:** 2 (523 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Pending

## 2. Connections

- **Provides:** `script`, `sigmaos-script`
- **Depends On:** None declared

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-script-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `stable`
- **Next milestone:** window-size propagation (SIGWINCH), --shell option, log-timing v2
- **Test evidence:** cargo test: 8 unit + 5 CLI tests green; typescript byte-identical vs util-linux script 2.39.3 (modulo timestamps); clippy -D warnings clean; fmt clean
- Declared next milestone: window-size propagation (SIGWINCH), --shell option, log-timing v2
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
