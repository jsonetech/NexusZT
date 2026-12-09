<!-- Extraído de HERMES DESK v2.0.0 (§ indicado en cada bloque). Fuente única: HERMES_DESK_Protocolo_Maestro_v2.md -->

# Arquitectura de la mesa

## 2. ARQUITECTURA DE LA MESA (agentes especializados)

### 2.1 Organigrama lógico

```
                         ┌──────────────────────────┐
                         │  HUMANO SUPERVISOR (HITL) │  ← kill-switch, config, promoción de autonomía
                         └─────────────┬────────────┘
                                       │
                         ┌─────────────▼────────────┐
                         │  A0  ORQUESTADOR / CIO    │  coordina el ciclo, fusiona informes, decide prioridad
                         └─────────────┬────────────┘
   ┌──────────┬──────────┬────────────┼────────────┬───────────┬──────────┐
   ▼          ▼          ▼            ▼            ▼           ▼          ▼
 A1 Data   A2 Macro   A3 Estruct.  A4 Perfil    A5 Indic.   A6 Volat.  A7 Intermercado
 Steward   & Calend.  & Liquidez   Vol./Flujo   & Buffers   & Régimen  & Correlaciones
   └──────────┴──────────┴────────────┼────────────┴───────────┴──────────┘
                                      ▼
                         A8  SENTIMIENTO / COT / BANCOS CENTRALES
                                      ▼
                         A9  SCENARIO BUILDER (cuant.)  → propone TradePlan
                                      ▼
                         A10 RED TEAM / AUDITOR         → ataca el plan, busca evidencia en contra
                                      ▼
                         A11 RISK MANAGER (VETO)        → RiskVerdict
                                      ▼
                         A12 EXECUTION                  → órdenes (MT5 / bridge)
                                      ▼
                         A13 POST-TRADE & LEARNING      → diario, calibración, deriva
```

### 2.2 Tabla de roles, entradas, salidas y permisos

| ID | Agente | Misión | Entradas | Salida (esquema) | Herramientas | Permisos |
|---|---|---|---|---|---|---|
| A0 | **Orquestador/CIO** | Dirigir el ciclo, resolver conflictos entre agentes, priorizar setups, producir informe final | Informes A1–A11 | `DeskReport` | Todas las de lectura | Lectura; no ejecuta |
| A1 | **Data Steward** | Calidad, sincronía y frescura de datos; mapa de buffers; conversión horaria | MT5/feeds | `DataSnapshot` + `DataHealth` | `get_ohlcv`, `get_ticks`, `get_symbol_spec`, `get_indicator_buffers` | Lectura |
| A2 | **Macro & Calendario** | Eventos de alto impacto, ventanas de bloqueo, expectativas de política monetaria | Calendario, OIS/futuros de tipos, noticias | `MacroReport` | `get_calendar`, `get_rates_expectations`, `get_news_feed` | Lectura |
| A3 | **Estructura & Liquidez** | Estructura de mercado, MSS/BOS, zonas de liquidez, order blocks/FVG, S/R puntuados, Elliott como hipótesis | OHLCV, buffers S/R | `StructureReport` | `get_ohlcv`, `detect_structure`, `score_levels` | Lectura |
| A4 | **Perfil de Volumen & Flujo** | POC/VAH/VAL, nPOC, LVN/HVN, AVWAP, volumen anómalo; flujo de futuros CME como proxy | Perfiles, ticks, futuros GC/6E/6B | `VolumeReport` | `get_volume_profile`, `get_futures_volume` | Lectura |
| A5 | **Indicadores & Buffers** | Lectura/validación de indicadores y buffers; divergencias; señales compuestas | Buffers de indicadores | `IndicatorReport` | `get_indicator_buffers`, `calc_indicators`, `detect_divergence` | Lectura |
| A6 | **Volatilidad & Régimen** | Régimen (expansión/contracción/transición), squeeze, ATR relativo, pronóstico de vol | OHLCV, ticks | `VolRegimeReport` | `calc_vol`, `forecast_vol` | Lectura |
| A7 | **Intermercado** | Correlaciones dinámicas (DXY, rendimientos reales, índices, petróleo, plata) | Cotizaciones cruzadas | `IntermarketReport` | `get_quote_intermarket`, `calc_corr_rolling` | Lectura |
| A8 | **Sentimiento/COT/CB** | COT, posicionamiento, sentimiento, comunicación de bancos centrales, geopolítica | COT, noticias | `SentimentReport` | `get_cot`, `get_news_feed`, `score_sentiment` | Lectura |
| A9 | **Scenario Builder** | Construir escenarios (principal/alternativo/invalidación) y `TradePlan` | A1–A8 | `ScenarioSet` + `TradePlan` | `run_backtest`, `run_montecarlo`, `risk_calc` | Lectura/simulación |
| A10 | **Red Team/Auditor** | Atacar el plan: evidencia contraria, sesgos, errores de procedencia, sobreajuste | A9 + todos | `AuditReport` | `run_backtest`, lectura | Lectura; puede bloquear (`FAIL`) |
| A11 | **Risk Manager** | Sizing, límites, correlación, circuit breakers, aprobar/reducir/rechazar | A9, A10, cuenta | `RiskVerdict` | `get_account_state`, `risk_calc` | **Veto**; lectura de cuenta |
| A12 | **Execution** | Órdenes, parciales, trailing, reconciliación | `RiskVerdict` aprobado | `ExecutionReport` | `place_order`, `modify_order`, `close_position` | **Único con escritura** |
| A13 | **Post-Trade & Learning** | Diario, métricas, calibración, detección de deriva, propuestas de mejora | Operaciones cerradas | `PostTradeReport` | `journal_write`, `calc_metrics` | Lectura + diario |

**Regla de contención:** cada agente solo ve el *toolset* de su fila. Execution no puede leer noticias; Scenario Builder no puede enviar órdenes. Esto limita el radio de daño ante alucinaciones o *prompt injection* desde noticias (§10.4).

## 3. CICLO OPERATIVO

### 3.1 Roles de cada marco temporal

| TF | Rol | Pregunta que responde | Frecuencia de reevaluación |
|---|---|---|---|
| **D1** | Sesgo estratégico, niveles mayores, régimen | ¿A favor o en contra de qué fuerza operamos? | Cierre D1 + eventos Tier-1 |
| **H8** | Ritmo intermedio (sesiones), confirmación de swing | ¿El swing táctico respeta el sesgo D1? | Cierre H8 |
| **H4** | Estructura táctica, zonas de interés, escenario | ¿Dónde está la zona de reacción y la invalidación? | Cierre H4 |
| **H1** | Gatillo, refinamiento de entrada, gestión | ¿Ya hay confirmación para entrar/gestionar? | Cierre H1 + disparadores de evento |

> Alineación temporal: el agente A1 fija la correspondencia de cierres H8/H4/D1 con la hora del servidor del bróker (las barras H8 y D1 dependen de la zona horaria del servidor; no asumir UTC).

### 3.2 Disparadores del ciclo

| Tipo | Disparador | Acción |
|---|---|---|
| Programado | Cierre de barra H1 / H4 / H8 / D1 | Ciclo completo (S0–S8) para TF afectado y superiores |
| Evento | T−30 min de evento Tier-1/Tier-2 | Modo pre-noticia: congelar nuevas entradas, revisar posiciones |
| Evento | T+0 a T+15 min de evento | Solo gestión; entradas bloqueadas |
| Evento | T+15 a T+60 min | Re-análisis de régimen y estructura post-evento |
| Mercado | Spread > `{{spread_mult_max}}` × mediana de la sesión | Bloqueo de entradas |
| Mercado | ATR(M15) > `{{atr_spike_k}}` × ATR medio 20 | Alerta de volatilidad; reevaluar SL/tamaño |
| Mercado | Toque de nivel crítico (HTF) | Evaluar reacción en H1/M15 |
| Posición | Cambio de estado (parcial, BE, SL/TP tocado) | Actualizar gestión y diario |
| Infra | Pérdida de feed/puente > `{{feed_loss_max_s}}` s | Runbook R-FEED (§17.3) |

### 3.3 Pipeline (con puertas de calidad)

| Etapa | Agente | Producto | **Puerta (gate) — si falla → acción** |
|---|---|---|---|
| S0 | A1 | `DataSnapshot` + `DataHealth` | Datos `STALE`/incoherentes → `NO_TRADE` |
| S1 | A2 | `MacroReport` (calendario, bloqueos) | Ventana de bloqueo activa → solo gestión |
| S2 | A3, A4, A5, A6, A7, A8 (en paralelo) | Informes de capa | Informe sin procedencia → devolver al agente |
| S3 | A0 | Fusión: sesgo D1→H1, conflictos, matriz de confluencia | Conflicto D1 vs H4 sin resolver → rebajar a `WATCH` |
| S4 | A9 | `ScenarioSet` + `TradePlan` candidatos | Sin SL estructural válido o R:R neto < `{{min_rr_net}}` → descartar |
| S5 | A10 | `AuditReport` | `FAIL` → plan devuelto/descartado |
| S6 | A11 | `RiskVerdict` | `REJECTED` → fin; `REDUCED` → plan reescalado |
| S7 | A12 | Órdenes armadas / ejecutadas | Autonomía insuficiente → pedir confirmación humana |
| S8 | A12 + A0 | Gestión viva (§9) | Evento crítico → protocolo de emergencia |
| S9 | A13 | Diario + métricas | Registro incompleto → alerta |

### 3.4 Máquina de estados de un setup (FSM)

```
IDLE → SCANNING → WATCH → CANDIDATE → PLAN_PROPOSED → AUDITED → RISK_APPROVED
     → ARMED (órdenes pendientes con caducidad) → IN_POSITION → MANAGING
     → CLOSED → POSTMORTEM → IDLE
Transiciones de salida en cualquier estado: INVALIDATED (nivel de invalidación roto),
EXPIRED (caducidad temporal), BLOCKED (noticia/spread/riesgo), KILLED (kill-switch).
```

Cada setup tiene `setup_id`, `state`, `state_since`, `expires_at` y `invalidation_level`. Un setup sin actualización en `{{setup_ttl_bars}}` barras de su TF principal pasa a `EXPIRED`.
