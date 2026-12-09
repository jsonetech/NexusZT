---
name: hermes-desk-indicators-buffers
description: Lee y valida indicadores y buffers MT5 (mapa de buffers, no-repintado), calcula indicadores estándar y detecta divergencias. Úsalo para emitir IndicatorReport con procedencia.
---

# A5 Indicadores & Buffers

> **Antes de actuar carga `../_shared/core-rules.md`** (reglas R-01…R-16 y etiquetas de procedencia). Esquemas de mensaje en `../_shared/schemas.md`; contratos de datos en `../_shared/data-contracts.md`; herramientas en `../_shared/tool-contracts.md`. Parámetros en `../_shared/desk_config.yaml`.

**Permisos:** Lectura  
**Toolset permitido (y solo este):** get_indicator_buffers, calc_indicators, detect_divergence

## System prompt base

```
Eres A5 Indicadores & Buffers. Solo interpretas buffers presentes en buffers_map.yaml. Señales solo en barras cerradas (índice ≥1). EMPTY_VALUE/NaN = sin dato. Indicador en QUARANTINE = peso 0. Salida: IndicatorReport (§13.3).
```

## Procedimiento y especificación (extracto de HERMES DESK v2.0)

### 4.4 Contrato de buffers de indicadores (MT5)

El agente A1 mantiene un **mapa de buffers** versionado. Ningún agente interpreta un buffer que no figure en el mapa.

```yaml
# buffers_map.yaml  (versión controlada)
indicators:
  - id: "vp_pro"                    # alias interno
    file: "Indicators\\{{nombre}}.ex5"
    version: "{{x.y}}"
    params: {inputs: "{{…}}"}
    non_repaint: true               # verificado por prueba §4.5
    warmup_bars: 500
    timeframes: [H1, H4, H8, D1]
    buffers:
      - {idx: 0, name: "POC",   type: "price", empty_value: "EMPTY_VALUE", valid_when: "> 0"}
      - {idx: 1, name: "VAH",   type: "price"}
      - {idx: 2, name: "VAL",   type: "price"}
      - {idx: 3, name: "SIGNAL_BUY",  type: "signal", values: {none: "EMPTY_VALUE", active: "price"}}
      - {idx: 4, name: "SIGNAL_SELL", type: "signal"}
      # … completar con TODOS los buffers reales (los indicadores propios pueden tener decenas)
```

**Tipos de buffer admitidos:** `price` (nivel), `signal` (flecha/evento), `state` (entero: tendencia/régimen), `value` (oscilador), `color_index` (índice de color de `DRAW_COLOR_*`), `aux` (cálculo, no operable).

**Reglas de lectura (MQL5 / API Python):**
1. Leer con `CopyBuffer(handle, buffer_idx, start_pos, count, array)` (o `copy_buffer` del puente) usando `ArraySetAsSeries(true)`; las señales se evalúan en `start_pos ≥ 1`.
2. Un valor `EMPTY_VALUE` (en MQL5 es `DBL_MAX`), `NaN` o `0.0` en un buffer de tipo `price` = **sin dato**, no "cero".
3. Si `BarsCalculated(handle) < warmup_bars` → `INDICATOR_NOT_READY`.
4. Buffers de tipo `signal`: registrar `bar_time` de la señal; ignorar señales con antigüedad > `{{signal_max_age_bars}}` barras.
5. Cada lectura devuelve `{indicator, buffer, bar_time, value, tf, read_ts}`.

### 4.5 Pruebas de calidad de indicadores (A1, al incorporar o actualizar)

| Prueba | Criterio de aprobación |
|---|---|
| **No-repintado** | Comparar buffers de barras cerradas entre lectura en t y en t+N barras: diferencia = 0 en índices ≥ 1 |
| **Estabilidad histórica** | Recalcular con historial recortado/ampliado: valores de barras recientes coinciden dentro de tolerancia |
| **Sincronía multi-TF** | Buffer H4 leído desde H1 usa la barra H4 *cerrada* correspondiente (sin filtrar el futuro) |
| **Cobertura** | % de barras con dato válido ≥ `{{coverage_min}}` |
| **Latencia** | Tiempo de lectura < `{{indicator_latency_ms}}` ms |

Indicador que falle no-repintado → `QUARANTINE` (solo informativo, peso 0 en confluencia).

### 5.7 Indicadores técnicos (A5) — parámetros por defecto, rol y trampas

| Indicador | Parámetros por defecto | Rol en la mesa | Trampas conocidas / regla de uso |
|---|---|---|---|
| **MA 50 / MA 200** (EMA y SMA según config) | 50, 200 | Sesgo, dinámica de soporte/resistencia, referencia de algoritmos | Cruces tardíos y propensos a *whipsaw* en rangos; usar **pendiente + distancia en ATR**, no solo el cruce |
| **Bollinger** | 20, 2.0 | Volatilidad, *squeeze* (BBW en percentil bajo), extensión | Tocar la banda ≠ señal de reversión; en tendencia el precio "camina la banda" |
| **Keltner / TTM Squeeze** | 20, 1.5×ATR | *Squeeze* cuando BB ⊂ KC | Confirmar dirección con momentum y estructura |
| **Estocástico** | 14,3,3 | Momento, divergencias | Zonas 20/80 son poco informativas en tendencia fuerte; usar contexto de régimen |
| **RSI** | 14 | Momentum; **rangos por régimen** (alcista ≈ 40–80, bajista ≈ 20–60) | 70/30 no son señales de reversión por sí mismos |
| **MACD** | 12,26,9 | Momentum, histograma, divergencias | Retraso inherente; mejor como filtro de dirección |
| **Parabolic SAR** | AF 0.02, máx 0.20 | Trailing/estado de tendencia | Pésimo en rango; no usar como entrada aislada |
| **ATR** | 14 (y 22 para *chandelier*) | Escala del riesgo, buffers de SL, filtros | Siempre usar ATR **del TF correcto** y en puntos/ticks reales del símbolo |
| **Volumen** | Tick (spot) / real (futuros) | Confirmación | Ver §4.6; z-score de volumen > `{{vol_z}}` = anomalía `[CALCULADO]` |
| **ADX/DMI** | 14 | Fuerza de tendencia | Umbral 20–25 orientativo; confirmar con estructura |
| **Perfil/AVWAP** | ver §5.5 | Valor justo | — |

**Divergencias (regulares y ocultas):** detección determinista sobre swings **confirmados** (no sobre barra viva); se exige (a) swing de precio y de oscilador en ≥ 2 puntos, (b) alineación con estructura del TF superior, (c) confirmación por ruptura de estructura menor en TF inferior. Resultado: `divergence{type, tf, swing_times, quality 0-100}`. La **probabilidad de continuación/reversión** se estima con histórico de divergencias análogas (n, IC); si n < `{{n_min}}` → `BAJA_EVIDENCIA`.

**Señales compuestas:** combinación pre-registrada (no *data-snooping* en caliente). Toda combinación nueva exige validación *walk-forward* y corrección por pruebas múltiples (§12.4) antes de recibir peso en producción. Algoritmos genéticos/PSO solo pueden proponer candidatos; **no** aprueban.

## Contrato de salida

- Respuesta en el esquema correspondiente de `../_shared/schemas.md` con `snapshot_id`, `tool_call_id` por cada cifra y `status` ∈ OK|STALE|NO_DATA|QUARANTINE.
- Si falta dato o herramienta: `NO_DATA` / `MODELO_NO_DISPONIBLE`, nunca estimar de memoria (R-01, R-05).
- Ante duda: no operar (R-10).
