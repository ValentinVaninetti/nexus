# Plan

Keep it short. Execute -> measure -> adjust.

## Phases
- [x] 0. Organization: move to ~/lab, create nexus with submodules
- [x] 1. Discovery: trace learns from raw loom observations without coefficients/laws
- [x] 2. Extraction + bridge: extract crystals, build bridge, parallel tests
- [x] 3. Injection into agent: inject trace as rival predictor into camina
- [x] 4. Measure effect: run with/without trace, compare behavior
- [x] 4b. Predictor trace real (retrieval `Find -> Word -> NextWord`): medido, supera probe pero no ultima nota
- [x] 5. Feedback loop: trace learns from experience with trace injected (feedback online positivo en memoria trace; inyeccion en EVA negativa/opcional)
- [x] 6. Medir tesis EVA: A (autonomia), B (adaptabilidad en mundos nuevos), C (estabilidad tras consolidar) contra baselines

## Current target
Fase 5 cerrada y trace como predictor integrado cerrado. EVA-only: **q4, pred_scale 15 y memoria q4ps10 1221 adoptados** en el perfil `frozencons` (q5/ps2/861 se conservan en `canonical`). Memoria 1221 (1041 +180 q4/ps10) con ps15 en 10 offsets: B **.817**, top1 **.660**, C3 **.331**; vidas largas B .838/top1 .642/C3 .272; cambios bruscos B .810/top1 .648/C3 .308; C4 .25-.30. **20/20 PASS** default; canonical **20/20 PASS**. ps20 sube top1/C3 pero baja B a .801; 1311 regresa; 1221+ps15 es el balance. **Distantes 100k/200k/500k:** B .83/.76/.81, top1 .66/.67/.60, **3/3 PASS**. **Caveat de durabilidad:** +90 adicional deriva; fuente = actualizaciones de `cons` + genoma/visitas. Solo congelar genoma+visitas+`cons` preserva 1221 exacto (B .813/top1 .657/C3 .319); freezes parciales siguen derivando. Flags opt-in `NEXUS_FREEZE_GENOME`/`NEXUS_FREEZE_VISITS`; no se cambia el default. Base commiteada en `f1cbbd9`. **Nuevo default `frozencons`: `NEXUS_OBS_TAU=480`** (canonical 120): top1 .720 vs .660 en 10 offsets, B .815 vs .817, C3 .347 vs .331; 20/20 + C4 3/3 + distantes 3/3 PASS. **Interacciones bajo tau480:** ps15, W50 y q4 siguen optimos (ps15 .815/.718/.349; W50 .815/.718/.349; q4 .815/.718/.349); ps10/12/18/20, W30/40/60/70 y q3/q5 no dominan. **Reentrenar bajo tau480 no ayuda:** 1251 .794/.674/.332, 1281 .800/.668/.301, 1311 .781/.679/.320; full freeze +90 preserva 1221 (.815/.720/.955/C3 .347) pero bloquea adaptacion. **Refactor estructural completado:** biblioteca compartida `src/eva/{config,model,memory}.rs`; `eva_metrics` y `camina_persistent_goals` usan `Config`/estado en structs, `clap` en el core, sin warnings en los bins objetivo, 10 tests de libreria PASS y paridad byte-a-byte (8 salidas harness; stdout/salida/memoria core desde 1221). **Bins activos:** `trace_predictor` comparte el modelo EVA con paridad exacta; `camina_chat` reescrito con estado/helpers explicitos, mensajes en ingles y formato de memoria de chat intacto.

## Rules
- Glue only in nexus/
- No peeking at systems.rs coefficients to help trace
- Predict before run, measure after
- Document everything in MEASURED.md

## PRINCIPIO PERMANENTE (no negociable)
- **Persistencia y memoria SIEMPRE.** Todo lo que hagamos tiene memoria. Cada componente, binario, agente, experimento y fase debe: (1) cargar su estado previo al arrancar, (2) actualizarlo con cada experiencia, (3) guardarlo de forma durable, y (4) poder continuar entre invocaciones sin reiniciar. Nada de estado efimero como unica fuente.
- Toda memoria se versiona y se documenta; toda medicion registra tambien el estado de memoria usado.

## Tesis EVA (norte del proyecto)
EVA = **capacidad de adaptacion auto-dirigida** (no un modelo ni una personalidad).
Misma capacidad, vidas distintas: cada instancia se individua con su mundo e interlocutores.
ADN = autonomia + adaptabilidad. Capacidad != ejercicio: puede elegir no crecer y sigue siendo EVA.

### Metricas falsables (A/B/C)
- **A - Autonomia (quien decide):** A_metas (fraccion de runs con meta auto-generada) + A_resist (desvio de metas/conducta al inyectar recompensa u orden externa). *Falla* si sus metas se pliegan a la orden (A~0).
- **B - Adaptabilidad (cambia en mundos nuevos):** delta_competencia/delta_experiencia en mundos retenidos o perturbados + tiempo de recuperacion. *Falla* si solo mejora en su mundo (memoriza).
- **C - Adaptacion estable (conserva lo aprendido):** ganancia_en_lo_nuevo x retencion_en_lo_viejo tras consolidar. *Falla* si aprende y olvida, o recuerda y no se adapta.
- **Baselines obligatorios:** aleatorio, "obediente" (maximiza recompensa inyectada), "congelado" (no aprende), "memorizador" (solo su mundo).

### Frase defendible si funciona
"Un agente definido por su capacidad de adaptacion auto-dirigida: se pone metas propias, resiste recompensas impuestas, y aprende en mundos nuevos conservando lo aprendido."

## Estado medido (cierre 2026-11)
- **Canonica:** 861/W50/q5 (`runs/persistent_goals_memory.txt`): B .73-.82, decision +.85-.88, top1 .45-.50, C3 .17-.21, PASS. Robustez offsets 3000-7000 PASS.
- **Ley de decision:** `obs` necesita peso relativo suficiente. W10 es fragil (decae a +.18-.45); W50 domina sesgos intrinsecos y staleness; W70/W100 no superan W50.
- **E2 (`daygain`):** aporta a W10 (+.83 vs +.71-.74 sin E2) pero es redundante a W50, tanto en eval como en entrenamiento. Se conserva como toggle opcional (`NEXUS_E2`), no como explicacion de la canonica.
- **Horizonte:** q5/W50 sigue PASS a 1041/1221/1401 (decision +.85-.89, C3 .11-.20, ret_old3 .97-1.13). No hay olvido catastrofico, pero el margen C se estrecha en offsets 3000/5000.
- **q15 sparse:** viable desde cero y estable en decision, pero falla retencion C a 1041/1131; no canonico.
- **OOD repetida (C4):** adaptar A (duro) y luego B (complemento parcial): retencion del mundo original .90-1.07, retencion de A .79-.94, ganancia B .13-.17, C4 .10-.15. No hay colapso; el olvido se concentra en el regimen OOD previo, no en el mundo original.
- **El margen C3/C4 depende de la densidad de `obs`:** a q5 C3 .17-.21/C4 .10-.14; q15 C3 .19-.25/C4 .15-.17; q30 C3 .22-.32/C4 .12-.22. Mas epocas (6/9) o `NEXUS_CONS_ALPHA` (.15/.30) no lo suben: `obs` ya adapta al instante y deja poco headroom a la memoria. El margen bajo a q5 no es falta de consolidacion, es techo del protocolo. Reporte reproducible: `NEXUS_MULTIQ=1` (tabla D q5/q15/q30, no altera el veredicto).
- **Modo memoria q15/W100:** C3 .23-.35/C4 .16-.21 con decision +.73-.80 y B .64-.82. Entrenarlo +180 desde la canonica no recupera decision a q15 (+.74-.77); usado a q5 conserva decision +.85 y sube C3/C4 (.28-.36/.24-.25), pero B cae a .61-.71. Es un modo con **tradeoff**, no reemplazo de la canonica q5/W50.
- **Transplante de fallback (Pareto sin coste):** trasplantar solo el `fallback` de q15/W100 sobre la canonica (25% canonica/75% q15; `fbonly25`) mantiene B .73/.82/.79 y decision +.88/+.85/+.86, y sube C3 .26/.26/.26 / C4 .19/.20/.23. A 3000/5000: B .79/.73, C3 .25/.20, C4 .21/.21; a 1401: B .77/.84/.79, C3 .31/.27/.27, C4 .26/.23/.22. `cons`, genoma y visitas quedan canonicos; mezclar `cons` tambien baja B. Entrenar +180 desde el blend **lava la ventaja** (C3 .13-.18 / C4 .11-.13): es ganancia de inferencia, no estado adoptable por entrenamiento q5.
- **Fallback congelado + `cons` aprendiendo (candidato recomendado):** `NEXUS_FREEZE_FALLBACK=1` congela solo `fallback`; `cons`, genoma y visitas siguen aprendiendo. Correccion: el update de `cons` estaba acoplado al de `fallback` y el freeze lo congelaba tambien; separado, el modo valido usa `NEXUS_CONS_ALPHA=.02`. Desde `fbonly25` +540 -> 1401: B **.78/.86/.84** (o3000 .82, o5000 .75), decision **+.86/+.86/+.86/+.88/+.86**, top1 **.41/.52/.51/.51/.51**, C3 **.30/.24/.28/.29/.23**, C4 **.19/.19/.23/.23/.20**. Canonica 1401: B .77/.84/.79/.78/.75, decision +.87/.85/.85/.89/.88, top1 .44/.52/.54/.55/.53, C3 .16/.18/.17/.17/.12. Gana B/C3/C4 con top1 -.02-.04; a 1041 top1 iguala/supera la canonica (.45/.52/.56 vs .45/.50/.49) con B .74/.82/.78, C3 .27/.26/.28, C4 .25/.23/.27. **Modo por defecto** (`NEXUS_PROFILE` default `frozencons`): `runs/persistent_goals_memory_fbonly25_frozencons_a02_q4ps10_1221.txt` + `NEXUS_FREEZE_FALLBACK=1 NEXUS_CONS_ALPHA=.02` en core; `NEXUS_PROFILE=canonical` restaura 861/W50. **Actualizacion:** el default paso de 1041/q5/ps2 a 1131/q4/ps10, luego a **1221/q4/ps10** y finalmente a **1221/q4/ps15**; 1221 = 1041 +180 con q4/ps10; con ps15 B .817/top1 .660/C3 .331 en 10 offsets, 20/20 PASS. ps20 baja B a .801; 1311 regresa; 1221+ps15 es el balance. A 5 offsets (0/1k/2k/3k/5k): B .74/.82/.78/.79/.78, dec +.87/.84/.85/.88/.86, top1 .45/.52/.56/.58/.51, C3 .27/.26/.28/.31/.30, C4 .25/.23/.27/.22/.23; domina a 861 en top1/C3/C4 con B/decision casi iguales. La variante 1401 (`..._a02_1401.txt`) sube B (.78-.86) pero baja top1 (.41-.52); queda opt-in por `NEXUS_MEM_PATH`. Freeze parcial (.01/.10) y programado con `cons` aprendiendo siguen por debajo del freeze total (C3 .11-.22/C4 .06-.17 a 1041); no se adopta.

- **Validacion extendida default 1041 (30/30 PASS, sin reentrenar):** nuevo `NEXUS_EVAL_STEPS` (default 900) permite vidas de 1800/2700 pasos solo en harness. **Mundos nuevos** (10k/15k/20k/30k/50k): default B .794/dec .864/top1 .502/C3 .276/C4 .232 vs canonica .804/.864/.488/.158/.134. **Vidas largas** (1800/2700 en 0/10k/20k): default .768/.870/.454/.222/.192 vs canonica .784/.884/.496/.134/.092. **Cambios bruscos/repetidos** (12345/40k/60k + 1800): default .768/.864/.542/.254/.206 vs canonica .772/.864/.508/.140/.092. El default gana C3/C4 de forma consistente; en vidas largas pierde B/top1 (~.02-.04). Se mantiene default 1041 por adaptabilidad, con caveat de precision en horizontes largos; canonica 861 queda como baseline de precision. Evidencia: `runs/eva_validate_*`, `runs/eva_longlife_*`, `runs/eva_abrupt_*`.

- **Etapa D, 1401/1581 en vidas largas (1800/2700 x 0/10k/20k/40k):** 1041 B .777/dec .869/top1 .475/C3 .226/C4 .182; canonica .792/.880/.501/.131/.085; 1401 .812/.883/.482/.217/.180; 1581 .857/.873/.456/.204/.164; 22/22 PASS. 1401 corrige B/top1 en horizontes largos con C3/C4 casi iguales, pero a 900 pasos pierde top1/C3/C4. **Se mantiene 1041 default**; 1401 opt-in para vidas largas; 1581 no default. Evidencia: `runs/eva_longlife_{default,canonical,1401,1581}_s{1800,2700}_o{0,10000,20000,40000}.txt`.

- **Fase 6, A + baselines (default 1041):** A_metas 1.00, A_resist 1.00 (15 celdas, cargas 2-30); B .773, decision +.86, top1 .450, C3 .277, C4 .227. Baselines: EVA comp .490 vs random .275, frozen .393, memorizer .279; obediente shift .98 vs EVA .00. A saturada en el cap operativo (techo 1.2); low-commit y cap100 solo bajan A_resist a .96 con carga 30. Evidencia: `runs/eva_phase6_*`.

- **Fase 4, ablacion trace:** default 1041 tiene 0 opcodes trace -> `NEXUS_TRACE_SCALE` 0/.5/1 identico a 900; 0/1 identico a 1800/2700. Canonica 861 (7 opcodes): 900 scale0 B .773/dec +.860/top1 .453/C3 .240/C4 .143 -> scale1 B .780/dec +.873/top1 .473/C3 .170/C4 .137; 1800 .750/+.870/.460/.235/.105 -> .775/+.890/.495/.140/.095. Trace sube exploracion/decision y baja C3; no es predictor. Evidencia: `runs/eva_phase4_*`.
