# SigmaOS-script Component Wiki

script(1)-compatible terminal session recorder: real pty via portable-pty, typescript header/footer, -c/-q/-e/-f/-I/-O/-B/-T/-t/-E, timing v1 records

## Overview

SigmaOS-script is a SigmaOS component. **Kind:** library · **Category:** system

**Provides:** `script`, `sigmaos-script`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 8 unit + 5 CLI tests green; typescript byte-identical vs util-linux script 2.39.3 (modulo timestamps); clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** window-size propagation (SIGWINCH), --shell option, log-timing v2

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
