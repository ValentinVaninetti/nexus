# Dispersed surfaces

We need to test true generalization like trace does with prose/big exams.
Same relation must appear in different places in the corpus as different surfaces.

## Idea
Take ONE causal relation: "given observations from context room(s), what is observed in target room?"
But present it as different surfaces:
- Different world configurations (seeds) scattered throughout the corpus
- Different room positions
- Different times/states
- Never labeled as "adjacent", "door", etc.

## Approach
1. For each config block (separated by ---), extract relation instances
2. Pick pairs where there might be propagation (we don't know, but trace must find)
3. Create exam entries where question contains context bytes from one place
4. Answer is the target value bytes from elsewhere
5. But we need to construct this so trace sees them as same topic with multiple surfaces

Looking at how trace's exams work - in prose/big they find positions and create multiple surfaces of same topic.
Maybe we need to generate exams programmatically like trace's exam.rs does, but as glue in nexus.

Alternative: create a custom exam generator that produces dispersed surfaces.
