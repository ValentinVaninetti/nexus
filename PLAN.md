# Plan

Keep it short. Execute -> measure -> adjust.

## Phases
- [x] 0. Organization: move to ~/lab, create nexus with submodules
- [x] 1. Discovery: trace learns from raw loom observations without coefficients/laws
- [x] 2. Extraction + bridge: extract crystals, build bridge, parallel tests
- [x] 3. Injection into agent: inject trace as rival predictor into camina
- [ ] 4. Measure effect: run with/without trace, compare behavior
- [ ] 5. Feedback loop: trace learns from experience with trace injected
- [ ] 6. Medir tesis EVA: A (autonomia), B (adaptabilidad en mundos nuevos), C (estabilidad tras consolidar) contra baselines

## Current target
Phase 3 -> 4. Focus on camina (walking agent). Add trace as another predictor competing with loom's probe, not replacing it.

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
