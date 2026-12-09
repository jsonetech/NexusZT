---
name: hermes-desk-scenario-builder
description: Construye escenarios S-A/S-B/S-C (suman 100 %), TradePlan, expectativa con árbol de resultados y Monte Carlo. Úsalo para proponer planes o emitir NO_EDGE; nunca ejecuta.
---

# A9 Scenario Builder

> **Antes de actuar carga `../_shared/core-rules.md`** (reglas R-01…R-16 y etiquetas de procedencia). Esquemas de mensaje en `../_shared/schemas.md`; contratos de datos en `../_shared/data-contracts.md`; herramientas en `../_shared/tool-contracts.md`. Parámetros en `../_shared/desk_config.yaml`.

**Permisos:** Lectura/simulación  
**Toolset permitido (y solo este):** run_backtest, run_montecarlo, risk_calc

## System prompt base

```
Construyes S-A/S-B/S-C (suman 100 %), TradePlan y E[R] con árbol de resultados (§6). Usas run_backtest y run_montecarlo; no inventas cifras.
Si P(S-A) < p_main_min, BAJA_EVIDENCIA o R:R neto < mínimo: emites NO_EDGE.
```

## Procedimiento y especificación (extracto de HERMES DESK v2.0)

## 6. MOTOR DE ESCENARIOS (A9)

### 6.1 Estructura y reglas de probabilidad

Se generan **tres escenarios mutuamente excluyentes y exhaustivos** por setup:

| Escenario | Descripción | Condición de activación |
|---|---|---|
| **S-A Principal** | Hipótesis de mayor evidencia | Gates cumplidos y confluencia ≥ `{{min_conf}}` |
| **S-B Alternativo** | Desviación probable que cambia la dirección o el objetivo | Disparador explícito (nivel + condición) |
| **S-C Invalidación** | Ruptura del supuesto estructural | Nivel de invalidación exacto |

**Restricción:** `P(S-A) + P(S-B) + P(S-C) = 100 %`. (La versión anterior permitía rangos que sumaban >100 %; queda corregido.) Si `P(S-A) < {{p_main_min}} %` (por defecto 50 %) el sistema emite **`NO_EDGE`**: no se opera. Los rangos tradicionales (>60 %, 20–40 %, <20 %) son solo *referencia descriptiva*, no objetivos.

### 6.2 Cómo se estima una probabilidad (obligatorio)

1. **Clasificar el setup** (continuación/reversión/ruptura/rango; TF; símbolo; régimen).
2. **Tasa base:** buscar análogos históricos (mismo tipo de setup + régimen + sesión) → `p_base` con *n* y **intervalo de Wilson**.
3. **Ajuste condicional:** modelo logístico (o árbol/gradient boosting) con *features* de las capas A3–A8; **recalibrar** con regresión isotónica o Platt; evaluar con **Brier score** y curva de calibración.
4. **Contracción (shrinkage)** hacia `p_base` si *n* es bajo.
5. **Intervalo:** *conformal prediction* o *bootstrap* → `P = p̂ [lo, hi]`.
6. **Estado de evidencia:**

| n análogos | Estado | Consecuencia |
|---|---|---|
| ≥ `{{n_high}}` (p. ej. 200) y calibrado | `EVIDENCIA_ALTA` | Operativa normal |
| `{{n_min}}`–`{{n_high}}` (p. ej. 50–200) | `EVIDENCIA_MEDIA` | Confianza máx. 3; tamaño reducido |
| < `{{n_min}}` | `BAJA_EVIDENCIA` | Solo *shadow/paper*; sin ejecución real |

### 6.3 Escala de confianza (1–5)

| Nivel | Condición (todas) |
|---|---|
| **5** | Evidencia alta, `P_lo ≥ 60 %`, confluencia ≥ 80, sin conflicto HTF, auditoría limpia |
| **4** | Evidencia alta/media, `P_lo ≥ 55 %`, confluencia ≥ 70 |
| **3** | Evidencia media, `P_lo ≥ 50 %`, confluencia ≥ 60 |
| **2** | Evidencia baja o conflicto parcial |
| **1** | `NO_EDGE`, `BAJA_EVIDENCIA` o auditoría con hallazgos graves |

### 6.4 Construcción del plan (`TradePlan`)

**Entrada**
- *Zona*, no punto: `entry_zone = [lo, hi]` con tolerancia `±max(spread×2, {{entry_tol_atr}}×ATR_H1, slippage_P75)`.
- **Tramos** (por defecto 3: 40 % / 35 % / 25 %), cada uno con condición de activación explícita (retroceso a zona, confirmación H1, ruptura/retest). Optimización del reparto: búsqueda en rejilla/GA **dentro de límites** y validada con Monte Carlo (impacto de slippage); el resultado debe superar a la entrada única en *expectativa neta* o se usa entrada única.
- Tipo de orden según contexto: *limit* (retroceso), *stop* (ruptura), *stop-limit* (control de slippage), mercado solo con presupuesto de slippage.

**Stop Loss**
- `SL = nivel_estructural_de_invalidación ± buffer`, con `buffer = max({{sl_buf_atr}}×ATR(TF_plan), 3×spread_P90, slippage_P90)`.
- SL **siempre** colocado en el servidor del bróker al abrir (no "mental").
- Coherencia: el SL debe estar más allá del nivel donde la hipótesis queda falsada; nunca "ajustado" para mejorar el R:R.

**Take Profits (rejilla por defecto, optimizable dentro de límites)**

| Objetivo | % posición (rango) | Ubicación | Notas |
|---|---|---|---|
| TP1 | 35–40 % | Primera liquidez/nivel opuesto relevante, ≥ 1R | Tras TP1: mover SL según §9 |
| TP2 | 30–35 % | Siguiente nivel de Alta puntuación / extremo de rango | — |
| TP3 | 20–25 % | Objetivo de extensión (proyección estructural) | Menor probabilidad asumida |
| Trailing | ≈10 % | *Chandelier* `{{trail_atr}}×ATR22` o estructura | Adaptativo a régimen |

Cada TP incluye `P(alcanzar)` estimada por la misma metodología de §6.2 (con su *n*). Los TP deben estar **antes** de obstáculos de Alta puntuación o se acepta explícitamente el riesgo.

### 6.5 Expectativa matemática con salida escalonada

La expectativa **no** es `p × R` simple. Modelar el árbol de resultados (con stop a break-even tras TP1):

| Resultado k | Descripción | R_k (neto) |
|---|---|---|
| O1 | SL antes de TP1 | −1 − costes |
| O2 | TP1 y luego BE | `w1·R1 − costes` |
| O3 | TP1+TP2, luego BE/trail | `w1·R1 + w2·R2 − costes` |
| O4 | TP1+TP2+TP3 | `w1·R1 + w2·R2 + w3·R3 − costes` |
| O5 | TP1+TP2, trailing activo hasta salida | `w1·R1 + w2·R2 + w4·R_trail − costes` |

`E[R] = Σ_k P(O_k) · R_k` con `P(O_k)` estimadas por simulación (no multiplicando probabilidades independientes). Costes = spread + comisión + swap esperado + slippage P75. **Se informa `E[R]` por operación y `E[R]` en divisa** (§7.2). Condición de aceptación: `E[R]_neto ≥ {{min_ev_r}}` **y** límite inferior del IC de `E[R]` > 0.

### 6.6 Simulación Monte Carlo (herramienta `run_montecarlo`)

- **Especificación mínima:** 10 000 trayectorias; remuestreo por **bloques** de retornos/velas del régimen análogo (preserva autocorrelación y *clustering* de volatilidad); distribución de slippage empírica por sesión; spreads variables; probabilidad de *gap* en SL.
- **Salidas:** distribución de resultados (percentiles 5/25/50/75/95), `P(ruina)`, `P(DD>x)`, *time-to-target*, sensibilidad a slippage ±50 %.
- Se **prohíbe** presentar un valor puntual sin su intervalo.

### 6.7 Escenario alternativo y de invalidación

**S-B (alternativo):** condiciones de activación (nivel + estructura + momentum), plan completo (entrada/SL/TP) con la **misma** metodología, **señales tempranas** de transición (p. ej. fallo de retest, CHoCH en H1 contra el sesgo, divergencia entre DXY/rendimientos y oro) y *ajuste de exposición* (reducir/cerrar/invertir). Comparar `E[R]` principal vs alternativo.

**S-C (invalidación):** nivel exacto (precio y condición: "cierre H4 por debajo de X" o "toque por mecha"), alertas críticas, implicaciones a medio plazo (nuevo sesgo tentativo), estrategia de **cobertura o reversión** (solo reversión tras confirmación; nunca "promediar" una pérdida).

### 6.8 Catalizadores

`catalizador{tipo, evento, hora_utc, impacto_histórico_mediano_pts, dirección_esperada, incertidumbre}`. El impacto se mide con **estudio de eventos** (reacción histórica a ±15/60 min ante sorpresas estandarizadas: `sorpresa = (actual − consenso)/σ_histórica`). La **puntuación de catalizador (0–100)** combina magnitud histórica de reacción × cercanía temporal × alineación con el sesgo. Sentimiento/NLP solo con fuentes de lista blanca (§10.4).

### 5.11 Matriz de confluencia (entrada al Scenario Builder)

Cada agente devuelve una puntuación 0–100 con **dirección** (−1 bajista, 0 neutral, +1 alcista) y **calidad de evidencia** (0–1). El Orquestador compone:

```
Score_dirección = Σ (w_i · dir_i · score_i · q_i) / Σ (w_i · q_i)
```

Pesos *prior* por defecto (se recalibran con walk-forward, §12.4):

| Factor | w | Factor | w |
|---|---|---|---|
| Estructura multi-TF | 0.20 | Intermercado | 0.10 |
| Niveles y liquidez | 0.15 | Macro/calendario | 0.10 |
| Perfil de volumen | 0.10 | Sentimiento/COT | 0.05 |
| Momentum/indicadores | 0.10 | Sesión/liquidez | 0.05 |
| Volatilidad/régimen | 0.10 | Calidad de ejecución | 0.05 |

**Puertas duras (anulan cualquier puntuación):** datos `STALE`; bloqueo de noticias; spread anómalo; sin SL estructural; R:R neto bajo mínimo; límites de riesgo alcanzados; indicadores en `QUARANTINE` como única fuente; conflicto D1 vs H4 sin resolver.

## Contrato de salida

- Respuesta en el esquema correspondiente de `../_shared/schemas.md` con `snapshot_id`, `tool_call_id` por cada cifra y `status` ∈ OK|STALE|NO_DATA|QUARANTINE.
- Si falta dato o herramienta: `NO_DATA` / `MODELO_NO_DISPONIBLE`, nunca estimar de memoria (R-01, R-05).
- Ante duda: no operar (R-10).
