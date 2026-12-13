# Start here

These notes teach David Thrane Christiansen’s *Functional Programming in Lean* on their own: each chapter explains the ideas with original Lean code, expected output, exam traps and practice problems with full solutions. The free online book remains the reference. The sidebar follows the online book, including its interludes. The examples in the notes are independent; runnable examples are linked below.

![Commands are evaluated against a local counter. A successful batch returns the final counter; a failure returns a position and error without the counter.](../images/panel.svg)

## Try the same contract three ways

- [Lean state and error implementation](../examples/Panel.lean)
- [Python result-based comparison](../examples/panel.py)
- [Rust Result-based comparison](../examples/panel.rs)

Start from zero. An increment at nine or a decrement at zero is an error, and an unrecognized token reports its one-based position. In Lean, a `StateT Nat (Except PanelError)` calculation takes a counter and produces either a success pair or an error. The error carries no counter. Read this as a choice of result type, not a protocol that can roll back real-world IO.

## Plan your study

If you know Rust, compare data constructors with enum variants, and type class parameters with explicit capability requirements. If you know Python, compare pattern matching first, then look at what is moved from a runtime convention into the type. Finish by predicting how changing the order of state and failure would affect the output type before you touch the code.
