# Causal Relations for trace-loom Bridge


## Goal
Create exam relations where the SAME causal rule must hold across DIFFERENT surfaces.
Trace only counts as learned if ONE program covers ALL surfaces of a relation.

## Approach: Light Propagation
Start with light - simplest to control. Laws are hidden from trace.

### Relation idea
For a fixed world configuration (lamps, open windows, time of day), light propagates.
An observer in room A sees some value; observer in connected room B sees related value.
But trace must discover the mapping from observations alone.

### Surfaces
Different surfaces = different configurations where the SAME propagation rule applies:
- Different seeds/configurations
- Different room pairs (adjacent through doors)
- Different times of day
- Different lamp states
- Must NOT tell trace it's "doors" or "propagation" - just raw observations

### Encoding
We need to encode enough context that the relation is learnable but hide the mechanism.
Look at how trace's exams work: question is a span, answer is expected span/value.
Each surface is a different (question, answer) pair for same topic/relation.

### Strategy
1. Generate many world states
2. For each state, pick room pairs where door connection exists (but don't label them as such)
3. Create (context_observations, target_observation) pairs
4. Scatter them as different surfaces of same topic across the corpus
5. Trace must find ONE program mapping context -> target that works for ALL surfaces

## Rules
- No coefficients from systems.rs
- No topology labels
- Multiple surfaces required (>=4)
- Glue only in nexus/
- Measure everything in nexus/MEASURED.md with prediction before run
