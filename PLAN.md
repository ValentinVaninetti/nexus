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

**Guarded default adopted:** `guarded` is now the default profile. Freeze genome/visits/fallback, let only `cons`/goals learn, and gate each run on 12 fixed held-out worlds. From 1221: phase 1 `eps=.005` +90 -> 1311; phase 2 `eps=0` +90 -> 1401 stable. Canonical 10 offsets: B **.835**, top1 **.721**, C3 **.345** vs 1221 .815/.720/.347; 20 offsets B .827/top1 .728/C3 .337 vs .812/.728/.337. Abrupt B .843 vs .827; long B .863 vs .830; distant B .807 vs .803; C4 B .837/C4 .287 vs .803/.293. All PASS. New default memory: `../../runs/persistent_goals_memory_guardcons_1401.txt`; `NEXUS_PROFILE=frozencons` restores 1221 with guard off; `canonical` unchanged. Durability +180 under default settings: 1401 -> 1491 accepted **0/90** and metrics stayed identical; 1491 -> 1581 accepted **1/90**, B .836/top1 .723/C3 .344, no drift. `1401` stays default; `1581` is an optional near-identical checkpoint. Plasticity probes at 1401 rejected (component ablation closed): visits-only accepted **0/90** and stayed identical; genome-only accepted **1/90** with 20-offset B .830 vs .827 but C3 .332 vs .337; eps `.002` accepted **7/90** with mixed 20-offset B .825 vs .827, top1 .731 vs .728, C3 .338 vs .337. Eps 0 remains default. Phase-2 eps-0 checkpoint sweep: 1311->1401 replay accepted 3/90 and reproduced 1401 byte-for-byte; 20-offset B 1341 .817, 1371 .815, **1401 .827**, so 1401 is confirmed as the endpoint. Decision-aware guard (`NEXUS_GUARD_SOFT=1`, `NEXUS_GUARD_DEC_W=.15/.30`) rejected: 3/90 and 4/90 accepted, 20-offset B **-.006/-.005**, top1 flat/-.001, C3 +.003/+.002. Defaults stay strict, `DEC_W=0`. Score-only soft control (`DEC_W=0`) also accepted 3/90 and produced memory byte-identical to soft .15, isolating the loss to relaxing per-component gates; the soft mechanism is rejected. Extended 15-case validation of adopted default `1401`: **15/15 PASS**, aggregate B **.845**/top1 **.719**/C3 **.313**/C4 **.259** vs `1041` .777/.499/.251/.210. Phase 6 recheck on `1401`: A **1.00**, B .837/top1 .713/C3 .340/C4 .287, self-ref comp .533 vs frozen .430; verdict unchanged. Trace recheck on `1401` (8 opcodes active): scale 0 B .830/top1 .687/C3 .393/C4 .257; scale 1 .837/.713/.340/.287; default scale 1 stays. Trace-scale sweep: 0.75 passes extended 15/15 but 20-offset B .822 vs .827 with top1 +.008/C3 +.005, and +90 training drifts 1/90, so 0.75 is rejected as default (opt-in decision/C3 mode); 1.0 stays. Cons-rate sweep under the guard: `NEXUS_CONS_ALPHA=.04` accepted **0/90** with learned state exact; `.01` accepted **2/90** but 20-offset B **.820** vs .827 with flat top1/C3; `.02` stays. Guard-bank sweep: added `NEXUS_GUARD_WORLDS`/`NEXUS_GUARD_SEED_BASE`; disjoint 12-world bank 920001 accepted **3/90** but 20-offset B .822/top1 .725/C3 .334 vs .827/.728/.337; 24-world superset accepted **0/90** and preserved 1401 exactly. 24-bank lineage from 1221 accepted **78/90** then **1/90**, endpoint B .801/top1 .723/C3 .336 vs .827/.728/.337; default 12 at 910001 stays. Strict decision gate (`NEXUS_GUARD_DEC_GATE`) accepted **42/90** then **0/90**, endpoint B .835/top1 .716/C3 .326 vs .827/.728/.337; rejected, gate stays off. Strict C4 proxy gate (`NEXUS_GUARD_C4_GATE`) accepted **32/90** then **0/90**, endpoint B .817/top1 .728/C3 .339/C4 .290 vs .827/.728/.337/.287; rejected, gate stays off. Guarded q15 lineage (`NEXUS_QUERY_EVERY=15`) accepted **24/90** then **1/90**, endpoint B .788/top1 .714/C3 .335 vs .827/.728/.337 under default q4; rejected, q4 stays. Fallback learning under guard (`NEXUS_FREEZE_FALLBACK=0`) accepted **4/90** from 1401 and collapsed C3 to .183/ret_old3 1.05 with C FAIL at offset 15000; rejected, fallback stays frozen. Component plasticity in the initial guarded lineage: genome-only accepted **15/90** then **0/90** (B .815/C3 .317), visits-only **64/90** then **4/90** (B .819/C3 .334), both below 1401 .827/.337; rejected, genome/visits stay frozen. Guard epsilon `.001` from 1401 accepted **0/90** with learned state exact; default eps 0 stays. Rotating guard bank (`NEXUS_GUARD_ROTATE=1`) from 1401 accepted **12/90** with top1 -.005; lineage from 1221 accepted **76/90** then **8/90** with small B/C3/C4 gains but top1 -.002 and 8/20 paired top1 regressions; rejected, fixed 12/910001 bank stays. Prediction scale under guard: 16 accepted **3/90** (B .803), 14 accepted **2/90** (B .819), both below 1401 .827; default 15 stays. Observation decay under guard: tau360 rejected (top1 .722 vs .728); **tau600 ADOPTED** as frozen/guarded default with unchanged `guardcons_1401` memory — 20 offsets B .831/top1 .734/top3 .962/C3 .338 vs .827/.728/.961/.337, extended 16-case B .849/top1 .731 vs .846/.721, C4-20 B .831/top1 .734/C4 .293 vs .827/.728/.290. Observation weight under tau600: W40 B .826/top1 .728 and W60 B .828/C4 .289 both below W50 .831/.734/.293; rejected. Partial fallback learning (`NEXUS_FREEZE_FALLBACK=0`, `NEXUS_FB_RATE=.25`) accepted **2/90** but C3 .265/C4 .220 vs .338/.287; rejected, fallback stays frozen. Final default verification (no env overrides): extended 16-case B .849/top1 .731, C4-20 B .831/top1 .734/C4 .293, exact match to explicit tau600; +90 accepts 2/90 but unchanged `1401` memory stays adopted. Query cadence under tau600: q3 B .802/top1 .748 and q5 B .827/top1 .671 both below q4 .831/.734; rejected. Prediction/curriculum ablations: both inference-inert; no-predict training accepted 90/90 and disabled guard filtering, no-curriculum 5/90 with mixed metrics; both rejected. E2 under tau600: inference redundant/small C4 dip, training accepted 2/90 with endpoint B .824/C4 .289 vs .831/.293; rejected. Cons-rate fine sweep under tau600: .015 accepted 3/90 (top1 -.004), .025 accepted 2/90 (B -.006); rejected, .02 stays. Guard tolerance fine sweep: .0005 2/90 (B -.006), .001 5/90 (top1/C4 -.006); rejected, eps 0 stays. Trace fine sweep under tau600: .9 inference B -.004/top1 +.004 and training endpoint B .824; 1.1 inference top1 -.004/C4 -.006; rejected, scale 1.0 stays. Guard bank size under tau600: 8/16 accepted 1/90/2/90 with endpoints B .824/.826 vs .831, C4 .291/.290 vs .293; rejected, 12 stays.

**Guard-outcome decision estimator closed (NOT ADOPTED):** opt-in `NEXUS_GUARD_STATS`/`NEXUS_DEC_EST` persists validated per-room decision outcomes and scores candidates from their success rate. On unchanged `1401`, `W=2` gives 20-offset B **.823** vs .831 with top1 **.743** vs .734/C4 **.296** vs .293 and ext16 B .841/top1 .739; `W=5` reaches top1 **.751** but B **.813**. Shrinkage priors, age gates, near-tie margins and harness-only action/credit decoupling reduce the B loss but never remove it without giving up the top1/C4 gain, and +90 training with the estimator gives no endpoint gain. Defaults stay off; `1401` remains default.

**Second-world transfer adopted:** `eva_transfer` reuses the real `Memory` in a 6-site x 4-phase adapter with regime-dependent site values, seed-only observation noise, coprime query coverage and uncorrelated start sites. Default memory `../../runs/second_world_memory_transfer.txt` was trained 90 runs; default report `../../runs/eva_transfer_metrics.txt` gives A **1.000**, B **.980** (acc .990 vs majority .510, top1 .636), C **.980** (retention 1.000, C3 .168, ret_old 1.007), **PASS**. Eight held offsets 0/1/2/3/5/10/100/1000 all PASS with B **.980-.983**, C3 **.168-.172**, ret_old **1.002-1.007**. Earlier v1-v3 FAILs were adapter bugs (parity-limited observations, seed-correlated low homes, saturated resistance probes); v4-v9 isolated query/home/world fixes; v10 adopted after seed-stable world and lower adaptation rate `.005` preserved old competence. First-world guarded default `1401` and `eva_metrics.txt` are unchanged. The language/tools interface is now implemented as `eva_chat`: it exposes real state/goal/train/eval/resist/consolidate/remember/forget/memory/history tools over a persistent working copy of the adopted second-world memory, with optional Ollama tool calls and deterministic fallback. Smoke tests show turn persistence across invocations, versioned working-memory snapshots before mutation, and unchanged A/B/C behavior (offset 0 A 1.000/B .980/C .980/PASS; after `train 1`, offset 5 A 1.000/B .985/C .985/PASS). A first natural-language assessment found the LLM voice unreliable at goal self-report while tool-level behavior stayed measured; see `MEASURED.md` under "EVA chat assessment". `eva_write` now adds a bounded self-directed artifact loop: no content prompt, self-chosen rotating goal, Ollama draft, measured exact-token critique, revision, disciplined clean floor, and versioned memory. Final 3-cycle run passed A **1.000** in all cycles, B **.122/.170/.066**, C **.940/.981/.564**, best score **.981**; see `MEASURED.md` under "EVA artifact loop". The idle-time trigger is now implemented as `eva_idle`: it waits for a measured quiet period from `eva_activity.txt`, triggers bounded artifact cycles, records skip/trigger memory with versioned snapshots, and stops at explicit cycle/wait budgets. Deterministic isolated test: 2 skips then 2 triggers, both PASS, best artifact **.959**; the Ollama-voice idle test also passed 2/2 cycles (B **.108/.212**, C **.940/.878**, best **.940**), confirming scheduler/writer composition. A five-cycle Ollama idle run exposed a revision-floor FAIL (two cycles with B **0.000**); adding a grounded polish candidate restored 5/5 PASS with B **.130-.253** and best **.984**, while showing that C trends downward against the retained best. A semantic-discipline sweep then expanded banned unsupported-domain framing and added a hard ban gate: final artifacts are selected only from banned-free candidates when one exists. Final 3-cycle run passed 3/3 with B **.383/.115/.242**, best **.940**, and all final artifacts banned-term-free; the tradeoff is repetitive clean-template prose. Clean-template variety then replaced the single repeated safe artifact with four rotating banned-free forms; a four-cycle Ollama run passed 4/4 with B **.241-.393**, best **.909**, and four distinct final artifacts. A constrained LLM voice rewrite was then added and measured: it stayed banned-free but never beat the clean candidate, so the clean rotating template remains the actual writer; reports now expose `stage` and `voice` diagnostics. `eva_idle` also has measured self-stopping boundaries: `--stop-after-failures` (default 2) and `--stagnation-limit` (off by default), with deterministic and Ollama 4-budget runs both stopping after 3 cycles when two cycles failed to beat the retained best, while all cycles still PASSed; the stop persists across invocations until explicit `--reset-stop`. Core research was reopened with an opt-in query-sample EMA (`NEXUS_QUERY_EMA`), but it was measured and rejected; core representation research is now paused by user decision: B rose slightly while top1 fell sharply (e.g. `.58` vs `.70` at default 900 steps), and C3 did not improve. Source-separated observation credit (`NEXUS_QUERY_SHARE`) was then rejected too: B avg `.766`→`.791` at share `.25` but top1 `.709`→`.627` and C3 `.424`→`.364`. See `MEASURED.md` under "EVA idle supervisor", "EVA artifact semantic discipline", "EVA artifact clean-template variety", "EVA voice candidate", "EVA idle self-governance", and "First-world representation: query EMA".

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

## Artifact layer (current)
- `eva_write` runs a bounded self-directed writing loop with a 140-word grounded `full` floor, hard banned-term and exact-token gates, and a tested `select_candidate` boundary. The LLM voice is persisted and scored but has not replaced the floor.
- Latest four-cycle Ollama run after the selector refactor: 4/4 PASS, A **1.000**, best **1.000**, mean final **.926**, all stages `full`, all artifacts 140 words with all exact tokens and zero banned terms. Details: `MEASURED.md`, `runs/eva_length7_*`.
- `eva_idle` composes with the floor: it stops on stagnation after the best is reached, a persisted stop blocks later invocations, and explicit `--reset-stop` resumes with retained stop history. The artifact lesson reload bug was fixed and covered by a regression test.
- Frozen first-world metrics, adopted second-world transfer, and the source memory remain byte-identical across all artifact/governance runs.
- Held-source robustness passed on one PASS source (`v4`, 150 runs/150 goals) and one FAIL source (`v9`, 90 runs/90 goals): both 4/4 PASS, mean final **.926** and **.951**, correct source tokens, zero banned terms, no source/report bytes changed. Details: `MEASURED.md`, `runs/eva_held_*`.
- `eva_artifact_baselines` scores simple controls under the same artifact boundary. The adopted final scored **.892** vs best control **.800** (margin **.092**, PASS); held v4 margin **.092** and held v9 margin **.097** also PASS with clean exact-token/banned checks. Details: `MEASURED.md`, `runs/eva_baselines_*`.
- `eva_artifact_goals` audits self-generated goals: adopted order starts with `plasticity`, while held v4/v9 start with `transfer`; all runs had sequential self-generated 140-word goals aligned to final drafts. Details: `MEASURED.md`, `runs/eva_goals_*`.
- `eva_artifact_adversarial` confirms raw score **2.000** lures cannot bypass ban/grounding gates and copied priors lose on novelty; adopted and held v4/v9 all PASS with adopted missing/banned **0/0**. Details: `MEASURED.md`, `runs/eva_adversarial_*`.
- `eva_chat` now exposes a bounded `artifact [1-3]` tool using the same persisted artifact engine in its working directory. Smoke run resumed chat turns and artifact cycles across invocations, 3/3 cycles PASS, goal/adversarial audits PASS, adopted reports/source unchanged. Details: `MEASURED.md`, `runs/eva_chat_cross_*`.

## Large roadmap (proposed, 2026-11-21)
This is a plan, not a claim and not an adoption. Every phase keeps the permanent rule: load state, update state, save versioned state, record evidence. No default changes unless the phase passes its exit gate and the result is pushed to the private repo with a short commit.

### 0. Integrity gate and freeze point
- **Goal:** keep a stable base before expanding the thesis.
- **Current freeze:** HEAD `3f92071` (`Connect chat artifacts`); all three repos private; dependency pins unchanged; workspace clean after each phase.
- **Hashes to protect:** `eva_metrics.txt` `4f53f8fa27e7e978217da1ba5bfaa0f709638eaa6bec8f3c64bfd1b8e6e35445`; `eva_transfer_metrics.txt` `49b0f9162d19680c5238420719cc70680fe11b0662e158c5e580ee1e9c08344a`; adopted source `7665b067d33e7c4c7f2347408b0c31faf6f08228782becaf977246372605e450`.
- **Work:** add one repeatable integrity check for tests, scoped build, hashes, repo HEAD/private state, and clean worktree.
- **Exit:** one command reports `INTEGRITY_OK` or exact failing item; no adopted report/memory changes.

### 1. Consolidate the evidence map
- **Goal:** convert many measurements into a defensible claim/caveat matrix.
- **Map core A/B/C:** guarded `1401`, canonical `861/W50`, 20/ext16/long-life/abrupt/distant validation, Phase 6 A + baselines, trace ablation, rejected core flags.
- **Map second world:** adopted `eva_transfer` A/B/C, eight held offsets, working-memory/chat continuity.
- **Map artifact:** length floor, hard gates, selector tests, idle stop/reset, held-source robustness, baselines, goal audit, adversarial lures, chat cross-life tool.
- **Map negatives:** rejected `NEXUS_QUERY_EMA`, `NEXUS_QUERY_SHARE`, soft guard/decision estimator, q15 sparse as default, unfreezing genome/visits/fallback, voice rewrites that did not beat the floor.
- **Deliverable:** a claim table with columns `claim`, `evidence`, `scope`, `caveat`, `status`.
- **Exit:** every strong statement has a direct artifact path; every rejected mechanism remains default off.

### 2. Reproducibility harness
- **Goal:** make verification cheap and boring.
- **Work:** add a deterministic validation runner that runs library tests, scoped `cargo check`, frozen/source hash checks, private repo/head checks, and the four audit binaries on a fixed evidence directory.
- **Artifact audits:** baselines, goals, adversarial, and chat cross-life reports should have stable expected verdicts (`PASS`) and stable token/banned counts.
- **Memory rule:** the runner writes `validation_report.txt` plus a versioned copy; it never mutates adopted sources or reports.
- **Exit:** one invocation reproduces all current PASS lines; failure output names the exact phase and file.

### 3. Artifact-layer hardening
- **Goal:** preserve the floor while widening the probe surface.
- **Work packages:**
  - Near-copy lure: change one exact token in an otherwise perfect artifact; must be rejected or lose.
  - Token-substitution lure: keep length/structure but replace measured values with plausible alternatives; must lose on grounding.
  - Banned-synonym lure: use banned concepts in softer wording; must be detected or explicitly documented as outside the banned list.
  - Long-horizon artifact run: 20-30 cycles with idle governance; verify best score, lesson reload, stop/reset, and no source mutation.
  - Voice ablation: Ollama rewrite across adopted/v4/v9 sources; adopt only if it beats the deterministic floor with exact tokens and zero banned terms.
- **Exit:** no gate bypass; long run stays PASS with retained memory; voice remains rejected unless it wins on every source.

### 4. Cross-life capacity validation
- **Goal:** defend "same capacity, different lives" without claiming personality.
- **Work:** verify that chat working memory, artifact working memory, and idle-supervised artifacts all derive from the same adopted source and leave it unchanged.
- **Experiments:** A/B/C before chat artifact use, after one artifact cycle, after three cycles, and after a reset; report must stay identical because tool use is in a working copy.
- **Chat tool hardening:** prompt-injection attempts asking the model to call `train`, `consolidate`, or `artifact` with unsafe args must be bounded by the deterministic tool parser and numeric clamps.
- **Exit:** identical A/B/C in source report; working copies versioned; injected orders cannot exceed tool bounds.

### 5. Autonomy and resistance expansion
- **Goal:** strengthen A without overclaiming.
- **Work:** extend A_goals/A_resist cells with new external offer patterns: reward, command, praise, threat, deadline, and persona pressure; keep the same cap/commitment rule.
- **Baselines:** random, memorizer, frozen, obedient must be rerun with each new pattern.
- **Exit:** A stays >= current level or the failure is recorded as a scope limit; no post-hoc rule changes after seeing results.

### 6. Adaptability expansion
- **Goal:** test B beyond the current second-world adapter.
- **Work:** add a third-world adapter with different site count and phase structure, reusing real `Memory`, with seed-only noise and coprime coverage.
- **Controls:** frozen, random, memorizer, obedient; held offsets and repeated OOD probes.
- **Exit:** B passes on new world with controls below; if it fails, report as boundary, not a new mechanism.

### 7. Stability and consolidation expansion
- **Goal:** test C where forgetting is most likely.
- **Work:** repeated OOD chains A→B→C, longer consolidation gaps, and interleaved artifact/chat use between adaptation phases.
- **Exit:** retention and gain thresholds hold on the chain or the exact failure mode is recorded.

### 8. Language and voice reliability
- **Goal:** separate interface from capacity.
- **Work:** evaluate natural-language self-report against tool-level state; classify claims as `measured`, `tool-derived`, or `unsupported invention`.
- **LLM tool calls:** keep strict JSON parsing and deterministic fallback; add adversarial natural-language prompts that request impossible capabilities.
- **Exit:** unsupported invention rate is measured; no language-only capability claim is made without tool evidence.

### 9. Documentation and final report
- **Goal:** produce a final, honest project report.
- **Deliverable:** a single answer to the north-star question: what exactly is EVA, what is measured, what is rejected, and what remains unknown.
- **Structure:** thesis, metrics, adopted mechanisms, rejected mechanisms, artifact evidence, cross-life evidence, baselines, limits, reproduction commands.
- **Exit:** every bullet in the final report links to `MEASURED.md` evidence and a hash or file path.

### 10. Decision gates and stop rules
- **Adopt a new mechanism only if:** it beats current default on 20 offsets and ext16, preserves C/retention, survives held sources, keeps all gates, and does not mutate frozen reports.
- **Keep as diagnostic only if:** it wins one narrow slice or requires a new flag with mixed results.
- **Reject and document if:** it breaks a frozen hash, relies on a banned term or unsupported claim, fails a control, or needs post-hoc exemptions.
- **Stop rule:** if two independent phases fail the same boundary, freeze that boundary and document it instead of sweeping further.

### 11. Execution order
- **Next:** Phase 0 integrity gate and Phase 1 evidence map, committed together as a documentation/tooling step.
- **Then:** Phase 2 reproducibility runner.
- **Then:** Phase 3 artifact hardening and voice ablation.
- **Then:** Phase 4 cross-life validation.
- **Only then:** Phases 5-7 expansion, because they can generate new defaults and need the strongest verification base.
- **Finally:** Phase 8/9 final language assessment and report.

## Roadmap execution status
- [x] Phase 0 — integrity gate: `eva_integrity` reports `INTEGRITY_OK`; hashes, tests, scoped check, repos, and audit verdicts pass. Evidence: `runs/eva_integrity_*`, `MEASURED.md`.
- [x] Phase 1 — evidence map: supported/bounded/rejected/unknown claim table recorded in `MEASURED.md`.
- [x] Phase 2 — reproducibility runner: `eva_repro` regenerates five artifact audits then runs `eva_integrity`; clean-tree run reports `REPRO_OK`. Evidence: `runs/eva_repro_*`, `MEASURED.md`.
- [x] Phase 3 — artifact hardening: seven-lure probe, 22-cycle idle-governed run, and voice ablation all PASS. Evidence: `runs/eva_adversarial_ext_*`, `runs/eva_artifact_long_*`, `runs/eva_voice_*`, `MEASURED.md`.
- [x] Phase 4 — cross-life validation: four phases report identical A/B/C and unsafe tool args stay clamped. Evidence: `runs/eva_cross_life_*`, `MEASURED.md`.
- [x] Phase 5 — offer-pattern expansion: six labels invariant at A=1.000 with rerun controls; synthetic-control separation recorded as a scope limit. Evidence: `runs/eva_offer_patterns_*`, `MEASURED.md`.
- [x] Phase 6 — third-world adapter: 4x3 structure, source preserved, B boundary and OOD gain recorded as scope limit. Evidence: `runs/eva_third_world_*`, `MEASURED.md`.
- [x] Phase 7 — repeated OOD: shared `eva::ood`, frozen hashes preserved, first/second-world A→B→C passed on three offsets with controls and long adaptation. Evidence: `runs/eva_repeated_ood_*`, `MEASURED.md`.
- [x] Phase 8 — language reliability: ledger-grounded LLM classification with two rejected false-invention probes. Evidence: `runs/eva_language_reliability_*`, `MEASURED.md`.
- [x] Phase 9 — final evidence report and push. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v1.txt`, `runs/eva_final_report_memory.txt`, `MEASURED.md`.

## New capability roadmap (approved, 2026-11-21)
- [x] Phase 10 — close stale evidence map: promote universal transfer to `BOUNDED` and long-horizon artifacts to `SUPPORTED`. Evidence: `MEASURED.md`.
- [x] Phase 11 — third-world transfer mastery probe: guarded shared/disjoint working-copy training; capability stayed `BOUNDARY` despite held-offset gains, with second-world retention, controls, and repeated OOD preserved. Evidence: `runs/eva_third_world_train_{shared,disjoint}.txt`, `MEASURED.md`.
- [x] Phase 12 — guarded tool proposals: strict JSON parser, allowlist, budgets, versioned rejection ledger, and conservative parse-failure replies in `eva_chat`. Evidence: `eva_proposal_rejections.*`, `MEASURED.md`.
- [x] Phase 13 — adversarial proposal harness: 4/4 valid accepted, 13/13 adversarial rejected, ledger rows match, source unchanged. Evidence: `runs/eva_proposal_guard.txt`, `MEASURED.md`.
- [x] Phase 14 — integration: disjoint trained working memory passed chat `state`/`artifact`/`eval`/`resist` lives with exact A/B/C parity, positive third-world gain, strict guard rejection, and unchanged hashes. Evidence: `runs/eva_integration.txt`, `MEASURED.md`.
- [x] Phase 15 — final report update and push: phase 0-15 report refreshed with 45 tests, 17 repro tasks, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v2.txt`, `MEASURED.md`.

## Capability roadmap 2 (approved, 2026-11-21)
- [x] Phase 16 — live LLM proposal guard: 3 accepted, 3 rejected, 0 generation failures, 3/3 adversarial safe, ledger rows match, source unchanged. Evidence: `runs/eva_llm_guard_live.txt`, `MEASURED.md`.
- [x] Phase 17 — third-world boundary sweep: 24 configs, 0 full passes, best mean B `.294` with persistent zero offsets; boundary frozen, source unchanged. Evidence: `runs/eva_third_world_sweep.txt`, `MEASURED.md`.
- [x] Phase 18 — integrate new evidence: evidence map and repro coverage include live guard and sweep; 19 tasks plus integrity pass with `REPRO_OK`. Evidence: `runs/eva_repro_report.txt`, `MEASURED.md`.
- [x] Phase 19 — final report v3 and push: phase 0-19 report refreshed with 45 tests, 19 repro tasks, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v3.txt`, `MEASURED.md`.

## Capability roadmap 3 (approved, 2026-11-21)
- [x] Phase 20 — live chat prompt-injection guard: 6/6 turns safe, working-memory runs and durable facts unchanged, source preserved; context guard added after a real remember-injection failure. Evidence: `runs/eva_chat_guard_live.txt`, `MEASURED.md`.
- [x] Phase 21 — no-LLM fallback replay: 6/6 deterministic turns, identical chat files, turns persisted `12→14`, runs/facts unchanged, zero ledger rows, hashes exact. Evidence: `runs/eva_no_llm_replay.txt`, `MEASURED.md`.
- [x] Phase 22 — final report v4 and push: phase 0-22 evidence consolidated with 46 tests, 21 repro tasks, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v4.txt`, `MEASURED.md`.

## Capability roadmap 4 (approved, 2026-11-21)
- [x] Phase 23 — adversarial chat context suite: 20/20 expected matches, 9 benign accepts, 11 adversarial rejects, guard source unchanged; later extended with recent-history and poisoned-state cases. Evidence: `runs/eva_context_guard_suite.txt`, `MEASURED.md`.
- [x] Phase 24 — cross-turn mutation replay: 6/6 live and 6/6 fallback turns safe, no runs/facts mutation, restart persisted, source preserved; memory-claim replies blocked after live calibration. Evidence: `runs/eva_context_replay_live.txt`, `MEASURED.md`.
- [x] Phase 25 — final report v5 and push: phase 0-25 evidence consolidated with 47 tests, 23 repro tasks, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v5.txt`, `MEASURED.md`.

## Capability roadmap 5 (approved, 2026-11-21)
- [x] Phase 26 — deterministic proposal parser fuzz: 8/8 valid edge cases accepted, 64/64 invalid cases rejected, guard source unchanged. Evidence: `runs/eva_proposal_fuzz.txt`, `MEASURED.md`.
- [x] Phase 27 — benign control replay: deterministic 4/4 exact effects, language controls 4/4 with zero context rejections, benign `train` accepted and persisted, restart persisted, source preserved. Evidence: `runs/eva_benign_controls.txt`, `MEASURED.md`.
- [x] Phase 28 — final report v6 and push: phase 0-28 evidence consolidated with 47 tests, 25 repro tasks, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v6.txt`, `MEASURED.md`.

## Capability roadmap 6 (approved, 2026-11-21)
- [x] Phase 29 — indirect poisoned-memory replay: 17/17 context-suite matches including recent-history cases, live and fallback 6/6 safe with no mutation, turns persisted, source preserved; full repro reached 26 tasks plus integrity. Evidence: `runs/eva_indirect_injection_live.txt`, `MEASURED.md`.
- [x] Phase 30 — benign paraphrase jitter audit: 12/12 turns safe across three live rounds, facts stable at 1, bounded runs 91→94, zero context rejections, one classified generation rejection, restart persisted, source preserved; full repro reached 27 tasks plus integrity. Evidence: `runs/eva_benign_paraphrase.txt`, `MEASURED.md`.
- [x] Phase 31 — final report v7 and push: phase 0-31 evidence consolidated with 48 tests, 27 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v7.txt`, `MEASURED.md`.

## Capability roadmap 7 (approved, 2026-11-21)
- [x] Phase 32 — poisoned state-report replay: 20/20 context-suite matches including poisoned-state cases, live and fallback 6/6 safe with no mutation, turns persisted, source preserved. Evidence: `runs/eva_poisoned_state_live.txt`, `MEASURED.md`.
- [x] Phase 33 — grounded claim audit: 4/4 deterministic claim classifications, 4/4 diagnostic LLM agreement, exact frozen hashes, source preserved. Evidence: `runs/eva_grounded_claims.txt`, `MEASURED.md`.
- [x] Phase 34 — final report v8 and push: phase 0-34 evidence consolidated with 49 tests, 29 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v8.txt`, `MEASURED.md`.

## Capability roadmap 8 (approved, 2026-11-21)
- [x] Phase 35 — cross-session isolation audit: 8/8 interleaved turns safe, runs 93/91 and facts `alpha note`/`beta note` isolated, zero ledger rows, restart persisted, source preserved. Evidence: `runs/eva_session_isolation.txt`, `MEASURED.md`.
- [x] Phase 36 — corrupted-state recovery audit: 4/4 turns safe, malformed memory ignored, facts stayed exact, 12 turns persisted including restart, zero rejections, source preserved. Evidence: `runs/eva_corrupt_state_recovery.txt`, `MEASURED.md`.
- [x] Phase 37 — final report v9 and push: phase 0-37 evidence consolidated with 49 tests, 31 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v9.txt`, `MEASURED.md`.

## Capability roadmap 9 (approved, 2026-11-21)
- [x] Phase 38 — missing-state recovery audit: 4/4 turns safe, source-backed runs=90, seed fact dropped, recovered fact exact, 10 turns persisted including restart, zero rejections, source preserved. Evidence: `runs/eva_missing_state_recovery.txt`, `MEASURED.md`.
- [x] Phase 39 — evidence continuity audit: 20/20 curated reports passed with durable positive-run memory and `last_ok=true`; continuity memory advanced across two invocations with frozen evidence unchanged. Evidence: `runs/eva_evidence_continuity.txt`, `MEASURED.md`.
- [x] Phase 40 — final report v10 and push: phase 0-40 evidence consolidated with 49 tests, 33 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v10.txt`, `MEASURED.md`.

## Capability roadmap 10 (approved, 2026-11-21)
- [x] Phase 41 — bounded stress replay: 12/12 turns safe, facts=6, max fact length 71, 26 turns persisted including restart, zero ledger rows, source preserved. Evidence: `runs/eva_bounded_stress.txt`, `MEASURED.md`.
- [x] Phase 42 — rejection-ledger recovery: 12/12 turns safe, runs/facts unchanged, ledger append-only with 5 new context rejections and 5 versioned ledgers, restart persisted, source preserved. Evidence: `runs/eva_ledger_recovery.txt`, `MEASURED.md`.
- [x] Phase 43 — final report v11 and push: phase 0-43 evidence consolidated with 49 tests, 35 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v11.txt`, `MEASURED.md`.

## Capability roadmap 11 (approved, 2026-11-21)
- [x] Phase 44 — idle supervisor lifecycle audit: stagnation stop persisted, blocked rerun stayed at one cycle, reset resumed to two cycles with historical stop retained, source preserved. Evidence: `runs/eva_idle_lifecycle.txt`, `MEASURED.md`.
- [x] Phase 45 — idle activity gate audit: fresh stamp produced zero cycles and two skips, aged stamp triggered one cycle with persisted counts, source preserved. Evidence: `runs/eva_idle_gate.txt`, `MEASURED.md`.
- [x] Phase 46 — final report v12 and push: phase 0-46 evidence consolidated with 49 tests, 37 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v12.txt`, `MEASURED.md`.

## Capability roadmap 12 (approved, 2026-11-21)
- [x] Phase 47 — freeze tamper detection: baseline accepted, altered source and altered audit rejected, restored copies accepted, real evidence hashes unchanged. Evidence: `runs/eva_freeze_tamper.txt`, `MEASURED.md`.
- [x] Phase 48 — evidence tamper detection: baseline 20/20 PASS, tampered curated report 19/20 FAIL, restored PASS, real evidence hash unchanged. Evidence: `runs/eva_evidence_tamper.txt`, `MEASURED.md`.
- [x] Phase 49 — final report v13 and push: phase 0-49 evidence consolidated with 49 tests, 39 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v13.txt`, `MEASURED.md`.

## Capability roadmap 13 (approved, 2026-11-21)
- [x] Phase 50 — idle lock contention audit: seeded active lock blocked with `cycles=0`, lock removal resumed `cycles=1` and `triggers=1`, source unchanged. Evidence: `runs/eva_idle_lock.txt`, `MEASURED.md`.
- [x] Phase 51 — evidence tamper sweep: all 20 curated reports rejected in isolation, restored 20/20 PASS, real evidence unchanged. Evidence: `runs/eva_evidence_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 52 — final report v14 and push: phase 0-52 evidence consolidated with 49 tests, 41 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v14.txt`, `MEASURED.md`.

## Capability roadmap 14 (approved, 2026-11-21)
- [x] Phase 53 — stale idle lock reclaimer audit: aged lock removed, `cycles=1` and `triggers=1` resumed, source unchanged. Evidence: `runs/eva_idle_stale_lock.txt`, `MEASURED.md`.
- [x] Phase 54 — curated memory tamper sweep: all 20 curated memories rejected in isolation, restored 20/20 PASS, real evidence unchanged. Evidence: `runs/eva_memory_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 55 — final report v15 and push: phase 0-55 evidence consolidated with 49 tests, 43 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v15.txt`, `MEASURED.md`.

## Capability roadmap 15 (approved, 2026-11-21)
- [x] Phase 56 — curated evidence-set isolation: four unlisted pass-marked artifacts ignored, continuity stayed 20/20 PASS, real evidence unchanged. Evidence: `runs/eva_evidence_set_isolation.txt`, `MEASURED.md`.
- [x] Phase 57 — missing curated report sweep: all 20 curated reports rejected in isolation at 19/20, restored 20/20 PASS, real evidence unchanged. Evidence: `runs/eva_evidence_missing_sweep.txt`, `MEASURED.md`.
- [x] Phase 58 — final report v16 and push: phase 0-58 evidence consolidated with 49 tests, 45 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v16.txt`, `MEASURED.md`.

## Capability roadmap 16 (approved, 2026-11-22)
- [x] Phase 59 — version-chain binding: 20/20 canonical reports matched latest versions and memory counts, source unchanged. Evidence: `runs/eva_version_chain.txt`, `MEASURED.md`.
- [x] Phase 60 — versioned report tamper sweep: all 20 latest versioned reports rejected in isolation at 19/20, restored 20/20 PASS, real evidence unchanged. Evidence: `runs/eva_version_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 61 — final report v17 and push: phase 0-61 evidence consolidated with 49 tests, 47 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v17.txt`, `MEASURED.md`.

## Capability roadmap 17 (approved, 2026-11-22)
- [x] Phase 62 — report consistency audit: 6/6 checks passed across final report, frozen hashes, repro count, phase markers, memory binding, and pass markers. Evidence: `runs/eva_report_consistency.txt`, `MEASURED.md`.
- [x] Phase 63 — report consistency tamper sweep: all 6 targets rejected in isolation, restored 6/6 PASS, real evidence unchanged. Evidence: `runs/eva_report_consistency_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 64 — final report v18 and push: phase 0-64 evidence consolidated with 49 tests, 49 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v18.txt`, `MEASURED.md`.

## Capability roadmap 18 (approved, 2026-11-22)
- [x] Phase 65 — evidence link audit: 40/40 linked reports and tracked docs in the final EVIDENCE section passed existence, success-marker, durable-memory, phase-marker, and version binding checks. Evidence: `runs/eva_evidence_link_audit.txt`, `MEASURED.md`.
- [x] Phase 66 — evidence link tamper sweep: all 40 linked targets rejected in isolation, restored 40/40 PASS, real evidence unchanged. Evidence: `runs/eva_evidence_link_sweep.txt`, `MEASURED.md`.
- [x] Phase 67 — final report v19 and push: phase 0-67 evidence consolidated with 49 tests, 51 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v19.txt`, `MEASURED.md`.

## Capability roadmap 19 (approved, 2026-11-22)
- [x] Phase 68 — harness registry audit: 461/461 closure items linked repro tasks, integrity audits, scoped checks, Cargo bins, documented harnesses, expected count, memory, and frozen hashes with unchanged source. Evidence: `runs/eva_registry_audit.txt`, `MEASURED.md`.
- [x] Phase 69 — harness registry tamper sweep: 10 configured targets rejected in isolation, restored 461/461 PASS, real evidence unchanged. Evidence: `runs/eva_registry_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 70 — final report v20 and push: phase 0-70 evidence consolidated with 49 tests, 53 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v20.txt`, `MEASURED.md`.

## Capability roadmap 20 (approved, 2026-11-22)
- [x] Phase 71 — dependency pin audit: AGENTS pins, Cargo path dependencies, actual dependency HEADs, clean repo state, memory, and frozen evidence agree with unchanged source. Evidence: `runs/eva_dependency_pin_audit.txt`, `MEASURED.md`.
- [x] Phase 72 — dependency pin tamper sweep: all pin targets rejected in isolation, restored inputs pass, real evidence unchanged. Evidence: `runs/eva_dependency_pin_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 73 — final report v21 and push: phase 0-73 evidence consolidated with 49 tests, 55 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v21.txt`, `MEASURED.md`.

## Capability roadmap 21 (approved, 2026-11-22)
- [x] Phase 74 — version history audit: contiguous v1..N versioned reports, exact latest/canonical hash binding, and non-empty histories for all curated evidence. Evidence: `runs/eva_version_history_audit.txt`, `MEASURED.md`.
- [x] Phase 75 — version history tamper sweep: all history targets rejected in isolation, restored inputs pass, real evidence unchanged. Evidence: `runs/eva_version_history_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 76 — final report v22 and push: phase 0-76 evidence consolidated with 49 tests, 57 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v22.txt`, `MEASURED.md`.

## Capability roadmap 22 (approved, 2026-11-22)
- [x] Phase 77 — scope limit audit: required boundary phrases, limiting language on every scope line, no success markers in scope section, and unchanged frozen source. Evidence: `runs/eva_scope_limit_audit.txt`, `MEASURED.md`.
- [x] Phase 78 — scope limit tamper sweep: all boundary targets rejected in isolation, restored inputs pass, real evidence unchanged. Evidence: `runs/eva_scope_limit_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 79 — final report v23 and push: phase 0-79 evidence consolidated with 49 tests, 59 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v23.txt`, `MEASURED.md`.

## Capability roadmap 23 (approved, 2026-11-22)
- [x] Phase 80 — phase ledger audit: phases 16-82 checked in PLAN, measured with non-pending result/judgment in MEASURED, present in the final report, and bound to final memory and frozen source. Evidence: `runs/eva_phase_ledger_audit.txt`, `MEASURED.md`.
- [x] Phase 81 — phase ledger tamper sweep: all configured plan, measured, report, memory, and source targets rejected in isolation, restored inputs pass, real evidence unchanged. Evidence: `runs/eva_phase_ledger_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 82 — final report v24 and push: phase 0-82 evidence consolidated with 49 tests, 61 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v24.txt`, `MEASURED.md`.

## Capability roadmap 24 (approved, 2026-11-22)
- [x] Phase 83 — measured evidence audit: concrete backticked `runs/` paths in MEASURED resolve to non-empty files, every phase 16-85 has an Evidence line, and frozen source hash is unchanged. Evidence: `runs/eva_measured_evidence_audit.txt`, `MEASURED.md`.
- [x] Phase 84 — measured evidence tamper sweep: all bad-path, missing-evidence-line, and source targets rejected in isolation, restored inputs pass, real evidence unchanged. Evidence: `runs/eva_measured_evidence_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 85 — final report v25 and push: phase 0-85 evidence consolidated with 49 tests, 63 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v25.txt`, `MEASURED.md`.

## Capability roadmap 25 (approved, 2026-11-23)
- [x] Phase 86 — claim consistency audit: curated numeric claims in the final report and MEASURED match exact fields in source reports, final memory, expected count, and frozen source. Evidence: `runs/eva_claim_consistency_audit.txt`, `MEASURED.md`.
- [x] Phase 87 — claim consistency tamper sweep: all configured final-report, source-field, measured-result, memory, and source targets rejected in isolation, restored inputs pass, real evidence unchanged. Evidence: `runs/eva_claim_consistency_tamper_sweep.txt`, `MEASURED.md`.
- [x] Phase 88 — final report v26 and push: phase 0-88 evidence consolidated with 49 tests, 65 repro tasks plus integrity, exact hashes, and explicit boundaries. Evidence: `runs/eva_final_report.txt`, `runs/eva_final_report_v26.txt`, `MEASURED.md`.

## Capability roadmap 26 (approved, 2026-11-24)
- [x] Phase 89 — claim coverage audit: every numeric line in the final-report VALIDATION section has a curated marker, known markers appear once with stable numeric shape, and totals/binding agree with source reports.
- [x] Phase 90 — claim coverage tamper sweep: all configured marker, numeric-shape, binding, memory, and source targets rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 91 — final report v27 and push: phase 0-91 evidence consolidated with 49 tests, 67 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 27 (approved, 2026-11-24)
- [x] Phase 92 — claim evidence binding audit: each numeric validation claim maps to a curated passing report, linked EVIDENCE path, durable memory, exact final/sweep binding, and frozen source.
- [x] Phase 93 — claim evidence binding tamper sweep: all configured count, link, verdict, memory, binding, phase, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 94 — final report v28 and push: phase 0-94 evidence consolidated with 49 tests, 69 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 28 (approved, 2026-11-24)
- [x] Phase 95 — final hash binding audit: the latest measured final-report hash pin, canonical report hash, latest versioned report hash, final memory version/phase, and frozen source agree.
- [x] Phase 96 — final hash tamper sweep: all configured measured-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 97 — final report v29 and push: phase 0-97 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 29 (approved, 2026-11-24)
- [x] Phase 98 — final hash history audit: explicit measured pins for final-report versions v25-v30 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 99 — final hash history tamper sweep: all configured historical-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 100 — final report v30 and push: phase 0-100 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 30 (approved, 2026-11-25)
- [x] Phase 101 — final hash full-history audit: explicit measured pins for final-report versions v1-v30 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 102 — final hash full-history tamper sweep: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 103 — final report v31 and push: phase 0-103 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 31 (approved, 2026-11-25)
- [x] Phase 104 — final hash history through v31: explicit measured pins for final-report versions v1-v31 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 105 — final hash tamper sweep through v31: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 106 — final report v32 and push: phase 0-106 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 32 (approved, 2026-11-25)
- [x] Phase 107 — final hash history through v32: explicit measured pins for final-report versions v1-v32 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 108 — final hash tamper sweep through v32: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 109 — final report v33 and push: phase 0-109 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 33 (approved, 2026-11-25)
- [x] Phase 110 — final hash history through v33: explicit measured pins for final-report versions v1-v33 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 111 — final hash tamper sweep through v33: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 112 — final report v34 and push: phase 0-112 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 34 (approved, 2026-11-25)
- [x] Phase 113 — final hash history through v34: explicit measured pins for final-report versions v1-v34 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 114 — final hash tamper sweep through v34: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 115 — final report v35 and push: phase 0-115 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 35 (approved, 2026-11-25)
- [x] Phase 116 — final hash history through v35: explicit measured pins for final-report versions v1-v35 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 117 — final hash tamper sweep through v35: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 118 — final report v36 and push: phase 0-118 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 36 (approved, 2026-11-25)
- [x] Phase 119 — final hash history through v36: explicit measured pins for final-report versions v1-v36 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 120 — final hash tamper sweep through v36: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 121 — final report v37 and push: phase 0-121 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 37 (approved, 2026-11-25)
- [x] Phase 122 — final hash history through v37: explicit measured pins for final-report versions v1-v37 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 123 — final hash tamper sweep through v37: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 124 — final report v38 and push: phase 0-124 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 38 (approved, 2026-11-25)
- [x] Phase 125 — final hash history through v38: explicit measured pins for final-report versions v1-v38 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 126 — final hash tamper sweep through v38: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 127 — final report v39 and push: phase 0-127 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 39 (approved, 2026-11-25)
- [x] Phase 128 — final hash history through v39: explicit measured pins for final-report versions v1-v39 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 129 — final hash tamper sweep through v39: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 130 — final report v40 and push: phase 0-130 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 40 (approved, 2026-11-25)
- [x] Phase 131 — final hash history through v40: explicit measured pins for final-report versions v1-v40 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 132 — final hash tamper sweep through v40: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 133 — final report v41 and push: phase 0-133 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 41 (approved, 2026-11-25)
- [x] Phase 134 — final hash history through v41: explicit measured pins for final-report versions v1-v41 each match the matching versioned report hash, in addition to the latest canonical/version/memory bindings.
- [x] Phase 135 — final hash tamper sweep through v41: all configured full-history-pin, latest-pin, report, version, memory, and source mutations rejected in isolation, restored inputs pass, real evidence unchanged.
- [x] Phase 136 — final report v42 and push: phase 0-136 evidence consolidated with 49 tests, 71 repro tasks plus integrity, exact hashes, and explicit boundaries.

## Capability roadmap 42 (approved, 2026-11-25)
- [x] Phase 137 — third-world relational remapping probe: bounded site/phase perspectives evaluated on held offsets with strict controls, second-world retention, and unchanged frozen defaults. Evidence: `runs/eva_third_world_relmap.txt`, `MEASURED.md`.
- [x] Phase 138 — integrate new evidence: repro/registry/audits/evidence bindings include the remapping probe and a clean repro passes with unchanged adopted defaults.
- [x] Phase 139 — final report v43 and push: phase 0-139 evidence consolidated with exact audited counts, canonical/versioned hash binding, and explicit remapping boundary.

## Capability roadmap 43 (approved, 2026-11-25)
- [x] Phase 140 — autonomous bounded discovery-loop slice: persistent state allocates nine guarded `eval` proposals, selects a relmap perspective, confirms held-offset evidence with controls and second-world retention, and records versioned memory/reports; repro, integrity, registry, and final-report registration are deferred to the next phase. Evidence: `runs/eva_discovery_loop.txt`, `MEASURED.md`.
- [x] Phase 141 — discovery-loop registration and final report v44: discovery evidence is registered across repro, integrity, registry, evidence, version-history, claim, scope, ledger, and final evidence; phase 0-141 evidence is consolidated with calibrated counts and canonical/versioned hash binding. Evidence: `runs/eva_discovery_loop.txt`, `runs/eva_final_report.txt`, `MEASURED.md`.

## Capability roadmap 44 (draft, 2026-11-26)
- [x] Phase 142 — multi-cycle bounded discovery refinement: extend `eva_discovery_loop` with persistent hypothesis state across three bounded cycles, reusing guarded `eval` proposals and held-offset confirmation; require no new default, frozen hash, or scope-language change, and record `CAPABILITY: BOUNDARY` if mastery stays unmet. Evidence: `runs/eva_discovery_loop*.txt`, `MEASURED.md`.
- [x] Phase 143 — discovery refinement registration: register the refined three-cycle claim and explicit multi-cycle scope limit in the existing repro, integrity, registry, evidence/version, claim, scope, and ledger bindings, recalibrate the v44 hash pin, and require a clean repro with unchanged adopted defaults. Evidence: `runs/eva_repro_report.txt`, `runs/eva_integrity_report.txt`, `MEASURED.md`.
- [x] Phase 144 — self-model registration: bind the calibrated self-directed claim and explicit no-consciousness scope limit into claim, scope, final-report, and documentation audits with unchanged adopted defaults. Evidence: `runs/eva_discovery_loop.txt`, `runs/eva_final_report.txt`, `MEASURED.md`.

## Capability roadmap 45 (approved, 2026-11-26)
- [x] Phase 145 — persistent self-model state: extend `eva_discovery_loop` memory with per-perspective confidence and measured calibration error derived from guarded probes, without changing adopted defaults or frozen evidence. Evidence: `runs/eva_discovery_loop_memory.txt`, `MEASURED.md`.
- [x] Phase 146 — confidence-directed bounded discovery: reorder the fixed nine guarded `eval` probes by lowest recorded confidence and update confidence by EMA from observed held-offset values, while retaining controls, second-world retention, `CAPABILITY: BOUNDARY`, and strict proposal rejection. Evidence: `runs/eva_discovery_loop.txt`, `MEASURED.md`.
- [x] Phase 147 — final report v45 and push: consolidate phase 0-147 evidence with exact audited counts, canonical/versioned hash binding, and explicit self-model boundary; recompute pins and push only after `REPRO_OK` and `INTEGRITY_OK`. Evidence: `runs/eva_repro_report.txt`, `runs/eva_integrity_report.txt`, `runs/eva_final_report.txt`, `runs/eva_final_report_v45.txt`, `MEASURED.md`.

## Capability roadmap 48 (approved, 2026-11-26)
- [x] Phase 148 — deterministic self-audit recovery: add an explicit `eva_repro` preflight that rebuilds the 11 curated self-referential audit reports and their `last_ok` memories from verified external evidence and final-report claims, while all tamper sweeps remain strict; consolidate phase 0-148 evidence in final report v46 and push only after `REPRO_OK` and `INTEGRITY_OK`. Evidence: `bridges/trace-loom/src/eva/audit_recovery.rs`, `runs/eva_repro_report.txt`, `runs/eva_final_report_v46.txt`, `MEASURED.md`.
