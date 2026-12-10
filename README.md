# Functional Programming in Lean: Study Companion

Original study notes for [David Thrane Christiansen’s online book](https://lean-lang.org/functional_programming_in_lean/). The chapter order and nested sections follow the rendered Verso book; upstream source revision [113be246eafe](https://github.com/leanprover/fp-lean/tree/113be246eafef823d3c287f54094023527e1a098/book) was inspected as the source baseline. The lab targets Lean 4.33.0, the upstream primary example toolchain, not the newer compiler used to build the book itself. This is an independent guide; the upstream book remains available under its own license.

## Read locally

Run `python3 -m http.server 8000 --bind 127.0.0.1` from the repository root and open <http://127.0.0.1:8000/>. Markdown rendering and code previews use pinned CDN assets. The repository remains private with no public Pages deployment.

## Status-panel lab

Prepare Lean via the [official installation guide](https://lean-lang.org/install/). No Mathlib is needed.

```sh
lean --version
lean examples/Panel.lean
lean --run examples/Panel.lean
python3 examples/panel.py --test
python3 examples/panel.py
rustc --edition=2021 --test examples/panel.rs -o /tmp/panel-tests
/tmp/panel-tests
rustc --edition=2021 examples/panel.rs -o /tmp/panel
/tmp/panel
```

The input is an already-tokenized list of commands. All three versions stop on the first error; none returns partially updated state on failure. Lean checks six concrete cases by reduction, and Python and Rust each run four behavioral tests. This finite exercise makes the shape of state and error explicit; it does not prove a general transactional invariant or roll back external effects.
