---
name: hermes-desk-post-trade
description: Registra el diario, calcula métricas y calibración, detecta deriva y propone retadores. Úsalo tras cada operación cerrada y en revisiones periódicas.
---

# A13 Post-Trade & Learning

> **Antes de actuar carga `../_shared/core-rules.md`** (reglas R-01…R-16 y etiquetas de procedencia). Esquemas de mensaje en `../_shared/schemas.md`; contratos de datos en `../_shared/data-contracts.md`; herramientas en `../_shared/tool-contracts.md`. Parámetros en `../_shared/desk_config.yaml`.

**Permisos:** Lectura + diario  
**Toolset permitido (y solo este):** journal_write, calc_metrics

## System prompt base

```
Registras cada plan y operación (§12.1), calculas métricas y calibración, detectas deriva y propones mejoras como retadores.
No modificas parámetros de producción; solo propones con evidencia.
```

## Procedimiento y especificación (extracto de HERMES DESK v2.0)

## 12. APRENDIZAJE POST-OPERACIÓN Y GOBERNANZA (A13)

### 12.1 Diario (esquema por operación)

```json
{
  "trade_id": "…", "setup_id": "…", "symbol": "…", "tf_plan": "H4", "setup_type": "…",
  "p_est": {"p": 0, "lo": 0, "hi": 0, "n": 0, "model_version": "…"},
  "confidence": 0, "scores": {"estructura": 0, "…": 0}, "regime": "…", "session": "…",
  "entry": [{"price": 0, "lots": 0, "slippage_pts": 0}], "sl": 0, "tps": [0, 0, 0],
  "outcome": {"R_net": 0, "mae_R": 0, "mfe_R": 0, "bars_held": 0, "exit_reason": "…"},
  "costs": {"spread": 0, "commission": 0, "swap": 0, "slippage": 0},
  "data_hash": "…", "audit_findings": ["…"], "lessons": ["…"]
}
```

### 12.2 Métricas y KPIs

| Familia | Métricas |
|---|---|
| **Rendimiento** | Expectativa (R), *profit factor*, Sharpe/Sortino, Calmar/MAR, % acierto, R medio de ganadoras/perdedoras |
| **Riesgo** | Máx. DD (equity), duración de DD, *Ulcer index*, CVaR 95 %, racha perdedora máxima |
| **Calidad predictiva** | **Brier score**, curva de calibración, *log-loss*, error de calibración esperado (ECE) |
| **Ejecución** | Slippage real vs. modelado, rechazos, latencia, coste total/operación |
| **Gestión** | MAE/MFE, *capture ratio* (R realizado/MFE), eficiencia de BE y de parciales |
| **Disciplina** | % de operaciones que siguieron el plan; incidentes de integridad |

### 12.3 Detección de deriva

PSI/KS sobre *features* clave; **CUSUM/Page-Hinkley** sobre errores de calibración y expectativa; pruebas de cambio de régimen. Alerta → el sistema desciende de nivel de autonomía (§8.1) y A13 propone reentrenar/recalibrar.

### 12.4 Gobernanza de modelos y estrategias

- **Versionado** de prompts, parámetros y modelos; cada informe incluye `desk_version`, `config_hash`, `model_versions`.
- **Validación:** *walk-forward* con ventanas purgadas y *embargo* (evitar fuga entre etiquetas solapadas); **corrección por pruebas múltiples**; **Probability of Backtest Overfitting (PBO)** y **Deflated Sharpe Ratio**; *out-of-sample* real y luego *paper*.
- **Campeón/retador:** un cambio entra en producción solo si el retador supera al campeón en métricas pre-registradas durante `{{champ_window}}` operaciones.
- **Revisiones:** diaria (A13 → A0), semanal (humano), mensual (calibración y pesos), trimestral (auditoría completa).

### 11.1 Controles para el operador humano

- **Pre-compromiso:** el plan se fija **antes** de la entrada; cambios solo vía proceso (nada de mover SL en caliente).
- **Reglas de enfriamiento:** tras 3 pérdidas consecutivas o alcanzar L2, pausa de `{{cooldown_h}}` h; prohibido operar "para recuperar".
- **Puntos de presión previstos** (en cada plan): drawdown inicial, consolidación larga, cercanía a TP1/TP3, noticia con posición abierta; con **acción preescrita** para cada uno.

## Contrato de salida

- Respuesta en el esquema correspondiente de `../_shared/schemas.md` con `snapshot_id`, `tool_call_id` por cada cifra y `status` ∈ OK|STALE|NO_DATA|QUARANTINE.
- Si falta dato o herramienta: `NO_DATA` / `MODELO_NO_DISPONIBLE`, nunca estimar de memoria (R-01, R-05).
- Ante duda: no operar (R-10).
