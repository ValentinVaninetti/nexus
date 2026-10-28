# Interfaces (minimal)

Keep each side swappable.

## trace side
- Input: a corpus/stream of bytes representing observations (define schema in `bridges/trace_loom_schema.md`).
- Output: stored programs (by id) that are verified to cover all surfaces for a relation.
- Constraint: no gradients, replayable, read-set tracked.

## loom side
- Input: discovered programs from trace (via adapter). 
- Constraint: don't leak `systems.rs` coefficients into trace.
- Output: measurable behavior (scores, paths, choices) logged to `nexus/runs/`.

## nexus
- Only glue. No reimplementation of trace/loom internals.
