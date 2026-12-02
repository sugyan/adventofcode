# AGENTS.md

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
- No speculative generality or boilerplate: no custom error enum when a single std error type
  suffices, no helper enum for two cases when a parameter or an iterator direction will do.
- Language specifics:
  - Rust (edition 2024): use `itertools`; return `impl Iterator` / `impl DoubleEndedIterator`
    for shared intermediate results; keep it `clippy`-clean.
  - Python: must pass `mypy --strict` and `ruff`; prefer the standard library; don't shadow builtins.
  - OCaml: `open Base`; avoid `Poly` comparisons, use type-specific ones
    (`Int.compare`, `Int.descending`, `Comparable.lift`, ...).

## Reviews

Judge code against the goal above. Suggest shorter or more idiomatic alternatives and state the
performance trade-off of each suggestion. Don't push micro-optimizations unless asked.

## Checks

Same as CI (`.github/workflows/*_2026.yml`), run from each language directory:

- Rust: `cargo fmt --check`, `RUSTFLAGS=-Dwarnings cargo clippy --all-targets`, `cargo test`
- Python: `uv run ruff format --check`, `uv run ruff check`, `uv run mypy .`, `uv run pytest`
- OCaml: `dune build`, `dune runtest`
