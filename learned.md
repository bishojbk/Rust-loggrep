## 2026-05-23 — Phase 1, Session 1: loggrep parser

- Built parse_line(&str) -> Result<LogLine, ParseError> as a pure function. No I/O yet.
- Designed types first: LogLevel (enum), LogLine (struct with owned Strings), ParseError (enum with one data-carrying variant).
- Design decision: owned String fields instead of &str on LogLine — simpler, avoids lifetimes. Optimize later if it matters.
- Design decision: ParseError variants only carry data when the caller needs runtime-specific detail. UnknownLevel carries the bad string; Empty and MissingFields don't.
- splitn(2, ' ') splits on the first space only — second piece keeps the rest including spaces. Two applications peels off timestamp then level, leaving the message intact.
- .ok_or(err)? bridges Option to Result: Some(v) becomes Ok(v) and ? unwraps; None becomes Err(err) and ? returns early.
- Shadowing: `let mut parts = ...` declared twice for two iterators. New variable, old one logically gone. Different from mut reassignment (which requires same type).
- Tests live in a #[cfg(test)] mod tests { } block. #[test] marks a function. `use super::*;` brings outer items in. `matches!(value, pattern)` asserts a variant without writing a full match.
- cargo test runs them all. Five tests, all green: valid line, empty, whitespace-only, missing fields, unknown level.
- Gotcha: when learning to think about errors, almost defaulted to Option<LogLine>. Result is the right call because the caller needs to know WHY parsing failed, not just THAT it did.

## Next: Phase 1, Session 2 — stdin wiring

- Read lines from stdin. Parse each. Print successful parses; print errors to stderr.
- New ground: std::io, the BufRead trait, exit codes, the difference between stdout and stderr.
- Open question: why does it matter whether errors go to stdout or stderr?

## 2026-05-23 — Phase 1, Session 2: stdin wiring

- io::stdin() gives a handle; .lock() gives a BufReader-style interface; .lines() yields one line at a time.
- Use `use std::io::{self, BufRead};` — the `self` brings in the io module name; `BufRead` brings the trait whose methods (.lines()) we need.
- Trait methods only work when the trait is in scope. Same rule as `use rand::Rng;`.
- Each line from .lines() is io::Result<String> — Err for I/O errors, Ok(String) for the actual line.
- Two layers of errors to keep distinct: I/O errors (failed to READ the line) vs parse errors (line read fine, content didn't parse).
- println! goes to stdout (parsed results); eprintln! goes to stderr (errors and diagnostics).
- Stderr matters because output piped to another tool only consumes stdout. Errors on stderr show on the terminal but don't pollute downstream pipes.
- The .lines() loop is streaming — each line is processed before the next is read. Not buffered all at once. This is what makes `tail -f | loggrep` work in real time later.
- &String auto-converts to &str at call sites, so parse_line(&line) works where line is a String and parse_line expects &str.
- Gotcha: ran the tool and got weird output (UnknownLevel("{")) from copy-pasting that included junk chars. Always test with the exact deterministic input you intend.

## Next: Phase 1, Session 3 — filtering by level

- Add command-line args: `loggrep --level ERROR` should only print ERROR lines.
- New ground: std::env::args, parsing the args by hand (no library yet), exit codes for bad usage.
- Open question: when the user types `loggrep --level BANANA`, that's not a parse error in a log line — that's a usage error. How should the program react?

## 2026-05-23 — Phase 1, Session 3: CLI args and filtering

- env::args() returns an iterator over command-line args. .collect() into Vec<String>. args[0] is the program name; user args start at args[1].
- Hand-rolled arg parsing with a while loop and a cursor (`i += 2` to skip past consumed value args). Crude but transparent. clap is the real-world choice; we'll swap to it later.
- args.get(i) returns Option<&String> — safe indexing that won't panic. Pair with .unwrap_or_else for "if missing, do this work" (like printing an error and exiting).
- process::exit(code) terminates immediately. Unix convention: 0 = success, 2 = usage error.
- Bad user input (--level BANANA) is a USAGE error, not a parse error. Different layer: exits before reading stdin.
- Filter held as Option<LogLevel>. None = no filter, print everything. Some(level) = filter to that level.
- filter.as_ref() == Some(&log.level) compares without moving the filter out. Works because LogLevel derives PartialEq.
- The two warnings about "fields never read" persist because we only print structs via {:?} (Debug). The compiler doesn't count Debug formatting as "reading" the field. Vanishes when fields are accessed directly.
- Reused parse_level from session 1 in main — same function, two callers (parse_line and the arg parser). The payoff of writing it as a separate helper instead of inlining it.
- Gotcha 1: pasted my scaffolding (... placeholders) into the file as Rust code. Snippets are guides, not paste targets.
- Gotcha 2: claimed all three tests worked without pasting evidence. Caught and re-ran with piped input from a file (cleaner output, easier to copy).

## Next: Phase 1, Session 4 — polish and ship

- Support file input as an alternative to stdin: `loggrep file.log` instead of `cat file.log | loggrep`.
- Replace hand-rolled arg parsing with `clap` crate. Feel the win.
- Add proper exit codes: 0 for success, 1 if any parse errors happened, 2 for usage errors.
- Write a README so the project is shippable to a portfolio.
- Open question: when reading a file directly, the program could buffer the whole thing into memory. Why is it usually better to stream line-by-line anyway?
