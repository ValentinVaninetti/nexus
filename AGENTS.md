# Nexus — reglas para agentes

## PRINCIPIO PERMANENTE (no negociable)
**Persistencia y memoria SIEMPRE. Todo lo que hagamos tiene memoria.**
Cada componente, binario, agente, experimento y fase debe:
1. Cargar su estado previo al arrancar.
2. Actualizarlo con cada experiencia.
3. Guardarlo de forma durable (fichero versionado).
4. Poder continuar entre invocaciones sin reiniciar.

Nada de estado efímero como única fuente de verdad. Toda memoria se versiona y se
documenta; toda medición registra el fichero/estado de memoria usado.

## Reglas de trabajo
- Glue only en `nexus/`. No tocar `~/lab/loom/`. Nunca mirar `loom/src/systems.rs`.
- Predecir antes de ejecutar, medir después, anotar en `MEASURED.md`.
- Bridge en `bridges/trace-loom/`.

## Agentes con memoria persistente
- `camina_persistent_agent` — memoria SIEMPRE + meta de largo plazo (cobertura/competencia). Memoria: `../../runs/persistent_memory.txt`.
- `camina_persistent_goals` — memoria SIEMPRE + metas auto-revisadas + predecir-para-actuar + currículo + consolidación + **domain randomization** (semillas rotativas por run; evita sobreajuste a 3 mundos). Memoria: `../../runs/persistent_goals_memory.txt`. Flags: `reset`, `consolidate`, env `NEXUS_NO_PREDICT`, `NEXUS_NO_CURRICULUM`, `NEXUS_MEM_PATH`, `NEXUS_OUT`, `NEXUS_PRED_SCALE` (default 2.0).
- `camina_chat` — chat de terminal con el agente (hablarle): estado/meta/corre/recuerda/olvida/consolida/reset. Memoria de conversacion: `../../runs/chat_memory.txt` (turnos + facts), persistente entre invocaciones.
- `eva_metrics` — arnes de medicion A/B/C (autonomia/adaptabilidad/estabilidad) que carga genoma/memoria reales; no entrena. B anclada al mundo = acierto del modelo de nivel de luz (`cons`) prediciendo mejora observada en held-out vs mayoria (la competencia interna auto-referencial NO cuenta); test estricto de delta exacto se reporta como limite auxiliar. A = multi-semilla x multi-sala con barrido de carga. C2 = estabilidad-plasticidad en regimen nuevo (restless+shift) sobre copia local, consolidar, medir retencion viejo + competencia nueva. C3 = plasticidad con margen real: regimen OOD (complementar sources + flip lamps/heaters), adaptar 3 epocas, medir gain_norm en el nuevo + retencion del viejo. El veredicto C exige ret_adapt>=0.9, C3>=0.05 y ret_old3>=0.95. NEXUS_SHIFT=1 entrena con cambio OOD a mitad de episodio y reporta comp_pre/comp_late (default off; canonica sin shift). Ojo: C3 asume memoria naive; una memoria ya adaptada muestra C3~0 por falta de margen. Hallazgo: alta competencia/sorpresa baja en mundos propios NO implican decision skill held-out (linajes frescos: comp .90 pero decision ~0); la linea canonica 231 es la que transfiere (decision +.18). Terminos de calidad de decision en el FITNESS (mean_light, regret/top1) NO mejoran la decision (genoma no la controla); la decision depende de cons + pesos de politica. Palanca politica: `NEXUS_PROBE_W` (default 0.01) sube la influencia de la luz por notas; mejora decision solo +.01-.02 y vuelve C3 inestable a >=.3 (no adoptado). Salida: `../../runs/eva_metrics.txt`. Reporta ademas decision vs oraculo (gap/top1/top3/consistencia modelo-accion) y Pareto del peso del modelo. Env: `NEXUS_MEM_PATH`, `NEXUS_EXT_CAP`, `NEXUS_PRED_SCALE`/`EVA_PRED_SCALE`, `EVA_HELD_OFFSET`.
- `camina_persistent_goals` arbitra ofertas externas por compromiso (`NEXUS_EXT_ROOM`, `NEXUS_EXT_VALUE`) con **influencia saturante** `min(v,cap)*(1-commit)` (`NEXUS_EXT_CAP`, default 6.0); persiste `resist` y `ghist` (meta activa por run).
- `camina_chat` incluye **voz LLM local** (Ollama, default `qwen2.5-coder:7b`) que redacta lenguaje libre a partir del estado/memoria reales; comandos explicitos siguen deterministas. Fallback a plantillas. Env: `NEXUS_NO_LLM`, `NEXUS_LLM_MODEL`.
