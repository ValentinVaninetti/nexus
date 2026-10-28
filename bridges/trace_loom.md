# Bridge: trace <-> loom

Goal: make `trace` learn `loom`'s hidden laws from observation only, with no coefficients or formulas passed in.

## Hypothesis
If `trace` can induce a single program per law (or a minimal program set that covers all surfaces/contexts) that predicts the observable quantities in `loom`, then we can feed those programs into `loom`'s decision loop and see if behavior changes without being told the rules.

## Minimal plan
1. Export observations from `loom` (states + transitions) into a format `trace` can consume (byte/sequence form).
2. Define relations: "given room R and context C, what value V will be observed?" with multiple surfaces.
3. Let `trace` search/induce programs with no knowledge of `systems.rs`.
4. Validate: program must cover ALL surfaces for a relation (trace's bar).
5. Inject discovered programs into a thin adapter in `nexus/bridges/` and run `loom` agents with/without them, measure in `nexus/MEASURED.md`.

## Kill conditions
- If we have to hardcode coefficients: bridge is cheating.
- If programs only work on one surface: doesn't count.
- If injection gives no measurable difference or requires rewriting loom's scoring: rethink.
