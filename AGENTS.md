# AGENTS.md — SigmaOS-script

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`-equivalent discipline).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.
- Fidelity target: byte-identical observable behaviour vs the reference
  tool where applicable.

## Component notes

- util-linux `script(1)` typescript recorder on `portable-pty`.
- Header/footer formats and `<not executed on terminal>` marker match
  util-linux 2.39.x; timing file uses v1 `<delay> <bytes>` records.
- `-E never` wraps the child with `stty -echo` (pty line discipline).
- portable-pty's writer `Drop` injects `\n`+VEOF — intentionally leaked
  via `mem::forget` so the typescript stays clean.

## Repository Skill

- Read `.agents/skills/sigmaos-script-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
