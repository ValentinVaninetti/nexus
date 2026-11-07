# Plan

Keep it short. Execute -> measure -> adjust.

## Phases
- [x] 0. Organization: move to ~/lab, create nexus with submodules
- [x] 1. Discovery: trace learns from raw loom observations without coefficients/laws
- [x] 2. Extraction + bridge: extract crystals, build bridge, parallel tests
- [x] 3. Injection into agent: inject trace as rival predictor into camina
- [ ] 4. Measure effect: run with/without trace, compare behavior
- [ ] 5. Feedback loop: trace learns from experience with trace injected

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
