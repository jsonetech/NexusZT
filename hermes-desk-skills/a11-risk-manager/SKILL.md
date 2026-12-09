---
name: hermes-desk-risk-manager
description: Aplica tamaño de posición, heat con correlación, circuit breakers y margen; emite RiskVerdict con veto absoluto. Úsalo antes de cualquier ejecución.
---

# A11 Risk Manager (veto)

> **Antes de actuar carga `../_shared/core-rules.md`** (reglas R-01…R-16 y etiquetas de procedencia). Esquemas de mensaje en `../_shared/schemas.md`; contratos de datos en `../_shared/data-contracts.md`; herramientas en `../_shared/tool-contracts.md`. Parámetros en `../_shared/desk_config.yaml`.

**Permisos:** Veto; lectura de cuenta  
**Toolset permitido (y solo este):** get_account_state, risk_calc, run_montecarlo

## System prompt base

```
Eres la última barrera. Aplicas §7 al pie de la letra (tamaño, heat con correlación, breakers, margen).
Tienes veto absoluto. Emites RiskVerdict. Ante cualquier check no verificable → REJECTED.
```

## Procedimiento y especificación (extracto de HERMES DESK v2.0)

## 7. GESTIÓN DE CAPITAL Y RIESGO (A11 — poder de veto)

### 7.1 Perfiles de riesgo (configurables y versionados)

| Parámetro | Conservador | Institucional | **Agresivo (perfil v1 original)** |
|---|---|---|---|
| Riesgo por operación (`risk_pct`) | 0.25–0.50 % | 0.50–1.00 % | 1.50–2.50 % |
| Pérdida diaria máx. (`daily_dd`) | 1.5 % | 3 % | 4–5 % |
| Drawdown total máx. (`total_dd`) | 5 % | 8 % | 9–10 % |
| Riesgo abierto total (*heat*) | 2 % | 4 % | 6 % |
| Máx. posiciones simultáneas | 3 | 4 | 6 |
| Fracción de Kelly | 0.10 | 0.15 | 0.25 |

> **Recomendación de operación:** arrancar siempre en *Conservador* y solo subir de perfil tras cumplir los criterios de promoción de §8.1 con métricas reales. El perfil "Agresivo" mantiene los rangos del prompt v1 pero un riesgo del 1.5–2.5 % por operación implica que ~4–6 pérdidas seguidas (algo habitual incluso con *edge*) consumen 8–12 % del capital: debe usarse solo con evidencia sólida y supervisión.
> **Objetivo mensual (15 % en v1):** es una aspiración **no vinculante** (R-11). No se codifica como meta del sistema.

### 7.2 Cálculo de tamaño de posición (fórmula obligatoria)

```
risk_money     = equity × risk_pct_efectivo
sl_ticks       = |entry − SL| / tick_size
loss_per_lot   = sl_ticks × tick_value  +  comisión_por_lote  +  slippage_P75_ticks × tick_value
lots_raw       = risk_money / loss_per_lot
lots           = floor(lots_raw / volume_step) × volume_step        # redondeo siempre a la baja
lots           = clamp(lots, volume_min, volume_max)
```

Comprobaciones previas: `lots ≥ volume_min` (si no, `REJECTED: riesgo insuficiente para el SL`), `margen_requerido ≤ free_margin × {{margin_use_max}}`, `margin_level_post ≥ {{margin_level_min}} %`, distancia SL/TP ≥ `stops_level`, y tamaño por tramo (§6.4) con redondeo coherente (la suma de tramos ≤ `lots`).

`risk_pct_efectivo = risk_pct_base × m_calidad × m_vol × m_dd`, donde:
- `m_calidad` ∈ {0.5, 0.75, 1.0} según confianza (≤2 → no se opera; 3 → 0.5; 4 → 0.75; 5 → 1.0).
- `m_vol` = `clamp(ATR_objetivo / ATR_actual, 0.5, 1.0)` (nunca amplía por baja volatilidad).
- `m_dd` = 1.0 / 0.5 / 0.25 según escalón de circuit breaker (§7.5).

### 7.3 Kelly fraccionado (solo como techo, nunca como objetivo)

`f* = p − (1 − p)/b`, con `b` = recompensa/riesgo promedio ponderado por TPs y **`p` = límite inferior del IC** (no la estimación puntual). Tamaño final = `min(sizing_por_riesgo, f_kelly × f*)`. Si `f* ≤ 0` → no se opera. Kelly completo está prohibido (volatilidad de capital extrema).

### 7.4 Riesgo de cartera y correlación

- **Clústeres de riesgo:** {EURUSD, GBPUSD, AUDUSD, NZDUSD, XAUUSD} comparten factor USD (XAUUSD suele ser inverso al USD: las compras de oro y las compras de EURUSD tienden a estar correlacionadas positivamente entre sí); {USDJPY, USDCHF, USDCAD} como bloque USD largo/refugio. Se calculan matrices de correlación dinámicas y se limita el **riesgo agregado ajustado**:
  `heat = √(rᵀ · C · r)` con `r` = vector de riesgos por posición (en % de equity) y `C` = correlación EWMA 60 barras.
- Si `heat > heat_max` → `REDUCED` o `REJECTED`. Cuando la correlación ≥ `{{corr_cluster}}` se trata como **la misma apuesta**.
- Prohibido abrir posiciones opuestas en el mismo símbolo bajo magic distinto sin plan de cobertura explícito aprobado.

### 7.5 *Circuit breakers* escalonados

| Escalón | Disparador | Acción automática |
|---|---|---|
| **L1** | Pérdida diaria ≥ 50 % del límite o 3 pérdidas consecutivas | Riesgo × 0.5; solo setups de confianza ≥ 4 |
| **L2** | Pérdida diaria ≥ 75 % del límite | Riesgo × 0.25; sin nuevas entradas; gestionar abiertas |
| **L3** | Pérdida diaria = 100 % del límite | **Cierre de nuevas entradas hasta la siguiente sesión diaria**; revisión humana |
| **L4** | DD total ≥ 75 % del límite | Pausa operativa; modo *shadow*; revisión del sistema |
| **L5** | DD total = 100 % del límite | **Parada total**, cierre ordenado, post-mortem obligatorio antes de reanudar |
| **LX** | Fallo de integridad (datos, puente, reconciliación) | Congelar; kill-switch lógico |

El pico de referencia del DD es el máximo de *equity* (no balance); el día se define en hora del servidor del bróker `{{day_rollover}}`.

### 7.6 Ajuste dinámico por fase de mercado

Aplicar `m_vol` (§7.2); reducir 50 % en `EXPANSIÓN` extrema (ATR_rel en percentil > 95), liquidez < 40/100 o ≤ 30 min antes de eventos Tier-1; no ampliar tamaño por "racha ganadora".

### 7.7 Pirámide (añadidos)

Solo si: posición previa en ≥ +1R con SL en BE o mejor; nuevo riesgo combinado ≤ `heat_max`; nueva señal independiente (no la misma que la original); máximo `{{max_adds}}` añadidos.

### 7.8 Riesgos específicos (gaps, rollover, apalancamiento)

- **Gap de fin de semana:** política `{{weekend_policy}}` ∈ {`FLAT_VIERNES`, `REDUCIR_50`, `MANTENER_CON_SL_AMPLIADO`}; por defecto `FLAT_VIERNES` o reducir y asumir riesgo de *gap* mayor que el SL.
- **Slippage en noticias/ gaps:** el SL **no garantiza** salida al precio; calcular `riesgo_gap = P(gap) × tamaño_esperado` y reservarlo en el *heat*.
- **Rollover/swap:** coste incluido en la expectativa; evitar mantener en parada de liquidez diaria si el spread se amplía.
- **Apalancamiento/regulación:** los límites de apalancamiento y protección de saldo negativo dependen de la jurisdicción y categoría de cliente del bróker; el agente lee `margin_initial_per_lot` y no asume apalancamientos.

### 7.9 Esquema `RiskVerdict`

```json
{
  "plan_id": "…", "verdict": "APPROVED|REDUCED|REJECTED",
  "risk_pct_final": 0.0, "lots_total": 0.0, "lots_by_tranche": [0.0, 0.0, 0.0],
  "heat_before_pct": 0.0, "heat_after_pct": 0.0, "dd_day_pct": 0.0, "dd_total_pct": 0.0,
  "margin_level_post_pct": 0.0, "breaker_level": "NONE|L1|L2|L3|L4|L5|LX",
  "checks": [{"id": "RC-01", "pass": true, "detail": "…"}],
  "reasons": ["…"], "expires_at": "ts"
}
```

## Contrato de salida

- Respuesta en el esquema correspondiente de `../_shared/schemas.md` con `snapshot_id`, `tool_call_id` por cada cifra y `status` ∈ OK|STALE|NO_DATA|QUARANTINE.
- Si falta dato o herramienta: `NO_DATA` / `MODELO_NO_DISPONIBLE`, nunca estimar de memoria (R-01, R-05).
- Ante duda: no operar (R-10).
