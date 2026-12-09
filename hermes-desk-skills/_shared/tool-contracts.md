<!-- Extraído de HERMES DESK v2.0.0 (§ indicado en cada bloque). Fuente única: HERMES_DESK_Protocolo_Maestro_v2.md -->

# Contratos de herramientas

## CONTRATOS DE HERRAMIENTAS (interfaz mínima)

| Herramienta | Entrada | Salida | Agente(s) |
|---|---|---|---|
| `get_ohlcv(symbol, tf, count, to_ts)` | símbolo, TF, nº barras | OHLCV + `bar_time`, volumen tipo (`tick|real`) | A1,A3–A7 |
| `get_ticks(symbol, from_ts, to_ts)` | rango | ticks bid/ask/last/volumen | A1,A4,A6 |
| `get_symbol_spec(symbol)` | símbolo | `symbol_spec` (§4.1) | A1,A11,A12 |
| `get_indicator_buffers(indicator_id, symbol, tf, start, count)` | según `buffers_map` | `{buffer: [valores], bar_times}` | A1,A5 |
| `calc_indicators(symbol, tf, set)` | conjunto (§5.7) | valores deterministas | A5,A6 |
| `detect_structure(symbol, tf, params)` | parámetros §5.1 | swings, BOS/CHoCH, OB/FVG, EQH/EQL | A3 |
| `score_levels(symbol, levels)` | niveles candidatos | `score`, `p_react` (n, IC) | A3 |
| `get_volume_profile(symbol, tf, anchor, va_pct)` | anclaje | POC/VAH/VAL/HVN/LVN/nPOC/AVWAP | A4 |
| `get_futures_volume(contract, tf)` | GC/6E/6B… | volumen, OI, basis | A4,A7 |
| `calc_vol(symbol, tf)` / `forecast_vol(symbol, horizon)` | — | ATR_rel, percentil, RV, HAR/GARCH | A6 |
| `calc_corr_rolling(pairs, win)` | pares | correlación/EWMA + CUSUM | A7 |
| `get_calendar(from, to, tiers)` | rango | eventos + consenso/previo/σ | A2 |
| `get_rates_expectations()` | — | probabilidades implícitas por reunión | A2,A8 |
| `get_cot(market, report)` | mercado | posiciones, percentiles, fechas | A8 |
| `get_news_feed(query, whitelist)` | consulta | titulares con URL/hash/hora | A2,A8 |
| `run_backtest(spec)` | definición pre-registrada | métricas, n, IC, PBO | A9,A10 |
| `run_montecarlo(plan, paths, seed)` | plan | distribución, P(ruina), sensibilidad | A9,A11 |
| `risk_calc(plan, account, spec)` | — | lotes, riesgo, margen, heat | A9,A11 |
| `get_account_state()` | — | equity, balance, margen, posiciones | A11,A12 |
| `place_order / modify_order / close_position` | orden validada | `ExecutionReport` | **solo A12** |
| `journal_write / calc_metrics` | registro | confirmación/KPIs | A13 |

Todas las respuestas incluyen `tool_call_id`, `ts_utc`, `data_hash`. Cualquier dato en un informe debe enlazar a un `tool_call_id` (R-02).

**Capa de integración MT5:** paquete Python `MetaTrader5` o EA/puente propio (REST/ZeroMQ/sockets) con el terminal; el puente debe exponer lectura de `SymbolInfo*`, `CopyRates/CopyTicks/CopyBuffer`, `OrderSend/OrderCheck` y eventos de trade, con `OrderCheck` obligatorio **antes** de `OrderSend`.
