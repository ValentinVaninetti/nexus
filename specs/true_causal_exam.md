# True causal exam generation

We need to generate exams the way trace expects - with same topic having multiple surfaces scattered.
Trace's cycle.rs builds exams programmatically. We need to create exams where:
- Same causal relation appears as different surfaces in different places
- Surfaces come from different world configs (seeds) 
- No topology/coefficients revealed

## Plan
1. Create a custom bin in nexus/bridges/trace-loom that generates exams AND corpus
2. Use trace as library - can construct Exam structs directly
3. Generate relations like: "predict observed value in room X given context from config Y" 
4. Each relation has >=4 surfaces from different seeds
5. Place contexts in corpus at different positions
6. Run trace on this custom exam set

But trace's cycle.rs has fixed exam generation paths. Maybe easier to write our own runner using trace library.
