# Injection specification

We need to see if trace-discovered programs help loom. 
Options:
1. Use trace programs to predict loom values and feed into loom agents
2. Create hybrid agents that use trace predictions
3. Just test: can trace programs predict loom observations?

Easier first test: train/use trace programs to predict, see if they generalize.
But integration with loom's full system is complex.

Start simple: export trace-like programs and test prediction accuracy on loom data.
