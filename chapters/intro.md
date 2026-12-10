# Introduction · Using this companion

[Original chapter](https://lean-lang.org/functional_programming_in_lean/Introduction/).

Treat Lean as both a functional language and a system for checking statements about programs. You can write ordinary data transformations first, then add evidence only where a boundary needs it. Read from the start if both ideas are new; otherwise use the lab to test your intuition about effects.

## Get a matching toolchain

Pin the project version using `lean-toolchain` and confirm it with `lean --version`. The examples here run with Lean 4.33.0. Use the editor’s Lean support to inspect a term or goal in place, and the command line for repeatable checks.

## Separate input, inferred information, and output

Distinguish source code you type, types the elaborator infers, goals in the proof state, and output from executing a program. An expression can typecheck successfully while still producing an unwanted value. Use small input-output examples to test the intended meaning separately.

## Enter common symbols in the editor

Lean uses Unicode for symbols such as `→` and `∀`. Use editor shortcuts or type an ASCII spelling only where Lean supports one. Look closely at exact characters when diagnosing paste errors.

## Read the history as a version map

The entries below describe the milestones in the upstream introduction, not the versions supported by this companion. Pin the actual code separately from the historical release list.

### October 2025 · More proof automation

Functional induction follows a function’s recursive calls; `grind` can close some routine goals. Inspect the generated obligations before relying on either.

### August 2025 · Copying examples

If code pasted from an older rendered page fails, compare the actual characters and indentation with the editable source before changing the program.

### July 2025 · Lean 4.21 update

Version bumps can change APIs and elaboration diagnostics. Record the version that produced an example’s output when reporting a discrepancy.

### June 2025 · Verso format

Use the new rendered navigation for section numbers, and prefer stable section links over old renderer-specific URL paths.

### April 2025 · Lean 4.18 update

A broadly revised edition is a better comparison for modern library names than an isolated snippet from a very early prerelease.

### January 2024 · Example repair

A book can be complete and still fix a regression later. If a sample executable behaves unexpectedly, compare with a version-pinned example.

### October 2023 · Early maintenance

Keep the tutorial, compiler, and local project version separate; changes to any of the three can explain differences.

### May 2023 · Completed first version

This marks the first complete edition. Use it for comparisons with historical course material rather than expecting its navigation to match current Verso.

### April 2023 · Proofs and performance

The extension ties faster code to equivalence and termination. When reviewing an optimization, ask for a result-preservation argument separate from timing.

### March 2023 · Indexed data

A length or schema can guide type selection. This material comes after basic data constructors because their result types now carry extra information.

### January 2023 · Combining effects

The transformer material clarifies why a single program may need configuration, state and errors at once. The order of those effects can alter what callers observe.

### December 2022 · Applying independent effects

Applicative structure lets you compose operations without selecting the next computation from the previous value. That is especially useful for collecting independent input errors.

### November 2022 · Reusing sequencing

Monad examples give different meanings to the same sequencing pattern, such as stopping at failure or passing an updated state.

### October 2022 · Proofs before indexing

The proof interlude supplies just enough evidence-based indexing to understand the interface chapter. Begin with a small finite input, not a complex theorem.

### September 2022 · Overload resolution enters

Type classes supply operations using the types inferred at a use site. Compare a chosen instance with an explicit argument if resolution appears mysterious.

### August 2022 · Executables and effects

Building an `IO` action and running it are different steps. Read this release milestone as a shift from evaluating expressions to delivering programs.

### July 2022 · Foundations expanded

The first chapter is the place to build a vocabulary for values, patterns and recursion before combining effects.

### June 2022 · First public draft

This initial material is useful historically; today’s versioned guide gives a more complete learning sequence.

## Place the author’s perspective

Christiansen teaches programming through language implementation choices and checks on small examples. Follow the book to understand an illustration in full; use this companion to rehearse the concept in a different example.

## Keep source attribution separate from companion code

The upstream book credits its original and revised versions separately, under CC BY 4.0. This repository reproduces neither the textbook code listings nor its artwork. Its license applies to the newly written companion.
