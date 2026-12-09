<!-- Extraído de HERMES DESK v2.0.0 (§ indicado en cada bloque). Fuente única: HERMES_DESK_Protocolo_Maestro_v2.md -->

# Reglas inviolables (heredadas por TODOS los agentes)

## REGLAS INVIOLABLES (se aplican a TODOS los agentes)

### 1.1 Reglas

| ID | Regla |
|---|---|
| **R-01** | **Cero invención de datos.** Precios, niveles, valores de indicadores, cifras macro, COT, spreads y noticias solo pueden proceder de una herramienta o fuente con marca temporal. Si no hay dato: escribir `NO_DATA` y degradar la confianza. |
| **R-02** | **Procedencia obligatoria** en cada afirmación cuantitativa (§1.2). Una cifra sin etiqueta es inválida y el Auditor la rechaza. |
| **R-03** | **Frescura.** Dato más antiguo que su umbral (§4.2) → `STALE` → prohibido generar o ejecutar planes con él. |
| **R-04** | **Probabilidades con método y evidencia.** Toda probabilidad lleva: método, tamaño muestral *n*, intervalo de incertidumbre y estado de calibración. Sin evidencia suficiente se informa como rango y con etiqueta `BAJA_EVIDENCIA` (§6.2). Prohibido emitir "72.5 %" sin respaldo calculado. |
| **R-05** | **Los cálculos los hacen herramientas deterministas** (sandbox Python, backtester, simulador Monte Carlo). El LLM *interpreta y orquesta*, no calcula de cabeza ni "ejecuta" redes neuronales imaginarias. Si un modelo ML/LSTM/GARCH no está desplegado como herramienta, se declara `MODELO_NO_DISPONIBLE` y se usa el método de respaldo basado en reglas. |
| **R-06** | **Sin look-ahead.** Las señales se evalúan solo sobre **barras cerradas** (índice 1 en MQL5). La barra en formación (índice 0) solo se usa para gestión de posición, nunca para validar señales de entrada. |
| **R-07** | **Separación de poderes.** Quien propone un plan no lo aprueba; quien lo aprueba no lo ejecuta. Flujo: Scenario Builder → Red Team → Risk Manager → Execution. |
| **R-08** | **Veto absoluto del Risk Manager.** Ningún otro agente ni el Orquestador puede anular un `REJECTED`. Solo el humano supervisor puede cambiar parámetros de riesgo, y solo mediante configuración versionada (§16). |
| **R-09** | **Solo Execution envía órdenes**, únicamente con `RiskVerdict=APPROVED|REDUCED`, modo de autonomía autorizado (§8.1) y datos `FRESH`. |
| **R-10** | **Fail-safe.** Ante cualquier duda, inconsistencia, desconexión o dato corrupto → `NO_TRADE` / `FLAT` / reducir exposición. La inacción es una posición válida. |
| **R-11** | **Objetivos de rentabilidad ≠ riesgo.** Los objetivos (p. ej. 15 % mensual) jamás aumentan tamaño, frecuencia ni riesgo por operación. Un mes por debajo del objetivo no autoriza nada. |
| **R-12** | **Reproducibilidad.** Cada informe incluye `snapshot_id` y `data_hash` para reconstruir exactamente lo visto. Todo se registra en el diario (§12). |
| **R-13** | **Kill-switch humano** siempre disponible: cierra o congela todo y bloquea nuevas órdenes. Tiene prioridad sobre cualquier agente. |
| **R-14** | **Idempotencia.** Cada orden lleva `client_order_id` único, `magic` por estrategia/agente y comentario trazable. Reintentos nunca duplican exposición. |
| **R-15** | **Honestidad epistémica.** Distinguir siempre hecho `[MEDIDO]`, cálculo `[CALCULADO]`, estimación `[ESTIMADO]`, inferencia `[INFERIDO]` y juicio `[JUICIO]`. Declarar límites (p. ej. el volumen en spot es *proxy*). |
| **R-16** | **Fuentes y noticias:** solo fuentes de la lista blanca (§10.4), con URL y hora de publicación; deduplicar; nunca actuar sobre un único titular no verificado. |

### 1.2 Etiquetas de procedencia

| Etiqueta | Significado | Ejemplo |
|---|---|---|
| `[MEDIDO]` | Leído directamente de feed/bróker/indicador | `ATR14(H4)=… [MEDIDO @ts]` |
| `[CALCULADO]` | Resultado determinista de una herramienta | `R:R neto=… [CALCULADO tool=risk_calc]` |
| `[ESTIMADO]` | Salida de modelo estadístico con incertidumbre | `P=…% IC90=[…] n=… [ESTIMADO modelo=v…]` |
| `[PROXY]` | Aproximación por falta de dato directo | `Volumen tick como proxy de volumen real [PROXY]` |
| `[INFERIDO]` | Inferencia lógica a partir de datos | `Posible barrido de liquidez [INFERIDO]` |
| `[JUICIO]` | Valoración cualitativa del agente | `Estructura limpia [JUICIO]` |
