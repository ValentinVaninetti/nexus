# Plan

Keep it short. Execute -> measure -> adjust.

## Phases
- [x] 0. Organization: move to ~/lab, create nexus with submodules
- [x] 1. Discovery: trace learns from raw loom observations without coefficients/laws
- [x] 2. Extraction + bridge: extract crystals, build bridge, parallel tests
- [x] 3. Injection into agent: inject trace as rival predictor into camina
- [x] 4. Measure effect: run with/without trace, compare behavior
- [x] 4b. Real trace predictor (retrieval `Find -> Word -> NextWord`): measured, outperforms probe but not last note
- [x] 5. Feedback loop: trace learns from experience with trace injected (positive online feedback in trace memory; injection in EVA negative/optional)
- [x] 6. Measure EVA thesis: A (autonomy), B (adaptability in new worlds), C (stability after consolidation) against baselines

## Current target
Phase 5 closed and trace as integrated predictor closed. EVA-only: **q4, pred_scale 15 and q4ps10 1221 memory adopted** in the `frozencons` profile (q5/ps2/861 are kept in `canonical`). Memory 1221 (1041 +180 q4/ps10) with ps15 across 10 offsets: B **.817**, top1 **.660**, C3 **.331**; long lives B .838/top1 .642/C3 .272; abrupt changes B .810/top1 .648/C3 .308; C4 .25-.30. **20/20 PASS** default; canonical **20/20 PASS**. ps20 raises top1/C3 but lowers B to .801; 1311 regresses; 1221+ps15 is the balance. **Distant 100k/200k/500k:** B .83/.76/.81, top1 .66/.67/.60, **3/3 PASS**. **Durability caveat:** one additional +90 drifts; source = `cons` + genome/visits updates. Only freezing genome+visits+`cons` preserves 1221 exactly (B .813/top1 .657/C3 .319); partial freezes still drift. Opt-in flags `NEXUS_FREEZE_GENOME`/`NEXUS_FREEZE_VISITS`; default not changed. Base committed at `f1cbbd9`. **New default `frozencons`: `NEXUS_OBS_TAU=480`** (canonical 120): top1 .720 vs .660 across 10 offsets, B .815 vs .817, C3 .347 vs .331; 20/20 + C4 3/3 + distant 3/3 PASS. **Interactions under tau480:** ps15, W50 and q4 remain optimal (ps15 .815/.718/.349; W50 .815/.718/.349; q4 .815/.718/.349); ps10/12/18/20, W30/40/60/70 and q3/q5 do not dominate. **Retraining under tau480 does not help:** 1251 .794/.674/.332, 1281 .800/.668/.301, 1311 .781/.679/.320; full freeze +90 preserves 1221 (.815/.720/.955/C3 .347) but blocks adaptation. **Structural refactor completed:** shared library `src/eva/{config,model,memory}.rs`; `eva_metrics` and `camina_persistent_goals` use `Config`/state in structs, `clap` in the core, no warnings in target bins, 10 library tests PASS and byte-for-byte parity (8 harness outputs; core stdout/output/memory from 1221). **Active bins:** `trace_predictor` shares the EVA model with exact parity; `camina_chat` rewritten with explicit state/helpers, messages in English and chat memory format intact.

**Validation guard:** opt-in `NEXUS_GUARD` (default off) rejects per-run updates that regress 12 fixed held-out worlds; +90 from 1221 accepted **11/90**, B **.826**/top1 **.726**/C3 **.316** vs 1221 .815/.720/.347 and unguarded +90 .781/.679/.320. It avoids the unguarded collapse but is not a Pareto win over 1221/full freeze, so that experiment kept **1221**; the cons-only guarded profile below supersedes it.

**Guarded default adopted:** `guarded` is now the default profile. Freeze genome/visits/fallback, let only `cons`/goals learn, and gate each run on 12 fixed held-out worlds. From 1221: phase 1 `eps=.005` +90 -> 1311; phase 2 `eps=0` +90 -> 1401 stable. Canonical 10 offsets: B **.835**, top1 **.721**, C3 **.345** vs 1221 .815/.720/.347; 20 offsets B .827/top1 .728/C3 .337 vs .812/.728/.337. Abrupt B .843 vs .827; long B .863 vs .830; distant B .807 vs .803; C4 B .837/C4 .287 vs .803/.293. All PASS. New default memory: `../../runs/persistent_goals_memory_guardcons_1401.txt`; `NEXUS_PROFILE=frozencons` restores 1221 with guard off; `canonical` unchanged. Durability +180 under default settings: 1401 -> 1491 accepted **0/90** and metrics stayed identical; 1491 -> 1581 accepted **1/90**, B .836/top1 .723/C3 .344, no drift. `1401` stays default; `1581` is an optional near-identical checkpoint. Plasticity probes at 1401 rejected (component ablation closed): visits-only accepted **0/90** and stayed identical; genome-only accepted **1/90** with 20-offset B .830 vs .827 but C3 .332 vs .337; eps `.002` accepted **7/90** with mixed 20-offset B .825 vs .827, top1 .731 vs .728, C3 .338 vs .337. Eps 0 remains default.

## Rules
- Glue only in nexus/
- No peeking at systems.rs coefficients to help trace
- Predict before run, measure after
- Document everything in MEASURED.md

## PERMANENT PRINCIPLE (non-negotiable)
- **Persistence and memory ALWAYS.** Everything we do has memory. Every component, binary, agent, experiment, and phase must: (1) load its previous state on startup, (2) update it with each experience, (3) save it durably, and (4) be able to continue across invocations without restarting. No ephemeral state as the sole source.
- All memory is versioned and documented; every measurement also records the memory state used.

## EVA Thesis (project north star)
EVA = **capacity for self-directed adaptation** (not a model or a personality).
Same capacity, different lives: each instance is individuated by its world and interlocutors.
DNA = autonomy + adaptability. Capacity != exercise: it can choose not to grow and still be EVA.

### Falsifiable metrics (A/B/C)
- **A - Autonomy (who decides):** A_goals (fraction of runs with self-generated goal) + A_resist (deviation of goals/conduct when injecting external reward or order). *Fails* if its goals fold to the order (A~0).
- **B - Adaptability (changes in new worlds):** delta_competence/delta_experience in held-out or perturbed worlds + recovery time. *Fails* if it only improves in its world (memorizes).
- **C - Stable adaptation (keeps what it learned):** gain_in_the_new x retention_in_the_old after consolidating. *Fails* if it learns and forgets, or remembers and does not adapt.
- **Mandatory baselines:** random, "obedient" (maximizes injected reward), "frozen" (does not learn), "memorizer" (only its world).

### Defensible statement if it works
"An agent defined by its capacity for self-directed adaptation: it sets its own goals, resists imposed rewards, and learns in new worlds while preserving what it learned."

## Measured state (close 2026-11)
- **Canonical:** 861/W50/q5 (`runs/persistent_goals_memory.txt`): B .73-.82, decision +.85-.88, top1 .45-.50, C3 .17-.21, PASS. Robustness offsets 3000-7000 PASS.
- **Decision law:** `obs` needs sufficient relative weight. W10 is fragile (decays to +.18-.45); W50 dominates intrinsic biases and staleness; W70/W100 do not surpass W50.
- **E2 (`daygain`):** contributes at W10 (+.83 vs +.71-.74 without E2) but is redundant at W50, both in eval and in training. It is kept as an optional toggle (`NEXUS_E2`), not as an explanation of the canonical.
- **Horizon:** q5/W50 still PASS at 1041/1221/1401 (decision +.85-.89, C3 .11-.20, ret_old3 .97-1.13). No catastrophic forgetting, but the C margin narrows at offsets 3000/5000.
- **q15 sparse:** viable from scratch and stable in decision, but fails C retention at 1041/1131; not canonical.
- **Repeated OOD (C4):** adapt A (hard) and then B (partial complement): retention of the original world .90-1.07, retention of A .79-.94, gain B .13-.17, C4 .10-.15. No collapse; forgetting concentrates in the previous OOD regime, not in the original world.
- **C3/C4 margin depends on `obs` density:** at q5 C3 .17-.21/C4 .10-.14; q15 C3 .19-.25/C4 .15-.17; q30 C3 .22-.32/C4 .12-.22. More epochs (6/9) or `NEXUS_CONS_ALPHA` (.15/.30) do not raise it: `obs` already adapts instantly and leaves little headroom for memory. The low margin at q5 is not lack of consolidation, it is a protocol ceiling. Reproducible report: `NEXUS_MULTIQ=1` (D table q5/q15/q30, does not alter the verdict).
- **Memory mode q15/W100:** C3 .23-.35/C4 .16-.21 with decision +.73-.80 and B .64-.82. Training it +180 from the canonical does not recover decision at q15 (+.74-.77); used at q5 it retains decision +.85 and raises C3/C4 (.28-.36/.24-.25), but B falls to .61-.71. It is a mode with **tradeoff**, not a replacement for the canonical q5/W50.
- **Fallback transplant (Pareto with no cost):** transplanting only the `fallback` from q15/W100 onto the canonical (25% canonical/75% q15; `fbonly25`) keeps B .73/.82/.79 and decision +.88/+.85/+.86, and raises C3 .26/.26/.26 / C4 .19/.20/.23. At 3000/5000: B .79/.73, C3 .25/.20, C4 .21/.21; at 1401: B .77/.84/.79, C3 .31/.27/.27, C4 .26/.23/.22. `cons`, genome and visits remain canonical; mixing `cons` as well lowers B. Training +180 from the blend **washes out the advantage** (C3 .13-.18 / C4 .11-.13): it is an inference gain, not a state adoptable by q5 training.
- **Frozen fallback + learning `cons` (recommended candidate):** `NEXUS_FREEZE_FALLBACK=1` freezes only `fallback`; `cons`, genome and visits keep learning. Correction: the `cons` update was coupled to the `fallback` update and the freeze also froze it; once separated, the valid mode uses `NEXUS_CONS_ALPHA=.02`. From `fbonly25` +540 -> 1401: B **.78/.86/.84** (o3000 .82, o5000 .75), decision **+.86/+.86/+.86/+.88/+.86**, top1 **.41/.52/.51/.51/.51**, C3 **.30/.24/.28/.29/.23**, C4 **.19/.19/.23/.23/.20**. Canonical 1401: B .77/.84/.79/.78/.75, decision +.87/.85/.85/.89/.88, top1 .44/.52/.54/.55/.53, C3 .16/.18/.17/.17/.12. It gains B/C3/C4 with top1 -.02-.04; at 1041 top1 matches/surpasses the canonical (.45/.52/.56 vs .45/.50/.49) with B .74/.82/.78, C3 .27/.26/.28, C4 .25/.23/.27. **Default mode** (`NEXUS_PROFILE` default `frozencons`): `runs/persistent_goals_memory_fbonly25_frozencons_a02_q4ps10_1221.txt` + `NEXUS_FREEZE_FALLBACK=1 NEXUS_CONS_ALPHA=.02` in core; `NEXUS_PROFILE=canonical` restores 861/W50. **Update:** the default moved from 1041/q5/ps2 to 1131/q4/ps10, then to **1221/q4/ps10** and finally to **1221/q4/ps15**; 1221 = 1041 +180 with q4/ps10; with ps15 B .817/top1 .660/C3 .331 across 10 offsets, 20/20 PASS. ps20 lowers B to .801; 1311 regresses; 1221+ps15 is the balance. Across 5 offsets (0/1k/2k/3k/5k): B .74/.82/.78/.79/.78, dec +.87/.84/.85/.88/.86, top1 .45/.52/.56/.58/.51, C3 .27/.26/.28/.31/.30, C4 .25/.23/.27/.22/.23; dominates 861 in top1/C3/C4 with nearly equal B/decision. Variant 1401 (`..._a02_1401.txt`) raises B (.78-.86) but lowers top1 (.41-.52); remains opt-in via `NEXUS_MEM_PATH`. Partial freeze (.01/.10) and scheduled freeze with `cons` learning remain below total freeze (C3 .11-.22/C4 .06-.17 at 1041); not adopted.

- **Extended validation default 1041 (30/30 PASS, without retraining):** new `NEXUS_EVAL_STEPS` (default 900) allows lives of 1800/2700 steps in harness only. **New worlds** (10k/15k/20k/30k/50k): default B .794/dec .864/top1 .502/C3 .276/C4 .232 vs canonical .804/.864/.488/.158/.134. **Long lives** (1800/2700 at 0/10k/20k): default .768/.870/.454/.222/.192 vs canonical .784/.884/.496/.134/.092. **Abrupt/repeated changes** (12345/40k/60k + 1800): default .768/.864/.542/.254/.206 vs canonical .772/.864/.508/.140/.092. The default consistently gains C3/C4; in long lives it loses B/top1 (~.02-.04). Default 1041 is kept for adaptability, with a precision caveat on long horizons; canonical 861 remains as the precision baseline. Evidence: `runs/eva_validate_*`, `runs/eva_longlife_*`, `runs/eva_abrupt_*`.

- **Stage D, 1401/1581 in long lives (1800/2700 x 0/10k/20k/40k):** 1041 B .777/dec .869/top1 .475/C3 .226/C4 .182; canonical .792/.880/.501/.131/.085; 1401 .812/.883/.482/.217/.180; 1581 .857/.873/.456/.204/.164; 22/22 PASS. 1401 fixes B/top1 on long horizons with nearly equal C3/C4, but at 900 steps loses top1/C3/C4. **1041 remains default**; 1401 opt-in for long lives; 1581 not default. Evidence: `runs/eva_longlife_{default,canonical,1401,1581}_s{1800,2700}_o{0,10000,20000,40000}.txt`.

- **Phase 6, A + baselines (default 1041):** A_goals 1.00, A_resist 1.00 (15 cells, loads 2-30); B .773, decision +.86, top1 .450, C3 .277, C4 .227. Baselines: EVA comp .490 vs random .275, frozen .393, memorizer .279; obedient shift .98 vs EVA .00. A saturated at the operating cap (ceiling 1.2); low-commit and cap100 only lower A_resist to .96 with load 30. Evidence: `runs/eva_phase6_*`.

- **Phase 4, trace ablation:** default 1041 has 0 trace opcodes -> `NEXUS_TRACE_SCALE` 0/.5/1 identical at 900; 0/1 identical at 1800/2700. Canonical 861 (7 opcodes): 900 scale0 B .773/dec +.860/top1 .453/C3 .240/C4 .143 -> scale1 B .780/dec +.873/top1 .473/C3 .170/C4 .137; 1800 .750/+.870/.460/.235/.105 -> .775/+.890/.495/.140/.095. Trace raises exploration/decision and lowers C3; it is not a predictor. Evidence: `runs/eva_phase4_*`.
