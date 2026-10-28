# Trace <-> Loom Schema (v0)

Goal: encode loom observations as a byte stream for trace, with NO knowledge of laws/coefficients.

## Principles
- Multiple surfaces per relation (trace requires 1 program to cover all surfaces)
- Pure observations only: room states seen over time/context
- No field names from other rooms, no formula hints
- Replayable

## Representation ideas (to explore)
We need to model (state_t, maybe transitions) -> observable in room r.

Possible minimal form:
- For a fixed relation (e.g. light propagation), produce exam-like items where question is a byte sequence describing "context at time t in some configuration" and answer is the observed value in another room/context expressed as bytes/range.
- Encode as a flat byte array similar to how trace treats text (store of bytes).
- Use `Exam` with `Match::Span` or appropriate match; each relation has >=4 surfaces with different seeds/configurations/states placed apart.

But easier first pass: 
- Generate N different world states (different seeds, different lamp/open states, different positions) such that the same "causal relation" holds
- For each, record observations from observer positions
- Format as lines/bytes: encode numbers as decimal/ascii? Or just bytes. Trace works over bytes in `store`.

Look at how prose/copy/bare exams are built - simpler to follow bare/bytes style first.

## Plan
1. Write exporter in `nexus/tools/export_loom.rs` or `export_loom.py` (easier to glue). Probably Python first to iterate fast, then maybe integrate.
2. Use `loom`'s world/systems? NO - must not look up coefficients. Only observe via its API? Or just run its simulation.
3. Collect observations: for each sample, (room_from_context, room_to, observed_value) but coded as raw bytes.
4. Create multiple surfaces by varying: time of day, open/closed doors (layout fixed?), lamp on/off, sources etc - but only what is observable.
5. Write as a corpus file + generate exam set in trace format? Or generate directly in trace's exam structure.

But trace's exams are constructed in code (see `exam.rs`, `cycle.rs`). To add a new exam set without modifying trace, we could either:
- Write a new bin in trace? No wait - "glue only" in nexus. Better to generate files trace can consume.
- Or create a custom exam source by extending via config? Maybe easier to generate a text corpus + write a small adapter that trace can load? Or just run trace with custom code - but trace is submodule, we said don't modify trace yet.

Alternative: Create a tiny crate in nexus/bridges that links to trace as lib? Let us look up trace's API.
