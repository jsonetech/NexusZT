<!-- Extraído de HERMES DESK v2.0.0 (§ indicado en cada bloque). Fuente única: HERMES_DESK_Protocolo_Maestro_v2.md -->

# Esquemas de mensajes

### 13.3 Esquemas JSON (consumo por máquina)

```json
// LayerReport (salida de A3–A8)
{
  "agent": "A3", "symbol": "XAUUSD", "snapshot_id": "…", "ts_utc": "…",
  "bias": {"D1": -1, "H8": 0, "H4": 1, "H1": 1},
  "score": 0, "quality": 0.0,
  "claims": [{"text": "…", "value": 0, "tag": "MEDIDO", "source": "tool_call_id", "tf": "H4", "bar_time": "…"}],
  "levels": [{"price": 0, "type": "S|R|POC|VAH|VAL|LVN|AVWAP|EQH|EQL", "score": 0, "p_react": {"p": 0, "lo": 0, "hi": 0, "n": 0}}],
  "invalidation": {"price": 0, "condition": "close_H4_below"},
  "limitations": ["ORDERFLOW_NO_DISPONIBLE"], "status": "OK|STALE|NO_DATA|QUARANTINE"
}
```

```json
// TradePlan (A9)
{
  "plan_id": "…", "symbol": "…", "dir": "LONG|SHORT", "tf_plan": "H4", "setup_type": "…",
  "scenarios": {"A": {"p": 0, "lo": 0, "hi": 0}, "B": {"p": 0}, "C": {"p": 0}},
  "entry": {"zone": [0, 0], "tranches": [{"w": 0.4, "trigger": "…", "type": "LIMIT"}]},
  "sl": {"price": 0, "buffer_atr": 0}, "tps": [{"price": 0, "w": 0.35, "p_reach": {"p": 0, "n": 0}}],
  "trail": {"method": "chandelier", "atr_mult": 0},
  "ev": {"E_R": 0, "ci": [0, 0], "rr_net": 0, "montecarlo_id": "…"},
  "confidence": 0, "evidence": "ALTA|MEDIA|BAJA",
  "catalyst": {"event": "…", "ts_utc": "…", "score": 0},
  "decision_levels": [{"price": 0, "condition": "…", "action": "ADD|REDUCE|CLOSE"}],
  "expires_at": "…", "invalidation": {"price": 0, "condition": "…"}
}
```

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

### 8.3 Esquema `ExecutionReport`

```json
{
  "plan_id": "…", "orders": [{"client_order_id": "…", "ticket": 0, "tranche": 1, "type": "…", "price_req": 0, "price_fill": 0,
  "slippage_pts": 0, "lots": 0.0, "retcode": 0, "ts_utc": "…"}], "status": "ARMED|FILLED_PARTIAL|FILLED|REJECTED|CANCELLED",
  "reconciled": true
}
```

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
