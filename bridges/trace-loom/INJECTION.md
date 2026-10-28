# Injection plan

Goal: take programs discovered by trace from loom observations and inject them into loom to see if behavior changes.

## Approach
1. Run trace on loom observations and capture learned programs
2. Parse them into usable form
3. Create adapter in nexus/bridges/ that can feed trace programs to loom agents
4. Compare loom behavior with/without injected programs
5. Measure in nexus/MEASURED.md

But need to understand trace's program format and loom's agent structure.
