# SigmaOS-script

script(1)-compatible terminal session recorder: real pty via portable-pty, typescript header/footer, -c/-q/-e/-f/-I/-O/-B/-T/-t/-E, timing v1 records

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `script`, `sigmaos-script`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 8 unit + 5 CLI tests green; typescript byte-identical vs util-linux script 2.39.3 (modulo timestamps); clippy -D warnings clean; fmt clean`
- **Next milestone:** window-size propagation (SIGWINCH), --shell option, log-timing v2

## Overview

Category: system
Kind: library
Language: Rust

`script(1)`-compatible terminal session recorder (util-linux
inspiration). Runs a command — or the user's `$SHELL` — inside a real
pseudo-terminal (`portable-pty`) and writes a *typescript* file with
the session's exact output, including the pty line discipline's `\r\n`
translation and input echo:

```text
Script started on 2026-12-15 21:46:23+05:30 [COMMAND="echo hi" <not executed on terminal>]
hi\r
\r
Script done on 2026-12-15 21:46:23+05:30 [COMMAND_EXIT_CODE="0"]
```

## Usage

```sh
script [OPTIONS] [FILE]

  -c, --command CMD      run CMD instead of an interactive shell
  -q, --quiet            suppress session echo on stdout
  -e, --return           return the child's exit code
  -f, --flush            flush output after every write
  -I, --log-in FILE      log stdin to FILE
  -O, --log-out FILE     log stdout to FILE (default: FILE arg)
  -B, --log-io FILE      log stdin and stdout to FILE
  -T, --log-timing FILE  log timing information (v1: "<delay> <bytes>")
  -t[FILE]               deprecated alias for -T
  -E, --echo WHEN        echo input: auto|always|never
```

Short options bundle like getopt (`-qec 'cmd'`). Verified byte-identical
typescript output vs util-linux `script` 2.39.3 (timestamps aside).

## Library

`Opts`, `Echo`, `parse_args`, `header_line`, `footer_line`,
`timing_record`, `run`.

## What's next

- Declared next milestone: window-size propagation (SIGWINCH), --shell option, log-timing v2
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-script)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
