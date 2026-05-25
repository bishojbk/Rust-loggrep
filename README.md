# loggrep

A small CLI that filters structured log lines by severity. Written as a Rust
learning project — a hand-rolled line parser, streaming I/O over either a file
or stdin, and `clap` for argument parsing, all in ~150 lines.

## Install

```
cargo install --path .
```

## Usage

```
loggrep app.log                     # print every parsed line
loggrep app.log --level ERROR       # keep only ERROR lines
cat app.log | loggrep --level WARN  # reads from stdin when no file is given
```

Each input line is expected to look like `<timestamp> <LEVEL> <message>`, where
`<LEVEL>` is one of `TRACE`, `DEBUG`, `INFO`, `WARN`, or `ERROR`. Lines that
don't match are reported on stderr and skipped.

## Exit codes

- `0` — ran cleanly, every line parsed
- `1` — ran, but at least one line failed to parse
- `2` — couldn't run (unknown level, file not found, bad arguments)

## 2026-05-23 — Phase 1, Session 4: File input, clap, exit codes, ship

- Generics with trait bounds: `fn process<R: BufRead>(reader: R, ...)` — one function, any reader. Stdin and BufReader<File> both satisfy BufRead. The compiler monomorphizes (generates one specialized version per concrete type used).
- BufReader<File> adds buffering on top of raw file I/O. Real backend systems buffer everywhere — a system call per byte is catastrophically slow; batched reads are the norm.
- clap with #[derive(Parser)]: declare args as a struct, library does the parsing, validation, and --help generation. Same shape as serde, axum extractors, sqlx row mapping — declarative data binding from external sources.
- Doc comments (///) on struct fields become help text in clap. The struct IS the documentation, single source of truth.
- Exit codes: 0 = clean, 1 = ran with errors, 2 = couldn't run. Unix convention; same role as HTTP status codes for callers.
- main can be an expression chain that ends in process::exit(1) for failure or falls through (returning 0) for success. No explicit return needed.
- Gotcha: parser is only as strict as its type validation. `String` timestamp accepts anything that looks like one token. Real parsers validate field formats via stricter types (chrono, time, regex). Note for later.
- Gotcha: tried to paste in scaffolding with `...` placeholders. Snippets are templates, not paste targets. Read every line before typing.

## Phase 1 — complete

- loggrep: streaming log filter CLI, ~150 LOC, 5 tests, 1 dependency.
- Three layers: pure parser, generic I/O wrapper, CLI surface. Each replaceable independently.
- Architectural shape mirrors backend services: pure logic / glue / transport. Same skill, simpler transport.
- Ready for Phase 2.

## Next: Phase 2 — HTTP server (axum)

- Build a small service. Same layering as loggrep, but transport is TCP/HTTP instead of stdin/stdout.
- New: async/await, tokio runtime, request handlers as functions, JSON via serde, shared state via Arc.
- The big mental shift: concurrency. CLI is one request at a time; HTTP server is many at once. The borrow checker becomes your friend here in ways that aren't obvious yet.
- Open question: when 1000 requests hit your server at the same time, what is the runtime actually doing? Are there 1000 threads?
