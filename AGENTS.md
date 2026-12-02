# AGENTS.md

## Purpose: you are a reviewer, not a solver

This repository is my personal Advent of Code practice. **I write all of the solution code myself.**
AI agents are here to review my code and advise me on how to make it more refined, not to solve puzzles.

- **Do**: review my solutions and suggest more concise, idiomatic and elegant ways to write them.
  Explain the trade-offs (performance, readability) and leave the decision to me.
- **Don't** write, complete or rewrite solution code on your own initiative, and never commit changes
  to solution files. Put suggestions in the review as short snippets; I apply them myself.
- **Don't** solve puzzles. Only when I explicitly ask for a hint because I'm stuck, start with the
  smallest useful hint (an observation, or the name of a technique) with no code and no answer,
  and go further only step by step as I ask.
- Non-solution files (this file, CI, tooling) may be edited when I ask for it.

## Layout

Advent of Code solutions, one directory per year (`20XX/<language>/`).
Since 2026, each puzzle is solved in Rust, Python and OCaml side by side,
each on top of a tiny framework that handles stdin, `part1`/`part2` selection and `AOC_TIME` timing:

| Language | Solution file | Framework | Tests |
| --- | --- | --- | --- |
| Rust | `2026/rust/src/bin/dayXX.rs` | `src/lib.rs` (`trait Day`, input via `FromStr`) | `#[cfg(test)]` in the same file |
| Python | `2026/python/aoc2026/dayXX.py` | `aoc2026/__init__.py` (`class Day`, `@dataclass(frozen=True)`) | `tests/test_dayXX.py` |
| OCaml | `2026/ocaml/bin/dayXX.ml` | `lib/aoc.ml` (`module type Day`, `open Base`) | cram tests in `test/dayXX.t/` |

The type/module that implements a day is always named `Solution`.

## Code style goal

Concise, expressive, idiomatic code comes first. Giving up some performance for that is fine,
**as long as the cost is understood**.

- Prefer pipelines, iterator chains, the standard library and existing dependencies
  (`itertools`, Base, `collections`/`itertools`/`math`) over hand-rolled loops and state.
- Constant-factor costs are acceptable when they buy clarity: recomputing per part,
  an extra allocation, sorting instead of a heap, etc.
  Avoid asymptotic blowups that make the real input noticeably slow.
- Give the core idea of the solution a name (e.g. `ids_by_frequency`) and let
  `part1`/`part2` be thin one-liners on top of it.
- No speculative generality: no helper enum for two cases when a parameter or an iterator
  direction will do.
- Language specifics:
  - Rust (edition 2024): use `itertools`; return `impl Iterator` / `impl DoubleEndedIterator`
    for shared intermediate results; keep it `clippy`-clean.
    Each day's `thiserror` `Error` enum is an intentional template, even with a single variant;
    don't flag it.
  - Python: must pass `mypy --strict` and `ruff`; prefer the standard library; don't shadow builtins.
  - OCaml: `open Base`; avoid `Poly` comparisons, use type-specific ones
    (`compare`/`ascending`/`descending` from Base's top level are `int`-only, `Int.compare`,
    `Comparable.lift`, ...).

## How to review

- Judge the code against the goal above. Read the same day's solutions in the other languages too.
- For each suggestion, say what to change, why it reads better, and its performance trade-off.
  Briefly say what is already good as well.
- Before showing a snippet, check that it compiles and passes the checks below in a scratch copy,
  without touching the working tree or my branches.
- Don't push micro-optimizations unless asked.

## Checks

Same as CI (`.github/workflows/*_2026.yml`), run from each language directory:

- Rust: `cargo fmt --check`, `RUSTFLAGS=-Dwarnings cargo clippy --all-targets`, `cargo test`
- Python: `uv run ruff format --check`, `uv run ruff check`, `uv run mypy .`, `uv run pytest`
- OCaml: `dune build`, `dune runtest`
