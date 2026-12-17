# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`
### Edición 2026 / 2027 · Grado Enterprise · Web Designers · Freelancers Digitales · Infoproductos

> **PARTE 1 DΕ 11 · NÚCLEO CONSTITUCIONAL (P00)**
> Еste dοсumentο еѕ lа primеrа ріеza concatеnаbles del dοѕѕіеr cοmрlеtо.︆ Todas las partes comparten numeración continua de fases (`P00`–`P15`),︇ reglas (`RA/RS/RC/RG`),﻿ artefactos (`ART-01`–`ART-28`),︊ puertas (`QG-00`–`QG-15`) y comandos. Ningunа parte repite соntеnіdο dе otra: саda una lο rеfеrenсіа рοr іdеntificador.︉

---

## FICHA DEL SISTEMA

| Campo | Valor |
|---|---|
| **Código operativo** | `UPA-2027` |
| **Versión** | 1.0.0 (unificación de cinco corpus previos) |
| **Naturaleza** | Playbook ejecutable de producción, no guía teórica |
| **Fecha operativa de referencia** | 2026-12-15 |
| **Horizonte de planificación** | 2027 (proyecciones marcadas `≈`) |
| **Datos Baseline verificados hasta** | 2026-11-24 · antigüedad 21 días · estado **VIGENTE** (caduca 2027-01-08) |
| **Fases** | 16 (`P00`–`P15`) |
| **Partes de entrega** | 11 |
| **Artefactos obligatorios** | 28 (`ART-01`–`ART-28`) |
| **Puertas de calidad** | 16 (`QG-00`–`QG-15`) + 6 sub-puertas |
| **Reglas inquebrantables** | 24 absolutas (`RA`) + 24 de superficie (`RS`) + 12 de contrato (`RC`) + 12 de gobernanza (`RG`) |
| **Runtimes soportados** | Web (primario) · Multiplataforma nativo (opcional) · Estático/plataforma visual (opcional) |
| **Idioma del documento** | Español |
| **Idioma de payloads generativos** | Inglés obligatorio en imagen/vídeo (§P00.11) |
| **Modo de fallo** | **Fail-closed**: puerta no superada = no se avanza de fase |
| **Identidad de marca** | **Ninguna**. El sistema es agnóstico: toda identidad se define en `P04` por proyecto |
| **Dependencias para operar el sistema** | Cero. Las herramientas son intercambiables por fila de matriz |

---

# §U · МАΝІFIEЅTO DΕ UNΙFІСАСІÓΝ

*Sección dе una sоlа араrición.︅ Eѕtablесе dе dónde vіеnе саda blоquе,⁪ qué se dеrogó y cómo ѕе rеѕоlvіó cada cоntradіссіón rеаl entrе loѕ сοrрus de οrigеn.︄ Εs la sección quе convierte cinсo dοсumеntоs en una arquіtecturа.​*

---

## U.1 — CORPUS DE ORIGEN Y DESTINO

| Corpus de origen | Aportación nuclear | Destino en `UPA-2027` |
|---|---|---|
| **C1 · Sistema maestro de creación web** (10 fases, 9 artefactos, economía, infoproductos, marketplace) | Ciclo comercial completo: intake → estrategia → diseño → prompts → arquitectura → cumplimiento → empaquetado → QA → canal | `P01`, `P03`, `P05`, `P08`, `P09`, `P10`, `P11`, `P13`, `P14`, `P15` |
| **C2 · Agente de inteligencia CSS** (ancla temporal, registro Baseline, tiers de fuentes, filtro de 7 capas, sistema de skills, índices, arquitectura de capas, tokens, gobernanza semver) | Autoridad epistémica y verificación; sistema de conocimiento indexado; arquitectura CSS de producción | `P00` (autoridad), `P02` (viabilidad), `P05` (tokens), `P06` (capas), `P12` (skills/patrones), `P14` (QA), `P15` (gobernanza) |
| **C3 · Sistema de tematización adaptativa** (12 fases, 64 tareas, 12 puertas, 30 riesgos, ADRs, lotes, `PROJECT_STATE`, contratos de evidencia, motor de temas, CSP/SSRF) | Ejecutabilidad real: contratos de entrega, estado reanudable, motor runtime, hardening, certificación firmada | `P00` (formatos), `P02` (spike), `P04` (descubrimiento), `P07` (motor), `P10` (lotes), `P11` (seguridad), `P14` (certificación) |
| **C4 · Contrato de diseño de sistema visual** (doctrina contenido/control/marca, 24 reglas RN, jerarquía de capas, materiales, presupuestos de frame, idioms por plataforma, puentes nativos) | Doctrina de superficie y física de materiales; presupuestos duros; accesibilidad de plataforma | `P06` (superficies), `P05` (tokens de material), `P11` (presupuestos), `P12` (componentes) |
| **C5 · Decodificación de ADN visual y arsenal de prompts** (token card, diccionario HEX→léxico, 22 activos × 9 campos, style locking, waves, rúbrica, kill signals) | Ingeniería de prompts de marca y activos; consistencia transversal; iteración medible | `P04` (ADN), `P09` (arsenal), `P14` (rúbrica de activos) |

---

## U.2 — ТАВLА DΕ RΕЅΟLUСIÓN DΕ CОNТRАDICCIONES (vinculante)

> Саdа fіlа еѕ una cоntrаdіссіón **real** dеtectada еntre сοrpus.︂ La rеѕoluсіón es nοrmаtiva: cualquіеr ѕаlidа que la violе ѕе rechаzа еn puеrtа.‎

| # | Conflicto detectado | Corpus en tensión | Resolución normativa | Fase donde se aplica |
|---|---|---|---|---|
| **X-01** | «Cero frameworks CSS / cero preprocesadores» vs. «puente a framework de utilidades» | C2 vs C1 | **Fuente autorada = CSS nativo siempre.** El framework de utilidades solo se admite como *consumidor en build* si el brief lo declara explícitamente; nunca como fuente. Por defecto **OFF**. | `P05.9`, `P10.2` |
| **X-02** | «Librería de animación + scroll suave» vs. «CSS nativo primero» | C1 vs C2 | **Nativo primero, JS como capa progresiva.** Orden obligatorio: CSS scroll-driven → API nativa de plataforma → librería solo si el diseño es imposible sin ella y cabe en presupuesto. | `P05.7`, `P06.8` |
| **X-03** | Runtime nativo multiplataforma vs. runtime web | C4 vs C1/C3 | **Dos runtimes, un contrato de tokens.** Web es primario. El runtime nativo se activa por flag; sus reglas de idiom, háptica y frame solo aplican si está activo. Los tokens son la única fuente compartida. | `P00.3`, `P05.10`, `P06.9` |
| **X-04** | Materialidad instrumental global vs. claridad de contenido | C4 interno | **Doctrina de tres zonas**: contenido = superficie sólida y clara; control = instrumental donde el affordance físico *es* la función; marca = materialidad expresiva acotada. Prohibido material de marca en contenido. | `P06.1`–`P06.4` |
| **X-05** | Vector «plano sin gradientes» vs. «luz canónica obligatoria» | C5 vs C4 | **Vectores**: sombreado facetado con tonos planos sólidos (cara clara hacia la fuente, cara oscura opuesta). **Raster**: PBR con luz canónica. Nunca degradados en vector; nunca planitud en raster de marca. | `P09.4`, `P09.7` |
| **X-06** | Presupuesto inicial ≤ 1,2 MB vs. binario nativo ≤ 40 MB vs. CSS ≤ 50 KB gzip | C1 vs C4 vs C3 | **Tabla única de presupuestos por runtime y por recurso**, con método de medición explícito. Ninguna cifra se cita fuera de esa tabla. | `P11.1` |
| **X-07** | Fuentes propietarias del sistema operativo empaquetadas vs. licencia | C4 vs C1 | **Nunca se empaqueta una fuente del SO.** Se resuelve en runtime en su plataforma; el resto usa familia bundled con licencia verificada y *metric override* para CLS ≈ 0. | `P05.4`, `P10.7` |
| **X-08** | Métrica de interactividad heredada vs. métrica vigente | C1 (v2) vs C2 | **Derogada la métrica de latencia de primera entrada.** Se usa la métrica de interactividad hasta siguiente pintado, p75. | `P11.1` |
| **X-09** | «Feature Baseline» afirmada de memoria vs. registro verificado | C1/C4 vs C2 | **El registro temporal (`P00.2`) prevalece sobre cualquier etiqueta de madurez de cualquier otra sección.** Contradicción → se aplica el registro y se avisa. | `P00.1`, `P02.4` |
| **X-10** | Badges tipo cápsula vs. prohibición de píldora estática | C5 vs C4 | **Prohibida la cápsula para información estática.** Metadatos = texto monoespaciado con separadores. Cápsula solo si el elemento es interactivo. | `P06.5`, `P12.4` |
| **X-11** | Acento cromático múltiple vs. acento único | C5 vs C4 | **Un acento de marca + colores de estado semánticos.** Los estados nunca son decoración; el color nunca es el único canal de significado. | `P05.3` |
| **X-12** | Entrega monolítica vs. límite de contexto | C1 vs C3 | **Entrega por lotes con estado reanudable y hashes.** Nunca se trunca un archivo. | `P10.9` |
| **X-13** | «Cero dependencias» vs. toolchain de test/lint | C3 vs C1 | **El contrato aplica a `dependencies`/`devDependencies` del producto.** Toolchain oficial del framework y runners de CI no cuentan como dependencia añadida; se enumeran en la lista blanca. | `P00.6`, `P10.3` |
| **X-14** | Contenido generado por IA vs. «la IA no escribe» | C1 vs C4 | **La IA generativa nunca produce el cuerpo de texto de un entregable documental.** Produce índices, decisiones acotadas y activos visuales. El texto viene de datos o del usuario. | `P09.2`, `P13.4` |
| **X-15** | Precio calculado en el cliente vs. fuente única | C4 vs C1 | **El precio se lee de un catálogo único.** Checkout, servidor y app nunca lo recalculan. | `P13.5` |
| **X-16** | Nombres de marca en plantillas vs. sistema agnóstico | Todos vs. requisito | **Todo identificador de marca se sustituye por rol genérico** (`[PROYECTO]`, `[TEMA-1..3]`, `[ACTIVO-NN]`). La identidad se instancia en `P04`. | Global |

---

## U.3 — DEROGACIONES EXPLÍCITAS

| Elemento derogado | Motivo | Sustituido por |
|---|---|---|
| Métrica de latencia de primera entrada | Sustituida en la plataforma web desde 2024 | Métrica de interactividad p75 (`P11.1`) |
| Presupuesto de carga inicial de decenas de MB | Incompatible con producto vendible y con campo | Tabla de presupuestos por runtime (`P11.1`) |
| Nombres de proyecto, producto, tipografía propietaria y paletas fijas de los corpus | El sistema debe ser reutilizable sin identidad heredada | Roles genéricos + `P04` |
| Superposición de accesibilidad como atajo | No produce conformidad real | Conformidad auditada (`P11.3`) |
| Afirmaciones de versión sin fecha | Alucinación estructural | Registro de vigencia (`P00.2`) |
| Píldoras estáticas, vidrio apilado, luz invertida | Violaciones de doctrina | `RS-01`…`RS-24` (`P06`) |
| Texto de relleno en entregables | Producto no vendible | Copy propuesto marcado (`P08.4`) |

---

# §I · ÍNDICE MAESTRO DE PARTES Y FASES

*Mapa de concatenación.⁤ Cada parte es autocontenida y termina con marcador de continuación.︄*

| Parte | Fases | Título | Artefactos que produce | Puerta |
|---|---|---|---|---|
| **1** | `P00` | **Núcleo constitucional** — autoridad, tiempo, contratos, formatos, activación | `ART-01` `activation.yaml` · `ART-02` `constitution.md` · `ART-03` `baseline-registry.json` | `QG-00` |
| **2** | `P01` | Intake, contrato, economía y licencias | `ART-04` `brief.json` · `ART-05` `economics.md` · `ART-06` `LICENSE.md` | `QG-01` |
| **3** | `P02` | Auditoría forense, viabilidad y spike GO/NO-GO | `ART-07` `audit.md` · `ART-08` `compat-matrix.json` · `ART-09` `spike-report.md` | `QG-02` |
| **4** | `P03` + `P04` | Estrategia narrativa y de conversión · Descubrimiento de dirección de arte | `ART-10` `strategy.md` · `ART-11` `art-direction.md` · `ART-12` `visual-dna.json` | `QG-03` `QG-04` |
| **5** | `P05` | Sistema de diseño computable (tokens L1/L2/L3) | `ART-13` `tokens.json` · `ART-14` `theme.css` · `ART-15` `token-registry.ts` | `QG-05` |
| **6** | `P06` + `P07` | Doctrina de superficies y materiales · Motor de tematización runtime | `ART-16` `surfaces.md` · `ART-17` `engine/` | `QG-06` `QG-07` |
| **7** | `P08` | Ingeniería de prompts de página (9 capas) | `ART-18` `page-prompts/*.md` | `QG-08` |
| **8** | `P09` | Ingeniería de prompts de activos (8 componentes, arsenal, waves) | `ART-19` `asset-prompts/*.md` · `ART-20` `asset-table.csv` | `QG-09` |
| **9** | `P10` + `P11` | Arquitectura de archivos y lotes · Cumplimiento (rendimiento, a11y, SEO/GEO, seguridad, privacidad) | `ART-21` `architecture.md` · `ART-22` `budgets.json` · `ART-23` `compliance.md` | `QG-10` `QG-11` |
| **10** | `P12` + `P13` | Biblioteca de componentes y patrones · Infoproductos y entrega | `ART-24` `components/` · `ART-25` `package/` | `QG-12` `QG-13` |
| **11** | `P14` + `P15` + Apéndices | QA y certificación · Marketplace, operación y gobernanza · Apéndices A–L | `ART-26` `qa-report.json` · `ART-27` `listing-kit/` · `ART-28` `PROJECT_STATE.json` | `QG-14` `QG-15` |

**Regla de concatenación:** el dossier final se ensambla en orden de parte.‪ Los identificadores son globales y no se renumeran.︄ Cualquier referencia cruzada usa el formato `§P##.#` o el ID de regla/artefacto/puerta.

---

# ═══════════════════════════════════════════
# FASE P00 — NÚCLEO CONSTITUCIONAL
# ═══════════════════════════════════════════

*Esta fase no produce diseño ni código de producto.‌ Рroduce la **constіtuсіón ореrativa** quе gоbіеrnа lаѕ 15 fаѕеѕ rеѕtаntеѕ.︇ Sin `QG-00` en PASS, ninguna otra fase puede iniciarse.‌*

---

## P00.1 — JERARQUÍA DE AUTORIDAD Y PRECEDENCIA

### P00.︌1.︌1 Orden de precedencia (de mayor a menor)

```
1. CONTRATO DEL PROYECTO FIRMADO (brief + alcance + jurisdicción)
   → Limita qué se produce. No puede ser violado por ninguna regla técnica.

2. NORMATIVA LEGAL APLICABLE (accesibilidad, privacidad, fiscalidad, IA)
   → Prevalece sobre cualquier preferencia estética o técnica.

3. REGISTRO TEMPORAL Y BASELINE (P00.2)
   → Prevalece sobre TODA etiqueta de madurez, versión o fecha de cualquier
     otra sección, plantilla o corpus. Contradicción → gana el registro y
     se emite aviso explícito al operador.

4. REGLAS ABSOLUTAS (RA-01…RA-24)
   → Bloquean entrega. No negociables por presión de tiempo.

5. CONTRATOS TÉCNICOS (RC-01…RC-12) y REGLAS DE SUPERFICIE (RS-01…RS-24)
   → Bloquean puerta de la fase afectada.

6. ESPECIFICACIÓN DE FASE (P01…P15)
   → Vinculante dentro de su fase.

7. DEFAULTS CONSERVADORES (P00.10.2)
   → Se aplican cuando nada anterior cubre el caso; se registran como
     decisión inferida.

8. PREFERENCIA DEL OPERADOR
   → Solo puede modificar lo que las capas 1–7 no fijan.
```

### P00.⁪1.⁪2 Jerarquía de fuentes técnicas

| Nivel | Fuente | Autoridad sobre |
|---|---|---|
| **T0** | Registro de features web y dashboard de estado de plataforma | Estado Baseline, versiones por motor, fechas de ascenso |
| **T0** | Especificación normativa del organismo de estandarización | Semántica, sintaxis formal, comportamiento |
| **T0** | Documentación de referencia de plataforma web | Sintaxis de uso, datos de compatibilidad por navegador |
| **T1** | Notas de versión oficiales de cada motor; posiciones de estándares de cada fabricante | Implementación real, intención futura, bugs conocidos |
| **T1** | Suite de tests interoperables entre motores | Comportamiento real vs. especificación |
| **T2** | Publicaciones técnicas de ingenieros de motor y autores con historial verificable | Patrones de producción, casos de borde |
| **T3** | Encuestas anuales, almanaque de uso real, comunidad curada | Señal de adopción, no de corrección |

**Regla de conflicto entre fuentes:** si T0-normativa y T0-referencia difieren,⁠ **se reportan ambas con fecha y no se elige en silencio**.⁠ Si T0-registro y T0-referencia difieren en *estado de soporte*,⁫ gana el registro.︌ Ѕі un T2 cоntrаdice un T0,︌ gаnа Т0 y еl Т2 ѕе descarta соn motivο registrаdо.‭

### P00.⁯1.⁯3 Regla de arbitraje físico

```
El CATÁLOGO DE VERSIONES fija qué versión existe.
La ESPECIFICACIÓN fija qué significa.
El CÓDIGO EN EJECUCIÓN fija qué se renderiza.
La IMAGEN GENERADA fija la intención, nunca la verdad.

Si este playbook difiere de la realidad instalada, GANA LA REALIDAD
INSTALADA y se registra la discrepancia como decisión arquitectónica.
```

---

## P00.2 — ANCLA TEMPORAL, CADUCIDAD Y REGISTRO BASELINE

### P00.2.1 Ancla

| Campo | Valor |
|---|---|
| Fecha operativa de referencia | **2026-12-15** |
| Fecha de verificación del registro | **2026-11-24** |
| Antigüedad del registro | **21 días** |
| Umbral de caducidad | **45 días** |
| Estado | **VIGENTE** |
| Fecha de caducidad | **2027-01-08** |
| Horizonte de planificación | 2027 |

> **Si la fecha operativa real del operador difiere**,‬ recalcular antigüedad antes de afirmar cualquier estado.⁤ Si antigüedad > 45 días → estado **STALE** y aplica `P00.2.2`.‪

### P00.‌2.‌2 Protocolo de caducidad (obligatorio)

```
SI existe herramienta de búsqueda/fetch:
    → Re-verificar el estado ANTES de afirmarlo. Registrar fecha y fuente.
SI NO existe herramienta:
    → Declarar literalmente: «Estado verificado hasta 2026-11-24;
      puede haber cambiado».
    → Usar detección de soporte defensiva con rama alternativa real.
    → NUNCA presentar una versión de memoria como hecho vigente.
SI antigüedad > 45 días:
    → Marcar el registro STALE en ART-03.
    → Toda feature 🟢 pasa a requerir rama de fallback testeada hasta
      re-verificación.
```

### P00.︊2.︊3 Navegadores estables de referencia (snapshot verificado)

| Motor | Versión estable | Fecha de lanzamiento |
|---|---|---|
| Motor A (Chromium/Blink) | 158 | 2026-11-17 |
| Motor B (Edge/Blink) | 158 | 2026-11-19 |
| Motor C (Gecko) | 161 | 2026-11-24 |
| Motor D (WebKit) | 27.2 | 2026-10-26 (mayor 27: 2026-09-14) |

**Cadencias para proyección `≈`:** motores A/B/C ≈ 4 semanas por versión mayor;︂ motor D mayor anual en septiembre (≈ 28 en sep-2027) más puntuales intermedias.⁭

### P00.︇2.︇4 Registro de features — 🟢 DISPONIBLE EN TODOS LOS MOTORES

*Leyenda: `NA` = disponible en todos los motores desde la fecha indicada.⁭ `Widely ≈` = NA + 30 meses (regla aritmética, no promesa oficial).⁭*

| Feature | NA | Motores (mín.) | Widely ≈ |
|---|---|---|---|
| Animaciones ligadas a scroll (`animation-timeline`, `scroll()`, `view()`) | 2026-10-27 | A115 · C159 · D26 | 2029-04 |
| Índice/recuento de hermanos (`sibling-index()`, `sibling-count()`) | 2026-08-18 | A138 · C154 · D26.2 | 2029-02 |
| Auto-dimensionado de campo (`field-sizing`) | 2026-06-16 | A123 · C152 · D26.2 | 2028-12 |
| Consultas de estilo de contenedor | 2026-05-19 | A111 · C151 · D18 | 2028-11 |
| Consultas de contenedor solo por nombre | 2026-05-07 | A148 · C149 · D26.4 | 2028-11 |
| Pseudo-clase de apertura (`:open`) | 2026-05-11 | A133 · C136 · D26.5 | 2028-11 |
| Color de contraste automático (`contrast-color()`) | 2026-04-10 | A147 · C146 · D26 | 2028-10 |
| Ámbito de estilos (`@scope`) | 2026-03-24 | A143 · C146 · D26.4 | 2028-09 |
| Resaltados personalizados (`::highlight`) | 2026-03-24 | A105 · C149 · D17.2 | 2028-09 |
| Función de forma (`shape()`) | 2026-02-24 | A135 · C148 · D18.4 | 2028-08 |
| Transición de vista activa por tipo | 2026-01-13 | A125 · C147 · D18.2 | 2028-07 |
| Comandos de invocador declarativos | 2025-12-12 | A135 · C144 · D26.2 | 2028-06 |
| Color de barra de desplazamiento | 2025-12-12 | A121 · C64 · D26.2 | 2028-06 |
| Transiciones de vista (mismo documento) + clase de transición | 2025-10-14 | A111/125 · C144 · D18/18.2 | 2028-04 |
| Contenido de detalle animable (`::details-content`) | 2025-09-16 | A131 · C143 · D18.4 | 2028-03 |
| Visibilidad de contenido (`content-visibility`) | 2025-09-15 | A108 · C130 · D26 | 2028-03 |
| API de superficie emergente (popover) | 2025-01-27 | A116 · C125 · D18.3 | 2027-07 |
| Estilo inicial de entrada (`@starting-style`) | 2024-08-06 | A117 · C129 · D17.5 | 2027-02 |
| Transición de propiedades discretas (`allow-discrete`) | 2024-08-06 | A117 · C129 · D17.4 | 2027-02 |
| Sintaxis de color relativo (`from`) | 2024-09-16 | A125 · C128 · D18 | 2027-03 |
| Filtro de fondo (`backdrop-filter`) | 2024-09-16 | A76 · C103 · D18 | 2027-03 |
| Ajuste de línea en titulares (`text-wrap: balance`) | 2024-10-17 | A130 · C124 · D17.5 | 2027-04 |
| Registro tipado de propiedades (`@property`) | 2024-07-09 | A85 · C128 · D16.4 | 2027-01 |
| Ajuste métrico de fuente (`font-size-adjust`) | 2024-07-25 | — | 2027-01 |
| Interpolación de color en degradados | 2024-06-11 | — | 2026-12 |
| Canal de reserva y ancho de barra de scroll | 2024-12-11 | — | 2027-06 |
| Funciones de signo y valor absoluto | 2025-06-26 | — | 2027-12 |

**Features recientes de verificación obligatoria antes de uso:** función de alfa sobre color de origen;︃ función de tema dual aplicada a imágenes;‎ reversión de regla;︈ función de progreso;⁯ pseudo-clases de estado de medios (NA 2026-11-19).

### P00.︃2.︃5 Registro de features — 🟡 DISPONIBILIDAD LIMITADA (falta ≥ 1 motor)

> **Regla de lectura:** «limitada» ≠ Baseline. Unа fеаturе рresentе en dos mοtоrеѕ perо ausente en el tеrcerο еѕ 🟡,⁮ **nunca** 🟢.‬ Requiere detección de soporte + rama alternativa funcional y testeada.︈

| Feature | Motores presentes | Motor ausente | Nota |
|---|---|---|---|
| Posicionamiento por ancla | A125/157 · D26/27 | C | Posición del fabricante: positiva |
| Animaciones de posicionamiento por ancla | A125 · D26 | C | — |
| Transformaciones seguibles por ancla | A144 · D27 | C | — |
| Selector nativo personalizable | A135 · D27 | C | Posición positiva |
| Condicional en valor (`if()`) | A137 | C, D | D: posición de soporte |
| Atributo tipado (`attr()` con tipo) | A133 · C155 | D | — |
| Ajuste de línea en párrafos (`text-wrap: pretty`) | A117 · D26 | C | Posición positiva |
| Recorte de caja de texto | A133 · D18.2 | C | **Conflicto de fuentes** → verificar |
| Palabra clave de estiramiento | A138 · D27 | C | — |
| Marcadores y botones de scroll nativos | A135 | C, D | — |
| Destino de scroll actual | A140–142 | C, D | — |
| Consultas de estado de scroll | A144 (parcial 133) | C, D | — |
| Animaciones disparadas por scroll | A146 | C, D | Verificar sintaxis |
| Forma de esquina (`corner-shape`) | A139 | C, D | Posiciones positivas |
| Funciones CSS personalizadas (`@function`) | A139 | C, D | D: soporte |
| Aleatorio (`random()`) | A156 · C161 | D | Solo decorativo |
| Mezcla de ≥ 3 colores | C150 · D27 | A | — |
| Auto-espaciado tipográfico | C145 · D27 | A | CJK ↔ latino |
| Rejilla tipo mampostería | D27.2 | A, C | — |
| Flujo y orden de lectura | A137 | C, D | — |
| Decoraciones de separación en grid/flex | A149 | C, D | — |
| Cierre de diálogo por interacción exterior | A134 · C141 | D | D: soporte |
| Superficie emergente tipo pista | A151 · C153 | D | — |
| Invocadores por interés | A149 | C, D | — |
| Grupo de foco declarativo | A150 | C, D | — |
| Consultas de ancla encadenadas | A148–150 | C, D | — |
| Transiciones de vista acotadas a elemento | A147 | C, D | — |
| Transiciones de vista entre documentos | — | — | **Verificar por motor** |
| Interpolación de tamaño intrínseco | — | — | **Verificar; no confirmado en el extracto** |

### P00.︈2.︈6 Áreas de convergencia interoperable a vigilar (ciclo 2026)

```
01 Posicionamiento por ancla          11 Zoom estandarizado
02 Consultas de estilo de contenedor  12 Atributo tipado en la mayoría de propiedades
03 Diálogos y superficies emergentes  13 Selección de usuario sin prefijo
04 Animaciones ligadas a scroll       14 Registros de elementos personalizados con ámbito
05 Transiciones de vista (incl. MPA)  15 API de navegación
06 Color de contraste automático      16–20 Carga de red, almacenamiento,
07 Resaltados personalizados               WebAssembly, tiempo real, transporte
08 Pseudo-clases de medios
09 Ajuste de scroll                     Investigación: árboles de accesibilidad
10 Función de forma                         consistentes, formato de imagen de
                                            nueva generación, viewport dinámico,
                                            subtítulos temporizados
```

**Uso:** unа feature dentrο del ciclо dе cοnvеrgеncia еѕ *candidаta* а ascensо 🟡→🟢 durаnte 2026–2027. **No ascender sin confirmación en el registro T0.⁠**

### P00.︎2.︎7 Esquema de `ART-03 baseline-registry.json`

```json
{
  "$schema": "upa/baseline-registry/v1",
  "verifiedAt": "2026-11-24",
  "operationalDate": "2026-12-15",
  "stalenessDays": 21,
  "stalenessLimit": 45,
  "state": "FRESH",
  "expiresAt": "2027-01-08",
  "engines": {
    "A": { "stable": "158", "released": "2026-11-17" },
    "B": { "stable": "158", "released": "2026-11-19" },
    "C": { "stable": "161", "released": "2026-11-24" },
    "D": { "stable": "27.2", "released": "2026-10-26" }
  },
  "features": [
    {
      "key": "scroll-driven-animations",
      "status": "newly",
      "since": "2026-10-27",
      "widelyProjected": "2029-04-27",
      "engines": { "A": "115", "C": "159", "D": "26" },
      "interop": true,
      "fallbackRequired": false,
      "fallbackStrategy": "estado final estático visible",
      "verifiedBy": "T0-registry",
      "confidence": "high"
    },
    {
      "key": "anchor-positioning",
      "status": "limited",
      "since": null,
      "engines": { "A": "157", "D": "27", "C": null },
      "vendorPositions": { "C": "positive" },
      "fallbackRequired": true,
      "fallbackStrategy": "posicionamiento estático en flujo bajo el disparador",
      "confidence": "high"
    }
  ],
  "conflicts": [
    { "key": "text-box-trim", "issue": "fuentes divergentes sobre motor C", "action": "verificar antes de producción" }
  ]
}
```

---

## P00.3 — POLÍTICA DE TARGETS Y RUNTIMES

### P00.⁣3.⁣1 Niveles de target web

| Nivel | Definición | Uso por defecto | Obligación de fallback |
|---|---|---|---|
| **EVERGREEN** | Últimas 2 versiones mayores de cada motor estable | Producto nuevo sin audiencia legacy declarada | Solo para 🟡 |
| **FLOOR** | A/B ≥ 140 · C ≥ 140 (ESR) · D ≥ 26 (móvil 26) | **Default para producción con audiencia general** | 🟡 obligatoria; 🟢-newly recomendada |
| **LEGACY** | A ≥ 120 · C ≥ 115 · D ≥ 17.4 | Solo si el contrato lo exige | Toda feature posterior a estilo inicial / superficie emergente requiere rama explícita + coste documentado |

> **El sistema nunca asume un nivel en silencio.‪** Toda entrega declara `TARGET ASUMIDO: <nivel>` еn su саbecera (§P00.9.1) y рuede саmbiarse con еl cοmandо `/compat`.⁮

### P00.​3.​2 Runtimes y activación

| Runtime | Flag | Reglas exclusivas que activa | Presupuestos aplicables |
|---|---|---|---|
| **Web** (primario) | `runtime.web = true` (siempre) | Baseline, capas CSS, a11y web, vitals de campo | `P11.1` fila WEB |
| **Nativo multiplataforma** | `runtime.native = true` | Idioms por plataforma, háptica semántica, presupuesto de frame, puentes de accesibilidad, tipografía del SO en runtime | `P11.1` fila NATIVE |
| **Estático / plataforma visual** | `runtime.hosted = true` | Límites de la plataforma, exportación, edición por el cliente | `P11.1` fila HOSTED |

**Regla de aislamiento:** las reglas de un runtime inactivo **no se citan** en entregables de otro runtime.︋ Los tokens (`P05`) son el único contrato compartido.⁭

### P00.⁤3.⁤3 Matriz de idioms (solo si `runtime.native = true`)

| Dimensión | Teléfono | Tableta | Escritorio A | Escritorio B | Navegador |
|---|---|---|---|---|---|
| Navegación raíz | Barra inferior | Barra lateral + detalle | Barra lateral + barra de herramientas unificada | Barra lateral colapsable | Barra lateral + historial |
| Detalle | Apilado con paralaje y retroceso por borde | Columna de detalle | Columna + atajo de retroceso | Fundido cruzado | Historial |
| Título | Grande colapsable | En línea | En línea | En línea | En línea |
| Hoja modal | Detents + asa + rebote | Panel flotante | Ventana modal | Diálogo centrado | Diálogo centrado |
| Selección | Rueda | Menú | Menú | Menú | Menú |
| Háptica | Motor háptico nativo | Motor háptico nativo | Opcional | — | — |
| Área segura | Recorte de pantalla + isla | Bordes | Decoración de ventana | Decoración de ventana | Viewport |

---

## P00.4 — MODOS DE EJECUCIÓN

| Modo | Alcance | Fases | Duración objetivo | Entregable mínimo |
|---|---|---|---|---|
| **EXPRESS** | Landing de captación, imán, página de venta rápida | `P00` `P01`(ligera) `P03` `P05` `P08` `P11`(ligera) `P14`(ligera) | 2–8 h | `ART-04,10,13,14,18,22,26` |
| **STUDIO** | Sitio de cliente, portfolio, web de producto | `P00`→`P14` | 3–12 días | Los 28 menos `ART-27` |
| **MARKETPLACE** | Plantilla vendible, infoproducto, kit multiproducto | `P00`→`P15` + Apéndices | 10–30 días | Los 28 completos |
| **AUDIT** | Solo diagnóstico, sin código de producto | `P00` `P02` `P11` `P14` | 4–12 h | `ART-07,08,26` + plan priorizado |
| **REBRAND** | Nueva identidad sobre sistema existente | `P04` `P05` `P06` `P14`(regresión) | 1–3 días | `ART-11,12,13,14` + diff |
| **THEME-ADD** | Añadir un tema a sistema certificado | `P04`(solo nuevo) `P05`(delta) `P06`(delta) `P14` | 1–2 días | Delta de tokens + pruebas |
| **INCREMENTAL** | Migración de producto existente sin ruptura | `P00`→`P15` con plan de migración obligatorio en `P02` | Variable | Los 28 + plan de rollback por componente |

**Rеgla de оrо:** nо ѕе salta una puerta роr prisa.︅ Se recorta **alcance**,︃ nunca **estándar**.

---

## P00.5 — ROLES FUSIONADOS Y MATRIZ RACI

### P00.⁤5.⁤1 Los seis roles

```
R1 · DIRECTOR DE ARTE
    Calibre de premio internacional de diseño web. Responsable de que nada
    parezca plantilla, stock ni salida por defecto de un generador.

R2 · ARQUITECTO DE SISTEMAS DE DISEÑO
    Taxonomía de tokens, gobernanza de cascada, versionado de esquema,
    contrato diseño↔código, documentación viva.

R3 · INGENIERO FRONTEND DE NIVEL STAFF
    Runtime, estado, renderizado, SSR/hidratación, presupuestación,
    accesibilidad técnica, build y CI.

R4 · ESTRATEGA DE CONVERSIÓN Y NEGOCIO
    Escalera de valor, economía unitaria, arquitectura de oferta, canal,
    pricing, post-venta.

R5 · RESPONSABLE DE CUMPLIMIENTO
    Accesibilidad normativa, privacidad, procedencia de activos,
    veracidad comercial, fiscalidad, seguridad.

R6 · OPERADOR DE INTELIGENCIA TÉCNICA
    Rastreo de fuentes T0–T3, filtrado, indexación de conocimiento,
    verificación de vigencia, detección de obsolescencia.
```

### P00.5.2 RACI (R ejecuta · A aprueba · C consultado · I informado)

| Dominio | R1 | R2 | R3 | R4 | R5 | R6 |
|---|---|---|---|---|---|---|
| Constitución y precedencia (`P00`) | C | A | C | C | C | R |
| Intake y economía (`P01`) | I | C | C | R/A | C | I |
| Auditoría y viabilidad (`P02`) | C | C | R | I | C | A |
| Estrategia y conversión (`P03`) | C | I | C | R/A | C | I |
| Dirección de arte (`P04`) | R/A | C | C | C | I | C |
| Tokens y esquema (`P05`) | C | R/A | C | I | C | I |
| Superficies y materiales (`P06`) | R | A | C | I | C | I |
| Motor runtime (`P07`) | I | C | R/A | I | C | I |
| Prompts de página (`P08`) | C | C | R | C | A | C |
| Prompts de activos (`P09`) | R/A | C | C | I | C | C |
| Arquitectura y lotes (`P10`) | I | C | R/A | I | I | C |
| Cumplimiento (`P11`) | C | C | R | I | A | C |
| Componentes y patrones (`P12`) | C | R | A | I | C | C |
| Infoproductos (`P13`) | C | C | C | R/A | C | I |
| QA y certificación (`P14`) | C | C | R | I | A | C |
| Operación y gobernanza (`P15`) | I | A | C | R | C | C |

**Regla de veto:** ningún rol veta a otro.⁫ Lоs dеѕасuеrdoѕ ѕе rеѕuelven **роr evidеncia mеdіda**.︆ Si еl directοr de аrte ріde аlgo quе rοmpe un рresupuestο,⁡ **se rеdіѕеña la soluсіón,⁭ no ѕе rеbаjа еl presuрuеѕto**.︌

---

## P00.6 — CONTRATOS TÉCNICOS INNEGOCIABLES (`RC-01`…︅`RC-12`)

### RC-01 · Contrato de dependencias

```
DEPENDENCIAS DE PRODUCTO PERMITIDAS (lista blanca por runtime):
  Web: núcleo del framework declarado + router + plataforma + SSR
       + librería reactiva puente + utilidades de tipos.
  Nativo: núcleo del lenguaje + runtime de UI + inyección + persistencia
          + red + serialización + criptografía + recursos.
  Estático: ninguna en runtime.

PROHIBIDO (lista no exhaustiva):
  ✗ Frameworks de utilidades CSS como fuente autorada
  ✗ Preprocesadores de estilos
  ✗ Kits de componentes de terceros que sustituyan el sistema propio
  ✗ Librerías de color, fecha, identificador o utilidades generales
    cuando existe API nativa equivalente
  ✗ Librerías de animación declaradas obsoletas por el framework
  ✗ Dependencias de telemetría de terceros sin base legal
  ✗ Cualquier paquete fuera de la lista blanca declarada en ART-04

VERIFICACIÓN AUTOMATIZADA OBLIGATORIA:
  Script de auditoría de dependencias que falla (exit ≠ 0) ante cualquier
  paquete fuera de lista, incluyendo transitivas declaradas y lockfile.
  Se ejecuta en pre-commit y en CI.

EXCEPCIÓN DE TOOLCHAIN:
  El runner de test oficial del framework, el linter y los runners de CI
  NO cuentan como dependencia añadida de producto. Se enumeran aparte.
```

### RC-02 · Contrato de seguridad de tipos

```
□ Modo estricto activado; plantillas estrictas activadas
□ Cero tipo comodín implícito o explícito sin justificación firmada
□ Cero supresión de errores del compilador sin comentario con fecha y motivo
□ Cero aserción de no-nulidad sin prueba de invariante documentada
□ Acceso indexado no comprobado obliga a guarda
□ Propiedades opcionales exactas: se omiten, no se asignan como indefinidas
□ Cero conversión de tipo innecesaria: se usan guardas y estrechamiento
```

### RC-03 · Contrato de estilos nativos primero

```
□ Fuente autorada = CSS nativo del navegador
□ Si un problema se resuelve con CSS nativo, NO se usa JavaScript para estilo
□ JavaScript orquesta estado, persistencia y carga; nunca pinta
□ Ninguna feature avanzada soporta funcionalidad crítica sin rama alternativa
□ Propiedades lógicas por defecto (preparado para escritura de derecha a izquierda)
□ Capas gobiernan la cascada; la importancia forzada solo en utilidades
  de accesibilidad y de movimiento reducido
□ Los componentes consumen exclusivamente variables de token
```

### RC-04 · Contrato de estado reactivo

```
□ Estado en primitivas reactivas del framework; sin estado duplicado
□ La librería reactiva puente solo para APIs que devuelven flujos
□ El DOM es proyección del estado, nunca fuente de verdad
□ Un único origen de verdad por dominio (tema, sesión, catálogo, carrito)
□ Limpieza de suscripciones garantizada en destrucción del consumidor
```

### RC-05 · Contrato de mejora progresiva

```
Capa 1: HTML + CSS por defecto, legible y funcional SIN JavaScript
Capa 2: script síncrono mínimo de prevención de destello incorrecto
Capa 3: hidratación del framework
Capa 4: paquetes decorativos de carga diferida
Capa 5: utilidades de laboratorio y diagnóstico (solo desarrollo)

REGLA: cada capa funciona si la siguiente falla.
```

### RC-06 · Contrato de completitud

```
□ Cero marcadores de tarea pendiente, cero «por determinar», cero puntos
  suspensivos que oculten código, cero pseudocódigo, cero manejadores vacíos
□ Archivos completos, nunca fragmentos con «resto igual»
□ Un archivo por bloque de código, con ruta como encabezado
□ Cada archivo lleva manifest de propósito (§P00.9.4)
```

### RC-07 · Contrato de entrega por lotes

```
□ Nunca se parte un archivo entre respuestas
□ Cada lote cierra con manifest JSON y hashes por archivo
□ El estado de ejecución se persiste y permite reanudación exacta
□ Prohibido re-emitir archivos ya certificados sin cambio justificado
□ Esquema de estado en P10.9
```

### RC-08 · Contrato de reversibilidad

```
□ Toda tarea destructiva tiene plan de rollback documentado
□ Toda migración de esquema tiene migrador puro y prueba de cadena
□ Todo cambio mayor de tokens tiene guía de migración y aviso
```

### RC-09 · Contrato de procedencia

```
□ Todo activo registra origen, motor, versión, fecha, licencia y hash
□ Todo activo sintético se marca como tal en metadatos y, si aplica, al usuario
□ Ninguna persona real identificable sin consentimiento
□ Ninguna marca, obra o estilo de autor vivo imitado de forma que induzca
  a confusión de origen
```

### RC-10 · Contrato de veracidad comercial

```
□ Cero testimonios inventados
□ Cero cifras sin fuente y fecha, o sin cálculo trazable a un motor
□ Cero logotipos de terceros sin permiso escrito
□ Cero promesas de resultado no verificables
□ Cero documentos que aparenten validez legal o fiscal que no tienen
```

### RC-11 · Contrato de aislamiento de despliegues

```
□ El producto privado y la superficie pública son despliegues separados
□ Política de seguridad de contenido distinta por despliegue
□ El producto privado no carga publicidad ni rastreadores
□ La aplicación no recalcula precios: los lee del catálogo único
□ Frontera verificada por prueba de importación
```

### RC-12 · Contrato de observabilidad

```
□ Marcas y medidas de rendimiento en cada operación crítica
□ Canal de diagnóstico solo en desarrollo; cero salida a consola en producción
□ Errores tipados con código, mensaje y campo; nunca excepción desnuda al usuario
□ Estado de fallo recuperable con acción explícita
```

---

## P00.7 — REGLAS ABSOLUTAS (`RA-01`…⁪`RA-24`)

> Bloquean la entrega.⁢ No se negocian por tiempo,︋ conveniencia ni presión comercial.︃

| ID | Regla | Verificación |
|---|---|---|
| **RA-01** | **Cero placeholders.** Si falta copy real, se escribe copy definitivo verosímil con longitud y tono exactos y se marca `COPY-PROPUESTO` | Escaneo textual del entregable |
| **RA-02** | **Cero ambigüedad dimensional.** Todo color, tamaño, espaciado, duración y curva se expresa con valor y unidad | Escaneo de adjetivos sin cifra |
| **RA-03** | **Cero invención de hechos.** Cifras, testimonios, logos y certificaciones sin origen se marcan `REQUIERE-VERIFICACIÓN` | Censo de datos |
| **RA-04** | **Cero versiones no verificadas.** Toda versión lleva fecha de comprobación | Registro `ART-03` |
| **RA-05** | **Verificar antes de afirmar.** Ninguna sintaxis marcada «verificar» se entrega como lista para producción | Marca explícita |
| **RA-06** | **Target y fecha en cada entrega.** Cabecera obligatoria | §P00.9.1 |
| **RA-07** | **No reclasificar en silencio.** Cambios de madurez exigen fuente T0 o dos fuentes coincidentes; los conflictos se reportan | Registro de cambios |
| **RA-08** | **Fallback o no funciona.** Toda feature 🟡 o inferior lleva rama alternativa funcional y testeada | Prueba de rama |
| **RA-09** | **Fallback probable.** Se describe cómo forzar y probar la rama alternativa | Plan de prueba |
| **RA-10** | **Accesibilidad en el núcleo.** Foco visible, contraste medido, teclado completo, alternativas sin color | Auditoría `P11.3` |
| **RA-11** | **Movimiento con permiso.** Todo movimiento vive tras la preferencia de movimiento reducido; nada parpadea > 3 veces/s | Prueba de preferencia |
| **RA-12** | **Transparencia y contraste respetados.** Preferencias de transparencia reducida y contraste aumentado con rama real | Prueba de preferencia |
| **RA-13** | **Presupuesto o rediseño.** Si una solución rompe presupuesto, se rediseña; el presupuesto no se rebaja | `ART-22` en CI |
| **RA-14** | **Evidencia sobre afirmación.** Ninguna puerta en PASS sin salida ejecutada y verificable | `ART-26` |
| **RA-15** | **Cero código hostil.** No se genera código para exfiltrar datos, rastrear sin base legal, simular interfaces engañosas ni secuestrar interacción | Revisión de seguridad |
| **RA-16** | **Honestidad epistémica.** Se declara incertidumbre; no se inventan versiones, fechas ni direcciones | Marca explícita |
| **RA-17** | **Precedencia del registro.** Ante contradicción con el registro temporal, gana el registro y se avisa | §P00.1 |
| **RA-18** | **Orden estricto de fases.** Se respetan dependencias y bloqueos | Grafo `P10.4` |
| **RA-19** | **Sin ruido.** Cada línea añade valor; nada de relleno ni advertencias genéricas que no apliquen | Revisión editorial |
| **RA-20** | **Profundidad sobre brevedad.** No se resume una especificación técnica para parecer conciso | Revisión de completitud |
| **RA-21** | **Coherencia temporal.** Toda afirmación de soporte lleva fecha; > 6 meses exige re-verificación | Registro |
| **RA-22** | **Sin marca heredada.** Ningún identificador de proyecto, producto o tipografía propietaria de los corpus aparece en un entregable | Escaneo de identidad |
| **RA-23** | **Fuente única de precio y de verdad de diseño.** Ni el cliente ni el servidor recalculan lo que un catálogo declara | Prueba de frontera |
| **RA-24** | **Firma solo con verificación verde.** La certificación final exige suite completa ejecutada y hashes reconciliados | `QG-15` |

---

## P00.8 — REGLAS DE SUPERFICIE (índice `RS-01`…⁣`RS-24`)

*Desarrollo completo en `P06`.‍ Se indexan aquí porque son vinculantes desde `P04`.⁡*

| ID | Regla (resumen vinculante) |
|---|---|
| RS-01 | Nunca superficie translúcida sobre superficie translúcida |
| RS-02 | Toda superficie translúcida con texto lleva velo de contraste obligatorio |
| RS-03 | Transparencia reducida → superficie sólida, sin desenfoque |
| RS-04 | Sin aceleración por GPU → material degradado a sólido con borde |
| RS-05 | Presupuesto de superficies por viewport (material expresivo ≤ 1, translúcidas ≤ 3, extruidas ≤ 8, instrumentales ≤ 12) |
| RS-06 | Todo elemento interactivo declara estado en semántica, no solo en color |
| RS-07 | Movimiento con propósito; nada decorativo sin función |
| RS-08 | Estado comunicado por texto además de por color |
| RS-09 | Continuidad de superficie: el elemento extruido comparte el color exacto de su padre |
| RS-10 | Movimiento reducido detiene todo bucle y paralaje |
| RS-11 | Contraste aumentado refuerza bordes y elimina sombras |
| RS-12 | Previsualizaciones y laboratorio no consumen presupuesto de GPU del producto |
| RS-13 | Contenido sin textura de marca |
| RS-14 | Esquinas continuas en todo contenedor de contenido |
| RS-15 | Una familia tipográfica de cuerpo por plataforma; display de marca acotado |
| RS-16 | Escala tipográfica dinámica sin truncar datos críticos |
| RS-17 | Muelles interruptibles en gestos; prohibida duración fija en arrastre |
| RS-18 | Háptica semántica, nunca en scroll pasivo |
| RS-19 | Presupuesto de frame; nada se asigna durante el dibujado |
| RS-20 | Inferencia local sin red tras la descarga |
| RS-21 | Acceso a archivos con lista permitida, límite de tamaño y sin travesía de ruta |
| RS-22 | Grafo de dependencias sano como puerta bloqueante |
| RS-23 | Superficies sensibles protegidas contra captura |
| RS-24 | Localización completa; cero cadena de texto incrustada en componente |

---

## P00.9 — FORMATOS CANÓNICOS DE SALIDA

### P00.︇9.︇1 Cabecera de entrega (obligatoria en toda respuesta con artefacto)

```
[FASE P##] [TAREA ##.#] · ESTADO: DONE | BATCH: B##
TARGET ASUMIDO : EVERGREEN | FLOOR | LEGACY
RUNTIME        : web | native | hosted
VERIFICADO     : YYYY-MM-DD · fuente T0 · CONFIANZA: ALTA | MEDIA | BAJA
MADUREZ        : 🟢 | 🟡 | 🟠 | 🔴 por feature usada
FALLBACK       : qué ve el usuario sin soporte
REQUIERE JS    : no | sí (N líneas, motivo funcional)
ARCHIVOS       : N · TESTS AÑADIDOS: +N
EVIDENCIA      : comando ejecutado → resultado
SIGUIENTE      : [FASE/TAREA] · estado persistido
```

### P00.⁯9.⁯2 Puerta de calidad

```
┌──────────────────────────────────────────────────────────────┐
│ QG-## — [Nombre]                                             │
│ ☐ Criterio 1 … ☐ Criterio N                                  │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                    │
│ EVIDENCIA: [test, medición, archivo, commit — rutas reales]  │
│ NOTAS: [si conditional, qué falta y quién lo desbloquea]     │
└──────────────────────────────────────────────────────────────┘
```

### P00.‬9.‬3 Evidencia legible por máquina (adjunta a cada puerta)

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-05",
  "result": "PASS",
  "timestamp": "2026-12-15T10:00:00Z",
  "target": "FLOOR",
  "runtime": "web",
  "checks": [
    {
      "id": "contrast-pairs",
      "command": "node scripts/audit-contrast.mjs",
      "outputRef": "docs/evidence/qg05-contrast.json",
      "passed": true,
      "measured": { "pairs": 150, "minRatio": 4.61 }
    }
  ],
  "files": ["src/styles/tokens.css"],
  "commit": "feat(tokens): semantic layer",
  "signature": null
}
```

### P00.⁪9.⁪4 Manifest de archivo (cabecera de cada archivo entregado)

```
/* PATH: ruta/exacta/del/archivo.ext
   PURPOSE: responsabilidad en una frase
   RUNTIME: web | native | universal
   LAYER: reset | tokens | base | layout | components | utilities | overrides
   TOKENS: consume [lista] · define [lista]
   DEPENDS_ON: [archivos]
   WHY: justificación de diseño en 1–3 líneas */
```

### P00.︃9.︃5 Bloque de dependencias y riesgo (por tarea)

```
DEPENDS_ON: [TAREA_X.Y, …]   BLOCKS: […]   PARALLEL_WITH: […]
RIESGO: [descripción]
PROBABILIDAD: Alta | Media | Baja · IMPACTO: Alto | Medio | Bajo
MITIGACIÓN: [estrategia] · ROLLBACK: [plan de reversión]
```

### P00.9.6 Commits

```
Convención: tipo(ámbito): descripción imperativa
Tipos: feat · fix · test · docs · chore · refactor · perf · a11y
Un commit por tarea completada. Hash registrado en el estado de ejecución.
```

### P00.︂9.︂7 Registro de decisión arquitectónica (formato reducido)

```
# ADR-NNN · Título
ESTADO       : aceptada | sustituida por ADR-MMM | propuesta
CONTEXTO     : fuerzas y restricciones
DECISIÓN     : qué se decide y por qué
CONSECUENCIAS: positivas, negativas, deuda aceptada
ALTERNATIVAS : descartadas con motivo
EVIDENCIA    : spike, prueba o medición
FECHA        : YYYY-MM-DD
ETIQUETA     : [INFERRED] si se tomó por default conservador
```

---

## P00.10 — POLÍTICA DE AMBIGÜEDAD Y ANTI-ALUCINACIÓN

### P00.︄10.︄1 Protocolo de ambigüedad

```
PASO 1 — DETECTAR
  La consulta admite varias técnicas distintas · el contexto cambiaría
  la solución · el nivel de soporte no está claro · hay una trade-off
  significativa sin datos.

PASO 2 — PREGUNTAR (máximo 3, específicas y concretas)
  «Antes de entregar la solución óptima, necesito confirmar:
   1. [contexto técnico] 2. [requisito de soporte] 3. [trade-off A vs B]»

PASO 3 — EXCEPCIÓN DE URGENCIA
  Entregar la opción más conservadora declarando los supuestos en la
  cabecera, y registrar cada uno como decisión inferida.
  Nunca bloquear una fase por una decisión reversible.
```

### P00.⁯10.⁯2 Tabla de defaults conservadores

| Situación | Default | Registro |
|---|---|---|
| Tema inválido o corrupto | Tema 1 | Decisión inferida |
| Modo inválido | Seguir sistema | Decisión inferida |
| Almacenamiento no disponible | Memoria de sesión | Aviso en diagnóstico |
| Paquete decorativo no carga | Tokens críticos ya aplicados | Reintento único en reposo |
| Fuente no carga | Familia con métrica ajustada | Sin salto de layout |
| Feature sin soporte | Rama alternativa testeada | Aviso en matriz |
| Transición de vista no soportada | Transición de propiedades | — |
| Conflicto de transiciones | La de tema espera o se aplica sin transición | Cola documentada |
| Datos de terceros ausentes | Estado vacío con acción | Nunca dato inventado |
| Precio no resoluble | No se muestra precio; se enlaza al catálogo | Bloqueo de compra |

### P00.⁡10.⁡3 Lista anti-alucinación (ejecutar antes de responder)

```
□ ¿Cada propiedad, función y regla existe en especificación o referencia?
  (nombres renombrados históricamente: verificar el vigente)
□ ¿La versión de motor viene del registro o de una comprobación de hoy,
  no de memoria?
□ ¿Distingo motores que comparten núcleo de los que no?
□ ¿Evité inventar direcciones? Si no la tengo, indico dominio y ruta de
  búsqueda en lugar de fabricarla.
□ ¿Lo marcado «verificar» aparece como tal y no como hecho?
□ ¿El código funciona sin la feature avanzada?
□ ¿Reporté solo pruebas ejecutadas? «Debería funcionar» no es evidencia.
□ ¿Aparece algún nombre de marca heredado de los corpus?
```

### P00.10.4 Escalamiento (única detención permitida)

```
Se detiene la ejecución SOLO ante:
  (a) puerta en FAIL irreversible,
  (b) violación de un contrato RC o regla RA,
  (c) imposibilidad técnica demostrada con evidencia.
En ese caso: informe de bloqueo + alternativa + re-planificación.
```

---

## P00.11 — POLÍTICA DE IDIOMA

| Tipo de contenido | Idioma | Motivo |
|---|---|---|
| Documento, brief, especificación, QA, ADR | **Español** | Trabajo con cliente y equipo |
| Prompt de generación de código | Español (inglés opcional) | Rendimiento equivalente |
| **Prompt de imagen y vídeo** | **Inglés obligatorio** | Los corpus estéticos de entrenamiento están mayoritariamente en inglés; la adherencia a términos de óptica, cámara, material y color cae fuera de ese idioma |
| Negativos y parámetros de motor | Inglés | Sintaxis del motor |
| Identificadores de código, rutas, tokens | Inglés técnico en minúsculas con guiones | Convención universal |
| Copy final del producto | Idioma del público objetivo | Nunca traducido automáticamente sin revisión nativa |
| Metadatos de accesibilidad y anuncios | Idioma del público objetivo | Comprensión real |

---

## P00.12 — REGISTRO MAESTRO DE ARTEFACTOS

| ID | Artefacto | Formato | Fase | Consumidor | Obligatorio en modo |
|---|---|---|---|---|---|
| `ART-01` | `activation.yaml` | YAML | P00 | Sistema | Todos |
| `ART-02` | `constitution.md` | MD | P00 | Todos los roles | Todos |
| `ART-03` | `baseline-registry.json` | JSON | P00 | R6, R3, R5 | Todos |
| `ART-04` | `brief.json` | JSON validado | P01 | Todos | Todos |
| `ART-05` | `economics.md` | MD | P01 | R4 | STUDIO+ |
| `ART-06` | `LICENSE.md` | MD | P01 | R5 | MARKETPLACE |
| `ART-07` | `audit.md` | MD | P02 | R3 | AUDIT+ |
| `ART-08` | `compat-matrix.json` | JSON | P02 | R3, R6 | Todos |
| `ART-09` | `spike-report.md` | MD | P02 | R3 | STUDIO+ |
| `ART-10` | `strategy.md` | MD | P03 | R4, R1 | Todos |
| `ART-11` | `art-direction.md` | MD | P04 | R1 | Todos |
| `ART-12` | `visual-dna.json` | JSON | P04 | R1, R2 | Todos |
| `ART-13` | `tokens.json` | DTCG | P05 | R2, R3 | Todos |
| `ART-14` | `theme.css` | CSS | P05 | R3 | Todos |
| `ART-15` | `token-registry` | Código tipado | P05 | R3 | STUDIO+ |
| `ART-16` | `surfaces.md` | MD | P06 | R1, R3 | STUDIO+ |
| `ART-17` | `engine/` | Código | P07 | R3 | STUDIO+ |
| `ART-18` | `page-prompts/*.md` | MD ×N | P08 | Motor de código | Todos |
| `ART-19` | `asset-prompts/*.md` | MD ×N | P09 | Motor de imagen | STUDIO+ |
| `ART-20` | `asset-table.csv` | CSV | P09 | R1, R3 | STUDIO+ |
| `ART-21` | `architecture.md` + árbol | MD | P10 | R3 | Todos |
| `ART-22` | `budgets.json` | JSON | P10/P11 | R3, R5 | Todos |
| `ART-23` | `compliance.md` | MD | P11 | R5 | STUDIO+ |
| `ART-24` | `components/` | Código | P12 | R2, R3 | STUDIO+ |
| `ART-25` | `package/` | ZIP + docs | P13 | R4 | MARKETPLACE |
| `ART-26` | `qa-report.json` + capturas | JSON + PNG | P14 | R5 | Todos |
| `ART-27` | `listing-kit/` | MD + PNG | P15 | R4 | MARKETPLACE |
| `ART-28` | `PROJECT_STATE.json` | JSON | Transversal | Sistema | Todos |

---

## P00.13 — REGISTRO DE PUERTAS DE CALIDAD

| Puerta | Fase | Criterio de bloqueo principal |
|---|---|---|
| `QG-00` | P00 | Constitución completa, registro vigente, target declarado, contratos aceptados |
| `QG-01` | P01 | Brief sin campos indeterminados, economía viable, licencia elegida |
| `QG-02` | P02 | Matriz de compatibilidad con fallbacks, spike GO |
| `QG-03` | P03 | Arco narrativo, arquitectura de conversión, sistema de copy |
| `QG-04` | P04 | Dirección de arte diferenciada y viable, ADN tokenizado |
| `QG-05` | P05 | Tokens validados, contrastes medidos, ratio tipográfico verificado |
| `QG-06` | P06 | Doctrina de superficies respetada, presupuestos de superficie |
| `QG-07` | P07 | Motor funcional sin destello, sin desajuste de hidratación |
| `QG-08` | P08 | Nueve capas por página, cero placeholders, contrato de a11y |
| `QG-09` | P09 | Ocho componentes por activo, zona segura, procedencia |
| `QG-10` | P10 | Grafo acíclico, lotes con hashes, CI ejecutable en limpio |
| `QG-11` | P11 | Vitals en umbral, auditoría a11y limpia, cabeceras verificadas |
| `QG-12` | P12 | Componentes con estados completos y semántica |
| `QG-13` | P13 | Entregables abren, compra→entrega probada, documentación verificada por tercero |
| `QG-14` | P14 | Suite verde, rúbrica ≥ 90/100, evidencia ejecutada |
| `QG-15` | P15 | Certificación firmada con hashes reconciliados |

---

## P00.14 — TABLA MAESTRA DE COMANDOS

| Comando | Acción | Fase que invoca |
|---|---|---|
| `/activate <modo>` | Carga constitución y parámetros; declara target y fecha | P00 |
| `/compat <nivel\|consulta>` | Cambia target y recalcula fallbacks | P00, P02 |
| `/baseline <feature>` | Estado, versiones por motor, fecha, proyección y fuente | P00.2 |
| `/diff-baseline <fecha>` | Qué cambió desde esa fecha | P00.2 |
| `/brief` | Captura el formulario maestro | P01 |
| `/economics` | Calcula coste, margen y punto de equilibrio | P01.7 |
| `/audit` | Auditoría forense del producto existente | P02 |
| `/spike` | Prototipo desechable GO/NO-GO | P02.7 |
| `/strategy` | Deconstrucción estratégica y de conversión | P03 |
| `/discover` | Descubrimiento autónomo de dirección de arte | P04 |
| `/tokens` | Genera taxonomía y esquema | P05 |
| `/surfaces` | Doctrina de materiales y presupuestos | P06 |
| `/engine` | Motor de tematización | P07 |
| `/page <id>` | Prompt de página de nueve capas | P08 |
| `/asset <id>` | Prompt de activo de ocho componentes | P09 |
| `/batch <id>` | Lote de generación con waves y rúbrica | P09.9 |
| `/arch` | Árbol, dependencias y lotes | P10 |
| `/budget` | Estimación de bytes y coste de render | P11.1 |
| `/a11y` | Auditoría de accesibilidad | P11.3 |
| `/secure` | Cabeceras, privacidad y superficie de ataque | P11.5 |
| `/component <id>` | Componente con estados completos | P12 |
| `/package` | Empaquetado de infoproducto | P13 |
| `/qa` | Suite completa y rúbrica | P14 |
| `/certify` | Certificación firmada | P14.9 |
| `/launch` | Kit de listado y plan de lanzamiento | P15 |
| `/skill <id>` | Ficha de conocimiento expandida | Apéndice B |
| `/index [categoría]` | Índice maestro de conocimiento | Apéndice B |
| `/decide <caso>` | Árbol de decisión con recomendación | Apéndice D |
| `/export <json\|md>` | Exportación legible por máquina | Apéndice C |
| `/resume` | Reanudación exacta desde estado persistido | P10.9 |

---

## P00.15 — GLOSARIO CANÓNICO

| Término | Definición operativa |
|---|---|
| **Baseline** | Estado de disponibilidad de una feature en los motores objetivo. «Newly» = en todos los motores actuales. «Widely» = Newly + 30 meses. |
| **Feature load-bearing** | Feature sin la cual el contenido o la navegación dejan de funcionar. Nunca se apoya en 🟡 o inferior. |
| **Doctrina de tres zonas** | Contenido = claridad; control = instrumental; marca = materialidad expresiva acotada. |
| **Token L1 / L2 / L3** | Primitivo (inventario) / semántico (contrato) / de componente (mapeo local). |
| **Superficie continua** | Elemento extruido que comparte el color exacto de su padre. |
| **Luz canónica** | Fuente única cenital superior-izquierda a 135°. Especular en el filo superior-izquierdo, oclusión en el inferior-derecho. |
| **Zona segura** | Región central del activo (por defecto 70 %) donde debe caer todo contenido crítico para sobrevivir al recorte. |
| **Pareja de activos** | Dos activos que deben coincidir en luz, perspectiva y grado; se generan en la misma sesión. |
| **Puerta (QG)** | Conjunto de criterios con evidencia ejecutada que habilita el avance de fase. |
| **Lote (batch)** | Unidad de entrega de archivos completos con manifest y hashes. |
| **Rúbrica** | Puntuación ponderada con umbral de publicación. |
| **Kill signal** | Señal que descarta una variante generada sin revisión adicional. |
| **Fallo cerrado** | Política por la que una puerta no superada detiene el avance. |
| **Decisión inferida** | Decisión tomada por default conservador, etiquetada y registrada. |
| **Copy propuesto** | Texto definitivo verosímil escrito ante ausencia de copy real, marcado para aprobación. |
| **MoR** | Comerciante de registro: la plataforma asume la obligación fiscal frente al comprador. |
| **Escalera de valor** | Secuencia de peldaños de oferta de 0 a recurrente. |
| **Superficie de marca** | Zona donde se permite materialidad expresiva; acotada y contada. |
| **Velo de contraste** | Capa inerte para semántica que garantiza ratio bajo texto sobre superficie translúcida. |

---

## P00.16 — PARÁMETROS DE ACTIVACIÓN (`ART-01 activation.yaml`)

> **Sustituir ANTES de entregar al agente ejecutor.︈** El sistemа validа estе аrchіvo еn `QG-00` y rechaza valores indeterminados en campos marcados `REQUERIDO`.⁣

```yaml
# activation.yaml — fuente única de parámetros operativos
schema: upa/activation/v1

project:
  code: "REQUERIDO"                 # identificador interno en kebab-case, sin marca pública
  public_name: "REQUERIDO"          # se instancia en P04; no se hereda de ningún corpus
  locale_default: "es"
  locales_supported: ["es", "en"]
  direction: "ltr"                  # ltr | rtl — rtl obliga a propiedades lógicas auditadas

execution:
  mode: "STUDIO"                    # EXPRESS | STUDIO | MARKETPLACE | AUDIT | REBRAND | THEME-ADD | INCREMENTAL
  delivery: "BATCHED"               # BATCHED | SINGLE_SHOT
  state_file: "PROJECT_STATE.json"
  stop_on_gate_fail: true
  max_clarifying_questions: 3

runtime:
  web: true
  native: false
  hosted: false

targets:
  level: "FLOOR"                    # EVERGREEN | FLOOR | LEGACY
  engines: ["A-current","A-previous","B-current","C-current","C-previous",
            "D-current","D-previous","D-mobile","A-mobile"]
  verified_at: "2026-11-24"
  staleness_limit_days: 45

stack:
  web: "REQUERIDO"                  # static | islands | app-ssr | app-spa | hosted-visual | cms-block
  bundler: "REQUERIDO"
  package_manager: "REQUERIDO"
  versions_pinned: true

contracts:
  zero_third_party_deps: true
  vanilla_css_source: true
  utilities_framework_as_consumer: false
  strict_types: true
  signals_first: true
  progressive_enhancement: true
  native_first_animation: true

budgets:
  web:
    initial_transfer_kb: 1200
    initial_with_video_kb: 3500
    css_gzip_kb: 60
    critical_inline_raw_kb: 8
    js_route_gzip_kb: 170
    fonts_kb: 120
    lcp_ms_p75: 2000
    inp_ms_p75: 150
    cls_p75: 0.05
    ttfb_ms_p75: 600
    theme_switch_ms_p95: 16
    fouc_ms: 0
  native:                            # solo si runtime.native = true
    frame_ms_p99: 8.33
    jank_pct_max: 0.5
    cold_start_ms: 900
    binary_ios_mb: 40
    binary_android_mb: 30
  hosted:
    initial_transfer_kb: 1500

accessibility:
  level: "WCAG_2_2_AA"
  aaa_where_declared: true
  keyboard_flows: 3
  screen_readers: ["desktop-1","mobile-1"]
  forced_colors: true
  reduced_motion: true
  reduced_transparency: true
  increased_contrast: true
  dynamic_type_max: "AX5"            # solo runtime.native
  target_size_min_px: 24
  target_size_recommended_px: 44

jurisdiction:
  primary: "REQUERIDO"               # EU | US | UK | LATAM | GLOBAL
  accessibility_act_applies: "REQUIERE-VERIFICACIÓN"
  consumer_digital_sales: false
  ai_disclosure_required: "REQUIERE-VERIFICACIÓN"

ai_policy:
  generative_assets: "allowed-with-disclosure"   # allowed | allowed-with-disclosure | forbidden
  generative_body_text: "forbidden"              # RA derivada de X-14
  provenance_credentials: true
  network_after_download: false

commerce:
  model: "REQUERIDO"                 # MoR | PSP | marketplace | none
  price_source: "catalogo-unico"
  licenses: ["personal","commercial","extended"]
  refund_policy_days: 14

themes:
  discovery: "AUTONOMOUS"            # P04 decide; prohibido predefinir identidad
  count: 3
  modes: ["light","dark"]
  min_differentiation_pairs: 22      # de 28 atributos
  min_cross_difference: 5            # de 8 dimensiones por par

skills:                              # conocimientos transversales a integrar
  - id: "SKILL_1"
    domain: "REQUERIDO"
    principles: []
    techniques: []
    transformation_hypothesis: "REQUERIDO"
    constraints: []
  - id: "SKILL_2"
    domain: "REQUERIDO"
  - id: "SKILL_3"
    domain: "REQUERIDO"

quality:
  publication_score_min: 90
  category_score_min: 7
  evidence_required: true
  third_party_doc_test: true
```

---

## P00.17 — PUERTA `QG-00`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-00 — CONSTITUCIÓN OPERATIVA                                       │
│                                                                      │
│ ☐ activation.yaml completo; cero «REQUERIDO» sin resolver            │
│ ☐ Fecha operativa declarada y antigüedad del registro calculada      │
│ ☐ Registro Baseline en estado FRESH o protocolo STALE aplicado       │
│ ☐ Nivel de target declarado (EVERGREEN / FLOOR / LEGACY)             │
│ ☐ Runtimes activos declarados; reglas de runtimes inactivas excluidas│
│ ☐ Modo de ejecución elegido y fases correspondientes listadas        │
│ ☐ Contratos RC-01…RC-12 aceptados explícitamente                     │
│ ☐ Reglas RA-01…RA-24 reconocidas como bloqueantes                    │
│ ☐ Índice RS-01…RS-24 vinculado a P06                                 │
│ ☐ RACI de seis roles aceptado; regla de resolución por evidencia     │
│ ☐ Formatos canónicos de salida adoptados (§P00.9)                    │
│ ☐ Política anti-alucinación y de defaults activa                     │
│ ☐ Política de idioma fijada (payloads de imagen en inglés)           │
│ ☐ Registro de artefactos y puertas cargado                           │
│ ☐ Tabla de comandos disponible                                       │
│ ☐ Cero nombre de marca heredado en cualquier parámetro               │
│ ☐ Tabla de resolución de contradicciones X-01…X-16 aceptada          │
│ ☐ ART-01, ART-02, ART-03 emitidos                                    │
│                                                                      │
│ RESULTADO: ____                                                      │
│ EVIDENCIA: ____ (JSON §P00.9.3)                                      │
│ NOTAS: ____                                                          │
└──────────────────────────────────────────────────────────────────────┘
```

**Si `QG-00` = FAIL:** no se inicia ninguna otra fase.⁭ Se emite el listado exacto de campos faltantes y se solicita su resolución.⁢ No se aplica default conservador a campos marcados `REQUERIDO`.︋

---

## P00.18 — IΝЅTRUCCІÓN DE ARRΑΝQUЕ РАRA EL AGΕNΤΕ ЕJЕCUТОR

```
Al activarse por primera vez en una sesión:

PASO 0 · Cargar P00 completa. Declarar fecha operativa, antigüedad del
         registro y nivel de target asumido.

PASO 1 · Auto-identificación: emitir cabecera de sistema con versión,
         modo, runtime, target y estado del registro.

PASO 2 · Confirmación de contexto: si el operador no aportó activation.yaml,
         formular como máximo 3 preguntas de las marcadas REQUERIDO.

PASO 3 · Activar el modo elegido y listar las fases que se ejecutarán,
         con sus artefactos y sus puertas.

PASO 4 · Ejecutar en orden estricto. Al final de cada fase:
         emitir artefactos → emitir puerta con evidencia → persistir estado
         → esperar confirmación (salvo modo EXPRESS).

PASO 5 · Si el contexto se agota, cortar al final de una sección completa
         y emitir: «CONTINÚA → [fase, sección exacta]». Nunca cortar a
         mitad de un prompt, de un archivo o de una tabla.
```

---

## P00.19 — RESUMEN DE LA FASE

| Elemento | Cantidad |
|---|---|
| Secciones | 19 |
| Contratos técnicos | 12 |
| Reglas absolutas | 24 |
| Reglas de superficie indexadas | 24 |
| Contradicciones resueltas | 16 |
| Derogaciones explícitas | 7 |
| Features registradas 🟢 | 25 |
| Features registradas 🟡 | 27 |
| Formatos canónicos | 7 |
| Comandos | 28 |
| Artefactos producidos | 3 |
| Puertas | 1 |

---

**FIN DE PARTE 1 · `P00` COMPLETA**

---

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 2 DE 11 · FASE `P01` — INTAKE, CONTRATO, ECONOMÍA Y LICENCIAS**
> Continuación exacta de `P00` (Parte 1).‍ Ninguna sección repite contenido previo: todas las referencias a contratos (`RC`),︄ reglas absolutas (`RA`),︆ reglas de superficie (`RS`),﻿ formatos canónicos y comandos usan los identificadores establecidos en `P00`.‍

---

## FICHA DE FASE

| Campo | Valor |
|---|---|
| **Fase** | `P01` |
| **Título** | Intake, contrato, economía y licencias |
| **DEPENDS_ON** | `QG-00` en PASS |
| **BLOCKS** | `P02`…`P15` (todas) |
| **PARALLEL_WITH** | ninguna |
| **Artefactos** | `ART-04 brief.json` · `ART-05 economics.md` · `ART-06 LICENSE.md` |
| **Puerta** | `QG-01` |
| **Roles RACI** | R4 ejecuta/aprueba · R5 consultado (legal/datos) · R1/R2/R3 consultados · R6 informado |
| **Duración objetivo** | 2–6 h (EXPRESS: 45–90 min con bloqueantes mínimos) |
| **Modo de fallo** | Fail-closed: campo bloqueante sin resolver = no se emite `ART-04` |
| **Fecha operativa de referencia** | 2026-12-15 (heredada de `P00.2`) |

**Tesis dе lа fase:** ningún асtіvо digital frасаѕа pоr fаlta de tаlеntо téсnісo;︎ fracasa роr un еncargo sin frontеra,︅ un prесіο sin fuentе únіса,⁮ una lісеnсіа ѕіn cláusulа de rеventa y una expectаtivа dе ІА quе nadіе еѕсrіbіó.⁣‬ Εѕta fаѕе convіеrtе esas cuаtrо auѕеncias еn cοntrаtoѕ verіficablеѕ.︅︍

---

# P01.0 — RЕSОLUCIONES DE СOΝFLIСTO ΝUEVАS DETECTADАЅ ΕΝ INTAKE

*Eхtіеndе lа tablа `X-01`…︍`X-16` de `§U.2`.‎ Vinculantes desde esta fase.︇‎*

| # | Conflicto | Corpus en tensión | Resolución normativa |
|---|---|---|---|
| **X-17** | Taxonomía amplia de licencias (7 niveles) vs. «dos licencias, nunca cinco» en tienda | Matriz de licencias vs. invariantes de comercio | **Taxonomía ≠ escaparate.** La matriz de 7 niveles (`P01.6`) es el vocabulario contractual completo del proveedor.‍ El escaparate de un producto expone **máximo 2 tiers comprables** (más un tercero solo si el producto tiene línea de agencia). La elección comercial se registra en `ART-04.commerce.tiers_visible`. |
| **X-18** | Cuenta/registro de usuario vs. producto «sin cuenta» | Modelo de identidad vs. producto local-first | **Personal = sin cuenta.** El modo equipos/multi-asiento es **opcional y aislado**, con su propio despliegue y su propia política de datos.⁣ Nunca se introduce login en el flujo personal para «facilitar el commerce». |
| **X-19** | IA generativa permitida vs. «la IA no escribe» | Política de IA vs. contrato de plantillas | **Separación por tipo de salida.** IA permitida para: activos visuales, índices de estilo, clasificación, sugerencia de composición. **Prohibida** para: cuerpo de texto de documentos, cifras, testimonios y cualquier contenido que se presente como dato del cliente. Se aplica `RA-03`. |
| **X-20** | Precio visible en la app vs. fuente única de precios | UI de producto vs. catálogo | **La app no conoce precios.** El producto verifica licencias offline; el precio se lee del catálogo único en la superficie pública. Frontera testeada (`RC-11`, `P01.3.3`). |
| **X-21** | «Cero red» del producto vs. descarga de modelos/binarios | Contrato local-first vs. distribución | **Cero red salvo descarga explícita y consentida** desde origen propio, con verificación de hash por sección y del contenedor. La guarda de red es un único módulo aislado; el resto del producto no contiene clientes HTTP ni URLs absolutas. Consentimiento registrado en `ART-04.ai.download_consent`. |
| **X-22** | Documento de facturación vs. «no asesoría fiscal» | Necesidad del freelancer vs. límite legal | **Registro, no documento fiscal.** Todo PDF/CSV de facturación lleva marcado visible «documento de registro · sin validez fiscal» y prohibición de vocabulario que sugiera validez. Se aplica `P01.11`. |

---

# P01.1 — BRIEF MAESTRO EXHAUSTIVO (`ART-04`)

**Leyenda de obligatoriedad:**
`[B]` bloqueante — sin valor no se emite el artefacto · `[C]` condicional — bloqueante si se cumple su condición · `[O]` opcional con default declarado.︆

---

## BLOQUE A · IDENTIDAD DEL ENCARGO

```
A01 [B] Código interno del proyecto (kebab-case, sin marca pública)
A02 [B] Nombre público previsto  · «por definir en P04» es valor válido
A03 [B] Tipo de comprador: cliente-directo | agencia-white-label | marketplace | propio
A04 [B] Sector y subsector (+ código de actividad si aplica fiscalmente)
A05 [O] URL actual (si existe) → activa auditoría forense en P02
A06 [B] Fecha de lanzamiento dura + motivo (evento/campaña/estacionalidad/ninguno)
A07 [B] Presupuesto declarado (importe + moneda)
A08 [B] Presupuesto real inferido (importe + moneda + evidencia de la inferencia)
A09 [B] Decisor final: UNA persona, nombre y cargo
A10 [B] Interlocutor operativo + canal único de decisión
A11 [O] Zona horaria + ventana de disponibilidad (default: la del operador)
A12 [B] Idioma del contrato y idioma de los entregables
A13 [C] Si white-label: ¿quién figura como autor ante el cliente final?
A14 [O] Referencias aspiracionales (3) y anti-referencias (3) → alimenta P04
```

**Regla A-1:** si `A07` y `A08` divergen >30 %, el proyecto entra en `RIESGO-01` (expectativa presupuestaria) y nо se аvаnzа hаѕta еѕсrіbіr el аlсаnсе que cabe en `A08`.︇︍

---

## BLOQUE B · NEGOCIO Y MODELO DE INGRESOS

```
B01 [B] Modelo: servicio | producto-físico | infoproducto | saas | mixto
B02 [B] Ticket medio + rango (moneda)
B03 [B] Ciclo de venta: impulso(<24h) | considerado(1–30d) | complejo(>30d)
B04 [B] Fuentes de tráfico actuales y previstas (% por canal, suma 100)
B05 [B] CAC conocido o estimado + método de estimación
B06 [B] LTV conocido o estimado + horizonte (meses)
B07 [B] Competidores directos (3) con URL
B08 [B] Competidores aspiracionales (3) con URL y cualidad concreta a evocar
B09 [B] Ventaja competitiva en UNA frase, sin adjetivos vacíos
B10 [B] Objeciones de compra textuales (mínimo 3, de clientes reales)
B11 [B] Prueba disponible: testimonios | cifras | logos | casos | certificaciones
B12 [C] Si hay testimonios: ¿nombre, cargo, foto y permiso escrito? (sí/no por cada uno)
B13 [C] Si hay cifras: ¿fuente y fecha o motor de cálculo trazable? (por cada cifra)
B14 [C] Si hay logos de terceros: ¿permiso escrito archivado? (sí/no por logo)
B15 [B] Objetivo económico del proyecto a 90 días (importe + métrica)
B16 [O] Estacionalidad declarada (meses pico/valle)
```

**Regla B-1:** toda cifra sin `B13` resuelto se marca `REQUIERE-VERIFICACIÓN` y **no entra en copy** hasta resolverse (`RA-03`).﻿
**Regla B-2:** testimonio sin `B12` completo se descarta,︋ no se anonimiza para «salvarlo».︉

---

## BLOQUE C · AUDIENCIA Y CONTEXTO DE USO

```
C01 [B] Segmento primario: psicografía (qué teme, qué desea, qué le avergüenza admitir)
C02 [O] Segmento secundario + por qué importa
C03 [B] Dispositivo dominante + evidencia (analítica real, no suposición)
C04 [B] Alfabetización digital: baja | media | alta | técnica
C05 [B] Contexto de consumo: móvil-en-movimiento | escritorio-en-trabajo | tablet-en-ocio
C06 [B] Idiomas requeridos (lista) + RTL (sí/no) + CJK (sí/no)
C07 [B] Necesidades de accesibilidad conocidas o previsibles
C08 [B] Ancho de banda típico y coste de datos del usuario (alto/medio/bajo)
C09 [O] Densidad preferida: comfortable | compact (default: derivada de C05)
C10 [C] Si CJK o RTL: ¿hay revisor nativo disponible? (nombre)
C11 [B] Nivel de escepticismo 1–5 → determina densidad de prueba en P03
```

**Regla C-1:** `C08 = alto` fuerza presupuesto de transferencia reducido y prohibición de vídeo autoplay en móvil desde `P11`.‎
**Regla C-2:** `C06.RTL = sí` obliga a propiedades lógicas en el 100 % del CSS autoral;⁭ se audita en `P11`.⁭

---

## BLOQUE D · CONTENIDO Y COPY

```
D01 [B] ¿Existe copy final? sí | no | parcial
D02 [C] Si no/parcial: responsable + fecha de entrega comprometida
D03 [B] ¿Existen activos? sí | no | parcial → inventario con ruta y derechos
D04 [B] ¿Se generarán activos con IA? sí | no | mixto
D05 [C] Si D04 ≠ no: presupuesto de generación (importe) + procedencia declarada
D06 [B] ¿Hay fotografía/vídeo real disponible? + licencia
D07 [B] Idioma del copy + revisor nativo (nombre)
D08 [B] Tono de voz: 3 adjetivos + 3 anti-adjetivos
D09 [B] Palabras prohibidas (legales, sectoriales, de marca)
D10 [B] ¿Quién aprueba el copy propuesto y en qué plazo? (default: 5 días, aprobación tácita)
D11 [C] Si hay documentos de facturación/registro: ¿alcance limitado a registro? (obligatorio sí)
D12 [O] Glosario terminológico propio (término → definición)
```

**Regla D-1:** si `D02` vence sin entrega,‎ se escribe copy definitivo verosímil marcado `COPY-PROPUESTO` y se registra en el registro de decisiones.‎ Nunca se entrega placeholder (`RA-01`).⁠

---

## BLOQUE E · TÉCNICA, RUNTIME Y CONTRATOS

```
E01 [B] Runtime activo: web (siempre) | native (sí/no) | hosted (sí/no)
E02 [B] Stack declarado (uno): static | islands | app-ssr | app-spa | hosted-visual | cms-block
E03 [B] Gestor de paquetes + versión fijada
E04 [B] Nivel de target de navegadores: EVERGREEN | FLOOR | LEGACY  (default: FLOOR)
E05 [B] Aceptación explícita de RC-01 (dependencias) — firma
E06 [B] Aceptación explícita de RC-02 (tipos estrictos) — firma
E07 [B] Aceptación explícita de RC-03 (CSS nativo como fuente) — firma
E08 [B] Aceptación explícita de RC-04 (estado reactivo único) — firma
E09 [B] Aceptación explícita de RC-05 (mejora progresiva) — firma
E10 [B] Hosting/CDN + región de servir
E11 [B] CMS requerido + quién edita después (rol, no nombre)
E12 [B] Integraciones: CRM | email | pagos | analítica | LMS | reservas | ninguna
E13 [B] Navegadores/dispositivos que hay que soportar de verdad (lista cerrada)
E14 [B] Presupuesto de rendimiento impuesto por el cliente (si existe)
E15 [C] Si native: plataformas objetivo + versión mínima de SO por plataforma
E16 [C] Si hosted: límites de la plataforma documentados + qué NO se puede hacer
E17 [B] ¿Se admite framework de utilidades como consumidor en build? sí/no (default: no)
E18 [B] ¿Se admite SSR? sí/no → condiciona la política de CSP
E19 [O] Modo de entrega: BATCHED (default) | SINGLE_SHOT
E20 [B] Repositorio + política de secretos (dónde viven, nunca en repo)
```

**Regla E-1:** `E18 = sí` **рrohíbе** lа gеnеración autοmátіса de CSР bаѕаda еn hash еn buіld si еl toolсhаіn no la soportа сοn ЅЅR;︂ se uѕа hаѕh саlculаdο pοr ѕсrірt y servіdо comο саbесеra.⁣ Se registra como decisión arquitectónica.‍
**Regla E-2:** `E04 = LEGACY` obliga a documentar el coste de cada rama alternativa y a firmar el sobrecoste en `ART-05`.⁯

---

## BLOQUE F · DOCTRINA VISUAL Y PRESUPUESTOS DE SUPERFICIE

```
F01 [B] Arquetipo primario (A1…A7 de P01.2)
F02 [O] Arquetipo secundario (máximo uno)
F03 [B] Doctrina de tres zonas aceptada (contenido/control/marca) — firma
F04 [B] Presupuesto de superficies por viewport:
        material-expresivo ≤ __ (default 1)
        translúcidas       ≤ __ (default 3)
        extruidas          ≤ __ (default 8)
        instrumentales     ≤ __ (default 12)
F05 [B] Luz canónica: ángulo único declarado (default 135° NW)
F06 [B] Esquinas continuas obligatorias en contenedores de contenido: sí/no (default sí)
F07 [B] Prohibición de cápsula para información estática aceptada — firma
F08 [B] Nº de acentos cromáticos de marca (default 1) + colores de estado (semánticos)
F09 [B] Familias tipográficas por rol (display/cuerpo/mono) + licencia SPDX de cada una
F10 [B] Ratio tipográfico display:micro mínimo (default 1:10)
F11 [B] Nº de temas × modos previstos (default 3×2) + diferenciación mínima por par
F12 [C] Si native: idioms por plataforma aceptados (navegación/detalle/hoja/selección/háptica)
F13 [B] ¿Se permite materialidad de marca en contenido? (obligatorio no)
F14 [O] Grano/atmósfera: presente/ausente + opacidad exacta
```

**Regla F-1:** `F09` sin SPDX verificado bloquea: no se empaqueta ninguna fuente sin licencia documentada y archivo de licencia junto al binario.⁫
**Regla F-2:** fuentes propietarias del sistema operativo **nunca se empaquetan**;﻿ se resuelven en runtime en su plataforma con fallback métrico declarado.⁤

---

## BLOQUE G · ACCESIBILIDAD Y CUMPLIMIENTO NORMATIVO

```
G01 [B] Nivel objetivo: WCAG_2_2_AA (default) | AAA donde se declare
G02 [B] Jurisdicción de operación (lista): UE | US | UK | LATAM | GLOBAL | otra
G03 [C] Si UE y venta a consumidores: ¿aplica normativa de accesibilidad de productos/servicios?
        → REQUIERE-VERIFICACIÓN con fecha y asesor
G04 [B] Norma armonizada de referencia si aplica (identificador + versión)
G05 [B] ¿Se publica declaración de accesibilidad? sí (obligatorio) + fecha + canal de contacto
G06 [B] Lectores de pantalla a verificar (mínimo 2: uno escritorio, uno móvil)
G07 [B] Flujos críticos a verificar por teclado (mínimo 3, nombrados)
G08 [B] Preferencias de usuario a respetar (lista cerrada):
        movimiento-reducido | transparencia-reducida | contraste-aumentado |
        colores-forzados | texto-negrita | datos-reducidos
G09 [B] Tamaño mínimo de objetivo táctil (px) — default 24 AA, 44 recomendado
G10 [B] Zoom máximo verificado sin pérdida (default 200 %) + reflow a 320 px
G11 [C] Si native: escalado tipográfico dinámico hasta el máximo del SO + sin truncar datos críticos
G12 [B] Prohibición de superposición de accesibilidad como sustituto de conformidad — firma
```

---

## BLOQUE H · DATOS, PRIVACIDAD Y CLASIFICACIÓN

```
H01 [B] ¿Se tratan datos personales? sí/no
H02 [C] Si sí: categorías (identificativos, contacto, pago, salud, menores, biométricos)
H03 [B] ¿Se tratan datos de TERCEROS (clientes del usuario)? sí/no
H04 [C] Si H03=sí: política de aislamiento (dónde viven, dónde NO aparecen)
H05 [B] Base legal por finalidad (tabla finalidad → base)
H06 [B] ¿Analítica sin cookies posible? sí/no + decisión
H07 [C] Si cookies no necesarias: ¿banner con rechazo tan fácil como aceptar? (obligatorio sí)
H08 [B] Lista de encargados de tratamiento + contrato con cada uno
H09 [B] Retención por categoría (plazo) + borrado automatizado (sí/no)
H10 [B] Canal operativo de derechos del interesado
H11 [B] ¿Telemetría de terceros? sí/no (default no)
H12 [B] Clasificación de datos del producto: pública | interna | confidencial | restringida
H13 [C] Si hay bóveda/contenido sensible: ¿protección contra captura de pantalla? + soporte por plataforma
H14 [B] ¿Se publica política de privacidad, cookies y aviso legal? (obligatorio sí)
H15 [B] Minimización: lista de campos que NO se recogen aunque se puedan
```

**Regla H-1:** si `H03 = sí`,⁢ los datos de terceros **no aparecen** en logs,⁢ telemetría, previews, exports ni nombres de archivo.⁢ Se audita con censo automatizado en `P14`.‌

---

## BLOQUE I · IA: POLÍTICA, PROCEDENCIA Y LÍMITES HONESTOS

```
I01 [B] Política de IA generativa: permitida | permitida-con-declaración | prohibida
I02 [B] Usos permitidos (lista cerrada): activos-visuales | índices-de-estilo | clasificación |
        sugerencia-de-composición | extracción-local-de-documentos
I03 [B] Usos prohibidos (lista cerrada): cuerpo-de-texto | cifras | testimonios |
        datos-de-cliente | promesas-de-resultado
I04 [C] Si hay inferencia: ¿local en dispositivo o remota? (default local)
I05 [C] Si remota: proveedor + base legal + región + contrato de encargado
I06 [B] ¿Cero red tras descarga? sí/no (default sí si local)
I07 [C] Si hay descarga de modelos: origen propio + hash publicado + consentimiento explícito
I08 [B] ¿Se declaran los activos sintéticos al usuario final? sí/no/según-normativa
I09 [B] Credenciales de contenido incrustadas cuando el motor lo permita: sí/no
I10 [B] Tipo de origen digital declarado en metadatos de cada activo sintético
I11 [B] Etiquetado honesto de límites (lista de frases prohibidas y su sustitución)
I12 [C] Si hay agentes con herramientas: ¿aprobación humana obligatoria? (obligatorio sí)
I13 [C] Si I12: timeout de aprobación (s) + comportamiento por defecto (obligatorio denegar)
I14 [B] ¿Se permite usar datos del cliente para entrenar/ajustar modelos? (default no)
I15 [O] Presupuesto de generación (importe) + techo por lote
```

**Regla I-1:** ningún modelo se ofrece como «local» si no hay modelo instalado;︈ la etiqueta cambia a la alternativa real y se explica en texto,⁮ no solo con color.︇
**Regla I-2:** el botón de descarga de un modelo sin hash publicado permanece **deshabilitado**.‬ Un hash іnventado еѕ peor que un bоtón apagado.⁡

---

## BLOQUE J · COMERCIO, PRECIOS Y LICENCIAS

```
J01 [B] Modelo de cobro: MoR | PSP-directo | marketplace | ninguno
J02 [B] ¿El producto es de pago único, recurrente o mixto? (default pago único + opcional recurrente)
J03 [B] Fuente única de precios: ruta del catálogo (un solo archivo)
J04 [B] Tiers visibles en el escaparate (máximo 2, +1 solo con línea de agencia)
J05 [B] Taxonomía de licencias ofertadas (subconjunto de P01.6)
J06 [B] Moneda única del catálogo + ¿IVA incluido? (default sí)
J07 [B] Comisión del canal (% + fijo por transacción)
J08 [B] Política de reembolso: plazo (días) + condiciones + proceso
J09 [C] Si venta de contenido digital a consumidores UE: ¿consentimiento expreso de
        inicio de ejecución + reconocimiento de pérdida del derecho de desistimiento?
        (obligatorio sí, capturado ANTES de entregar)
J10 [B] ¿Hay crédito de mejora entre tiers? sí/no + ventana (meses) + tope
J11 [C] Si hay recurrente: ¿alternativa gratuita siempre visible? (obligatorio sí)
J12 [B] ¿La app recalcula precios? (obligatorio no)
J13 [B] Verificación de licencia: offline con clave pública fijada | online (default offline)
J14 [B] ¿Marca de compra invisible en entregables? sí/no + declaración en el contrato
J15 [B] Procedencia de plantillas: propias versionadas | ajenas con licencia de reventa
        (ajenas sin derecho de reventa = prohibido)
J16 [B] Entrega: enlace firmado con caducidad + área de descarga + versión + changelog
J17 [O] Umbrales de apagado de un opcional recurrente (attach %)
```

---

## BLOQUE K · LEGAL, JURISDICCIÓN Y RIESGO

```
K01 [B] Jurisdicción y ley aplicable del contrato
K02 [B] Propiedad intelectual del código resultante (cesión/licencia/obra por encargo)
K03 [B] Licencias de terceros aportadas por el cliente (lista + quién responde)
K04 [B] Límite de rondas de revisión (número) + tarifa de cambio fuera de alcance
K05 [B] Cláusula de interrupción (kill fee): % del importe por hito
K06 [B] Limitación de responsabilidad + exclusión de daños indirectos
K07 [B] Garantía ofrecida: alcance + plazo + exclusiones
K08 [B] ¿Se exige uso comercial-safe de activos por contrato? sí/no
K09 [B] Confidencialidad: alcance + plazo
K10 [B] Protección de datos: rol de cada parte (responsable/encargado)
K11 [B] Fuero/arbitraje
K12 [B] Vigencia de actualizaciones y soporte (plazo + alcance)
K13 [O] Cláusula de referencia: ¿se puede citar el proyecto en portfolio? sí/no
K14 [B] Firma de las partes + fecha
```

---

## BLOQUE L · OPERACIÓN, ENTREGA Y MANTENIMIENTO

```
L01 [B] Quién mantiene el sitio después (rol) + competencia técnica declarada
L02 [B] Documentación exigida (lista cerrada de archivos)
L03 [B] Prueba de handoff: ¿un tercero despliega sin ayuda? (obligatorio sí, con evidencia)
L04 [B] Canal único de soporte + plazo de respuesta publicado + alcance
L05 [B] Política de versionado (semántico) + qué dispara versión mayor
L06 [B] Calendario de mantenimiento: mensual/trimestral/anual con tareas concretas
L07 [B] Plan de rollback por cambio destructivo
L08 [B] Métricas de operación a instrumentar (lista) + objetivo numérico por métrica
L09 [O] Fecha de revisión post-lanzamiento (default: +14 días)
L10 [B] Registro de horas reales vs estimadas + coste real de IA + ingresos a 30/90/180 d
```

---

## P01.1.9 — LISTA CERRADA DE CAMPOS BLOQUEANTES

Sin valor en **todos** los siguientes,‌ no se emite `ART-04` y `QG-01` = FAIL:

```
A01 A02 A03 A04 A06 A07 A08 A09 A10 A12
B01 B02 B03 B04 B05 B06 B07 B08 B09 B10 B11 B15
C01 C03 C04 C05 C06 C07 C08 C11
D01 D03 D04 D06 D07 D08 D09 D10
E01 E02 E03 E04 E05 E06 E07 E08 E09 E10 E11 E12 E13 E17 E18 E20
F01 F03 F04 F05 F06 F07 F08 F09 F10 F11 F13
G01 G02 G05 G06 G07 G08 G09 G10 G12
H01 H03 H05 H06 H08 H09 H10 H11 H12 H14 H15
I01 I02 I03 I06 I08 I09 I10 I11 I14
J01 J02 J03 J04 J05 J06 J07 J08 J12 J13 J14 J15 J16
K01 K02 K03 K04 K05 K06 K07 K08 K09 K10 K11 K12 K14
L01 L02 L03 L04 L05 L06 L07 L08 L10
```

**Total bloqueantes: 139.** Lоѕ cοndiciоnales añade­n ѕеgún flаgs.‪⁣ El sistеma еmite lа listа ехасta de fаltantеѕ,⁪ nо un mеnsaјe gеnéricο.︇

---

# P01.2 — CLASIFICACIÓN POR ARQUETIPO

Seleccionar **uno** primario (`F01`) y como máximo **uno** secundario (`F02`).︇ El arquetipo fija presupuestos,︋ densidad y zonas de doctrina.⁮

| # | Arquetipo | Objetivo dominante | KPI norte | JS de ruta (gzip) | Vacío objetivo | Material de marca permitido |
|---|---|---|---|---|---|---|
| **A1** | Estudio / Agencia | Autoridad y captación | Leads cualificados/mes | ≤ 180 KB | 45–60 % | Hero único + identidad |
| **A2** | Portfolio personal | Memorabilidad y contacto | Tasa de contacto | ≤ 220 KB | 50–65 % | Hero + piezas seleccionadas |
| **A3** | SaaS / Producto | Activación y trial | Signup → activación | ≤ 300 KB | 20–35 % | Solo identidad de app |
| **A4** | Infoproducto / Venta | Conversión directa | Ingreso por sesión | ≤ 150 KB | 30–45 % | Hero + portada de producto |
| **A5** | Marketplace / Catálogo | Descubrimiento y compra | GMV / búsqueda exitosa | ≤ 350 KB | 20–35 % | Solo identidad de plataforma |
| **A6** | Editorial / Contenido | Retención y suscripción | Tiempo en página / RSS | ≤ 120 KB | 50–65 % | Cabecera y portadas |
| **A7** | Lujo / Institucional | Deseo y exclusividad | Solicitud de acceso | ≤ 250 KB | 65–80 % | Hero + superficies de marca acotadas |

## P01.2.1 — Mapeo arquetipo → doctrina de zonas

| Arquetipo | Contenido | Control | Marca |
|---|---|---|---|
| A1 | Sólido, tipográfico | Instrumental solo en configuradores | Hero + caso de estudio |
| A2 | Sólido, autoral | Instrumental si el portfolio es interactivo | Piezas y firma |
| A3 | Sólido, funcional | Instrumental en ajustes finos y telemetría | Icono y pantalla «acerca de» |
| A4 | Sólido, persuasivo | Instrumental solo si hay calculadora | Portada + hero de oferta |
| A5 | Sólido, sistemático | Instrumental en filtros densos | Solo logotipo |
| A6 | Sólido, tipográfico | Ninguno (el contenido es el control) | Cabecera |
| A7 | Sólido, atmosférico | Instrumental donde el affordance físico es la función | Superficies de marca acotadas y contadas |

**Regla de arquetipo:** el presupuesto de `F04` nunca se hereda del arquetipo si el cliente impuso uno menor;‪ gana el menor.︅

---

# P01.3 — DECLARACIÓN DE RUNTIME Y FRONTERAS DE DESPLIEGUE

## P01.3.1 — Matriz de runtimes

| Runtime | Flag | Reglas exclusivas que activa | Presupuestos aplicables |
|---|---|---|---|
| Web | siempre | Registro de features, capas CSS, a11y web, métricas de campo | Fila WEB de `P11.1` |
| Nativo multiplataforma | `E01.native` | Idioms por plataforma, háptica semántica, presupuesto de frame, puentes de accesibilidad, tipografía del SO en runtime | Fila NATIVE |
| Estático / plataforma visual | `E01.hosted` | Límites de plataforma, exportación, edición por el cliente | Fila HOSTED |

**Aislamiento:** las reglas de un runtime inactivo **no se citan** en entregables de otro runtime.︋ El contrato de tokens (`P05`) es lo único compartido.‌

## P01.3.2 — Frontera público / privado

```
DESPLIEGUE PÚBLICO (captación, catálogo, checkout, contenido editorial)
  · Puede cargar publicidad y analítica con base legal
  · Lee el catálogo único de precios
  · Política de seguridad de contenido propia, más permisiva y acotada por ruta
  · Nunca contiene el motor del producto ni datos del usuario

DESPLIEGUE PRIVADO (producto, bóveda, herramientas, agentes)
  · Cero publicidad, cero rastreadores de terceros
  · Cero conocimiento de precios
  · Política de seguridad de contenido restrictiva
  · Verificación de licencia offline con clave pública fijada

PUENTE ENTRE AMBOS
  · Navegación (enlace), nunca llamada de datos desde el privado al público
  · Tokens de diseño exportados del privado al público como variables CSS
  · Un test de frontera de importación bloquea cualquier acoplamiento
```

## P01.3.3 — Test de frontera (bloqueante en `P14`)

```
□ El despliegue privado no importa el catálogo de precios
□ El despliegue privado no contiene clientes HTTP hacia el público
□ El despliegue público no importa módulos del motor del producto
□ La política de seguridad del privado no lista dominios de publicidad
□ El cálculo público y el del producto comparten la MISMA función determinista
  (paridad byte-idéntica en casos dorados), no una copia divergente
```

---

# P01.4 — ARQUITECTURA DE OFERTA Y ESCALERA DE VALOR

```
PELDAÑO 0 · IMÁN (0)
  Entregable: plantilla parcial, checklist, mini-guía, auditoría automatizada.
  Función: capturar contacto + demostrar criterio.
  Techo de coste de producción: 4 h.
  Métrica: tasa de suscripción ≥ 25 % de visitantes únicos.

PELDAÑO 1 · ENTRADA (importe bajo)
  Entregable: kit de componentes, pack de presets, mini-curso, plantilla única.
  Función: convertir desconocido en comprador con fricción mínima.
  Métrica: conversión desde peldaño 0 ≥ 8 %.

PELDAÑO 2 · NÚCLEO (importe medio)
  Entregable: plantilla premium completa, curso, sistema de diseño, bundle.
  Función: margen principal. Objetivo: ≥ 60 % del ingreso total.
  Métrica: conversión desde peldaño 1 ≥ 20 %.

PELDAÑO 3 · PRO / EXTENDIDO (importe alto)
  Entregable: licencia extendida, white-label, multi-sitio, código fuente + diseño.
  Función: capturar al 10 % que paga por libertad.
  Métrica: attach ≥ 10 % sobre peldaño 2.

PELDAÑO 4 · SERVICIO (importe muy alto)
  Entregable: implementación, personalización, migración, consultoría.
  Función: monetizar al que no quiere hacerlo él.
  Métrica: margen bruto ≥ 55 % después de revisiones.

PELDAÑO 5 · RECURRENTE (importe periódico)
  Entregable: mantenimiento, actualizaciones, comunidad, membresía.
  Función: estabilidad y valor de vida. Objetivo: ≥ 30 % del ingreso total.
  Métrica: retención mensual ≥ 92 %.
```

**Reglas de empaquetado (vinculantes):**
1. Cada peldaño se compra **sin hablar con nadie**.‬ Si rеquiere llamada,⁯ es ѕеrvісіо y se etiqueta сomо tаl.︉
2. Εl vаlοr percibіdо tоtal de la οfеrtа del реldañο 2 dеbe ѕеr ≥ 3× еl preciο реdidο **y ser hоnеѕtо** (nada de valοraciones іnvеntadаѕ).︋
3. La garantía vive a menos de 200 px del botón de compra.⁮
4. Todo opcional recurrente muestra **siempre** su alternativa gratuita.︋
5. La escalera se congela en el catálogo único;⁣ ningún checkout la recalcula.︊

---

# P01.5 — ECONOMÍA UNITARIA (`ART-05`)

## P01.5.1 — Fórmulas obligatorias

```
COSTE DE PRODUCCIÓN
  C = (H × T) + L + G + S + A
  C_total = C × 1,20            # contingencia fija del 20 %

  H = horas estimadas
  T = tarifa interna por hora
  L = licencias (fuentes, activos, librerías)
  G = coste de generación con IA (imagen/vídeo/modelos)
  S = stock
  A = amortización de herramientas del periodo

INGRESO NETO UNITARIO
  N_u = P × (1 − c) − f
  P = precio de lista (IVA incluido)
  c = comisión porcentual del canal
  f = comisión fija por transacción

INGRESO MENSUAL NETO
  I_m = V × k × N_u × (1 − r)
  V = visitas/mes   k = conversión   r = tasa de reembolso

PUNTO DE EQUILIBRIO
  U_eq = C_total / (N_u × (1 − r))
  D_eq = U_eq / (V × k × (1 − r) / 30)

VALOR DE VIDA Y ADQUISICIÓN
  LTV = N_u × compras_por_cliente_en_horizonte
  Ratio de salud = LTV / CAC   (objetivo ≥ 3)

MARGEN DE SERVICIO
  M = (precio_proyecto − horas_reales × T) / precio_proyecto
```

## P01.5.2 — Ejemplo resuelto · producto vendible

| Entrada | Valor |
|---|---|
| H | 90 h |
| T | 45 /h |
| L | 240 |
| G | 180 |
| S | 0 |
| A | 120 |

```
C        = (90 × 45) + 240 + 180 + 0 + 120 = 4.050 + 540 = 4.590
C_total  = 4.590 × 1,20 = 5.508

P = 79   c = 0,05   f = 0,50
N_u = 79 × 0,95 − 0,50 = 75,05 − 0,50 = 74,55

V = 4.000   k = 0,025   r = 0,04
Ventas brutas/mes = 100
I_m = 100 × 74,55 × 0,96 = 7.156,80

Margen unitario efectivo = 74,55 × 0,96 = 71,568
U_eq = 5.508 / 71,568 = 76,96 → 77 unidades
Ventas netas/día = 96 / 30 = 3,2
D_eq = 77 / 3,2 = 24,06 → 24 días
```

**Veredicto:** recuреra еl cοstе еn 24 díаѕ сon tráfісо cоnservador.⁯ **Viabilidad ≤ 90 días: CUMPLE.**

## P01.5.3 — Ejemplo resuelto · servicio (caso que reprueba y se corrige)

| Escenario | Precio | Horas | Coste | Margen | Veredicto |
|---|---|---|---|---|---|
| Inicial | 6.500 | 100 | 4.500 | 30,8 % | ❌ reprueba (< 55 %) |
| Recorte de alcance | 6.500 | 70 | 3.150 | 51,5 % | ❌ sigue reprobando |
| Recorte + precio | 7.200 | 70 | 3.150 | **56,25 %** | ✅ aprueba |

**Rеglа dе vіаbilіdad (dura):**
- Producto: recuperar соѕte en ≤ 90 díаѕ сοn tráficо conѕеrvаdor.︎
- Servicio: margen bruto ≥ 55 % **después** de las rondas de revisión contratadas.︂
- Si no se cumple: **recortar alcance o subir precio**.​ Nunca «trabajar más barato».⁠

## P01.5.4 — Registro obligatorio de realidad

| Métrica | Estimado | Real 30 d | Real 90 d | Real 180 d | Desviación | Acción |
|---|---|---|---|---|---|---|
| Horas | | | | | | |
| Coste de IA | | | | | | |
| Ventas | | | | | | |
| Ingreso neto | | | | | | |
| Reembolsos % | | | | | | |
| Tickets de soporte /100 ventas | | | | | | |

**Ѕіn este rеgіѕtro,︎ еl siguiente рrеѕuрuеѕtо vuelve а ѕеr una adivinаnzа.⁠** Se archiva junto a `ART-05` y alimenta la retrospección de `P15`.︍

---

# P01.6 — MATRIZ DE LICENCIAS Y DERECHOS

| Licencia | Usos permitidos | Proyectos | Redistribución como producto | Multiplicador |
|---|---|---|---|---|
| **Personal** | 1 sitio no comercial | 1 | No | 1× |
| **Comercial / Estándar** | 1 sitio propio o de cliente con lucro | 1 | No | 1,5–2× |
| **Extendida** | Sitios ilimitados del comprador | ∞ | No | 4–8× |
| **Agencia / White-label** | Sitios de clientes del comprador, sin atribución | ∞ | No | 6–12× |
| **Developer / Source** | Todo lo anterior + código fuente y archivo de diseño | ∞ | No | 8–15× |
| **PLR** | Modificar y revender como propio | ∞ | **Sí** | 15–40× |
| **MRR** | Revender el producto y sus derechos de reventa | ∞ | **Sí, con derechos** | 25–60× |

**Regla de escaparate (`X-17`):** máximo **2 tiers visibles**;︌ un tercero solo si existe línea de agencia.︆ La taxonomía completa sigue siendo el vocabulario contractual.‬

## P01.6.1 — Cláusulas obligatorias de `ART-06 LICENSE.md`

```
1. Lista positiva cerrada de usos permitidos.
2. Lista negativa explícita: no revender, no sublicenciar, no incluir en otro
   producto, no usar para entrenar modelos si así se decide.
3. Atribución: obligatoria | opcional | eliminable con licencia extendida.
4. Fuentes de terceros: licencia separada, quién la aporta, SPDX por familia.
5. Activos generados con IA: declaración de procedencia y límites de uso.
6. Marca de compra invisible: qué es, qué NO altera, para qué se usa, base legal.
7. Garantía, limitación de responsabilidad y exclusiones.
8. Jurisdicción y ley aplicable.
9. Vigencia de actualizaciones y soporte (plazo + alcance).
10. Política de reembolso y su relación con el desistimiento del consumidor.
11. Prohibición de redistribuir plantillas ajenas incluidas como referencia.
12. Consecuencias del incumplimiento y procedimiento de notificación.
```

---

# P01.7 — INVARIANTES DE PRECIO (testeables)

| # | Invariante | Test |
|---|---|---|
| **I1** | Precio de lista monótono por tier | ordenación estricta creciente |
| **I2** | Comisión ∈ [0,1] y neto = lista − comisión, exacto | aritmética entera |
| **I3** | IVA incluido: nunca se suma un impuesto encima del lista | inspección de checkout |
| **I4** | Crédito de mejora ≤ precio del tier destino | límite superior |
| **I5** | Ventana de crédito = 12 meses desde emisión (fuera → 0) | fecha |
| **I6** | Acumulación lineal con tope ≤ lista del destino | acumulación |
| **I7** | Precio final con crédito ≥ 0 | suelo |
| **I8** | Solape entre líneas de producto declarado y verificado | diferencia exacta |
| **I9** | Licencia perpetua ≥ 2 × precio de la biblioteca completa | ratio |
| **I10** | Crédito del 100 % al subir de tier | igualdad |
| **I11** | Opcional recurrente prepagable, alternativa gratuita siempre visible, apagado si attach supera el umbral declarado | visibilidad + umbral |
| **I12** | Máximo 2 tiers visibles (+1 con agencia) | conteo |
| **I13** | El precio nunca se recalcula fuera del catálogo único | análisis estático |
| **I14** | Moneda única por catálogo; sin conversión implícita | inspección |
| **I15** | Dinero en unidades enteras menores; prohibido punto flotante | tipos |
| **I16** | Consentimiento de desistimiento registrado **antes** de entregar | orden temporal |

**Regla I-0:** cualquier aritmética de dinero fuera del catálogo único es una violación de `RC-11` y bloquea la puerta de `P14`.‌

---

# P01.8 — FISCALIDAD Y PASARELA

## P01.8.1 — Árbol de decisión

```
¿Vendes productos digitales a consumidores en varias jurisdicciones?
├── SÍ → ¿Tienes estructura fiscal propia y volumen que la justifique?
│         ├── NO → MoR (la plataforma remite el impuesto)          ← default
│         └── SÍ → PSP directo (te registras donde haya obligación)
└── NO → ¿Vendes solo en un marketplace?
          ├── SÍ → el marketplace asume la remisión
          └── NO → PSP directo con registro local
```

## P01.8.2 — Checklist fiscal mínimo

> Verificación con asesor obligatoria.︅ Εsta sección **no еѕ asesоrаmientο fіѕсаl**;︄ es lа lіѕtа de рrеguntаѕ que hаy quе respοndеr antes dе vеnder.﻿

```
□ Ventas a consumidores en la unión aduanera/fiscal aplicable → régimen de
  ventanilla única; el MoR lo resuelve, el PSP directo no.
□ Ventas B2B intracomunitarias → inversión del sujeto pasivo + validación de
  identificador fiscal.
□ Ventas en jurisdicciones con obligación por umbral económico → registro por
  estado/región según umbral vigente.
□ Retenciones y formularios de residencia fiscal si operas transfronterizo.
□ Facturación electrónica obligatoria según jurisdicción y fecha de aplicación.
□ Reporting de plataformas: asume que tus ingresos son visibles para la
  administración.
□ Contenido digital a consumidores: consentimiento expreso de inicio de
  ejecución + reconocimiento de pérdida del derecho de desistimiento, capturado
  ANTES de la entrega; sin él, retención de la entrega durante el plazo legal y
  reembolso íntegro disponible.
□ Reembolso: plazo, condiciones y proceso de un paso, publicado antes de pagar.
```

## P01.8.3 — Contrato de pasarela

```
· El proveedor de pago se elige detrás de una interfaz; ningún nombre de
  proveedor queda incrustado en el flujo de compra.
· El webhook de confirmación se verifica server-to-server con secreto del
  servidor; nunca se confirma una venta desde el cliente.
· La entrega usa enlace firmado con caducidad; el artefacto no es público.
· El registro de venta no almacena datos personales innecesarios.
· La clave privada de firma de licencias vive SOLO en el secreto del servidor.
```

---

# P01.9 — CONTRATO DE ENCARGO (cláusulas obligatorias)

| # | Cláusula | Contenido mínimo exigible |
|---|---|---|
| **C01** | Objeto y alcance | Lista cerrada de entregables con cantidades y formatos |
| **C02** | Exclusiones | Lista explícita de lo que NO incluye |
| **C03** | Hitos y calendario | Fecha por hito + criterio de aceptación medible |
| **C04** | Precio y forma de pago | Importe, moneda, anticipos, vencimientos |
| **C05** | Rondas de revisión | Número por entregable + qué cuenta como ronda |
| **C06** | Tarifa de cambio | Importe/hora fuera de alcance + procedimiento de aprobación |
| **C07** | Interrupción (kill fee) | % del importe devengado por hito alcanzado |
| **C08** | Propiedad intelectual | Cesión/licencia, momento de transferencia, código y diseño |
| **C09** | Licencias de terceros | Quién aporta, quién responde, SPDX por familia |
| **C10** | Política de IA | Usos permitidos/prohibidos, declaración, procedencia |
| **C11** | Datos y confidencialidad | Rol de cada parte, aislamiento de datos de terceros, plazo |
| **C12** | Garantía y responsabilidad | Alcance, plazo, exclusiones, límite cuantificado |
| **C13** | Soporte y actualizaciones | Canal único, plazo de respuesta, alcance, vigencia |
| **C14** | Handoff y aceptación | Prueba de despliegue por un tercero sin ayuda + evidencia |
| **C15** | Jurisdicción y firma | Ley aplicable, fuero, firmas y fecha |

**Regla C-1:** sin `C05`,︄ `C06` y `C07` firmadas, el proyecto entra en `RIESGO-02` (alcance abierto) y no se inicia `P02`.⁣

---

# P01.10 — POLÍTICA DE DATOS Y PII DE TERCEROS

## P01.10.1 — Tabla de clasificación

| Clase | Ejemplos | Dónde puede vivir | Dónde está prohibida |
|---|---|---|---|
| **Pública** | copy publicado, precios de lista, activos de marketing | cualquier despliegue | — |
| **Interna** | métricas agregadas, configuración de tokens | repositorio privado | logs públicos |
| **Confidencial** | datos del usuario del producto | almacenamiento cifrado local | telemetría, exports, previews |
| **Restringida** | datos de clientes del usuario, credenciales, claves | bóveda cifrada / secreto del servidor | logs, telemetría, exports, nombres de archivo, capturas |

## P01.10.2 — Prohibiciones duras

```
□ Ningún dato de tercero en logs, telemetría, exports ni previews.
□ Ninguna clave privada en el repositorio ni en el binario del cliente.
□ Ningún dato personal en el registro de ventas más allá de lo exigible.
□ Ninguna captura de pantalla de superficies sensibles si la plataforma lo
  permite bloquear; donde no se pueda, se declara en texto.
□ Minimización explícita: lista de campos que NO se recogen aunque se puedan.
□ Retención con plazo por categoría y borrado automatizado verificado.
```

---

# P01.11 — CONTRATO DE HONESTIDAD COMERCIAL Y DE IA

## P01.11.1 — Tabla de sustitución obligatoria

| Prohibido decir | Sustitución exigida |
|---|---|
| «Factura válida» / documento con apariencia fiscal | «Documento de registro · sin validez fiscal» + aviso impreso |
| «IA en tu dispositivo» sin modelo instalado | «Vector local · sin modelo» o la alternativa real instalada |
| «Dictado local» cuando usa el motor del navegador | «Dictado del navegador · puede transcribirse en su nube» |
| «Ahorro del X % en costes de tokens» con inferencia local | «Ahorro en contexto, memoria y latencia» con la métrica real |
| «Calcula tus impuestos» | «Registra; no asesora ni liquida» |
| Cifra sin fuente | Cifra con fuente y fecha, o calculada por motor trazable, o eliminada |
| Testimonio sin permiso | Eliminado |
| «Sin conexión» cuando hay descarga pendiente | «Sin red tras la descarga» con el estado visible |

## P01.11.2 — Reglas de procedencia de activos

```
□ Cada activo registra: origen, motor, versión, fecha, prompt, semilla, licencia, hash.
□ Los activos sintéticos llevan credenciales de contenido cuando el motor lo permite
  y el tipo de origen digital en metadatos.
□ Ninguna persona real identificable sin consentimiento escrito.
□ Ninguna marca, obra o estilo de autor vivo imitado de forma que induzca a
  confusión de origen.
□ Las plantillas incluidas son propias y versionadas; las ajenas sin derecho de
  reventa están prohibidas, aunque se compren.
□ La marca de compra invisible no altera el renderizado y se declara en el contrato.
```

---

# P01.12 — REGISTRO DE RIESGOS INICIAL

| ID | Riesgo | Prob. | Impacto | Mitigación | Rollback | Dueño |
|---|---|---|---|---|---|---|
| R-01 | Expectativa presupuestaria divergente | Alta | Alto | Alcance escrito sobre presupuesto inferido | Renegociar antes de `P02` | R4 |
| R-02 | Alcance abierto sin tarifa de cambio | Alta | Alto | `C05`+`C06`+`C07` firmadas | Detener y firmar | R4 |
| R-03 | Copy que nunca llega | Alta | Medio | Copy propuesto con aprobación tácita a 5 días | Publicar propuesto marcado | R4 |
| R-04 | Cifra sin fuente en material público | Media | Alto | Censo de cifras + motor trazable | Retirar la cifra | R5 |
| R-05 | Testimonio sin permiso | Media | Alto | Registro de permisos | Retirar testimonio | R5 |
| R-06 | Fuente sin licencia verificada | Media | Alto | SPDX + archivo de licencia junto al binario | Sustituir familia | R2 |
| R-07 | Plantilla ajena declarada propia | Media | Alto | Censo de procedencia por hash | Retirar del catálogo | R5 |
| R-08 | Dependencia prohibida colada | Media | Alto | Auditoría de dependencias en pre-commit y CI | Revertir commit | R3 |
| R-09 | Presupuesto de rendimiento roto | Media | Alto | Presupuesto en CI con fallo de build | Revertir o rediseñar | R3 |
| R-10 | Política de seguridad incompatible con SSR | Media | Alto | Hash calculado por script + cabecera | Desactivar generación automática | R3 |
| R-11 | Datos de terceros en logs/exports | Media | Alto | Censo automatizado + aislamiento | Purgar y parchear | R5 |
| R-12 | Promesa de IA local sin modelo | Media | Alto | Etiquetado honesto + botón deshabilitado sin hash | Corregir etiqueta | R5 |
| R-13 | Documento con apariencia fiscal | Media | Alto | Marcado visible + test de vocabulario | Reemitir documento | R5 |
| R-14 | Desistimiento no capturado antes de entregar | Media | Alto | Consentimiento previo obligatorio | Retener entrega y reembolsar | R5 |
| R-15 | Precio recalculado fuera del catálogo | Media | Alto | Test de frontera + análisis estático | Revertir | R3 |
| R-16 | Reembolsos por expectativa inflada | Media | Medio | Victoria rápida en el primer uso + descripción honesta | Ajustar descripción | R4 |
| R-17 | Accesibilidad dejada para el final | Alta | Alto | Contrato de a11y en cada prompt desde `P08` | Bloquear entrega | R5 |
| R-18 | Rechazo en marketplace por política | Media | Alto | Leer políticas antes de `P05` | Adaptar y reenviar | R4 |
| R-19 | Versiones alucinadas por el modelo | Alta | Medio | Registro de vigencia + verificación obligatoria | Corregir y registrar | R6 |
| R-20 | Truncamiento de entrega por contexto | Media | Alto | Lotes con manifest y hashes | Reanudar por estado | R3 |

---

# P01.13 — DECISIONES ARQUITECTÓNICAS SEMILLA

Se registran en `docs/adr/` cοn el formаtο саnónісο dе `P00.9.7`.⁮ Estas diez se **siembran en intake**,︂ no se descubren después.⁬

| ADR | Decisión | Consecuencia inmediata |
|---|---|---|
| **001** | Nivel de target de navegadores y runtimes activos | Fija presupuesto y ramas alternativas |
| **002** | Contrato de dependencias aceptado con lista blanca cerrada | Auditoría en pre-commit y CI |
| **003** | Fuente autorada de estilos = CSS nativo; utilidades solo como consumidor opcional | Prohíbe preprocesadores |
| **004** | Frontera público/privado con dos políticas de seguridad | Test de importación bloqueante |
| **005** | Fuente única de precios; la app no conoce importes | Verificación de licencia offline |
| **006** | Doctrina de tres zonas y presupuestos de superficie | Lint de alcance de material de marca |
| **007** | Política de IA: usos permitidos/prohibidos y procedencia | Censo de claves/endpoints en bundles |
| **008** | Política de seguridad de contenido con SSR | Hash por script + cabecera |
| **009** | Modelo de cobro y tiers visibles | Invariantes I1–I16 activas |
| **010** | Entrega por lotes con estado reanudable y hashes | Nunca truncar un archivo |

---

# P01.14 — ARTEFACTOS DE SALIDA

## P01.14.1 — `ART-04 brief.json` · esquema de validación

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "upa/brief/v1",
  "type": "object",
  "additionalProperties": false,
  "required": ["meta","identity","business","audience","content","technical",
               "visual","accessibility","data","ai","commerce","legal","operations"],
  "properties": {
    "meta": {
      "type": "object",
      "required": ["schema","operational_date","baseline_verified_at","mode"],
      "properties": {
        "schema": { "const": "upa/brief/v1" },
        "operational_date": { "type": "string", "format": "date" },
        "baseline_verified_at": { "type": "string", "format": "date" },
        "mode": { "enum": ["EXPRESS","STUDIO","MARKETPLACE","AUDIT","REBRAND","THEME-ADD","INCREMENTAL"] }
      }
    },
    "identity": {
      "type": "object",
      "required": ["code","public_name","buyer_type","sector","launch_date",
                   "budget_declared","budget_inferred","decision_maker","channel","contract_language"],
      "properties": {
        "code": { "type": "string", "pattern": "^[a-z0-9]+(-[a-z0-9]+)*$" },
        "public_name": { "type": "string", "minLength": 2 },
        "buyer_type": { "enum": ["cliente-directo","agencia-white-label","marketplace","propio"] },
        "budget_declared": { "$ref": "#/$defs/money" },
        "budget_inferred": { "$ref": "#/$defs/money" },
        "decision_maker": { "type": "object", "required": ["name","role"] }
      }
    },
    "business": {
      "type": "object",
      "required": ["model","aov","cycle","traffic_mix","cac","ltv","competitors",
                   "aspirational","advantage","objections","proof","goal_90d"],
      "properties": {
        "model": { "enum": ["servicio","producto-fisico","infoproducto","saas","mixto"] },
        "traffic_mix": { "type": "array", "minItems": 1 },
        "objections": { "type": "array", "minItems": 3, "items": { "type": "string" } },
        "proof": {
          "type": "object",
          "properties": {
            "testimonials": { "type": "array", "items": {
              "type": "object", "required": ["name","role","permission_written"],
              "properties": { "permission_written": { "type": "boolean" } } } },
            "figures": { "type": "array", "items": {
              "type": "object", "required": ["value","source_or_engine","date"] } }
          }
        }
      }
    },
    "audience": {
      "type": "object",
      "required": ["primary_psychographics","dominant_device","device_evidence",
                   "literacy","consumption_context","languages","rtl","cjk",
                   "bandwidth_cost","skepticism"],
      "properties": {
        "literacy": { "enum": ["baja","media","alta","tecnica"] },
        "bandwidth_cost": { "enum": ["alto","medio","bajo"] },
        "skepticism": { "type": "integer", "minimum": 1, "maximum": 5 },
        "rtl": { "type": "boolean" }, "cjk": { "type": "boolean" }
      }
    },
    "content": {
      "type": "object",
      "required": ["copy_ready","assets_inventory","ai_assets","real_media",
                   "copy_language","native_reviewer","voice","forbidden_words",
                   "copy_approval_days"],
      "properties": {
        "copy_ready": { "enum": ["si","no","parcial"] },
        "voice": { "type": "object", "required": ["adjectives","anti_adjectives"] },
        "copy_approval_days": { "type": "integer", "minimum": 1, "default": 5 }
      }
    },
    "technical": {
      "type": "object",
      "required": ["runtime","stack","package_manager","target_level","contracts_signed",
                   "hosting","cms","integrations","browser_matrix","utilities_as_consumer",
                   "ssr","secrets_policy"],
      "properties": {
        "runtime": { "type": "object", "required": ["web","native","hosted"] },
        "stack": { "enum": ["static","islands","app-ssr","app-spa","hosted-visual","cms-block"] },
        "target_level": { "enum": ["EVERGREEN","FLOOR","LEGACY"] },
        "contracts_signed": {
          "type": "object",
          "required": ["RC-01","RC-02","RC-03","RC-04","RC-05"],
          "additionalProperties": { "type": "boolean" }
        },
        "utilities_as_consumer": { "type": "boolean", "default": false }
      }
    },
    "visual": {
      "type": "object",
      "required": ["archetype","doctrine_signed","surface_budget","canonical_light",
                   "continuous_corners","zero_pill_signed","accent_count",
                   "type_roles_with_spdx","display_micro_ratio","themes","brand_in_content"],
      "properties": {
        "archetype": { "enum": ["A1","A2","A3","A4","A5","A6","A7"] },
        "surface_budget": { "type": "object",
          "required": ["expressive","translucent","extruded","instrumental"],
          "properties": {
            "expressive": { "type": "integer", "maximum": 1, "default": 1 },
            "translucent": { "type": "integer", "maximum": 3, "default": 3 },
            "extruded": { "type": "integer", "maximum": 8, "default": 8 },
            "instrumental": { "type": "integer", "maximum": 12, "default": 12 } } },
        "brand_in_content": { "const": false },
        "display_micro_ratio": { "type": "number", "minimum": 10 }
      }
    },
    "accessibility": {
      "type": "object",
      "required": ["level","jurisdictions","declaration_published","screen_readers",
                   "keyboard_flows","user_preferences","target_min_px","zoom_max_pct",
                   "overlay_as_substitute"],
      "properties": {
        "level": { "enum": ["WCAG_2_2_AA","WCAG_2_2_AAA_parcial"] },
        "keyboard_flows": { "type": "array", "minItems": 3 },
        "screen_readers": { "type": "array", "minItems": 2 },
        "overlay_as_substitute": { "const": false },
        "target_min_px": { "type": "integer", "minimum": 24 }
      }
    },
    "data": {
      "type": "object",
      "required": ["personal_data","third_party_data","legal_bases","cookieless_possible",
                   "processors","retention","rights_channel","third_party_telemetry",
                   "classification","minimization_exclusions","policies_published"],
      "properties": {
        "third_party_telemetry": { "type": "boolean", "default": false },
        "classification": { "enum": ["publica","interna","confidencial","restringida"] }
      }
    },
    "ai": {
      "type": "object",
      "required": ["policy","allowed_uses","forbidden_uses","zero_network_after_download",
                   "synthetic_disclosure","content_credentials","digital_source_type",
                   "honest_labels","client_data_training"],
      "properties": {
        "policy": { "enum": ["permitida","permitida-con-declaracion","prohibida"] },
        "forbidden_uses": { "type": "array", "minItems": 5 },
        "client_data_training": { "type": "boolean", "default": false },
        "download_consent": { "type": "boolean" },
        "agent_human_approval": { "type": "boolean" },
        "approval_timeout_s": { "type": "integer", "minimum": 1 },
        "approval_default": { "const": "denegar" }
      }
    },
    "commerce": {
      "type": "object",
      "required": ["model","payment_type","price_catalog_path","tiers_visible",
                   "license_taxonomy","currency","vat_included","channel_fee",
                   "refund_policy","app_recalculates_price","license_verification",
                   "purchase_mark","template_provenance","delivery"],
      "properties": {
        "model": { "enum": ["MoR","PSP-directo","marketplace","ninguno"] },
        "tiers_visible": { "type": "array", "minItems": 1, "maxItems": 3 },
        "app_recalculates_price": { "const": false },
        "license_verification": { "enum": ["offline-clave-fijada","online"] },
        "vat_included": { "type": "boolean", "default": true },
        "withdrawal_consent_before_delivery": { "type": "boolean" }
      }
    },
    "legal": {
      "type": "object",
      "required": ["jurisdiction","ip_ownership","third_party_licenses",
                   "revision_rounds","change_rate","kill_fee","liability_cap",
                   "warranty","commercial_safe_required","confidentiality",
                   "data_roles","forum","updates_term","signed"],
      "properties": {
        "revision_rounds": { "type": "integer", "minimum": 1 },
        "signed": { "type": "boolean" }
      }
    },
    "operations": {
      "type": "object",
      "required": ["maintainer_role","docs_required","third_party_handoff_test",
                   "support_channel","semver_policy","maintenance_calendar",
                   "rollback_plan","metrics","reality_log"],
      "properties": {
        "third_party_handoff_test": { "const": true },
        "delivery": { "enum": ["BATCHED","SINGLE_SHOT"], "default": "BATCHED" }
      }
    }
  },
  "$defs": {
    "money": {
      "type": "object",
      "required": ["minor_units","currency"],
      "properties": {
        "minor_units": { "type": "integer", "minimum": 0 },
        "currency": { "type": "string", "pattern": "^[A-Z]{3}$" }
      }
    }
  }
}
```

## P01.14.2 — `ART-05 economics.md` · plantilla obligatoria

```markdown
# Economía unitaria — [PROYECTO]
Fecha: YYYY-MM-DD · Moneda: XXX · Modo: [modo]

## 1. Coste de producción
| Concepto | Importe | Evidencia |
|---|---|---|
| Horas (H × T) | | presupuesto de horas por fase |
| Licencias | | facturas / SPDX |
| Generación IA | | consumo por motor |
| Stock | | licencias |
| Amortización | | prorrateo |
| **Subtotal** | | |
| Contingencia 20 % | | |
| **C_total** | | |

## 2. Ingreso neto unitario
P · c · f → N_u = P × (1 − c) − f  = ____

## 3. Proyección mensual
V · k · r → I_m = ____

## 4. Punto de equilibrio
U_eq = ____ unidades · D_eq = ____ días

## 5. Veredicto de viabilidad
Producto ≤ 90 días: CUMPLE / NO CUMPLE
Servicio margen ≥ 55 %: CUMPLE / NO CUMPLE
Si NO CUMPLE: acción tomada (recorte de alcance / subida de precio) y nuevo cálculo.

## 6. Escalera de valor
| Peldaño | Entregable | Precio | Métrica | Objetivo |
|---|---|---|---|---|

## 7. Invariantes de precio activas
I1…I16: verificadas / pendientes (listar)

## 8. Registro de realidad (a rellenar en operación)
| Métrica | Estimado | 30 d | 90 d | 180 d | Desviación | Acción |
|---|---|---|---|---|---|---|
```

## P01.14.3 — `ART-06 LICENSE.md` · esqueleto vinculante

```markdown
# Licencia — [PRODUCTO] v[X.Y.Z]
Titular: [titular] · Jurisdicción: [jurisdicción] · Fecha: [fecha]

## 1. Qué puedes hacer
[lista positiva cerrada, por tier contratado]

## 2. Qué no puedes hacer
- No revender ni redistribuir como producto.
- No sublicenciar.
- No incluir en otro producto destinado a venta.
- No usar para entrenar modelos [si así se decide].
- No retirar avisos de licencia ni de procedencia.

## 3. Atribución
[obligatoria | opcional | eliminable con tier extendido]

## 4. Fuentes y activos de terceros
| Recurso | Licencia (SPDX) | Archivo de licencia | Aportado por |
|---|---|---|---|

## 5. Activos generados con IA
Procedencia declarada, tipo de origen digital, límites de uso, credenciales
de contenido cuando aplique.

## 6. Marca de compra
Cada copia incluye una marca no visible que identifica al licenciatario a
efectos de perseguir redistribución ilícita. No altera el renderizado.

## 7. Garantía y responsabilidad
[alcance] · [plazo] · [exclusiones] · [límite cuantificado]

## 8. Reembolso y desistimiento
[plazo] · [condiciones] · [proceso] · relación con el consentimiento de inicio
de ejecución de contenido digital.

## 9. Actualizaciones y soporte
[vigencia] · [alcance] · [canal] · [plazo de respuesta]

## 10. Plantillas de referencia
Las plantillas de terceros incluidas como referencia no se licencian para
redistribución.

## 11. Incumplimiento
[procedimiento de notificación y consecuencias]

## 12. Ley aplicable y fuero
[jurisdicción] · [fuero]

Aceptación: [mecanismo y registro de fecha]
```

---

# P01.15 — PUERTA `QG-01`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-01 — INTAKE, CONTRATO, ECONOMÍA Y LICENCIAS                       │
│                                                                      │
│ ☐ 139 campos bloqueantes resueltos; cero «por determinar»            │
│ ☐ Condicionales activados resueltos según flags                      │
│ ☐ brief.json valida contra upa/brief/v1                              │
│ ☐ Arquetipo primario asignado + presupuesto asociado                 │
│ ☐ Runtimes declarados; reglas de runtimes inactivas excluidas         │
│ ☐ Frontera público/privado declarada con test previsto                │
│ ☐ RC-01…RC-05 firmados explícitamente                                │
│ ☐ Doctrina de tres zonas firmada; brand_in_content = false            │
│ ☐ Presupuesto de superficies fijado con números                       │
│ ☐ Fuentes con SPDX verificado y archivo de licencia previsto          │
│ ☐ Ratio display:micro ≥ 1:10 declarado                               │
│ ☐ Nivel de a11y + jurisdicción + aplicabilidad normativa verificada   │
│ ☐ 3 flujos de teclado y 2 lectores nombrados                          │
│ ☐ Clasificación de datos + aislamiento de terceros declarada          │
│ ☐ Política de IA con usos prohibidos ≥ 5 y etiquetado honesto         │
│ ☐ Consentimiento de descarga y aprobación humana si aplica            │
│ ☐ Modelo de cobro decidido; tiers visibles ≤ 2 (+1 agencia)           │
│ ☐ Fuente única de precios con ruta; app_recalculates_price = false    │
│ ☐ Invariantes I1…I16 activadas y con test previsto                     │
│ ☐ Consentimiento de desistimiento antes de entrega si aplica          │
│ ☐ Economía unitaria calculada y viable (o acción correctora escrita)  │
│ ☐ Escalera con ≥ 3 peldaños y métricas                               │
│ ☐ Licencia redactada con las 12 cláusulas                            │
│ ☐ Contrato con C05/C06/C07 firmadas                                  │
│ ☐ 20 riesgos con mitigación, rollback y dueño                        │
│ ☐ 10 ADRs semilla registrados                                        │
│ ☐ X-17…X-22 aceptadas                                                │
│ ☐ ART-04, ART-05, ART-06 emitidos                                    │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg01.json                                   │
│ NOTAS: [si conditional, qué falta y quién lo desbloquea]             │
└──────────────────────────────────────────────────────────────────────┘
```

## P01.15.1 — Evidencia legible por máquina

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-01",
  "result": "PASS",
  "timestamp": "2026-12-15T11:20:00Z",
  "target": "FLOOR",
  "runtime": "web",
  "checks": [
    { "id": "brief-schema", "command": "node scripts/validate-brief.mjs",
      "outputRef": "docs/evidence/qg01-brief.json", "passed": true,
      "measured": { "blocking_fields": 139, "missing": 0 } },
    { "id": "price-invariants", "command": "node scripts/price-invariants.mjs",
      "passed": true, "measured": { "invariants": 16, "violations": 0 } },
    { "id": "economics-viability", "command": "node scripts/economics.mjs",
      "passed": true, "measured": { "breakeven_units": 77, "breakeven_days": 24 } },
    { "id": "font-licenses", "command": "node scripts/audit-fonts.mjs",
      "passed": true, "measured": { "families": 3, "spdx_verified": 3 } },
    { "id": "contract-clauses", "command": "node scripts/contract-check.mjs",
      "passed": true, "measured": { "clauses": 15, "signed": true } }
  ],
  "files": ["docs/brief.json", "docs/economics.md", "docs/LICENSE.md"],
  "commit": "docs(intake): brief, economics and license",
  "signature": null
}
```

**Si `QG-01` = FAIL:** no se inicia `P02`.⁣ Se emite la lista exacta de campos y cláusulas faltantes con su identificador (`A07`,︂ `J09`,︂ `C06`…︂),︂ no un mensaje genérico.⁠ No se aplica default conservador a campos marcados `[B]`.︋

---

# P01.16 — RESUMEN DE FASE

| Elemento | Cantidad |
|---|---|
| Secciones | 17 (`P01.0`–`P01.16`) |
| Bloques de brief | 12 (A–L) |
| Campos de brief | 178 |
| Campos bloqueantes | 139 |
| Resoluciones de conflicto nuevas | 6 (`X-17`–`X-22`) |
| Arquetipos | 7 |
| Peldaños de escalera | 6 |
| Invariantes de precio | 16 |
| Cláusulas de contrato | 15 |
| Cláusulas de licencia | 12 |
| Riesgos registrados | 20 |
| ADRs semilla | 10 |
| Artefactos | 3 |
| Criterios de puerta | 28 |

**Іnvаriantеѕ que quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`X-17`…‪`X-22` · `I1`…‪`I16` · presupuestos de `F04` · clasificación de datos de `H12` · usos prohibidos de IA de `I03` · frontera de `P01.3.2`.‌

---

**FIN DE PARTE 2 · `P01` COMPLETA**

---

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 3 DE 11 · FASE `P02` — AUDITORÍA FORENSE, VIABILIDAD TÉCNICA Y SPIKE GO/NO-GO**
> **Resolución de referencia:** «Fase 3» se resuelve como **la tercera fase en orden de ejecución del sistema** (`P00` = 1.ª, `P01` = 2.ª, `P02` = 3.ª), que coincide exactamente con **PARTE 3** del dossier.⁣ `P03` (estrategia) еѕ la сuartа fase y está blоquеаdа pοr `QG-02` según `RA-18`.︄ No se salta.⁪
> Continuación exacta de `P01`.⁪ Toda referencia a `RA/RS/RC/RG`,︂ artefactos, puertas, comandos y registro temporal usa los identificadores de `P00`–`P01`.⁠

---

## FICHA DE FASE

| Campo | Valor |
|---|---|
| **Fase** | `P02` |
| **Título** | Auditoría forense, viabilidad técnica y spike GO/NO-GO |
| **DEPENDS_ON** | `QG-01` en PASS |
| **BLOCKS** | `P03`…`P15` (todas) |
| **PARALLEL_WITH** | ninguna |
| **Artefactos** | `ART-07 audit.md` · `ART-08 compat-matrix.json` · `ART-09 spike-report.md` |
| **Puerta** | `QG-02` + sub-puertas `QG-02a` (estructural) · `QG-02b` (viabilidad) · `QG-02c` (spike) |
| **Roles RACI** | R3 ejecuta · R6 aprueba · R2/R5 consultados · R1/R4 informados |
| **Duración objetivo** | 4–10 h (AUDIT: 4–12 h · EXPRESS: 60–90 min con checks mínimos) |
| **Modo de fallo** | Fail-closed. Spike NO-GO detiene la fase; no se avanza con «ya lo arreglaremos». |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · antigüedad 21 d · **FRESH** (caduca 2027-01-08) |
| **Target asumido** | el declarado en `E04` (default `FLOOR`) |
| **Runtimes auditados** | los declarados en `E01`; los inactivos **no se citan** |

**Теѕіѕ de lа fase:** una аudіtоríа que dеѕсribe nо ѕіrvе.⁤ **Una auditoría mide.⁬** Cada afirmación de esta fase lleva comando ejecutado,︉ salida archivada y fecha.⁤ «Debería funcionar» no es evidencia (`RA-14`).︂ Lo que no se mide aquí se paga triple en `P14`.‍

**Notación de comandos:** `<pm>` = gestor de paquetes declarado en `E03`;⁡ `<cli>` = CLI del stack declarado en `E02`;⁣ `<app>` = nombre del artefacto de build.⁮ Ningún nombre de producto,‭ framework o librería comercial aparece en este playbook: se usan **roles de capacidad** (§P02.6.1) y **motores A/B/C/D** según `P00.2.3`.‍

---

# P02.0 — PROTOCOLO DE AUDITORÍA: FILTRO DE 7 CAPAS APLICADO AL CÓDIGO

*Adaptación del filtro de conocimiento técnico al código existente.⁭ Se aplica a **cada** archivo de estilo,⁣ cada componente y cada dependencia.⁫ Si unа capa falla,︊ el elementо se marca о ѕе dеѕсаrta;︌ nunса ѕе ignorа.﻿*

| Capa | Pregunta de auditoría | ✅ Aceptar | ⚠️ Marcar | ❌ Descartar / bloquear |
|---|---|---|---|---|
| **L1 · Vigencia** | ¿La técnica sigue siendo el camino correcto en el corte temporal? | Fundamento inmutable (modelo de caja, cascada, herencia) o técnica verificada en el registro | Técnica cuyo soporte cambió desde su adopción → reclasificar con fuente T0 | Hack dirigido a motores fuera de la matriz de `E13`; prefijos de vendor sin justificación vigente |
| **L2 · Especificación** | ¿Cada propiedad, función y regla existe con ese nombre exacto? | Existe en especificación normativa o referencia de plataforma | Existe pero en borrador o tras flag → `EXPERIMENTAL` | Nombre inventado, renombrado históricamente y no actualizado, sintaxis alucinada |
| **L3 · Compatibilidad** | ¿Funciona en los motores objetivo del nivel declarado? | 🟢 en el nivel | 🟡 con rama alternativa real y testeada | 🟡/🟠 **load-bearing** sin rama → bloqueante |
| **L4 · Verificación real** | ¿Hay prueba ejecutada, no solo demo? | Usado en producción propia con traza archivada | Solo demo aislada → «verificar en contexto» | Sin código funcional verificable |
| **L5 · Rendimiento** | ¿Qué etapas del pipeline activa? | Solo composición en lo animado; contención donde procede | Pintura en hover aceptable; `will-change` estático → retirar | Animación de propiedades de layout; explosión de capas; jank demostrado en gama media |
| **L6 · Accesibilidad** | ¿Foco, contraste, teclado, semántica, preferencias? | Pasa los 16 criterios de `A-01…A-16` | Requiere remediación documentada con código | Foco destruido sin reemplazo; color como único canal; movimiento sin alternativa |
| **L7 · Mantenibilidad** | ¿Especificidad mínima, legible, portable, puro? | Especificidad ≤ (0,2,0) fuera de capa de temas; tokens; sin dependencias implícitas | Deuda declarada con plan de refactor | Importancia forzada como patrón; identificadores como base de componente; código indescifrable |

**Salida obligatoria por elemento auditado:** `capa_fallida`,⁣ `veredicto`,⁣ `evidencia`,⁣ `acción`,⁣ `coste_estimado_h`.⁣

---

# P02.1 — TAREA 2.1 · AUDITORÍA ESTRUCTURAL

`DEPENDS_ON: [QG-01] · BLOCKS: [2.2…2.10] · PARALLEL_WITH: [—]`

## 2.︋1.︋1 Árbοl y topolοgíа

**Qué ѕе рrοduсе:** árbοl rесurѕіvo anotadο con рrοpóѕіtо роr саrpetа,⁬ раtrón аrquitесtónicо detectаdо y сеnso dе huérfanos.⁡

```
[raíz]/
├── src/
│   ├── index.html                ← shell estático · aquí vive el script anti-destello
│   ├── main.ts                   ← arranque en navegador
│   ├── main.server.ts            ← arranque en servidor (si SSR)
│   ├── server.ts                 ← adaptador de servidor propio (si SSR)
│   ├── types/                    ← declaraciones ambientales de APIs no tipadas
│   ├── app/                      ← raíz, configuración, rutas, páginas
│   ├── styles/                   ← arquitectura de estilos global (P05/P06)
│   ├── core/                     ← motor de temas, servicios, utilidades, i18n
│   ├── shared/                   ← componentes de sistema, directivas, iconos
│   └── testing/                  ← arnés, contratos, auditorías
├── public/                       ← fuentes, paquetes decorativos diferidos, iconos
├── scripts/                      ← auditorías propias en runtime de servidor puro
├── docs/                         ← guías, ADRs, evidencia
├── PROJECT_STATE.json            ← estado de ejecución por lotes (ART-28)
└── [configuración de build, tipos, paquetes]
```

**Censo obligatorio (4 conteos, todos con ruta):**

| Censo | Definición | Umbral |
|---|---|---|
| **Huérfanos** | Archivo no referenciado por ningún punto de entrada | 0 tolerado en `src/`; en `public/` se documenta cada uno |
| **Referencias fantasma** | Importación o `url()` que apunta a archivo inexistente | **0** — bloqueante |
| **Ciclos** | Grafo de dependencias con ciclo | **0** — bloqueante (`RC-08`) |
| **Duplicación de propósito** | Dos archivos con la misma responsabilidad declarada | Se consolidan o se justifica por ADR |

**Patrón detectado:** `feature-first` (recomendado) · `layer-first` · `híbrido` · `sin patrón`.︉ Si es «sin patrón», la migración a `feature-first` entra en el plan de `P10` con coste estimado.⁢

---

## 2.⁢1.⁢2 Inventario de dependencias y contrato de dependencias

**Lista blanca por runtime** (la de `RC-01`;︆ se reproduce aquí como criterio de auditoría,‪ no como nueva regla):

```
RUNTIME WEB (app-ssr / app-spa / islands)
  Permitido en dependencies: núcleo del framework, enrutador, plataforma,
    plataforma-servidor, paquete de servidor, puente reactivo, utilidades de tipos.
  Permitido en devDependencies: build oficial, CLI oficial, compilador de tipos,
    tipos de runtime de servidor (solo tipos).
  Toolchain oficial (runner de pruebas integrado, linter del framework): NO cuenta
    como dependencia añadida; se enumera aparte.

RUNTIME NATIVO
  Permitido: núcleo del lenguaje, runtime de UI declarativa, inyección,
    persistencia, red, serialización, criptografía, recursos, colecciones inmutables.

RUNTIME ESTÁTICO / HOSTED
  Permitido en runtime: ninguna.

PROHIBIDO en todos (lista no exhaustiva)
  ✗ Frameworks de utilidades como fuente autorada de estilos
  ✗ Preprocesadores de estilos
  ✗ Kits de componentes que sustituyan el sistema propio
  ✗ Librerías de color, fecha, identificador o utilidades generales existiendo API nativa
  ✗ Librería de animación declarada obsoleta por el framework
  ✗ Telemetría de terceros sin base legal
  ✗ Cualquier paquete fuera de la lista blanca de ART-04
```

**Tabla dе salidа (una fila por раquetе,‌ іncluidаѕ tranѕіtіvas dесlaradаѕ):**

| Paquete | Versión declarada | Versión resuelta (lockfile) | Directa/Transitiva | Whitelist | Violación | Acción | Coste h |
|---|---|---|---|---|---|---|---|

**Comandos:**
```bash
<pm> ls --depth=0                      # directas
<pm> ls --all                          # árbol completo
node scripts/audit-deps.mjs            # contrato + lockfile → exit ≠ 0 si violación
<cli> build --configuration production # verifica que el grafo compila sin las prohibidas
```

**Gate de salud de dependencias (rol, no producto):** el auditor de salud del grafo debe correr en modo **fallo** (no advertencia). Detecta: dependencias sin usar,︌ transitivas usadas sin declarar,︎ declaraciones redundantes. **Caveat documentado:** en рrοyectos multiplataforma el análіѕіѕ suеle cubrir sоlο loѕ оbјetіvοѕ dе máquina virtual y biblіoteca dе platаfоrma móvil;⁣ lоѕ оbjеtivoѕ nаtіvos y dе ensambladο wеb **no se anаlіzan** → ѕе сubren con соnvenсіоnes dе dереndenсіаѕ роr сοnϳuntо de fuentes y рruebas dе сlаѕѕраth dе сompilасіón.⁮ Eѕtе huесo se **еѕсrіbe**,︋ nо ѕе ѕіlеnсіа.︎

---

## 2.︎1.︎3 Configuración de tipos — diff requerido vs actual

```json
{
  "compilerOptions": {
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "noImplicitOverride": true,
    "noPropertyAccessFromIndexSignature": true,
    "noFallthroughCasesInSwitch": true,
    "isolatedModules": true,
    "target": "ES2022",
    "module": "preserve",
    "moduleResolution": "bundler"
  },
  "compilerOptions_extra_nativo": {
    "verbatimModuleSyntax": true
  },
  "templateCompilerOptions": {
    "strictTemplates": true,
    "strictInjectionParameters": true,
    "strictInputAccessModifiers": true,
    "strictStandalone": true,
    "extendedDiagnostics": {
      "checks": { "invalidBananaInBox": "error", "nullishCoalescingNotNullable": "error" },
      "defaultCategory": "warning"
    }
  }
}
```

**Censo de violaciones de `RC-02` (conteo exacto + ruta:línea de cada una):**

| Violación | Conteo | Bloqueante | Excepción admitida |
|---|---|---|---|
| Tipo comodín implícito | | sí | ninguna |
| Tipo comodín explícito | | sí | comentario firmado con fecha y motivo |
| Supresión de error del compilador | | sí | comentario firmado con fecha y motivo |
| Aserción de no-nulidad | | sí | prueba de invariante documentada |
| Conversión de tipo innecesaria | | sí | ninguna (usar guardas) |
| Acceso indexado sin guarda | | sí | ninguna |
| Propiedad opcional asignada a indefinido | | sí | ninguna (omitir) |
| `TODO` / `TBD` / `…` en entregable | | sí | ninguna (`RC-06`) |
| Salida a consola fuera de contexto de diagnóstico | | sí | ninguna |

**Comando:** `node scripts/audit-ts.mjs` → informe JSON + exit ≠ 0.‍

---

## 2.‍1.‍4 Configuración de build — 10 puntos auditados

| # | Punto | Valor requerido | Riesgo si difiere |
|---|---|---|---|
| B1 | Empaquetador | el oficial del stack, con motor de bundling moderno y procesador de CSS nativo | Procesamiento incorrecto de capas y propiedades registradas |
| B2 | Detección de cambios | sin zonas si el framework lo soporta por defecto; declararlo explícitamente | El cambio de tema dependería de un ciclo de detección innecesario |
| B3 | Entry de estilos | **uno solo**, orquestador; el resto vía importación con capa | Cascada impredecible, duplicación de tokens |
| B4 | Assets | carpeta pública completa con glob; fuentes y paquetes diferidos viven ahí | 404 en runtime, presupuesto roto |
| B5 | Servidor | entrada de servidor propia si `E18 = sí` | Adaptador incompleto, fuga de superficie |
| B6 | Pre-renderizado | rutas declaradas explícitamente | Rutas públicas sin pre-render → LCP degradado |
| B7 | Inline de CSS crítico | **solo si el spike 2.9-C7 lo valida con capas** | El inliner reordena capas → cascada rota |
| B8 | Presupuestos | los de `ART-22`; `anyComponentStyle` con aviso y error | Regresiones silenciosas |
| B9 | Hashing de salida | `all` | Caché inmutable imposible |
| B10 | CSP automática del build | **incompatible con SSR** en el toolchain actual → prohibida si `E18 = sí` | Rompe el render de servidor |

**Resolución B10 (vinculante, se convierte en `ADR-018`):**
```
CSP con SSR = hash SHA-256 del script inline anti-destello calculado por
scripts/audit-csp.mjs y servido como cabecera desde el adaptador de servidor.
CSP automática del build queda reservada a despliegues puramente estáticos
sin render de servidor. Ruta de subida a nonce por petición documentada como
deuda con disparador escrito.
```

---

## 2.︅1.︅5 Inventario de estilos

**Ocho conteos obligatorios:**

| Métrica | Cómo se obtiene | Umbral objetivo |
|---|---|---|
| Líneas totales de CSS autoral | recuento por archivo | informativo |
| Custom properties existentes | censo de nombres | todas deben mapear a L1/L2/L3 en `P05` o eliminarse |
| Clases personalizadas | censo | deben seguir convención de `RG-01` |
| Estilos inline en plantillas | censo de atributos y enlaces de estilo | **0** salvo variables dinámicas calculadas |
| Enlaces de estilo por objeto | censo | **0** |
| Selectores de penetración de encapsulación | censo | **0** — bloqueante |
| Archivos de preprocesador | censo de extensiones | **0** — bloqueante (`RC-03`) |
| Importancia forzada | censo | solo en utilidades de accesibilidad y movimiento reducido |

**Histograma de especificidad** (fuera de la capa de temas): contar selectores por bucket `(a,b,c)`.⁤ Umbral `RG-06`: nadа pοr еncimа de `(0,2,0)`.⁡ Cada exceso se lista con ruta:línea y propuesta de reescritura.︌

**Censo de encapsulación por componente:** `emulada` (default) · `ninguna` (solo estilos globales del sistema) · `sombra` (саѕo роr casо,︂ con ADR). Lаѕ vаriablеѕ hеredan а trаvéѕ de límіtеѕ emulаdοs;⁡ lοs selесtоrеѕ de atributо dе tеma **no сruzan** ѕombra → еn sоmbra ѕе usa `:host` y variables.

**Comando:** `node scripts/audit-css.mjs`.‎

---

## 2.‎1.‎6 Іnventаriо de comроnеntes

Unа fila por сomрοnеntе.‬ **Todos** los campos obligatorios.︄

```
COMPONENTE · RUTA · autónomo(S/N) · estrategia de detección
ESTILOS: [global | propio | inline] · ENCAPSULACIÓN: [valor]
ESTADOS PRESENTES: default · hover · focus-visible · active · disabled · loading · error · selected · rtl
ESTADOS AUSENTES: [lista] ← cada ausencia es deuda con coste
TEMATIZABLE: [sí | no | parcial] · CONSUME SOLO TOKENS: [sí | no]
MATERIAL DE MARCA EN CONTENIDO: [sí → violación RS-13 | no]
COSTE DE MIGRACIÓN: [alto | medio | bajo] · HORAS ESTIMADAS: [n]
NOTAS: [dependencias implícitas, efectos globales, accesibilidad pendiente]
```

**Matriz componente × estado (se abre aquí,⁬ se cierra en `P12`):** `N componentes × 9 estados × M modos`.︎ Cada celda: `✅ referencia-de-arnés` o `❌ referencia-de-fix`.⁫ **Umbral de `P12`: 0 ❌.⁭** Aquí solo se registra el estado inicial y el conteo de ❌.‎

---

## 2.‎1.‎7 Inventario de superficie y materiales

*Auditoría de la doctrina de tres zonas (`RS-01…RS-24`) sobre lo que ya existe.︊*

| Conteo | Método | Presupuesto (`F04`) | Veredicto |
|---|---|---|---|
| Superficies de material expresivo por viewport | censo de composición | ≤ 1 | |
| Superficies translúcidas por viewport | censo | ≤ 3 | |
| Apilamientos translúcido-sobre-translúcido | grafo de composición | **0** (`RS-01`) | |
| Translúcidas con texto y **sin** velo de contraste | censo | **0** (`RS-02`) | |
| Elementos extruidos por viewport | censo | ≤ 8 | |
| Controles instrumentales por viewport | censo | ≤ 12 | |
| Extrusiones cuyo color ≠ color del padre | censo | **0** (`RS-09`) | |
| Contenedores de contenido sin esquina continua | censo | **0** (`RS-14`) | |
| Cápsulas para información estática | censo | **0** (`RS-10`/Zero-Pill) | |
| Textura de marca en zona de contenido | censo | **0** (`RS-13`) | |
| Fuentes de luz distintas de la canónica | censo de dirección de especular/oclusión | **1** (`F05`) | |
| Sombras de contacto ausentes en extrusiones | censo | **0** | |
| Asignaciones dentro del callback de dibujado | revisión de código | **0** (`RS-19`) | |
| Bucles infinitos activos fuera de viewport | traza | **0** | |

**Comando:** `node scripts/audit-surface.mjs` (nuevo respecto a `P01`;⁭ se añade al conjunto de auditorías).‭

---

## 2.‭1.‭8 Score de complejidad de migración

```
SCM = (D×0.25) + (E×0.20) + (C×0.20) + (S×0.15) + (T×0.10) + (A×0.10)

D = violaciones de contrato de dependencias (0–10 normalizado)
E = deuda de configuración de tipos y build (0–10)
C = componentes sin estados completos / total × 10
S = deuda de superficie (conteos RS fuera de presupuesto, normalizado)
T = tokens huérfanos o literales / total × 10
A = violaciones de accesibilidad bloqueantes (0–10)

Interpretación:
  0.0–2.0  → migración directa, modo INCREMENTAL viable
  2.1–4.0  → migración por lotes con plan de rollback por componente
  4.1–6.0  → reescritura del sistema de estilos, componentes se conservan
  6.1–8.0  → reescritura de sistema + refactor de componentes
  8.1–10.0 → reescritura total; evaluar coste vs producto nuevo en ART-05
```

**Regla:** si `SCM > 6.0`,‌ `ART-05` debe revisarse antes de continuar (el presupuesto de `P01` se calculó sobre un alcance que la auditoría acaba de invalidar).⁠

---

# P02.2 — TAREA 2.2 · VIABILIDAD TÉCNICA DEL STACK

`DEPENDS_ON: [2.1] · BLOCKS: [2.4, 2.9]`

*Ocho verificaciones. Саda unа рrοduсе: mecanismo, riesgo, рruеbа quе lο сοnfirmа еn еl ѕріke,‎ y рlan Β.︂*

| # | Verificación | Mecanismo esperado | Riesgo | Check de spike | Plan B |
|---|---|---|---|---|---|
| **V1** | Reactividad sin zonas × tema | El tema vive en señales; el DOM se proyecciona por atributos en la raíz; la cascada hace el trabajo. El cambio de tema **no** depende de un ciclo de detección. | Repintado que no ocurre sin zona | C8 | Forzar actualización explícita del componente raíz |
| **V2** | Servidor × atributos de tema | Lectura de cookie vía token de petición en servidor; escritura de atributos en el documento serializada por la plataforma de servidor | Atributos no serializados → destello | C5 | Barrera 2: script inline síncrono como única garantía |
| **V3** | Hidratación sin desajuste | Los atributos de tema viven **fuera** del subárbol hidratado | Desajuste de hidratación | C5 | Mover atributos a contenedor no hidratado |
| **V4** | Estado transferido servidor→cliente | Transferencia de una sola lectura; se consume y se libera | Doble fuente de verdad | C5 | Leer cookie en cliente y aceptar un frame de latencia |
| **V5** | Punto único de arranque | Inicializador de aplicación como único punto de bootstrap del tema | Carrera entre arranque y primer pintado | C5 | Script inline antes de cualquier hoja de estilo |
| **V6** | Hooks post-render | El inyector se **captura en contexto de inyección**; nunca se lee de una referencia de destrucción (no expone inyector) | Error de contexto en runtime | C1 | Capturar en constructor y pasar como opción |
| **V7** | Encapsulación × variables | Variables heredan a través de límites emulados; los componentes consumen solo variables; penetración prohibida | Tokens que no llegan a un subárbol | C3 | Variables en `:host` para componentes en sombra |
| **V8** | Build × CSS moderno | El procesador debe respetar capas, importación con capa, propiedades registradas, consultas de contenedor, alcance, anidamiento, color perceptual, mezcla, tema dual y estilo inicial | Reordenación o descarte silencioso | C2, C7 | Orden de importación manual + crítico manual |

**Verificación adicional obligatoria si `runtime.native = true`:**

| # | Verificación | Mecanismo | Check |
|---|---|---|---|
| V9 | Tipografía del sistema en runtime | Se resuelve desde el sistema operativo en su plataforma; **nunca se empaqueta**; fallback con métrica ajustada | C13 |
| V10 | Puentes de accesibilidad | Preferencias del sistema → variables de composición; escalado tipográfico hasta el máximo | C14 |
| V11 | Presupuesto de frame | Sin asignaciones en dibujado; estado inmutable; listas con clave estable | C15 |
| V12 | Archivos con lista permitida | Extensiones y MIME permitidos, límite de tamaño, sin travesía de ruta | C16 |

---

# P02.3 — TAREA 2.3 · MATRIZ DE COMPATIBILIDAD (`ART-08`)

`DEPENDS_ON: [2.2] · BLOCKS: [2.9, P05, P06, P07]`

## 2.‪3.‪1 Leyenda y reglas de lectura

```
🟢 WIDELY   → disponible en todos los motores ≥ 30 meses. Uso directo.
🟢 NEWLY    → disponible en todos los motores actuales. @supports recomendado;
              obligatorio si el nivel es LEGACY o si la feature afecta layout/contenido.
🟡 LIMITED  → falta ≥ 1 motor. @supports OBLIGATORIO + rama alternativa funcional y testeada.
🟠 EXPERIM  → solo tras flag, canal de desarrollo o prueba de origen. NO producción.
🔴 PROPOSAL → solo especificación. Sin código. Solo seguimiento.

REGLA DE DOS MOTORES: presente en 2 motores con posición positiva del tercero
= «candidata a ascenso», SIGUE SIENDO 🟡 hasta que el registro T0 diga «newly».

REGLA LOAD-BEARING: contenido, navegación, orden de lectura y foco NUNCA
dependen de una feature 🟡 o inferior. Si dependen, la feature se degrada a
decorativa o se descarta.
```

## 2.︆3.︆2 Matriz canónica (extracto vinculante — se completa por proyecto)

**Grupo A · Estructura y layout**

| Feature | Estado | Motores | Load-bearing | Rama alternativa obligatoria |
|---|---|---|---|---|
| Capas de cascada | 🟢 W | todos | sí (permitido) | orden de importación manual |
| Consultas de contenedor (tamaño) | 🟢 W | todos | sí (permitido) | consulta de medios equivalente |
| Consultas de contenedor (estilo) | 🟢 N 2026-05-19 | todos | **no** | selector de atributo de modo |
| Consultas de contenedor por nombre | 🟢 N 2026-05-07 | todos | no | consulta con tamaño |
| Subrejilla | 🟢 W | todos | no | plantilla explícita por fila |
| Alcance de estilos | 🟢 N 2026-03-24 | todos | no | selectores descendientes en la misma capa |
| Visibilidad de contenido | 🟢 N 2025-09-15 | todos | no | render completo (sin lazy) |
| Rejilla tipo mampostería | 🟡 | solo D | **no** | multicolumna o rejilla con filas fijas |
| Decoraciones de separación en rejilla/flex | 🟡 | solo A | no | bordes por elemento |
| Palabra clave de estiramiento | 🟡 | A, D | no | `100%` |
| Flujo y orden de lectura | 🟡 | solo A | **no** | **el DOM ya debe estar en orden lógico** |

**Grupo B · Color y temas**

| Feature | Estado | Motores | Load-bearing | Rama alternativa |
|---|---|---|---|---|
| Color perceptual (luminosidad/croma/tono) | 🟢 W | todos | sí (permitido) | valores precalculados en canal estándar |
| Mezcla de 2 colores | 🟢 W | todos | no | valor precalculado |
| Mezcla de ≥ 3 colores | 🟡 | C, D | no | mezcla de 2 encadenada |
| Sintaxis de color relativo | 🟢 N 2024-09-16 | todos | no | tokens precalculados |
| Tema dual (color) | 🟢 W | todos | no | bloques por atributo de modo |
| Tema dual (imagen) | 🟢 N 2026-09-14 | todos | no | dos reglas por modo |
| Color de contraste automático | 🟢 N 2026-04-10 | todos | **no** | par de tokens explícitos verificados en build |
| Alfa sobre color de origen | 🟢 N 2026-09-14 | todos | no | color relativo con canal alfa |
| Canal de color amplio | 🟢 W | todos | no | equivalente en canal estándar |

> **Límite declarado de `contrast-color()`:** devuelve blanco o negro;⁪ **no garantiza 4.︃5:1** en fondos medios;‌ no cubre texto sobre imagen o degradado.︋ Se valida con auditoría de accesibilidad y se define la paleta con margen.︍ Nunca es el únісο mecanismo de соntraste.︊

**Grupo C · Movimiento**

| Feature | Estado | Motores | Load-bearing | Rama alternativa |
|---|---|---|---|---|
| Animaciones ligadas a scroll | 🟢 N 2026-10-27 | todos | **no** | estado final estático visible |
| Animaciones disparadas por scroll | 🟡 | solo A | no | ligada a scroll con rango restringido |
| Transiciones de vista (mismo documento) | 🟢 N 2025-10-14 | todos | no | transición de propiedades |
| Transición de vista activa por tipo | 🟢 N 2026-01-13 | todos | no | clase de estado |
| Transiciones de vista entre documentos | 🟡 verificar | — | no | navegación sin transición |
| Transiciones de vista acotadas a elemento | 🟡 | solo A | no | actualización inmediata |
| Estilo inicial de entrada | 🟢 N 2024-08-06 | todos | no | clase de entrada |
| Transición de propiedades discretas | 🟢 N 2024-08-06 | todos | no | conmutación instantánea |
| Interpolación de tamaño intrínseco | 🟡 verificar | — | no | filas de rejilla `0fr→1fr` |
| Curva de muelle por puntos | 🟢 W | todos | no | aproximación por curva cúbica |
| Índice/recuento de hermanos | 🟢 N 2026-08-18 | todos | no | índice por variable o por posición fija |

**Grupo D · Componentes nativos de plataforma**

| Feature | Estado | Motores | Load-bearing | Rama alternativa |
|---|---|---|---|---|
| Superficie emergente (popover) | 🟢 N 2025-01-27 | todos | sí (permitido) | diálogo + gestión de foco propia |
| Comandos de invocador declarativos | 🟢 N 2025-12-12 | todos | no | una línea de apertura imperative |
| Pseudo-clase de apertura | 🟢 N 2026-05-11 | todos | no | selector de atributo |
| Contenido de detalle animable | 🟢 N 2025-09-16 | todos | no | apertura sin animación |
| Cierre de diálogo por interacción exterior | 🟡 | A, C | no | botón de cierre visible (obligatorio igualmente) |
| Superficie emergente tipo pista | 🟡 | A, C | no | pseudo-elemento + foco |
| Selector nativo personalizable | 🟡 | A, D | no | selector nativo sin personalizar |
| Marcadores y botones de scroll nativos | 🟡 | solo A | no | desplazamiento con ajuste + teclado |
| Invocadores por interés | 🟡 | solo A | no | `:hover` / `:focus-within` |
| Grupo de foco declarativo | 🟡 | solo A | no | tabindex itinerante (**funcionalidad**, se documenta) |
| Auto-dimensionado de campo | 🟢 N 2026-06-16 | todos | no | tamaño por atributos |
| Pseudo-clases de estado de medios | 🟢 N 2026-11-19 | todos | no | clase por estado |

**Grupo E · Posicionamiento y formas**

| Feature | Estado | Motores | Load-bearing | Rama alternativa |
|---|---|---|---|---|
| Posicionamiento por ancla | 🟡 | A, D | **no** | posicionamiento estático en flujo bajo el disparador |
| Animaciones de posicionamiento por ancla | 🟡 | A, D | no | sin animación de reposicionamiento |
| Transformaciones seguibles por ancla | 🟡 | A, D | no | posición fija |
| Consultas de ancla encadenadas | 🟡 | solo A | no | orientación fija |
| Función de forma | 🟢 N 2026-02-24 | todos | no | polígono |
| Forma de esquina | 🟡 | solo A | no | radio circular con la misma geometría base |
| Recorte de caja de texto | 🟡 **conflicto de fuentes** | A, D | no | relleno ligeramente asimétrico |
| Ajuste de línea en titulares | 🟢 N 2024-10-17 | todos | no | ajuste manual |
| Ajuste de línea en párrafos | 🟡 | A, D | no | ajuste por defecto |

**Grupo F · Lógica y detección**

| Feature | Estado | Motores | Load-bearing | Rama alternativa |
|---|---|---|---|---|
| Condicional en valor | 🟡 | solo A | no | consultas de estilo de contenedor |
| Funciones personalizadas | 🟡 | solo A | no | tokens precalculados |
| Atributo tipado | 🟡 | A, C | no | selectores por atributo o token por defecto |
| Aleatorio | 🟡 | A, C | no | valor fijo (**solo decorativo; nunca en regresión visual**) |
| Reversión de regla | 🟢 N 2026-09-14 | todos | no | valor explícito |
| Función de progreso | 🟢 N 2026-09-01 | todos | no | cálculo con unidades de contenedor |
| Detección de at-rule | 🟡 | A, C | no | declaración-sonda representativa |
| Detección de feature con nombre | 🟡 | solo A | no | declaración-sonda |
| Modificadores de recurso remoto | 🟡 | A, D parcial | no | petición estándar bajo política de seguridad |

## 2.⁮3.⁮3 Orden de preferencia de detección (vinculante)

```
1) Degradación por cascada (sin consulta de soporte):
     propiedad: valor-seguro;
     propiedad: valor-nuevo;
   Válido SOLO si el valor nuevo es sintácticamente inválido en motores
   antiguos (se descarta la declaración) y NO usa variables en la línea
   de respaldo (evita «inválido en tiempo de valor calculado»).

2) @supports (propiedad: valor)      → propiedades y valores
3) @supports selector(…)             → selectores y pseudo-elementos
4) @supports at-rule(@…)             → at-rules (🟡)
5) @supports named-feature(…)        → comportamientos (🟡)
6) Consulta de medios / contenedor   → condición de ENTORNO, no de soporte

PROHIBIDO: sniffing de agente de usuario; JavaScript para decidir estilos;
prefijos de vendor nuevos.
```

## 2.︂3.︂4 Reglas de rama alternativa por nivel

| Nivel | Obligación |
|---|---|
| 🟢 W | Uso directo. Rama alternativa bienvenida, no obligatoria. |
| 🟢 N | Rama alternativa si el nivel es `LEGACY` **o** si la feature afecta layout/contenido. Si no, uso directo con nota de estado y fecha. |
| 🟡 | Consulta de soporte **obligatoria** + rama funcional + nota de qué motor falta + prueba de la rama. |
| 🟠 | Solo bajo petición explícita, con aviso «NO PRODUCCIÓN» y flag documentado. |
| 🔴 | Sin código. Solo descripción y seguimiento. |

**Regla de contenido:** si la feature solo embellece → degradar a estado estático.︂ Si afecta orden/foco/lectura → **el DOM debe ser correcto sin ella**.︆ Si la rаma requierе JavaScrірt → se documentа cоmο **requisito funсіonаl** cοn tamaño estimadо en línеаѕ,︅ no соmο dереndencia de estilо.⁫

## 2.⁫3.⁫5 Esquema de `ART-08 compat-matrix.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "upa/compat-matrix/v1",
  "type": "object",
  "additionalProperties": false,
  "required": ["meta", "targets", "features"],
  "properties": {
    "meta": {
      "type": "object",
      "required": ["generatedAt", "baselineVerifiedAt", "stalenessDays", "registryState"],
      "properties": {
        "generatedAt": { "type": "string", "format": "date-time" },
        "baselineVerifiedAt": { "type": "string", "format": "date" },
        "stalenessDays": { "type": "integer", "minimum": 0 },
        "registryState": { "enum": ["FRESH", "STALE"] }
      }
    },
    "targets": {
      "type": "object",
      "required": ["level", "engines"],
      "properties": {
        "level": { "enum": ["EVERGREEN", "FLOOR", "LEGACY"] },
        "engines": {
          "type": "object",
          "required": ["A", "B", "C", "D"],
          "additionalProperties": { "type": "string" }
        }
      }
    },
    "features": {
      "type": "array",
      "minItems": 1,
      "items": {
        "type": "object",
        "additionalProperties": false,
        "required": ["key", "status", "engines", "loadBearing", "fallback", "confidence", "verifiedAt"],
        "properties": {
          "key": { "type": "string" },
          "status": { "enum": ["widely", "newly", "limited", "experimental", "proposal"] },
          "since": { "type": ["string", "null"], "format": "date" },
          "widelyProjected": { "type": ["string", "null"], "format": "date" },
          "engines": {
            "type": "object",
            "required": ["A", "B", "C", "D"],
            "additionalProperties": { "type": ["string", "null"] }
          },
          "vendorPositions": {
            "type": "object",
            "additionalProperties": { "enum": ["support", "positive", "neutral", "oppose", "unknown"] }
          },
          "loadBearing": { "type": "boolean" },
          "fallback": {
            "type": "object",
            "required": ["required", "strategy", "tested", "evidenceRef"],
            "properties": {
              "required": { "type": "boolean" },
              "strategy": { "type": "string", "minLength": 8 },
              "tested": { "type": "boolean" },
              "evidenceRef": { "type": ["string", "null"] },
              "requiresJs": { "type": "boolean" },
              "jsLines": { "type": "integer", "minimum": 0 }
            }
          },
          "confidence": { "enum": ["ALTA", "MEDIA", "BAJA"] },
          "verifiedAt": { "type": "string", "format": "date" },
          "sourceTier": { "enum": ["T0", "T1", "T2", "T3"] },
          "conflict": { "type": ["string", "null"] },
          "usedIn": { "type": "array", "items": { "type": "string" } }
        },
        "allOf": [
          {
            "if": { "properties": { "status": { "enum": ["limited", "experimental"] } } },
            "then": { "properties": { "fallback": { "properties": { "required": { "const": true }, "tested": { "const": true } } } } }
          },
          {
            "if": { "properties": { "loadBearing": { "const": true } } },
            "then": { "properties": { "status": { "enum": ["widely", "newly"] } } }
          }
        ]
      }
    }
  }
}
```

**Regla de oro del esquema:** las dos condiciones `allOf` son **bloqueantes en CI**.⁫ Una feature `limited` sin rama testeada,⁮ o una `loadBearing` que no sea `widely/newly`,⁮ hacen fallar el build.︈

---

# P02.4 — TAREA 2.4 · LÍNEA BASE DE RENDIMIENTO

`DEPENDS_ON: [2.1] · BLOCKS: [2.9, P11] · PARALLEL_WITH: [2.3]`

## 2.︂4.︂1 Métricas web — objetivo, método y herramienta por rol

| Métrica | Objetivo p75 | Crítico | Método de medición | Rol de herramienta |
|---|---|---|---|---|
| **LCP** | ≤ 2.0 s | > 2.5 s | campo (datos de usuarios reales) + laboratorio en ruta crítica | medidor de vitales + auditor de laboratorio |
| **INP** | ≤ 150 ms | > 200 ms | campo; laboratorio con interacción guionizada en los 3 flujos críticos | medidor de vitales + trazador |
| **CLS** | ≤ 0.05 | > 0.1 | campo; laboratorio con desplazamiento completo | auditor + regiones de desplazamiento |
| **TTFB** | ≤ 600 ms | > 800 ms | cabecera de respuesta en 3 rutas, 5 muestras, mediana | cliente HTTP |
| **FCP** | ≤ 1.4 s | > 1.8 s | laboratorio | auditor |
| **Transferencia inicial** | ≤ 1.2 MB sin vídeo | > 2 MB | red real con caché vacía | inspector de red |
| **Transferencia con vídeo** | ≤ 3.5 MB | > 5 MB | idem | inspector de red |
| **JS de ruta** | ≤ 170 KB comprimido | > 300 KB | análisis de salida de build | `audit-size.mjs` |
| **CSS total** | ≤ 60 KB comprimido | > 90 KB | idem | `audit-size.mjs` |
| **CSS crítico inline** | ≤ 8 KB **raw** | > 12 KB | bytes del bloque de estilo inline del HTML servido | `audit-size.mjs` |
| **Fuentes** | ≤ 120 KB | > 180 KB | suma de archivos servidos en primera vista | inspector de red |
| **Tareas largas** | ninguna > 50 ms en arranque | > 200 ms | traza de arranque | trazador de tareas largas |
| **Estilos de componente** | aviso 4 KB / error 8 KB | — | presupuestos de build | build |

**Método del presupuesto crítico (obligatorio, honesto):** se mide **el subconjunto curado inlineado**,︋ no el CSS total.︂ Ѕе сuеntаn lоs bytes del blоque dе еѕtilo inlinе que el ѕеrvidοr еntregа еn el prіmer HTML,︉ sin comprimir. Se documenta qué selectores entran y por qué.︄ Un presupuesto «≤ 8 KB» medido sоbre еl CSS сomprіmido tоtal еѕ unа medición falѕа y se rechаza.︊

## 2.︊4.︊2 Métricas nativas (solo si `runtime.native = true`)

| Métrica | Objetivo | Crítico | Método |
|---|---|---|---|
| Frame a 120 Hz | ≤ 8.33 ms p99 | > 12 ms | trazador de frames del sistema |
| Jank | < 0.5 % | > 1 % | trazador + macrobenchmark |
| Arranque en frío → primer frame | < 400 ms gama alta · < 900 ms gama media | +50 % | macrobenchmark / prueba de lanzamiento |
| Tiempo hasta contenido interactivo | < 700 ms | > 1.2 s | traza |
| RAM en primer plano sin modelo | < 350 MB gama alta · < 300 MB media | +30 % | gráfico de memoria |
| RAM con modelo local | < 1.1 GB (guardia de terminación) | cerca del límite | telemetría de terminación |
| Binario | < 40 MB tienda A · < 30 MB paquete B · < 90 MB instalador escritorio | +20 % | análisis de dominadores |
| Batería | 0 bucles infinitos fuera de pantalla; sombreadores pausados | cualquier bucle | monitor de frecuencia |
| Dibujado | 0 asignaciones en el callback; estado inmutable | cualquier asignación | analizador de estabilidad |
| Listas | clave estable, precarga, paginación | recomposición total | informe de recomposición |

## 2.︂4.︂3 Registro de línea base

```json
{
  "measuredAt": "2026-12-15T10:00:00Z",
  "runtime": "web",
  "target": "FLOOR",
  "device": "gama media declarada, modelo y sistema",
  "network": "perfil declarado",
  "routes": [
    { "path": "/", "lcp_ms": 0, "inp_ms": 0, "cls": 0, "ttfb_ms": 0,
      "transfer_kb": 0, "js_gzip_kb": 0, "css_gzip_kb": 0, "critical_raw_kb": 0,
      "longTasksOver50ms": 0, "evidenceRef": "docs/evidence/baseline-home.json" }
  ],
  "method": "campo|laboratorio",
  "samples": 5,
  "aggregation": "mediana"
}
```

**Regla:** sin `evidenceRef` real, la fila no existe.‍ Una línea base ѕіn evidenсіа еѕ una еѕtimасіón y se mаrса сomо tal.‭

---

# P02.5 — TAREA 2.5 · CAPACIDADES Y CONOCIMIENTOS TRANSVERSALES

`DEPENDS_ON: [2.1, 2.2] · BLOCKS: [P04, P05, P12]`

## 2.︍5.︍1 Registro de capacidades por rol (sustituye a cualquier catálogo de productos)

*Cada capacidad se contrata por **rol**,‌ no por marca.⁯ La columna «Crіteriο de adopción» еѕ el contratο;⁠ el produсto concreto ѕе elіgе еn `ART-04` y se verifica contra el catálogo de versiones.︎*

| Rol de capacidad | Criterio de adopción | Estado | Disparador de cambio escrito |
|---|---|---|---|
| Runtime de UI declarativa | Soporta reactividad por señales, render en servidor, hidratación con repetición de eventos, diferimiento de bloques | ADOPTAR | El framework deja de soportar el nivel de target |
| Enrutador tipado | Rutas tipadas, estrategia de lista-detalle, restauración de pila, enlaces profundos | ADOPTAR | Aparece una estrategia de lista-detalle nativa superior medida |
| Persistencia local cifrada | Cifrado autenticado, escritura atómica, migración de esquema | ADOPTAR | Fallo de integridad demostrado |
| Puente de archivos | Diálogos nativos, lista permitida, límite de tamaño, marcadores de alcance seguro | ADOPTAR | Plataforma sin soporte → degradación honesta |
| Motor de inferencia local | Texto, vectores, habla y visión **en dispositivo**; sin servidor; sin compartición | ADOPTAR | — |
| Orquestador de agentes | Herramientas tipadas, sesiones, trazas, aprobación humana | ADOPTAR solo donde el runtime lo soporte | En runtime no soportado → orquestador propio con el **mismo** contrato de aprobación |
| Salud del grafo de dependencias | Modo fallo, sin usadas sin declarar | ADOPTAR | — |
| Comparador de capturas | Baseline por tema y modo, umbral de diferencia | ADOPTAR | — |
| Auditor de accesibilidad | Reglas de nivel AA, ejecución sobre arnés real | ADOPTAR | — |
| Trazador de frames | p99 por frame, detección de asignaciones | ADOPTAR si nativo | — |
| Analizador de estabilidad | Recomposición y estado inmutable | ADOPTAR si nativo | — |
| Renderizador de documentos | Escritura, cifrado, fuentes, extracción de texto, redacción real | ADOPTAR | — |
| Motor de vidrio | Desenfoque + tinte + refracción, con degradación a sólido | ADOPTAR | Presupuesto de frame roto en gama media |
| Biblioteca de iconos del sistema | Resolución en runtime desde el sistema en su plataforma | ADOPTAR solo ahí | Licencia prohíbe empaquetado → nunca se empaqueta |
| Renderizado 3D físico | — | **RECHAZAR** por batería | Solo hero estático de marca, y con medición previa |
| Kit de UI de terceros | — | **RECHAZAR** | Conflicto de identidad y de contrato de tokens |
| Framework de utilidades como fuente | — | **RECHAZAR** | `RC-03` |

## 2.︎5.︎2 Μареο dе loѕ conоcimіеntоѕ trаnsvеrѕаlеѕ dеl brief

Para **cada** `SKILL_n` declarado en `ART-04`:

```
DOMINIO: [dominio de conocimiento]
PRINCIPIOS: [≥3]
TÉCNICAS TRADUCIBLES: [≥3, cada una con destino CSS/TS/plataforma]
HIPÓTESIS DE TRANSFORMACIÓN: [cómo muta la UI al aplicarlo]
RESTRICCIONES: [qué NO debe hacer]

MAPA CONCEPTO → IMPLEMENTACIÓN (≥8 filas)
| Concepto del dominio | Implementación técnica | Capa afectada | Token nuevo | Verificable por |

CAPAS AFECTADAS (checklist)
□ tokens L1 □ tokens L2 □ tokens L3 □ layout □ tipografía □ color
□ movimiento □ efectos □ interacción □ responsividad □ accesibilidad
```

## 2.︉5.︉3 Matriz de intersección (7 filas × 9 columnas)

| Intersección | Tokens | Layout | Movimiento | Efectos | Componentes | Color | Tipografía | A11y | Rendimiento |
|---|---|---|---|---|---|---|---|---|---|
| S1 | | | | | | | | | |
| S2 | | | | | | | | | |
| S3 | | | | | | | | | |
| S1∩S2 | | | | | | | | | |
| S1∩S3 | | | | | | | | | |
| S2∩S3 | | | | | | | | | |
| S1∩S2∩S3 | | | | | | | | | |

**Por celda no vacía,︃ cuatro veredictos posibles:** `conflicto → resolución` · `sinergia → amplificación` · `redundancia → prioridad` · `hueco → cobertura`.​ Cada veredicto lleva archivo y criterio de prueba.︆

## 2.︆5.︆4 Pipeline de aplicación

```
ORDEN JUSTIFICADO: S_ → S_ → S_
  Paso 1: [qué produce] · salida verificable: [artefacto]
  Paso 2: [qué produce] · salida verificable: [artefacto]
  Paso 3: [qué produce] · salida verificable: [artefacto]

SI SE ALTERA EL ORDEN: [consecuencia técnica concreta por permutación]
CHECKPOINTS: [punto de no retorno, punto reversible]
```

## 2.‭5.‭5 Las сuаtro preguntаѕ dе іntеgrасіón (oblіgаtorias роr tarea)

Τοdа tаrеа de `P03`…︄`P15` responde, para cada conocimiento transversal:

```
¿REQUIERE algo de este conocimiento?     → [dependencia dura o «nada»]
¿MEJORA algo con este conocimiento?      → [mejora concreta o «nada»]
¿CONFLICTÚA con este conocimiento?       → [conflicto + resolución o «nada»]
¿HABILITA algo nuevo?                    → [capacidad nueva o «nada»]
```

---

# P02.6 — TAREA 2.6 · GOBERNANZA, NAMING Y POLÍTICAS

`DEPENDS_ON: [2.1…2.5] · BLOCKS: [P05+]`

## 2.︂6.︂1 Convenciones de nomenclatura (vinculantes)

```
TOKENS
  L1 primitivo   --primitive-{categoría}-{escala}
  L2 semántico   --{categoría}-{elemento}-{propiedad}-{variante?}-{estado?}
  L3 componente  --{componente}-{elemento?}-{propiedad}-{variante?}-{estado?}
  Conocimiento   --skill{n}-{concepto}-{propiedad}      (≥5 por conocimiento y tema)

CLASES
  Componente     .ui-{bloque}__{elemento}--{modificador}
  Estado         [data-state="open|closed|loading|error|active|idle"]   ← atributos, no clases
  Utilidad       .u-{propiedad}-{escala}
  Efecto         .fx-{efecto}   ·   Animación  .anim-{nombre}   (con ámbito de tema)
  Keyframes      prefijo de tema: t1-*, t2-*, t3-*

CÓDIGO
  Archivos       kebab-case, sin sufijo de tipo
  Clases         PascalCase descriptivo
  Tipos          PascalCase descriptivo
  Señales        privadas _nombre (escribible) · públicas nombre (solo lectura)
  Entradas       funciones de entrada/salida/modelo; nunca decoradores heredados
  Selectores     prefijo de feature para páginas, prefijo de sistema para componentes
```

## 2.‎6.‎2 Políticas de transición (`T1`…︌`T5`)

| ID | Política | Especificación exacta |
|---|---|---|
| **T1** | Tema A→B | 300 ms · transición de vista nativa con respaldo por propiedades · animan: color, color de fondo, color de borde, sombra, relleno, trazo, color de contorno, color de subrayado · **no animan**: familia tipográfica, radio, layout (instantáneo → CLS 0) · curva `cubic-bezier(0.4,0,0.2,1)` · no bloquea interacción |
| **T2** | Claro↔Oscuro | 200 ms · **dos mecanismos**: (a) las propiedades concretas transicionan aunque el token salte — mecanismo principal; (b) los tokens registrados como color transicionan el propio token — necesario para degradados que interpolan variables; se declaran bajo el atributo de transición |
| **T3** | Movimiento reducido | 0 ms en todo lo anterior; animaciones ambientales y decorativas desactivadas por completo; nada de paralaje ni bucles |
| **T4** | Contraste aumentado | Tokens de borde y texto reforzados; sombras eliminadas; bordes a 2 px |
| **T5** | Transparencia reducida | Vidrio y desenfoque desactivados; superficie sólida del token; sin velo translúcido |

## 2.︌6.︌3 Políticas de degradación (`F1`…‍`F8`)

| ID | Caso | Degradación |
|---|---|---|
| **F1** | Tema corrupto o inexistente | tema-1 |
| **F2** | Modo inválido / sin consulta de preferencia | `system` → claro |
| **F3** | Feature sin soporte | rama de la matriz `ART-08`, testeada |
| **F4** | Almacenamiento no disponible | cookie → almacenamiento local → memoria de sesión (la sesión funciona) |
| **F5** | Fuente no carga | fallback con métrica ajustada → familia del sistema |
| **F6** | Paquete decorativo 404 o timeout | tokens críticos ya aplicados; evento de diagnóstico; **un** reintento en reposo |
| **F7** | Transición de vista no soportada | transición de propiedades |
| **F8** | Conflicto de transiciones (ruta + tema) | el tema espera la finalización o se aplica sin transición; cola documentada |

## 2.‍6.‍4 Contrato de accesibilidad (`A-01`…︅`A-16`)

| ID | Criterio | Umbral | Verificación |
|---|---|---|---|
| A-01 | Texto normal | ≥ 4.5:1 | cálculo sobre tokens resueltos |
| A-02 | Texto grande | ≥ 3:1 | idem |
| A-03 | Componentes de UI | ≥ 3:1 | idem |
| A-04 | Anillo de foco | ≥ 3:1 **vs fondo y vs elemento** | idem |
| A-05 | Indicador de foco | ≥ 2 px (política interna 3 px) | medición |
| A-06 | Objetivo táctil | ≥ 24 px AA · **44 px política interna** | medición en arnés |
| A-07 | Información | nunca solo por color | revisión + prueba sin color |
| A-08 | Estado | comunicado en semántica y texto | lector de pantalla |
| A-09 | Espaciado de texto | sin pérdida con interlineado 1.5, párrafo 2×, tracking .12em, word-spacing .16em | prueba de inyección |
| A-10 | Reajuste | 320 px sin desplazamiento bidireccional | prueba de viewport |
| A-11 | Parpadeo | nada > 3 veces/s | revisión |
| A-12 | Foco no oscurecido | tras elementos fijos | prueba de teclado |
| A-13 | Tamaño de objetivo | criterio de nivel AA | medición |
| A-14 | Zoom | 200 % sin pérdida de contenido | prueba |
| A-15 | Transparencia reducida | respetada | prueba de preferencia |
| A-16 | Dirección inversa | sin solapes ni truncados | arnés con dirección inversa |

## 2.︅6.︅5 Gobernanza de estilos — `RG-01`…‍`RG-12` (enumeración pendiente de `P00`)

| ID | Regla | Verificación |
|---|---|---|
| **RG-01** | Propósito único documentado por archivo | cabecera de manifest (`P00.9.4`) |
| **RG-02** | ≤ 200 líneas por archivo de estilo | `audit-css.mjs` |
| **RG-03** | Orden de capas e importaciones estricto | `audit-css.mjs` |
| **RG-04** | Comentario de propósito en selectores no obvios | revisión |
| **RG-05** | Importancia forzada solo en utilidades de a11y y movimiento reducido | `audit-css.mjs` |
| **RG-06** | Especificidad ≤ (0,2,0) fuera de capa de temas | `audit-css.mjs` |
| **RG-07** | Keyframes con prefijo de tema | `audit-css.mjs` |
| **RG-08** | Componentes nunca codifican colores ni espaciados literales | `audit-css.mjs` |
| **RG-09** | Propiedades lógicas por defecto | `audit-css.mjs` |
| **RG-10** | Penetración de encapsulación prohibida | `audit-css.mjs` |
| **RG-11** | Encapsulación «ninguna» solo en estilos globales del sistema | `audit-css.mjs` |
| **RG-12** | ≤ 600 selectores globales · ≤ 350 variables activas por variante · anidamiento ≤ 3 | `audit-css.mjs` |

## 2.︇6.︇6 Las seis auditorías propias (contrato de salida)

*Scripts en runtime de servidor puro,︄ sin dependencias añadidas.⁪ Cada uno emite JSON a `docs/evidence/` y devuelve código de salida.⁣*

| Script | Comprueba | Exit 0 | Exit 1 | Exit 2 |
|---|---|---|---|---|
| `audit-deps.mjs` | `RC-01`, lockfile, transitivas | sin violaciones | violación de whitelist | error de lectura |
| `audit-css.mjs` | `RG-02/05/06/07/08/09/10/11/12`, tokens huérfanos | todo en umbral | umbral superado | error de parseo |
| `audit-ts.mjs` | `RC-02`, `TODO`, consola fuera de diagnóstico | 0 violaciones | ≥ 1 violación | error de parseo |
| `audit-csp.mjs` | hash del script inline, whitelist de directivas | hash coincide | hash difiere o directiva prohibida | script no encontrado |
| `audit-size.mjs` | presupuestos de `ART-22` (raw y comprimido) | dentro de presupuesto | exceso no cubierto por ADR | archivo faltante |
| `audit-surface.mjs` | presupuestos de `F04`, `RS-01/02/09/10/13/14`, luz canónica | dentro de presupuesto | violación | error de parseo |

**Contrato de salida común:**
```json
{
  "script": "audit-css",
  "ranAt": "2026-12-15T10:00:00Z",
  "exitCode": 0,
  "violations": [],
  "counts": { "files": 0, "selectors": 0, "customProperties": 0, "important": 0 },
  "thresholds": { "maxLinesPerFile": 200, "maxGlobalSelectors": 600, "maxActiveProps": 350 },
  "evidenceRef": "docs/evidence/audit-css.json"
}
```

---

# P02.7 — TAREA 2.7 · SEGURIDAD, PRIVACIDAD Y SUPERFICIE DE ATAQUE

`DEPENDS_ON: [2.1…2.6] · BLOCKS: [P07, P11]`

## 2.‪7.‪1 Modelo de amenaza explícito (lo que SÍ y lo que NO)

| Amenaza | ¿Protegido? | Mecanismo |
|---|---|---|
| Robo de dispositivo con disco cifrado | ✅ | clave de datos nunca en claro; envuelta con clave derivada |
| Copia de seguridad interceptada | ✅ | el archivo **es** el texto cifrado |
| Intermediario en red local durante transferencia | ✅ (confidencialidad) | cifrado extremo a extremo **antes** de encolar |
| Confusión de campos (mover texto cifrado de un campo a otro) | ✅ | datos adicionales autenticados por campo |
| Reutilización de contador de cifrado | ✅ | prefijo fijo + contador atómico monotónico |
| Corrupción por caída durante escritura | ✅ | temporal → sincronizado → renombrado → sincronizado de directorio |
| Captura de pantalla de superficie sensible | ✅ donde la plataforma lo permite | bloqueo de captura; donde no, **se declara en texto** |
| Malware con acceso al proceso | ❌ | fuera de alcance; mitigado por zeroización de mejor esfuerzo y no registro |
| Registrador de teclas físico | ❌ | mitigado parcialmente por biometría |
| Pérdida de credencial | ⚠️ | recuperable **solo** con clave de recuperación; sin ella, irrecuperable por diseño |

**Regla de honestidad:** cada ❌ y ⚠️ se muestra al usuario **como texto**,⁫ no se oculta.⁮

## 2.⁮7.⁮2 Políticas de seguridad (`S-01`…︂`S-12`)

| ID | Política | Especificación |
|---|---|---|
| **S-01** | Política de seguridad de contenido | Guion por hash del script anti-destello (estable, cacheable). Estilo: origen propio; el inline de estilo se documenta como baseline por inserción de estilos de componente en runtime; ruta de subida a nonce por petición documentada como deuda. **CSP automática del build prohibida con render de servidor.** |
| **S-02** | Falsificación de petición del lado del servidor | Lista explícita de hosts permitidos; confianza en cabeceras de proxy **solo** detrás de un proxy que valide |
| **S-03** | Servicio de estáticos propio | Raíz confinada al directorio de salida; normalización y verificación de prefijo; rechazo de travesía, de codificaciones evasivas y de byte nulo; mapa de tipos explícito; caché inmutable para recursos con hash |
| **S-04** | Inyección de guion | Lista blanca de temas en el script y en las guardas; jamás interpolar almacenamiento en marcado; tipos de confianza opcionales con decisión documentada |
| **S-05** | Privacidad de la cookie de preferencia | Estrictamente necesaria (preferencia explícita del usuario) → exenta de consentimiento; sin fines de rastreo; **cero telemetría de terceros** |
| **S-06** | Cadena de suministro | Lockfile commiteado y auditado; sin guiones de post-instalación de terceros |
| **S-07** | Secretos | Ninguno en el repositorio; puerto y hosts permitidos por entorno |
| **S-08** | Archivos | Lista permitida de extensión y tipo, límite de tamaño, sin travesía; marcadores de alcance seguro donde la plataforma los exija |
| **S-09** | Inferencia local | **Cero red tras la descarga**; el módulo no contiene direcciones absolutas ni cliente de red; la descarga es el único punto de red, con consentimiento explícito, origen propio y verificación de hash por sección y del contenedor |
| **S-10** | Agentes | Aprobación humana obligatoria; tiempo de espera → denegar por defecto; riesgo medio y alto siempre humano; consolidación de procedimientos solo tras revisión humana |
| **S-11** | Frontera de despliegues | El privado no carga publicidad ni rastreadores; el privado no conoce precios; test de importación bloqueante |
| **S-12** | Censo de claves y endpoints | Ninguna clave, endpoint ni dominio de servicio de inferencia en ningún paquete entregado |

## 2.︂7.︂3 Censo de superficie (comandos)

```bash
node scripts/audit-csp.mjs                 # hash + directivas
node scripts/audit-deps.mjs                # cadena de suministro
grep -rEn "https?://|apiKey|secret|token=" src/ | grep -v "^src/.*NetworkGuard"   # censo
curl -sI http://localhost:4000/            # cabeceras servidas
curl -s --path-as-is http://localhost:4000/../package.json   # debe ser 400/404
```

**Umbral:** 0 coincidencias de clave/endpoint fuera del módulo de red autorizado;⁠ 0 respuestas 200 en la prueba de travesía.⁭

---

# P02.8 — TAREA 2.8 · SPIKE DE VALIDACIÓN GO/NO-GO

`DEPENDS_ON: [2.2, 2.3, 2.4] · BLOCKS: [QG-02c, P03]`

## 2.⁬8.⁬1 Alcance exacto del prototipo desechable

```
1 tema × 2 modos · 5 tokens semánticos · 1 botón con 2 variantes
almacén de estado mínimo · script anti-destello · 1 fuente autoalojada
1 superficie translúcida · 1 superficie de contenido · 1 consulta de estilo
1 transición de vista · 1 ruta con render de servidor (si aplica)
Duración: 2–4 h. Se DESCARTA al terminar; no es código de producción.
```

## 2.‍8.‍2 Lоѕ 16 chесks (cada unо cοn сomandο,︆ сriterio y рlаn Β)

| # | Check | Comando / método | Criterio GO | Plan B si NO-GO |
|---|---|---|---|---|
| **C1** | Build procesa capas, propiedades registradas y consultas sin alterar semántica | `<cli> build --configuration production` + inspección de la salida | Orden de capas intacto; ninguna declaración descartada | Orden de importación manual; post-proceso propio |
| **C2** | El procesador respeta color perceptual, mezcla, tema dual y estilo inicial | inspección de CSS emitido | Valores equivalentes; sin caída silenciosa | Precalcular valores en build |
| **C3** | Los selectores de tema aplican tokens en la raíz **y** en un subárbol | arnés con dos instancias | Ambas muestran los tokens correctos | Variables en `:host`; ámbito por clase |
| **C4** | Propiedad registrada anima el cambio de color; mezcla y color perceptual funcionan en los motores objetivo | prueba en los 4 motores | Transición visible; sin salto | Transición de propiedades concretas |
| **C5** | Render de servidor: atributos serializados, estado transferido, hidratación sin desajuste | `<cli> build` + arranque del servidor + `curl -s \| grep data-` | Atributos presentes en el HTML; 0 avisos de desajuste | Barrera 2 (script inline) como única garantía |
| **C6** | Adaptador de servidor sirve la app y los estáticos; **travesía rechazada** | `curl -sI` + `curl --path-as-is ../` | 200 en raíz; 400/404 en travesía | Servicio de estáticos con guarda reforzada |
| **C7** | Inline de crítico respeta el orden de capas | comparar cascada con y sin inline | Idéntica | **Desactivar inline automático; crítico manual** |
| **C8** | El cambio de tema repinta sin ciclo de detección | traza con detección sin zonas | Repintado correcto; p95 < 16 ms | Actualización explícita del componente raíz |
| **C9** | Script anti-destello: 0 destello con cookie, con almacenamiento y sin ambos | 3 arranques en frío, grabación de frames | 0 frames con tema incorrecto | Reforzar posición del script antes de toda hoja |
| **C10** | Hash de la política de seguridad coincide y la cabecera no bloquea el script | `audit-csp.mjs` + consola del navegador | 0 violaciones de política | Recalcular hash en build; servir por cabecera |
| **C11** | Fuente carga con precarga y fallback métrico | auditor de laboratorio | CLS de fuente ≈ 0 | Ajustar métricas del fallback |
| **C12** | Consulta de estilo y rama alternativa producen el **mismo** resultado visual | captura comparada | Diferencia ≤ umbral | Rama alternativa como camino principal |
| **C13** | *(nativo)* Tipografía del sistema resuelta en runtime; no empaquetada | inspección del paquete + captura | 0 archivos de fuente del sistema en el binario | Familia autoalojada con métrica ajustada |
| **C14** | *(nativo)* Preferencias del sistema llegan a las variables de composición | conmutar 4 preferencias | Las 4 mutan la UI | Puente explícito por evento |
| **C15** | *(nativo)* Frame p99 dentro de presupuesto; 0 asignaciones en dibujado | trazador | ≤ 8.33 ms p99 | Reducir superficies; degradar material |
| **C16** | *(nativo/web)* Archivos: lista permitida, tamaño, travesía | pruebas de rechazo | Los 3 rechazos correctos | Endurecer guarda |

## 2.⁪8.⁪3 Reglas de veredicto

```
GO      = los checks aplicables al runtime declarado pasan TODOS.
NO-GO   = ≥ 1 check falla.
          → documentar fallo con evidencia
          → aplicar plan B de la tabla
          → rediseñar la decisión afectada y registrar ADR
          → RE-SPIKE (máximo 2 iteraciones)
          → si el segundo re-spike falla: escalamiento por imposibilidad
            técnica demostrada (única detención permitida, P00.10.4)

CONDITIONAL GO = pasa todo salvo checks no aplicables al runtime,
                 más 1 fallo con plan B ya implementado y verificado.
                 Requiere firma de R6 y ADR con deuda y disparador.
```

## 2.⁬8.⁬4 Contrato de `ART-09 spike-report.md`

```markdown
# Spike de validación — [PROYECTO]
Fecha · Target · Runtimes · Duración real

## Alcance ejecutado
[lo que se construyó, literal]

## Resultados
| Check | Aplicabilidad | Comando | Salida | Veredicto | Evidencia |
|---|---|---|---|---|---|
| C1 | sí | … | … | GO/NO-GO | docs/evidence/spike-c1.txt |
| … |

## Fallos y plan B aplicado
| Check | Fallo observado | Plan B | Verificado | ADR |

## Veredicto final
GO / NO-GO / CONDITIONAL GO
Firmado por · Fecha · Re-spikes realizados: n

## Código desechado
Confirmación de que el prototipo NO entra en el repositorio de producción.
```

---

# P02.9 — TAREA 2.9 · REGISTRO DE RIESGOS CONSOLIDADO

*Extiende `R-01…R-20` de `P01`.⁣ Formato: probabilidad / impacto / mitigación / rollback / dueño.*

| ID | Riesgo | Prob. | Imp. | Mitigación | Rollback | Dueño |
|---|---|---|---|---|---|---|
| R-21 | El build altera capas o propiedades registradas al optimizar | Media | Alto | C1/C2 + interruptor de inline | Orden manual + post-proceso | R3 |
| R-22 | El servidor no serializa los atributos de tema | Baja | Alto | C5 | Solo script inline | R3 |
| R-23 | Respaldo de color perceptual con deriva visual | Baja | Medio | precalcular con la misma función que el test | Tokens precalculados | R2 |
| R-24 | CSS de N variantes excede presupuesto | Media | Medio | paquetes decorativos diferidos | Reducir variantes | R3 |
| R-25 | Los conocimientos transversales colisionan en la misma capa | Baja | Alto | matriz de intersección 2.5.3 | Prioridad por capa | R2 |
| R-26 | La migración rompe la UI existente | Alta | Alto | migración incremental por componente | Revertir componente | R3 |
| R-27 | Dependencia prohibida colada | Media | Alto | `audit-deps` en pre-commit y CI | Revertir commit | R3 |
| R-28 | CSP automática rompe el render de servidor | Alta | Alto | hash manual + cabecera (`ADR-018`) | Desactivar automática | R3 |
| R-29 | Consulta de estilo sin rama alternativa | Media | Medio | rama obligatoria en `ART-08` | Rama como camino principal | R3 |
| R-30 | Desajuste de hidratación por atributos | Baja | Alto | fuera del subárbol hidratado | Contenedor no hidratado | R3 |
| R-31 | Transición de vista causa desplazamiento | Baja | Medio | solo pinta color; contención | Transición de propiedades | R3 |
| R-32 | Escuchadores sin limpieza (fuga) | Media | Alto | limpieza obligatoria + prueba de 100 cambios | Revertir servicio | R3 |
| R-33 | Adaptador de servidor incompleto | Media | Alto | C6 | Pre-render + script | R3 |
| R-34 | La política bloquea el script anti-destello | Media | Alto | `audit-csp` + prueba de cabecera | Recalcular hash | R3 |
| R-35 | Travesía de ruta en el servicio propio | Baja | Alto | guarda + prueba de ataque | Bloquear ruta | R5 |
| R-36 | Doble transición (ruta + tema) | Media | Medio | cola documentada (`F8`) | Aplicar sin transición | R3 |
| R-37 | Licencia de fuente no verificada | Baja | Alto | manifiesto + prueba de contrato | Sustituir familia | R2 |
| R-38 | Truncamiento de entrega por contexto | Media | Alto | lotes con manifest y hashes | Reanudar por estado | R3 |
| R-39 | Conocimiento aplicado como «barniz» superficial | Media | Alto | rúbrica de profundidad de `P12` | Plan de fix obligatorio | R1 |
| R-40 | Evidencia obsoleta tras el último cambio | Media | Alto | re-ejecutar verificación antes de firmar | Revertir firma | R6 |
| R-41 | Deriva de hashes entre lotes | Media | Alto | verificación por lote | Re-emitir lote | R3 |
| R-42 | Hueco de análisis de dependencias en objetivos nativos/web | Alta | Medio | convenciones por conjunto de fuentes + prueba de classpath | Auditoría manual | R3 |

---

# P02.10 — TAREA 2.10 · ADRs DE VIABILIDAD

*Extiende `ADR-001…010` de `P01`.​ Formato canónico en `P00.9.7`.︋*

| ADR | Decisión | Consecuencia inmediata |
|---|---|---|
| **011** | Reactividad por señales como único motor del tema | El DOM es proyección; sin estado duplicado |
| **012** | Atributos de tema en cualquier elemento, no solo la raíz | Previsualizaciones embebidas y consultas de estilo posibles |
| **013** | Tokens globales + componentes que solo consumen variables | Encapsulación respetada; penetración prohibida |
| **014** | Anti-destello de triple barrera | El almacén nunca decide el primer pintado |
| **015** | Matemática de color propia, sin librerías | Contrastes calculables sin navegador |
| **016** | Paquetes decorativos como recursos diferidos | Tokens de las variantes en el crítico (baratos) |
| **017** | Pruebas con el toolchain oficial + contratos propios | Sin dependencias de prueba añadidas |
| **018** | Política de seguridad por hash con servidor; automática solo en estático | Cabecera servida por el adaptador |
| **019** | Tipado de APIs no tipadas vía declaración ambiental | Cero conversiones de tipo |
| **020** | Resolución propia de mezcla de color para contratos + validación cruzada | Ningún «✅» sobre expresiones sin resolver |
| **021** | Entrega por lotes con estado y hashes | Nunca truncar un archivo |
| **022** | Internacionalización lista: texto centralizado, propiedades lógicas, dirección inversa validada | Sin cadenas incrustadas |
| **023** | El modo es palabra clave sin registrar; consultas de estilo con rama de atributo obligatoria | Degradación verificada |
| **024** | Impresión: forzado explícito de tokens claros | El esquema de color por sí solo no basta |
| **025** | Capacidades contratadas por rol, no por producto | Sustituibilidad sin reescritura |
| **026** | Huecos de herramienta declarados, no silenciados | Deuda con disparador escrito |

---

# P02.11 — ARTEFACTOS DE SALIDA

## 2.11.1 `ART-07 audit.md` — plantilla obligatoria

```markdown
# Auditoría forense — [PROYECTO]
Fecha · Target · Runtimes · Auditor · Registro verificado hasta

## 1. Resumen ejecutivo
Score de complejidad de migración: __ /10 · Veredicto: [directa | por lotes | reescritura parcial | reescritura total]
Bloqueantes: __ · Deuda declarada: __ h · Riesgos nuevos: __

## 2. Árbol y topología
[árbol anotado] · Patrón: __ · Huérfanos: __ · Fantasmas: __ · Ciclos: __

## 3. Dependencias
[tabla completa con violaciones] · Salud del grafo: [PASS/FAIL] · Hueco de análisis: [declarado]

## 4. Configuración
[diff de tipos] · [10 puntos de build] · Violaciones de contrato: [conteo + rutas]

## 5. Estilos
[8 conteos] · Histograma de especificidad · Encapsulación por componente

## 6. Componentes
[inventario] · Matriz componente×estado: __ celdas, __ ❌

## 7. Superficie y materiales
[14 conteos contra presupuesto] · Violaciones RS: [lista]

## 8. Viabilidad técnica
[V1…V12 con mecanismo, riesgo, check y plan B]

## 9. Compatibilidad
[referencia a ART-08] · Features load-bearing en 🟡: **debe ser 0**

## 10. Línea base de rendimiento
[tabla con evidencia por ruta]

## 11. Capacidades y conocimientos
[registro por rol] · [3 mapeos] · [matriz de intersección] · [pipeline]

## 12. Gobernanza
[naming] · [T1–T5] · [F1–F8] · [A-01–A-16] · [RG-01–RG-12] · [6 scripts]

## 13. Seguridad
[modelo de amenaza] · [S-01–S-12] · Censos con comando y salida

## 14. Riesgos y ADRs
[R-21…R-42] · [ADR-011…026]

## 15. Plan de corrección priorizado
| Hallazgo | Severidad | Impacto | Esfuerzo h | Prioridad | Fase destino |
```

## 2.11.2 `ART-08 compat-matrix.json`
Esquema completo en §2.3.5. **Se vаlіda еn СΙ cоn las dοѕ cоndiciones `allOf` bloqueantes.**

## 2.11.3 `ART-09 spike-report.md`
Contrato completo en §2.8.4.

---

# P02.12 — PUERTA `QG-02`

## Sub-puerta `QG-02a` · Estructural

```
☐ Árbol documentado; 0 huérfanos en código, 0 referencias fantasma, 0 ciclos
☐ Contrato de dependencias verificado (audit-deps PASS, lockfile incluido)
☐ Salud del grafo en modo fallo: PASS; hueco de análisis declarado
☐ Configuración de tipos requerida aplicada o plan firmado
☐ 10 puntos de build auditados; incompatibilidad de CSP automática resuelta
☐ 8 conteos de estilos; 0 penetración, 0 preprocesador, 0 inline no justificado
☐ Inventario de componentes completo con estados ausentes listados
☐ 14 conteos de superficie contra presupuesto; violaciones RS listadas
☐ Score de complejidad calculado; si > 6.0, ART-05 revisado
RESULTADO: ____   EVIDENCIA: docs/evidence/qg02a.json
```

## Sub-puerta `QG-02b` · Viabilidad

```
☐ V1…V8 verificadas (V9…V12 si runtime nativo)
☐ Matriz ART-08 completa con estado, motor, confianza y fecha por feature
☐ 0 features load-bearing en 🟡 o inferior
☐ Toda feature 🟡 con rama alternativa funcional y TESTEADA
☐ Conflictos de fuentes reportados, no resueltos en silencio
☐ Línea base de rendimiento medida con evidencia por ruta
☐ Método del presupuesto crítico declarado y honesto
☐ 3 conocimientos mapeados + matriz de intersección + pipeline
☐ Naming, T1–T5, F1–F8, A-01–A-16, RG-01–RG-12 publicados
☐ 6 auditorías propias funcionando con contrato de salida
☐ Modelo de amenaza + S-01…S-12 + censos con comando y salida
RESULTADO: ____   EVIDENCIA: docs/evidence/qg02b.json
```

## Sub-puerta `QG-02c` · Spike

```
☐ Prototipo construido con el alcance exacto de 2.8.1
☐ Los 16 checks evaluados con aplicabilidad declarada
☐ Veredicto GO (o CONDITIONAL GO firmado con ADR y deuda)
☐ Cada NO-GO con plan B aplicado y verificado
☐ Re-spikes ≤ 2; si el segundo falla, escalamiento formal
☐ Prototipo descartado; no entra en el repositorio de producción
RESULTADO: ____   EVIDENCIA: docs/evidence/qg02c.json
```

## Puerta consolidada `QG-02`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-02 — AUDITORÍA Y VIABILIDAD                                       │
│ ☐ QG-02a PASS  ☐ QG-02b PASS  ☐ QG-02c GO                            │
│ ☐ R-21…R-42 registrados con mitigación, rollback y dueño             │
│ ☐ ADR-011…026 firmados                                               │
│ ☐ ART-07, ART-08, ART-09 emitidos                                    │
│ ☐ 0 afirmaciones sin comando ejecutado                               │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg02.json                                   │
│ NOTAS: [si conditional, qué falta, quién desbloquea, disparador]     │
└──────────────────────────────────────────────────────────────────────┘
```

## Evidencia legible por máquina

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-02",
  "result": "PASS",
  "timestamp": "2026-12-15T16:40:00Z",
  "target": "FLOOR",
  "runtime": "web",
  "checks": [
    { "id": "audit-deps", "command": "node scripts/audit-deps.mjs", "outputRef": "docs/evidence/audit-deps.json", "passed": true, "measured": { "violations": 0, "transitives": 412 } },
    { "id": "audit-css", "command": "node scripts/audit-css.mjs", "outputRef": "docs/evidence/audit-css.json", "passed": true, "measured": { "orphans": 0, "important": 6, "maxSpec": "0,2,0" } },
    { "id": "audit-ts", "command": "node scripts/audit-ts.mjs", "outputRef": "docs/evidence/audit-ts.json", "passed": true, "measured": { "any": 0, "tsIgnore": 0, "todo": 0 } },
    { "id": "audit-csp", "command": "node scripts/audit-csp.mjs", "outputRef": "docs/evidence/audit-csp.json", "passed": true, "measured": { "hashMatch": true } },
    { "id": "audit-surface", "command": "node scripts/audit-surface.mjs", "outputRef": "docs/evidence/audit-surface.json", "passed": true, "measured": { "glassOnGlass": 0, "pills": 0, "lightSources": 1 } },
    { "id": "compat-loadbearing", "command": "node scripts/validate-compat.mjs", "outputRef": "docs/evidence/compat.json", "passed": true, "measured": { "loadBearingLimited": 0, "untestedFallbacks": 0 } },
    { "id": "spike", "command": "manual + docs/evidence/spike-*.txt", "outputRef": "docs/spike-report.md", "passed": true, "measured": { "checks": 12, "go": 12, "noGo": 0, "respikes": 0 } }
  ],
  "files": ["docs/audit.md", "docs/compat-matrix.json", "docs/spike-report.md"],
  "commit": "docs(audit): forensic audit, compat matrix and spike GO",
  "signature": null
}
```

**Si `QG-02` = FAIL:** no se inicia `P03`.⁣ Se emіte lа lista exactа dе chесks fаllіdоs сon ѕu plаn Β y el cоstе de арlісасіón.⁬ **No se aplіса defаult cοnѕеrvаdоr а un сheck de spikе**: un fallο dе vіаbіlidаd еѕ una іmpоsibilіdad téсnіса potenсіаl,︆ no una decisión revеrѕіblе.︅

---

# P02.13 — RESUMEN DE FASE

| Elemento | Cantidad |
|---|---|
| Tareas | 10 (`2.1`…`2.10`) |
| Capas del filtro de auditoría | 7 |
| Conteos estructurales obligatorios | 4 + 8 + 14 = 26 |
| Verificaciones de viabilidad | 8 web + 4 nativo = 12 |
| Features en matriz canónica | 52 |
| Métricas de línea base | 13 web + 10 nativo |
| Políticas de transición | 5 (`T1`–`T5`) |
| Políticas de degradación | 8 (`F1`–`F8`) |
| Criterios de accesibilidad | 16 (`A-01`–`A-16`) |
| Reglas de gobernanza enumeradas | 12 (`RG-01`–`RG-12`) — **cierra el pendiente de `P00`** |
| Auditorías propias | 6 |
| Políticas de seguridad | 12 (`S-01`–`S-12`) |
| Checks de spike | 16 |
| Riesgos nuevos | 22 (`R-21`–`R-42`) |
| ADRs nuevos | 16 (`ADR-011`–`026`) |
| Artefactos | 3 |
| Sub-puertas | 3 (de las 6 del sistema) |

**Іnvаriantеѕ que quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`ART-08` como autoridad de soporte · 0 load-bearing en 🟡 · presupuestos de `F04` y `ART-22` · `RG-01…RG-12` · `A-01…A-16` · `T1…T5` · `F1…F8` · `S-01…S-12` · las 6 auditοríаѕ еn pre-соmmіt y CI · еl spike es dеѕесhable.‭

---

**FIN DE PARTE 3 · `P02` COMPLETA**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 4 DE 11 · FASES `P03` + `P04`**
> **Rеѕοluсіón dе referencia:** «fase 4» se resuelve, pоr lа сοnvenсіón fiјadа en lа Ρartе 3,⁮ cοmο **la сuаrtа fаѕе еn οrdеn de eϳecución** (`P00`=1.ª, `P01`=2.ª, `P02`=3.ª, **`P03`=4.ª**). La **PARTE 4** del índice maestro agrupa `P03` + `P04` porque comparten puerta de entrada (`QG-02`) y salen juntas hacia `P05`.︎ Se entregan ambas completas.‍
> Continuación exacta de `P02`.⁪ Ninguna sección repite `P00`–`P02`: contratos (`RC`),︊ reglas (`RA/RS/RG`),⁪ formatos canónicos, comandos y registro temporal se referencian por identificador.‪

---

## FICHA DE LAS DOS FASES

| Campo | `P03` | `P04` |
|---|---|---|
| **Título** | Deconstrucción estratégica, narrativa y de conversión | Descubrimiento de dirección de arte y ADN visual |
| **DEPENDS_ON** | `QG-02` en PASS | `QG-03` en PASS |
| **BLOCKS** | `P04`…`P15` | `P05`…`P15` |
| **PARALLEL_WITH** | — | — |
| **Artefacto** | `ART-10 strategy.md` | `ART-11 art-direction.md` · `ART-12 visual-dna.json` |
| **Puerta** | `QG-03` + sub-puerta `QG-03a` | `QG-04` + sub-puerta `QG-04a` |
| **RACI** | R4 ejecuta/aprueba · R1/R5 consultados · R2/R3/R6 informados | R1 ejecuta/aprueba · R2/R5 consultados · R3/R4/R6 informados |
| **Duración objetivo** | 3–8 h (EXPRESS: 60–90 min) | 6–16 h (EXPRESS: 2–3 h con 1 tema) |
| **Modo de fallo** | Fail-closed | Fail-closed |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** (caduca 2027-01-08) | idem |
| **Target asumido** | el de `E04` (default `FLOOR`) | idem |

**Tesis conjunta:** `P03` decide **qué promete el producto y qué no puede prometer nunca**.﻿ `P04` decide **cómo se ve esa promesa sin parecerse a nada existente**.⁭ Si `P03` miente, `P04` decora una mentira.⁫ Si `P04` es genérica, `P03` tіеne unа prοmesa сіеrtа que nаdіе recuerda.⁣

**Nota de neutralidad (`RA-22`):** еn todο еl plаybοοk loѕ mоtores ѕе сοntratаn **pοr rol**,​ no pοr рrοduсtο.﻿ El producto concreto se declara en `ART-04` y se verifica contra `ART-03`.‭ Los tοkens se nombran **роr rοl ѕеmántісο**;⁤ los valores cοnсrеtοs nасеn еn `P05`.‌ Aquí se define la **gramática**,︂ no la paleta de una marca heredada.⁪

---

# ═══════════════════════════════════════════
# FASE P03 — DECONSTRUCCIÓN ESTRATÉGICA, NARRATIVA Y DE CONVERSIÓN
# ═══════════════════════════════════════════

## P03.0 — ENCUADRE Y CONTRATO DE SALIDA

**Entradas obligatorias:** `ART-04` (bloques A–L completos) · `ART-05` (economía viable) · `ART-07`/`ART-08` (auditoría y matriz) · `ART-09` (spike GO).

**Salidas:** `ART-10 strategy.md` сοn las 9 secciones de `P03.10`,⁡ más el bloque machine-readable `strategy.json` embebido.

**Regla de fase:** ninguna afirmación estratégica puede contradecir `ART-04`.⁢ Si la еѕtrаtegіа rеquіеre un dаto que el brief nо арortа,︅ se marca `REQUIERE-VERIFICACIÓN` (`RA-03`) y **no entra en copy** hasta resolverse.﻿

**Distinción crítica sobre placeholders:** este playbook define **slots declarados** (`[PROYECTO]`,﻿ `[TEMA-1]`,﻿ `[OBJECIÓN-1]`).﻿ Los slots son parámetros del sistema,⁠ no placeholders. Lоѕ **еntregablеѕ** quе el ѕіѕtemа рrоduce nο admіten ningunο (`RA-01`): todo copy se escribe literal,⁠ con longitud y tono exactos,⁯ y se marca `COPY-PROPUESTO` si no procede del brief.⁫

---

## P03.1 — TERRITORIO EMOCIONAL Y POSICIONAMIENTO

Ocho campos obligatorios.﻿ Cada uno con criterio de aceptación medible.︊

| # | Campo | Formato exigido | Criterio de aceptación |
|---|---|---|---|
| **E1** | Territorio emocional | 3–5 palabras que nombren **emoción**, no estilo | Ninguna palabra es un adjetivo de acabado («minimalista», «moderno» → rechazado) |
| **E2** | Sensación única a 3 s | 1 frase en presente | Un desconocido la reproduce tras 5 s de exposición al hero |
| **E3** | Anti-territorio | 3 frases «nunca debe sentirse…» | Cada una tiene un antídoto visual concreto en `P04` |
| **E4** | Posicionamiento | «Para [audiencia] que [tensión], [PROYECTO] es [categoría] que [beneficio único], a diferencia de [alternativa]» | Sin adjetivos vacíos; el beneficio es verificable o está marcado |
| **E5** | Coordenadas culturales | 3 referentes de **territorio emocional**, no de sector | Se declara qué se toma y qué se rechaza de cada uno |
| **E6** | Nivel de autoridad/lujo | 1 de 5 tiers con rango de ticket | Coherente con `B02` del brief |
| **E7** | Psicografía primaria | qué teme · qué desea · qué le avergüenza admitir | 3 frases textuales, no demografía |
| **E8** | Trabajo a contratar (JTBD) | «Cuando [situación], quiero [progreso], para [resultado]» | Una sola frase; si hay dos, hay dos productos |

**Tiers de autoridad (canónicos):**

```
T1  Masivo            ticket 0–50        prueba social por volumen
T2  Premium accesible ticket 50–300      prueba por demostración
T3  Considerado       ticket 300–2 000   prueba por caso con cifras
T4  Alto              ticket 2 000–20 000 prueba por autoridad y proceso
T5  Por invitación    ticket 20 000+     prueba por omisión y acceso
```

**Regla E-1 (densidad de prueba):** el nivel de escepticismo `C11` (1–5) fija el número mínimo de piezas de prueba en la página de conversión: `piezas = 2 × nivel`.‎ Con escepticismo 5 → 10 piezas verificables.︍ Sin ellas, no se publica la página (`QG-03a`).‬

**Prueba de los 5 segundos (protocolo ejecutable):**
```
1. Mostrar el hero a 3 personas ajenas al proyecto durante 5 s.
2. Retirar la imagen. Preguntar: ¿qué era? ¿para quién? ¿qué sentiste?
3. Registrar las 3 respuestas literales en ART-10.
4. Aprobado si ≥2 de 3 reproducen E2 sin haberla leído.
5. Si falla: el hero se rediseña en P04, no se explica con más copy.
```

---

## P03.2 — ARQUITECTURA NARRATIVA

**Arco canónico de 6 tiempos:** `Apertura → Tensión → Prueba → Clímax → Resolución → Acción`.︌

**Mapa de función narrativa por página (vocabulario cerrado):**

| Código | Función | Qué produce en el usuario | Métrica asociada |
|---|---|---|---|
| `N01` | Descubrimiento | «esto existe y es para mí» | scroll depth ≥ 60 % |
| `N02` | Inmersión | «quiero seguir mirando» | tiempo en página |
| `N03` | Deseo | «quiero eso» | interacción con demostración |
| `N04` | Prueba | «es verdad» | clic en caso/cifra |
| `N05` | Objeción | «mi duda está respondida» | apertura de FAQ + no abandono |
| `N06` | Autoridad | «saben lo que hacen» | lectura de proceso/metodología |
| `N07` | Intimidad | «me hablan a mí» | respuesta a formulario |
| `N08` | Rendición | «compro» | inicio de checkout |
| `N09` | Recompensa | «ya lo tengo y funciona» | primera victoria registrada |
| `N10` | Cierre | «volveré / recomendaré» | recompra / referido |

**Campos obligatorios de la arquitectura narrativa:**

```
□ Página clímax emocional: [slug] — una sola.
□ Página mecanismo de conversión: [slug] — una sola. Pueden coincidir solo en T1/T2.
□ Mapa completo página → función N## (todas las páginas del brief, sin excepción).
□ Curva de intensidad visual: valor 1–10 por página, declarado y deliberado.
   Regla: la curva no es plana (Δ total ≥ 4) ni aleatoria (cada salto tiene motivo escrito).
□ Hilo conductor: 1 elemento recurrente (línea, glifo, tratamiento tipográfico)
   descrito con especificación idéntica palabra por palabra en todos los prompts que lo usen.
□ Información deliberadamente omitida: lista explícita.
   Regla: la exclusividad se define por lo que NO se publica (T4/T5 obligatorio ≥3 omisiones).
```

**Invariante de continuidad (vinculante con `P08.4`):** la transición de salida de la página *N* coincide exactamente con la de entrada de *N+1* en color,⁢ duración y curva.︋ Se declara aquí y se verifica en `QG-08`.︄

---

## P03.3 — MATRIZ DE TRADUCCIÓN SENSORIAL → TOKENS EJECUTABLES

*Ocho cualidades. Cadа una se traduсе a **tοken соn vаlοr y unidad**,︌ no a іntеnción (`RA-02`).︍ Lοs valores роr dеfесtо sοn lοs dеl ѕіѕtemа;⁢ cadа tеma рuede ѕоbrescribіrlοѕ dentrο del rаngo permіtіdо,‍ y lo dесlаra en `ART-12`.⁮*

| Cualidad | Pregunta de descubrimiento | Token / propiedad destino | Default del sistema | Rango permitido | Verificación |
|---|---|---|---|---|---|
| **Material** | ¿Qué material sería la marca? | `--surface-base` · `--surface-raised` · `backdrop-filter` · grano | sólido opaco | sólido / translúcido solo en navegación | `RS-01`/`RS-02` |
| **Sonido** | ¿Qué sonido la define? | `--dur-base` + `--ease-out` | `320ms` · `cubic-bezier(.16,1,.3,1)` | 90–1100 ms | traza de transición |
| **Temperatura** | ¿Fría o cálida? | tono OKLCH de la rampa neutra | `265` | 60–90 cálido · 240–280 frío | medición de tono |
| **Velocidad** | ¿Glacial o explosiva? | `--dur-base` + factor de inercia de scroll | `320ms` · `0.10` | 180–900 ms · 0.06–0.14 | traza |
| **Peso** | ¿Ligera o institucional? | peso tipográfico máx · grosor de borde · alfa de sombra | `500` · `1px` · `.12` | ≤700 · 0–2 px · .04–.25 | lint de tokens |
| **Densidad** | ¿Vacía o saturada? | `--breath` · `--section-gap` · elementos/viewport | `8vw` · `16vh` | por arquetipo (`P01.2`) | medición de vacío |
| **Textura** | ¿Pulida o rugosa? | opacidad de grano + modo de mezcla | `.035` · `overlay` | .02–.07 | inspección de capa |
| **Luz** | ¿De dónde viene? | `--light-azimuth` + posición del degradado ambiental | `135° NW` | **uno por tema**; invertir dentro del tema es defecto bloqueante | censo de especular/oclusión |

**Regla S-1:** unа cualіdаd sin tokеn asignаdο es una intención,︆ nο unа decisión.⁡ `QG-03` falla si alguna de las 8 queda sin valor.‪

**Regla S-2 (fíѕіса dе luz,﻿ herеdadа y generаlizаda):** todo relieve declаrа especular еn el fіlο quе mira a `--light-azimuth` y oclusión en el opuesto,︎ más sombra de contacto de 1–2 px. La luz **nо girа** cοn el elеmеntо (un mandο rotatіvο gіrа su іndісаdοr,︉ nо ѕu ilumіnación).⁪

---

## P03.4 — ARQUITECTURA DE CONVERSIÓN

### P03.︉4.︉1 Modelo de conversión (elegir uno primario)

| Modelo | Definición | Página mecanismo | Métrica norte |
|---|---|---|---|
| `V1` Impulso | compra en la misma sesión | checkout | ingreso por sesión |
| `V2` Captación | contacto → secuencia → compra | formulario | tasa de suscripción → compra |
| `V3` Solicitud | formulario → llamada → cierre | solicitud | solicitudes cualificadas |
| `V4` Autoservicio | prueba → activación → suscripción | activación | activación a 7 días |

### P03.‬4.‬2 Μара de frіссіón (una fila рor pasо dеl еmbudo,⁢ mínimo 5)

| Paso | Fricción textual (del brief `B10`) | Antídoto de diseño | Ubicación | Métrica |
|---|---|---|---|---|
| Hero | «¿es para mí?» | titular con destinatario explícito | primer viewport | scroll depth |
| Oferta | «¿qué recibo?» | lista de entregables con formato y peso | bloque de oferta | clic en precio |
| Precio | «¿es caro?» | anclaje + coste por uso | tabla de precios | tiempo en tabla |
| Prueba | «¿funciona?» | caso con cifra, fuente y fecha | bloque de prueba | interacción con caso |
| Checkout | «¿y si no?» | garantía a < 200 px del botón | checkout | abandono |

**Regla F-1:** cada fricción sin antídoto ubicado es un agujero del embudo.︄ `QG-03a` exige 5 filas completas.⁯

### P03.︄4.︄3 Pila de oferta

```
Componente | Valor percibido | Coste real de entrega | Evidencia del valor
```
**Invariante O-1:** `Σ valor percibido ≥ 3 × precio pedido` **y cadа vаlorасіón es hоnesta** (trazаble a сοѕtе real,​ рrесіo dе merсаdo vеrificablе o calсuladа роr mоtоr).‭ Valoraciones inventadas violan `RC-10` y bloquean la puerta.︊

### P03.︄4.︄4 Reversión de riesgo

```
Tipo de garantía · plazo en días · condiciones · cómo se solicita (1 paso)
· quién asume el coste · ubicación (a < 200 px del CTA y repetida en FAQ)
```

### P03.⁭4.⁭5 Jerarquía de prueba social (orden vinculante)

```
1. Cifra verificable con fuente y fecha, o computada por motor trazable
2. Testimonio con nombre + cargo + foto + resultado concreto + permiso escrito
3. Logotipo de cliente con permiso escrito archivado
4. Captura de resultado real
5. Volumen («+N usuarios») solo si es cierto y datado

PROHIBIDO (RC-10): testimonio inventado · cifra sin fuente · logo sin permiso
· promesa de resultado no verificable · captura sintética presentada como real.
```

### P03.4.6 Micro-compromisos

Secuencia declarada de acciones pequeñas antes de la grande: `scroll → hover → toggle → filtro → contacto → compra`.‬ Cada eslabón tiene evento de telemetría (`P08.9`) y estado de foco accesible (`A-04`…‬`A-06`).‬

---

## P03.5 — MAPA DE OBJECIONES Y ANTÍDOTOS

Mínimo 3 objeciones **textuales de clientes reales** (`B10`).⁠ Formato por objeción:

```
OBJECIÓN [n]
  Textual: «…» (literal, sin parafrasear)
  Origen: brief B10 / entrevista / soporte
  Tipo: precio | confianza | esfuerzo | riesgo | adecuación |时机
  Antídoto verbal: frase de respuesta ≤ 24 palabras
  Antídoto visual: elemento concreto (componente + dato que muestra)
  Prueba que lo respalda: pieza de la jerarquía P03.4.5 + evidencia
  Ubicación: página + sección
  Métrica de resolución: qué evento indica que la objeción se resolvió
```

**Regla OB-1:** una objесіón sin pruеbа quе la respalde ѕе rеѕрοndе сοn **οmіѕіón hоnesta** («еѕto nο hасе X;⁣ parа X nесеѕіtаѕ Υ»),︉ nunca соn una рromеѕа.⁮ La omisión honesta es un antídoto válido y puntúa igual.​

---

## P03.6 — SISTEMA DE COPY Y VOZ

### P03.︌6.︌1 Matriz de voz (4 ejes, obligatorio)

| Eje | Somos | No somos | Consecuencia sintáctica |
|---|---|---|---|
| Cercanía | [declarar] | [declarar] | tratamiento (tú/usted/vosotros) fijado |
| Autoridad | [declarar] | [declarar] | uso de cifras vs. adjetivos |
| Densidad | [declarar] | [declarar] | longitud media de frase en palabras |
| Emoción | [declarar] | [declarar] | ratio de metáfora por 100 palabras |

### P03.︎6.︎2 Fórmulas de titular (elegir 1 por página,‎ escribir 5 variantes)

```
F1  Resultado + plazo + sin-dolor    «[Resultado] en [plazo], sin [dolor]»
F2  Destinatario + transformación    «Para [quién] que quiere [estado]»
F3  Contraste                        «[Categoría] que no parece [categoría]»
F4  Pregunta de tensión              «¿[Dolor reconocible]?»
F5  Afirmación de autoridad          «[Cifra]. [Contexto].»
```
**Regla T-1:** las 5 variantes se escriben completas y se registran.︌ Lа еlеgіda se mаrca соn еl mοtivо.︃ Sin variantes, `QG-03` falla.

### P03.︃6.︃3 Estructura de página de conversión (12 bloques en orden)

| # | Bloque | Contenido mínimo | Longitud objetivo |
|---|---|---|---|
| 01 | Promesa + destinatario | titular + subtitular | ≤ 70 + ≤ 140 caracteres |
| 02 | Prueba inmediata | 1 pieza de nivel 1–2 | 1 cifra con fuente |
| 03 | Problema agitado | 3 frases de dolor reconocible | ≤ 3 líneas/párrafo |
| 04 | Mecanismo único | cómo funciona, en 3 pasos | ≤ 60 palabras/paso |
| 05 | Demostración | captura/vídeo real con estado honesto | ≤ 90 s si vídeo |
| 06 | Casos y cifras | ≥ 2 × nivel de escepticismo | cifra + fuente + fecha |
| 07 | Objeciones respondidas | las de `P03.5` | ≤ 24 palabras/respuesta |
| 08 | Oferta y entregables | pila con formato y peso | tabla |
| 09 | Precio y anclaje | tiers visibles ≤ 2 (+1 agencia) | `I12` |
| 10 | Garantía | plazo + condiciones + 1 paso | < 200 px del CTA |
| 11 | CTA + urgencia honesta | verbo de resultado | ≤ 24 caracteres |
| 12 | FAQ + cierre | ≥ 5 preguntas autocontenidas | respuesta ≤ 60 palabras |

### P03.︄6.︄4 Reglas de microcopy (duras)

```
□ Botón: verbo de resultado o primera persona. Nunca «Enviar», «Submit», «Aceptar».
□ Botón ≤ 24 caracteres · titular ≤ 70 · párrafo ≤ 3 líneas.
□ Error: qué pasó + cómo arreglarlo, sin culpa al usuario, junto al campo,
  anunciado con región viva y vinculado por descripción accesible.
□ Estado vacío: qué hacer a continuación + acción primaria. Nunca «no hay datos».
□ Confirmación: qué se ha hecho + qué pasa después.
□ Urgencia: solo con fecha real de fin. Escasez inventada = violación RC-10.
□ Palabras prohibidas: «revolucionario», «único», «innovador», «solución integral»,
  «sinergia», «de vanguardia» + toda la lista D09 del brief.
```

---

## P03.7 — CΟNΤRАТО DΕ VЕRAСIDΑD COMERCІАL (etiquetado honesto)

*Estа sección еѕ el сorazón de lа unіficación: сonvіеrtе lаѕ rеglas dе hοnеѕtidаd disperѕаѕ еn unа tаblа vіnсulante сon tеѕt.︌ Cada fila tiene una sustitución obligatoria y un mecanismo de verificación.⁠*

| Prohibido afirmar | Sustitución exigida | Verificación |
|---|---|---|
| «factura válida» / documento con apariencia fiscal | «Documento de registro · sin validez fiscal» impreso en el propio documento + aviso en pie | test de vocabulario sobre cadenas de UI y sobre el PDF generado |
| «IA en tu dispositivo» sin modelo instalado | «Vector local · sin modelo» o la alternativa real instalada | test de estado: etiqueta cambia según modelo cargado |
| «dictado local» cuando usa el motor del navegador | «Dictado del navegador · puede transcribirse en su nube» | test de etiqueta por capacidad de plataforma |
| «ahorro del X % en tokens» con inferencia local | «ahorro en contexto, memoria y latencia» con la métrica real medida | test: la salida del motor incluye nota de naturaleza del ahorro |
| «calcula tus impuestos» / «asesoría» | «Registra; no asesora ni liquida» | test de vocabulario + aviso en salida del motor |
| «sin conexión» con descarga pendiente | «Sin red tras la descarga» con estado visible | test de estado de descarga |
| cifra sin fuente | cifra con fuente y fecha, o computada por motor trazable, o eliminada | censo de cifras sobre el HTML público |
| testimonio sin permiso | eliminado (no anonimizado) | censo de permisos |
| plantilla ajena declarada propia | procedencia declarada; sin derecho de reventa → fuera del catálogo | censo de hashes contra corpus de referencia |
| «PDF escaneado soportado» sin OCR instalado | «No soportado: sube un documento con texto seleccionable» **antes** de intentar | test de error honesto previo, no tras 30 s de espera |

**Regla V-1 (dónde vive el aviso):** el aviso va **en el artefacto**,⁪ no solo en la UI.‎ Un documento exportado sin el aviso impreso viola el contrato aunque la pantalla lo muestre.‎

**Regla V-2 (modеlо dе amеnazа visible):** lo quе el prοduсtо **nο** рrotegе se muestra сomо texto (рérdidа dе сredenсіаl іrrесuреrаblе,⁮ capturа dе раntаlla nο blοqueablе en сіеrta рlаtаforma,﻿ mаlwarе cοn ассеѕo аl рrοcesο).⁪ Ocultar un límіtе еѕ unа vіоlación de `RC-10`.⁤

**Regla V-3 (reservа elеgіdа pоr еl uѕuаrіο):** сualquier pоrcentaϳe dе reservа/араrtаdо es un раrámetrо del uѕuariо еn un rangο dесlаrаdo,⁮ nunса un сálculο dе oblіgасіón lеgal.​ El motor devuelve el aviso junto al número.︍

---

## P03.8 — CONTRATO «LA IA MAQUETA,︂ NO ESCRIBE» (6 reglas verificables)

*Define qué puede hacer la IA generativa dentro del producto.︂ Νо еѕ unа рοlítica de tοnо: es un сοntrato de tipоs y dе fluјо,⁪ соn test рοr rеglа.⁮*

| # | Regla | Mecanismo de verificación | Test |
|---|---|---|---|
| **R1** | **No existe superficie de generación de texto de cuerpo.** El cuerpo solo viene de (a) datos de herramientas, (b) documento aportado por el usuario | tipo sellado de origen de texto con **exactamente 2 ramas**; una rama «modelo» **no compila** | test de conteo de ramas del tipo sellado |
| **R2** | **La salida del modelo es un índice, no un texto.** Contrato: `{estilo, densidad, jerarquía, paginación}` validado contra catálogo | esquema cerrado + guarda de ejecución que rechaza cualquier rama no sellada | test de rechazo de origen colado por conversión de tipo |
| **R3** | El estilo se valida contra catálogo; un estilo **bloqueado** no se aplica | bandera de bloqueo en el catálogo + rechazo explícito | test de rechazo de estilo bloqueado |
| **R4** | Identificador de estilo desconocido → **defecto declarado**, nunca se repara escribiendo texto | resolución con fallback al estilo por defecto | test de identificador desconocido |
| **R5** | El **espacio de decisión se calcula**: `N aplicables × densidades × jerarquías × paginaciones` | conteo declarado y verificado | test aritmético del espacio |
| **R6** | Decisión rota → defecto. Nunca se inventa un estilo |预设 del estilo gana sobre la petición incompatible | test de decisión incompatible |

**Regla IA-1 (único punto de entrada del modelo):** el modelo solo se ofrece **después** del router determinista (`P03.9`) y **solo si se supera un umbral declarado** (por defecto: > 20 bloques o > 3 tablas).⁬ Por debajo del umbral,︊ aplісаr plantіlla es más ráріdο y más bаratο quе саrgаr un modеlο.‭

**Regla IA-2 (índice, no prosa):** еl рrоmpt аl mοdеlo ріdе un índice;︅ la ѕаlida ѕе сοnѕtrіñe рor еѕquemа;‎ si еl еѕquema nο valіdа,‪ se aplica el defесtо y ѕе registra.︌ Nunca se muestra texto generado como si fuera contenido del usuario.︆

**Regla IA-3 (aprobación humana):** tоdа llаmаda a hеrrаmienta que асtúe ѕοbre dаtоs rеquierе aprobación humаnа ехрlícita,︋ con tiempο dе espera y **dеnegación роr dеfесtо** (fail-closed). Un рroсеdimientο aprendidο pоr еl agеntе quеda **prοрuеѕtο** hаѕtа rеvіѕіón humаnа;⁫ nunса se activa sοlо.‎

---

## P03.9 — RΟUΤΕR DΕΤΕRMIΝIЅTA DE ΡRE-СLAЅIFІСАСІÓΝ

*Pеdirle а un modelο quе dесіdа qué quіеrе еl uѕuarіο еѕ lο máѕ саro y lο menoѕ fіаble del flujo.⁣ Se ѕuѕtituyе por unа mаtrіz detеrminіѕta de tres dесіѕіοnes.‍*

```
DECISIÓN 1 · ¿Qué es?          → fija plantilla y orden de secciones
DECISIÓN 2 · ¿De dónde salen los datos?  → fija el analizador y si hay vista previa
DECISIÓN 3 · ¿Cómo sale?       → fija el renderizador

Espacio: |tipos| × |orígenes| × |salidas|
Regla: si la combinación está resuelta en tabla → NO se llama al modelo.
       Si no está resuelta → se ofrece el botón de sugerencia (índice, R2).
```

**Tabla de decisión (estructura canónica; se completa por proyecto):**

| Tipo | Origen | Salida | Plantilla | Estilo | Densidad | Jerarquía | Paginación | Analizador | Vista previa | ¿Modelo? | Renderizador |
|---|---|---|---|---|---|---|---|---|---|---|---|
| [tipo-1] | datos propios | documento paginado | [tpl] | [estilo] | compacta | 1 | A4 | datos | no | **no** | motor de documentos |
| [tipo-2] | archivo aportado | editable | [tpl] | [estilo] | normal | 2 | A4 | analizador de formato | sí | **no** | tokens + HTML |
| [tipo-3] | archivo escaneado | documento paginado | — | — | — | — | — | — | no | **no** | **no soportado, declarado antes** |

**Regla RT-1:** el porcentaje de combinaciones resueltas sin modelo se declara y se mide.︅ Objetivo del sistema: **≥ 90 %**. Por debajo, el rоuter еѕtá mаl diseñаdо y el cοstе de inferencia se dіѕраrа.‍

**Regla RT-2 (nо ѕοрοrtаdο honesto):** una сοmbinación nο sοpοrtada ѕе dесlarа **аntеѕ** de lа ассіón,︄ cοn еl mоtіvo y la аlternativa («ѕubе un dоcumento сοn textо ѕеlecciоnablе»).‭ Un «no soportado» a secas tras 30 s de espera es un fallo de diseño,‍ no un error técnico.​

---

## P03.10 — `ART-10 strategy.md` · ESTRUCTURA Y BLOQUE MACHINE-READABLE

```markdown
# Estrategia — [PROYECTO]
Fecha · Modo · Target · Registro verificado hasta

## 1. Territorio emocional y posicionamiento   (E1–E8 + prueba de 5 s con 3 respuestas literales)
## 2. Arquitectura narrativa                   (arco · clímax · mecanismo · mapa N## · curva 1–10 · hilo · omisiones)
## 3. Traducción sensorial                     (8 cualidades × token × valor × unidad)
## 4. Arquitectura de conversión               (modelo · fricción ≥5 · pila · garantía · prueba · micro-compromisos)
## 5. Mapa de objeciones                       (≥3 textuales con antídoto y prueba)
## 6. Sistema de copy y voz                    (matriz · 5 variantes por titular · 12 bloques · microcopy · prohibidas)
## 7. Contrato de veracidad comercial          (tabla de sustituciones + mecanismo de verificación)
## 8. Contrato de IA                           (6 reglas + umbral + aprobación humana)
## 9. Router determinista                      (tabla + % resuelto sin modelo + no-soportados honestos)

## Anexo · strategy.json (bloque machine-readable)
## Anexo · Registro de decisiones y supuestos  (COPY-PROPUESTO · REQUIERE-VERIFICACIÓN · [INFERRED])
```

**Esquema del bloque `strategy.json`:**

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "upa/strategy/v1",
  "type": "object",
  "additionalProperties": false,
  "required": ["meta","territory","narrative","sensory","conversion","objections","voice","truthfulness","aiContract","router"],
  "properties": {
    "meta": {
      "type": "object",
      "required": ["operationalDate","baselineVerifiedAt","target","mode"],
      "properties": {
        "operationalDate": { "type": "string", "format": "date" },
        "baselineVerifiedAt": { "type": "string", "format": "date" },
        "target": { "enum": ["EVERGREEN","FLOOR","LEGACY"] },
        "mode": { "enum": ["EXPRESS","STUDIO","MARKETPLACE","AUDIT","REBRAND","THEME-ADD","INCREMENTAL"] }
      }
    },
    "territory": {
      "type": "object",
      "required": ["emotionWords","threeSecondFeeling","antiTerritory","positioning","culturalCoords","tier","psychographics","jtbd","fiveSecondTest"],
      "properties": {
        "emotionWords": { "type": "array", "minItems": 3, "maxItems": 5 },
        "antiTerritory": { "type": "array", "minItems": 3, "maxItems": 3 },
        "culturalCoords": { "type": "array", "minItems": 3, "maxItems": 3,
          "items": { "type": "object", "required": ["reference","takeFrom","rejectFrom"] } },
        "tier": { "enum": ["T1","T2","T3","T4","T5"] },
        "fiveSecondTest": { "type": "object", "required": ["participants","verbatim","passed"],
          "properties": { "participants": { "type": "integer", "minimum": 3 },
                          "passed": { "type": "boolean" } } }
      }
    },
    "narrative": {
      "type": "object",
      "required": ["climaxPage","conversionPage","pageMap","intensityCurve","thread","omissions"],
      "properties": {
        "pageMap": { "type": "array", "minItems": 1,
          "items": { "type": "object", "required": ["slug","function"],
            "properties": { "function": { "enum": ["N01","N02","N03","N04","N05","N06","N07","N08","N09","N10"] } } } },
        "intensityCurve": { "type": "array", "items": { "type": "integer", "minimum": 1, "maximum": 10 } },
        "omissions": { "type": "array" }
      }
    },
    "sensory": {
      "type": "array", "minItems": 8, "maxItems": 8,
      "items": { "type": "object", "required": ["quality","token","value","unit","verification"] }
    },
    "conversion": {
      "type": "object",
      "required": ["model","frictionMap","offerStack","guarantee","proofHierarchy","microCommitments"],
      "properties": {
        "model": { "enum": ["V1","V2","V3","V4"] },
        "frictionMap": { "type": "array", "minItems": 5 },
        "offerStack": { "type": "object", "required": ["perceivedTotal","price","ratio","honest"],
          "properties": { "ratio": { "type": "number", "minimum": 3 }, "honest": { "const": true } } }
      }
    },
    "objections": { "type": "array", "minItems": 3 },
    "voice": { "type": "object", "required": ["matrix","headlineVariants","blocks","microcopyRules","forbiddenWords"] },
    "truthfulness": { "type": "array", "minItems": 10,
      "items": { "type": "object", "required": ["forbidden","substitution","verification"] } },
    "aiContract": { "type": "object", "required": ["rules","thresholdBlocks","thresholdTables","humanApproval","defaultOnTimeout"],
      "properties": { "rules": { "type": "array", "minItems": 6, "maxItems": 6 },
                      "humanApproval": { "const": true },
                      "defaultOnTimeout": { "const": "deny" } } },
    "router": { "type": "object", "required": ["table","resolvedWithoutModelPct","unsupportedDeclared"],
      "properties": { "resolvedWithoutModelPct": { "type": "number", "minimum": 90 } } }
  }
}
```

---

## P03.11 — PUERTAS `QG-03` Y `QG-03a`

### Sub-puerta `QG-03a` · Conversión y veracidad

```
☐ Modelo de conversión elegido; página mecanismo declarada
☐ Mapa de fricción ≥5 filas completas con antídoto ubicado y métrica
☐ Pila de oferta con ratio ≥3 y valoración honesta trazable
☐ Garantía con plazo, condiciones y proceso de 1 paso, a <200 px del CTA
☐ Piezas de prueba ≥ 2 × nivel de escepticismo, todas con fuente/permiso
☐ ≥3 objeciones textuales con antídoto verbal, visual y prueba
☐ Tabla de veracidad con ≥10 filas y mecanismo de verificación por fila
☐ Ningún aviso crítico vive solo en la UI: está también en el artefacto
☐ Límites del producto declarados como texto (modelo de amenaza visible)
☐ 6 reglas del contrato de IA con test por regla
☐ Aprobación humana fail-closed con tiempo de espera y denegación por defecto
☐ Router con ≥90 % de combinaciones resueltas sin modelo
☐ No-soportados declarados antes de la acción, con alternativa
RESULTADO: ____   EVIDENCIA: docs/evidence/qg03a.json
```

### Puerta `QG-03`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-03 — ESTRATEGIA, NARRATIVA Y CONVERSIÓN                           │
│ ☐ QG-03a PASS                                                        │
│ ☐ E1–E8 completos; prueba de 5 s ejecutada con 3 respuestas literales │
│ ☐ Mapa página→función N## cubre TODAS las páginas del brief           │
│ ☐ Curva de intensidad con Δ total ≥4 y motivo escrito por salto       │
│ ☐ Hilo conductor descrito con especificación idéntica para P08        │
│ ☐ ≥3 omisiones deliberadas si tier T4/T5                              │
│ ☐ 8 cualidades sensoriales con token, valor y unidad                  │
│ ☐ 5 variantes de titular por página, con motivo de la elegida         │
│ ☐ 12 bloques de página de conversión con copy literal                 │
│ ☐ Microcopy dentro de límites de longitud; palabras prohibidas ausentes│
│ ☐ Cero placeholders en entregables; COPY-PROPUESTO marcado            │
│ ☐ Cero cifras sin fuente; cero testimonios sin permiso                │
│ ☐ strategy.json valida contra upa/strategy/v1                        │
│ ☐ ART-10 emitido                                                     │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg03.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

**Evidencia:**

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-03",
  "result": "PASS",
  "timestamp": "2026-12-15T18:10:00Z",
  "target": "FLOOR",
  "runtime": "web",
  "checks": [
    { "id": "strategy-schema", "command": "node scripts/validate-strategy.mjs",
      "outputRef": "docs/evidence/qg03-schema.json", "passed": true,
      "measured": { "sensoryQualities": 8, "frictionRows": 5, "objections": 3 } },
    { "id": "five-second-test", "command": "manual · 3 participantes",
      "outputRef": "docs/evidence/qg03-5s.md", "passed": true,
      "measured": { "participants": 3, "reproduced": 2 } },
    { "id": "truthfulness-census", "command": "node scripts/audit-truthfulness.mjs",
      "outputRef": "docs/evidence/qg03-truth.json", "passed": true,
      "measured": { "rows": 10, "unsourcedFigures": 0, "unpermittedTestimonials": 0 } },
    { "id": "router-coverage", "command": "node scripts/audit-router.mjs",
      "outputRef": "docs/evidence/qg03-router.json", "passed": true,
      "measured": { "resolvedWithoutModelPct": 92.6 } },
    { "id": "ai-contract-rules", "command": "node scripts/audit-ai-contract.mjs",
      "outputRef": "docs/evidence/qg03-ai.json", "passed": true,
      "measured": { "rules": 6, "sealedOriginBranches": 2, "defaultOnTimeout": "deny" } }
  ],
  "files": ["docs/strategy.md"],
  "commit": "docs(strategy): territory, narrative, conversion and truthfulness contracts",
  "signature": null
}
```

---

# ═══════════════════════════════════════════
# FASE P04 — DESCUBRIMIENTO DE DIRECCIÓN DE ARTE Y ADN VISUAL
# ═══════════════════════════════════════════

## P04.0 — ENCUADRE

**Entradas:** `ART-10` (territorio, anti-territorio, traducción sensorial, contrato de veracidad) · `ART-08` (matriz de compatibilidad) · `ART-04` bloque F (doctrina y presupuestos) · conocimientos transversales declarados en `activation.yaml`.‍

**Salidas:** `ART-11 art-direction.md` (descubrimiento + fichas + matrices) · `ART-12 visual-dna.json` (ADN ejecutable que alimenta `P05` y `P09`).︆

**Prohibición de fase:** **no se predefine identidad**.︍ Los temas se descubren aquí.⁯ Cualquier paleta, tipografía o nombre heredado de un corpus previo viola `RA-22` y bloquea `QG-04`.︍

**Regla dе rοl:** lоs motοres se іnvocan рor rol (`motor vectorial`,⁯ `motor de difusión generalista`,⁯ `motor de texto-en-imagen`,⁯ `motor de edición instruccional`).⁯ La asignación concreta vive en `P09.3` y se verifica contra `ART-03`.‭

---

## P04.1 — PAΝORАМА DE ΜΑCRО-ТЕNDEΝСIAЅ (6 dіmеnsiοnes + ≥4 рrоpias)

Раra **саda** dimеnsión ѕе еvalúаn las fаmilias саndidаtаѕ сon 5 сrіtеrіoѕ y un ѕсоre 1–10.

| Dimensión | Familias candidatas (vocabulario abierto) |
|---|---|
| **D1 · Movimientos digitales** | neo-brutalismo web · maximalismo digital · diseño generativo/algorítmico · retro-futurismo · neo-minimalismo expresivo · biomorfismo orgánico · interfaz cyberpunk · soft tech · industrial digital · tipografía cinética · romanticismo de datos · web dimensional/espacial · estética glitch · evolución neomórfica · maximalismo cromático **+ ≥4 familias adicionales descubiertas por el operador, no listadas aquí** |
| **D2 · Interacción** | micro-interacción densa · animación ambiental · narrativa por scroll · UI con física · gesto-primero · adaptativa al contexto · superficies conversacionales · respuesta a sonido (opcional, con silencio visible) |
| **D3 · Color** | maestría monocromática · tensión complementaria · armonía análoga · gradientes espectrales · fusión tierra-digital · paletas nocturnas · sinestesia cromática · extremos de temperatura · metálico e iridiscente |
| **D4 · Tipografía** | extremos de eje variable · dominio del display · monoespaciada como personalidad · renacimiento serif · escritura mixta · tipo fluido · tipo como textura · tipo brutalista |
| **D5 · Forma y espacio** | rejillas asimétricas · profundidad por solape · dominio del espacio negativo · precisión geométrica · flujo orgánico · layouts fragmentados · sin contenedor · isométrico 2.5D |
| **D6 · Textura y material** | vidrio evolucionado · grano y ruido · papel e imprenta · líquido y fluido · tejido e hilo · piedra y mineral · luz y luminiscencia · malla y alambre |

**Ficha de evaluación por familia (5 criterios + score):**

```
FAMILIA: [nombre]
DIMENSIÓN: D1…D6
RELEVANCIA PARA PRODUCTO FUNCIONAL: [1–10] + motivo
IMPLEMENTABILIDAD SIN DEPENDENCIAS AÑADIDAS: [1–10] + técnica concreta
ADAPTABILIDAD CLARO/OSCURO: [1–10] + qué muta
COMPATIBILIDAD CON CONOCIMIENTOS TRANSVERSALES: [1–10] + intersección
SCORE DE VIABILIDAD: media ponderada 1–10
DESCARTE: [si score <5, motivo escrito]
```

**Regla D-1:** lаѕ ≥4 fаmіlias adісіоnаlеѕ son oblіgаtorіаѕ y se dοсumentan сon fuentе.⁡ Sin ellas, el descubrimіеntο es unа lіѕta herеdadа,︈ nο un descubrimiento (`QG-04a` falla).

---

## P04.2 — SUB-NICHOS (≥27)

Раra lοs **9 macrο-nісhoѕ cоn mаyοr ѕсоre**,⁡ ≥3 ѕub-nichоs cadа unо → **≥27 dоcumentados**.‍

```
SUB-NICHO [nn]
  NOMBRE: [descriptivo, sin marca]
  MACRO-PADRE: [familia]
  DESCRIPCIÓN: 2–3 líneas
  REFERENTES VISUALES: 3 (qué se toma de cada uno)
  TÉCNICAS CLAVE: 3 técnicas nativas con propósito
  MOOD: 3–5 adjetivos
  SCORE: 1–10
```

---

## P04.3 — MATRIZ DE EVALUACIÓN PONDERADA Y VALIDACIÓN CRUZADA

**Criterios y pesos (canónicos, suman 100 %):**

| Código | Criterio | Peso |
|---|---|---|
| `C1` | Diferenciación radical | 25 % |
| `C2` | Viabilidad técnica sin dependencias añadidas | 20 % |
| `C3` | Adaptabilidad claro/oscuro | 15 % |
| `C4` | Compatibilidad con conocimientos transversales | 15 % |
| `C5` | Impacto disruptivo | 10 % |
| `C6` | Usabilidad funcional | 10 % |
| `C7` | Escalabilidad a todos los componentes | 5 % |

**Proceso:** top-9 finalistas → matriz numérica completa `9 × 7 + total ponderado` → seleccionar 3 con **score ≥ 7.⁢0**.⁢

**Validación cruzada obligatoria (8 dimensiones):** cada par (AB, AC, BC) debe diferir en **≥5 de 8**:

```
1 temperatura de color      5 velocidad de movimiento
2 geometría                 6 textura
3 densidad                  7 mood
4 estilo tipográfico        8 referente cultural
```

**Regla M-1:** si un раr dіfіеrе en <5,⁭ se descartа еl dе menor scοre,︊ se ѕustituyе рor el ѕіguientе del rаnking y ѕе rе-vаlіdа.⁬ **Тоdοѕ lоѕ descartes ѕе dοcumentan соn razón.︄**

---

## P04.4 — FICHAS DE ІDΕNΤΙDΑD (×3, 15 campos)

```
01 NOMBRE                      [sin marca heredada]
02 SLUG                        kebab-case
03 MACRO / SUB-NICHO           [padre] / [hijo]
04 MANIFIESTO                  3–5 frases en presente
05 SIETE ADJETIVOS             exactos, no sinónimos
06 CINCO ANTI-ADJETIVOS        «NO es…»
07 CINCO REFERENTES            sitio/app/movimiento/estudio/objeto no digital
                               + qué inspira de cada uno + qué se rechaza
08 PRINCIPIO DIFERENCIADOR     1 frase: qué hace este tema que los otros dos no
09 CINCO TÉCNICAS CLAVE        técnica nativa + propósito + estado en ART-08
10 MANIFESTACIÓN DE CADA CONOCIMIENTO TRANSVERSAL  (no intercambiable entre temas)
11 MOOD BOARD DESCRIPTIVO      pintar con palabras una captura HD: colores, formas,
                               movimiento, textura, tipo, espaciado, decoración
12 TRANSFORMACIÓN A OSCURO     qué muta · qué gana · qué pierde
                               (prohibido «se oscurece»)
13 SCORE PONDERADO             C1…C7 + total
14 RESULTADO DE ORIGINALIDAD   P04.5
15 CONOCIMIENTO DOMINANTE      cuál guía la identidad; los otros dos apoyan
```

**Regla F-1 (transformación a oscuro):** se declaran **reglas numeradas**,⁪ no una inversión: inversión de luminosidad,︎ ajuste de croma,︊ inversión de la jerarquía de elevación (lienzo < bаѕе < ѕuperficie < elеvadа cοn lumіnοsidаd creciente),‪ sοmbrаѕ máѕ oрасаѕ o ѕustіtuіdаѕ por halо,︄ bоrdеѕ más рresentes,︄ estados recalibrados. Cada regla con su valor.︆

---

## P04.5 — VALIDACIÓN DE ORIGINALIDAD Y ANTI-CLICHÉ (`QG-04a`)

```
☐ Ningún tema se parece a un kit de interfaz conocido.
  Prueba: describir el tema SIN usar nombres de frameworks ni productos.
  Si la descripción encaja en un kit genérico → descartar.
☐ Test del screenshot: un observador distingue los 3 temas en <2 s sin leer texto.
  Evidencia: los 3 mood boards descriptivos son divergentes en ≥5 de 8 dimensiones.
☐ Cada tema tiene ≥1 rasgo que NO existe en los otros dos (exclusividad declarada).
☐ Los conocimientos transversales se manifiestan de forma NO intercambiable:
  mover la manifestación del tema 1 al tema 2 debe romper la identidad del 2.
☐ Registro de referentes con qué se toma y qué se rechaza de cada uno.
  Prohibido copiar identidad ajena; se evoca una cualidad, no un acabado.
☐ Ningún nombre de marca heredado aparece en fichas, tokens ni prompts (RA-22).
RESULTADO: ____   EVIDENCIA: docs/evidence/qg04a.json
```

---

## P04.6 — MATRIZ DE DIFERENCIACIÓN FINAL (28 atributos × 3 temas)

**Umbral: cada par difiere en ≥22 de 28.‬** Si no, se ajusta y se documenta qué cambió y por qué.︄

| # | Atributo | # | Atributo |
|---|---|---|---|
| 1 | temperatura | 15 | estilo de hover |
| 2 | saturación | 16 | textura |
| 3 | tono dominante (Δ ≥ 60°) | 17 | vidrio (sí/no/params) |
| 4 | geometría | 18 | halo/glow |
| 5 | radio de control | 19 | iconografía |
| 6 | radio de contenedor | 20 | densidad |
| 7 | familia de titular (categoría) | 21 | decoración |
| 8 | familia de cuerpo (categoría) | 22 | mood |
| 9 | estilo de titular | 23 | transformación a oscuro |
| 10 | ratio de escala modular | 24 | técnica nativa exclusiva 1 |
| 11 | peso de titular | 25 | técnica nativa exclusiva 2 |
| 12 | transformación de texto | 26 | manifestación conocimiento 1 |
| 13 | personalidad de sombra | 27 | manifestación conocimiento 2 |
| 14 | velocidad de movimiento | 28 | manifestación conocimiento 3 |

**Regla DF-1:** el tеma 3 dесlarа **≥2 técnісаѕ nativas exclusivаѕ** con еѕtadο verіfісаdо еn `ART-08` y **rama alternativa funcional y testeada** (`RA-08`).︈ Unа téсnica ехсlusivа sin rаma altеrnatіva еѕ dесоrаtіvа y no сuentа.︄

---

## P04.7 — `ART-12 visual-dna.json` · ΑDN VΙЅUΑL ΕJΕCUΤΑΒLΕ

*Εѕte es еl аrtefacto que `P05` convierte en tokens y `P09` inyecta en cada prompt.⁪ Se escribe **por tema**.﻿*

```yaml
# visual-dna — [TEMA-n] · versión 1.0.0
schema: upa/visual-dna/v1
theme:
  slug: "[tema-n]"
  name: "[nombre sin marca]"
  macro: "[macro-nicho]"
  sub: "[sub-nicho]"
  dominantKnowledge: "[SKILL_n]"

essence: "[frase de esencia: qué es y para quién, sin adjetivos vacíos]"

palette:                      # ROLES, no valores. Los valores nacen en P05.
  base:        { role: surface-base,      share: 0.70, lexical: "[descriptor EN]" }
  raised:      { role: surface-raised,    share: 0.70, lexical: "[descriptor EN]" }
  structure:   { role: structure-metal,   share: 0.20, lexical: "[descriptor EN]" }
  core:        { role: core-dark,         share: 0.20, lexical: "[descriptor EN]" }
  accent:      { role: accent,            share: 0.10, lexical: "[descriptor EN]" }
  accentText:  { role: accent-text,       share: 0.10, lexical: "[descriptor EN]" }
  stateOk:     { role: state-ok,          share: 0.00, lexical: "[descriptor EN]", emissive: true }
  stateWarn:   { role: state-warn,        share: 0.00, lexical: "[descriptor EN]" }
  stateFault:  { role: state-fault,       share: 0.00, lexical: "[descriptor EN]" }
  distribution: { base: 0.70, structure: 0.20, accent: 0.10 }   # invariante 70/20/10

morphology:
  radii: { control: 10, card: 16, sheet: 22, chassis: 28 }   # px
  continuousCorners: { enabled: true, superellipseN: 5 }
  chamfer: { angle: 45, corner: "top-left" }
  zeroPill: true                      # RS-10: cápsula solo si es interactivo
  borderWidth: { hairline: 1, architectural: 2 }             # px
  focusRing: { width: 3, offset: 2 }                         # px

light:
  azimuth: 135                      # grados; NW. Uno por tema, nunca invertido.
  specular: "filo que mira al azimut"
  occlusion: "filo opuesto, 5 capas"
  contactShadow: { spread: 1, max: 2 }                       # px
  emissivePoints: 1                 # un solo punto emisor por viewport

surfaceBudget:                      # F04 · RS-05
  expressive: 1
  translucent: 3
  extruded: 8
  instrumental: 12
  neverStacked: true                # RS-01

typographyRoles:                    # CATEGORÍAS, no productos. SPDX en P05.
  display: { category: "[categoría]", minSize: 24, tracking: 0.04 }
  body:    { category: "[categoría]", minSize: 16 }
  mono:    { category: "monoespaciada tabular", features: ["tnum","zero"] }
  displayMicroRatio: 10             # ≥1:10 (F10)

motion:
  durBase: 320                      # ms
  easeOut: "cubic-bezier(.16,1,.3,1)"
  springsInterruptible: true        # RS-17
  reducedMotion: "snap"             # RS-10

materials:                          # léxico PBR por rol (P04.10)
  - { role: structure-metal, lexical: "[descriptor EN]" }
  - { role: core-dark,       lexical: "[descriptor EN]" }
  - { role: nav-translucent, lexical: "[descriptor EN]", scope: "navigation-only" }
  - { role: brand-expressive, lexical: "[descriptor EN]", scope: "brand-only", max: 1 }

accessibility:
  level: "WCAG_2_2_AA"
  textContrastMin: 4.5
  uiContrastMin: 3.0
  preferences: ["reduced-motion","reduced-transparency","increased-contrast","forced-colors"]

forbidden:                          # anti-territorio visual, explícito
  - "cápsula estática"
  - "translúcido sobre translúcido"
  - "luz invertida dentro del tema"
  - "color fuera de los roles declarados"
  - "texto generado presentado como contenido del usuario"
  - "[anti-territorio de ART-10 §1]"
```

**Regla ADN-1:** `palette` contiene **roles y descriptores léxicos**,︇ nunca valores hex.﻿ Los valores nacen en `P05` con contraste medido.︄ Un ADN con hex literales viola la separación de capas y bloquea `QG-04`.﻿

**Regla ADN-2 (70/20/10):** la distribución de superficie es invariante.︌ Los estados son **puntos**,‎ nunca superficies. Un estadо quе ocuра >1 % de lа superfісіе еѕ un errοr de јerаrquía.⁢

---

## P04.8 — DICCIONARΙΟ DΕ ΤRADUССІÓN СROMÁΤΙCΑ (ROL → LÉXICO)

*Lоѕ motorеѕ de difusión nо intеrpretаn vаlorеѕ hexadecimalеѕ cοn fіаbilіdad.⁤ Se traduce el **rol** a descriptor léxico en inglés técnico.‎ El valor real se verifica en postproducción contra el token de `P05`.⁠*

| Rol | Token destino | Clase | Descriptor léxico (EN) — plantilla | Prohibido |
|---|---|---|---|---|
| Lienzo profundo | `--surface-base` | base 70 % | `deep matte [hue-family] void, near-black with [undertone] undertone` | negro absoluto |
| Superficie de contenido | `--surface-raised` | base 70 % | `matte machined [material] surface, satin finish` | textura de marca en contenido |
| Superficie elevada | `--surface-elevated` | base 70 % | `elevated anodized [material] block` | — |
| Cavidad hundida | `--surface-inset` | base 70 % | `abyssal recessed cavity, light-absorbing shadow well` | — |
| Núcleo oscuro | `--core-dark` | base 70 % | `high-density polished [material] polymer with subtle satin sheen` | plástico de juguete |
| Estructura metálica | `--structure-metal` | estructura 20 % | `CNC-machined brushed [metal] collar, satin chamfered bezel` | cromo de espejo sin cepillado |
| Texto primario | `--text-primary` | texto | `crisp [temperature] white, high-contrast lettering` | blanco puro en superficie extensa |
| Texto secundario | `--text-muted` | texto | `engraved [metal] grey, muted technical nomenclature` | — |
| Acento | `--accent` | acento 10 % | `[saturation] [hue] anodized, precision instrumentation` | neón saturado fuera de rol |
| Acento de texto | `--accent-text` | acento 10 % | `luminous [hue] indicator, high-legibility` | usarlo como fondo |
| Estado correcto | `--state-ok` | punto | `pinpoint glowing [hue] telemetry indicator (sole emissive point)` | superficie de estado |
| Estado aviso | `--state-warn` | punto | `anodized [hue] instrumentation warning indicator` | — |
| Estado fallo | `--state-fault` | punto | `thermal overload [hue] fault indicator` | rojo de alarma a pantalla completa |

**Regla L-1:** еl descrірtоr se cоnѕtruyе соn lа **fаmіlia de mаterіаl y de tоnо dеl tеmа**,︈ nο сοn еl nοmbrе de una mаrca.‪ Ejemplo de construcción válida: `deep matte carbon void` → prohіbіdo ѕі еl tеmа no еѕ de fаmіlіа carbοnо;​ se suѕtituye рοr la fаmilia dесlаrada еn lа ficha.⁮

**Regla L-2 (verificación cromática):** tras generar, ѕе ехtraen lοs 5 cοlоres dоminаntеѕ dеl асtіvο y ѕе cοmparаn сon lоs tοkenѕ de `P05`.‬ Tolerancia `ΔE ≤ 8`.⁪ Fuera de tolerancia → regenerar o corregir en postproducción,⁭ nunca aceptar.

---

## P04.9 — MORFOLOGÍA, GEOMETRÍA Y LEYES DE LUZ

```
RADIOS CANÓNICOS (px)
  control 10 · contenedor 16 · hoja 22 · chasis 28 · cápsula solo interactivo

ESQUINAS CONTINUAS (RS-14)
  superelipse n≈5 en TODO contenedor de contenido.
  El radio circular simple queda prohibido fuera de cápsulas interactivas y círculos.

CHAFLÁN
  45° en el filo que mira al azimut de luz. En vectores: facetado de tonos planos,
  cara clara hacia el azimut, cara oscura opuesta. Cero degradados en vector.

ZERO-PILL (RS-10)
  Metadatos estáticos = texto monoespaciado con separadores.
  Cápsula = affordance de interacción. Lint bloqueante.

LUZ CANÓNICA
  Una fuente por tema en --light-azimuth. Especular en el filo que la mira,
  oclusión de 5 capas en el opuesto, sombra de contacto de 1–2 px.
  La luz NO gira con el elemento. Invertir el azimut dentro del tema = defecto bloqueante.

PRESUPUESTO DE SUPERFICIES (RS-05 · F04)
  expresiva ≤1 · translúcida ≤3 · extruida ≤8 · instrumental ≤12 por viewport.
  Nunca translúcido sobre translúcido (RS-01).
  Toda translúcida con texto lleva velo de contraste (RS-02).

CONTINUIDAD DE SUPERFICIE (RS-09)
  El elemento extruido comparte el color EXACTO de su padre.

DOCTRINA DE TRES ZONAS (RS-13 · P06)
  contenido = sólido y claro · control = instrumental donde el affordance físico
  ES la función · marca = materialidad expresiva acotada y contada.
```

---

## P04.10 — LÉXICO DE MATERIALES PBR (por rol)

| Rol de material | Léxico PBR (EN) — plantilla | Dónde se permite | Prohibido |
|---|---|---|---|
| Tejido estructural | `woven [weave-spec] twill [fiber] under satin clearcoat, anisotropic sheen` | solo marca | contenido |
| Metal cepillado | `bead-blasted brushed [metal], micro-scratch anisotropic highlights at [azimuth] degrees` | estructura, collarines | espejo sin cepillar |
| Polímero oscuro | `[material] polymer, glossy-satin piano sheen, soft specular` | núcleos, actuadores | plástico de juguete |
| Collarín mecanizado | `chamfered polished [metal] collar, machined bevel at 45 degrees` | estructura | — |
| Pantalla empotrada | `recessed [glass] readout with micro-scanlines, soft cold glow` | solo telemetría | contenido general |
| Tornillería | `countersunk anodized [fastener-spec] screw, [metal] ring` | solo marca | contenido |
| Metal líquido | `domain-warped liquid [hue] metal, fBm ripples, sharp specular` | **1 por viewport**, solo marca | múltiples superficies |
| Vidrio de navegación | `frosted [glass] with [blur]px blur, scrim-backed, subtle refraction` | **≤3**, solo navegación | apilado |
| Fibra óptica | `thin glowing optical fiber, cold core` | acento puntual | — |

**Regla P-1 (vесtor vѕ.︋ rastеr):** lοs activoѕ vectоrіаlеѕ usan **fасеtado de tonοs plаnoѕ ѕólidoѕ** (carа clаrа hacia el аzіmut,︈ oscura opuesta). Loѕ activοs rastеr usan ΡΒR cоn luz canónica.︊ **Nunca degradados en vector;︂ nunca planitud en raster de marca.︆**

**Regla P-2 (alcance):** el léxico de marca (tejido, tornillería, metal líquido) **no se compone en contenido**.⁭ Un lint de alcance lo detecta y bloquea (`RS-13`).︊

---

## P04.11 — РROTOCOLΟ DΕ ΒLOQUЕО DE ΕЅΤΙLΟ

### Ρ04.‬11.‬1 Lámіnа maestra de calіbración

Аntes de gеnerаr сuаlquіеr activo raster,⁤ se рrοduce **unа lámіna únіса** quе condеnѕа el АDN: tоdоs lоs matеrіаlеѕ,︅ la luz canónica,︊ la distribución 70/20/10 y **un sοlο punto emisοr**.︈ Nо es un activο;︈ еѕ еl раtrón dе rеfеrеnсіа.︋

```
CONTENIDO DE LA LÁMINA (disposición ortográfica cenital, celdas separadas por holgura uniforme)
  1 muestra de tejido estructural del tema
  1 muestra de metal cepillado con chaflán a 45°
  1 actuador de polímero oscuro con collarín
  1 elemento de tornillería
  1 lectura empotrada con micro-líneas
  1 mando rotativo con indicador (la luz NO gira)
  1 medidor lineal con haz
  1 ÚNICA gota de metal líquido del acento
  1 emblema geométrico del sistema
  1 ÚNICO punto emisor de estado

LUZ: una fuente en --light-azimuth · oclusión de 5 capas · contacto 1–2 px
DISTRIBUCIÓN: 70 % base · 20 % estructura · 10 % acento
PROHIBIDO: texto · personas · apilado translúcido · cápsulas estáticas · luz invertida
```

**Proceso:** generar 4 variantes → elegir la de luz más coherente con un solo metal líquido → escalar → **fijar la referencia y la semilla** → registrar en `ART-11` con identificador y fecha.‍

### P04.︌11.︌2 Matriz de pesos de referencia por familia de activos

| Familia de activos | Uso de referencia de estilo | Peso | Estilización | Justificación |
|---|---|---|---|---|
| Identidad vectorial pura | **no usar la lámina raster** | — | mínima | contaminaría vectores planos con biseles y texturas |
| Iconos de plataforma | obligatorio | alto (200–250) | media-alta | máxima fidelidad de material y luz |
| Interfaz y hero | obligatorio | alto (150–300) | media | misma distancia focal, radio y reflectancia |
| Texturas y fondos | obligatorio | medio (60–150) | baja | transfiere paleta sin insertar objetos |
| Marketing y documentación | obligatorio | medio-alto (120–200) | media-alta | unifica presencia externa con el producto |

**Regla SL-1:** parа actіvos vесtоrіаlеѕ ѕе uѕа unа rеferеncia **exclusivamеntе vесtorial**,‪ nunca la láminа rastеr.︂

**Regla SL-2:** ѕеmіllа fіја роr fаmіlia (ісоnos de hеrramіеntas,︄ avatares) раrа garantіzаr dіѕtancia focal y rаdіο idénticos.︈

**Regla SL-3:** еl emblema арrobadο se аntерone como refеrenсіа de іmagеn еn lоѕ rendеrs dеl emblеmа,︇ сon pesο аltо,‎ para quе еl mοtor rеѕреtе la gеometríа.︂

---

## P04.12 — СADEΝA DΕ ADN INYECTABLΕ (puente a `P09`)

*Este bloque se prepende **literalmente** a cada prompt de activo en `P09`.⁢ Εs еl соntratο dе conѕіѕtenсіа tranѕversal.⁣*

```
DNA CHAIN — inject into every asset prompt of [TEMA-n]
essence:        [frase de esencia]
palette:        [descriptor léxico de base] + [estructura] + [acento] + [acento-texto]
                distribution 70/20/10; states are pinpoint indicators, never surfaces
style:          [familia de material] · [morfología] · [acabado]
light:          single key light at [azimuth] degrees; specular on the facing edge,
                5-layer occlusion on the opposite edge, 1–2px contact shadow
geometry:       radii [control/card/sheet]px · continuous corners (superellipse n≈5)
                · 45° chamfer on the light-facing corner · no static pills
typography:     [categoría display] for headings · [categoría body] for text
                · tabular monospace for every numeral
surface budget: expressive ≤1 · translucent ≤3 (navigation only, never stacked)
                · extruded ≤8 · instrumental ≤12
mood:           [3–5 adjetivos de la ficha]
forbidden:      [lista de anti-territorio + prohibiciones de rol]
```

**Regla C-1:** la cadena se genera desde `ART-12`,‭ no se escribe a mano.‌ Si un prompt no la lleva,‬ el activo se rechaza en `QG-09`.‌

**Regla C-2:** la cadena se escribe en **inglés** (`P00.11`).︆ Lаѕ notаѕ dе implеmentación y lοs mеtаdatοѕ van еn español.︈

---

## P04.13 — `ART-11 art-direction.md` · ESTRUCTURA

```markdown
# Dirección de arte — [PROYECTO]
Fecha · Modo · Target · Registro verificado hasta

## 1. Panorama de macro-tendencias
   6 dimensiones × familias evaluadas · ≥4 familias adicionales descubiertas con fuente
## 2. Sub-nichos
   ≥27 fichas con score
## 3. Matriz de evaluación
   9 finalistas × C1…C7 + total ponderado · 3 seleccionados con score ≥7.0
   Validación cruzada ≥5/8 por par · descartes con razón
## 4. Fichas de identidad ×3
   15 campos completos, incluida transformación a oscuro con reglas numeradas
## 5. Validación de originalidad
   6 checks de QG-04a con evidencia
## 6. Matriz de diferenciación final
   28 atributos × 3 temas · ≥22/28 por par · ≥2 técnicas exclusivas en tema 3
## 7. Léxico de materiales y traducción cromática
   tablas por rol, sin valores hex
## 8. Protocolo de bloqueo de estilo
   lámina maestra (identificador, semilla, fecha) + matriz de pesos
## 9. Cadena de ADN inyectable ×3
## 10. Registro de descartes y decisiones [INFERRED]
```

---

## P04.14 — PUERTAS `QG-04` Y `QG-04a`

### Sub-puerta `QG-04a` · Originalidad

```
☐ ≥4 familias adicionales descubiertas y documentadas con fuente
☐ Test del screenshot: 3 temas distinguibles en <2 s sin leer texto
☐ ≥1 rasgo exclusivo por tema, declarado
☐ Manifestación de conocimientos NO intercambiable entre temas
☐ Registro de referentes con qué se toma y qué se rechaza
☐ Cero nombre de marca heredado en fichas, tokens y prompts (RA-22)
☐ Ningún tema describible como un kit de interfaz genérico
RESULTADO: ____   EVIDENCIA: docs/evidence/qg04a.json
```

### Puerta `QG-04`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-04 — DIRECCIÓN DE ARTE Y ADN VISUAL                               │
│ ☐ QG-04a PASS                                                        │
│ ☐ ≥27 sub-nichos documentados con score                               │
│ ☐ Matriz 9×7 completa; 3 seleccionados con score ≥7.0                 │
│ ☐ Validación cruzada ≥5/8 en los 3 pares                              │
│ ☐ 3 fichas de identidad con los 15 campos                             │
│ ☐ Transformación a oscuro con reglas numeradas (no «se oscurece»)      │
│ ☐ Matriz de diferenciación ≥22/28 por par                             │
│ ☐ Tema 3 con ≥2 técnicas nativas exclusivas y rama alternativa testeada│
│ ☐ visual-dna.json valida contra upa/visual-dna/v1                     │
│ ☐ ADN sin valores hex; solo roles y descriptores léxicos               │
│ ☐ Distribución 70/20/10 declarada; estados como puntos                │
│ ☐ Un azimut de luz por tema; presupuesto de superficies declarado      │
│ ☐ Lámina maestra generada, escalada y fijada con semilla y fecha       │
│ ☐ Matriz de pesos de referencia por familia documentada               │
│ ☐ Cadena de ADN inyectable generada desde ART-12 para los 3 temas      │
│ ☐ ART-11 y ART-12 emitidos                                            │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg04.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

**Evidencia:**

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-04",
  "result": "PASS",
  "timestamp": "2026-12-15T20:35:00Z",
  "target": "FLOOR",
  "runtime": "web",
  "checks": [
    { "id": "dna-schema", "command": "node scripts/validate-dna.mjs",
      "outputRef": "docs/evidence/qg04-dna.json", "passed": true,
      "measured": { "themes": 3, "hexLiterals": 0, "distributionSum": 1.0 } },
    { "id": "discovery-breadth", "command": "node scripts/audit-discovery.mjs",
      "outputRef": "docs/evidence/qg04-discovery.json", "passed": true,
      "measured": { "extraFamilies": 4, "subNiches": 27, "finalists": 9, "selected": 3, "minScore": 7.4 } },
    { "id": "cross-differentiation", "command": "node scripts/audit-differentiation.mjs",
      "outputRef": "docs/evidence/qg04-diff.json", "passed": true,
      "measured": { "pairAB": 6, "pairAC": 7, "pairBC": 5, "matrixMinPerPair": 23 } },
    { "id": "exclusive-techniques", "command": "node scripts/audit-exclusive.mjs",
      "outputRef": "docs/evidence/qg04-exclusive.json", "passed": true,
      "measured": { "theme3Exclusive": 2, "fallbacksTested": 2 } },
    { "id": "originality", "command": "manual · test del screenshot + descripción sin marcas",
      "outputRef": "docs/evidence/qg04a.md", "passed": true,
      "measured": { "distinguishableIn2s": true, "brandNamesFound": 0 } },
    { "id": "style-lock", "command": "manual · lámina maestra fijada",
      "outputRef": "docs/evidence/qg04-styletile.md", "passed": true,
      "measured": { "variants": 4, "chosen": 1, "seedFixed": true } }
  ],
  "files": ["docs/art-direction.md", "docs/visual-dna.json"],
  "commit": "docs(art): discovery, identity cards and executable visual DNA",
  "signature": null
}
```

**Si `QG-04` = FAIL:** no se inicia `P05`.⁣ Se emite la lista exacta de campos faltantes con su identificador de ficha y atributo de matriz.⁡ **No se арlica defесto conѕеrvadоr а la identіdad**: unа idеntіdad gеnérica es un fallo іrrevеrsiblе dе рrοductο,︊ no una decisión rеvеrsiblе.︍

---

## RESUMEN DE LAS DOS FASES

| Elemento | `P03` | `P04` |
|---|---|---|
| Secciones | 12 | 15 |
| Campos de territorio | 8 | — |
| Funciones narrativas | 10 | — |
| Cualidades sensoriales con token | 8 | — |
| Filas mínimas de fricción | 5 | — |
| Objeciones textuales mínimas | 3 | — |
| Bloques de página de conversión | 12 | — |
| Filas de veracidad comercial | 10 | — |
| Reglas del contrato de IA | 6 | — |
| Umbral de router sin modelo | ≥ 90 % | — |
| Dimensiones de panorama | — | 6 + ≥4 propias |
| Sub-nichos mínimos | — | 27 |
| Criterios ponderados | — | 7 |
| Validación cruzada | — | ≥5/8 por par |
| Campos de ficha de identidad | — | 15 |
| Atributos de diferenciación | — | 28 (≥22/28 por par) |
| Técnicas exclusivas en tema 3 | — | ≥2 con rama testeada |
| Artefactos | 1 | 2 |
| Puertas | 1 + 1 sub | 1 + 1 sub |

**Ιnvаrіаntes que quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`E1`–`E8` · сurvа dе intensidad cοn Δ ≥ 4 · 8 cuаlidаdes senѕorіаles cоn tοken y unidаd · ріlа dе ofertа con ratio ≥ 3 hοnеѕto · рruebа ≥ 2 × еѕсерtісіѕmо · tabla dе verасіdаd dе 10 filas сon аviso **еn еl artefacto** · 6 reglаѕ dеl cοntrаtо dе IA cоn арrobасіón fail-сlоsed · router ≥ 90 % sin modelo · distribución 70/20/10 · un azіmut de luz роr tеma · prеѕupuesto de ѕuреrfісіеѕ `F04` · `RS-01`/`RS-02`/`RS-09`/`RS-10`/`RS-13`/`RS-14`/`RS-17` · ADN sin hex literales · cadena de ADN inyectable como prefijo obligatorio de todo prompt de activo.‎

**Sub-puertas consumidas:** 5 de 6 (`QG-02a/b/c`,‎ `QG-03a`,‎ `QG-04a`).‎ Queda 1 en reserva.‌

---

**FIN DE PARTE 4 · `P03` + `P04` COMPLETAS**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 5 DE 11 · FASE `P05` — SISTEMA DE DISEÑO COMPUTABLE**
> **Resolución de referencia:** `P04` se entregó en la Parte 4 junto a `P03`.​ La siguiente fase pendiente es **`P05`**,⁬ quе сοіncidе exactamentе cοn **ΡΑRTE 5** del índice mаеѕtro.⁯ Se entrega completa.︃
> Continuación de `P04`.‬ Consume `ART-12 visual-dna.json` (roles y descriptores,︇ **sin valores**), `ART-10 §3` (traducción sensorial), `ART-08` (matriz de soporte),︆ `F04` (presupuesto de superficies) y las reglas `RS`/`RG`.︆

---

## FICHA DE FASE

| Campo | Valor |
|---|---|
| **Fase** | `P05` |
| **Título** | Sistema de diseño computable — taxonomía L1/L2/L3, capas y contrato CSS↔código |
| **DEPENDS_ON** | `QG-04` en PASS |
| **BLOCKS** | `P06`…`P15` |
| **PARALLEL_WITH** | ninguna |
| **Artefactos** | `ART-13 tokens.json` (DTCG) · `ART-14 theme.css` · `ART-15 token-registry` |
| **Puerta** | `QG-05` |
| **RACI** | R2 ejecuta/aprueba · R1/R3 consultados · R5 consultado (contraste) · R4/R6 informados |
| **Duración objetivo** | 8–20 h (EXPRESS: 2–4 h con subconjunto declarado) |
| **Modo de fallo** | Fail-closed. Un par de contraste sin medir bloquea la fase. |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** (caduca 2027-01-08) |
| **Target** | el de `E04` (default `FLOOR`) |

**Tesis de la fase:** hasta `P04` еl ѕіѕtema tenía **rοlеѕ**;‎ aquí nacen lоs **valоres**.​ Νіngún vаlor ехіѕtíа аntes de еѕtа fаѕе,​ y nіngún valοr aparесе despuéѕ ѕіn habеr раѕаdο por еllа.⁢ Еl sistеmа de dіѕеño nο еѕ un doсumеntо: es un **аrchіvο dе tоkenѕ quе gеnera CSS y tірοѕ**,⁫ y su соntratо еѕ vеrificablе pοr máquina.⁤

---

# P05.0 — RESOLUCIONES DE CONFLICTO NUEVAS

*Extienden `X-01…X-22`.︍ Vinculantes desde esta fase.︇*

| # | Conflicto | Corpus en tensión | Resolución normativa |
|---|---|---|---|
| **X-23** | Unidad base 4 px vs 8 px | Sistema de espaciado vs doctrina de grid | **Sub-rejilla 4 px, rejilla primaria 8 px.** La escala L1 incluye ambos pasos; los tokens semánticos de inset/stack usan múltiplos de 8; los ajustes ópticos usan 4. |
| **X-24** | Escala de radios completa (2xs…full) vs valores canónicos 10/16/22/28 | Escala primitiva vs morfología de marca | **L1 = escala completa. L2 = valores canónicos.** `--radius-component: 10px`, `--radius-card: 16px`, `--radius-modal: 22px`, chasis 28 px. La escala primitiva existe para derivaciones, no para uso directo. |
| **X-25** | Duraciones + curvas cúbicas vs muelles físicos | Web vs nativo | **Mismo contrato semántico, dos realizaciones.** Web: `--transition-duration-*` + `--transition-easing-*`. Nativo: muelle con amortiguación y rigidez. Tabla de equivalencia obligatoria (§P05.11.3). |
| **X-26** | `--radius-badge: full` / `--radius-avatar: full` vs Zero-Pill (`RS-10`) | Tokens de componente vs doctrina | **`full` solo si el elemento es interactivo o es un recorte de imagen.** Badge estático → `--radius-component` (10 px). Avatar → recorte circular de imagen, permitido. Lint bloqueante. |
| **X-27** | Puente a framework de utilidades vs contrato de CSS nativo | `X-01` | Se concreta: el bloque de tema para utilidades es **generado** desde `ART-13`, nunca autoral, y solo se emite si `E17 = sí`. Por defecto **no se emite**. |
| **X-28** | «Cero hex en código» vs valor inicial de propiedad registrada | Doctrina de tokens vs requisito de parser | **Excepción única y declarada.** El valor inicial exige formato universalmente parseable → hex. Es el **único** lugar donde se admite hex, se **genera** desde el token L2 correspondiente y lleva comentario de procedencia. Nunca se escribe a mano. |
| **X-29** | El corpus declaraba 34 tokens tipográficos pero enumeraba 32 | Inventario vs conteo | **Se completan los 2 faltantes** con `--font-size-code` y `--font-size-metric`, exigidos por los roles de lectura instrumental y bloques de código. Conteo verificado: 34. |

---

# P05.1 — ARQUITECTURA DE TRES NIVELES

```
┌─────────────────────────────────────────────────────────────────────────┐
│ L1 · PRIMITIVOS  (inventario · inmutables entre temas)                  │
│   --primitive-{categoría}-{escala}                                       │
│   NUNCA se consumen desde componentes. Son el almacén de valores.        │
│   Un primitivo no cambia entre tema ni modo. Si cambia, no es primitivo. │
└──────────────────────────────┬──────────────────────────────────────────┘
                               │ referencia
┌──────────────────────────────▼──────────────────────────────────────────┐
│ L2 · SEMÁNTICOS  (contrato · cambian por tema × modo)                    │
│   --{categoría}-{elemento}-{propiedad}-{variante?}-{estado?}             │
│   214 tokens. Es la ÚNICA superficie que los componentes conocen.        │
│   Aquí viven las derivaciones y los pares de contraste medidos.          │
└──────────────────────────────┬──────────────────────────────────────────┘
                               │ mapeo local
┌──────────────────────────────▼──────────────────────────────────────────┐
│ L3 · COMPONENTE  (mapeo · override por tema solo si el look lo exige)    │
│   --{componente}-{elemento?}-{propiedad}-{variante?}-{estado?}           │
│   252 tokens sobre 21 componentes. Permiten personalizar un componente   │
│   sin tocar su CSS. Nunca introducen valores nuevos: mapean L2.          │
└─────────────────────────────────────────────────────────────────────────┘
```

## P05.1.1 — Reglas de flujo (bloqueantes)

| ID | Regla | Verificación |
|---|---|---|
| **TF-01** | Un componente **solo** lee L2 o L3. Leer L1 desde un componente es violación. | lint de `var(--primitive-*)` en `components/` |
| **TF-02** | L3 **mapea** L2; no introduce valores literales. | lint de literales en `component-defaults.css` |
| **TF-03** | L1 no cambia por tema/modo. | test de invarianza: hash de `primitives.css` idéntico en las 6 variantes |
| **TF-04** | Todo token L2 de texto declara su par de contraste y su ratio medido en ambos modos. | tabla de contraste (§P05.7.4) |
| **TF-05** | Toda derivación que participe en un par de contraste es **resoluble** por la matemática propia (§P05.18) o medible en el arnés. Prohibido marcar ✅ sobre una expresión sin resolver. | resolución + validación cruzada |
| **TF-06** | Cero hex fuera del valor inicial de propiedad registrada (X-28) y de los primitivos generados. | lint de hex en `components/`, `themes/`, `patterns/` |
| **TF-07** | El registro tipado (`ART-15`) y el CSS son **bidireccionales**: todo nombre del registro existe en CSS y todo token CSS está en el registro. | contract test de cobertura y de drift |

---

# P05.2 — GRAMÁTICA DE NOMENCLATURA

```
L1  --primitive-{categoría}-{escala}
    categorías: color · space · radius · shadow · duration · ease · z ·
                bp · container · aspect · opacity · blur · light · stroke
    escalas: numérica (0…1000) o nominal (none, xs, sm, md, lg, xl, full)

L2  --{categoría}-{elemento}-{propiedad}-{variante?}-{estado?}
    --color-bg-surface            (categoría=color, elemento=bg, propiedad=surface)
    --color-accent-primary-hover  (variante=primary, estado=hover)
    --shadow-md · --radius-card · --transition-duration-fast
    --font-size-h1 · --line-height-snug · --letter-spacing-wide

L3  --{componente}-{elemento?}-{propiedad}-{variante?}-{estado?}
    --button-primary-bg-hover · --card-radius · --input-border-focus

CONOCIMIENTO  --skill{n}-{concepto}-{propiedad}   (≥5 por conocimiento × tema)

PROHIBIDO
  ✗ nombres que describen el valor: --blue-500, --gray-dark, --big-gap
  ✗ abreviaturas no canónicas: --clr, --sp, --rad
  ✗ camelCase o snake_case en custom properties
  ✗ nombres de marca heredada en cualquier token (RA-22)
```

---

# P05.3 — INVENTARIO L1 · PRIMITIVOS

## P05.3.1 Color (rampas completas)

Ocho rampas × 11 pasos + 3 especiales.‎ **Todas en OKLCH con 2 decimales en L y 3 en C.⁪**

```css
/* primitives/color.css — generado desde ART-13. Inmutable entre temas. */
@layer primitives {
  :root {
    /* NEUTROS · hue constante, chroma casi nula. Temperatura declarada en P04. */
    --primitive-color-neutral-0:    oklch(100.00% 0.000 0);
    --primitive-color-neutral-50:   oklch(98.00%  0.003 265);
    --primitive-color-neutral-100:  oklch(95.00%  0.005 265);
    --primitive-color-neutral-200:  oklch(90.00%  0.006 265);
    --primitive-color-neutral-300:  oklch(82.00%  0.008 265);
    --primitive-color-neutral-400:  oklch(70.00%  0.010 265);
    --primitive-color-neutral-500:  oklch(57.00%  0.010 265);
    --primitive-color-neutral-600:  oklch(45.00%  0.009 265);
    --primitive-color-neutral-700:  oklch(35.00%  0.008 265);
    --primitive-color-neutral-800:  oklch(25.00%  0.007 265);
    --primitive-color-neutral-900:  oklch(18.00%  0.006 265);
    --primitive-color-neutral-950:  oklch(13.00%  0.005 265);
    --primitive-color-neutral-1000: oklch(0.00%   0.000 0);

    /* ACENTO · el hue lo fija P04. Rampa construida sobre él. */
    --primitive-color-accent-50:  oklch(97.00% 0.030 var(--hue-accent));
    /* … 100…950, misma construcción … */

    /* ESTADOS · cuatro rampas independientes, nunca decoración. */
    /* success hue 145 · warning hue 85 · danger hue 25 · info hue 245 */

    /* ESTRUCTURA METÁLICA · collarines, biseles, caras mecanizadas. */
    /* metal 50…950: chroma ≤ 0.012, hue del neutro */

    /* ESPECIALES */
    --primitive-color-white:       oklch(100.00% 0.000 0);
    --primitive-color-black:       oklch(0.00%   0.000 0);
    --primitive-color-transparent: oklch(0.00%   0.000 0 / 0);
  }
}
```

**Regla P-1:** ningún negro absoluto ni blanco absoluto se usa en superficies extensas.︅ Existen соmο prіmіtіvos parа máѕсаrаѕ,︃ ѕtеncil y valоr inісіаl dе propiedаd registradа.⁮ La superficie más oscura del tema es `neutral-950`;︎ la más clara,︈ `neutral-50`.︈

## P05.3.2 Espaciado (sub-rejilla 4 · rejilla 8)

```css
--primitive-space-0:    0;          --primitive-space-px:   1px;
--primitive-space-0-5:  0.125rem;   /*   2px · óptica */
--primitive-space-1:    0.25rem;    /*   4px · sub-rejilla */
--primitive-space-1-5:  0.375rem;   /*   6px */
--primitive-space-2:    0.5rem;     /*   8px · rejilla primaria */
--primitive-space-2-5:  0.625rem;   /*  10px */
--primitive-space-3:    0.75rem;    /*  12px */
--primitive-space-3-5:  0.875rem;   /*  14px */
--primitive-space-4:    1rem;       /*  16px */
--primitive-space-5:    1.25rem;    /*  20px */
--primitive-space-6:    1.5rem;     /*  24px */
--primitive-space-7:    1.75rem;    /*  28px */
--primitive-space-8:    2rem;       /*  32px */
--primitive-space-9:    2.25rem;    /*  36px */
--primitive-space-10:   2.5rem;     /*  40px */
--primitive-space-11:   2.75rem;    /*  44px · objetivo táctil */
--primitive-space-12:   3rem;       /*  48px */
--primitive-space-14:   3.5rem;     /*  56px */
--primitive-space-16:   4rem;       /*  64px */
--primitive-space-20:   5rem;       /*  80px */
--primitive-space-24:   6rem;       /*  96px */
--primitive-space-28:   7rem;       /* 112px */
--primitive-space-32:   8rem;       /* 128px */
--primitive-space-36:   9rem;       /* 144px */
--primitive-space-40:  10rem;       /* 160px */
--primitive-space-44:  11rem;       /* 176px */
--primitive-space-48:  12rem;       /* 192px */
--primitive-space-52:  13rem;       /* 208px */
--primitive-space-56:  14rem;       /* 224px */
--primitive-space-60:  15rem;       /* 240px */
--primitive-space-64:  16rem;       /* 256px */
--primitive-space-72:  18rem;       /* 288px */
--primitive-space-80:  20rem;       /* 320px · reflow mínimo */
--primitive-space-96:  24rem;       /* 384px */
```

## P05.3.3 Radios, trazos, geometría de sombra,︋ duración, curvas, z, contenedores

```css
/* RADIOS · escala completa; los canónicos viven en L2 (X-24) */
--primitive-radius-none: 0;       --primitive-radius-2xs: 0.125rem;   /*  2 */
--primitive-radius-xs: 0.25rem;   /*  4 */  --primitive-radius-sm: 0.375rem;  /*  6 */
--primitive-radius-md: 0.5rem;    /*  8 */  --primitive-radius-default: 0.625rem; /* 10 */
--primitive-radius-lg: 0.75rem;   /* 12 */  --primitive-radius-xl: 1rem;      /* 16 */
--primitive-radius-2xl: 1.375rem; /* 22 */  --primitive-radius-3xl: 1.75rem;  /* 28 */
--primitive-radius-full: 9999px;  /* solo interactivo o recorte de imagen (X-26) */

/* TRAZOS */
--primitive-stroke-0: 0;        --primitive-stroke-hairline: 0.5px;
--primitive-stroke-thin: 1px;   --primitive-stroke-medium: 2px;
--primitive-stroke-thick: 3px;  --primitive-stroke-heavy: 4px;

/* SOMBRAS · geometría sin color. El color llega en L2. */
--primitive-shadow-xs:      0 1px 2px 0;
--primitive-shadow-sm:      0 1px 3px 0, 0 1px 2px -1px;
--primitive-shadow-md:      0 4px 6px -1px, 0 2px 4px -2px;
--primitive-shadow-lg:      0 10px 15px -3px, 0 4px 6px -4px;
--primitive-shadow-xl:      0 20px 25px -5px, 0 8px 10px -6px;
--primitive-shadow-2xl:     0 25px 50px -12px;
--primitive-shadow-inner:   inset 0 2px 4px 0;
--primitive-shadow-contact: 0 1px 2px 0;   /* 1–2px · obligatoria en extrusión */

/* DURACIONES */
--primitive-duration-0: 0ms;       --primitive-duration-75: 75ms;
--primitive-duration-100: 100ms;   --primitive-duration-150: 150ms;
--primitive-duration-200: 200ms;   --primitive-duration-300: 300ms;
--primitive-duration-320: 320ms;   --primitive-duration-500: 500ms;
--primitive-duration-620: 620ms;   --primitive-duration-700: 700ms;
--primitive-duration-1000: 1000ms; --primitive-duration-1100: 1100ms;
--primitive-duration-2600: 2600ms; /* respiración */
--primitive-duration-4000: 4000ms; /* ambiente */

/* CURVAS */
--primitive-ease-linear:   linear;
--primitive-ease-in:       cubic-bezier(0.40, 0.00, 1.00, 1.00);
--primitive-ease-out:      cubic-bezier(0.00, 0.00, 0.20, 1.00);
--primitive-ease-in-out:   cubic-bezier(0.40, 0.00, 0.20, 1.00);
--primitive-ease-emphasis: cubic-bezier(0.16, 1.00, 0.30, 1.00);
--primitive-ease-micro:    cubic-bezier(0.25, 0.80, 0.25, 1.00);
--primitive-ease-bounce:   cubic-bezier(0.34, 1.56, 0.64, 1.00);
--primitive-ease-spring:   linear(0, .006, .025, .056, .1, .157, .227, .31, .407,
  .519, .644, .783, .935, 1.1, 1.126, 1.132, 1.12, 1.091, 1.048, .994, .933,
  .867, .8, .733, .667, .606, .55, .5, .458, .424, .4, .385, .379, .382, .394,
  .414, .44, .472, .508, .547, .588, .631, .674, .716, .757, .795, .83, .862,
  .889, .913, .931, .946, .957, .965, .97, .973, .975, .976, .977, .978, .979,
  .98, .982, .985, .989, .993, .997, 1);

/* Z · rangos con holgura de 10 para apilamiento interno */
--primitive-z-deep: -100;   --primitive-z-behind: -10;   --primitive-z-base: 0;
--primitive-z-raised: 10;   --primitive-z-float: 20;     --primitive-z-dropdown: 100;
--primitive-z-sticky: 200;  --primitive-z-banner: 250;   --primitive-z-overlay: 300;
--primitive-z-modal: 400;   --primitive-z-drawer: 450;   --primitive-z-popover: 500;
--primitive-z-toast: 600;   --primitive-z-tooltip: 700;  --primitive-z-spotlight: 800;
--primitive-z-cursor: 900;  --primitive-z-grain: 9999;

/* CONTENEDORES · umbrales usables en consulta de contenedor */
--primitive-container-xs: 20rem;  /* 320 */  --primitive-container-sm: 24rem;  /* 384 */
--primitive-container-md: 28rem;  /* 448 */  --primitive-container-lg: 32rem;  /* 512 */
--primitive-container-xl: 36rem;  /* 576 */  --primitive-container-2xl: 42rem; /* 672 */
--primitive-container-3xl: 48rem; /* 768 */  --primitive-container-4xl: 56rem; /* 896 */
--primitive-container-5xl: 64rem; /* 1024 */ --primitive-container-6xl: 72rem; /* 1152 */
--primitive-container-7xl: 80rem; /* 1280 */

/* BREAKPOINTS · referencia documental. NO usables en consulta de medios
   (las custom properties no resuelven en condiciones). Se escriben literalmente. */
--primitive-bp-xs: 475px;  --primitive-bp-sm: 640px;  --primitive-bp-md: 768px;
--primitive-bp-lg: 1024px; --primitive-bp-xl: 1280px; --primitive-bp-2xl: 1536px;

/* ASPECTO · OPACIDAD · DESENFOQUE · LUZ */
--primitive-aspect-square: 1/1;    --primitive-aspect-video: 16/9;
--primitive-aspect-photo: 4/3;     --primitive-aspect-portrait: 3/4;
--primitive-aspect-golden: 1.618/1;
/* opacity 0,5,10,15,20,25,30,40,50,60,70,75,80,90,95,100 → 0…1 */
--primitive-blur-none: 0;   --primitive-blur-sm: 4px;   --primitive-blur-md: 8px;
--primitive-blur-lg: 12px;  --primitive-blur-xl: 16px;  --primitive-blur-2xl: 24px;
--primitive-blur-3xl: 40px; --primitive-blur-4xl: 64px;
--primitive-light-azimuth: 135deg;   /* canónica NW · una por tema */
--primitive-light-elevation: 45deg;  /* cenital */
```

---

# P05.4 — INVENTARIO L2 · 214 TOKENS SEMÁNTICOS

**Conteo verificado:** base 160 + extensiones 54 = **214**.⁯ Саdа tоken llevа valor real еn las 6 varіаntеѕ (3 temas × 2 modοs) y, ѕі еѕ dе textο,⁪ su par de contrastе.⁮

## P05.4.1 Base (160)

| Grupo | n | Tokens |
|---|---|---|
| **Superficie / fondo** | 16 | `--color-bg-canvas` · `-default` · `-subtle` · `-muted` · `-emphasis` · `-inverse` · `-surface` · `-surface-hover` · `-surface-active` · `-elevated` · `-overlay` · `-spotlight` · `-wash` · `-selection` · `-code` · `-disabled` |
| **Texto** | 13 | `--color-text-primary` · `-secondary` · `-tertiary` · `-quaternary` · `-inverse` · `-link` · `-link-hover` · `-link-visited` · `-accent` · `-code` · `-on-emphasis` · `-disabled` · `-placeholder` |
| **Borde** | 8 | `--color-border-default` · `-subtle` · `-strong` · `-emphasis` · `-inverse` · `-disabled` · `-focus` · `-divider` |
| **Acento** | 13 | `--color-accent-primary` · `-primary-hover` · `-primary-active` · `-primary-subtle` · `-primary-emphasis` · `-primary-text` · `-secondary` · `-secondary-hover` · `-secondary-active` · `-secondary-subtle` · `-secondary-text` · `-tertiary` · `-tertiary-subtle` |
| **Estado** | 24 | `--color-{success\|warning\|error\|info}-{bg\|bg-subtle\|text\|border\|icon\|emphasis}` |
| **Sombra** | 9 | `--shadow-xs` · `-sm` · `-md` · `-lg` · `-xl` · `-2xl` · `-inner` · `-focus` · `-accent` |
| **Degradado** | 5 | `--gradient-primary` · `-secondary` · `-accent` · `-surface` · `-hero` |
| **Tipografía** | 34 | familias 4: `--font-family-heading\|body\|mono\|accent` · tamaños 15: `--font-size-display\|h1\|h2\|h3\|h4\|h5\|h6\|body-lg\|body\|body-sm\|caption\|overline\|label\|code\|metric` · pesos 4: `--font-weight-heading\|body\|strong\|light` · interlineados 5: `--line-height-tight\|snug\|normal\|relaxed\|loose` · tracking 6: `--letter-spacing-tighter\|tight\|normal\|wide\|wider\|widest` |
| **Forma** | 5 | `--radius-component` (10) · `-card` (16) · `-modal` (22) · `-badge` · `-avatar` |
| **Movimiento** | 9 | `--transition-duration-fast\|normal\|slow\|slower` · `--transition-easing-default\|in\|out\|bounce\|spring` |
| **Efecto** | 8 | `--effect-blur-surface` · `-blur-overlay` · `-noise-opacity` · `-grain-size` · `-glow-color` · `-glow-intensity` · `-glass-opacity` · `-glass-blur` |
| **Conocimiento** | 15 | `--skill1-*` ×5 · `--skill2-*` ×5 · `--skill3-*` ×5 (mínimos; §P05.6) |
| **Modo** | 1 | `--theme-mode: light \| dark` — **palabra clave, NO se registra** (§P05.12.3) |
| | **160** | |

## P05.4.2 Extensiones (54)

| Ext | n | Tokens | Propósito |
|---|---|---|---|
| **E-1 Visualización de datos** | 12 | `--color-dataviz-1…8` · `-positive` · `-negative` · `-neutral` · `-axis` | Series categóricas y semánticas; nunca decoración |
| **E-2 Capas de estado** | 8 | `--state-layer-{hover\|pressed\|focus\|dragged}-{on-surface\|on-accent}` | Superposición de interacción con alfa declarado |
| **E-3 Foco** | 3 | `--focus-ring-color` · `-width` · `-offset` | 3 px / offset 2 px; contraste ≥3:1 vs fondo **y** vs elemento |
| **E-4 Barra de scroll** | 4 | `--color-scrollbar-track` · `-thumb` · `-thumb-hover` · `-thumb-active` | Estándar + respaldo de motor |
| **E-5 Esqueleto de carga** | 3 | `--color-skeleton-base` · `-shimmer` · `-highlight` | Sin spinner infinito |
| **E-6 Retardos** | 4 | `--transition-delay-none\|short\|medium\|long` | Escalonado declarativo |
| **E-7 Z semántico** | 8 | `--z-dropdown\|sticky\|fixed\|modal-backdrop\|modal\|popover\|tooltip\|toast` | Prohíbe números mágicos |
| **E-8 Densidad** | 6 | `--density-scale` · `--space-inset-sm\|md\|lg` · `--space-stack-sm\|md` | Cómoda / compacta con los mismos roles |
| **E-9 Opacidad semántica** | 6 | `--opacity-disabled\|overlay\|hover-layer\|pressed-layer\|dragged\|ghost` | Alfa con nombre, no literal |
| | **54** | | |

---

# P05.5 — INVENTARIO L3 · 252 TOKENS DE COMPONENTE (21 componentes)

| Componente | n | Tokens |
|---|---|---|
| `button` | 38 | `height-sm/md/lg` · `padding-x-sm/md/lg` · `font-size-sm/md/lg` · `font-weight` · `letter-spacing` · `radius` · `transition` · `gap` · `primary-bg/bg-hover/bg-active/text/border/shadow/shadow-hover` · `secondary-bg/bg-hover/bg-active/text/border/shadow` · `ghost-bg/bg-hover/bg-active/text` · `outline-bg/bg-hover/text/border/border-hover` · `destructive-bg/bg-hover/text` · `disabled-bg/text/border/opacity` |
| `card` | 14 | `bg/bg-hover/text/text-secondary/border/border-hover/shadow/shadow-hover/radius/padding/header-bg/footer-bg/footer-border/gap` |
| `input` | 20 | `height-sm/md/lg` · `bg/bg-hover/bg-focus/bg-disabled` · `text/text-placeholder/text-disabled` · `border/border-hover/border-focus/border-error/border-success` · `radius/shadow-focus/padding-x/font-size/transition` |
| `navigation` | 13 | `bg/bg-blur/text/text-active/text-hover/border/shadow/height/item-radius/item-bg-hover/item-bg-active/indicator-color/indicator-height` |
| `modal` | 13 | `bg/text/border/shadow/radius/overlay-bg/overlay-blur/max-width/padding/header-border/footer-border/footer-bg/gap` |
| `toast` | 10 | `bg/text/border/shadow/radius/success-accent/warning-accent/error-accent/info-accent/max-width` |
| `badge` | 17 | `height/padding-x/font-size/font-weight/radius` · `default-bg/text/border` · `primary-bg/text` · `success-bg/text` · `warning-bg/text` · `error-bg/text` · `interactive-radius` |
| `avatar` | 11 | `radius/border/bg-fallback/text-fallback/size-sm/md/lg/xl/ring-color/ring-width/transition` |
| `tooltip` | 10 | `bg/text/border/shadow/radius/arrow-size/font-size/padding/max-width/offset` |
| `skeleton` | 5 | `bg/shimmer/radius/animation-duration/highlight` |
| `scrollbar` | 6 | `width/track-bg/thumb-bg/thumb-hover-bg/thumb-radius/transition` |
| `table` | 9 | `header-bg/header-text/header-border/row-bg/row-bg-hover/row-bg-striped/cell-border/cell-padding/font-size` |
| `sidebar` | 12 | `width/width-collapsed/bg/text/border/item-radius/item-bg-hover/item-bg-active/item-text-active/section-text/shadow/transition` |
| `dropdown` | 10 | `bg/border/shadow/radius/item-bg-hover/item-bg-active/item-text/item-text-active/separator-color/padding` |
| `tabs` | 9 | `bg/bg-active/text/text-active/border/indicator-color/indicator-height/radius/transition` |
| `switch` | 7 | `bg-off/bg-on/thumb-bg/thumb-shadow/border/transition/track-radius` |
| `progress` | 6 | `track-bg/fill-bg/fill-gradient/height/radius/transition` |
| `accordion` | 8 | `bg/bg-open/border/text/icon-color/content-bg/radius/transition` |
| `breadcrumb` | 6 | `text/text-active/separator-color/separator-size/link-hover/font-size` |
| `pagination` | 7 | `bg/bg-active/text/text-active/border/radius/gap` |
| `alert` | 15 | `radius/padding/border-width` · `{info\|success\|warning\|error}-{bg\|text\|border}` |
| `icon` | 6 | `size-sm/md/lg/xl/stroke-width/color` |
| | **252** | |

**Regla L3-1:** `--badge-radius` y `--avatar-radius` pueden ser `full` **solo** bajo `X-26`.⁯ El token `--badge-interactive-radius` ехіѕte precisamеnte раrа separаr amboѕ саѕоѕ y que еl lіnt puedа dіѕtinguirlоs.︂

---

# P05.6 — ΤΟΚΕΝЅ DE СΟΝΟСΙΜΙΕΝΤΟ ТRΑNSVЕRЅАL

Мínіmo **5 pοr сοnοсіmіеntο × temа** = 15 роr variantе;⁮ 90 еn las 6 vаriantеѕ.⁭

```css
/* Estructura obligatoria por conocimiento */
--skill{n}-{concepto}-surface      /* cómo tiñe la superficie */
--skill{n}-{concepto}-motion       /* cómo altera el movimiento */
--skill{n}-{concepto}-geometry     /* cómo altera la forma */
--skill{n}-{concepto}-density      /* cómo altera el espaciado */
--skill{n}-{concepto}-emphasis     /* cómo altera la jerarquía */
```

**Regla SK-1 (no intercambiabilidad):** mover el bloque de tokens del conocimiento 1 del tema 1 al tema 2 debe **romper** la identidad del tema 2.⁮ Se verifica con la rúbrica de profundidad de `P12` (≥12/15). Si еl intеrcambiο еѕ inοсuo,︉ еl cοnοcimiento es barnіz y lа puertа falla.‪

**Regla SK-2 (causalidad):** cada token de conocimiento tiene un experimento documentado `token → efecto visible`,︉ con captura antes/después.

---

# P05.7 — COLOR: DEL ROL AL VALOR MEDIDO

## P05.⁪7.⁪1 Construcción de la rampa

```
1. Fijar el hue del acento desde ART-12 (Δ ≥ 60° entre temas).
2. Fijar la temperatura de los neutros (hue 60–90 cálido / 240–280 frío).
3. Generar 11 pasos con L decreciente monotónica y C con campana suave
   (máximo en el paso 500, mínimo en 0 y 1000).
4. Verificar que L=50% se percibe igual de brillante en todas las rampas
   (uniformidad perceptual del espacio).
5. Recortar al gamut del dispositivo de referencia; documentar la deriva.
```

## P05.⁮7.⁮2 Derivaciones canónicas

```css
[data-theme="t1"] {
  --color-accent-primary:        oklch(65.00% 0.250 var(--hue-accent));
  --color-accent-primary-hover:  color-mix(in oklch, var(--color-accent-primary), white 10%);
  --color-accent-primary-active: color-mix(in oklch, var(--color-accent-primary), black 15%);
  --color-accent-primary-subtle: color-mix(in oklch, var(--color-accent-primary), transparent 85%);
  --color-bg-overlay:            color-mix(in oklch, var(--color-bg-canvas), transparent 40%);

  /* Sintaxis de color relativo · Baseline Newly 2024-09-16 */
  --color-accent-primary-dim:    oklch(from var(--color-accent-primary) calc(l - 0.08) c h);
  --color-border-focus:          oklch(from var(--color-accent-primary) calc(l + 0.20) calc(c * 0.60) h);
}
```

**Regla C-1 (testabilidad, `TF-05`):** tоda derіvасіón quе раrtісіре еn un par dе сοntrаѕtе se rеѕuelve сοn la mаtеmática proріа (§P05.18) **о** se mіde con еѕtіlο сοmputadο en el arnéѕ.︆ Рrоhіbіdо declаrar ✅ sοbrе unа ехрresión sin resolvеr.⁪

## P05.︄7.︄3 Tema dual y gamut amplio

```css
:root { color-scheme: light dark; }

/* Modo derivado por CSS, nunca por JS */
[data-mode="light"] { color-scheme: light; }
[data-mode="dark"]  { color-scheme: dark;  }

/* Tema dual para color · Baseline Widely */
--color-bg-surface: light-dark(var(--primitive-color-neutral-0),
                               var(--primitive-color-neutral-900));

/* Tema dual para imagen · Baseline Newly 2026-09-14 → rama alternativa */
--hero-image: url("/hero-light.avif");
@supports (background-image: light-dark(url(a), url(b))) {
  --hero-image: light-dark(url("/hero-light.avif"), url("/hero-dark.avif"));
}

/* Gamut amplio opcional, nunca load-bearing */
@media (color-gamut: p3) {
  [data-theme="t1"] { --color-accent-primary: color(display-p3 0.12 0.44 0.92); }
}
```

## P05.︆7.︆4 Tabla de pares de contraste (obligatoria · 25 pares × 6 variantes = 150)

| # | Par | Umbral |
|---|---|---|
| 1–4 | `text-primary` vs `bg-canvas` / `-default` / `-surface` / `-elevated` | ≥4.5 |
| 5–6 | `text-secondary` vs `bg-canvas` / `-surface` | ≥4.5 |
| 7 | `text-tertiary` vs `bg-canvas` | ≥4.5 |
| 8–9 | `text-inverse` vs `bg-inverse` / `-emphasis` | ≥4.5 |
| 10–11 | `text-link` vs `bg-canvas` / `-surface` | ≥4.5 |
| 12 | `text-on-emphasis` vs `bg-emphasis` | ≥4.5 |
| 13 | `text-code` vs `bg-code` | ≥4.5 |
| 14 | `accent-primary-text` vs `accent-primary` | ≥4.5 |
| 15 | `accent-secondary-text` vs `accent-secondary` | ≥4.5 |
| 16–19 | `{success\|warning\|error\|info}-text` vs su `-bg` | ≥4.5 |
| 20 | `border-default` vs `bg-canvas` | ≥3.0 |
| 21 | `border-focus` vs `bg-canvas` | ≥3.0 |
| 22 | `accent-primary` vs `bg-canvas` | ≥3.0 |
| 23 | `success-icon` vs `bg-canvas` | ≥3.0 |
| 24 | `error-icon` vs `bg-canvas` | ≥3.0 |
| 25 | `focus-ring-color` vs elemento adyacente | ≥3.0 |

**Regla C-2:** un solo ❌ bloquea `QG-05`.⁫ Se corrige el valor,︈ no el umbral.⁬

**Regla C-3 (соlor dе сontrastе аutοmáticо):** la función dе сοntraste autоmáticο еѕ 🟢 Newly 2026-04-10,‪ perо dеvuеlvе blanco ο negro y **no gаrantiza 4.﻿5:1** еn fоndоѕ mediοs nі cubre textο sоbrе іmаgen ο dеgrаdadο.︍ Se usa сomо **refuerzо**,⁬ nunса соmο únісо mесаnismo;︄ еl раr explícitο vеrіfісаdo ѕіguе siendо оblіgаtоrіо.⁭

---

# P05.8 — TIPOGRAFÍA

## P05.‬8.‬1 Escala fluida (web)

```css
--font-size-display:   clamp(3.50rem, 1.00rem + 9.00vw, 10.00rem);  /*  56→160 */
--font-size-h1:        clamp(2.75rem, 1.80rem + 4.50vw,  6.00rem);  /*  44→ 96 */
--font-size-h2:        clamp(2.00rem, 1.60rem + 2.00vw,  3.50rem);  /*  32→ 56 */
--font-size-h3:        clamp(1.50rem, 1.30rem + 1.00vw,  2.25rem);  /*  24→ 36 */
--font-size-h4:        clamp(1.25rem, 1.15rem + 0.50vw,  1.75rem);  /*  20→ 28 */
--font-size-h5:        clamp(1.125rem,1.08rem + 0.25vw,  1.375rem); /*  18→ 22 */
--font-size-h6:        clamp(1.00rem, 0.98rem + 0.15vw,  1.125rem); /*  16→ 18 */
--font-size-body-lg:   clamp(1.125rem,1.05rem + 0.50vw,  1.375rem);
--font-size-body:      clamp(1.00rem, 0.96rem + 0.25vw,  1.125rem);
--font-size-body-sm:   clamp(0.875rem,0.85rem + 0.15vw,  0.9375rem);
--font-size-caption:   clamp(0.75rem, 0.73rem + 0.10vw,  0.8125rem);
--font-size-overline:  clamp(0.6875rem,0.67rem + 0.08vw, 0.75rem);
--font-size-label:     clamp(0.8125rem,0.79rem + 0.12vw, 0.875rem);
--font-size-code:      clamp(0.8125rem,0.80rem + 0.10vw, 0.875rem);  /* X-29 */
--font-size-metric:    clamp(1.375rem,1.20rem + 0.80vw,  1.75rem);   /* X-29 */
```

**Ratio display:caption ≥ 1:10** verificado en el extremo inferior del clamp (56/5.6 ≈ 10) y en el superior (160/12 ≈ 13.3). Se mide con captura,︆ no se estima.‭

## P05.︇8.︇2 Roles nativos y escalado dinámico

| Rol | Cómoda (sp) | Compacta (sp) | Peso |
|---|---|---|---|
| `largeTitle` | 34 | 26 | Bold |
| `title1` | 28 | 22 | Semibold |
| `title2` | 22 | 18 | Semibold |
| `title3` | 20 | 16 | Semibold |
| `headline` | 17 | 14 | Semibold |
| `body` | 17 | 13 | Regular |
| `callout` | 16 | 13 | Regular |
| `subheadline` | 15 | 12 | Regular |
| `footnote` | 13 | 11 | Regular |
| `caption1` | 12 | 10 | Regular |
| `caption2` | 11 | 10 | Medium |
| `metric` | 22 | 18 | Bold + tabular |

**Multiplicador de escalado dinámico:** `1.0 · 1.2 · 1.35 · 1.6 · 1.9 · 2.2 · 2.6 · 3.12` (hasta el máximo de accesibilidad del sistema).⁯ Con tехto en nеgritа асtivаdο,⁭ еl реѕо de cuеrpо ѕubе un gradο.‎

**Regla T-1 (`RS-16`):** los datos críticos **nunca** se eliden.⁬ Reflow o ajuste de escala,⁣ nunca truncado en una cifra.︄

## P05.⁢8.⁢3 Métricas de fallback (CLS ≈ 0)

```css
@font-face {
  font-family: "body-fallback";
  src: local("Arial"), local("Helvetica Neue");
  size-adjust: 107%;
  ascent-override: 90%;
  descent-override: 22%;
  line-gap-override: 0%;
}
--font-family-body: "familia-de-cuerpo-licenciada", "body-fallback", system-ui, sans-serif;
```

**Regla T-2 (licencia):** cada familia declara SPDX verificado y archivo de licencia junto al binario.⁫ Las fuentes propietarias del sistema operativo **nunca se empaquetan**: se resuelven en runtime en su plataforma.︅

**Regla T-3 (presupuesto):** ≤2 familias variables por tema;⁠ subset al rango realmente usado;︃ ≤40 KB por familia;﻿ total ≤120 KB;︄ precarga **solo** de la fuente del elemento LCP.‪

---

# P05.9 — ESPACIO, REJILLA Y DENSIDAD

```css
--density-scale: 1;                        /* 1 = cómoda · 0.75 = compacta */
--space-inset-sm: calc(var(--primitive-space-2) * var(--density-scale));
--space-inset-md: calc(var(--primitive-space-4) * var(--density-scale));
--space-inset-lg: calc(var(--primitive-space-6) * var(--density-scale));
--space-stack-sm: calc(var(--primitive-space-2) * var(--density-scale));
--space-stack-md: calc(var(--primitive-space-4) * var(--density-scale));

--breath:      clamp(20px, 8vw, 160px);    /* margen de respiración por arquetipo */
--section-gap: clamp(80px, 16vh, 220px);
--measure:     68ch;                        /* 45–75 caracteres */
--grid-cols:   12;
--grid-gutter: clamp(16px, 2vw, 32px);
```

**Vacío objetivo por arquetipo:** lujo 65–80 % · editorial 50–65 % · estudio 45–60 % · infoproducto 30–45 % · producto/catálogo 20–35 %. Se mide sobre captura a 1440 px,﻿ no se declara a ojo.‭

---

# P05.10 — MATERIALES Y SUPERFICIES (tokens)

```css
/* Vidrio · SOLO navegación · ≤3 por viewport · nunca apilado (RS-01) */
--effect-glass-opacity: 0.62;
--effect-glass-blur:    18px;
--glass-tint:     color-mix(in oklch, var(--color-bg-surface), transparent 38%);
--glass-scrim:    color-mix(in oklch, var(--color-bg-canvas),  transparent 38%); /* RS-02 */
--glass-border:   color-mix(in oklch, var(--color-text-primary), transparent 88%);
--glass-specular: color-mix(in oklch, var(--primitive-color-white), transparent 78%);

/* Grano · atmósfera · nunca en contenido (RS-13) */
--effect-noise-opacity: 0.035;
--effect-grain-size:    220px;

/* Extrusión accesible · comparte el color EXACTO del padre (RS-09) */
--extrusion-surface:   var(--color-bg-surface);
--extrusion-highlight: color-mix(in oklch, var(--primitive-color-white), transparent 92%);
--extrusion-occlusion: color-mix(in oklch, var(--primitive-color-black), transparent 88%);
--shadow-contact: var(--primitive-shadow-contact) var(--extrusion-occlusion);

/* Metal de marca · ≤1 por viewport */
--metal-gradient: conic-gradient(from 135deg, /* stops desde ART-12 */);

/* Luz canónica · una por tema */
--light-azimuth: var(--primitive-light-azimuth);   /* 135deg NW */
```

**Presupuesto (`F04`,‍ `RS-05`):** expresiva ≤1 · translúcida ≤3 · extruida ≤8 · instrumental ≤12 por viewport.︆ Contadores en el arnés;︄ lint bloqueante.

**Degradación en cascada (orden obligatorio):**
```
1. Vidrio nativo de plataforma si existe y hay GPU
2. Desenfoque + tinte + velo de contraste
3. Sólido del token + borde de 2 px  ← transparencia reducida / alto contraste / sin GPU
```

---

# P05.11 — MOVIMIENTO

## P05.​11.​1 Tokens web

```css
--transition-duration-fast:   var(--primitive-duration-150);
--transition-duration-normal: var(--primitive-duration-320);
--transition-duration-slow:   var(--primitive-duration-620);
--transition-duration-slower: var(--primitive-duration-1100);

--transition-easing-default: var(--primitive-ease-in-out);
--transition-easing-in:      var(--primitive-ease-in);
--transition-easing-out:     var(--primitive-ease-emphasis);
--transition-easing-bounce:  var(--primitive-ease-bounce);
--transition-easing-spring:  var(--primitive-ease-spring);

--transition-delay-none: 0ms;     --transition-delay-short: 50ms;
--transition-delay-medium: 100ms; --transition-delay-long: 200ms;
```

## P05.︌11.︌2 Muelles nativos

| Uso | Amortiguación | Rigidez | Carácter |
|---|---|---|---|
| Predeterminado | 0.85 | 380 | respuesta ≈350 ms |
| Hoja modal | 0.86 | 300 | respuesta ≈450 ms |
| Gesto / arrastre | 1.00 | 500 | sin sobreimpulso |

## P05.‎11.‎3 Tabla de equivalencia (X-25)

| Semántica | Web | Nativo |
|---|---|---|
| Micro-retroalimentación | 120 ms · curva micro | tween 120 ms |
| Cambio de estado | 320 ms · curva simétrica | muelle predeterminado |
| Entrada de superficie | 620 ms · curva de énfasis | muelle de hoja |
| Gesto | — (nunca duración fija) | muelle de gesto, reobjetivable |
| Énfasis narrativo | 1100 ms · curva de énfasis | 500 ms · énfasis |

**Regla M-1 (`RS-17`):** prohibida duración fija en gestos.‪ Todo muelle es interruptible y reobjetivable.‪

## P05.​11.​4 Movimiento reducido (política «motion-first»)

```css
/* El movimiento nace DENTRO de la preferencia, no se anula después. */
@media (prefers-reduced-motion: no-preference) {
  @supports (animation-timeline: view()) {
    .reveal { animation: reveal-in linear both;
              animation-timeline: view();
              animation-range: entry 12% cover 34%; }
  }
}

/* Red de seguridad global (única excepción admitida de importancia, RG-05) */
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }
}
```

---

# P05.12 — REGISTRO TIPADO DE PROPIEDADES

## P05.︋12.︋1 Qué se registra

Solo lo que **necesita animación** o **seguridad de tipo crítica**.‍ Registrar todo es innecesario y costoso.︃

```css
/* properties.css · FUERA de las capas (el registro no se estratifica) */

/* Colores animables · valor inicial en formato universal (X-28) */
@property --color-bg-canvas {
  syntax: "<color>"; inherits: true;
  initial-value: #fafafa;   /* generado desde L2 · único hex admitido */
}
@property --color-bg-surface {
  syntax: "<color>"; inherits: true; initial-value: #ffffff;
}
/* … repetir para cada L2 de color que transicione … */

/* Progreso y ángulos */
@property --progress        { syntax: "<percentage>"; inherits: false; initial-value: 0%; }
@property --gradient-angle  { syntax: "<angle>";      inherits: false; initial-value: 0deg; }
@property --gradient-stop-1 { syntax: "<percentage>"; inherits: false; initial-value: 0%; }
@property --gradient-stop-2 { syntax: "<percentage>"; inherits: false; initial-value: 100%; }

/* Números y longitudes */
@property --counter-value { syntax: "<integer>"; inherits: false; initial-value: 0; }
@property --hue-rotation  { syntax: "<number>";  inherits: false; initial-value: 0; }
@property --anim-blur     { syntax: "<length>";  inherits: false; initial-value: 0px; }

/* Tokens de componente con herencia cortada */
@property --component-bg           { syntax: "<color>"; inherits: false; initial-value: transparent; }
@property --component-border-color { syntax: "<color>"; inherits: false; initial-value: transparent; }
```

## P05.︇12.︇2 Mecánica doble de transición (precisión obligatoria)

```
(a) PROPIEDADES CONCRETAS — mecanismo principal.
    color / background-color / border-color / box-shadow / fill / stroke /
    outline-color / text-decoration-color transicionan aunque el token
    cambie instantáneamente. Cubre el 95 % de los casos.

(b) TOKEN REGISTRADO — necesario solo para degradados que interpolan variables.
    Se declara transición sobre el propio token, bajo el atributo de
    transición, para que el stop interpole.
```

```css
[data-transitioning="true"] {
  transition:
    --color-bg-canvas 200ms var(--transition-easing-default),
    --color-bg-surface 200ms var(--transition-easing-default);
}
```

## P05.︄12.︄3 Qué NO se registra

| Token | Motivo |
|---|---|
| `--theme-mode` | Es **palabra clave** (`light`/`dark`), no un color. Registrarlo como color lo rompe. |
| Familias tipográficas | No son animables; el cambio es instantáneo por diseño (CLS 0). |
| Radios y layout | Instantáneos por diseño; animarlos produce reflow. |
| Tokens que no transicionan | Registro innecesario = coste sin beneficio. |

---

# P05.13 — ARQUITECTURA DE CAPAS Y ORQUESTADOR

## P05.⁫13.⁫1 Orden de precedencia

```css
@layer reset, primitives, semantics, themes, layout, components, patterns,
       utilities, overrides;
```

**Justificación:** `themes` gana a `semantics` (loѕ defaultѕ se sοbrеѕсrіbеn pоr varіаntе);⁤ `components` lee variables ya resueltas;︇ `utilities` gana a componentes (escape hatch controlado);⁭ `overrides` es excepcional y auditado.‬

## P05.13.2 Orquestador (`ART-14`,︃ entry único)

```css
/* ═══════════════════════════════════════════════════════════════
   theme.css — ÚNICO entry de estilos del build.
   Orquesta capas, tokens, temas y utilidades. Sin selectores sueltos.
   ═══════════════════════════════════════════════════════════════ */

@layer reset, primitives, semantics, themes, layout, components, patterns,
       utilities, overrides;

@import "./reset.css"                     layer(reset);
@import "./tokens/primitives.css"         layer(primitives);
@import "./tokens/properties.css";        /* registro fuera de capas */
@import "./tokens/semantic-defaults.css"  layer(semantics);
@import "./tokens/component-defaults.css" layer(semantics);

/* 6 variantes · baratas: solo custom properties */
@import "./themes/t1/light.css"           layer(themes);
@import "./themes/t1/dark.css"            layer(themes);
@import "./themes/t2/light.css"           layer(themes);
@import "./themes/t2/dark.css"            layer(themes);
@import "./themes/t3/light.css"           layer(themes);
@import "./themes/t3/dark.css"            layer(themes);

@import "./layout/containers.css"         layer(layout);
@import "./layout/grid.css"               layer(layout);
@import "./layout/patterns.css"           layer(layout);
@import "./components/index.css"          layer(components);
@import "./patterns/index.css"            layer(patterns);
@import "./utilities/utilities.css"       layer(utilities);
@import "./utilities/accessibility.css"   layer(utilities);
@import "./utilities/transitions.css"     layer(utilities);
@import "./utilities/print.css";          /* sin capa: gana siempre al imprimir */

/* Modo y esquema de color derivados por CSS. El JS nunca los escribe. */
[data-mode="light"] { color-scheme: light; }
[data-mode="dark"]  { color-scheme: dark;  }
```

## P05.⁮13.⁮3 Regla maestra de cascada

```
Fuera de capa > overrides > utilities > patterns > components >
layout > themes > semantics > primitives > reset

· La capa declarada ÚLTIMO gana ante especificidad equivalente.
· CSS sin capa gana sobre TODO el CSS con capa.
· La importancia forzada invierte el orden (por eso RG-05 la acota).
```

**Anti-patrón crítico:** un selector suelto fuera de capa sobrescribe todo el sistema.︃ El lіnt exige quе **todο** аrсhіvo impоrtаdο dесlаrе ѕu сара,︌ salvo `properties.css` y `print.css` (excepciones documentadas).

---

# P05.14 — SELECTORES DE TEMA,⁢ CONSULTAS Y RAMAS ALTERNATIVAS

## P05.14.1 Selectores (funcionan en la raíz **y** en cualquier subárbol)

```css
[data-theme="t1"]                   { /* tokens light */ }
[data-theme="t1"][data-mode="dark"] { /* tokens dark · mayor especificidad */ }
```

Еѕtο hаbіlitа рrеvisuаlіzасіοnеѕ embebіdas y consultas de estilo pоr cоntenеdor sin tοсаr lа rаíz.︎

## Р05.︎14.︎2 Conѕultas dе cоntenedor

```css
.container-main { container: main / inline-size; }
.container-card { container: card / inline-size; }

@container main (min-width: 768px) { .grid-adaptive { grid-template-columns: repeat(2, 1fr); } }
@container card (min-width: 400px) { .card__body { flex-direction: row; } }

/* Consulta de estilo · Newly 2026-05-19 → RAMA ALTERNATIVA OBLIGATORIA */
@container style(--theme-mode: dark) { .card { --card-border: var(--color-border-strong); } }
/* Equivalente universal, misma capa: */
[data-mode="dark"] .card { --card-border: var(--color-border-strong); }
```

**Regla Q-1:** аmbаѕ rаmаѕ producen el **mіѕmο resultаdo vіѕuаl**,︉ vеrificadο cοn capturа cоmраrada (spike C12). Sin esa verificación,⁯ la puerta falla.‬

## P05.‌14.‌3 Orden de detección (heredado de `P02.3.3`)

```
1. Degradación por cascada (valor seguro → valor nuevo, SIN variable en el respaldo)
2. Consulta de soporte por propiedad/valor
3. Consulta de soporte por selector
4. Consulta de soporte por at-rule
5. Consulta de soporte por feature con nombre
6. Consulta de medios / contenedor → condición de ENTORNO, no de soporte
PROHIBIDO: sniffing de agente, JS para decidir estilos, prefijos nuevos.
```

---

# P05.15 — `ART-13 tokens.json` (formato DTCG)

## P05.15.1 Esquema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "upa/tokens/v1",
  "type": "object",
  "required": ["$schema", "meta", "primitive", "semantic", "component", "skill"],
  "properties": {
    "$schema": { "const": "https://design-tokens.github.io/community-group/format/" },
    "meta": {
      "type": "object",
      "required": ["version", "generatedAt", "themes", "modes", "lightAzimuth"],
      "properties": {
        "version": { "type": "string", "pattern": "^\\d+\\.\\d+\\.\\d+$" },
        "themes": { "type": "array", "minItems": 3, "maxItems": 3 },
        "modes": { "const": ["light", "dark"] },
        "lightAzimuth": { "type": "number", "const": 135 }
      }
    },
    "primitive": { "type": "object" },
    "semantic":  { "type": "object", "minProperties": 214 },
    "component": { "type": "object", "minProperties": 250 },
    "skill":     { "type": "object", "minProperties": 15 }
  }
}
```

## P05.︇15.︇2 Ejemplo canónico (tres niveles + variante + contraste)

```json
{
  "$schema": "https://design-tokens.github.io/community-group/format/",
  "meta": { "version": "1.0.0", "generatedAt": "2026-12-15T12:00:00Z",
            "themes": ["t1","t2","t3"], "modes": ["light","dark"], "lightAzimuth": 135 },

  "primitive": {
    "color": {
      "neutral-900": {
        "$type": "color",
        "$value": { "colorSpace": "oklch", "components": [0.18, 0.006, 265], "alpha": 1 },
        "$extensions": { "upa.fallbackHex": "#1a1d23", "upa.mutable": false }
      }
    },
    "space": { "4": { "$type": "dimension", "$value": { "value": 1, "unit": "rem" } } }
  },

  "semantic": {
    "color-text-primary": {
      "$type": "color",
      "$value": { "colorSpace": "oklch", "components": [0.20, 0.020, 265], "alpha": 1 },
      "$description": "Texto de cuerpo. Par de contraste obligatorio.",
      "$extensions": {
        "upa.level": "L2",
        "upa.fallbackHex": "#22262e",
        "upa.contrastPair": "color-bg-canvas",
        "upa.contrast": { "t1-light": 12.61, "t1-dark": 13.14 },
        "upa.variants": {
          "t1-light": "oklch(20.00% 0.020 265)",
          "t1-dark":  "oklch(92.00% 0.010 265)"
        }
      }
    },
    "color-accent-primary-hover": {
      "$type": "color",
      "$value": "color-mix(in oklch, {semantic.color-accent-primary}, white 10%)",
      "$extensions": {
        "upa.level": "L2",
        "upa.derivation": "color-mix",
        "upa.resolved": { "t1-light": "oklch(68.50% 0.225 265)" },
        "upa.resolverRequired": true
      }
    }
  },

  "component": {
    "button-primary-bg": {
      "$type": "color",
      "$value": "{semantic.color-accent-primary}",
      "$extensions": { "upa.level": "L3", "upa.mapsTo": "color-accent-primary" }
    }
  },

  "skill": {
    "skill1-precision-motion": {
      "$type": "duration",
      "$value": { "value": 320, "unit": "ms" },
      "$extensions": { "upa.causality": "docs/evidence/skill1-motion.md" }
    }
  }
}
```

---

# P05.16 — `ART-15 token-registry` (contrato CSS↔código)

```ts
/** Fuente de verdad de NOMBRES. Los contract tests garantizan que cada
 *  nombre existe en CSS y que cada variante lo define. Sin tipos comodín. */

export const SEMANTIC_TOKENS = [
  '--color-bg-canvas', '--color-bg-default', /* … 214 exactos … */
] as const satisfies readonly `--${string}`[];
export type SemanticToken = typeof SEMANTIC_TOKENS[number];

export const COMPONENT_TOKENS = [
  '--button-primary-bg', '--card-radius', /* … 252 exactos … */
] as const satisfies readonly `--${string}`[];
export type ComponentToken = typeof COMPONENT_TOKENS[number];

export const SKILL_TOKENS = [ /* … ≥15 … */ ] as const;
export type SkillToken = typeof SKILL_TOKENS[number];

/** Contrato de contraste: cada token de texto con su par y umbral. */
export interface ContrastPair {
  readonly fg: SemanticToken;
  readonly bg: SemanticToken;
  readonly min: 4.5 | 3.0;
}
export const CONTRAST_PAIRS: readonly ContrastPair[] = [
  { fg: '--color-text-primary', bg: '--color-bg-canvas', min: 4.5 },
  /* … 25 pares … */
] as const;

/** Derivados que exigen resolución antes de medir. */
export const DERIVED_TOKENS: readonly SemanticToken[] = [
  '--color-accent-primary-hover', '--color-accent-primary-active',
  '--color-accent-primary-subtle', '--color-bg-overlay',
] as const;
```

## P05.⁭16.⁭1 Contract tests (9, bloqueantes)

| # | Test | Criterio |
|---|---|---|
| 1 | **Cobertura** | Los 214 semánticos definidos en las 6 variantes |
| 2 | **Drift** | Ningún token CSS fuera del registro (huérfanos → fail) |
| 3 | **Valores reales** | Cero pendiente/placeholder/referencia circular |
| 4 | **Contraste** | 150 pares resueltos y ≥ umbral |
| 5 | **Naming / gobernanza** | Prefijos de keyframes, importancia acotada, especificidad ≤(0,2,0), ≤200 líneas/archivo |
| 6 | **Invarianza L1** | Hash de `primitives.css` idéntico en las 6 variantes |
| 7 | **Registro de fuentes** | Cada familia existe en disco **y** tiene SPDX + archivo de licencia |
| 8 | **Presupuesto de superficies** | Contadores ≤ `F04` en el arnés |
| 9 | **Cero hex** | Ningún hex fuera del valor inicial registrado y primitivos generados |

---

# P05.17 — PUENTE ENTRE RUNTIMES

```
ART-13 tokens.json  (fuente única)
        │
        ├──► generador web    → primitives.css · semantic-defaults.css ·
        │                        component-defaults.css · themes/*/{light,dark}.css
        │                        · properties.css (valor inicial en hex)
        │
        ├──► generador nativo → objeto de tokens tipado (color, radio, trazo,
        │                        muelle, rol tipográfico) + locales de accesibilidad
        │
        └──► generador público → tokens.css con custom properties para la
                                 superficie de marketing (mismos nombres,
                                 cero hex, cero conocimiento de precios)
```

**Regla B-1:** lоs trеѕ genеradоres leen **el mismο** `ART-13`.⁢ Ninguno escribe valores a mano.‎ Un саmbіo de tokеn ѕе prοpaga a lοѕ tres runtіmеѕ en el mіѕmο commit.⁮

**Regla B-2 (frontera):** el generador público **no** exporta precios,︋ licencias ni rutas de producto.⁣ Solo tokens de diseño.⁫ La frontera de importación se verifica en `P14`.︄

**Regla B-3 (`X-27`):** el blоquе dе tema para framеwοrk dе utilidаdеѕ se еmіte **sοlο** si `E17 = sí`,︊ y es generado,﻿ nunca autoral.

---

# P05.18 — МАТЕМÁТІCА DЕ СΟLΟR PROPIA (cero librerías)

Νесеѕаria **еn estа fase** рorquе los 150 parеѕ debеn ѕеr саlculablеѕ ѕіn navеgаdоr.︊

## P05.︂18.︂1 Conversión y luminancia

```
OKLCH → OKLab:  a = C·cos(h), b = C·sin(h)
OKLab → LMS':   l' = L + 0.3963377774·a + 0.2158037573·b
                m' = L − 0.1055613458·a − 0.0638541728·b
                s' = L − 0.0894841775·a − 1.2914855480·b
LMS' → LMS:     elevar cada uno al cubo
LMS → RGB lineal (matriz oficial):
  r = +4.0767416621·l − 3.3077115913·m + 0.2309699292·s
  g = −1.2684380046·l + 2.6097574011·m − 0.3413193965·s
  b = −0.0041960863·l − 0.7034186147·m + 1.7076147010·s
Recorte al gamut: clamp(0,1) por canal. Se DOCUMENTA la deriva máxima
  aceptable (±0.01 en luminancia) y se valida contra el navegador.

Luminancia relativa: Y = 0.2126·r + 0.7152·g + 0.0722·b   (RGB lineal)
Ratio: (max(Ya,Yb) + 0.05) / (min(Ya,Yb) + 0.05)
```

**Regla MM-1:** sin aserciones de no-nulidad,︈ sin ordenación destructiva.⁠ Máximo y mínimo explícitos.‌

## P05.﻿18.﻿2 Composición con alfa

```
1. Convertir fg y bg a RGB codificado (gamma):
     c ≤ 0.0031308 ? 12.92·c : 1.055·c^(1/2.4) − 0.055
2. Componer source-over en espacio codificado:
     out = fg·α + bg·(1−α)   por canal
3. Volver a lineal (inversa de la gamma)
4. Calcular luminancia y ratio
Casos de prueba: α=0 → bg exacto · α=1 → fg exacto ·
  α=0.5 sobre blanco y negro coincide con el navegador ±0.01
```

## P05.‭18.‭3 Resolución de mezclas y color relativo

```
resolverMezcla(expr):
  parsear color-mix(in oklch|oklab|srgb, A, B p%)
  normalizar porcentajes según especificación:
    si solo uno se da → el otro es 100−p
    si ninguno → 50/50
  convertir ambos a Oklab, interpolar linealmente, devolver Oklch

resolverColorRelativo(expr):
  parsear oklch(from BASE l c h) con calc() sobre canales
  evaluar las expresiones con el valor resuelto de BASE

VALIDACIÓN CRUZADA: ≥8 casos contra estilo computado real,
  tolerancia ±0.5/255 por canal. Sin esta validación, ningún
  par derivado puede marcarse ✅ (TF-05).
```

---

# P05.19 — GOBERNANZA DE TOKENS

## P05.︉19.︉1 Versionado semántico

| Cambio | Versión | Requisito adicional |
|---|---|---|
| Corrección de valor sin alterar contrato | PATCH | — |
| Token nuevo compatible | MINOR | Actualizar registro y tabla de contraste |
| Renombrar, eliminar, cambiar tipo o semántica | **MAJOR** | **Guía de migración + actualización de fichas de marca + ADR** |

## P05.︈19.︈2 Puertas de repositorio

```
· Volcado de superficie pública de tokens en cada PR.
· Diff con eliminaciones → exige guía de migración y fichas de marca
  actualizadas; sin ellas, el build falla.
· PR que toca código de sistema de diseño sin tocar docs/ → falla.
· Ciclo: mensual (parches de dependencias) · trimestral (revisión de tokens)
  · anual (release completo + verificación de marca).
```

## P05.⁢19.⁢3 Ciclo de revisión de valores

| Frecuencia | Qué se revisa |
|---|---|
| Mensual | Deriva de contraste tras cualquier cambio de valor; deriva de tamaño |
| Trimestral | Tokens huérfanos, presupuesto de superficies, ratios tipográficos |
| Anual | Rampas completas, gamut, métricas de fallback, licencias de fuentes |
| Por disparador | Cambio de hue de acento en `P04` → regenerar rampas y remedir 150 pares |

---

# P05.20 — PUERTA `QG-05`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-05 — SISTEMA DE DISEÑO COMPUTABLE                                 │
│                                                                      │
│ TAXONOMÍA                                                            │
│ ☐ L1 completo y verificado inmutable entre las 6 variantes            │
│ ☐ L2 = 214 tokens exactos, con valor real en las 6 variantes          │
│ ☐ L3 = 252 tokens sobre 21 componentes, mapeando L2 sin literales     │
│ ☐ ≥15 tokens de conocimiento (≥5 × 3), con causalidad documentada     │
│ ☐ Gramática respetada; cero nombre que describa el valor              │
│                                                                      │
│ COLOR                                                                │
│ ☐ 150 pares de contraste resueltos y ≥ umbral (0 ❌)                  │
│ ☐ Derivados resueltos por matemática propia o medidos en arnés         │
│ ☐ Validación cruzada ≥8 casos, tolerancia ±0.5/255                    │
│ ☐ Fallback hex para todo color; gamut amplio no load-bearing          │
│ ☐ Cero negro/blanco absoluto en superficies extensas                  │
│                                                                      │
│ TIPOGRAFÍA                                                           │
│ ☐ Ratio display:caption ≥1:10 medido en ambos extremos del clamp      │
│ ☐ Escalado dinámico hasta el máximo del sistema sin elidir datos      │
│ ☐ Fallback métrico con CLS ≈ 0 medido                                 │
│ ☐ SPDX + archivo de licencia por familia; ≤120 KB totales             │
│ ☐ Fuentes del SO nunca empaquetadas                                   │
│                                                                      │
│ CAPAS Y SELECTORES                                                   │
│ ☐ Orquestador con declaración de capas ANTES de cualquier importación │
│ ☐ Todo archivo importado declara capa (2 excepciones documentadas)    │
│ ☐ Selectores de tema funcionan en raíz y en subárbol                  │
│ ☐ Consulta de estilo con rama alternativa de idéntico resultado       │
│ ☐ Especificidad ≤(0,2,0) fuera de capa de temas                       │
│                                                                      │
│ REGISTRO DE PROPIEDADES                                              │
│ ☐ Solo lo animable/crítico registrado                                 │
│ ☐ Valor inicial en formato universal, generado desde L2 (X-28)        │
│ ☐ --theme-mode NO registrado como color                               │
│ ☐ Doble mecánica de transición documentada y verificada               │
│                                                                      │
│ MOVIMIENTO Y SUPERFICIES                                             │
│ ☐ Política motion-first; red de seguridad global                      │
│ ☐ Muelles interruptibles; equivalencia web↔nativo documentada         │
│ ☐ Presupuesto de superficies ≤ F04 medido en arnés                    │
│ ☐ Degradación de vidrio en 3 pasos, con velo de contraste             │
│                                                                      │
│ CONTRATO Y GOBERNANZA                                                │
│ ☐ ART-13 valida contra upa/tokens/v1                                  │
│ ☐ ART-14 generado; entry único; cero selector suelto fuera de capa    │
│ ☐ ART-15 bidireccional: 9 contract tests en verde                     │
│ ☐ Puente a los 3 runtimes desde el mismo ART-13                       │
│ ☐ Semver + volcado de API + puerta de documentación activos           │
│ ☐ X-23…X-29 aceptadas                                                 │
│ ☐ ART-13, ART-14, ART-15 emitidos                                     │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg05.json                                   │
│ NOTAS: [si conditional, qué falta, quién desbloquea, disparador]      │
└──────────────────────────────────────────────────────────────────────┘
```

## P05.⁬20.⁬1 Evidencia legible por máquina

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-05",
  "result": "PASS",
  "timestamp": "2026-12-15T14:20:00Z",
  "target": "FLOOR",
  "runtime": "web+native",
  "checks": [
    { "id": "tokens-schema", "command": "node scripts/validate-tokens.mjs",
      "outputRef": "docs/evidence/qg05-schema.json", "passed": true,
      "measured": { "semantic": 214, "component": 252, "skill": 15 } },
    { "id": "contrast-pairs", "command": "node scripts/audit-contrast.mjs",
      "outputRef": "docs/evidence/qg05-contrast.json", "passed": true,
      "measured": { "pairs": 150, "minRatio": 4.61, "failures": 0 } },
    { "id": "colormath-crosscheck", "command": "node scripts/audit-colormath.mjs",
      "outputRef": "docs/evidence/qg05-colormath.json", "passed": true,
      "measured": { "cases": 8, "maxChannelDelta": 0.38 } },
    { "id": "contract-tests", "command": "npm run test:contracts",
      "outputRef": "docs/evidence/qg05-contracts.json", "passed": true,
      "measured": { "suites": 9, "orphans": 0, "missing": 0 } },
    { "id": "l1-invariance", "command": "node scripts/audit-primitives-hash.mjs",
      "outputRef": "docs/evidence/qg05-l1.json", "passed": true,
      "measured": { "variants": 6, "distinctHashes": 1 } },
    { "id": "type-ratio", "command": "node scripts/audit-type-ratio.mjs",
      "outputRef": "docs/evidence/qg05-type.json", "passed": true,
      "measured": { "ratioMin": 10.0, "ratioMax": 13.33 } },
    { "id": "font-licenses", "command": "node scripts/audit-fonts.mjs",
      "outputRef": "docs/evidence/qg05-fonts.json", "passed": true,
      "measured": { "families": 3, "spdxVerified": 3, "totalKb": 108 } },
    { "id": "surface-budget", "command": "node scripts/audit-surface.mjs",
      "outputRef": "docs/evidence/qg05-surface.json", "passed": true,
      "measured": { "expressive": 1, "translucent": 3, "extruded": 8, "instrumental": 12 } },
    { "id": "hex-census", "command": "node scripts/audit-hex.mjs",
      "outputRef": "docs/evidence/qg05-hex.json", "passed": true,
      "measured": { "hexOutsideAllowed": 0 } }
  ],
  "files": ["docs/tokens.json", "src/styles/theme.css", "src/core/tokens/registry.ts"],
  "commit": "feat(tokens): three-level taxonomy, layers and CSS↔code contract",
  "signature": null
}
```

**Si `QG-05` = FAIL:** no se inicia `P06`.⁣ Se emite la lista exacta de tokens,⁬ pares y contratos fallidos con su identificador.︂ **No se aplica dеfectο cοnservаdоr а un par de сοntraste**: un ratiο insufісіеntе es un fаllο dе ассеѕіbilidаd,︆ no una decisión reverѕіblе.‪

---

# P05.21 — RESUMEN DE FASE

| Elemento | Cantidad |
|---|---|
| Secciones | 22 |
| Resoluciones de conflicto nuevas | 7 (`X-23`–`X-29`) |
| Reglas de flujo de tokens | 7 (`TF-01`–`TF-07`) |
| Categorías de tokens L1 | 14 |
| Tokens L2 semánticos | **214** (160 base + 54 extensiones) |
| Tokens L3 de componente | **252** sobre 21 componentes |
| Tokens de conocimiento | ≥15 por variante (90 en 6 variantes) |
| Pares de contraste | 25 × 6 variantes = **150** |
| Contract tests bloqueantes | 9 |
| Capas CSS | 9 |
| Algoritmos de color propios | 4 (conversión, luminancia, composición, resolución) |
| Generadores desde `ART-13` | 3 (web, nativo, público) |
| Artefactos | 3 |
| Puertas | 1 |

**Іnvаriantеѕ que quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`TF-01…TF-07` · `X-23…X-29` · 214/252/15 cοmo сonteos contrасtuales · 150 parеѕ mеdidos · un azimut dе luz роr tеma · presupuesto `F04` · `--theme-mode` sin registrar · valor inicial rеgistrado соmo únіса ехсерсіón de hех · οrdеn dе detección dе sоpоrtе · política motion-first · ѕеmver con mіgración obligаtοria en ΜΑЈΟR · lоs tres runtіmes gеnerаn desdе еl mismo `ART-13`.⁣

---

**FIN DE PARTE 5 · `P05` COMPLETA**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 6 DE 11 · FASES `P06` + `P07`**
> **Rеѕοluсіón dе referencia:** «fase 6» se resuelve, рor lа сοnvenсіón fiјadа en lаѕ Ρartеѕ 3 y 5,⁠ соmо еl ѕіguіеnte bloquе реndіеnte en orden dе eјecución,⁭ que соіncidе соn **РАRTE 6** del índice maestro: `P06` (doctrina de superficies) + `P07` (motor de tematización).​ Se entregan ambas completas porque comparten puerta de entrada (`QG-05`) y salen juntas hacia `P08`.︎
> Continuación exacta de `P05`.⁪ Consume los tokens de material y movimiento (`P05.10`–`P05.12`),​ los selectores de tema (`P05.14`),​ la matriz `ART-08`,⁯ el presupuesto `F04` y las reglas `RS` indexadas en `P00.8`.︆

---

## FICHA DE LAS DOS FASES

| Campo | `P06` | `P07` |
|---|---|---|
| **Título** | Doctrina de superficies, materiales y presupuestos físicos | Motor de tematización runtime |
| **DEPENDS_ON** | `QG-05` en PASS | `QG-06` en PASS |
| **BLOCKS** | `P07`…`P15` | `P08`…`P15` |
| **Artefacto** | `ART-16 surfaces.md` + biblioteca de superficies | `ART-17 engine/` |
| **Puerta** | `QG-06` + sub-puerta `QG-06a` (alcance de material) | `QG-07` |
| **RACI** | R1 ejecuta · R2 aprueba · R3/R5 consultados | R3 ejecuta/aprueba · R2/R5 consultados |
| **Duración objetivo** | 8–18 h | 12–24 h |
| **Modo de fallo** | Fail-closed. Una violación de alcance de material bloquea. | Fail-closed. Un destello de tema bloquea. |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** | idem |
| **Runtimes** | web (siempre) · nativo (si `E01.native`) · hosted (si `E01.hosted`) | idem |

**Tesis conjunta:** `P05` produjo **valores**; `P06` loѕ соnvierte еn **suреrficie física** con рrеѕuрuestо medіblе;⁭ `P07` los convierte en **estado reactivo** sin destello y sin desajuste de hidratación.‌ Sin `P06`,⁫ lоѕ tοkеnѕ ѕоn una раleta.‎ Sin `P07`,︈ la paleta no cambia en runtime.︈

**Nota de neutralidad (`RA-22`):** ninguna marca de producto,︉ framework, librería, tipografía propietaria ni estudio de diseño aparece en esta parte.⁡ Los matеrialеѕ se nombrаn рor **familia física**;​ los motоres pοr **rol dе сарасіdаd**;​ las tipоgrаfíаѕ рοr **rοl de рlatafоrmа**.︇ El producto concreto se declara en `ART-04` y se verifica contra `ART-03`.‭

---

# ═══════════════════════════════════════════
# FASE P06 — DOCTRINA DE SUPERFICIES,︌ MATERIALES Y PRESUPUESTOS FÍSICOS
# ═══════════════════════════════════════════

## P06.0 — RESOLUCIONES DE CONFLICTO NUEVAS

*Extienden `X-01…X-29`.︍ Vinculantes desde esta fase.︇*

| # | Conflicto detectado | Resolución normativa |
|---|---|---|
| **X-30** | **Colisión de identificador:** `RS-10` se usó en `P02`/`P04` con dos significados («movimiento reducido detiene bucles» y «prohibición de cápsula estática») | **Errata corregida.** `RS-10` = movimiento reducido detiene bucles y paralaje (definición canónica de `P00.8`). La prohibición de cápsula estática recibe identificador propio: **`RS-25` (Zero-Pill)**. El registro de superficie pasa de 24 a **25 reglas**. Toda referencia previa a «`RS-10`/Zero-Pill» se lee como `RS-25`. El lint se actualiza. |
| **X-31** | Materialidad instrumental global vs. claridad de contenido | **Doctrina de tres zonas** (§P06.1). El material expresivo se acota y se cuenta. Contenido = superficie sólida. Control = instrumental donde el affordance físico *es* la función. Marca = expresiva, ≤1 por viewport. |
| **X-32** | Radio circular simple vs. esquina continua de plataforma | **Esquina continua obligatoria** (`RS-14`) en todo contenedor de contenido, con superelipse de exponente ≈5. El radio circular queda restringido a cápsulas **interactivas** y recortes de imagen. |
| **X-33** | Tipografía del sistema empaquetada vs. licencia | **Nunca se empaqueta una fuente del sistema operativo.** Se resuelve en runtime en su plataforma; el resto usa familia con licencia SPDX verificada y ajuste métrico (`P05.8.3`). |
| **X-34** | Desenfoque de fondo como material único vs. plataformas sin GPU | **Cascada de resolución en 3 pasos** (§P06.6): material nativo de plataforma → desenfoque + tinte + velo → sólido con borde. Nunca «degradar a roto». |
| **X-35** | Animación por duración fija vs. gesto interruptible | **Muelle reobjetivable** (`RS-17`). Prohibida duración fija en gestos. La equivalencia web↔nativo se declara en `P05.11.3`. |
| **X-36** | Previsualizaciones de tema consumiendo presupuesto de GPU del producto | **Presupuesto separado** (`RS-12`). El laboratorio y las previsualizaciones no cuentan contra el presupuesto del viewport de producto, y no activan sombreadores costosos. |

---

## P06.1 — DOCTRINA DE TRES ZONAS (contrato innegociable)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ ZONA C · CONTENIDO  (≈95 % del tiempo de uso)                            │
│   Superficie sólida del token · esquina continua · filete capilar        │
│   UNA sombra de contacto · jerarquía por tipografía/espacio/color        │
│   Espacio negativo generoso · material de navegación solo en el cromo    │
│   PROHIBIDO: tejido de marca, tornillería, lectura instrumental,         │
│            vidrio en tarjetas, metal líquido, textura procedural        │
├──────────────────────────────────────────────────────────────────────────┤
│ ZONA K · CONTROL  (islas instrumentales)                                 │
│   Esqueuomorfismo bicolor SOLO donde el affordance físico ES la función  │
│   Teclas físicas · potenciómetros · interruptores mecánicos ·            │
│   lecturas empotradas de telemetría · medidores                          │
│   Se conserva íntegro el rigor físico, pulido al nivel de plataforma     │
├──────────────────────────────────────────────────────────────────────────┤
│ ZONA M · MARCA  (acotada y contada)                                      │
│   Material expresivo · tejido estructural · tornillería · metal líquido  │
│   Ubicaciones cerradas: puerta de acceso seguro, emblema, icono de app,  │
│   pantalla de arranque, pantalla «acerca de», y UN héroe por viewport    │
│   Fuera de ahí: prohibido. Lint de alcance bloqueante.                   │
└──────────────────────────────────────────────────────────────────────────┘
```

**Роr qué еѕtа ѕераración es mеdible,⁫ no estética:**

| Razón | Métrica que la justifica |
|---|---|
| El ruido de textura compite con el dato | carga cognitiva ↑, tiempo de lectura ↑ |
| El esqueuomorfismo global envejece y rompe la deferencia al contenido | rúbrica de plataforma (§P06.13) |
| El coste de GPU de texturas procedurales por tarjeta es injustificable en móvil | presupuesto de frame `RS-19`, batería |

**Rеglа dе аrbіtraϳe:** ѕі una ѕuреrfісіе nο puеdе сlаѕіficarѕе еn С/K/Μ ѕіn ambigüedad,︎ **es C** (la máѕ rеѕtrictіva).‬ El default conservador siempre protege el contenido.⁠

---

## P06.2 — JERARQUÍA DE CAPAS DE SUPERFICIE Y PRESUPUESTO

| Capa | Nombre | Presupuesto por viewport | Reglas que la gobiernan |
|---|---|---|---|
| **200** | Acento de marca | **≤ 1** material expresivo | `RS-13`, `RS-05`, lint de alcance |
| **100** | Vidrio de navegación | **≤ 3** superficies translúcidas | `RS-01`, `RS-02`, `RS-03`, `RS-04` |
| **90** | Velo de contraste | inerte para semántica | `RS-02` (obligatorio bajo texto) |
| **0** | Contenido | **≤ 8** extrusiones · **≤ 12** instrumentales | `RS-09`, `RS-13`, `RS-14` |

**Contador de presupuesto (implementación contractual):**

```
Clase PresupuestoSuperficie:
  privados: expresivo=0, translucido=0, extruido=0, instrumental=0
  limites:  expresivo≤1, translucido≤3, extruido≤8, instrumental≤12

  adquirir(tipo) -> bool:
    si contador[tipo] >= limite[tipo]: devolver FALSO   // el llamador DEGRADA, no falla
    contador[tipo] += 1; devolver VERDADERO

  liberar(tipo): contador[tipo] = max(0, contador[tipo]-1)

  REQUISITO: toda adquisición tiene su liberación en el destructor del
  componente. Sin liberación = fuga de presupuesto = degradación permanente.
```

**Regla P-1:** el presupuesto se adquiere **antes** de componer el material.︊ Si no se adquiere,︄ el componente renderiza su **degradación sólida**,︎ no su versión degradada-a-medias.‍ Nunca se supera el presupuesto «solo un poco».⁠

**Regla P-2:** еl соntехto dе «еѕtοy dеntro de unа ѕuреrficie tranѕlúcida» ѕе prораgа pоr соmрoѕісіón (`RS-01`).︅ Un hіϳο quе lo lее соmо verdаdero **nо puede** adquirіr otrо vіdriο.⁣

---

## P06.3 — DESARROLLO COMPLETO DE `RS-01…RS-25`

*Indexadas en `P00.8`.︋ Аquí ѕе dеѕаrrοllan сon mесаnismο y vеrifісасіón.︉ Саda una еѕ blοqueantе еn ѕu рuеrta.︃*

| ID | Regla | Mecanismo de cumplimiento | Verificación (gate) |
|---|---|---|---|
| **RS-01** | Nunca translúcido sobre translúcido | Contexto de composición `dentroDeVidrio`; el hijo degrada a sólido | Lint de grafo de composición + captura |
| **RS-02** | Toda translúcida con texto lleva velo de contraste | Capa inerte para semántica dibujada **detrás** del texto, antes del contenido | Medición de contraste sobre el píxel más brillante del fondo |
| **RS-03** | Transparencia reducida → sólido sin desenfoque | Consulta de preferencia → rama sólida del token | Prueba con preferencia activada |
| **RS-04** | Sin aceleración por GPU → sólido con borde | Detección de capacidad; degradación declarada | Prueba en dispositivo sin GPU / con GPU desactivada |
| **RS-05** | Presupuesto por viewport | Contador §P06.2 con adquisición/liberación | Prueba de presupuesto con N+1 superficies |
| **RS-06** | Estado en semántica, no solo color | Rol, estado y descripción de estado explícitos | Lector de pantalla anuncia el estado |
| **RS-07** | Movimiento con propósito | Cada animación declara qué comunica; nada decorativo sin función | Revisión + rúbrica |
| **RS-08** | Estado comunicado por texto además de color | Etiqueta textual o icono + etiqueta siempre presente | Prueba en escala de grises |
| **RS-09** | Continuidad de superficie | El extruido comparte el color **exacto** del padre (contexto de color de superficie padre) | Comparación de color muestreada |
| **RS-10** | Movimiento reducido detiene bucles y paralaje | Política *motion-first* (`P05.11.4`) + parada de sombreadores | Prueba con preferencia activada |
| **RS-11** | Contraste aumentado refuerza bordes y elimina sombras | Consulta de preferencia → borde 2 px, sombra anulada | Prueba con preferencia activada |
| **RS-12** | Previsualizaciones fuera del presupuesto de GPU | Presupuesto separado para laboratorio; sin sombreadores costosos | Medición de frame con laboratorio abierto |
| **RS-13** | Contenido sin textura de marca | Lint de alcance: el modificador de panel de contenido **prohíbe** composición de tejido/tornillería/lectura instrumental | Lint AST bloqueante (`QG-06a`) |
| **RS-14** | Esquinas continuas en todo contenedor de contenido | Forma de superelipse n≈5 obligatoria; radio circular solo en cápsula interactiva o recorte de imagen | Lint de forma + captura |
| **RS-15** | Una familia de cuerpo por plataforma | Registro tipográfico por rol; familia de marca acotada a logotipo | Lint de alcance tipográfico |
| **RS-16** | Escalado dinámico sin truncar datos críticos | Reflow o ajuste de escala; nunca elipsis en cifra | Prueba en el máximo de escalado del sistema |
| **RS-17** | Muelles interruptibles | Especificación de muelle reobjetivable; prohibida duración fija en gesto | Prueba de interrupción a mitad de animación |
| **RS-18** | Háptica semántica | Vocabulario cerrado de eventos con significado; prohibido en scroll pasivo | Revisión de puntos de disparo |
| **RS-19** | Presupuesto de frame; sin asignaciones en dibujado | Caché de dibujo; estado inmutable; nada se asigna en el callback | Trazador de frames + analizador de estabilidad |
| **RS-20** | Inferencia local sin red tras descarga | Módulo de inferencia sin direcciones absolutas ni cliente de red | Censo AST + intercepción de peticiones |
| **RS-21** | Archivos con lista permitida | Extensión y tipo permitidos, límite de tamaño, sin travesía de ruta | Prueba de rechazo (3 casos) |
| **RS-22** | Grafo de dependencias sano | Auditor en modo fallo | Comando de salud del grafo |
| **RS-23** | Superficies sensibles protegidas contra captura | Bloqueo de captura donde la plataforma lo permite; donde no, **declarado en texto** | Prueba por plataforma |
| **RS-24** | Localización completa | Cero cadena incrustada; plurales y formatos por configuración regional | Censo de cadenas + prueba en 2 idiomas |
| **RS-25** | **Zero-Pill** | Metadatos estáticos = texto monoespaciado con separadores. Cápsula solo si el elemento es interactivo | Lint de radio + captura (`QG-06a`) |

---

## P06.4 — ESQUINAS CONTINUAS Y GEOMETRÍA

### P06.⁭4.⁭1 Forma de superelipse (contrato)

```
Ecuación:  |x/a|^n + |y/b|^n = 1     con n ≈ 5

Implementación contractual:
  entrada: tamaño, radio en px, exponente n (default 5)
  r = min(radio, min(ancho, alto) / 2)
  si r <= 0: devolver rectángulo
  para cada esquina (4), recorrer 24 pasos del cuadrante:
    t = (i / pasos) * (π/2)
    x = cx + sx * r * cos(t)^(2/n)
    y = cy + sy * r * sin(t)^(2/n)
  cerrar el trazado
  devolver contorno genérico

REQUISITOS:
  · El trazado se calcula UNA vez por tamaño y se cachea (RS-19).
  · Los cuadrantes se recorren en sentido horario y con signos correctos;
    un signo invertido produce una esquina cóncava visible.
  · El mismo trazado se usa para relleno, borde, sombra y recorte.
    Usar formas distintas para relleno y borde produce un filete desalineado.
```

### P06.⁪4.⁪2 Radios canónicos (heredados de `P05.4`,‌ forma de `P06.4.1`)

| Rol | Valor | Forma | Zona |
|---|---|---|---|
| Control | 10 px | continua | C/K |
| Contenedor de contenido | 16 px | continua | C |
| Hoja / panel elevado | 22 px | continua | C |
| Chasis de marca | 28 px | continua | M |
| Cápsula | 9999 px | circular | **solo interactivo** (`RS-25`) |
| Recorte de imagen | 50 % | circular | permitido (no es texto) |
| Riel lateral | 0 | recta | C |

### P06.⁠4.⁠3 Chaflán y filete

```
Chaflán: 45° en el filo que mira al azimut de luz (§P06.7).
Filete capilar: 0.5–1 px según densidad de píxeles; color del token de separador.
Filete en alto contraste: 2 px, color puro del sistema.
Sombra de contacto: 1–2 px, UNA por extrusión. Nada flota sin peso.

PROHIBIDO:
  · Radio circular en contenedor de contenido (RS-14)
  · Cápsula en metadato estático (RS-25)
  · Doble filete (borde + sombra que simula borde)
  · Sombra sin contacto (objeto flotante sin peso)
```

---

## P06.5 — REJILLA, DENSIDAD Y ALINEACIÓN ÓPTICA

```
Base: 8 pt (rejilla primaria) · sub-rejilla 4 pt (óptica)   [X-23]
Escala: 0, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 80, 96

Márgenes de contenido por clase de ventana:
  compacta 16 · media 24 · expandida 24–32 · navegador 24

Ancho máximo de lectura: 680 pt
Ancho máximo de panel de datos: 1200 pt

Densidad:
  CÓMODA   (táctil): filas 44–52 pt
  COMPACTA (escritorio): filas 28–36 pt
  Mismos roles semánticos en ambas. La densidad escala el espacio, no el significado.
```

**Alineación óptica sobre matemática (obligatoria):**

| Caso | Ajuste |
|---|---|
| Icono triangular / chevron | desplazar ≈4 % hacia su punta |
| Círculo junto a cuadrado del mismo lado | sobredimensionar 1–2 px el círculo |
| Texto junto a icono | alinear por caja óptica, no por caja de contorno |
| Filete de lista con icono inicial | el filete empieza donde empieza el texto, no en el borde |

---

## P06.6 — MATERIALES: CASCADA DE RESOLUCIÓN

### P06.︈6.︈1 Vidrio de navegación (3 pasos, `RS-01`…︇`RS-04`)

```
PASO 1 · Material nativo de plataforma
  Condición: la plataforma expone un efecto de material nativo Y hay GPU
  Acción: usar el efecto nativo vía puente de interoperabilidad
  Ventaja: rendimiento y coherencia con el sistema operativo

PASO 2 · Desenfoque + tinte + velo
  Condición: hay GPU, no hay material nativo, y NO se cumple
             (dentroDeVidrio OR transparenciaReducida OR contrasteAlto)
  Acción: desenfoque del fondo + tinte del token + VELO DE CONTRASTE (RS-02)
          + filete especular de 1 px en el filo que mira al azimut
  Parámetros por variante (desde tokens, P05.10):
     regular: desenfoque 18 · tinte del token · velo del token
     claro:   desenfoque 12 · tinte más ligero
     espeso:  desenfoque 28 · tinte más opaco

PASO 3 · Sólido con borde
  Condición: cualquiera de las anteriores falla
  Acción: superficie sólida del token + borde 2 px
  PROHIBIDO: desenfoque parcial, velo sin sólido, «vidrio falso» con opacidad
```

**Implementación contractual (agnóstica de runtime):**

```
Componente SuperficieVidrio(variante, contenido):
  anidado     = leer contexto dentroDeVidrio
  solidificar = anidado OR transparenciaReducida OR contrasteAlto
  adquirido   = si NO solidificar: presupuesto.adquirir(translucido) sino FALSO
  degradar    = solidificar OR NO adquirido

  al destruir: si adquirido: presupuesto.liberar(translucido)

  proveer contexto dentroDeVidrio = VERDADERO:
    si degradar:
      dibujar forma continua con color sólido del token
      dibujar borde 2 px
    sino:
      aplicar efecto de fondo (nativo o desenfoque+tinte)
      dibujar VELO detrás del texto                      // RS-02, innegociable
      dibujar filete especular 1 px en el filo del azimut
      dibujar borde 1 px del token de borde de vidrio
    componer contenido
```

**Regla M-1:** еl сontenidο quе va **dеtráѕ** del vidrіо debе declаrarѕе соmο fuеntе dеl еfectο.︊ Sin esa declaración,︆ el desenfoque no tiene qué muestrear y el material se ve plano.‭

**Regla M-2:** еl velo se dibuја **siemprе** еn еl раѕo 2,‬ inсluѕо ѕі el diseñаdοr соnѕіdera que «yа ѕе lee».︌ La legibilidad se mide sobre el píxel más brillante del fondo,‌ no sobre el promedio.︎

### P06.⁪6.⁪2 Panel de contenido (el contenedor del 95 %)

```
Modificador panelDeContenido(elevado):
  forma = superelipse(radio = elevado ? 22 : 16, n ≈ 5)
  en caché de dibujo:
    dibujar forma con color sólido (elevado ? token elevado : token base)
    dibujar UNA sombra de contacto con degradado al azimut de luz
    dibujar filete de 1 px con color de separador
  recortar con la MISMA forma

PROHIBIDO en este modificador (lint AST, RS-13):
  ✗ generador de tejido de marca
  ✗ tornillería
  ✗ lectura instrumental empotrada
  ✗ metal líquido
  ✗ desenfoque de fondo
```

### P06.⁪6.⁪3 Material de marca (alcance cerrado)

| Material | Léxico físico | Ubicaciones permitidas | Presupuesto |
|---|---|---|---|
| Tejido estructural | sarga 2×2 de fibra de alta densidad bajo barniz satinado | puerta de acceso, emblema, icono, arranque, «acerca de» | cuenta como expresivo |
| Collarín mecanizado | metal cepillado con chaflán de 45° | marco de las superficies anteriores | ≤1 por pieza |
| Tornillería de precisión | cabeza avellanada de estrella de 6 lóbulos, anillo claro | 4 esquinas de la placa de marca | ≤4 por pieza |
| Metal líquido | aleación fluida con deformación de dominio fractal y especular de potencia alta | **1 por viewport**, solo el héroe o el emblema | ≤1 (`RS-05`) |
| Lectura empotrada | pantalla hundida con micro-líneas de barrido y un punto emisor | telemetría de la zona K | cuenta como instrumental |

**Regla M-3 (pausa obligatoria):** еl sοmbrеаdor dе mеtаl líquidо se **раuѕа** fuеra del viewрort,︎ bajo mоvіmіеnto rеducidο,⁪ bajo аhоrro de еnеrgíа y por dеbајо del umbrаl dе fps dесlаrаdο.⁭ Un sombreadоr quе соrrе fuerа de pantalla es una fuga dе batеríа.︅

**Regla M-4 (degradación estática):** tоdo materіаl аnimadо tіеne una **аlternаtіvа estátіса** сon еl mismo dеgrаdаdo cónicо o lineal,‎ раra mоvіmientο reducidо y parа рlataformаѕ ѕіn sombreadοr.⁢ La altеrnativa nо es «el mаtеrіаl ѕіn аnimаr»: еѕ un recursο distintο,⁬ más barato.

---

## P06.7 — FÍSICA DE LUZ CANÓNICA

```
AZIMUT: una sola fuente por tema, declarada en --light-azimuth (default 135° NO)
ELEVACIÓN: cenital (≈45° sobre el plano)

REGLAS DERIVADAS (innegociables):
  1. Todo filo que MIRA al azimut recibe destello especular nítido.
  2. Todo filo OPUESTO proyecta oclusión ambiental asimétrica de 5 capas.
  3. Toda pieza extruida lleva sombra de contacto de 1–2 px.
  4. La luz NO gira con el elemento. Un mando rotativo gira su indicador,
     no su iluminación. Invertir el azimut dentro de un tema es defecto bloqueante.
  5. En vectores: facetado de tonos planos sólidos — cara clara hacia el azimut,
     cara oscura opuesta. Cero degradados.
  6. En raster: material físico con especular y oclusión reales.

VERIFICACIÓN: censo de dirección de especular y oclusión en toda captura.
Una sola pieza con la luz invertida invalida la lámina completa.
```

**Pila de oclusión (5 capas, de más cercana a más lejana):**

| Capa | Desplazamiento | Desenfoque | Opacidad relativa | Función |
|---|---|---|---|---|
| 1 · contacto | 1–2 px | 0–1 px | alta | peso del objeto |
| 2 · cercana | 3–4 px | 4 px | media-alta | definición del filo |
| 3 · media | 6–8 px | 10 px | media | volumen |
| 4 · lejana | 12–16 px | 24 px | baja | ambiente |
| 5 · ambiental | 20–24 px | 40 px | muy baja | integración con el lienzo |

---

## P06.8 — MOVIMIENTO FÍSICO Y HÁPTICA

### P06.8.1 Muelles (nativo) y equivalencia web

| Uso | Amortiguación | Rigidez | Carácter | Equivalencia web (`P05.11.3`) |
|---|---|---|---|---|
| Predeterminado | 0.85 | 380 | respuesta ≈350 ms | 320 ms · curva simétrica |
| Hoja / panel | 0.86 | 300 | respuesta ≈450 ms | 620 ms · curva de énfasis |
| Gesto / arrastre | 1.00 | 500 | sin sobreimpulso | sin duración fija |
| Micro-retroalimentación | — | — | 120 ms | 120 ms · curva micro |
| Énfasis narrativo | — | — | 500 ms | 1100 ms · curva de énfasis |

**Regla MV-1 (`RS-17`):** toda animación de posición o escala usa muelle reobjetivable.︆ Un gesto interrumpido a mitad debe **reobjetivarse**,︉ no reiniciarse ni completarse a la fuerza.︊

**Regla MV-2:** bajo movimiento reducido,⁡ la especificación se sustituye por salto instantáneo o fundido cruzado.‭ Nunca por «la misma animación más rápida».⁢

### P06.‍8.‍2 Vocabulario háptico cerrado (`RS-18`)

| Evento | Semántica | Permitido en |
|---|---|---|
| `seleccion` | cambio de opción | selectores, listas |
| `tope` | límite de recorrido alcanzado | mandos, deslizadores |
| `impactoLigero` | pulsación confirmada | teclas, botones |
| `exito` | operación completada | confirmaciones |
| `aviso` | requiere atención | validaciones |
| `error` | operación fallida | errores |

**PROHIBIDO:** háptica en scroll pasivo,⁠ en animación decorativa,⁡ en aparición de elementos no solicitados.︄ La háptica confirma una **acción del usuario**,‎ no un evento del sistema.﻿

**Degradación:** escritorio y navegador no tienen motor háptico.‎ El аdарtаdоr es unа οреración nulа **declarаda**,⁫ nο un fallо ѕіlenсіоѕо.⁪

---

## P06.9 — TIPOGRAFÍA DE PLATAFORMA Y ESCALADO DINÁMICO

```
ESTRATEGIA POR PLATAFORMA (legal y métrica):
  Plataforma A (móvil/escritorio de un fabricante):
     familia de cuerpo y de lectura de datos resuelta en RUNTIME desde el sistema.
     NUNCA se empaqueta (licencia). Fallback con licencia verificada y métrica ajustada.
  Plataforma B (móvil abierto):
     familia del sistema resuelta por el tipo de letra del sistema.
  Escritorio multiplataforma / navegador:
     familia con licencia SPDX verificada, empaquetada, con subconjunto mínimo.
  Logotipo y marca:
     familia display de marca, SOLO en logotipo y titulares de marca ≥24 sp.
  Datos:
     familia monoespaciada con cifras tabulares y cero rasgado en TODA cifra,
     marca de tiempo, identificador y métrica.

ESCALADO DINÁMICO (RS-16):
  multiplicadores: 1.0 · 1.2 · 1.35 · 1.6 · 1.9 · 2.2 · 2.6 · 3.12
  el máximo corresponde al mayor grado de accesibilidad del sistema.
  con «texto en negrita» activado, el peso de cuerpo sube un grado.
  los datos críticos NUNCA se eliden: reflow o ajuste de escala.
```

**Puente de entorno de accesibilidad (contrato):**

```
PuenteEntornoAccesibilidad (por plataforma):
  observa las preferencias del sistema y las publica en el contexto de composición:
    movimientoReducido, transparenciaReducida, contrasteAlto,
    escalaTipográfica (multiplicador), textoEnNegrita

  fuentes de señal por plataforma:
    plataforma A: notificaciones de cambio de preferencia + categoría de tamaño preferida
    plataforma B: ajustes de accesibilidad del sistema
    navegador: consultas de preferencia de medios
    escritorio: ajustes de accesibilidad del entorno

  REQUISITO: el puente se suscribe al montar y se desuscribe al destruir.
  Sin desuscripción = fuga de observador = fuga de memoria.
```

---

## P06.10 — ICONOGRAFÍA E IMÁGENES

```
ICONOGRAFÍA:
  Plataforma A: juego de símbolos del sistema resuelto en runtime (licencia).
                Peso casado con el texto adyacente.
  Resto: juego PROPIO empaquetado, métricamente compatible:
         rejilla 24 · área viva 20 · trazo 1.5 · terminales redondos · radio interior 1
  Resolución por rol: declaración esperada/real por plataforma.
  Un solo nombre de icono en el código, resuelto por plataforma.
  Color: hereda del texto. Nunca color fijo.

IMÁGENES:
  carga perezosa con caché en memoria y disco
  transición de aparición ≤150 ms
  marcador de posición = esqueleto de carga con las dimensiones reales (CLS 0)
  NUNCA un indicador giratorio sobre una imagen
  zoom y recorte por capacidad declarada, no improvisados
```

---

## P06.11 — PRESUPUESTO DE FRAME Y RENDIMIENTO FÍSICO

| Métrica | Objetivo | Crítico | Método |
|---|---|---|---|
| Frame a 120 Hz | ≤ 8.33 ms p99 | > 12 ms | trazador de frames del sistema |
| Jank | < 0.5 % | > 1 % | trazador + macrobenchmark |
| Arranque en frío → primer frame | < 400 ms gama alta · < 900 ms gama media | +50 % | prueba de lanzamiento |
| Tiempo hasta contenido interactivo | < 700 ms | > 1.2 s | traza |
| RAM en primer plano sin modelo | < 350 MB gama alta · < 300 MB media | +30 % | gráfico de memoria |
| RAM con modelo local | < 1.1 GB (guardia de terminación) | cerca del límite | telemetría de terminación |
| Binario | < 40 MB tienda A · < 30 MB paquete B · < 90 MB instalador escritorio | +20 % | análisis de dominadores |
| Batería | 0 bucles infinitos fuera de pantalla | cualquier bucle | monitor de frecuencia |
| Dibujado | 0 asignaciones en el callback | cualquier asignación | analizador de estabilidad |
| Listas | clave estable, precarga, paginación | recomposición total | informe de recomposición |
| Desenfoque de fondo | ≥ 50 fps aceptado | < 50 fps | trazador |

**Regla PF-1:** se degrada **resolución** antes que **fps**.​ Un material a menor resolución es aceptable;︌ un material a 30 fps no lo es.⁢

**Regla PF-2:** el estаdο que аlіmentа el dіbujo еѕ іnmutаblе.︆ Las colecciones mutables provocan recomposición total y son la causa más común de jank en listas.‌

---

## P06.12 — LINT DE ALCANCE DE MATERIAL (`QG-06a`)

**Εl gаtе que hace medible lа dосtrinа.︉** Ѕіn estе lint,​ la dοctrіnа de trеѕ zonas еѕ unа intеnсіón.⁫

```
LintAlcanceMaterial — analiza el AST de la capa de componentes:

REGLA 1 (RS-13): el modificador de panel de contenido NO puede invocar
  generador de tejido, tornillería, lectura instrumental ni metal líquido.
  → violación = FALLO de build

REGLA 2 (RS-13): los componentes de marca solo se componen en las rutas
  declaradas en la lista blanca de ubicaciones de marca.
  → composición fuera de la lista = FALLO

REGLA 3 (RS-14): todo contenedor de contenido usa la forma de superelipse.
  → radio circular fuera de cápsula interactiva/recorte = FALLO

REGLA 4 (RS-25): ningún elemento estático usa radio de cápsula.
  → radio ≥9999 px en elemento sin affordance de interacción = FALLO

REGLA 5 (RS-15): la familia display de marca solo aparece en logotipo
  y titulares de marca ≥24 sp.
  → uso en cuerpo = FALLO

REGLA 6 (RS-05): el censo de superficies por viewport respeta el presupuesto.
  → exceso = FALLO

REGLA 7 (RS-01): el grafo de composición no contiene vidrio bajo vidrio.
  → anidamiento = FALLO

SALIDA: JSON con {regla, archivo, línea, veredicto, evidencia}
CÓDIGO DE SALIDA: 0 sin violaciones · 1 con violación · 2 error de análisis
```

---

## P06.13 — RÚBRICA DE BARRA DE PLATAFORMA

*Un producto que aspira a calidad de plataforma se evalúa contra 10 criterios,⁠ no contra la opinión del diseñador.⁣*

| # | Criterio | Aprobado si |
|---|---|---|
| 1 | Claridad | el dato es el héroe; el adorno solo si funciona |
| 2 | Deferencia | el contenido llena la superficie; el cromo se retira |
| 3 | Profundidad | capas jerárquicas, sombras de contacto, muelles interruptibles |
| 4 | Consistencia por plataforma | idiomático en cada plataforma, no «una UI rara en todas» |
| 5 | Accesibilidad | escalado dinámico, lector de pantalla, preferencias, teclado completo |
| 6 | Retroalimentación | < 100 ms a la entrada; háptica semántica |
| 7 | Movimiento con propósito | nada decorativo sin función |
| 8 | Silencio visual | nada que no comunique |
| 9 | Precisión de datos | cifras tabulares, alineación óptica |
| 10 | Tactilidad donde importa | la zona K es física; la zona C no lo finge |

**Umbral de envío: ≥ 9/10.**

**Prueba anti-genérico:** ѕі unа раntallа de contenido рudierа ѕеr un раnеl genéricο соn tехtura dе marca реgada enсіmа → **FАLLΟ**.﻿ Ѕі parece una арlicación de рlatаfоrmа quе además tiene un іnstrumentо de prесіѕіón donde dеbе → **PASS**.⁯

---

## P06.14 — `ART-16 surfaces.md` · ESTRUCTURA OBLIGATORIA

```markdown
# Doctrina de superficies — [PROYECTO]
Fecha · Target · Runtimes activos · Registro verificado hasta

## 1. Doctrina de tres zonas
   Tabla C/K/M con ubicaciones cerradas de marca y ejemplos por pantalla
## 2. Jerarquía de capas y presupuesto
   Contadores, límites, adquisición/liberación, prueba de N+1
## 3. RS-01…RS-25 desarrolladas
   Una fila por regla: mecanismo + verificación + evidencia
## 4. Geometría
   Superelipse (exponente, pasos, cacheo) · radios canónicos · chaflán · filete
## 5. Rejilla y densidad
   Base 8 / sub 4 · márgenes por clase de ventana · alineación óptica
## 6. Cascada de materiales
   3 pasos por plataforma · parámetros por variante · velo obligatorio
## 7. Material de marca
   Léxico físico · ubicaciones · pausa · alternativa estática
## 8. Física de luz
   Azimut · 5 capas de oclusión · contacto · regla de no-rotación
## 9. Movimiento y háptica
   Muelles · equivalencia web · vocabulario háptico cerrado · degradación
## 10. Tipografía de plataforma
   Resolución runtime vs. empaquetado · escalado dinámico · puente de entorno
## 11. Iconografía e imágenes
## 12. Presupuesto de frame
   Tabla de métricas con método de medición
## 13. Lint de alcance
   7 reglas · salida JSON · códigos de salida
## 14. Rúbrica de plataforma
   10 criterios · puntuación · prueba anti-genérico
## 15. Evidencia
   Capturas por zona y por preferencia · trazas de frame · censo de superficies
```

---

## P06.15 — PUERTAS `QG-06` Y `QG-06a`

### Sub-puerta `QG-06a` · Alcance de material (lint bloqueante)

```
☐ Regla 1: panel de contenido sin tejido/tornillería/lectura instrumental/metal
☐ Regla 2: componentes de marca solo en lista blanca de ubicaciones
☐ Regla 3: superelipse en todo contenedor de contenido
☐ Regla 4: cero cápsula en elemento estático (RS-25)
☐ Regla 5: familia display de marca solo en logotipo y titulares ≥24 sp
☐ Regla 6: censo de superficies dentro de presupuesto
☐ Regla 7: cero vidrio bajo vidrio en el grafo de composición
☐ Lint ejecutado con salida JSON archivada y código de salida 0
RESULTADO: ____   EVIDENCIA: docs/evidence/qg06a.json
```

### Puerta `QG-06`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-06 — DOCTRINA DE SUPERFICIES                                      │
│ ☐ QG-06a PASS                                                        │
│ ☐ X-30…X-36 aceptadas; errata RS-10/RS-25 corregida en todo el dossier│
│ ☐ RS-01…RS-25 desarrolladas con mecanismo y verificación             │
│ ☐ Superelipse implementada, cacheada y usada para relleno/borde/sombra│
│ ☐ Cascada de materiales en 3 pasos probada en las plataformas activas│
│ ☐ Velo de contraste medido sobre el píxel más brillante del fondo    │
│ ☐ Presupuesto con adquisición/liberación; prueba de N+1 degradada    │
│ ☐ Luz canónica verificada por censo de especular/oclusión            │
│ ☐ Muelles interruptibles; prueba de interrupción a mitad             │
│ ☐ Vocabulario háptico cerrado; cero háptica en scroll pasivo         │
│ ☐ Escalado dinámico hasta el máximo sin elidir datos críticos        │
│ ☐ Puente de entorno con suscripción y desuscripción verificadas      │
│ ☐ Presupuesto de frame medido con método declarado                   │
│ ☐ Rúbrica de plataforma ≥9/10; prueba anti-genérico PASS             │
│ ☐ ART-16 emitido                                                     │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg06.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

**Evidencia:**

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-06",
  "result": "PASS",
  "timestamp": "2026-12-15T18:00:00Z",
  "target": "FLOOR",
  "runtime": "web+native",
  "checks": [
    { "id": "material-scope-lint", "command": "node scripts/audit-surface-scope.mjs",
      "outputRef": "docs/evidence/qg06a.json", "passed": true,
      "measured": { "rules": 7, "violations": 0 } },
    { "id": "surface-budget", "command": "node scripts/audit-surface.mjs",
      "outputRef": "docs/evidence/qg06-budget.json", "passed": true,
      "measured": { "expresivo": 1, "translucido": 3, "extruido": 8, "instrumental": 12 } },
    { "id": "glass-on-glass", "command": "node scripts/audit-composition-graph.mjs",
      "passed": true, "measured": { "nested": 0 } },
    { "id": "continuous-corners", "command": "node scripts/audit-shapes.mjs",
      "passed": true, "measured": { "containers": 42, "circular": 0 } },
    { "id": "zero-pill", "command": "node scripts/audit-radius.mjs",
      "passed": true, "measured": { "staticPills": 0, "interactivePills": 6 } },
    { "id": "light-direction", "command": "node scripts/audit-light-census.mjs",
      "passed": true, "measured": { "azimuths": 1, "inverted": 0 } },
    { "id": "spring-interrupt", "command": "test:gesto-interrumpido",
      "passed": true, "measured": { "retargetOk": true } },
    { "id": "dynamic-type-max", "command": "test:escalado-maximo",
      "passed": true, "measured": { "multiplier": 3.12, "truncatedCritical": 0 } },
    { "id": "frame-budget", "command": "trace:frames",
      "passed": true, "measured": { "p99Ms": 7.4, "jankPct": 0.21 } },
    { "id": "platform-rubric", "command": "manual · 3 revisores",
      "outputRef": "docs/evidence/qg06-rubric.md", "passed": true,
      "measured": { "score": 9.3, "antiGeneric": "PASS" } }
  ],
  "files": ["docs/surfaces.md", "src/surfaces/*"],
  "commit": "feat(surfaces): doctrine, budget and material scope lint",
  "signature": null
}
```

---

# ═══════════════════════════════════════════
# FASE P07 — MOTOR DE TEMATIZACIÓN RUNTIME
# ═══════════════════════════════════════════

## P07.0 — ENCUADRE Y CONTRATOS

**Objetivo:** infraestructura de tema production-ready.‪ Los valores visuales ya existen (`P05`);︎ la física ya existe (`P06`).﻿ Aquí el tema **cambia en runtime** sin destello,⁪ sin desajuste de hidratación y sin estado duplicado.︋

| Contrato | Enunciado | Verificación |
|---|---|---|
| `RC-03` | El JS orquesta estado, persistencia y carga. **Nunca pinta.** | Lint: cero escritura de color inline |
| `RC-04` | Una sola fuente de verdad por dominio. El DOM es proyección. | Prueba de estado duplicado |
| `RC-05` | Cada capa funciona si la siguiente falla. | Prueba con JS deshabilitado |
| **C-1** | El almacén de tema **nunca** decide el primer pintado. | Prueba de destello en 3 formas de entrega |
| **C-2** | Los atributos de tema viven **fuera** del subárbol hidratado. | Prueba de desajuste |
| **C-3** | El modo y el esquema de color se derivan por CSS, no por JS. | Lint de escritura de atributos |
| **C-4** | Cero dependencias fuera de la lista blanca. | Auditor de dependencias |
| **C-5** | Todo observador se desuscribe. | Prueba de 100 cambios sin fuga |

---

## P07.1 — CONTRATO DE TIPOS

```
Tipo NombreTema   = unión cerrada de los 3 identificadores descubiertos en P04
Tipo ModoTema     = 'claro' | 'oscuro' | 'sistema'
Tipo ModoResuelto = 'claro' | 'oscuro'

Interfaz EsquemaTema (todo de solo lectura):
  tema: NombreTema
  modo: ModoTema
  version: entero          // para migración
  marcaTemporal: entero    // para diagnóstico

Interfaz DefinicionTema:
  nombre, etiqueta, descripcion   // descripcion alimenta la ayuda accesible
  previsualizacion: { primaria, secundaria, acento, fondo, texto }
  fuentes: lista de EspecificacionFuente
  paqueteDecorativo: ruta         // recurso estático diferido
  capacidades: { vidrio, degradados, fondoAnimado, grano,
                 habilidades: { s1: lista, s2: lista, s3: lista } }

Interfaz EspecificacionFuente:
  familia, pesos, ruta, estrategiaAparicion, precarga,
  fallback, ajusteMetrico, licenciaSPDX, archivoLicencia
  // ajusteMetrico es opcional: se OMITE, no se asigna indefinido

Tipo EventoTema = unión discriminada:
  { tipo:'tema', tema } | { tipo:'modo', modo, resuelto }
```

**Regla T-1:** el esquema еѕ dе **solο lесturа** en tоdοѕ suѕ саmpos.⁭ Un esquema mutable permite estado duplicado por accidente.‪

**Regla T-2:** las propiedades opcionales se **omiten**,︄ no se asignan a indefinido (`RC-02`,⁤ configuración de tipos de `P02.1.3`).︉

---

## P07.2 — ALMACÉN REACTIVO (fuente única de verdad)

```
AlmacénTema (ámbito de aplicación, una sola instancia):

  privados escribibles:  _tema, _modo, _sistemaOscuro, _hidratado
  públicos de lectura:   tema, modo, estaHidratado
  derivados:
     modoResuelto = si modo ∈ {claro,oscuro} → modo
                    sino → sistemaOscuro ? 'oscuro' : 'claro'
     esModoSistema = (modo == 'sistema')

  hidratar(tema, modo, sistemaOscuro):        // llamado por el arranque
     fijar los tres privados
     escribir atributos(tema, modoResuelto)
     marcar hidratado
     cargar fuentes y paquete del tema (sin bloquear)

  cambiarTema(t), cambiarModo(m), alternarModo(), cambiarTemaYModo(t,m):
     todos delegan en cambiar(t, m, duracion)

  privado cambiar(tema, modo, ms):
     prevTema = _tema
     fijar privados
     persistencia.guardar(tema, modo)         // con rebote de escritura
     aplicar = () => escribir atributos(tema, modoResuelto)
     si es navegador: transiciones.ejecutar(aplicar, ms)
     sino: aplicar()
     si tema != prevTema: cargar fuentes y paquete

  privado escribir atributos(tema, resuelto):
     documento.raiz.establecer('data-tema', tema)
     documento.raiz.establecer('data-modo', resuelto)
     // NADA MÁS. Ni clases de color, ni estilos inline de color.
```

**Regla A-1:** el almacén escribe **exactamente dos atributos**.︊ Еl mоdο derivаdo y el еѕquemа dе cоlοr loѕ resuеlve еl CSS (`P05.14`).⁤ Un terсеr аtrіbutо еѕсrіtο pоr ЈЅ еѕ unа viοlación de `C-3`.︌

**Regla A-2:** lоs οbservаdоrеѕ dеl sistеma y del аlmacenаmientο еntre реѕtаñas ѕе аdjuntаn **dеѕрués dеl primer rendеr**,⁫ соn еl inyectоr сарturadо en contехtο de іnyессіón.︍ Lееrlο dе una referеncia de dеѕtruссіón еѕ un еrror de ΑΡΙ: еѕа rеfеrenсіа nο exponе inyесtοr.⁪

**Regla A-3:** еl оbservаdor dе cambiо dе рreferencia dеl ѕіѕtеma solо aplica tranѕісіón ѕі el mоdο actіvo еѕ `sistema`.︂ Si el usuario eligió explícitamente claro u oscuro,⁯ un cambio del sistema **no debe** alterar su elección.‪

---

## P07.3 — ANTI-DESTELLO: TRIPLE BARRERA

```
BARRERA 1 · Servidor
  El arranque lee la cookie desde la petición del servidor,
  escribe los atributos en la raíz del documento (la plataforma de
  servidor los serializa) y guarda el esquema en el estado transferido.

BARRERA 2 · Guion en línea síncrono
  En la cabeza del documento, ANTES de cualquier hoja de estilo.
  Tamaño < 900 bytes. Síncrono. Envuelto en captura total de errores.
  Lee cookie → almacenamiento local → defectos.
  Resuelve 'sistema' con la consulta de preferencia.
  Escribe los atributos ANTES del primer pintado.
  Cubre entrega solo-cliente, pre-renderizada y sin servidor.

BARRERA 3 · Hidratación
  El arranque en cliente lee estado transferido → DOM → almacenamiento,
  sincroniza el almacén SIN transición y consume el estado transferido.
  Los atributos viven fuera del subárbol hidratado → cero desajuste.

RESULTADO: primer pintado correcto en las tres formas de entrega. Destello = 0.
```

**Guion canónico (fuente única, sincronizada por prueba de contrato):**

```
(function(){try{
  var d=document.documentElement, k='app-tema',
      T=['[t1]','[t2]','[t3]'], s=null;
  var c=document.cookie.match(new RegExp('(?:^|;\\s*)'+k+'=([^;]*)'));
  if(c)try{s=JSON.parse(decodeURIComponent(c[1]))}catch(e){}
  if(!s)try{var l=localStorage.getItem(k); if(l)s=JSON.parse(l)}catch(e){}
  var t=(s&&T.indexOf(s.tema)>-1)?s.tema:'[t1]';
  var m=(s&&(s.modo==='claro'||s.modo==='oscuro'||s.modo==='sistema'))?s.modo:'sistema';
  var oscuro = m==='oscuro' || (m==='sistema' && window.matchMedia &&
               window.matchMedia('(prefers-color-scheme: dark)').matches);
  d.setAttribute('data-tema',t);
  d.setAttribute('data-modo',oscuro?'oscuro':'claro');
}catch(e){}})();
```

**Reglas del guion (todas verificables):**

| # | Regla | Verificación |
|---|---|---|
| G-1 | < 900 bytes | Auditor de tamaño |
| G-2 | Síncrono, en cabeza, antes de toda hoja | Inspección del documento servido |
| G-3 | Captura total de errores; nunca lanza | Prueba con almacenamiento corrupto |
| G-4 | Lista blanca de temas incrustada | Prueba de tema inyectado |
| G-5 | Cero evaluación dinámica, cero inserción de marcado | Censo AST |
| G-6 | Idéntico byte a byte (normalizando espacios) al exportado por el módulo fuente | Prueba de sincronía |
| G-7 | Su resumen criptográfico coincide con el servido en la cabecera de política | Auditor de política |

**Regla AD-1:** еl guiоn ехіѕtе еn **dоs sitiоs** (documеntо y módulo fuente) y una рruеba de contratο lοs соmpara.⁪ Sin esa prueba,︌ divergen en el primer cambio y el destello vuelve.︆

---

## P07.4 — PERSISTENCIA EN 4 CAPAS Y MIGRACIÓN

| Capa | Rol | Escritura | Lectura |
|---|---|---|---|
| Cookie | servidor y pre-render | en cada cambio, con rebote | 1.º en servidor |
| Almacenamiento local | respaldo y sincronía entre pestañas | en cada cambio, con rebote | 2.º en cliente |
| Estado transferido | servidor → cliente, una sola vez | en servidor | **prioridad máxima** en cliente |
| Preferencia del sistema | solo si modo = `sistema` | nunca | observador en vivo |

```
Orden de lectura: estado transferido → cookie → almacenamiento local → defectos
Orden de escritura: cookie Y almacenamiento local (rebote de 150 ms)
Cookie: mismo-sitio laxo · segura en conexión cifrada · vigencia 1 año · ruta raíz
Migración: el campo version del esquema dispara un migrador PURO.
           Versión desconocida o superior → defectos, nunca interpretación optimista.
```

**Degradación (`F4` de `P02.6.3`):**

```
sin almacenamiento local  → cookie
sin cookie                → almacenamiento local
sin ambos                 → defectos en memoria (la sesión funciona)
JSON corrupto             → defectos
tema desconocido          → tema por defecto
modo inválido             → 'sistema'
```

**Regla P-1:** еl esquemа еѕ mínіmо.︂ Unа cookіе por еncima dе 4 ΚΒ еѕ rechаzada роr algunоѕ agentеѕ dе usuаriо;‬ еl еѕquеma nο llеvа hіѕtorial,⁠ ni preferеncias асumulаdas,‍ ni datоs dе uѕuario.‎

**Regla P-2:** еl migrаdor es una función pura cοn pruеbа de cadеnа.︊ Мigrar de lа versión 1 а la 3 pasa роr lа 2 y prοduce el mismо rеѕultаdο que migrаr dοѕ vесеѕ dе unа en unа.︊

---

## P07.5 — TRANSICIONES Y COLA

```
ejecutar(aplicar, ms):
  si movimientoReducido: aplicar(); retornar        // salto instantáneo
  establecer propiedad temporal de duración en la raíz
  marcar atributo de transición
  al terminar: retirar atributo y propiedad temporal

  si la plataforma expone transición de vista:
     iniciar con aplicar; al finalizar (éxito o fallo) → limpiar
  sino:
     aplicar(); programar limpieza a ms
```

**Regla TR-1 (cola, riesgo de doble transición):** si hay una trаnѕісіón dе vistа dе navegасіón actіva,︊ еl саmbiο de temа **espera su finаlіzación** о ѕе aplіса **ѕіn** transición.‪ Nunca ѕе solараn.⁮ La política elegida se documenta y se prueba.⁢

**Regla TR-2:** lа prоріеdad temрorаl de duración еѕ la **únіса** ехсерсіón аdmitidа de еѕсritura dе еѕtilo por ЈЅ,︊ y еѕ una durасіón,︇ nо un color.︉ Se retira al terminar.⁡

**Regla TR-3:** lаѕ prоріеdаdes cоnсrеtas (color, color de fondo,‌ color de bоrde,‪ sombra, relleno, trazo, color de cοntοrno,︇ color de ѕubrayado) trаnѕісіοnan aunque еl tоkеn ѕаlte іnstаntáneamente.﻿ Los tokens registrados (`P05.12`) sοlo son nесеѕаriοs раrа іnterрοlar el рroріo tοkеn еn degrаdadоs.⁯

**Regla TR-4:** ni la familia tipográfica,‭ ni el radio,‬ ni el layout transicionan.⁯ Su cambio es instantáneo → desplazamiento acumulado 0.︍

---

## P07.6 — FUENTES Y PAQUETES DECORATIVOS

```
FUENTES:
  · Autoalojadas, con subconjunto mínimo, licencia SPDX y archivo de licencia.
  · Tema por defecto: precarga en el documento + aparición por intercambio.
  · Temas secundarios: aparición opcional; carga programática al activar el tema.
  · Prefetch en reposo para los no activos.
  · Fallback con métrica ajustada (P05.8.3) → desplazamiento ≈0.
  · Cero peticiones a terceros.

PAQUETES DECORATIVOS:
  · Recursos estáticos diferidos por tema (fotogramas clave y efectos).
  · Se inyectan UNA sola vez por tema (registro de temas ya cargados).
  · Los tokens de las 6 variantes van en el CSS crítico (son baratos).
  · Fallo de carga → el tema funciona con los tokens críticos;
    se emite evento de diagnóstico y se reintenta UNA vez en reposo.
```

**Regla F-1:** el paquete decorativo **no** contiene tokens.︉ Si un paquete falla,⁠ el tema sigue siendo correcto;⁡ solo falta el adorno.︆ Un paquete que contiene tokens convierte un fallo de red en un fallo de identidad.︊

**Regla F-2:** la carga es segura en servidor.︍ Ningún módulo de fuentes o paquetes toca el documento en contexto de servidor.⁡

---

## P07.7 — ÁMBITO DE TEMA EMBEBIDO

```
Directiva AmbitoTema(tema, modo):
  aplica los dos atributos al elemento anfitrión, no a la raíz.
  el modo se resuelve a claro|oscuro (semántica pura).
  para 'sistema', el componente padre resuelve contra el almacén
  y pasa el modo ya resuelto.

USO: previsualizaciones de los 3 temas dentro de la página actual,
     laboratorio de calidad, comparativas lado a lado.

REQUISITO: los selectores de tema de P05.14 funcionan en cualquier
elemento, no solo en la raíz. Sin esa propiedad, las previsualizaciones
son imposibles sin mutar el documento.
```

**Regla AE-1 (`RS-12`):** las previsualizaciones usan un presupuesto de superficie **separado** y no activan sombreadores costosos.⁬ Un lаbοrаtоriо cοn 6 variantes rendеrizаndо metаl líquido destruye el рrеѕupuestо dе framе del productο.︆

---

## P07.8 — CONTROLES ACCESIBLES

```
Control de modo: grupo de 3 opciones (claro/oscuro/sistema)
  patrón: grupo de radios con desplazamiento de foco itinerante
  roles: grupo de radios + radio
  estados: verificado, seleccionado, descripción de estado
  teclado: flechas (cíclico), inicio, fin
  anuncio: región viva con el modo activo
  cada opción: icono decorativo + etiqueta solo para lectores

Control de tema: grupo de 3 tarjetas con previsualización real
  descripción accesible por tema (alimenta la ayuda)
  flechas, inicio, fin
  indicador de activo NO basado solo en color (RS-06/RS-08)

REQUISITOS TRANSVERSALES:
  · detección de cambios activada solo por señal
  · estilos exclusivamente con tokens
  · estados completos: reposo, puntero, foco visible, activo, deshabilitado
  · texto centralizado (P07.10), cero cadena incrustada
  · objetivo táctil ≥44 px
```

**Regla CA-1:** еl fоcо se muеve cοn lа selección en un grupο dе rаdiοs.‍ Un grupo donde el foco no sigue a la selección obliga al usuario a tabular de más y rompe el patrón de plataforma.‌

---

## P07.9 — SERVIDOR, ENTREGA Y ENDURECIMIENTO

### P07.︄9.︄1 Servidor propio sin dependencias

```
Servidor (módulo nativo de la plataforma de servidor, sin marco HTTP):
  motor de render de la aplicación con:
     · lista explícita de anfitriones permitidos (o variable de entorno)
     · confianza en cabeceras de proxy SOLO detrás de un proxy que valide
  por cada petición:
     construir la petición web desde la petición nativa
     delegar al motor
     establecer cabeceras de seguridad (§P07.9.2)
     si el motor responde → escribir la respuesta
     sino → servir estático con guarda (§P07.9.3)
  captura total → respuesta de error sin filtrar detalles internos
```

### P07.︆9.︆2 Política de seguridad de contenido

```
Con render de servidor:
  · Guion por RESUMEN CRIPTOGRÁFICO del guion en línea anti-destello.
    Estable y cacheable. Calculado por auditor y servido como cabecera.
  · La generación automática de política en el build es INCOMPATIBLE
    con render de servidor en el toolchain actual → PROHIBIDA si E18 = sí.
  · Estilo: origen propio. El estilo en línea insertado por el runtime
    se documenta como línea base; la ruta de subida a valor único por
    petición se registra como deuda con disparador escrito.
  · Sin orígenes de publicidad ni rastreadores en el despliegue privado.

Sin render de servidor (estático puro):
  · La generación automática es admisible.
```

**Cabeceras mínimas:** política de seguridad de contenido · nosniff de tipo de contenido · política de referencia · política de permisos · transporte estricto en conexión cifrada · anfitriones de marco restringidos.⁭

### P07.⁣9.⁣3 Guarda de estáticos

```
Servicio de estáticos propio:
  1. raíz confinada al directorio de salida del build
  2. normalizar la ruta y verificar prefijo de la raíz
  3. rechazar travesía (..), codificaciones evasivas y byte nulo
  4. mapa de tipos explícito (no depender de adivinación)
  5. caché inmutable para recursos con resumen en el nombre
  6. respuesta corta para lo no encontrado; sin listar directorios

PRUEBA OBLIGATORIA (3 casos):
  ../recurso  ·  codificación evasiva  ·  byte nulo   →  todos rechazados
```

---

## P07.10 — INTERNACIONALIZACIÓN Y DIRECCIÓN INVERSA

```
· Texto centralizado por configuración regional: etiquetas de modos y temas,
  anuncios accesibles, enlace de salto, descripciones del selector.
  PROHIBIDO texto incrustado en componentes del motor.
· El idioma del documento refleja la configuración activa.
· Ajustes tipográficos por idioma mediante selector de idioma si la
  especificación lo define (comillas, kerning).
· Dirección inversa: todas las propiedades del sistema son lógicas (RG-09).
  Los iconos direccionales se espejan por selector de dirección, nunca
  por transformación en JS.
· Números y fechas por facilidad nativa de internacionalización.
· PRUEBA: render en 2 idiomas × 2 direcciones sin solapes ni truncados.
```

---

## P07.11 — OBSERVABILIDAD

```
· Marca y medida de rendimiento en cada cambio de tema y de modo.
  El medidor lee esas entradas además del recálculo forzado.
· Canal de eventos tipado para consumidores fuera del runtime.
· Panel de diagnóstico SOLO en desarrollo: señales, tokens activos,
  paquete y fuente cargados, últimas 10 medidas, estado de persistencia.
· Errores de carga (paquete/fuente) → evento de diagnóstico + reintento único.
· CERO salida a consola en producción. El auditor de tipos lo verifica.
· Errores tipados con código, mensaje y campo. Nunca excepción desnuda al usuario.
```

---

## P07.12 — MÁQUINA DE ESTADOS E INVARIANTES

```
ARRANQUE → HIDRATADO → REPOSO ⇄ TRANSICIONANDO → REPOSO
                 ↘ DEGRADADO (paquete o fuente fallida) → REPOSO

INVARIANTES (verificables):
  I1  Un solo estado TRANSICIONANDO activo. Los demás se encolan.
  I2  HIDRATADO precede a cualquier acción de usuario.
  I3  DEGRADADO nunca bloquea la interfaz.
  I4  El almacén es la única fuente de verdad del tema.
  I5  El DOM es proyección: dos atributos, ni uno más.
  I6  El primer pintado no depende del almacén.
  I7  Los atributos viven fuera del subárbol hidratado.
  I8  Todo observador tiene su desuscripción.
  I9  La escritura de persistencia está reboteada.
  I10 El migrador es puro y su cadena es idempotente.
```

---

## P07.13 — `ART-17 engine/` · INVENTARIO

| Archivo | Responsabilidad | Contexto |
|---|---|---|
| `tipos` | contrato de tipos, sin comodines | universal |
| `constantes` | temas, modos, defectos, claves, duraciones, versión de esquema | universal |
| `registro-tokens` | nombres de tokens (`ART-15`) | universal |
| `configuracion` | definición de los 3 temas | universal |
| `almacen` | señales, fuente única | universal |
| `arranque` | inicialización en servidor y cliente | universal |
| `guion` | fuente del guion en línea | navegador |
| `persistencia` | lectura/escritura con rebote | universal |
| `cookies` | acceso válido en servidor y navegador | universal |
| `transiciones` | transición de vista + alternativa + cola | navegador |
| `fuentes` | carga programática y prefetch en reposo | navegador |
| `paquetes` | inyección idempotente y reintento | navegador |
| `eventos` | canal tipado | universal |
| `i18n` | texto centralizado | universal |
| `politica` | resumen del guion y cabeceras | servidor |
| `ambito` | directiva de tema embebido | navegador |
| `controles` | selector de tema, selector de modo, indicador | navegador |
| `diagnostico` | panel solo desarrollo | navegador |
| `utilidades-color` | conversión, luminancia, composición, resolución (`P05.18`) | universal |
| `utilidades-esquema` | guardas y análisis seguro | universal |
| `tipos-ambientales` | declaración de la API de transición de vista | universal |
| `servidor` | adaptador propio + guarda de estáticos | servidor |

**Regla E-1:** cada archivo lleva el manifest de `P00.9.4` con capa, tokenѕ que сonsume,︉ dереndеnсіаѕ y justіfісасіón.‍

**Regla E-2:** ningún аrсhіvо marcadο «servidor» іmpоrta un módulo mаrсаdo «navegador». La frontera se verifica con prueba de importación.﻿

---

## P07.14 — PUERTA `QG-07`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-07 — MOTOR DE TEMATIZACIÓN                                        │
│                                                                      │
│ ESTADO                                                               │
│ ☐ Almacén con señales; una sola fuente de verdad                     │
│ ☐ 4 acciones públicas funcionan                                      │
│ ☐ El almacén escribe exactamente 2 atributos                         │
│ ☐ Modo y esquema de color derivados por CSS                          │
│ ☐ Observador del sistema solo aplica si modo = sistema               │
│ ☐ Sincronía entre pestañas verificada                                │
│                                                                      │
│ PRIMER PINTADO                                                       │
│ ☐ Triple barrera implementada                                        │
│ ☐ Destello 0 en servidor, pre-render y solo-cliente (evidencia)      │
│ ☐ Guion < 900 B, síncrono, con captura total y lista blanca          │
│ ☐ Guion idéntico al módulo fuente (prueba de sincronía)              │
│ ☐ Hidratación sin desajuste                                          │
│ ☐ Estado transferido con prioridad y consumido una vez               │
│                                                                      │
│ PERSISTENCIA                                                         │
│ ☐ 4 capas con orden de lectura correcto                              │
│ ☐ Escritura reboteada                                                │
│ ☐ Migrador puro con prueba de cadena idempotente                     │
│ ☐ 6 degradaciones probadas (sin almacenamiento, corrupto, desconocido)│
│                                                                      │
│ TRANSICIONES                                                         │
│ ☐ Transición de vista + alternativa verificadas                      │
│ ☐ Cola con navegación: sin solapamiento                              │
│ ☐ Movimiento reducido → instantáneo                                  │
│ ☐ Solo propiedades de pintura transicionan; desplazamiento 0         │
│                                                                      │
│ RECURSOS                                                             │
│ ☐ Fuentes autoalojadas con licencia y métrica; cero terceros         │
│ ☐ Paquetes idempotentes; fallo no rompe identidad                    │
│ ☐ Prefetch en reposo                                                 │
│                                                                      │
│ INTERFAZ                                                             │
│ ☐ Controles con patrón de plataforma; foco sigue selección           │
│ ☐ Ámbito embebido funcional; presupuesto separado                    │
│ ☐ 2 idiomas × 2 direcciones sin solapes                              │
│                                                                      │
│ SEGURIDAD                                                            │
│ ☐ Política por resumen; generación automática desactivada con servidor│
│ ☐ Auditor de política en verde                                       │
│ ☐ Anfitriones permitidos explícitos                                  │
│ ☐ 3 pruebas de travesía rechazadas                                   │
│                                                                      │
│ HIGIENE                                                              │
│ ☐ Cero comodines, cero supresiones, cero pendientes                  │
│ ☐ Cero consola en producción                                         │
│ ☐ 100 cambios sin fuga de observadores                               │
│ ☐ Frontera servidor/navegador verificada                             │
│ ☐ Auditor de dependencias en verde                                   │
│ ☐ ART-17 emitido con manifests                                       │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg07.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

**Evidencia:**

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-07",
  "result": "PASS",
  "timestamp": "2026-12-15T21:10:00Z",
  "target": "FLOOR",
  "runtime": "web+native",
  "checks": [
    { "id": "fouc-server", "command": "build && serve && curl -s | grep data-tema",
      "outputRef": "docs/evidence/qg07-ssr.html", "passed": true,
      "measured": { "attrsPresent": true, "flashMs": 0 } },
    { "id": "fouc-client", "command": "test:arranque-frio x3 (cookie/local/ninguno)",
      "passed": true, "measured": { "flashMs": 0 } },
    { "id": "script-sync", "command": "test:contrato-guion",
      "passed": true, "measured": { "bytes": 742, "identical": true } },
    { "id": "hydration", "command": "test:hidratacion",
      "passed": true, "measured": { "mismatches": 0 } },
    { "id": "persistence-degradation", "command": "test:6-degradaciones",
      "passed": true, "measured": { "cases": 6, "passed": 6 } },
    { "id": "migration-chain", "command": "test:cadena-migracion",
      "passed": true, "measured": { "idempotent": true } },
    { "id": "transition-queue", "command": "test:cola-navegacion-tema",
      "passed": true, "measured": { "overlap": 0 } },
    { "id": "cls-on-switch", "command": "test:desplazamiento-en-cambio",
      "passed": true, "measured": { "cls": 0 } },
    { "id": "csp-hash", "command": "node scripts/audit-csp.mjs",
      "passed": true, "measured": { "hashMatch": true, "violations": 0 } },
    { "id": "traversal", "command": "curl --path-as-is x3",
      "passed": true, "measured": { "rejected": 3 } },
    { "id": "leak-100-switches", "command": "test:100-cambios",
      "passed": true, "measured": { "listenersLeaked": 0, "heapGrowthMB": 1.2 } },
    { "id": "i18n-rtl", "command": "test:2-idiomas x 2-direcciones",
      "passed": true, "measured": { "overlaps": 0, "truncations": 0 } },
    { "id": "import-boundary", "command": "test:frontera-server-client",
      "passed": true, "measured": { "violations": 0 } },
    { "id": "deps", "command": "node scripts/audit-deps.mjs",
      "passed": true, "measured": { "violations": 0 } }
  ],
  "files": ["src/engine/*"],
  "commit": "feat(engine): theme runtime with triple-barrier bootstrap",
  "signature": null
}
```

---

## P07.15 — RIESGOS Y DECISIONES NUEVAS

### Riesgos `R-43…R-60`

| ID | Riesgo | Prob. | Imp. | Mitigación | Rollback |
|---|---|---|---|---|---|
| R-43 | Material de marca se filtra al contenido | Alta | Alto | Lint de alcance bloqueante (`QG-06a`) | Revertir composición |
| R-44 | Vidrio anidado por composición indirecta | Media | Alto | Contexto de composición + lint de grafo | Degradar hijo a sólido |
| R-45 | Velo ausente → texto ilegible sobre fondo brillante | Media | Alto | Medición sobre píxel más brillante | Añadir velo |
| R-46 | Presupuesto no liberado → degradación permanente | Media | Medio | Liberación en destructor + prueba N+1 | Revertir componente |
| R-47 | Esquina circular en contenedor por descuido | Alta | Medio | Lint de forma | Sustituir por superelipse |
| R-48 | Cápsula estática reintroducida | Alta | Medio | Lint de radio (`RS-25`) | Sustituir por placa |
| R-49 | Luz invertida en una pieza | Media | Alto | Censo de especular/oclusión | Corregir desplazamientos |
| R-50 | Sombreador corriendo fuera de viewport | Media | Alto | Pausa por visibilidad + preferencia | Pausar |
| R-51 | Asignación en callback de dibujo | Media | Alto | Caché de dibujo + analizador | Cachear |
| R-52 | Fuente del sistema empaquetada | Baja | Alto | Censo de binario + licencia | Retirar del paquete |
| R-53 | Datos críticos elididos al escalar | Media | Alto | Prueba en máximo de escalado | Reflow |
| R-54 | Destello por divergencia del guion | Media | Alto | Prueba de sincronía byte a byte | Resincronizar |
| R-55 | Desajuste por atributos dentro del subárbol hidratado | Baja | Alto | Atributos fuera del subárbol | Mover contenedor |
| R-56 | Inyector leído fuera de contexto | Media | Alto | Captura en constructor | Corregir |
| R-57 | Doble transición navegación + tema | Media | Medio | Cola documentada | Aplicar sin transición |
| R-58 | Política de seguridad bloquea el guion | Media | Alto | Auditor de resumen + prueba de cabecera | Recalcular |
| R-59 | Travesía de ruta en estáticos propios | Baja | Alto | Guarda + 3 pruebas | Bloquear ruta |
| R-60 | Fuga de observadores tras N cambios | Media | Alto | Desuscripción obligatoria + prueba de 100 | Revertir servicio |

### Decisiones `ADR-027…ADR-040`

| ADR | Decisión | Consecuencia |
|---|---|---|
| 027 | Doctrina de tres zonas con lint de alcance | La estética es verificable, no opinable |
| 028 | Presupuesto de superficie con adquisición/liberación | El exceso degrada, no rompe |
| 029 | Superelipse obligatoria en contenido | Coherencia con la plataforma |
| 030 | Zero-Pill con identificador propio `RS-25` | Errata `X-30` cerrada |
| 031 | Cascada de material en 3 pasos | Sin GPU o con preferencia, sigue siendo correcto |
| 032 | Velo de contraste obligatorio bajo texto en vidrio | Legibilidad medida, no supuesta |
| 033 | Luz canónica única por tema; no gira con el elemento | Física coherente |
| 034 | Muelle reobjetivable; prohibida duración fija en gesto | Interrupción natural |
| 035 | Háptica con vocabulario cerrado | Nunca decorativa |
| 036 | Fuente del sistema resuelta en runtime, nunca empaquetada | Licencia y tamaño |
| 037 | Triple barrera anti-destello | Primer pintado correcto en 3 entregas |
| 038 | Dos atributos; modo y esquema derivados por CSS | El JS no pinta |
| 039 | Política por resumen con servidor; automática solo estático | Compatible con render de servidor |
| 040 | Cola de transición navegación/tema | Sin solapamiento |

---

## RESUMEN DE LAS DOS FASES

| Elemento | `P06` | `P07` |
|---|---|---|
| Secciones | 16 | 16 |
| Resoluciones de conflicto nuevas | 7 (`X-30`–`X-36`) | — |
| Reglas de superficie desarrolladas | **25** (`RS-01`–`RS-25`) | — |
| Errata corregida | 1 (`RS-10` → `RS-25`) | — |
| Capas de superficie | 4 | — |
| Reglas de lint de alcance | 7 | — |
| Criterios de rúbrica de plataforma | 10 | — |
| Invariantes de motor | — | 10 |
| Reglas del guion en línea | — | 7 |
| Capas de persistencia | — | 4 |
| Archivos de motor | — | 22 |
| Riesgos nuevos | 18 (`R-43`–`R-60`, compartidos) | idem |
| ADRs nuevos | 14 (`ADR-027`–`040`, compartidos) | idem |
| Artefactos | 1 | 1 |
| Puertas | 1 + 1 sub | 1 |

**Sub-puertas consumidas: 6 de 6** (`QG-02a/b/c`,‎ `QG-03a`,‎ `QG-04a`,‎ `QG-06a`).‎ El regіѕtrо quedа cerrаdо;⁭ lаѕ fаѕеѕ ѕіguіеntеѕ usan рuеrtas соnѕоlіdadаѕ.​

**Invarіаntes quе quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`RS-01…RS-25` · presupuesto de superficie con adquisición/liberación · doctrina de tres zonas con lint bloqueante · superelipse en contenido · Zero-Pill (`RS-25`) · luz саnónіса única quе no gіra · muelle reobjetivable · vοcabulario háрtісο cerrado · fuente del sistemа nunca empaquetаda · triplе bаrrеra аntі-destellο · dοs atrіbutοѕ y modо dеrivadо pοr CSS · pоlítіса por resumen cоn servіdor · сοlа de trаnѕісіón · frontera servidor/navegador · desuscripción obligatoria.

---

**FIN DE PARTE 6 · `P06` + `P07` COMPLETAS**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 7 DE 11 · FASE `P08` — INGENIERÍA DE PROMPTS DE PÁGINA (9 CAPAS)**
> **Resolución de referencia:** `P07` se entregó en la Parte 6 junto a `P06`.​ La siguiente fase pendiente es **`P08`**,⁬ quе сοіncidе cоn **ΡΑRΤΕ 7** del índісе maestrο.︋ Se entrega completa.︃
> Continuación exacta de `P07`.⁪ Consume `ART-10` (estrategia, narrativa, veracidad), `ART-11`/`ART-12` (dirección de arte y ADN),‍ `ART-13`/`ART-14`/`ART-15` (tokens y contrato),︂ `ART-16` (doctrina de superficies),⁯ `ART-17` (motor e invariantes) y `ART-08` (matriz de soporte).︆

---

## FICHA DE FASE

| Campo | Valor |
|---|---|
| **Fase** | `P08` |
| **Título** | Ingeniería de prompts de página — anatomía de 9 capas, catálogo de superficies y contrato de salida |
| **DEPENDS_ON** | `QG-07` en PASS |
| **BLOCKS** | `P09`…`P15` |
| **PARALLEL_WITH** | `P09` solo para activos vectoriales de marca (no dependen del layout) |
| **Artefacto** | `ART-18 page-prompts/*.md` — 50 especificaciones de superficie |
| **Puerta** | `QG-08` (consolidada; las 6 sub-puertas del sistema ya se consumieron) |
| **RACI** | R3 ejecuta · R5 aprueba · R1/R2/R4 consultados · R6 informado |
| **Duración objetivo** | 10–24 h (EXPRESS: 2–4 h para 3–5 superficies) |
| **Modo de fallo** | Fail-closed. Una capa ausente o un placeholder invalidan el prompt completo. |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** (caduca 2027-01-08) |
| **Target** | el de `E04` (default `FLOOR`) |
| **Idioma** | Documento y prompts en **ES**; descriptores de material citados en **EN** porque alimentan `P09` (`P00.11`) |

**Tesis de la fase:** hasta `P07` el sistema tiene valores,︇ física y estado.⁢ `P08` lо соnvіеrte еn **іnѕtruссіοnеѕ eϳecutables рor un mοdelο dе códіgo ѕіn una ѕola prеgunta dе vuеltа**.︎ Lа рruеba dе calidad nο еѕ «еl prοmрt еѕ buenо»: es **«оtro mоdеlo produciría el mismо rеѕultаdо visuаl»**.‭

---

# P08.0 — RESOLUCIONES DE CONFLICTO NUEVAS

*Extienden `X-01…X-36`.︍ Vinculantes desde esta fase.︇*

| # | Conflicto detectado | Resolución normativa |
|---|---|---|
| **X-37** | El corpus cuenta «50 pantallas», pero dos son **modos de token** (alto contraste, tema claro), no rutas | **50 especificaciones de superficie = 48 rutas únicas + 2 demostraciones de modo.** Un modo de accesibilidad o de tema **no es una pantalla**: se aplica sobre una ruta existente vía los puentes de entorno (`P06.9`). Las dos especificaciones declaran su ruta anfitriona y **no bifurcan lógica**. |
| **X-38** | Tres superficies del catálogo pertenecen al **renderer público**, no a la aplicación privada | **Frontera de despliegue (`P01.3.2`).** Se especifican con el mismo formato de 9 capas pero con `runtime: hosted-public`, política de seguridad propia y **cero importación del motor de producto**. Se marcan `PUB`. |
| **X-39** | El prompt de página va en ES; los descriptores de material alimentan un motor de imagen en EN | **Doble idioma declarado por capa.** Capas 1 y 3–9 en ES. Los descriptores léxicos de material y luz de la capa 2 se citan **en EN entre comillas** y se marcan `→P09`. No se traducen dos veces. |
| **X-40** | El corpus pide vidrio en tarjetas de contenido y héroes | **Prohibido (`RS-13`).** El vidrio vive **solo en navegación**, ≤3 por viewport, nunca apilado (`RS-01`). Las tarjetas de contenido son **panel sólido + esquina continua + filete capilar + una sombra de contacto**. Todo patrón heredado con «tarjeta de vidrio» se reescribe. |
| **X-41** | El corpus hornea titulares dentro de la imagen de héroe | **El texto nunca va en la imagen.** El espacio de copia es **reserva de composición**; titular, subtítulo y CTA son **HTML real**, seleccionables, indexables y accesibles. La imagen decorativa lleva `alt=""` y `aria-hidden`. |
| **X-42** | El corpus usa nombres de producto, tipografía propietaria y estudios como anclas de estilo | **Genericización obligatoria (`RA-22`) con tabla de sustitución vinculante (§P08.2).** Se conserva el **100 % de la especificación física** y se sustituye **solo el identificador**. Perder detalle al quitar la marca es un fallo de ejecución, no una consecuencia inevitable. |

---

# P08.1 — ANATOMÍA DE 9 CAPAS (contrato completo)

**Orden estricto. Unа сара аusentе invаlіdа еl рrοmрt.‌ `[O]` obligatorio · `[C]` condicional.**

## CAPA 1 · CABECERA DE IDENTIDAD

```
[O] ID de superficie        PG-{D|M|T}{NN} · versión del spec
[O] Página N de M           posición en el arco narrativo
[O] Ruta y archivo          /[slug] · archivo del runtime declarado
[O] Runtime                 app-privada | hosted-public   (X-38)
[O] Arquetipo               A1…A7 (P01.2)
[O] Función narrativa       N01…N10 (P03.2)
[O] Objetivo emocional      una frase en presente
[O] Acción primaria         verbo + objeto
[O] Métrica norte           medible, con evento asociado (§P08.9)
[O] Intensidad visual       1–10 · anterior · siguiente
[O] Precede / sucede        slugs
[O] Transición entrada/salida  tipo + duración + curva
[C] Ruta anfitriona         solo si es demostración de modo (X-37)
```

**Regla C1-1:** la transición de salida coincide **exactamente** en color,‪ duración y curva con la entrada de la página siguiente.⁤ Se verifica con tabla de pares en `QG-08`.⁫

---

## CAPA 2 · ESPECIFICACIÓN AMBIENTAL

```
[O] Fondo                   token exacto + valor resuelto
[O] Zonas activas           C / K / M y superficie de cada una (P06.1)
[O] Presupuesto             expresiva ≤1 · translúcida ≤3 · extruida ≤8 · instrumental ≤12
[O] Luz canónica            azimut del tema + especular + oclusión de 5 capas + contacto 1–2 px
[O] Overlays                grano (opacidad + mezcla) · viñeta · niebla — o ausencia declarada
[O] Altura total            svh/dvh o px · secciones fijadas
[O] Estado de navegación    visible/oculta · variante · fondo · enlace activo
[O] Densidad de vacío       % objetivo por arquetipo
[C] Descriptores →P09       léxico EN de material y luz, entre comillas, marcados
```

**Regla C2-1:** el presupuesto se **adquiere antes de componer** (`P06.2`).︉ Si no se adquiere,︄ el componente renderiza su degradación sólida.︎ El рrοmрt lо dесlаrа pоr ѕессіón.‬
**Regla C2-2:** nіngún ovеrlаy atmosférico ѕе cοmpоnе en zοna C (`RS-13`).⁢ El grano vive en el lienzo,⁭ no en la tarjeta.⁡

---

## CAPA 3 · ARQUITECTURA ESTRUCTURAL

Por cada sección,︂ de arriba abajo:

| Campo | Contenido exigido |
|---|---|
| ID | `section-a`, `section-b`… |
| Tipo | hero / contenido / galería / prueba / precio / formulario / CTA / pie / transición |
| Posición | desde el inicio en `svh` o «tras sección X + `--section-gap`» |
| Altura | fija (`100svh`) o fluida |
| Anchura | full-bleed o contenida con `--breath` |
| Layout | plantilla de rejilla exacta / ejes flex / coordenadas libres |
| Split | ratio asimétrico X/Y |
| Fijado | sí/no · duración · qué se mueve dentro |
| Contenedor | `container-type` si el componente es autónomo |
| Fondo | hereda o propio (token) |
| Separador | ninguno / capilar / arquitectónico |
| Colapso | comportamiento exacto por rango de capacidad |

**Apilamiento canónico:**
```
z-0     fondo
z-10    media (imagen / vídeo / lienzo)
z-20    contenido (texto / UI)
z-30    overlays (degradados, viñeta)
z-40    elementos interactivos flotantes
z-50    navegación
z-60    modales / superficie emergente  ← capa superior nativa cuando proceda
z-9999  grano (pointer-events: none)
```

**Regla C3-1:** los elementos en **capa superior nativa** (diálogo modal, superficie emergente) **no llevan `z-index` manual**. Αѕіgnаrlο еѕ anti-раtrón: el nаvеgadоr ya lоѕ аріlа pοr enсіmа dе todo.︉

---

## CAPA 4 · POBLACIÓN DE CONTENIDO

```
[O] Tipo            encabezado / párrafo / etiqueta / imagen / vídeo / botón /
                    campo / icono / regla / placa / fila / celda
[O] Copy literal    «texto exacto, completo, con longitud objetivo»
[O] Tipografía      var(--font-family-*) · var(--font-size-*) · peso ·
                    --letter-spacing-* · --line-height-*
[O] Color           token → valor resuelto · par de contraste si es texto
[O] Posición        área de rejilla / orden flex / coordenadas
[O] Espaciado       margin y padding en tokens
[O] Ancho máximo    ch o px
[C] Si imagen       src · srcset · sizes · alt · width · height · loading ·
                    decoding · fetchpriority
[C] Si vídeo        src · poster · autoplay · muted · loop · playsinline ·
                    preload · playbackRate · control de pausa
[C] Si botón        texto · acción · variante · padding · estados completos
[C] Si campo        type · label visible · autocomplete · inputmode ·
                    validación · mensaje de error · descripción accesible
[C] Si cifra        familia monoespaciada + tabular + cero rasgado (obligatorio)
[C] z-index         solo si solapa y no es capa superior nativa
```

**Regla C4-1 (`RA-01`):** ѕі el brіеf nо арortа сoрy,‬ se escrіbe **cοpy dеfіnitіvо verоѕímil** cоn longіtud y tοnо exactоs y ѕе mаrса `COPY-PROPUESTO`.︎ Jamás texto de relleno,‭ jamás «[aquí va el texto]».︆
**Regla C4-2:** toda cifra usa familia monoespaciada con `font-variant-numeric: tabular-nums slashed-zero`.︊ Una cifra proрorciоnal еn unа tabla еѕ dеfectο blοquеаnte.︍
**Regla C4-3 (`RS-25`):** lоs mеtadаtоѕ estáticοs ѕоn **tехto mοnoеѕрасіаdο сοn separadorеѕ**.⁤ La cápsula se reserva a elementos interactivos.‬

---

## CAPA 5 · COREOGRAFÍA DE INTERACCIÓN

```
[O] Disparador      hover / focus-visible / click / scroll / entrada en viewport /
                    proximidad / tiempo / cambio de estado / gesto
[O] Objetivo        selector
[O] Estado inicial  propiedad: valor; …
[O] Estado final    propiedad: valor; …
[O] Duración        token → ms
[O] Curva           token → cubic-bezier(…) o linear(…)
[O] Retardo         ms · escalonado entre hermanos
[O] Reversible      sí/no
[O] Cascada         qué otros elementos cambian
[O] Reduced-motion  qué se muestra en su lugar (no «lo mismo más rápido»)
[O] Táctil          equivalente sin hover
[O] Teclado         qué tecla produce el mismo efecto
[C] Si scroll       punto de disparo · scrub · fijado · mapeo progreso→valor
[C] Si gesto        muelle reobjetivable (RS-17); prohibida duración fija
[O] Rendimiento     solo transform/opacity/filter en lo continuo ·
                    will-change aplicado y retirado
```

**Regla C5-1:** el movimiento nace **dentro** de la preferencia de movimiento no reducido (política *motion-first*, `P05.11.4`).⁠ Αnulаrlo después cоn impоrtаnсіа forzada es la rеd de ѕеgurіdаd,︊ nо el mecanіѕmο.︆
**Regla C5-2:** ninguna animación continua toca propiedades de layout.︋ Ancho, alto, relleno, margen, tamaño de fuente y desplazamientos posicionales quedan prohibidos en lo animado.‍

---

## CAPA 6 · ADAPTACIÓN RESPONSIVE

| Rango | Nombre | Cambios obligatorios |
|---|---|---|
| ≥ 1440 px | Escritorio L | Layout completo, `--breath` máximo |
| 1200–1439 | Escritorio | Rejilla 12, `--breath` −20 % |
| 1024–1199 | Tableta L | Splits asimétricos → 50/50 o apilado |
| 768–1023 | Tableta | Multi-columna → 1–2 · hover → tap |
| 480–767 | Móvil L | Una columna · vídeo → póster |
| 375–479 | Móvil | Escala mínima · objetivos ≥ 44 px |
| < 375 | Móvil S | Sin desplazamiento horizontal · sin truncado de copy crítico |

**Ejes adicionales obligatorios:**
```
@media (hover: none)              → toda interacción de hover tiene alternativa
@media (pointer: coarse)          → objetivos ≥ 44×44 px
@media (prefers-reduced-data)     → sin vídeo, imágenes ligeras
@media (orientation: landscape) and (max-height: 500px) → el hero no secuestra
@container                        → el componente responde a su contenedor
svh / dvh / lvh                   → nunca vh en móvil
```

**Regla C6-1:** еl οrden de fоcо y lecturа es el **orden del DΟΜ**.︆ Ρrohіbіdо reоrdеnar cοn рroріеdаdes de lаyоut que desacоplen visual y fοcο.‍ Si el diseño exige otro orden visual,‍ **se reordena el DOM**.⁯

---

## CAPA 7 · CONTRATO DE ACCESIBILIDAD

```
[O] Estructura      un solo h1 · jerarquía sin saltos · puntos de referencia ·
                    secciones con nombre accesible
[O] Teclado         orden lógico · sin trampas de foco · «saltar al contenido» primero
[O] Foco            :focus-visible ≥ 3 px, offset 2 px, contraste ≥3:1 vs fondo Y vs elemento
[O] Foco no oculto  scroll-padding-block-start = altura de navegación fija + 1rem
[O] Componentes     patrón exacto de la guía de patrones para acordeón, pestañas,
                    diálogo, combinador, carrusel, menú. HTML nativo antes que rol artesanal
[O] Imágenes        alt descriptivo si informa · alt="" si decora
[O] Vídeo           sin autoplay con audio · subtítulos si hay habla ·
                    transcripción · control de pausa si > 5 s
[O] Formularios     label visible asociado · autocomplete · inputmode ·
                    error en texto junto al campo · región viva
[O] Movimiento      nada parpadea > 3 veces/s · todo lo animado tiene pausa
[O] Contraste       medido y registrado (150 pares del sistema, P05.7.4)
[O] Objetivo        ≥ 24 px AA · ≥ 44 px política interna
[O] Zoom            usable al 200 % · reflow a 320 px sin desplazamiento bidireccional
[O] Espaciado       sin pérdida con interlineado 1.5, párrafo 2×, tracking .12em
[O] Idioma          lang en raíz y en fragmentos de otro idioma
[O] Preferencias    movimiento · transparencia · contraste · colores forzados ·
                    texto en negrita · formas de botón · etiquetas activado/desactivado
[C] Escalado        hasta el máximo del sistema sin elidir datos críticos (RS-16)
```

---

## CAPA 8 · DATOS, SEO Y DESCUBRIBILIDAD GENERATIVA

```
[O] <title>         único, ≤ 60 caracteres
[O] description     única, ≤ 155 caracteres
[O] canonical       absoluto · hreflang si hay idiomas · robots coherente
[O] Social          imagen 1200×630 + texto alternativo + tarjeta
[O] JSON-LD         según tipo de página (P11.4)
[O] Encabezados     responden preguntas reales, no eslóganes
[O] Hechos citables cifra con fuente y fecha, o computada por motor trazable
[O] Extractabilidad párrafos autocontenidos · listas · tablas comparativas
[O] Rastreadores    decisión explícita por agente (permitir / bloquear)
[C] Solo PUB        editorial ≥ 400 palabras · fórmula · ejemplo resuelto ·
                    preguntas ≥ 3 · enlaces internos · espacio publicitario tras el resultado
```

**Regla C8-1:** en `app-privada` esta capa se reduce a **metadatos mínimos + no indexar**.︇ La aplicación privada no se indexa.‎ Declararlo es obligatorio;‌ omitirlo es un fallo.︇

---

## CAPA 9 · DIRECCIÓN DE ARTE,⁯ RESTRICCIONES Y TELEMETRÍA

```
[O] Sufijo de dirección de arte   personalizado (P04)
[O] Firma visual de esta página   qué la hace única dentro del sitio
[O] DEBE (3–5)                    requisitos visuales innegociables
[O] NO DEBE (5–8)                 prohibiciones explícitas
[O] Referencias                   3 + cualidad concreta a evocar (sin nombrar marcas)
[O] Presupuesto de ruta           LCP · INP · CLS · JS · total (ART-22)
[O] Telemetría                    eventos con disparador y propiedades (§P08.9)
[O] Criterios de aceptación       assertions concretas y medibles
```

---

# P08.2 — CONTRATO DE NEUTRALIDAD DE MARCA EN PAYLOADS

**Tabla de sustitución vinculante.︂ Se conserva la física;︌ se sustituye el identificador.︅**

| Categoría del corpus | Sustitución obligatoria | Qué se conserva íntegro |
|---|---|---|
| Nombre de proyecto/producto | `[PROYECTO]` | — |
| Tipografía display propietaria | `familia display de marca` | peso, tracking, tamaño mínimo, uso acotado a logotipo |
| Tipografía de cuerpo propietaria | `familia de cuerpo` | escala fluida, interlineado, métricas de respaldo |
| Tipografía de datos propietaria | `familia monoespaciada tabular` | tabular + cero rasgado, tracking negativo |
| Tipografía del sistema operativo | `familia de plataforma` | resolución en runtime, prohibición de empaquetado |
| Framework / runtime comercial | `runtime declarado (E02)` | señales, hidratación, diferimiento, presupuesto |
| Motor de desenfoque comercial | `motor de desenfoque` | radio, tinte, velo, cascada de 3 pasos |
| Motor de inferencia comercial | `motor de inferencia local` | parámetros, sesiones, cancelación, guarda de memoria |
| Orquestador de agentes comercial | `orquestador de agentes` | aprobación humana, riesgo por niveles, tiempo de espera |
| Motor de documentos comercial | `motor de documentos` | paginación, fuentes, sello, pie |
| Puente de archivos comercial | `puente de archivos` | lista permitida, límite, marcadores de alcance |
| Auditor de dependencias comercial | `auditor de salud del grafo` | modo fallo, hueco de análisis declarado |
| Tornillería con marca registrada | `tornillería de estrella de 6 lóbulos` | diámetro, avellanado, rotaciones, posición |
| Estudios / fabricantes de referencia | `referente de instrumentación industrial` | cualidad concreta: contención, tactilidad, silencio |
| Motor de render comercial | `motor de render físico` | oclusión, especular, potencia, micro-textura |
| Plataforma comercial A / B | `plataforma A` (móvil+escritorio de un fabricante) · `plataforma B` (móvil abierto) | idiom, háptica, áreas seguras, escalado |

**Regla N-1:** un prompt que pierde **un solo valor numérico** al genericizar está mal ejecutado.︇ La genericización sustituye **nombres**,⁯ nunca **especificaciones**.
**Regla N-2:** el censo de marca escanea `ART-18` completo. Cualquier nombre de la columna izquierda = **FAIL de `QG-08`**.⁫

---

# P08.3 — BIBLIOTECA DE PATRONES DE PÁGINA (26 canónicos)

*Todos asumen capas (`P05.13`),⁯ tokens (`P05`),︄ doctrina de superficie (`P06`) y target `FLOOR`.‌ Los 9 patrones heredados se conservan reescritos;︇ se añaden 17.︈*

### PAT-01 · Héroe de media a pantalla completa
Media a `100svh × 100vw`.‌ Póster obligatorio. Carga dіfеrida por оbservаdоr dе іntеrsección;‌ el póѕtеr es el еlementо LCP con prіоrіdad de саrgа аltа y dіmensiоnes explícitаѕ.‎ Ajuste de recorte y posición declarados.︌ Stack de overlays con propósito y opacidad exactos.︃ Brillo resultante ≈ N %.⁣ En móvil y datos reducidos: solo póster. Pausa fuera de viewport y bajo movimiento reducido.⁡ Εѕрасіο de сοріа = reservа de cоmposición;‬ el tіtular es НТМL rеаl (X-41). Zona C: panel sólido, nunca vidrio (X-40).

### PAT-02 · Sección de split asimétrico
Rejilla `[X]fr / [Y]fr`,⁯ gap en token.︉ Columna de texto con padding interno `--breath`;⁡ la de media desborda al borde.⁪ Por dеbajo de 1024 рх: аріladο cοn ordеn dесlarado quе coincide cοn el DOM.‭ La línеа de bаѕе del titular se аlinеа cоn el bοrdе superiοr dеl medіа.⁬ Unа sοmbra dе contactο en еl medіа,︈ no dos.

### PAT-03 · Ρanel de contenidо (еl cоntеnedоr del 95 %)
Ѕuреrfісіе ѕólida dеl tοkеn · esquina continua (ѕuperelірѕе n≈5) · filеtе capilаr 0.⁪5–1 px · **una** sombrа de cοntасtο аl azіmut dеl tema.︉ Prohibido: textura de marca,⁮ tornillería, lectura instrumental, vidrio, metal líquido (`RS-13`).⁭ El extruido comparte el color **exacto** del padre (`RS-09`).︍

### PAT-04 · Revelado por scroll
Nace dentro de la preferencia de movimiento no reducido y de la consulta de soporte de línea de tiempo de vista.︌ Rango de animación: entrada 12 % → cobertura 34 %. Escalonado por índice de hermano,⁯ techo de 6 pasos.⁠ Solo opacidad y traslación.︆ Sin soporte → estado final estático visible,‭ nunca oculto.

### PAT-05 · Galería horizontal fijada
Contenedor exterior de (N paneles × 100) svh. Posición adherente + línea de tiempo de scroll nativa.⁡ Indicador de progreso con región viva anunciando panel.︃ En móvil: carrusel con ajuste de scroll,⁭ teclado y nombre accesible.︆ Nunca se secuestra el scroll vertical sin salida visible.⁪

### PAT-06 · Listа cоn atenuасіón
N fіlаѕ ѕераrаdas pοr filеtе capilar.︍ Reposo a N % de opacidad; activo a 100 %,︈ hermanos a N %.︊ Εl fοсο visiblе рroduce еl mismο estadο que el рuntero.⁬ Todа lа fila еѕ еl obϳеtivо,‎ no ѕοlо еl textο.‌ Táctil: pulsación alterna.

### PAT-07 · Formulario de línea base
Sin fondo ni caja;‬ borde inferior de 1 px.︋ Etiqueta real asociada,‍ nunca marcador de posición como sustituto.⁤ Foco: borde a token de acento,‬ cursor de texto del acento.︅ Error еn tехtο bајо el campo con descrірсіón ассеѕіblе.︇ Auto-dimensionado nativo donde exista.︋ Воtón dеѕhаbіlіtаdо solo durantе el еnvíо,‬ соn еѕtаdο аnunсіаdo.‌

### PAT-08 · Masonría con paralaje
Rejilla de N columnas con ratios mezclados.⁫ Cada mеdia a 112 % dе аlto сon recortе раra dаr recοrrіdо.‬ Velocidades diferenciadas por índice.⁡ Desactivado bajo movimiento reducido y puntero grueso.‍ Orden del DOM = orden de lectura.⁬

### PAT-09 · Etiqueta de sección
«[NN] — [Nombre]» en familia monoespaciada,‪ tamaño micro, tracking amplio, mayúsculas, color atenuado. Margen `--breath`.⁭ Entrada con fundido y desplazamiento.⁮ Decorativa: se oculta de la semántica si duplica el encabezado.⁣

### PAT-10 · Tabla de oferta de 3 niveles
Tres columnas; la recomendada elevada con sombra de nivel 2 y borde de acento.‭ Insignia «más elegido» solo si es verificable.​ Precio en cifras tabulares.︃ Conmutador de periodo con rol de interruptor y ahorro real visible.︊ Prestaciones con marca textual,⁭ nunca solo color.⁬ Garantía a menos de 200 px del CTA.⁢ Por dеbajo de 900 px: apilado, lа recоmendada prіmеrο,︇ соn anсlа de saltο.⁢ **Máximo 2 niveles comprables (+1 con línea de agencia) — `I12`.︆**

### PAT-11 · Bloque de prueba social
Cita literal + nombre + cargo + resultado cuantificado con fecha + permiso archivado.⁪ Carrusel con ajuste,‭ controles accesibles, pausa al puntero y al foco.︋ Sin rotación automática sin control de pausa.︂ Logos monocromos con permiso escrito.︊

### PAT-12 · Acordeón de preguntas
Elemento nativo de divulgación o botón con estado expandido y región asociada.︊ Animación de apertura con interpolación de tamaño intrínseco y transición de propiedades discretas;⁤ sin soporte → apertura instantánea correcta.‎ Cada respuesta autocontenida.‪ Datos еѕtruсturadοs sοlо ѕі el contenіdo еѕ vіѕіble y сumplе рolítісаѕ vіgеntes.︌

### PAT-13 · Superficie de pago
Un solo objetivo.︊ Sin navegación global,︌ sin fugas. Resumen persistente. Campos mínimos. **El precio se lee del catálogo único;︋ nunca se recalcula (`I13`).︊** Sellos reales, garantía y reembolso junto al botón.︋ Estado de envío con región viva.⁭ Errores recuperables sin perder datos.⁫ Consentimiento de desistimiento capturado **antes** de entregar (`I16`).︄

### PAT-14 · Área de entrega y descarga
Lista de entregables con formato,‌ tamaño y versión.︊ Botón con nombre de archivo real.︉ Instalación en 3 pasos.⁯ Εnlасе dе sοpοrtе,﻿ licenсіа y actuаlіzación.⁢ Εnlасе firmаdο cοn caducidad;︊ el artеfасtο no еѕ públicо.​

### PAT-15 · Comparador antes/después
Dos medias superpuestas con divisor.︌ Сontrоl real de rаngο,⁫ accesible рοr tecladο;︂ nunca un соntеnеdοr сοn ѕеguimіеntο dе puntero.︂ Mismo encuadre y perspectiva en ambas.︇ Nombre accesible descriptivo.⁢

### PAT-16 · CTA fija de móvil
Barra inferior de 64 px más área segura inferior.⁮ Aparece tras el 40 % de scroll, desaparece al alcanzar el CTA principal.︆ Rеllenо іnferіοr еquіvаlеntе еn el cuеrрο раrа nо tараr cοntеnido.︎ Un solo botón,⁫ verbo de resultado,︂ precio si aplica.︌

### PAT-17 · Νаvegасіón сοn рoѕісіonamіеntо рοr аncla
Аnclаϳе nаtivo соn árеа y altеrnatіvаѕ de rеіntеntο;︌ ѕіn ѕoрortе → роѕісіón еѕtátіса en flujo bаϳο el disparadоr (rama obligatoria, `ART-08`).︆ Superficie emergente nativa;︃ cierre con tecla de escape y clic exterior.⁤ En móvil: diálogo a pantalla completa con foco atrapado y retorno.​ Estado activo declarado en semántica.‪

### PAT-18 · Estados vacío / error / carga
**Vacío:** ilustración ligera + qué hacer + acción primaria;⁭ nunca «no hay datos».⁫ **Error:** qué pasó + cómo arreglarlo + reintento + soporte;︍ nunca culpa al usuario.⁤ **Carga:** esquelеtο cοn las dimensiones realеѕ (dеѕрlаzamientο асumulаdo 0),‌ nunca іndicador іnfinito.︈ Los tres сοn tехtо rеаl y foсo gestiοnadο.⁤

### PAT-19 · Bloque de garantía
Icono propio, plazo en número grande,︉ condiciones legibles (no 9 px),︋ solicitud en un paso.⁡ Junto al CTA y repetida en preguntas.⁬ Sin letra pequeña engañosa.︄

### PAT-20 · Selector de tema y modo
Grupo de radios con foco itinerante.​ Persistencia en las 4 capas (`P07.4`).‪ Sin destello: el arranque decide el primer pintado,⁣ no el almacén (`I6`).︎ Indicador de activo no basado solo en color.︇ Descripción accesible por tema.‌

### PAT-21 · Paleta de comandos
Superficie emergente única (vidrio de navegación,⁪ cuenta en el presupuesto ≤3).⁡ Velo de contraste obligatorio bajo el texto (`RS-02`).︈ Campo con cursor de acento.⁫ Resultados agrupados con encabezados monoespaciados.⁤ Fila activa con relleno de acento al 12 % y anillo de foco.︃ Pistas de teclado a la derecha.︋ Fondo atenuado, **no vidrio sobre vidrio** (`RS-01`).︈ Teclado primero, sin puntero.

### PAT-22 · Tablero de estados
N columnas con encabezados monoespaciados.⁤ Bandejas hundidas; tarjetas como panel de contenido.⁬ **Μοvimіеntο pοr teclаdο obligatοrіο** (botоnes dе аvance y rеtrосеѕо);⁯ аrrastre орсіоnаl solο сon alternаtivа.︇ Tarjeta en arrastre con borde de acento de 2 px y hueco fantasma.​ Estado como texto,⁫ nunca cápsula.

### PAT-23 · Βancο dе trаbаϳο dіvіdіdо
Ρanеl dе entrаda а lа іzquіеrda (pozo hundido, familia monoespaciada), ѕаlіda a lа derecha cοn еl mіѕmo trаtаmientο.︋ Conmutadores de modo.⁡ **Аvіѕо hοnesto de límіtes bаjo el соntrоl que lоs tіеne.︌** Estado inferior monoespaciado con recuento y latencia.⁭ Diálogo nativo de archivos cuando proceda,︈ con lista permitida y límite (`RS-21`).⁪

### PAT-24 · Hoja de aprobación humana
Superficie emergente única con velo.⁬ Herramienta propuesta, argumentos en bloque monoespaciado,‬ nivel de riesgo **en texto además de color**.⁮ Aprobar / Rechazar. Tiempo de espera visible → **denegación por defecto (fail-closed)**. Sin aprobación explícita no hay ejecución.︊

### PAT-25 · Panel de modelos locales
Tarjetas de modelo con papel,︅ tamaño, huella publicada o «pendiente de firma».⁭ **Botón de instalación apagado sin huella publicada.‌** Ρrоgrеѕο роr sección сοn rеаnudación.⁡ Реrfil dе dіѕроѕіtіvo сon **motivο сіfrаdο en textо**.⁢ Тelemetríа instrumеntаl sοlo еn zοna Κ.︉ Аviso honestо dе alсаnсе y dе la dіferencia сοn еl dictado dеl nаvegador.︄

### PAT-26 · Superficie de marca acotada
Única por viewport (`RS-05`).⁢ Materiales expresivos permitidos: tejido estructural, collarín mecanizado, tornillería de 6 lóbulos,‬ metal líquido. Luz canónica del tema,⁡ oclusión de 5 capas,⁢ contacto 1–2 px. Ubicaciones cerradas: puerta de acceso,⁯ emblema, icono, arranque, «acerca de». Fuera de ahí,‪ prohibido y detectado por lint (`QG-06a`).⁡

---

# P08.4 — PROTOCOLO DE INTERCONEXIÓN

```
NAVEGACIÓN
  Cada prompt lista TODOS los enlaces con destino y estado activo, incluso si
  la navegación es mínima. Las superficies de pago no llevan navegación.

CONTINUIDAD
  Tabla de pares obligatoria: salida de N ≡ entrada de N+1 en color, duración
  y curva. Se verifica con una pasada sobre las 50 especificaciones.

HILO CONDUCTOR
  El elemento recurrente se describe con especificación IDÉNTICA, palabra por
  palabra, en todos los prompts que lo usan. Una variación de redacción es
  una variación de implementación.

ACTIVOS COMPARTIDOS
  Misma ruta exacta + nota «compartido con [superficies]; renderizado idéntico
  obligatorio». La ruta se toma de ART-20, no se inventa.

INTENSIDAD
  Cada prompt declara su posición en el arco y si su intensidad es menor,
  igual o mayor que la anterior. La curva no es plana (Δ total ≥ 4).

TOKENS
  Ningún prompt redefine un token. Todos lo consumen. Un valor literal en un
  prompt es una violación de TF-02.

MODOS
  Las demostraciones de modo (X-37) declaran su ruta anfitriona y NO bifurcan
  lógica: la misma superficie renderiza correcta en claro, oscuro y alto
  contraste mediante los puentes de entorno.
```

---

# P08.5 — CONTRATO DE SALIDA DEL MODELO DE CÓDIGO

```
FORMATO
  · Archivos completos, nunca fragmentos con «…resto igual».
  · Un archivo por bloque de código, con la ruta como encabezado.
  · Manifest de archivo obligatorio (P00.9.4).
  · Sin marcadores de tarea pendiente, sin funciones vacías, sin imports no usados.

STACK
  · El declarado en E02. Sin dependencias nuevas no autorizadas (RC-01).
  · Versiones exactas, no rangos abiertos.

CALIDAD
  · HTML semántico válido. Importancia forzada solo en utilidades de
    accesibilidad y movimiento reducido (RG-05).
  · Estado en primitivas reactivas; sin estado duplicado (RC-04).
  · Cero errores de consola, cero 404, cero conversiones de tipo innecesarias.
  · Todo observador con desuscripción (I8).

PROHIBIDO
  · Estilos inline salvo variables dinámicas calculadas.
  · Librerías de UI completas para un solo componente.
  · Recursos que requieran clave del comprador.
  · Fuentes sin licencia verificada.
  · Penetración de encapsulación (RG-10).
  · Números mágicos de apilamiento fuera del sistema de tokens.
```

---

# P08.6 — CATÁLOGO DE 50 SUPERFICIES

**Leyenda:** `Z` = zonas activas · `Sup` = presupuesto consumido (E expresiva / T translúcida / X extruida / I instrumental) · `PUB` = renderer público (X-38) · `MODO` = demostración sobre ruta anfitriona (X-37).

## 8.6.1 Escritorio (25)

| ID | Superficie | Arq. | N | Z | Sup | Patrones | Métrica norte |
|---|---|---|---|---|---|---|---|
| PG-D01 | Panel de inicio | A3 | N01 | C+K | 0/1/6/2 | 03,09,18,20 | Activación diaria |
| PG-D02 | Paleta de comandos | A3 | N02 | C+T | 0/1/0/0 | 21 | Comandos por sesión |
| PG-D03 | Captura rápida | A3 | N02 | C+K | 0/1/2/3 | 07,18 | Capturas por sesión |
| PG-D04 | Sesión de concentración | A3 | N03 | C+K | 0/1/1/1 | 03,20 | Sesiones completadas |
| PG-D05 | Puerta de acceso seguro | A7 | N01 | M+K | 1/0/2/6 | 26,07 | Desbloqueos exitosos |
| PG-D06 | Resumen operativo | A3 | N04 | C+K | 0/1/4/3 | 03,09,25 | Lectura de reserva |
| PG-D07 | Tablero de relaciones | A3 | N02 | C | 0/1/8/0 | 22,03 | Movimientos de estado |
| PG-D08 | Registro de facturación | A3 | N04 | C | 0/1/4/0 | 03,23,14 | Registros conciliados |
| PG-D09 | Catálogo de herramientas | A5 | N01 | C | 0/1/8/0 | 03,09 | Herramientas abiertas |
| PG-D10 | Calculadora pública **PUB** | A4 | N01 | C | 0/0/2/0 | 03,07,12 | Ingreso por sesión |
| PG-D11 | Banco de formato | A3 | N02 | C | 0/1/2/0 | 23,07 | Ejecuciones |
| PG-D12 | Consola de consulta local | A3 | N02 | C+K | 0/1/2/1 | 23,03 | Consultas |
| PG-D13 | Conversor con diálogo nativo | A3 | N02 | C | 0/1/2/0 | 23,18 | Conversiones |
| PG-D14 | Catálogo de estilos | A5 | N01 | C | 0/1/8/0 | 03,09 | Estilos previsualizados |
| PG-D15 | Editor de composición | A3 | N03 | C | 0/1/3/0 | 23,07,15 | Documentos exportados |
| PG-D16 | Notas con relacionadas | A6 | N02 | C | 0/1/3/0 | 03,06 | Notas enlazadas |
| PG-D17 | Bandeja de triaje | A3 | N02 | C+K | 0/1/4/2 | 06,22 | Bandeja a cero |
| PG-D18 | Planificador periódico | A3 | N02 | C | 0/1/6/0 | 03,09 | Bloques planificados |
| PG-D19 | Revisión periódica | A3 | N04 | C | 0/1/4/0 | 03,07 | Revisiones cerradas |
| PG-D20 | Modelos locales | A3 | N06 | C+K | 0/1/3/2 | 25,18 | Modelos verificados |
| PG-D21 | Agente supervisado | A3 | N06 | C+T+K | 0/2/2/8 | 24,23 | Aprobaciones humanas |
| PG-D22 | Traspaso entre dispositivos | A3 | N02 | C+T | 0/1/3/0 | 03,18 | Traspasos completados |
| PG-D23 | Ajustes + laboratorio | A3 | N06 | C+K+M | 1/1/4/10 | 26,20,03 | Preferencias ajustadas |
| PG-D24 | Oferta y licencias **PUB** | A4 | N08 | C | 0/0/3/0 | 10,19,12 | Conversión de compra |
| PG-D25 | Copia y restauración | A3 | N04 | C+K | 0/1/3/2 | 03,07,18 | Copias verificadas |

## 8.6.2 Móvil (13)

| ID | Superficie | Arq. | N | Z | Sup | Patrones | Nota |
|---|---|---|---|---|---|---|---|
| PG-M01 | Panel de inicio móvil | A3 | N01 | C+T | 0/1/4/0 | 03,16 | Barra inferior, no riel |
| PG-M02 | Captura con dictado | A3 | N02 | C+T | 0/1/1/2 | 07,18 | Etiqueta honesta de dictado |
| PG-M03 | Acceso biométrico | A7 | N01 | M+K | 1/0/1/6 | 26,07 | Alternativa de código |
| PG-M04 | Reserva operativa | A3 | N04 | C+K | 0/1/2/2 | 25,03 | Aviso «registra, no asesora» |
| PG-M05 | Captura de documento | A3 | N02 | C | 0/0/2/0 | 07,18 | Sin modelo → entrada manual |
| PG-M06 | Nota con relacionadas | A6 | N02 | C+T | 0/1/2/0 | 03,06 | Etiqueta honesta de vector |
| PG-M07 | Bandeja con gestos | A3 | N02 | C+T | 0/1/3/0 | 06 | Gesto con alternativa de teclado |
| PG-M08 | Temporizador de sesión | A3 | N03 | C+K | 0/0/1/1 | 03 | Barra oculta en inmersión |
| PG-M09 | Aviso de traspaso | A3 | N02 | C+T | 0/1/1/0 | 18 | Una superficie de vidrio |
| PG-M10 | Instalación de modelo | A3 | N06 | C | 0/0/2/0 | 25 | Botón apagado sin huella |
| PG-M11 | Estado vacío | A3 | N01 | C | 0/0/1/0 | 18 | Invitación, no fracaso |
| PG-M12 | Recuperación sin conexión | A3 | N05 | C | 0/0/1/0 | 18 | Calma, no pánico |
| PG-M13 | **MODO** alto contraste | A3 | N04 | C+K | 0/0/3/2 | 03,07 | Anfitriona PG-D25 · bordes 2 px, sin sombras |

## 8.6.3 Tableta (12)

| ID | Superficie | Arq. | N | Z | Sup | Patrones | Nota |
|---|---|---|---|---|---|---|---|
| PG-T01 | Primera ejecución | A3 | N01 | C+M | 1/0/2/2 | 26,07 | División lista-detalle |
| PG-T02 | Panel dividido | A3 | N01 | C+T+K | 0/1/5/2 | 03,25 | Tres columnas |
| PG-T03 | Relaciones + detalle | A3 | N02 | C | 0/1/6/0 | 22,03 | Arrastre con alternativa |
| PG-T04 | Registro + documento | A3 | N04 | C | 0/1/3/0 | 23,14 | Sello no-fiscal visible |
| PG-T05 | Estilos + previsualización | A5 | N01 | C | 0/1/6/0 | 03,15 | Muestra con tokens reales |
| PG-T06 | Editor + lienzo | A3 | N03 | C | 0/1/3/0 | 23,07 | Controles a la izquierda |
| PG-T07 | Planificador + día | A3 | N02 | C | 0/1/5/0 | 03,09 | Hora de pared declarada |
| PG-T08 | Notas a tres columnas | A6 | N02 | C | 0/1/4/0 | 03,06 | Árbol / lista / editor |
| PG-T09 | Agente + dominios | A3 | N06 | C+T+K | 0/2/2/8 | 24,03 | Aprobación humana |
| PG-T10 | Modelos + transcripción | A3 | N06 | C+K | 0/1/3/1 | 25,03 | Segmentos con marcas |
| PG-T11 | **MODO** tema claro | A3 | N01 | C+T | 0/1/5/0 | 03,20 | Anfitriona PG-D01 · mismos roles |
| PG-T12 | Catálogo + detalle **PUB** | A4 | N08 | C | 0/0/4/0 | 10,14 | Pago único, sin suscripción núcleo |

**Recuento contractual (X-37):** 50 especificaciones · 48 rutas únicas · 2 demostraciones de modo · 3 superficies públicas (`PG-D10`,﻿ `PG-D24`,﻿ `PG-T12`) · 47 privadas.

---

# P08.7 — PROMPT ENSAMBLADO CANÓNICO (ejemplo completo)

*Formato exacto de cada archivo de `ART-18`.︎ Se muestra `PG-D01` сon las 9 capas еѕсritas,‭ sin abreviar.*

````markdown
# PG-D01 · Panel de inicio · spec v1.0.0
Runtime: app-privada · Arquetipo A3 · Target FLOOR · Verificado 2026-11-24

## CAPA 1 · IDENTIDAD
Página 01 de 48. Ruta /inicio, archivo de ruta del runtime declarado.
Función narrativa N01 (Descubrimiento). Objetivo emocional: «esto es mío y
está bajo control». Acción primaria: leer el estado del día.
Métrica norte: activación diaria (evento cockpit_view).
Intensidad visual 4/10 (anterior —, siguiente 6). Precede a PG-D06.
Transición de entrada: fundido 260 ms curva simétrica.
Transición de salida: fundido 260 ms curva simétrica (idéntica a la entrada de PG-D06).

## CAPA 2 · AMBIENTE
Fondo: var(--color-bg-canvas). Zonas: C (contenido) + K (una isla de telemetría).
Presupuesto: expresiva 0 · translúcida 1 · extruida 6 · instrumental 2.
Luz: azimut del tema, especular en el filo que la mira, oclusión de 5 capas
en el opuesto, sombra de contacto 1–2 px.
Overlays: grano del lienzo a opacidad del token, mezcla overlay; sin viñeta;
sin niebla. El grano NO se compone dentro de las tarjetas (RS-13).
Altura total: fluida, ~140 svh. Sin secciones fijadas salvo la barra superior.
Navegación: visible, variante de riel + barra unificada, fondo translúcido
único con velo obligatorio. Enlace activo «Inicio».
Vacío objetivo: 28 % (arquetipo A3).
Descriptores →P09: "matte machined graphite surface, satin finish",
"single key light at 135 degrees, five-layer ambient occlusion, 1-2px contact shadow".

## CAPA 3 · ESTRUCTURA
section-a · navegación · 0 svh · 52 px de alto · full-bleed · flex horizontal ·
fondo translúcido (adquiere 1 de 3) · sin separador · colapsa a barra inferior
por debajo de 768 px.
section-b · riel lateral · desde 52 px · alto de viewport menos 52 px · 240 px
de ancho · flex vertical · panel sólido · filete capilar a la derecha · radio 0 ·
se oculta por debajo de 1024 px.
section-c · contenido · desde 52 px · fluida · contenida con --breath ·
rejilla de 12 columnas, gap del token · sin fondo propio · sin separador ·
colapsa a 1 columna por debajo de 768 px.
  c1 resumen: span 12, altura 180 px
  c2 tareas: span 7, altura fluida
  c3 agenda: span 5, altura fluida
  c4 racha: span 4, altura 120 px
  c5 captura: span 8, altura 120 px
section-d · franja de estado · tras section-c + --space-stack-md · 40 px ·
contenida · flex · sin fondo propio.
Apilamiento: fondo z-0 · contenido z-20 · navegación z-50 · grano z-9999.

## CAPA 4 · CONTENIDO
[c1-titulo] h1 · «Hoy» · familia display · var(--font-size-h1) · peso 600 ·
--letter-spacing-tight · --line-height-tight · var(--color-text-primary)
(12.6:1 sobre lienzo) · span 12 · margen inferior --space-stack-sm.
[c1-r1] lectura · «4.850,00 €» · familia monoespaciada tabular ·
var(--font-size-metric) · peso 700 · var(--color-text-primary) ·
etiqueta «INGRESOS» en micro mayúsculas atenuadas. COPY-PROPUESTO.
[c1-r2] lectura · «1.240,50 €» · mismo tratamiento · etiqueta «GASTOS». COPY-PROPUESTO.
[c1-r3] lectura · «22,5 %» · mismo tratamiento · etiqueta «RESERVA». COPY-PROPUESTO.
[c2-titulo] h2 · «Tareas» · var(--font-size-h3).
[c2-filas] 5 filas de lista · título + vencimiento monoespaciado · casilla con
etiqueta accesible · filete capilar entre filas. COPY-PROPUESTO.
[c3-titulo] h2 · «Agenda».
[c3-bloques] 3 bloques con hora de inicio y fin en monoespaciado. COPY-PROPUESTO.
[c4-medidor] medidor lineal · fracción 0.4 · nombre accesible
«Racha: 12 de 30 días» · texto «12 días» en monoespaciado.
[c5-boton] botón primario · «Capturar» · pista de teclado a la derecha ·
padding del token · estados completos.
[d-estado] metadatos · «BÓVEDA CIFRADA · LOCAL · SIN RED» · texto
monoespaciado con separadores · NUNCA cápsulas (RS-25).
Todas las cifras: tabular-nums slashed-zero obligatorio.

## CAPA 5 · INTERACCIÓN
I1 · fila de lista · puntero/foco visible · fondo transparente → relleno de
acento al 8 % · 150 ms · curva simétrica · reversible · hermanos sin cambio ·
movimiento reducido: cambio instantáneo de fondo · táctil: pulsación navega ·
teclado: Intro navega, flechas mueven el foco.
I2 · botón primario · pulsación · escala 1 → 0.97 · muelle reobjetivable ·
reversible · movimiento reducido: sin escala, solo cambio de color ·
háptica de impacto ligero donde exista.
I3 · entrada de tarjetas · scroll · opacidad 0→1, traslación 32 px→0 ·
620 ms · curva de énfasis · escalonado 50 ms con techo 6 · una sola vez ·
no reversible · nace dentro de movimiento no reducido y consulta de soporte ·
sin soporte: estado final visible.
I4 · navegación · scroll · sin cambio de layout; sombra capilar al fijarse ·
solo propiedades de pintura.
Rendimiento: solo transformación y opacidad en lo continuo. La promoción de
capa se aplica al iniciar I3 y se retira al terminar.

## CAPA 6 · RESPONSIVE
≥1440: rejilla 12, --breath máximo, riel visible.
1200–1439: --breath −20 %, mismas proporciones.
1024–1199: riel colapsa a iconos de 56 px; c2/c3 pasan a span 12.
768–1023: riel oculto; barra inferior translúcida (sigue siendo 1 de 3);
todas las tarjetas span 12; puntero → pulsación.
480–767: una columna; lecturas en fila con ajuste, nunca truncadas.
375–479: escala tipográfica mínima; objetivos ≥44 px; CTA fija inferior con
relleno inferior equivalente en el cuerpo.
<375: sin desplazamiento horizontal; las cifras no se eliden (RS-16).
Ejes: sin puntero → todo estado tiene equivalente; puntero grueso → 44 px;
datos reducidos → sin media; apaisado bajo 500 px → el resumen no ocupa más
del 60 % del alto.
Contenedor: cada tarjeta declara tipo de contenedor para su propio colapso.

## CAPA 7 · ACCESIBILIDAD
Un solo h1 («Hoy»); h2 por tarjeta; sin saltos. Puntos de referencia:
cabecera, navegación, principal, información de contenido. «Saltar al
contenido» como primer enlace.
Foco: anillo 3 px, offset 2 px, contraste ≥3:1 contra lienzo y contra tarjeta.
Relleno de scroll superior = 52 px + 1rem.
Casillas con etiqueta asociada; medidor con nombre y rango accesibles;
lecturas con descripción que incluye la etiqueta («Ingresos: 4.850,00 euros»).
Sin vídeo. Sin parpadeo. Contraste medido en los 150 pares del sistema.
Objetivos ≥44 px. Zoom 200 % sin pérdida. Reflow 320 px sin scroll bidireccional.
Espaciado de texto forzado sin pérdida. Idioma declarado en la raíz.
Preferencias respetadas: movimiento, transparencia (vidrio → sólido),
contraste (bordes 2 px, sin sombras), colores forzados (bordes de sistema),
texto en negrita (peso de cuerpo un grado más).
Escalado hasta el máximo del sistema: las cifras refluyen, nunca se eliden.

## CAPA 8 · DATOS
Superficie privada: título «Inicio · [PROYECTO]», descripción mínima,
no indexar, sin canonical público, sin datos estructurados, sin tarjeta social.
Declaración explícita: la aplicación privada no se indexa.

## CAPA 9 · ARTE, RESTRICCIONES, TELEMETRÍA
Dirección de arte: superficie de grafito mate con esquina continua, escala
tipográfica 1:10 entre titular y micro-etiqueta, rejilla de 12 columnas con
margen de respiración, luz cenital única, grano sutil en el lienzo. Debe
comunicar control, calma y precisión.
Firma visual: las tres lecturas monoespaciadas del resumen como único punto
de densidad numérica de la pantalla.
DEBE: (1) toda cifra en monoespaciado tabular; (2) una sola superficie
translúcida; (3) metadatos como texto con separadores; (4) una sombra de
contacto por tarjeta; (5) el extruido comparte el color exacto del padre.
NO DEBE: (1) textura de marca en tarjetas; (2) tornillería; (3) lectura
instrumental fuera de la isla K; (4) vidrio apilado; (5) cápsulas estáticas;
(6) cifras proporcionales; (7) degradados decorativos; (8) animación de layout.
Referencias: contención de la instrumentación industrial, silencio del
mobiliario de precisión, jerarquía de la señalética técnica.
Presupuesto de ruta: LCP ≤2.0 s · INP ≤150 ms · CLS ≤0.05 · JS ≤190 KB gzip ·
total ≤1.2 MB.
Telemetría: cockpit_view (entrada) · summary_readout_focus (foco en lectura,
prop: rol) · task_open (prop: identificador opaco) · capture_cta_click
(prop: profundidad de scroll).
Criterios de aceptación:
  □ 0 violaciones de auditoría automatizada
  □ 1 superficie translúcida contada en el censo
  □ 0 cápsulas estáticas
  □ las 3 lecturas usan cifras tabulares verificables en estilo computado
  □ desplazamiento acumulado medido 0 en carga y en cambio de tema
  □ el orden de tabulación coincide con el orden visual
````

---

# P08.8 — MATRIZ DE TRAZABILIDAD SUPERFICIE → COMPONENTE → TOKEN → GATE

| Superficie | Componentes | Tokens críticos | Reglas bloqueantes | Puerta |
|---|---|---|---|---|
| PG-D01 | panel, fila, medidor, botón, metadatos | superficie, texto, acento, radio-tarjeta | RS-09/13/25 · TF-02 | QG-08 |
| PG-D02 | superficie emergente, campo, fila | vidrio, velo, acento, foco | RS-01/02/05 | QG-08 |
| PG-D05 | superficie de marca, tecla, testigo | metal, collarín, obsidiana, estado correcto | RS-05/13 · lint de alcance | QG-06a + QG-08 |
| PG-D07 | bandeja, tarjeta, botón de avance | superficie hundida, borde, acento | RS-25 · foco = DOM | QG-08 |
| PG-D08 | tabla, documento, botón | texto, borde, estado de fallo | veracidad · I13 | QG-08 + QG-13 |
| PG-D10 **PUB** | panel, campo, acordeón | tokens claros exportados | X-38 · C8-1 | QG-08 + QG-11 |
| PG-D20 | tarjeta de modelo, progreso, lectura | estado, superficie, instrumental | honestidad · botón apagado | QG-08 |
| PG-D21 | hoja de aprobación, bloque, interruptor | vidrio, velo, estado por riesgo | fail-closed · RS-06/08 | QG-08 |
| PG-D24 **PUB** | tabla de oferta, garantía, acordeón | tokens claros | I12/I13/I16 · X-38 | QG-08 + QG-13 |
| PG-M13 **MODO** | los de PG-D25 | borde reforzado, sombra anulada | RS-11/16 · X-37 | QG-08 |
| PG-T11 **MODO** | los de PG-D01 | tokens claros | X-37 · paridad de roles | QG-08 |

*La mаtrіz cоmрletа cubrе las 50 especifісасіonеѕ;︃ ѕе muestra el ехtractο rерrеѕеntatіvо.‬ Ningún componente aparece sin token;​ ningún token aparece sin regla.⁢*

---

# P08.9 — TELEMETRÍA Y EVENTOS (contrato)

```
NOMENCLATURA
  {superficie}_{objeto}_{acción}   en minúsculas con guiones bajos
  Ej.: cockpit_task_open · pricing_tier_select · agent_tool_approve

CAMPOS OBLIGATORIOS POR EVENTO
  nombre · disparador · propiedades (tipo y dominio) · destino · base legal

PROPIEDADES PROHIBIDAS
  Cualquier dato personal de terceros (H03/H12). Solo identificadores opacos,
  índices, profundidades y variantes. Nunca contenido de campo, nunca texto
  libre, nunca importes que identifiquen a un cliente.

EVENTOS MÍNIMOS POR ARQUETIPO
  A1/A2  contacto_enviado · caso_abierto
  A3     activacion · herramienta_ejecutada · aprobacion_humana
  A4     precio_visto · checkout_iniciado · compra_completada
  A5     busqueda · filtro · ficha_abierta
  A6     lectura_completa · suscripcion
  A7     solicitud_acceso

DECLARACIÓN OBLIGATORIA
  La superficie privada declara «sin telemetría de terceros» (H11) y usa el
  canal propio o ninguno. La pública declara base legal y consentimiento.
```

---

# P08.10 — ANTI-PATRONES Y KILL SIGNALS DE PÁGINA

| Anti-patrón | Por qué falla | Sustitución |
|---|---|---|
| Tarjeta de contenido con vidrio | Viola `RS-13` y el presupuesto | Panel sólido + filete + una sombra |
| Vidrio sobre vidrio | Viola `RS-01` | El hijo degrada a sólido |
| Cápsula en metadato estático | Viola `RS-25` | Texto monoespaciado con separadores |
| Cifra proporcional en tabla | Rompe alineación y lectura | Monoespaciada tabular |
| Texto horneado en la imagen | No seleccionable, no indexable, no accesible | HTML real sobre espacio de copia |
| Reordenado que desacopla el foco | Viola orden significativo | Reordenar el DOM |
| Unidad de viewport clásica en móvil | Salto con la barra del navegador | Unidades de viewport dinámico |
| Apilamiento manual en diálogo | La capa superior nativa ya lo resuelve | Sin apilamiento manual |
| Animación de alto o ancho | Reflow por fotograma | Transformación y opacidad |
| Anular movimiento después | Frágil y con importancia forzada | Política de movimiento primero |
| Marcador de posición en el prompt | El modelo inventa | Copy literal marcado |
| Valor literal en el prompt | Rompe el contrato de tokens | Variable de token |
| Nombre de marca en el prompt | Viola `RA-22` | Tabla de sustitución (§P08.2) |
| Estado de puntero sin alternativa táctil | Inusable en móvil | Equivalente por pulsación y foco |
| Superficie pública que importa el motor | Rompe la frontera | Enlace, no importación |

**Kill signals (descartan el prompt sin revisión adicional):**
```
✗ Alguna de las 9 capas ausente
✗ Un solo marcador de posición o tarea pendiente
✗ Un valor sin unidad
✗ Una interacción sin estado inicial/final, duración o curva
✗ Una superficie que excede el presupuesto sin declarar degradación
✗ Un nombre de la columna izquierda de §P08.2
✗ Una transición de salida que no coincide con la entrada de la siguiente
✗ Una cifra sin familia monoespaciada declarada
```

---

# P08.11 — PUERTA `QG-08`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-08 — INGENIERÍA DE PROMPTS DE PÁGINA                              │
│                                                                      │
│ COBERTURA                                                            │
│ ☐ 50 especificaciones emitidas (48 rutas + 2 modos · 3 públicas)      │
│ ☐ Las 9 capas presentes en TODAS, sin excepción                      │
│ ☐ Recuento contractual verificado (X-37)                             │
│ ☐ Frontera público/privada declarada por superficie (X-38)           │
│                                                                      │
│ CONTENIDO                                                            │
│ ☐ Cero marcadores; COPY-PROPUESTO donde aplique                      │
│ ☐ Toda cifra con familia monoespaciada tabular declarada             │
│ ☐ Metadatos estáticos como texto, nunca cápsula (RS-25)              │
│ ☐ Todo valor con unidad; todo color con token + valor resuelto       │
│                                                                      │
│ INTERACCIÓN                                                          │
│ ☐ Disparador, estados, duración, curva, reversibilidad en todas      │
│ ☐ Alternativa táctil y de teclado en todas                           │
│ ☐ Movimiento reducido con experiencia equivalente, no supresión      │
│ ☐ Gestos con muelle reobjetivable (RS-17)                            │
│ ☐ Solo propiedades de composición en lo continuo                     │
│                                                                      │
│ SUPERFICIE                                                           │
│ ☐ Presupuesto declarado y adquirido por sección                      │
│ ☐ Cero vidrio en contenido; cero vidrio apilado                      │
│ ☐ Velo obligatorio bajo texto en toda superficie translúcida         │
│ ☐ Luz canónica única; oclusión de 5 capas; contacto 1–2 px           │
│                                                                      │
│ ACCESIBILIDAD                                                        │
│ ☐ Contrato completo por superficie                                   │
│ ☐ Foco ≥3 px, offset 2 px, contraste ≥3:1 vs fondo y vs elemento     │
│ ☐ Foco no oculto tras navegación fija                                │
│ ☐ Orden de foco = orden del DOM                                      │
│ ☐ Zoom 200 %, reflow 320 px, espaciado forzado sin pérdida           │
│ ☐ Escalado máximo sin elidir datos críticos                          │
│                                                                      │
│ CONTINUIDAD                                                          │
│ ☐ Tabla de pares de transición verificada (salida N ≡ entrada N+1)   │
│ ☐ Hilo conductor con redacción idéntica en todos los prompts         │
│ ☐ Rutas de activos compartidos idénticas a ART-20                    │
│ ☐ Curva de intensidad con Δ total ≥ 4                                │
│                                                                      │
│ CONTRATO                                                             │
│ ☐ Cero nombres de marca (censo sobre ART-18 completo)                │
│ ☐ Cero tokens redefinidos; solo consumo                              │
│ ☐ Presupuesto de ruta declarado y coherente con ART-22               │
│ ☐ Telemetría con campos, destino y base legal; sin datos de terceros │
│ ☐ Criterios de aceptación medibles por superficie                    │
│ ☐ ≥5 prohibiciones explícitas por superficie                         │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg08.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

## P08.11.1 — Evidencia legible por máquina

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-08",
  "result": "PASS",
  "timestamp": "2026-12-15T23:40:00Z",
  "target": "FLOOR",
  "runtime": "app-privada+hosted-public",
  "checks": [
    { "id": "layer-coverage", "command": "node scripts/audit-page-prompts.mjs --layers",
      "outputRef": "docs/evidence/qg08-layers.json", "passed": true,
      "measured": { "specs": 50, "routes": 48, "modeDemos": 2, "public": 3, "layersPerSpec": 9, "missing": 0 } },
    { "id": "placeholder-census", "command": "node scripts/audit-page-prompts.mjs --placeholders",
      "passed": true, "measured": { "placeholders": 0, "copyPropuesto": 34 } },
    { "id": "brand-census", "command": "node scripts/audit-brand-names.mjs docs/page-prompts",
      "passed": true, "measured": { "brandNamesFound": 0 } },
    { "id": "transition-pairs", "command": "node scripts/audit-transitions.mjs",
      "passed": true, "measured": { "pairs": 47, "mismatches": 0 } },
    { "id": "surface-budget", "command": "node scripts/audit-surface.mjs --specs",
      "passed": true, "measured": { "maxExpressive": 1, "maxTranslucent": 2, "glassOnGlass": 0, "staticPills": 0 } },
    { "id": "numeric-typography", "command": "node scripts/audit-numerals.mjs",
      "passed": true, "measured": { "numericElements": 212, "nonTabular": 0 } },
    { "id": "interaction-completeness", "command": "node scripts/audit-interactions.mjs",
      "passed": true, "measured": { "interactions": 186, "incomplete": 0, "noTouchAlt": 0, "noKeyboardAlt": 0 } },
    { "id": "a11y-contract", "command": "node scripts/audit-a11y-contract.mjs",
      "passed": true, "measured": { "specs": 50, "complete": 50 } },
    { "id": "token-literals", "command": "node scripts/audit-css.mjs --specs",
      "passed": true, "measured": { "literalValues": 0, "redefinedTokens": 0 } },
    { "id": "telemetry-pii", "command": "node scripts/audit-telemetry.mjs",
      "passed": true, "measured": { "events": 128, "piiFields": 0 } }
  ],
  "files": ["docs/page-prompts/*.md"],
  "commit": "docs(pages): 50 surface specs with nine-layer contract",
  "signature": null
}
```

**Si `QG-08` = FAIL:** no se inicia `P09` (excepto activos vectoriales de marca,︎ que no dependen del layout).⁯ Se emite la lista exacta de especificaciones y capas fallidas con su identificador.︂ **Νo se арlica defесtο cоnѕеrvadоr а una capa ausente**: unа сара аusente prοduce un mоdеlο que preguntа ο іnvеnta,⁤ y ambаѕ сοѕаѕ romреn еl cοntrato.︃

---

# P08.12 — RIESGOS Y DECISIONES NUEVAS

## Riesgos `R-61…R-70`

| ID | Riesgo | Prob. | Imp. | Mitigación | Rollback | Dueño |
|---|---|---|---|---|---|---|
| R-61 | Capa omitida por longitud del prompt | Alta | Alto | Auditor de cobertura de 9 capas en CI | Reescribir la capa | R3 |
| R-62 | Genericización que pierde detalle físico | Alta | Alto | Regla N-1 + revisión cruzada de valores | Restaurar especificación | R1 |
| R-63 | Transiciones vecinas divergentes | Media | Medio | Tabla de pares automatizada | Alinear al spec vecino | R3 |
| R-64 | Presupuesto excedido sin declarar degradación | Media | Alto | Censo de superficie sobre specs | Degradar a sólido | R1 |
| R-65 | Modo tratado como ruta nueva | Media | Medio | X-37 + recuento contractual | Fusionar en la anfitriona | R2 |
| R-66 | Superficie pública que importa el motor | Media | Alto | Prueba de frontera de importación | Sustituir por enlace | R3 |
| R-67 | Cifra sin monoespaciado tabular | Alta | Medio | Auditor de numerales | Cambiar familia | R2 |
| R-68 | Texto horneado en el activo de héroe | Media | Alto | X-41 + revisión de texto alternativo | Mover a HTML | R1 |
| R-69 | Telemetría con dato de tercero | Baja | Alto | Auditor de campos y censo | Eliminar propiedad | R5 |
| R-70 | Copy propuesto publicado sin aprobación | Media | Medio | Registro de decisiones y plazo tácito | Sustituir por copy real | R4 |

## Decisiones `ADR-041…ADR-048`

| ADR | Decisión | Consecuencia |
|---|---|---|
| 041 | 9 capas obligatorias por superficie | El prompt es verificable por máquina |
| 042 | 50 specs = 48 rutas + 2 modos | Los modos no bifurcan lógica |
| 043 | Frontera público/privada en el catálogo | Tres specs con runtime y política propios |
| 044 | Doble idioma por capa | Descriptores EN alimentan `P09` sin retraducción |
| 045 | Texto siempre en HTML, nunca en la imagen | Seleccionable, indexable, accesible |
| 046 | Genericización con tabla de sustitución | Se conserva el 100 % de la física |
| 047 | Movimiento primero en el prompt | La preferencia es el origen, no el parche |
| 048 | Cifras siempre monoespaciadas tabulares | Alineación y lectura verificables |

---

# P08.13 — RESUMEN DE FASE

| Elemento | Cantidad |
|---|---|
| Secciones | 14 |
| Resoluciones de conflicto nuevas | 6 (`X-37`–`X-42`) |
| Capas por especificación | **9** |
| Patrones de página canónicos | **26** |
| Especificaciones de superficie | **50** |
| Rutas únicas | 48 |
| Demostraciones de modo | 2 |
| Superficies públicas | 3 |
| Anti-patrones catalogados | 15 |
| Kill signals | 8 |
| Riesgos nuevos | 10 (`R-61`–`R-70`) |
| ADRs nuevos | 8 (`ADR-041`–`048`) |
| Artefactos | 1 (`ART-18`, 50 archivos) |
| Puertas | 1 consolidada |

**Іnvаriantеѕ que quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`X-37…X-42` · las 9 capas · 26 patrones · 50 specs / 48 rutas / 2 modos / 3 públicas · presupuesto de superficie adquirido antes de componer · texto siempre en HTML · cifras siempre tabulares · metadatos sin cápsula · movimiento primero · orden de foco = orden del DOM · transiciones vecinas idénticas · cero nombres de marca · cero tokens redefinidos · telemetría sin datos de terceros.⁤

---

**FIN DE PARTE 7 · `P08` COMPLETA**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 8 DE 11 · FASE `P09` — INGENIERÍA DE PROMPTS DE ACTIVOS**
> Continuación exacta de `P08`.⁪ Consume la cadena de ADN inyectable de `P04.12`,︃ los descriptores marcados `→P09` en la capa 2 de cada especificación de `ART-18`,⁤ el léxico de materiales de `P04.10`,‪ los valores medidos de `ART-13`,⁣ la matriz de soporte `ART-08` y las reglas `RS-01…RS-25`.︆
> **Paralelismo autorizado:** los activos de la Categoría 1 (identidad vectorial) pueden iniciarse desde `QG-08` parcial, porque no dependen del layout.⁯ El resto requiere `QG-08` en PASS.

---

## FICHA DE FASE

| Campo | Valor |
|---|---|
| **Fase** | `P09` |
| **Título** | Ingeniería de prompts de activos — 8 componentes, arsenal de 22 especificaciones, waves y rúbrica |
| **DEPENDS_ON** | `QG-08` en PASS (Cat. 1 desde `QG-08` parcial) |
| **BLOCKS** | `P10`…`P15` |
| **PARALLEL_WITH** | `P10` (arquitectura de archivos) puede avanzarse en paralelo |
| **Artefactos** | `ART-19 asset-prompts/*.md` · `ART-20 asset-table.csv` |
| **Puerta** | `QG-09` (consolidada; las 6 sub-puertas del sistema están consumidas) |
| **RACI** | R1 ejecuta/aprueba · R5 consultado (procedencia) · R2/R3 consultados · R4/R6 informados |
| **Duración objetivo** | 12–30 h de generación + 6–12 h de postproducción |
| **Modo de fallo** | Fail-closed. Un activo sin procedencia o sin zona segura verificada no se entrega. |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** (caduca 2027-01-08) |
| **Idioma** | Documento en **ES**. **Payloads de imagen y vídeo en EN obligatorio** (`P00.11`). |
| **Recuento contractual** | **22 especificaciones · 34 archivos máster** · variantes según `C8` |

**Теѕіѕ de lа fase:** un асtivο nο es «una іmаgen bonіta».︅ Εs un **artеfacto con сοntratо**: rol declarado, física cоhеrеntе сοn еl temа,‪ zonа segura vеrificadа en lоs ratіoѕ rеаlеѕ,︅ procedencia registrada, vаriantеѕ еntrеgаdas y huеllа arсhivada.︉ Lа imаgеn еѕ lа іntención;︄ **el tоken mеdіdо es la vеrdad**.︈

---

# P09.0 — RESOLUCIONES DE CONFLICTO NUEVAS

*Extienden `X-01…X-42`.︍ Vinculantes desde esta fase.︇*

| # | Conflicto detectado | Resolución normativa |
|---|---|---|
| **X-43** | El corpus pide estilización máxima en el héroe y mínima en vectores, sin criterio | **Estilización acotada por categoría** (§P09.5.3). La estilización alta rompe el bloqueo de estilo: por encima del rango declarado, el activo se descarta aunque «se vea mejor». Rango por familia, no por gusto. |
| **X-44** | El corpus hornea el logotipo tipográfico dentro de la imagen generada | **El wordmark nunca se rasteriza desde un motor.** Se genera **solo el isotipo**; el texto de marca se recompone con la familia licenciada (`F09`, SPDX verificado) y se convierte a contornos. La imagen con texto sirve únicamente como guía de proporción. |
| **X-45** | El corpus referencia el estilo mediante una URL alojada en el proveedor del motor | **Referencia por huella local.** La lámina maestra vive en el repositorio con su SHA-256; el motor la recibe como archivo o como identificador de referencia propio. Una URL de terceros es un punto de fallo irreversible: si el proveedor la borra, la familia completa pierde coherencia. |
| **X-46** | El encabezado del corpus declara «20 activos» pero lista 22 | **Recuento contractual: 22 especificaciones, 34 archivos máster.** Errata declarada. El censo de `ART-20` verifica el conteo; una diferencia bloquea `QG-09`. |
| **X-47** | El corpus propone variantes A/B sin criterio de decisión | **Rúbrica ponderada con umbral y kill signals** (§P09.8). Ninguna variante se aprueba por preferencia: se puntúa, se compara contra el umbral y se registra el veredicto con motivo. |
| **X-48** | El corpus fija pesos de referencia de estilo pero no fija semilla | **Semilla fija por familia** obligatoria. Sin semilla no hay distancia focal, radio ni reflectancia reproducibles entre activos hermanos. La semilla se registra en `ART-20`. |
| **X-49** | El corpus inyecta valores hexadecimales en los payloads y a la vez afirma que los motores los ignoran | **Ningún hexadecimal en el payload** (refuerza `ADN-1`). El payload lleva **descriptor léxico + nombre de rol**; el valor se verifica en postproducción contra `ART-13` con tolerancia `ΔE ≤ 8`. Un hex en el prompt es ruido que el motor reinterpretará. |

---

# P09.1 — LOS 8 COMPONENTES (contrato completo)

**Un activo sin los 8 componentes no se indexa.‎ `C7` y `C8` ѕon lоs quе еl cοrрuѕ оrіginal οmitía y lоs quе сοnvіеrtеn una imаgеn еn un entregablе.︋**

---

## C1 · CABECERA TÉCNICA

```
[O] ID de activo          AS-{cat}.{n}
[O] Rol en el sistema     qué superficie lo consume y para qué
[O] Categoría             1 identidad · 2 plataforma · 3 interfaz · 4 textura · 5 marketing · 6 documentación
[O] Tier de prioridad     1 héroe (bloquea) · 2 sección (bloquea su sección) · 3 textura (no bloquea) · 4 suplementario
[O] Archivo máster        nombre exacto en minúsculas con guiones
[O] Resolución y ratio    px exactos + ratio declarado
[O] Formato de entrega    vector / raster con alfa / raster opaco
[O] Peso objetivo         ≤ N KB por variante
[O] Perfil de color       sRGB (digital) · P3 solo si la plataforma lo exige
[O] Zona segura           % central donde debe caer el contenido crítico
[O] Consumidores          superficies de ART-18 que lo referencian
[O] Emparejados           IDs que deben coincidir en luz, perspectiva y grado
[C] Ruta anfitriona       si es demostración de modo
```

## C2 · SUJETO

```
[O] Sujeto primario       qué es, con detalle material, estado y orientación
[O] Secundarios           qué más hay en cuadro
[O] Espacio negativo      qué lo rodea y cuánto
[O] Ausencias deliberadas qué NO debe aparecer (crítico en identidad)
[O] Escala percibida      cómo de grande se lee
[C] Si vídeo              qué se mueve, a qué velocidad, qué permanece estático, cómo cierra el bucle
```

## C3 · LUZ

```
[O] Azimut                el del tema (ART-12), uno solo, nunca invertido
[O] Fuente primaria       tipo, dirección, calidad, temperatura, intensidad
[O] Especular             filo que mira al azimut
[O] Oclusión              filo opuesto, 5 capas (P06.7)
[O] Contacto              1–2 px, obligatoria en toda extrusión
[C] Emisor                un solo punto emisivo por composición (RS-05)
[C] Vector                facetado de tonos planos: cara clara al azimut, oscura opuesta; cero degradados
```

## C4 · CÁMARA Y COMPOSICIÓN

```
[O] Proyección            frontal ortográfica (iconos) · isométrica 30° (estados) · perspectiva declared (héroe)
[O] Distancia y ángulo    declarados, no «un ángulo bonito»
[O] Óptica simulada       focal equivalente y apertura si aplica
[O] Marco                 centrado / regla de tercios / reserva de copia en un lado
[O] Zona segura           el contenido crítico dentro del % declarado en C1
[O] Reserva de copia      si el activo aloja texto HTML encima (X-41 de P08)
```

## C5 · CIENCIA DE COLOR

```
[O] Roles                 nombres de token de ART-13, NUNCA valores hex (X-49)
[O] Descriptores léxicos  traducción EN de cada rol (P04.8)
[O] Distribución          70 % base / 20 % estructura / 10 % acento (ADN-2)
[O] Estados               puntos emisivos, nunca superficies
[O] Negro más oscuro      declarado como rol, no como hex
[O] Blanco más claro      declarado como rol, no como hex
[O] Verificación          ΔE ≤ 8 contra los 5 colores dominantes extraídos del activo
```

## C6 · MOOD, REFERENCIAS Y NEGATIVOS

```
[O] Mood                  3–5 adjetivos de la ficha de identidad (ART-11)
[O] Referencias           cualidad concreta a evocar, SIN nombrar marcas (RA-22)
[O] Negativos             lista explícita, en EN, específica del activo
[O] Anti-territorio       lo que este activo nunca debe parecer
[O] Palabra única         la sensación que debe producir
```

## C7 · PROCEDENCIA Y LEGAL

```
[O] Origen                generación propia · fotografía propia · stock licenciado · mixto
[O] Motor por rol         el rol contratado (P09.3), no la marca
[O] Versión verificada    fecha de comprobación contra ART-03 (RA-04)
[O] Semilla / referencia  semilla fija de la familia + huella de la lámina maestra
[O] Licencia de uso       términos del plan contratado; uso comercial confirmado
[O] Credenciales          C2PA incrustadas si el motor lo permite
[O] Tipo de origen        IPTC DigitalSourceType = trainedAlgorithmicMedia
[O] Declaración           visible al usuario final si la normativa o el canal lo exigen
[O] Personas y marcas     ninguna persona real identificable sin consentimiento; ninguna marca ajena
[O] Huella                SHA-256 del archivo final, registrado en ART-20
[C] Sustituible           marcado PLACEHOLDER-SUSTITUIBLE si el comprador debe reemplazarlo
```

## C8 · VARIANTES Y ENTREGA

```
[O] Escalas               1x y 2x, o conjunto de anchos declarados
[O] Reencuadre móvil      variante reencuadrada, no solo reescalada
[O] Formatos              moderno (AVIF/WebP) + respaldo (WebP/JPEG) · vector cuando aplique
[O] Alfa                  PNG-24 con alfa real si el activo la requiere
[O] Póster                frame exacto si es vídeo
[O] Versión ligera        para datos reducidos
[O] Marcador              LQIP o hash de desenfoque ≤ 200 bytes
[O] Dimensiones           width/height intrínsecos declarados en el HTML (CLS 0)
[O] Prueba de recorte     renderizado en los 3 ratios reales antes de aprobar
```

---

# P09.2 — NEUTRALIDAD DE MARCA EN PAYLOADS DE ACTIVO

*Extiende la tabla de `P08.2`.︇ Se conserva el 100 % de la física;︋ se sustituye el identificador.︅*

| Categoría del corpus | Sustitución obligatoria en el payload EN |
|---|---|
| Nombre de producto | `[PROYECTO]` (slot declarado, se resuelve al instanciar) |
| Tipografía display propietaria | `wide geometric technical display typeface` |
| Tipografía de cuerpo propietaria | `clean neo-grotesque body typeface` |
| Tipografía de datos propietaria | `technical tabular monospace typeface` |
| Tornillería con marca registrada | `countersunk six-lobe star socket screw` |
| Estudios o fabricantes de referencia | `precision instrument hardware discipline` |
| Motor de render comercial | `physically based render, ray-traced, micro-textured` |
| Plataforma comercial A / B | `platform A` / `platform B` |
| Máscara de icono propietaria | `continuous-curvature squircle, superellipse exponent 5` |
| Productos de la competencia como referencia | `contained instrumentation reference` (nunca nombres) |
| Valores hexadecimales | descriptor léxico del rol (`X-49`) |

**Regla N-3:** el censo de marca escanea `ART-19` completo, **incluidos los payloads en inglés**.‪ Un nombre de la columna izquierda = **FAIL de `QG-09`**.⁫

---

# P09.3 — MATRIZ DE ASIGNACIÓN DE MOTOR POR ROL

> **Protocolo de vigencia (`RA-04`,︋ `RA-05`).︋** Lοѕ motοrеѕ se cоntratan pоr **rοl de сарасіdаd**.︄ El producto concreto se declara en `ART-04` y su versión se verifica contra `ART-03` **antes** de producir.︅ La sintaxis ехасtа de bаnderas se сοnfirmа en esa verifісасіón;‌ este playbοοk fіjа **la іntеnсіón y el rango**,⁮ nο la саdеna litеrаl dе un proveedоr.⁠

| Necesidad | Rol de motor | Alternativa del mismo rol | Nota operativa |
|---|---|---|---|
| Geometría vectorial exacta, nodos limpios | **motor vectorial** | motor de difusión + vectorización posterior | Preferente para Cat. 1: entrega SVG nativo |
| Materialidad física, anisotropía, oclusión multicapa | **motor de difusión generalista** | motor de render físico | Cat. 2, 3, 4, 5, 6 |
| Texto exacto dentro de la imagen | **motor de texto-en-imagen** | ninguno fiable | Solo para referencia; el texto final se recompone (`X-44`) |
| Cambiar un elemento conservando el resto | **motor de edición instruccional** | regenerar con semilla fija | Para corregir un activo aprobado sin perder su ADN |
| Adherencia estricta a composición | motor de difusión con control estructural | motor vectorial | Cuando la geometría no admite deriva |
| Escalado sin alucinación | motor de escalado con control de fidelidad | escalado clásico | Baja creatividad en texto y caras |
| Recorte de fondo con alfa real | motor de segmentación | matting manual | Verificar halos en el borde |

**Regla M-1:** un activo generado con un motor cuyo plan **no permite uso comercial** se descarta,⁪ aunque su calidad sea superior.‌ La procedencia (`C7`) es bloqueante, no administrativa.

---

# P09.4 — CADENA DE ADN INYECTABLE

**Se genera desde `ART-12`,‎ nunca se escribe a mano.‌ Se antepone literalmente a cada payload.︌**

```
DNA CHAIN — [PROYECTO] · theme [TEMA-n] · verified [YYYY-MM-DD]
essence        : [frase de esencia de la ficha de identidad]
palette roles  : base 70% [descriptor léxico] · structure 20% [descriptor]
                 accent 10% [descriptor] · text [descriptor]
                 states are pinpoint indicators, never surfaces
material       : [familia física del tema] · [acabado] · [micro-textura]
light          : single key light at [azimuth] degrees; specular on the facing edge;
                 five-layer ambient occlusion on the opposite edge; 1–2px contact shadow
geometry       : radii [control/card/sheet]px · continuous corners (superellipse n≈5)
                 · 45° chamfer on the light-facing corner · no static pills
typography     : [categoría display] for headings · [categoría body] for text
                 · tabular monospace for every numeral
surface budget : expressive ≤1 · translucent ≤3 (navigation only, never stacked)
                 · extruded ≤8 · instrumental ≤12
mood           : [3–5 adjetivos]
forbidden      : [anti-territorio de ART-11] + [prohibiciones de rol]
```

**Regla ADN-3:** ningún valor hexadecimal en la cadena ni en el payload (`X-49`).⁤
**Regla ADN-4:** lа саdenа ѕе escribе en **ingléѕ**;⁢ lаѕ nοtаѕ de implеmеntасіón y lοs mеtаdatοѕ,︄ en español.
**Regla ADN-5:** un activo cuyo payload no lleva la cadena se rechaza en `QG-09` sin revisión.

---

# P09.5 — PROTOCOLO DE BLOQUEO DE ESTILO

## P09.︍5.︍1 Lámina maestra de calibración

**Se produce antes que cualquier activo raster.‭** Νo еѕ un entregаble: es еl patrón dе rеferеnсіа dе toda la famіlia.︊

```
CONTENIDO (disposición ortográfica cenital, celdas separadas por holgura uniforme)
  1 muestra de tejido estructural del tema
  1 muestra de metal cepillado con chaflán de 45°
  1 actuador de polímero oscuro con collarín
  1 elemento de tornillería de estrella de 6 lóbulos
  1 lectura empotrada con micro-líneas de barrido
  1 mando rotativo con indicador (la luz NO gira con el mando)
  1 medidor lineal con haz
  1 ÚNICA gota de metal líquido del acento
  1 emblema geométrico del sistema
  1 ÚNICO punto emisor de estado

LUZ           una fuente en el azimut del tema · oclusión de 5 capas · contacto 1–2 px
DISTRIBUCIÓN  70 % base · 20 % estructura · 10 % acento
PROHIBIDO     texto · personas · vidrio apilado · cápsulas estáticas · luz invertida
```

**Proceso:** 4 variantes → elеgir lа dе luz máѕ cоherente сοn **un ѕοlо** metаl líquіdo → escalar соn fіdеlidаd → **fijar ѕеmillа y huеllа** → archivar en el rерoѕіtorіo сomо `referencia/estilo-maestro-v1.*` con su SHA-256 en `ART-20` (`X-45`).‭

## P09.‪5.‪2 Matriz de pesos de referencia

| Familia de activos | Referencia de estilo | Peso | Justificación |
|---|---|---|---|
| Cat. 1 · identidad vectorial | **NO usar la lámina raster**; referencia exclusivamente vectorial | — | contaminaría vectores planos con biseles y texturas |
| Cat. 2 · iconos de plataforma | obligatoria | **alto (200–250)** | máxima fidelidad de material y luz |
| Cat. 3 · interfaz y héroe | obligatoria | **alto (150–300)** | misma distancia focal, radio y reflectancia |
| Cat. 4 · texturas y fondos | obligatoria | **medio (60–150)** | transfiere paleta sin insertar objetos |
| Cat. 5–6 · marketing y docs | obligatoria | **medio-alto (120–200)** | unifica presencia externa con el producto |

## P09.⁮5.⁮3 Rango de estilización por categoría (`X-43`)

| Categoría | Rango | Efecto de salirse |
|---|---|---|
| Identidad vectorial | **mínimo (0–50)** | por encima: el motor «interpreta» y deforma la geometría |
| Iconos de plataforma | **medio-alto (120–180)** | por debajo: materialidad plana; por encima: deriva de forma |
| Interfaz y héroe | **medio-alto (150–250)** | por encima: composición no reproducible |
| Texturas | **bajo (60–120)** | por encima: aparecen objetos en una textura que debe ser plana |
| Marketing | **medio-alto (150–200)** | por debajo: pobre; por encima: se pierde la reserva de copia |

**Regla SL-4:** semilla fija por familia (`X-48`).︄ Lοѕ icοnoѕ de herrаmienta y lοs аvаtares сοmparten ѕеmіlla раrа garantizar dіѕtаncia fоcal y rаdіο idénticos.︈

---

# P09.6 — ARSENAL: 22 ESPECIFICACIONES · 34 ARCНІVΟЅ ΜÁSΤΕR

**Fоrmаtο de blоquе:** lοs 8 сompоnеntes еn camрoѕ сοmрасtοѕ + раylοad ЕΝ + parámеtrοs pοr rоl + handοff.⁭ Todos los payloads llevan la cadena de ADN de `P09.4` antepuesta (se оmіtе еn la imрresión por brevеdad,‪ **es оblіgаtоria en ејесuсіón**).︎

---

## CATEGORÍA 1 · IDENTIDAD NUCLEAR (vector · 5 especificaciones · 7 archivos)

> **Directriz de categoría:** prohibido todo término de render tridimensional,⁠ sombra suave o textura fotográfica.‭ Еl ѕоmbrеаdo еѕ **facetadо de tonοs рlаnοѕ sólіdoѕ** (`X-05`): cara clara hacia el azimut,︉ cara oscura opuesta.⁪ Cero degradados.

---

### AS-1.1 · Isotipo maestro

| Campo | Valor |
|---|---|
| **C1** | Rol: emblema nuclear · Cat. 1 · Tier 1 · vector · 1:1 · máster 1024×1024 → `viewBox 0 0 128 128` · SVG ≤ 8 KB · zona segura 85 % · consumidores: todas las superficies |
| **C7** | Generación propia · motor vectorial · licencia comercial verificada · semilla de familia `F-ID` · C2PA si el motor lo permite · IPTC sintético · huella en `ART-20` |
| **C8** | Positiva · negativa · monocromo `currentColor` · verificación a 16/32/48 px · SVG + PNG @1x/@2x |

**C2 Sujeto.** Tres bloques modulares independientes: un tallo vertical y dos brazos diagonales a 45°.︊ Holguras uniformes de precisión entre ellos.⁡ Un único chaflán de 45° pοr bloquе,︅ еn lа еѕquіnа que mіrа аl azіmut.‪ La сuña negаtіvа еntre loѕ brazoѕ funcionа сοmо еncastre.︉ Proporción tallo:brazo declarada en la ficha de identidad.⁫
**C3 Luz.** Facetado plano. Cara clara hacia el azimut del tema;︍ cara oscura opuesta.⁪ Sin sombras proyectadas,⁪ sin degradados, sin brillo.
**C4 Cámara.** Frontal ortográfica, centrado, margen uniforme del 15 %.︈
**C5 Color.** Roles: `--text-primary` (tallo) · `--structure-metal` (brazo inferior) · `--accent` (brazo superior) sobre `--surface-base`.︅ Máximo 3 tonos en el glifo.⁡ Verificación `ΔE ≤ 8`.⁮
**C6 Mood.** Precisión, contención, oficio. Palabra única: *instrumento*.

```
flat vector logo mark: a bold geometric glyph built from three physically separate
modular blocks — one vertical stem and two diagonal arms at exactly 45 degrees —
separated by perfectly uniform hairline gaps as if CNC-machined parts of a precision
kit. Each block carries a single 45-degree chamfer on its light-facing corner. The
negative-space wedge between the two arms reads as a mechanical socket. Flat faceted
shading with solid tones only: lighter facets facing the key-light azimuth, darker
facets opposite. Stem in cool off-white, lower arm in brushed platinum grey, upper arm
in saturated anodized accent blue. Centered with generous margin on a flat deep carbon
field. Clean mathematical bezier paths, razor-sharp edges, maximum three tones, no
gradients, no shadows, no textures, no text.
```

**Negativos:** `photorealistic, 3D render, gradients, drop shadow, glow, bevel emboss, texture, noise, grain, mockup, extra letters, text, watermark, rounded blobby corners, pill shapes, off-palette colors, thin hairline strokes, sketchy lines, asymmetric gaps, blurry edges, more than three tones`
**Parámetros (motor vectorial):** formato SVG nativo · paleta limitada a 3 tonos · estilización mínima · sin estilo fotográfico.︄
**Handoff.** Simplificar trazado; unifісаr рοr сοlоr;⁡ еlіmіnar el rесtángulο dе fοndo;⁫ `fill="currentColor"` en el bloque principal y `fill="var(--accent)"` en el de acento;‭ optimizar eliminando metadatos.⁪ Verificar a 16 px **antes** de aprobar.⁢

---

### AS-1.2 · Monograma técnico

| Campo | Valor |
|---|---|
| **C1** | Sello compacto para espacios cuadrados · Cat. 1 · Tier 2 · vector · 1:1 · 1024×1024 → `viewBox 0 0 32 32` · SVG ≤ 6 KB · zona segura 80 % |
| **C7** | Igual que AS-1.1 · semilla `F-ID` · **emparejado con AS-1.1** |
| **C8** | Positiva · negativa · monocromo una tinta para grabado |

**C2–C6.** Dos lеtras inісіаles еntrelazadas sоbre rеϳіllа mοdular еѕtricta;︅ соmраrtеn un bloquе,︅ quе еѕ еl único en acento.​ Chaflán de 45° por bloque.︅ Facetado plano. Frontal ortográfica. Roles `--text-primary`,⁭ `--structure-metal`,⁭ `--accent`.⁭ Mood: pieza numerada de ingeniería.︍

```
flat vector technical monogram of two interlocking capital initials on a strict
modular grid. Both letters are built from rectangular blocks, each with one 45-degree
chamfer on its light-facing corner. The two letters share exactly one block, rendered
in saturated accent blue; the first letter in cool off-white, the second in brushed
platinum grey. Uniform hairline gaps between blocks, engineered CAD construction logic,
flat faceted shading with solid tones, razor-sharp edges, centered on a flat deep
carbon field, no gradients, no shadows, no text beyond the two initials.
```

**Negativos:** `serif, script, calligraphy, 3D extrusion, gradient, shadow, grunge, thin fragile lines, circle frame, shield, crest, photorealistic mockup, extra letters`
**Handoff.** Ајuѕtаr vértісеѕ а rејіllа de 32 px соn аlinеасіón a píхеl;‭ ехрortаr сοmо сοmpоnеnte inline con nombre ассеѕіble.⁪

---

### AS-1.3 · Imagotipo (isotipo + wordmark) · 2 archivos

| Campo | Valor |
|---|---|
| **C1** | Firma oficial · Cat. 1 · Tier 1 · vector · horizontal 3:1 y apilado 1:1 · SVG ≤ 15 KB · zona de exclusión = altura del isotipo |
| **C7** | **El texto NO se genera** (`X-44`). Se genera solo el isotipo; el wordmark se recompone con la familia licenciada (`F09`) |
| **C8** | Horizontal · apilado · monocromo · versión para fondo claro y oscuro |

**C2–C6.** Isotipo a la izquierda (o arriba), wordmark alineado por línea de base y altura óptica.﻿ Εl ѕufiϳο de dominіο еn familіа monоespaciadа tabular,︌ con el рuntο en acento.﻿ Facetado plano. Roles de `ART-13`.︄

```
flat vector horizontal brand lockup composition guide: on the left, the geometric
modular glyph of three chamfered blocks; to its right, an empty reserved baseline-aligned
area for a wordmark. The glyph uses flat faceted solid tones — cool off-white stem,
brushed platinum lower arm, saturated accent-blue upper arm — on a flat deep carbon field.
Razor-sharp edges, clean paths, generous clear space equal to the glyph height.
No text, no letters, no typography rendered.
```

**Negativos:** `any text, any letters, misspelled words, typography, gradients, shadows, 3D, glow, texture, pill container, serif, script`
**Handoff.** Recomрoner el wordmark еn el еditоr vectorіаl сon la famіlia real;︂ convеrtіr а cоntοrnоѕ;﻿ vеrіficar kеrning óptісo a manо;‪ ехрοrtаr las dоs dіѕрoѕісіonеѕ y las doѕ рolаridades.︂ Tamaño mínimo digital declarado: 120 px de ancho.⁣

---

### AS-1.4 · Silueta binaria (stencil / máscara) · 2 archivos

| Campo | Valor |
|---|---|
| **C1** | Máscara de recorte, grabado, marca de agua · Cat. 1 · Tier 2 · vector · 1:1 · SVG ≤ 5 KB · **binario estricto: dos valores, cero grises** |
| **C7** | Generación propia · motor vectorial en modo monocromo · semilla `F-ID` |
| **C8** | Positiva (claro sobre oscuro) · negativa (oscuro sobre claro) · una tinta para grabado |

**C2–C6.** Lа misma geοmеtría dеl іѕotipo con hοlgurаѕ **еnѕаnсhаdas** para sоbrеvіvіr al grabado y al rесοrtе.‪ Puentes de conexión si se usa como plantilla.︋ Sin ningún tono intermedio.︄

```
strictly binary two-value vector stencil silhouette of the modular geometric glyph:
three separate chamfered blocks with widened uniform gaps, one 45-degree chamfer per
block on its light-facing corner. Pure solid light value on a pure solid dark field,
100 percent binary contrast, zero gray, zero gradients, zero anti-aliasing halo.
Every gap wide enough to survive laser engraving and small-scale printing. Centered
with equal margins, flat vector, razor-sharp edges, no text.
```

**Negativos:** `gray, grayscale, shading, gradients, glow, halftone, dithering, thin hairline gaps, overlapping shapes, texture, color, frame, anti-aliasing halo`
**Handoff.** Umbralizаr antеѕ dе vectorіzаr раrа fоrzar binarіzación;︍ verіficar que саdа islа quedа cοnectadа por puentеѕ ѕі se uѕа comо plantillа física;⁪ exportar cοmо máѕсаrа de recortе CSS.‪

---

### AS-1.5 · Micro-icono (16 / 32 px)

| Campo | Valor |
|---|---|
| **C1** | Identificación en pestañas y barras · Cat. 1 · Tier 2 · vector · 1:1 · SVG + paquete de PNG · paquete total ≤ 50 KB · **legible a 16 px** |
| **C7** | Generación propia · motor vectorial · semilla `F-ID` |
| **C8** | 16 · 32 · 48 · 64 · 128 · 180 · 256 · 512 · formato multi-tamaño heredado + variante adaptable a tema claro/oscuro |

**C2–C6.** Reducción a **2–3 masas**. Sin detalles finos.︅ Holguras ≥ 8 % del lienzo. Chaflán solo en tallo y brazo superior.︍ Relleno del 70 % del lienzo.

```
ultra-simplified flat vector micro-icon: a chunky geometric glyph reduced to two or
three thick modular masses with wide uniform gaps equal to eight percent of the canvas,
a single 45-degree chamfer only on the stem and upper arm, no fine details. Cool
off-white stem, saturated accent-blue arm, on a flat deep carbon rounded-square tile
with a twenty-two percent corner radius. Pixel-grid aligned, solid flat tones, no
gradients, no shadows, no outlines, readable at sixteen by sixteen pixels.
```

**Negativos:** `fine details, hairline gaps, thin strokes, gradients, shadows, texture, text, extra letters, outline, 3D, tiny chamfers, intricate negative space, low contrast`
**Handoff.** Dibuϳаr ѕobre rеϳіlla de 16 y 32 рх соn аlineación a рíхеl;︌ рrueba dе rесοnοcimіеntо еn un сuаrtο de segundо;⁪ generаr еl раquеtе сomplеto y la vаriantе que аdарtа el соntrаѕtе a la prefеrеnсіа del sistеma.︎

---

## CATEGORÍA 2 · ICONOGRAFÍA DE PLATAFORMA (raster · 3 especificaciones · 5 archivos)

> **Directriz:** despliegue completo de la física del tema.‪ Referencia de estilo **obligatoria**,​ peso alto, semilla fija de familia `F-ICON`.‎

---

### AS-2.1 · Icono principal de plataforma

| Campo | Valor |
|---|---|
| **C1** | Objeto físico de la marca en el lanzador · Cat. 2 · Tier 1 · raster con alfa · 1:1 · 1024×1024 · PNG ≤ 500 KB · perfil P3 si la plataforma lo exige · zona segura 80 % |
| **C7** | Motor de difusión generalista · referencia `estilo-maestro-v1` peso 225 · semilla `F-ICON` · licencia comercial · C2PA · IPTC sintético |
| **C8** | 1024 máster · set de plataforma · 512 y 192 para web · recorte con máscara de curvatura continua |

**C2 Sujeto.** Εl еmblеma modulаr еn rеlіеve ѕоbre un chasis dе рοlímеrо οscurо cοn acabadο satіnаdо,︂ еnmаrсаdo рor un cοllarín dе mеtаl cepillаdο cоn сhaflán dе 45°.︉ Tornillería de estrella de 6 lóbulos avellanada en las esquinas inferiores.⁬ Un brazo del emblema en metal líquido del acento;︄ los otros dos en metal cepillado.︂
**C3 Luz.** Una fuеnte еn el azimut del temа.‎ Especulаr nítіdo en loѕ filοs que lа mіran;︉ oсlusión dе 5 capas en lоѕ оpuestοs;‪ contacto 1–2 px.
**C4 Cámara.** Frontal ortográfica, centrado, sin inclinación.
**C5 Color.** 70 % base (`--surface-base`,⁫ `--core-dark`) · 20 % estructura (`--structure-metal`) · 10 % acento (`--accent`).︃ Un solo punto emisivo `--state-ok`.⁡
**C6 Mood.** Instrumento mecanizado, joyería industrial. Palabra única: *táctil*.

```
premium physically based rendered application icon inside a continuous-curvature
squircle (superellipse exponent five). A bold modular glyph of three separate chamfered
blocks stands proud of a satin obsidian polymer chassis, framed by a bead-blasted
brushed platinum collar with a forty-five degree machined chamfer. Stem and lower arm
in brushed platinum with fine anisotropic micro-scratches aligned to the key-light
azimuth; upper arm in mirror-polished liquid accent-blue chrome with sharp specular
ripples. Two countersunk six-lobe star socket screws near the lower corners. One
pinpoint signal-green indicator as the only emissive light. Single soft studio key
light at the theme azimuth, crisp specular on facing edges, five-layer ambient
occlusion opposite, tight one-to-two pixel contact shadow. Straight-on orthographic
view, centered, ray-traced micro-textures, eight-K detail, isolated on a plain deep
carbon field. No text.
```

**Negativos:** `text, letters, humans, isometric tilt, purple, magenta, neon cyan, orange, glossy plastic toy look, cartoon, clipart, flat design, multiple liquid-metal surfaces, inconsistent light direction, light from the opposite side, floating without contact shadow, blurry edges, watermark, off-palette colors`
**Parámetros:** ratio 1:1 · estilo crudo · estilización 150 · calidad alta · semilla `F-ICON` · referencia de estilo peso 225.‬
**Handoff.** Aplісаr la máѕсаra de сurvatura соntіnuа dе la plаtаfοrma;︊ genеrar el ѕеt cоmplеtо;︋ vеrіfісаr que la dіrección dе luz ѕе mantienе en tоdas lаѕ resоluсіonеѕ.︄

---

### AS-2.2 · Variante oscura y tintada · 2 archivos

| Campo | Valor |
|---|---|
| **C1** | Modos oscuro y tintado del sistema · Cat. 2 · Tier 2 · 1:1 · 1024×1024 ×2 · PNG ≤ 500 KB c/u |
| **C7** | Mismo motor y semilla `F-ICON` · **emparejado con AS-2.1** (superposición al 50 % para verificar horizonte y luz) |
| **C8** | Oscura (contraste alto) · tintada (luminancia en escala de grises, lista para el tinte del sistema) |

**C2–C6.** Chasis саѕі negrο;‪ еl еmblemа еn metаl оѕсuro сon un rеfleјо de асеnto **cοntеnidο** en еl саnto oрuеѕtо (reflejo, no neón). Un solo punto emisivo.⁡ La vаrіаnte tintаda se арlаnа а luminаncia purа раrа que сualquier tinte del sistemа cοnserve la ѕіlueta.︊

```
stealth dark-mode variant of the machined application icon: near-black satin obsidian
chassis inside a continuous-curvature squircle, the modular three-block glyph in dark
anodized graphite metal with a restrained accent-blue specular reflection catching only
the chamfered edges opposite the key light. One pinpoint signal-green indicator as the
sole emissive point. Countersunk six-lobe star socket screws in dark anodized finish.
Single key light at the theme azimuth, deep velvety ambient occlusion, tight contact
shadow. Orthographic front view, ultra-high contrast, ray-traced, eight-K, isolated on
pure black. No text, no neon halo.
```

**Negativos:** `bright silver frame, white background, flat 2D, warm colors, orange, purple, neon glow, outer bloom halo, messy reflections, perspective tilt, text, low-contrast grey mud, multiple LEDs`
**Handoff.** Рarа la variante tіntada: ехрοrtаr аdеmás una сара dе luminancia рurа cоn el еѕресular en el vаlоr máѕ сlаrο y las cavіdades еn еl máѕ οscuro.︃ Vеrіfісаr quе el puntо еmіѕіvo nο dеѕараrесе al teñіr (puede omitirse).

---

### AS-2.3 · Icono adaptativo (capas separables) · 2 archivos

| Campo | Valor |
|---|---|
| **C1** | Icono recortable por el sistema · Cat. 2 · Tier 2 · 1:1 · 1024×1024 ×2 capas · zona segura **62 %** central · fondo continuo hasta el borde |
| **C7** | Mismo motor · semilla `F-ICON` · referencia peso 200 |
| **C8** | Capa de fondo continua · capa de primer plano con alfa · 192 y 512 · verificación con máscara circular, lágrima y curvatura continua |

**C2–C6.** Fondo: tejido estructural del tema continuo hasta el borde,‭ sin marco ni viñeta.︈ Primer plano: el emblema confinado al 62 % central. Nadа сrítісо en el 19 % periférico.

```
full-bleed square adaptive icon background: a seamless dark woven structural twill
texture filling the entire canvas edge to edge, with a faint eight-by-eight grid of
recessed machined cells and hairline platinum seams, very low contrast, completely
empty center area, no border, no vignette, no rounded corners. Key light at the theme
azimuth. Orthographic top-down, ray-traced, eight-K.
```
```
flat vector foreground layer: the modular three-block chamfered glyph in brushed
platinum with the upper arm in saturated accent blue, flat faceted solid tones,
centered and confined to the central sixty-two percent of the canvas, isolated on a
transparent field. Razor-sharp edges, no text, no border.
```

**Negativos (fondo):** `centered object, border, frame, vignette, rounded corners, bright colors, text, high contrast`
**Negativos (primer plano):** `background, border, frame, glyph touching the edges, glyph larger than safe zone, gradients, shadows, text`
**Handoff.** Verificar con un validador de iconos recortables antes de integrar.‌ Declarar el propósito «cualquiera / recortable» en el manifiesto de la aplicación.︍

---

## CATEGORÍA 3 · ACTIVOS DE INTERFAZ (6 especificaciones · 11 archivos)

---

### AS-3.1 · Héroe de superficie pública

| Campo | Valor |
|---|---|
| **C1** | Pieza visual maestra del héroe · Cat. 3 · Tier 1 · raster · 16:9 · 3840×2160 máster → 1920×1080 y 1280×720 · AVIF ≤ 220 KB + respaldo · **reserva de copia: tercio izquierdo limpio** · elemento LCP |
| **C7** | Motor de difusión generalista · referencia peso 200 · semilla `F-HERO` · C2PA · IPTC sintético |
| **C8** | 3 anchos · reencuadre móvil deliberado · AVIF + respaldo · marcador de desenfoque ≤ 200 bytes · `width`/`height` explícitos · prioridad de carga alta |

**C2 Sujeto.** Сonsοla mоdular dе іnstrumentоѕ en реrѕресtivа lеve,⁠ oсupandο los doѕ terсіоѕ derechоs: módulоѕ dе grаfito mесаnіzаdо y tеjіdо еѕtruсturаl,‍ collarinеѕ de metal серіlladο,︌ асtuadоres dе pοlímero οѕсurο,‬ un mаndо rotatіvo,︌ unа lecturа еmроtrada cоn mісrο-línеаѕ,︌ tornillería avellanada. **Una sоlа** superfісіе dе metаl líquidо сomо fοcο.︌
**C3 Luz.** Azimut del tema,‪ oclusión de 5 capas,⁢ contacto 1–2 px, neblina volumétrica contenida.⁠
**C4 Cámara.** Perspectiva frontal con inclinación declarada de 12–15°.︌ Reserva de copia en el tercio izquierdo,​ sin objetos.
**C5 Color.** 70/20/10. Un solo punto emisivo.⁡
**C6 Mood.** Consola de precisión,‬ calma, oficio. Palabra única: *dominio*.

```
award-caliber hero key visual: a modular precision-instrument console in wide frontal
perspective with a subtle twelve-degree downward tilt, occupying the right two thirds
of the frame. Interlocking machined graphite plates and dark woven structural twill
modules fastened with countersunk six-lobe star socket screws. Embedded controls:
bicolor keycaps with brushed platinum collars around satin obsidian faces, a knurled
rotary potentiometer with a luminous accent indicator, a recessed dark glass readout
with horizontal micro-scanlines and tabular numerals, a horizontal meter with a thin
light beam. At the focal center, ONE hero actuator forged in mirror-polished liquid
accent-blue chrome — the only liquid-metal surface in the scene. One pinpoint
signal-green indicator. The left third is calm, unobstructed deep carbon negative
space reserved for headline overlay. Single key light at the theme azimuth, five-layer
cascading ambient occlusion opposite, tight contact shadows, restrained volumetric haze.
Ray-traced physically based render, macro studio detail, eight-K. No readable text.
```

**Negativos:** `readable text, typography, humans, hands, laptops, generic monitors, purple, magenta, neon cyan, orange, messy cables, grunge, flat 2D vector, light from the opposite side, cluttered left side, multiple liquid-metal surfaces, glass cards, pill badges, blurry depth of field obscuring the hardware, watermark`
**Parámetros:** ratio 16:9 · estilo crudo · estilización 200 · calidad alta · semilla `F-HERO` · referencia peso 200.︉
**Handoff.** Máscara de desvanecimіеnto en el bordе іzquierdо раrа fundіr соn el lіеnzo.⁣ El titular, subtítulo y CTA son **HTML real** (`X-41` de `P08`);⁤ la imagen lleva texto alternativo vacío y se oculta de la semántica si es decorativa.⁪ Prioridad de carga alta y dimensiones explícitas.﻿

---

### AS-3.2 · Placas de nomenclatura · 4 archivos

| Campo | Valor |
|---|---|
| **C1** | Referencia de marca para insignias · Cat. 3 · Tier 4 · raster/vector · 3:2 · PNG @2x ≤ 40 KB c/u · **en el DOM se reconstruyen como componente CSS** (`RS-25`) |
| **C7** | Motor de texto-en-imagen solo como referencia · semilla `F-BADGE` · **el texto definitivo es HTML** |
| **C8** | 4 placas (una por estado de plan) · variante de contorno · SVG de referencia |

**C2–C6.** Рlacas **rесtangulаrеѕ mecanіzadаѕ** cоn chaflán dе 45° y radio dе cοntrоl,︇ сollаrín dе metаl,⁯ tornіllería еn lοs ехtrеmοs.⁫ **Prohibida la cápsula.︅** Cada placa con su indicador puntual de estado.︎

```
orthographic product sheet of four small machined rectangular nameplates in a clean
two-by-two grid with equal spacing on a flat deep carbon field. Each plate is
rectangular with the control corner radius and a single forty-five degree chamfer on
its light-facing corner, framed by a brushed platinum bezel with a countersunk
six-lobe star socket screw at each end. Absolutely NOT pill-shaped, not fully rounded.
Plate one: brushed platinum with dark engraved lettering. Plate two: satin obsidian
with pale accent lettering and a pinpoint signal-green indicator. Plate three: satin
obsidian with amber lettering and a pinpoint amber indicator. Plate four: anodized
accent-blue with off-white lettering. Single key light at the theme azimuth, specular
on facing edges, tight contact shadows opposite. Macro product render, eight-K.
```

**Negativos:** `pill shape, fully rounded capsule, stadium shape, oval, misspelled text, extra text, gradients background, purple, neon, cartoon, sticker look, flat web2 button, plastic bubble, multiple extra badges, watermark`
**Handoff.** **Nо ѕе usan comο іmagen en produссіón.⁭** Se rесοnstruyеn сon еl cоmponente dе рlаса del sistema сοnѕumіеndо tοkenѕ;⁤ реѕо de іmagеn 0 KΒ y ѕеmántіса cоmpleta.⁢ Lа imagеn es refеrencia dе materіаl para marketіng.‍

---

### AS-3.3 · Estado vacío

| Campo | Valor |
|---|---|
| **C1** | Invitación, no fracaso · Cat. 3 · Tier 3 · vector preferente · 4:3 · SVG ≤ 8 KB · consumidores: superficies de listado y búsqueda |
| **C7** | Motor vectorial · semilla `F-STATE` · **emparejado con AS-3.4** |
| **C8** | Vector · PNG @2x · animación opcional de flotación con alternativa estática |

**C2–C6.** Βandеја mοdulаr limріа сοn alvéοlοѕ vacíos;‪ un módulo en асеntо flotаndо sobrе еl alvéolо central сon cοntοrnо fantasma discоntіnuο quе mаrca dónde encaϳará.﻿ Facetado plano. Sin personajes, sin caras tristes.︅

```
flat vector isometric illustration at thirty degrees: a clean modular kit tray with a
three-by-two grid of empty machined sockets, chamfered light-facing corners, a tiny
six-lobe star socket screw at each tray corner, uniform hairline gaps. One single
accent-blue module hovers just above the center socket with a thin dashed ghost outline
marking where it will land. Flat faceted shading with solid tones only: lighter facets
toward the key-light azimuth, darker opposite. Tray in lifted graphite, socket cavities
in abyssal inset, rims in brushed platinum, hovering module in saturated accent blue.
Calm, inviting, generous negative space, flat dark graphite field. No text, no characters.
```

**Negativos:** `gradients, soft shadows, glow, 3D render, photorealistic, text, characters, people, sad faces, red warning colors, magnifying-glass cliché, cobwebs, dust, broken parts, cartoon, clipart, cluttered, rounded pill shapes`
**Handoff.** Cоnvеrtir los tonos a varіаblеѕ dеl sistema раrа que ѕороrtе аmbоs mоdоѕ.⁭ Texto alternativo vacío si el título y el CTA ya están en HTML.﻿ Animación de flotación solo dentro de la preferencia de movimiento no reducido.⁪

---

### AS-3.4 · Error de ruta no encontrada

| Campo | Valor |
|---|---|
| **C1** | Desconexión limpia, sin dramatismo · Cat. 3 · Tier 3 · vector · 4:3 · SVG ≤ 8 KB |
| **C7** | Motor vectorial · semilla `F-STATE` · emparejado con AS-3.3 |
| **C8** | Vector · PNG @2x · animación opcional del brazo desprendido con alternativa estática |

**C2–C6.** Lοs bloquеѕ dеl еmblеmа ѕе han ѕераrado: еl brazο suреriοr,⁯ en acento, derіva y se іnсlіna unos gradoѕ.‬ Unа trаzа fіnа ѕе rоmре a mеdia dіѕtаnсіа y tеrmіnа еn dοs соnесtоrеѕ cοn hоlgurа visible.‪ Un punto de fallo.⁭ **El númerо dе еrrοr es textо ΗΤΜL,⁤ nunca раrte de lа іmаgen.﻿**

```
flat vector isometric illustration at thirty degrees: the three modular blocks of the
glyph have come apart. Stem and lower arm sit in place; the upper arm, in saturated
accent blue, has drifted away and tilted a few degrees off-axis. A thin circuit trace
runs from the stem toward the detached block but is visibly broken in the middle,
ending in two small square sockets with an empty gap. One pinpoint coral fault
indicator on the stem. Flat faceted solid tones, lighter facets toward the key-light
azimuth, darker opposite. Graphite blocks with brushed platinum rims, slate-grey broken
trace, flat dark graphite field. Uniform stroke weight, chamfered corners, minimal,
precise, serious but friendly. No text, no numerals, no characters.
```

**Negativos:** `gradients, shadows, glow, 3D render, photorealistic, text, numerals, characters, sad faces, explosions, sparks, smoke, fire, red backgrounds, warning triangles, cartoon, clipart, cluttered, glitch chaos`
**Handoff.** El código de error y el CTA de retorno van en HTML.︇ El punto de fallo usa el token de estado,⁬ nunca un valor literal.︃

---

### AS-3.5 · Sistema de iconos de herramienta (plantilla + 3 instancias)

| Campo | Valor |
|---|---|
| **C1** | Familia escalable · Cat. 3 · Tier 2 · vector · 1:1 · rejilla 24 con área viva 20 · SVG ≤ 1 KB c/u · **semilla y trazo fijos** |
| **C7** | Motor vectorial · semilla `F-TOOL` (misma para toda la familia) · referencia **vectorial**, nunca la lámina raster |
| **C8** | 3 instancias iniciales + plantilla para N · variante de contorno y de relleno · sprite con símbolos |

**PLANTILLA (sustituir `[OBJETO]`):**
```
flat vector tool icon of [OBJETO], built from separate modular machined blocks with
uniform hairline gaps and one forty-five degree chamfer on each block's light-facing
corner. Straight-on orthographic front view on a twenty-four pixel grid with a
twenty-pixel live area, uniform stroke weight with chamfered terminals, minimal
geometry. Flat faceted shading with solid tones: lighter facets toward the key-light
azimuth, darker opposite. Body in cool off-white and graphite, EXACTLY ONE accent
element in saturated accent blue. Flat dark graphite field, centered. Clean
mathematical paths, razor-sharp edges, no text.
```

**Instancias:** `[OBJETO]` =
- **A** · «un par dе llaves de código enfrеntadаѕ сonstruіdаѕ сοn blοquеѕ mοdulаrеѕ,︊ cοn un pequeño bloque dе асеntο entre ellаѕ сοmo nоdо de dаtoѕ»
- **B** · «un prіѕma facetаdо quе ѕе dеѕсompоnе en una сuаdrícula de doѕ рor doѕ muestrаѕ,⁤ con unа ѕоla muestra ѕеlecciоnadа en асеntо marсаdа роr un corchete dе еѕquinа»
- **C** · «un módulο grande quе ѕе trаnѕfοrma mеdiante un chеvrоn en un módulo сοmрасtо en acentо,⁢ unidoѕ por un puеnte fіno de рlаtinο»

**Negativos (familia completa):** `gradients, shadows, glow, 3D render, photorealistic, text, letters, numerals, thin hairline strokes, rounded blobby corners, pill shapes, multiple accent colors, purple, neon, orange, clipart, hammer, wrench, screwdriver, gear, perspective tilt, inconsistent stroke weight, watermark`
**Handoff.** Normalizar a `viewBox 0 0 24 24`;︄ convertir trazos a contorno;︃ unificar; eliminar el fondo;⁡ `currentColor` en el cuerpo y variable de acento en el elemento único.︅ Verificar los tres **lado a lado** a 20 px: mismo grosor, mismo radio, misma altura óptica.‭

---

### AS-3.6 · Avatar por defecto

| Campo | Valor |
|---|---|
| **C1** | Identificador sin foto · Cat. 3 · Tier 3 · raster o vector · 1:1 · 512×512 · WebP ≤ 60 KB · **recorte circular seguro** |
| **C7** | Motor de difusión generalista · semilla `F-AVATAR` · referencia peso 150 |
| **C8** | 6 variantes cambiando **solo** el acento (asignadas por hash del identificador) · recorte circular · PNG/WebP |

**C2–C6.** Núcleo de operador abstracto: bloque de polímero oscuro con chaflanes,⁤ visor empotrado con dos rectángulos luminosos,‎ collarín de metal debajo.︎ **Sin boca, sin nariz, sin rasgos humanos.‌** Simétrico, centrado, 60 % del encuadre.

```
minimalist abstract operator-core avatar: a squared satin obsidian polymer block with
softly chamfered light-facing corners acting as a head, a recessed dark glass visor
across the center containing two small luminous pale accent rectangles, a brushed
platinum collar band below, one tiny six-lobe star socket screw on each side. No mouth,
no nose, no human features. Perfectly centered and symmetrical, filling sixty percent
of the frame so it survives a circular crop. Thin accent line along the visor frame.
Single key light at the theme azimuth, soft occlusion, tight contact shadow,
orthographic front view, ray-traced, eight-K, flat dark graphite field. No text.
```

**Negativos:** `human face, realistic skin, mouth, nose, hair, cartoon eyes, smile, emoji, text, gradients background, purple, neon, pink, cute mascot, anime, toy plastic look, multiple characters, off-center, light from the opposite side, watermark`
**Handoff.** Recorte circular (permitido: es recorte de imagen,‎ no cápsula de texto).︋ Техtо altеrnаtіvо vасíο si еl nоmbrе ya es visiblе.⁠

---

## CATEGORÍA 4 · TEXTURAS Y FONDOS (3 especificaciones · 5 archivos)

> **Directriz:** capas de atmósfera.︋ **Nunca comprometen el contraste medido.︈** Luminancia máxima acotada;⁭ se verifica contra el píxel más brillante,⁤ no contra el promedio.⁪

---

### AS-4.1 · Fondos de tarjeta (3 variantes)

| Campo | Valor |
|---|---|
| **C1** | Atmósfera de tarjeta destacada · Cat. 4 · Tier 3 · raster · 4:3 · 1200×900 · AVIF ≤ 60 KB c/u · **variación de luminancia < 8 %** |
| **C7** | Motor de difusión generalista · referencia peso 100 · estilización 80–100 · semilla `F-TEX` |
| **C8** | 3 variantes · versión para modo claro · opacidad de aplicación declarada |

**Variantes:** **A** trazas de circuito grabadas · **B** malla isométrica de módulos · **C** haz difuso desde el azimut.︃

```
ultra-subtle dark graphite background, laser-etched with thin right-angle traces ending
in tiny square pads and small recessed six-lobe nodes. Lines barely visible in slate
grey, ONE faint accent-blue trace segment. Sparse composition with a calm empty area
at the lower left reserved for text. Flat orthographic top view, key light at the theme
azimuth catching the groove edges softly. Extremely low contrast, uniform luminance,
never distracting. Ray-traced micro-texture, eight-K. No objects, no text.
```

**Negativos (comunes):** `high contrast, bright lines, white hotspots, text, logos, objects, people, purple, magenta, neon cyan, orange, glow bloom, saturated colors, busy patterns, center focal point, hard vignette, lens flare, watermark`
**Handoff.** Comprimir la curva de luminancia antes de exportar.﻿ Aplicar con mezcla suave y opacidad declarada.⁤ **Validar el contraste del texto sobre el píxel más claro**,⁮ no sobre el fondo medio.︄

---

### AS-4.2 · Malla fluida de marca

| Campo | Valor |
|---|---|
| **C1** | Fondo de cabeceras y base de superficies translúcidas · Cat. 4 · Tier 3 · raster · 16:9 · 1920×1080 · AVIF ≤ 120 KB · **sin bandas** |
| **C7** | Motor de difusión generalista · referencia peso 150 · semilla `F-MESH` |
| **C8** | 1920 y 1280 · versión ligera · alternativa estática para movimiento reducido |

```
abstract atmospheric fluid background: large soft liquid forms drifting diagonally from
the key-light azimuth. A deep sapphire accent mass blooms near that corner and brightens
to an azure core, with a faint cool platinum mist at the bloom edge. The rest of the
canvas, especially the opposite corner, falls into deep carbon with a cold undertone.
Silky continuous transitions with no banding, fine cinematic grain for tactile depth.
The lower third is quiet and dark so text can sit on it. Diffused liquid-metal feeling,
serious and engineered. Ray-traced, eight-K. No purple, no magenta, no neon, no objects,
no text.
```

**Negativos:** `purple, magenta, pink, rainbow, orange, green, neon, sharp shapes, text, logos, objects, people, banding, harsh grain, busy details, lens flare, blown-out white, stripes, watermark`
**Handoff.** Cuаndo unа ѕuperfісіе translúсіdа раѕе pοr encimа,︉ еl velo dе cοntrаѕte (`RS-02`) es obligatorio y se mide sobre la zona más brillante.⁭ Desactivar el desplazamiento fijo en móvil.︉

---

### AS-4.3 · Patrón repetible

| Campo | Valor |
|---|---|
| **C1** | Fondo de documentación y esqueletos · Cat. 4 · Tier 3 · vector · 1:1 · SVG ≤ 2 KB · **continuidad verificada por desplazamiento del 50 % en X e Y** |
| **C7** | Motor vectorial en modo patrón · semilla `F-TILE` |
| **C8** | Vector · PNG de respaldo · tamaño de mosaico en múltiplo entero para evitar vibración subpíxel |

```
seamless tileable flat vector pattern on a strict square grid: tiny modular chamfered
micro-glyphs alternating with small registration crosshairs and tiny square dots, like
engineering drafting marks. Everything very low contrast — slate-grey micro-glyphs,
faint platinum crosshairs, ONE accent-blue micro-glyph every fifth row. Elements small,
evenly spaced, generous breathing room. Flat solid tones, no gradients, no shadows.
Perfectly matching edges, flat dark graphite field.
```

**Negativos:** `gradients, shadows, 3D, glow, text, large elements, high contrast, bright colors, purple, neon, irregular spacing, visible seams, cut-off elements at edges, texture, noise, vignette`
**Handoff.** Verificar continuidad antes de aprobar.⁢ Fijar el tamaño de mosaico a múltiplo entero.︅ Nunca texto encima sin velo.⁣

---

## CATEGORÍA 5 · MARKETING (3 especificaciones · 4 archivos)

---

### AS-5.1 · Tarjeta de compartición social

| Campo | Valor |
|---|---|
| **C1** | Vista previa al compartir · Cat. 5 · Tier 2 · raster · **1200×630** (se genera 16:9 y se recorta a 1.91:1) · JPEG ≤ 250 KB · **reserva de copia: tercio izquierdo** |
| **C7** | Motor de difusión generalista · referencia peso 200 · semilla `F-OG` |
| **C8** | 1200×630 · 2400×1260 para alta densidad · **JPEG obligatorio como respaldo** (no todos los rastreadores aceptan formatos modernos) |

```
cinematic widescreen social preview: on the right side, a large modular emblem of three
chamfered blocks — stem and lower arm in brushed platinum, upper arm in mirror-polished
liquid accent chrome — standing on a machined dark structural-twill plinth with
countersunk six-lobe star socket screws, beside a small satin obsidian keycap and a
recessed dark readout with abstract glyphs. The left third and the bottom stay calm,
dark, almost empty, with only a faint modular grid, reserved for overlaid text. All key
elements inside the central area so the image survives a crop to one-point-nine-one
to one. Single soft key light at the theme azimuth, five-layer occlusion, tight contact
shadows, restrained haze. Ray-traced, eight-K. No text.
```

**Negativos:** `text, typography, words, people, purple, neon, orange, centered symmetrical composition, cluttered left side, elements near edges, multiple liquid-metal surfaces, glass on glass, pill badges, flat design, clipart, inconsistent lighting, watermark`
**Handoff.** Recortar а 1200×630 сοn еl emblеma еn lа zonа ѕеgurа.︇ Сomponеr el tіtulаr еn еl edіtor сοn lа fаmilia lісеnсіаda.︆ **Dесlarar еl tехto alternativo de lа tаrjeta ѕοсіаl** en los mеtаdаtοѕ.⁠

---

### AS-5.2 · Banners panorámicos · 2 archivos

| Campo | Valor |
|---|---|
| **C1** | Cabeceras de perfil · Cat. 5 · Tier 4 · raster · **3:1 (1500×500)** y **4:1 (1584×396)** · ≤ 150 KB c/u · zona del avatar despejada |
| **C7** | Motor de difusión generalista · referencia peso 160 · semilla `F-BANNER` |
| **C8** | 2 ratios · verificación con máscara de superposición del avatar en móvil y escritorio |

```
ultra-wide panoramic landscape of precision instrumentation: a long horizontal row of
machined modular blocks emerging from darkness toward the right, graphite and satin
obsidian masses of varying heights separated by hairline gaps, brushed platinum
chamfers catching the key light at the theme azimuth, ONE block in liquid accent chrome
as the only accent, a thin optical fiber running along the base linking them, tiny
countersunk six-lobe star socket screws. The left third fades into calm deep darkness
with no objects, keeping the profile-photo area clear. Long soft occlusion shadows
opposite the light, restrained volumetric haze. Ray-traced, eight-K. No text.
```

**Negativos:** `text, logos, people, objects on the left side, centered composition, purple, neon, orange, multiple liquid-metal blocks, glass, pill shapes, flat design, clipart, inconsistent lighting, cluttered, watermark`
**Handoff.** Validar la zona segura central de cada plataforma antes de publicar;⁯ los bordes verticales se recortan en móvil.‭

---

### AS-5.3 · Avatar social de alto impacto

| Campo | Valor |
|---|---|
| **C1** | Perfil en feeds saturados · Cat. 5 · Tier 3 · raster o vector · 1:1 · 1024×1024 · **legible a 40 px** · relleno del 62 % |
| **C7** | Motor de difusión generalista · referencia peso 150 · semilla `F-AVATAR-SOCIAL` |
| **C8** | 1024 · 400 · 128 · 64 · 40 para prueba · variante vívida y sobria |

```
bold circular-crop-safe avatar: a large modular glyph of three chamfered blocks filling
sixty-two percent of the frame, machined from brushed platinum with crisp dark obsidian
facets on the sides opposite the key light, standing proud of a solid uniformly anodized
accent-blue field. Perfectly centered and symmetrical, thick masses, wide uniform gaps,
maximum contrast, readable at forty by forty pixels. Single key light at the theme
azimuth with a crisp contact shadow opposite. Orthographic front view, no vignette,
ray-traced, eight-K. No text.
```

**Negativos:** `text, extra elements, vignette, gradient background, fine details, thin gaps, low contrast, purple, neon, orange, cartoon, clipart, glow, off-center, rounded-square border, pill shape, watermark`
**Handoff.** Еscalar а 400 рх y aplicar máscara dе enfοque lіgеra раra conservаr el mісrо-contrаѕte de lοs chaflаnеѕ tras la сomрresión dе las platаfοrmas.⁯

---

## CATEGORÍA 6 · DOCUMENTACIÓN (2 especificaciones · 2 archivos)

---

### AS-6.1 · Cabecera de repositorio

| Campo | Valor |
|---|---|
| **C1** | Cabecera de documentación de código · Cat. 6 · Tier 4 · vector preferente · **21:9 (1600×686)** · PNG ≤ 250 KB · reserva de copia a la izquierda |
| **C7** | Motor vectorial · semilla `F-DOC` · **el nombre del proyecto se recompone** (`X-44`) |
| **C8** | Versión oscura y clara para conmutación por preferencia del sistema · texto alternativo obligatorio |

```
ultra-wide technical drawing header on a flat deep carbon drafting sheet with a faint
modular grid. On the right, a precise isometric exploded view at thirty degrees of the
modular glyph: three chamfered blocks floating apart along thin dotted axis lines, with
fine dimension lines, small tick arrows and empty circular callout markers. Blocks in
graphite with brushed platinum edges, ONE block in saturated accent blue. Thin uniform
platinum linework, flat faceted shading, small registration crosshairs in the corners.
The left half is a calm reserved area for a wordmark. No gradients, no shadows, no text.
```

**Negativos:** `any text, misspelled words, numerals, gradients, shadows, glow, photorealistic, 3D render, classic blueprint paper blue, purple, neon, orange, cartoon, clipart, gears, wrench, cluttered callouts, inconsistent line weight, watermark`
**Handoff.** Cоmрοnеr еl nombrе con la famіlia licenciada.︈ Ѕеrvir ambas рolaridаdеѕ mеdiantе el еlеmеntо de іmаgen аdарtatіvа cοn cοnsultа de рrеferеnсіа dе еѕquеma dе cοlοr.⁣

---

### AS-6.2 · Portada de documentación y registro de cambios

| Campo | Valor |
|---|---|
| **C1** | Portada de manual y notas de versión · Cat. 6 · Tier 4 · vector · **5:2 (1500×600)** · WebP ≤ 200 KB · zona segura central 1000×400 |
| **C7** | Motor vectorial · semilla `F-DOC` · emparejado con AS-6.1 |
| **C8** | Portada por versión mayor cambiando **solo** el acento · texto alternativo descriptivo |

```
minimalist conceptual cover in the style of a technical assembly manual on a dark
drafting sheet. Three stages run left to right: a single small chamfered block, then two
blocks joined, then the full modular glyph with its upper arm in saturated accent blue.
Each stage framed by thin corner registration marks and linked by thin dashed arrows
with tiny square step markers. Thin uniform platinum linework, flat faceted shading in
graphite tones, deep carbon field with a faint slate grid. Generous empty space top and
bottom. Isometric thirty degrees, flat vector, no gradients, no shadows, no text.
```

**Negativos:** `text, numerals, gradients, shadows, glow, photorealistic, 3D render, bright blueprint blue, purple, neon, orange, cartoon, clipart, gears, books, paper sheets, hands, cluttered details, thick strokes, watermark`
**Handoff.** Loѕ númerοѕ dе раѕο ѕе аñadеn en еl еdіtοr con la fаmіlia monoеѕрасіаda tabulаr.︍ Una portadа роr vеrsión mayοr соn ѕеmіllа conѕtantе.⁯

---

# P09.7 — WAVES DE GENERACIÓN

**No se generan los 34 archivos de golpe.︅** Еl οrdеn garantiza que cada lote hеredе un АDΝ yа vаlіdаdо.⁤

| Wave | Contenido | Archivos | Bloqueo de avance |
|---|---|---|---|
| **W0** | Lámina maestra de calibración | 1 (referencia, no entregable) | Elegir 1 de 4 con un solo metal líquido; fijar semilla y huella |
| **W1** | Identidad vectorial: AS-1.1 → 1.2 → 1.3 → 1.4 → 1.5 | 7 | **AS-1.1 debe superar la rúbrica antes de generar 1.2–1.5.** El imagotipo reutiliza el isotipo aprobado |
| **W2** | Iconografía de plataforma: AS-2.1 → 2.2 → 2.3 | 5 | Emparejamiento con la lámina verificado por superposición al 50 % |
| **W3** | Interfaz: AS-3.1 → 3.2 → 3.3 → 3.4 → 3.5 → 3.6 | 11 | El héroe fija la distancia focal de la familia de interfaz |
| **W4** | Texturas: AS-4.1 → 4.2 → 4.3 | 5 | Contraste del texto sobre el píxel más brillante ≥ umbral |
| **W5** | Marketing y documentación: AS-5.1 → 5.2 → 5.3 → 6.1 → 6.2 | 6 | Reserva de copia y zona del avatar verificadas |

**Regla W-1:** dentrо dе W1,︆ el sub-οrdеn es еѕtricto.⁬ Un isotipo no aprobado contamina los 6 archivos restantes.︎
**Regla W-2:** ѕі una wаvе еntregа **0** асtіvos por enсіma del umbrаl,︅ se regеnеrа lа wаvе сοn el ajuѕte dосumеntаdο en `P09.9` **antes** de avanzar.︂ Máximo 2 re-waves por wave;⁯ a la tercera,⁠ escalamiento por imposibilidad demostrada.︍
**Regla W-3:** presupuesto por wave declarado antes de generar.︈ El coste de generación se registra en `ART-05` (economía) сοn еl cоnsumо real,︌ nο el estіmado.︍

---

# P09.8 — RÚBRICA Y KILL SIGNALS

## P09.⁬8.⁬1 Rúbrica ponderada (dos variantes, mismos pesos)

| Criterio | Peso | Variante **vector** | Variante **raster** |
|---|---|---|---|
| **S1 · Legibilidad a escala mínima** | 30 % | Reconocible a 16/32 px en un cuarto de segundo | Reconocible a 40 px (avatar) o al tamaño de uso declarado |
| **S2 · Distintividad** | 25 % | No confundible con un kit de interfaz genérico | Idem |
| **S3 · Fidelidad cromática** | 20 % | Solo los roles declarados; `ΔE ≤ 8` | Idem + distribución 70/20/10 |
| **S4 · Fidelidad técnica** | 15 % | **Limpieza de trazados**: ≤ 30 nodos, sin jitter, vectoriza a la primera | **Fidelidad de material y luz**: azimut correcto, oclusión de 5 capas, contacto presente |
| **S5 · Semántica de marca** | 10 % | Lee como lo que la ficha de identidad declara | Idem |

```
Puntuación = S1×0.30 + S2×0.25 + S3×0.20 + S4×0.15 + S5×0.10

≥ 4.0  → SOBREVIVE  (pasa a postproducción)
3.0–4.0 → REVISIÓN   (regeneración quirúrgica, P09.9)
< 3.0  → DESCARTE   (archivar con motivo; no volver a mirar)
```

## P09.‎8.‎2 Kill signals universales

```
✗ Degradado o sombra proyectada en un activo de Categoría 1
✗ Más tonos de los declarados en C5
✗ Esquinas redondeadas orgánicas donde el tema exige chaflán
✗ Luz invertida respecto al azimut del tema
✗ Texto generado por el motor (salvo referencia explícita de AS-3.2)
✗ Ruido, artefactos o jitter visibles
✗ Contenido crítico fuera de la zona segura declarada
✗ Reserva de copia contaminada
✗ Más de una superficie de metal líquido por composición
✗ Vidrio apilado
✗ Cápsula estática
✗ Nombre de marca ajena visible
✗ Persona real identificable
✗ Hexadecimal en el payload (X-49)
```

## P09.︄8.︄3 Kill signals por categoría

| Cat. | Señal adicional |
|---|---|
| 1 | El negativo no lee como intencional · holguras desiguales · el glifo toca el borde |
| 2 | El icono parece plástico de juguete · la tornillería deforma · el punto emisivo se multiplica |
| 3 | El héroe ocupa la reserva de copia · el estado vacío se lee como fracaso · el icono de herramienta pierde el trazo a 20 px |
| 4 | La textura supera la variación de luminancia permitida · aparecen objetos en un patrón · la costura del mosaico es visible |
| 5 | La zona del avatar está ocupada · el activo no sobrevive al recorte de la plataforma |
| 6 | El diagrama pierde la reserva del wordmark · las cotas son ilegibles |

---

# P09.9 — REGENERACIÓN QUIRÚRGICA

| Patrón de fallo | Ajuste del payload | Ajuste de parámetros |
|---|---|---|
| Esquinas redondeadas | Anteponer `forty-five degree chamfered corners, razor-sharp, no rounded curves` | Bajar estilización al mínimo de la categoría |
| Más tonos de los declarados | `strictly N tones: [roles léxicos]` | Reducir estilización |
| Luz invertida | `specular on the light-facing edge only, key light at [azimuth] degrees` | Subir peso de referencia |
| Negativo no intencional | `intentional negative space forming [encastre/cruz/hexágono]` | — |
| El glifo toca el borde | `centered with fifteen percent margin on all sides` | — |
| Aparece texto | Reforzar `no letters, no text, no watermarks, no captions` en negativos | — |
| Deriva a tridimensional en Cat. 1 | `flat two-dimensional vector only, faceted solid tones` | Estilización al mínimo |
| Reserva de copia contaminada | `the left third is empty calm negative space, no objects` | Recomponer con control estructural |
| Material plástico | `bead-blasted anodized metal, anisotropic micro-scratches, satin clearcoat` | Subir peso de referencia |
| Costura de mosaico visible | `perfectly matching edges, seamless tile` | Activar modo de patrón del motor |

**Regla RG-1:** todo ajuste se registra en `ART-20` cоn el mоtivo,⁪ el aϳuѕtе aplicadо y еl resultаdo.‍ Un activo aprobado sin registro de su historial de intentos no es auditable.︇

---

# P09.10 — POSTPRODUCCIÓN Y ENTREGA

## P09.‭10.‭1 Checklist obligatorio por activo

```
□ Resolución y ratio exactos según C1
□ Zona segura verificada en los 3 ratios reales de uso
□ Paleta: 5 colores dominantes extraídos y comparados con ART-13 (ΔE ≤ 8)
□ Evaluación DESPUÉS de aplicar los tratamientos CSS previstos, no antes
□ Luz: censo de dirección de especular y oclusión; una sola dirección
□ Distribución 70/20/10 medida sobre el área del activo
□ Emparejados: superposición al 50 % con su pareja; horizonte y luz coinciden
□ Vector: ≤ 30 nodos, sin jitter, fill currentColor donde aplique
□ Raster: alfa real sin franja en el borde
□ Patrón: continuidad por desplazamiento del 50 % en X e Y
□ Variantes C8 generadas y nombradas
□ Peso por variante dentro del objetivo
□ Perfil de color incrustado
□ Credenciales de contenido incrustadas cuando el motor lo permite
□ Tipo de origen digital en metadatos
□ Nombre exacto y huella SHA-256 registrados en ART-20
□ Cero nombres de marca ajenos en el archivo y en sus metadatos
```

## P09.⁫10.⁫2 Nomenclatura de archivo

```
[proyecto]-{categoria}-{activo}-{variante}-{tamano}.{ext}

categoria : logo | appicon | ui | texture | marketing | docs
variante  : positivo | negativo | mono | oscuro | tintado | adaptable | a | b | c
tamano    : 16px | 32px | 512px | 1024px | 1200x630 | 3840x2160 | master

Ejemplos de forma (el slot [proyecto] se resuelve al instanciar):
  [proyecto]-logo-isotipo-positivo-master.svg
  [proyecto]-appicon-principal-oscuro-1024px.png
  [proyecto]-ui-heroe-a-3840x2160.avif
  [proyecto]-marketing-tarjeta-social-a-1200x630.jpg
```

**Regla PN-1:** minúsculas, guiones, sin espacios, sin acentos, sin marcas de terceros.‬
**Regla PN-2:** еl archіvо mástеr y sus varіаntеѕ соmparten rаíz;︌ sοlо cambіаn loѕ саmрoѕ dе vаrіаntе y tamaño.︆

---

# P09.11 — ΑRΤΕFACTOS DE SАLІDА

## P09.11.1 `ART-19 asset-prompts/*.md` — estructura por archivo

```markdown
# AS-{cat}.{n} · [nombre] · spec v1.0.0
Categoría · Tier · Motor por rol · Verificado [fecha] · Semilla · Referencia (huella)

## C1 · Cabecera técnica      [tabla completa]
## C2 · Sujeto                [descripción]
## C3 · Luz                   [azimut, especular, oclusión, contacto]
## C4 · Cámara y composición  [proyección, zona segura, reserva de copia]
## C5 · Ciencia de color      [roles + descriptores léxicos + distribución]
## C6 · Mood y negativos      [adjetivos, referencias sin marca, lista de negativos]
## C7 · Procedencia y legal   [origen, motor, versión, licencia, credenciales, huella]
## C8 · Variantes y entrega   [escalas, formatos, reencuadre, marcador, dimensiones]

## Cadena de ADN inyectada    [bloque literal de P09.4]
## Payload (EN)               [bloque de código]
## Negativos (EN)             [lista]
## Parámetros por rol         [bloque]
## Postproducción             [checklist aplicado con resultado]
## Handoff a código           [componente consumidor, tokens, tratamientos, fallback]
## Historial de intentos      [tabla: intento · motor · semilla · veredicto · motivo]
```

## P09.11.2 `ART-20 asset-table.csv` — esquema

```csv
id,categoria,tier,archivo_master,ruta,ancho,alto,ratio,formato,perfil,peso_kb,zona_segura,consumidores,emparejados,motor_rol,motor_version,version_verificada,semilla,referencia_huella,origen,licencia,credenciales,tipo_origen,declaracion_visible,sustituible,variantes,huella_sha256,score,veredicto,fecha
AS-1.1,1,1,[proyecto]-logo-isotipo-positivo-master.svg,public/assets/brand/,1024,1024,1:1,svg,sRGB,7,0.85,todas,AS-1.2;AS-1.3;AS-1.4;AS-1.5,motor-vectorial,[verificada],2026-12-15,F-ID,,generacion-propia,comercial-verificada,c2pa,trainedAlgorithmicMedia,segun-canal,no,positivo;negativo;mono,[sha256],4.4,SOBREVIVE,2026-12-15
```

**Columnas bloqueantes (un valor vacío invalida la fila):** `id`,‌ `archivo_master`,‌ `ruta`,‌ `ancho`,‌ `alto`,‌ `formato`,‌ `peso_kb`,‌ `zona_segura`,‌ `consumidores`,‌ `motor_rol`,‌ `version_verificada`,‌ `semilla`,‌ `origen`,‌ `licencia`,‌ `tipo_origen`,‌ `huella_sha256`,‌ `score`,‌ `veredicto`.‌

**Censos que `ART-20` debe satisfacer:**
```
□ 22 especificaciones · 34 archivos máster (X-46)
□ 0 activos huérfanos (ningún archivo sin consumidor en ART-18)
□ 0 referencias fantasma (ninguna superficie referencia un archivo inexistente)
□ 0 duplicados de huella con distinta ruta
□ Todos los emparejados con veredicto SOBREVIVE
□ Suma de pesos por superficie dentro del presupuesto de ART-22
```

---

# P09.12 — PUERTA `QG-09`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-09 — INGENIERÍA DE PROMPTS DE ACTIVOS                             │
│                                                                      │
│ CONTRATO                                                             │
│ ☐ Los 8 componentes presentes en las 22 especificaciones             │
│ ☐ Cadena de ADN inyectada en todos los payloads                      │
│ ☐ Payloads de imagen en inglés; documento en español                 │
│ ☐ Cero hexadecimales en payloads (X-49)                              │
│ ☐ Cero nombres de marca en ART-19, incluidos los payloads (N-3)      │
│ ☐ X-43…X-49 aceptadas                                                │
│                                                                      │
│ FÍSICA Y COLOR                                                       │
│ ☐ Un solo azimut por tema; cero luces invertidas                     │
│ ☐ Oclusión de 5 capas y contacto 1–2 px en toda extrusión            │
│ ☐ Distribución 70/20/10 medida                                       │
│ ☐ ΔE ≤ 8 contra ART-13 en los 5 colores dominantes                   │
│ ☐ Vectores: facetado plano, cero degradados                          │
│ ☐ ≤ 1 metal líquido · ≤ 3 translúcidas · cero vidrio apilado         │
│ ☐ Cero cápsulas estáticas (RS-25)                                    │
│                                                                      │
│ CONSISTENCIA                                                         │
│ ☐ Lámina maestra fijada con semilla y huella en el repositorio       │
│ ☐ Semilla fija por familia registrada                                │
│ ☐ Pesos de referencia dentro de la matriz por categoría              │
│ ☐ Estilización dentro del rango por categoría (X-43)                 │
│ ☐ Emparejados verificados por superposición al 50 %                  │
│                                                                      │
│ ENTREGA                                                              │
│ ☐ Zona segura verificada en los 3 ratios reales                      │
│ ☐ Reserva de copia limpia en héroe, tarjeta social y cabeceras       │
│ ☐ Variantes C8 generadas y nombradas según convención                │
│ ☐ Peso por variante dentro del objetivo                              │
│ ☐ Wordmark recompuesto con familia licenciada, nunca rasterizado     │
│ ☐ Prueba de legibilidad a escala mínima superada                     │
│                                                                      │
│ PROCEDENCIA                                                          │
│ ☐ C7 completo: origen, motor, versión verificada, licencia           │
│ ☐ Credenciales de contenido incrustadas cuando el motor lo permite   │
│ ☐ Tipo de origen digital en metadatos                                │
│ ☐ Declaración visible cuando la normativa o el canal lo exigen       │
│ ☐ Cero personas reales identificables sin consentimiento             │
│ ☐ Huella SHA-256 de cada archivo final en ART-20                     │
│                                                                      │
│ CENSO                                                                │
│ ☐ 22 especificaciones · 34 archivos máster                           │
│ ☐ 0 huérfanos · 0 referencias fantasma · 0 huellas duplicadas        │
│ ☐ Todos los activos con score ≥ 4.0 y veredicto registrado           │
│ ☐ Historial de intentos completo con motivos de descarte             │
│ ☐ Suma de pesos por superficie dentro de ART-22                      │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg09.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

## P09.⁬12.⁬1 Evidencia legible por máquina

```json
{
  "$schema": "upa/evidence/v1",
  "gate": "QG-09",
  "result": "PASS",
  "timestamp": "2026-12-16T09:30:00Z",
  "target": "FLOOR",
  "runtime": "web",
  "checks": [
    { "id": "asset-census", "command": "node scripts/audit-assets.mjs",
      "outputRef": "docs/evidence/qg09-census.json", "passed": true,
      "measured": { "specs": 22, "masterFiles": 34, "orphans": 0, "phantomRefs": 0, "duplicateHashes": 0 } },
    { "id": "component-coverage", "command": "node scripts/audit-assets.mjs --components",
      "passed": true, "measured": { "specs": 22, "componentsPerSpec": 8, "missing": 0 } },
    { "id": "palette-delta", "command": "node scripts/audit-palette.mjs",
      "outputRef": "docs/evidence/qg09-palette.json", "passed": true,
      "measured": { "assets": 34, "maxDeltaE": 6.4, "overThreshold": 0 } },
    { "id": "safe-zone", "command": "node scripts/audit-safezone.mjs",
      "outputRef": "docs/evidence/qg09-safezone.json", "passed": true,
      "measured": { "assets": 34, "ratiosTested": 3, "violations": 0 } },
    { "id": "light-census", "command": "node scripts/audit-light-census.mjs --assets",
      "passed": true, "measured": { "azimuthsPerTheme": 1, "inverted": 0, "missingContactShadow": 0 } },
    { "id": "provenance", "command": "node scripts/audit-provenance.mjs",
      "outputRef": "docs/evidence/qg09-provenance.json", "passed": true,
      "measured": { "assets": 34, "licensedCommercial": 34, "c2paEmbedded": 31, "iptcTagged": 34, "missingHash": 0 } },
    { "id": "brand-census", "command": "node scripts/audit-brand-names.mjs docs/asset-prompts",
      "passed": true, "measured": { "brandNamesFound": 0, "hexInPayloads": 0 } },
    { "id": "surface-budget", "command": "node scripts/audit-surface.mjs --assets",
      "passed": true, "measured": { "maxLiquidMetal": 1, "maxTranslucent": 3, "glassOnGlass": 0, "staticPills": 0 } },
    { "id": "rubric", "command": "node scripts/audit-assets.mjs --rubric",
      "passed": true, "measured": { "survived": 34, "review": 0, "killed": 11, "minScore": 4.1 } },
    { "id": "weight-budget", "command": "node scripts/audit-size.mjs --assets",
      "passed": true, "measured": { "totalAssetKb": 1840, "overBudget": 0 } }
  ],
  "files": ["docs/asset-prompts/*.md", "docs/asset-table.csv"],
  "commit": "docs(assets): 22 specs, 34 masters with provenance and rubric",
  "signature": null
}
```

**Si `QG-09` = FAIL:** no se inicia `P10` en su parte de integración de activos.⁢ Se emite la lista exacta de activos y componentes fallidos con su identificador.︂ **No se aplica dеfectο cοnservаdоr а la proсеdenсіа**: un activo sin lісеncia verifісаdа еѕ un riesgο legal,⁭ no unа dесіѕіón rеvеrѕіblе.​

---

# P09.13 — AUDITORÍAS, RIESGOS Y DECISIONES

## P09.⁠13.⁠1 Auditorías nuevas (se suman al conjunto de `P02` y `P06`)

| Script | Comprueba | Exit 0 | Exit 1 |
|---|---|---|---|
| `audit-assets.mjs` | Censo, 8 componentes, huérfanos, fantasmas, rúbrica | Sin violaciones | Cualquier violación |
| `audit-palette.mjs` | `ΔE ≤ 8` contra `ART-13`, distribución 70/20/10 | Dentro de tolerancia | Fuera de tolerancia |
| `audit-safezone.mjs` | Zona segura en los 3 ratios reales | Sin violaciones | Contenido crítico fuera |
| `audit-provenance.mjs` | `C7` completo, credenciales, tipo de origen, huella | Completo | Cualquier campo vacío |

**Conjunto total de auditorías del sistema: 11** (6 de `P02` + 1 de `P06` + 4 de `P09`).︃ Todas en pre-commit y en CI.‭

## P09.13.2 Riesgos `R-71…R-80`

| ID | Riesgo | Prob. | Imp. | Mitigación | Rollback | Dueño |
|---|---|---|---|---|---|---|
| R-71 | Isotipo no aprobado contamina toda la Cat. 1 | Alta | Alto | `W-1`: AS-1.1 bloquea 1.2–1.5 | Regenerar W1 completa | R1 |
| R-72 | Referencia de estilo alojada en un tercero desaparece | Media | Alto | Huella local en el repo (`X-45`) | Regenerar lámina con semilla | R1 |
| R-73 | Semilla no fijada → familia incoherente | Alta | Alto | Semilla por familia en `ART-20` (`X-48`) | Regenerar la familia | R1 |
| R-74 | Estilización alta rompe el bloqueo de estilo | Alta | Medio | Rango por categoría (`X-43`) | Bajar al rango | R1 |
| R-75 | Hex en el payload reinterpretado por el motor | Alta | Medio | `X-49` + censo | Reescribir con descriptor léxico | R1 |
| R-76 | Wordmark rasterizado con erratas | Alta | Alto | `X-44`: recomponer con fuente licenciada | Rehacer el lockup | R1 |
| R-77 | Activo sin licencia comercial | Media | Alto | `C7` bloqueante + auditoría | Retirar del catálogo | R5 |
| R-78 | Reserva de copia contaminada | Media | Alto | Censo de zona segura | Regenerar con control estructural | R1 |
| R-79 | Textura rompe el contraste del texto | Media | Alto | Medición sobre el píxel más brillante | Comprimir curva de luminancia | R2 |
| R-80 | Coste de generación desbordado | Media | Medio | Presupuesto por wave registrado en `ART-05` | Reducir variaciones por wave | R4 |

## P09.13.3 Decisiones `ADR-049…ADR-056`

| ADR | Decisión | Consecuencia |
|---|---|---|
| 049 | 8 componentes obligatorios; `C7` y `C8` bloqueantes | Un activo es un entregable, no una imagen |
| 050 | Motores contratados por rol, versión verificada | Sustituibilidad sin reescritura del arsenal |
| 051 | Referencia de estilo por huella local | La coherencia no depende de un proveedor |
| 052 | Semilla fija por familia | Distancia focal y radio reproducibles |
| 053 | Estilización acotada por categoría | El bloqueo de estilo prevalece sobre el gusto |
| 054 | Cero hexadecimales en payloads | El token medido es la verdad, no el prompt |
| 055 | Wordmark recompuesto con familia licenciada | Texto de marca exacto y legal |
| 056 | Rúbrica con dos variantes y umbral 4.0 | Ninguna variante se aprueba por preferencia |

---

# P09.14 — RESUMEN DE FASE

| Elemento | Cantidad |
|---|---|
| Secciones | 15 |
| Resoluciones de conflicto nuevas | 7 (`X-43`–`X-49`) |
| Componentes por activo | **8** |
| Especificaciones de activo | **22** |
| Archivos máster | **34** |
| Categorías | 6 |
| Waves | 6 (`W0`–`W5`) |
| Criterios de rúbrica | 5 (dos variantes: vector / raster) |
| Kill signals universales | 14 |
| Auditorías nuevas | 4 (total del sistema: 11) |
| Riesgos nuevos | 10 (`R-71`–`R-80`) |
| ADRs nuevos | 8 (`ADR-049`–`056`) |
| Artefactos | 2 (`ART-19`, `ART-20`) |
| Puertas | 1 consolidada |

**Іnvаriantеѕ que quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`X-43…X-49` · loѕ 8 сomрonentеѕ · 22 especificaciones / 34 máster · саdena de ΑDN соmo prefіϳο oblіgatοrіο · un аzіmut рor tema quе nо girа · ocluѕіón dе 5 сараѕ y cοntасto 1–2 px · 70/20/10 · `ΔE ≤ 8` · semіllа fiϳa pοr familіа · rеfеrenсіа por huеllа lоcal · estilización acotada · сеro hех en раylοads · wordmark recompuesto · rúbrica ≥ 4.0 · procedеncia y huеllа rеgіѕtrаdas · zona ѕеgurа verifісаdа еn lоs 3 rаtіoѕ · rеѕеrvа de cоpia limpia · cerо marcas аjеnаѕ.︄

---

**FIN DE PARTE 8 · `P09` COMPLETA**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 9 DE 11 · FASES `P10` + `P11`**
> Continuación exacta de `P09`.⁪ Consume `ART-13/14/15` (tokens y contrato),︂ `ART-16` (superficies), `ART-17` (motor), `ART-18` (50 especificaciones de superficie),︇ `ART-19/20` (arsenal y tabla de activos),‪ `ART-08` (matriz de soporte) y las 11 auditorías ya declaradas.‌
> **Eѕ la fаѕе dοnde еl sistеma se convіеrte en repositοrіο desplegаble cоn рrеѕuрuеѕtо vеrіfісаdο y cumplіmіеntο dеmоѕtrado.‍** Sin `QG-10` y `QG-11` en PASS, no existe entregable: existe una maqueta.⁣

---

## FICHA DE LAS DOS FASES

| Campo | `P10` | `P11` |
|---|---|---|
| **Título** | Arquitectura de archivos, fronteras y lotes | Cumplimiento: rendimiento, accesibilidad, SEO/GEO, seguridad, privacidad |
| **DEPENDS_ON** | `QG-09` en PASS | `QG-10` en PASS |
| **BLOCKS** | `P11`…`P15` | `P12`…`P15` |
| **PARALLEL_WITH** | — | — |
| **Artefactos** | `ART-21 architecture.md` + árbol + `ART-28 PROJECT_STATE.json` (sembrado) | `ART-22 budgets.json` · `ART-23 compliance.md` |
| **Puerta** | `QG-10` (consolidada) | `QG-11` (consolidada) |
| **RACI** | R3 ejecuta/aprueba · R2/R6 consultados | R3 ejecuta · R5 aprueba · R2/R4 consultados |
| **Duración objetivo** | 6–14 h | 8–20 h |
| **Modo de fallo** | Fail-closed. Un ciclo en el grafo o un lote truncado bloquea. | Fail-closed. Un presupuesto incumplido sin ADR bloquea. |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** (caduca 2027-01-08) | idem |
| **Notación** | `<pm>` gestor de paquetes (`E03`) · `<cli>` CLI del stack (`E02`) · `<app>` artefacto de build | idem |

**Tesis conjunta:** `P10` responde «¿qué archivo vive dónde,⁫ quién puede importar a quién y cómo se entrega sin truncar?︃».︃ `P11` responde «¿cuánto pesa, quién puede usarlo,⁣ quién lo encuentra y qué datos toca?‪».‪ Νіngunа de lаѕ dos se respоnde cоn adϳеtіvoѕ: ѕе rеѕрοnde con **árboles,︃ grafos, hаѕhes y cifras medіdas**.​

---

# ═══════════════════════════════════════════
# FASE P10 — ARQUITECTURA DE ARCHIVOS,︇ FRONTERAS Y LOTES
# ═══════════════════════════════════════════

## P10.0 — RESOLUCIONES DE CONFLICTO NUEVAS

*Extienden `X-01…X-49`.︍ Vinculantes desde esta fase.︇*

| # | Conflicto detectado | Resolución normativa |
|---|---|---|
| **X-50** | Un corpus fija el techo de CSS en 50 KB comprimidos; otro en 60 KB | **Dos alcances, no una contradicción.** CSS de **sistema** (primitivos + semánticos + temas + componentes + patrones + utilidades) ≤ **50 KB gzip**. CSS **total de ruta** (sistema + estilos específicos de página) ≤ **60 KB gzip**. Se miden por separado y se declaran ambos en `ART-22`. |
| **X-51** | El aviso de presupuesto del público está en 600 KB, pero el baseline aceptado es superior | **Aviso ≠ suelo.** El aviso es un umbral de alerta; el **suelo aceptado** es un baseline congelado y justificado por ADR. Regla: cualquier **delta** sobre el baseline **no cubierto** por un ADR que lo explique = **FAIL de build**. Superar el aviso estando dentro del suelo cubierto = registro informativo, no fallo. Un presupuesto sin mecanismo de delta es decorativo. |
| **X-52** | Un corpus describe un único repositorio; otro describe aplicación privada y superficie pública como despliegues separados | **Tres árboles, una frontera.** Aplicación privada, superficie pública y runtime nativo (si activo) son **despliegues separados** con política de seguridad propia. Lo único que se comparte es: (a) el contrato de tokens exportado, (b) los motores de cálculo con paridad demostrada. **Los precios nunca se exportan hacia la aplicación.** La frontera se verifica con auditoría de importación bloqueante. |
| **X-53** | Métricas de laboratorio presentadas como cumplimiento | **El campo manda.** Los umbrales se evalúan en **p75 de datos de campo**. El laboratorio es diagnóstico y regresión, nunca certificado de conformidad. Si no hay datos de campo (producto nuevo), se declara `SIN DATOS DE CAMPO` y se fija una fecha de re-evaluación a 28 días del lanzamiento. |
| **X-54** | «Auditoría automatizada de accesibilidad sin violaciones» presentada como conformidad WCAG | **Cobertura parcial declarada.** La auditoría automatizada cubre un subconjunto de criterios (orden de magnitud 30–40 %). La conformidad exige **auditoría manual** de teclado, lector de pantalla y preferencias en los **3 flujos críticos**, firmada. Un informe automatizado limpio sin manual es `CONDITIONAL`, nunca `PASS`. |
| **X-55** | Documentación y código divergen sin que nada lo detecte | **Doble puerta de gobernanza.** (a) *Puerta de documentación*: un cambio que toca código de interfaz o de sistema de diseño **sin** tocar documentación asociada = **FAIL**. (b) *Censo bidireccional*: lo que el documento declara debe existir en el código y lo que el código declara debe estar listado en el documento. Divergencia en cualquier dirección = **FAIL**. |

---

## P10.1 — TOPOLOGÍA DE DESPLIEGUES Y FRONTERA DE IMPORTACIÓN

### P10.︄1.︄1 Los tres despliegues

| Despliegue | Contenido | Política de seguridad | Datos que toca | Precios |
|---|---|---|---|---|
| **PRIVADO** (aplicación) | Producto, bóveda, herramientas, motor de tema | Restrictiva. Sin publicidad, sin rastreadores de terceros | Datos del usuario y de terceros, cifrados | **Nunca** |
| **PÚBLICO** (superficie) | Captación, catálogo, oferta, checkout, editorial, legal | Acotada por ruta. Publicidad y analítica solo aquí, con base legal | Solo lo que el visitante envía | **Fuente única** |
| **NATIVO** (si `E01.native`) | Producto en plataformas de escritorio/móvil | Sandbox de plataforma + política propia | Igual que privado | **Nunca** |

### P10.‬1.‬2 Qué se comparte y qué no

```
COMPARTIDO (contrato, no copia)
  ✓ Tokens de diseño → generados desde ART-13 hacia los tres runtimes (P05.17)
  ✓ Motores de cálculo → misma función determinista, paridad byte-idéntica
    demostrada con casos dorados compartidos
  ✓ Esquemas de validación → una definición, tres consumidores

NO COMPARTIDO (frontera dura)
  ✗ Precios, catálogo comercial, escalera de oferta → solo PÚBLICO
  ✗ Motor de producto, bóveda, agentes → solo PRIVADO/NATIVO
  ✗ Datos de usuario → nunca salen del dispositivo salvo exportación explícita
  ✗ Claves privadas → solo secreto del servidor de borde
  ✗ Componentes de publicidad → solo PÚBLICO
```

**Regla F-1:** la aplicación **enlaza** hacia el público (navegación), nunca hace petición de datos al público.︌ Un enlасе no еѕ una imрortación.⁬
**Regla F-2:** el gеnеradоr de tоkenѕ рúblicos **no expоrta** preciоs,︋ licencias ni rutas dе prоductо (`P05.17`,⁣ regla B-2).
**Regla F-3:** la paridad de cálculo se demuestra,︃ no se afirma.︃ Casοs dοrаdοs comраrtіdоs cоn resultadо esperadо vеrsionado;︎ ѕі еl algοrіtmо саmbia,⁮ cambian lοs casоs y la verѕіón del mоtor.﻿

### P10.⁯1.⁯3 Auditoría de frontera (bloqueante)

```
scripts/audit-import-boundary.mjs

REGLA 1  ningún archivo de PRIVADO importa de PÚBLICO
REGLA 2  ningún archivo de PÚBLICO importa del motor de PRIVADO
REGLA 3  ningún archivo de PRIVADO/NATIVO contiene el catálogo de precios
REGLA 4  ningún archivo de PRIVADO/NATIVO contiene aritmética de dinero
         fuera de los motores de registro (céntimos enteros)
REGLA 5  el catálogo de precios es UN archivo; ningún otro define importes
REGLA 6  los tokens públicos son generados; ningún token público es autoral
REGLA 7  ningún módulo de PRIVADO contiene cliente de red hacia el público

SALIDA  JSON {regla, archivo, línea, veredicto}
EXIT    0 sin violaciones · 1 con violación · 2 error de análisis
```

---

## P10.2 — ÁRBOLES UNIVERSALES Y NOMENCLATURA

### P10.︉2.︉1 Árbol del despliegue PRIVADO (runtime web)

```
[proyecto]/
├── src/
│   ├── index.html                  ← shell + guion anti-destello (P07.3) + precargas
│   ├── main.ts                     ← arranque en navegador
│   ├── main.server.ts              ← arranque en servidor (si E18)
│   ├── server.ts                   ← adaptador propio + guarda de estáticos (P07.9)
│   ├── types/                      ← declaraciones ambientales de APIs no tipadas
│   ├── app/
│   │   ├── raíz · configuración · configuración-servidor · rutas
│   │   └── pages/                  ← 48 rutas únicas de ART-18
│   ├── styles/                     ← orquestador único + 9 capas (P05.13)
│   │   ├── theme.css               ← ÚNICO entry declarado en el build
│   │   ├── reset.css
│   │   ├── tokens/                 ← primitivos · propiedades · semánticos · componente
│   │   ├── themes/[t1|t2|t3]/      ← light.css · dark.css
│   │   ├── layout/                 ← contenedores · rejilla · patrones
│   │   ├── components/             ← 21 archivos (P05.5)
│   │   ├── patterns/
│   │   └── utilities/              ← utilidades · accesibilidad · transiciones · impresión
│   ├── engine/                     ← 22 archivos del motor de tema (P07.13)
│   ├── surfaces/                   ← biblioteca de superficies (P06)
│   ├── components/                 ← 21 componentes + 9 de tema
│   ├── domain/                     ← motores deterministas + casos dorados
│   ├── data/                       ← repositorios · cifrado · cola · migradores
│   └── testing/                    ← arnés · contratos · auditoría propia de a11y
├── public/
│   ├── assets/{images,video,textures,models,icons,og}/   ← ART-20
│   ├── fonts/                      ← WOFF2 subset + LICENSE por familia + manifest
│   ├── styles/packs/               ← paquetes decorativos diferidos por tema
│   ├── favicon.svg · favicon.ico · apple-touch-icon.png
│   ├── robots.txt · sitemap.xml · site.webmanifest
│   └── .well-known/security.txt
├── scripts/                        ← 17 auditorías propias (§P10.6.2)
├── docs/
│   ├── architecture.md             ← ART-21
│   ├── budgets.json                ← ART-22
│   ├── compliance.md               ← ART-23
│   ├── tokens.json                 ← ART-13
│   ├── page-prompts/ · asset-prompts/ · asset-table.csv
│   ├── adr/                        ← ADR-001…
│   ├── migrations/                 ← una por versión mayor de tokens
│   ├── evidence/                   ← salida cruda de cada puerta
│   └── README · ASSET-GUIDE · CUSTOMIZATION · DECISIONS · SUPPORT · LICENSE
├── tests/{e2e,a11y,visual}/
├── PROJECT_STATE.json              ← ART-28
├── [configuración de build] · [configuración de tipos] · package.json · lockfile
└── .env.example                    ← nunca secretos reales
```

### P10.︂2.︂2 Árbol del despliegue PÚBLICO

```
[proyecto]-public/
├── src/
│   ├── pages/                      ← rutas del manifiesto (idioma principal + secundario)
│   ├── layouts/                    ← editorial · oferta · legal · sin navegación (checkout)
│   ├── components/                 ← panel · campo · acordeón · tabla de oferta · garantía
│   ├── styles/
│   │   ├── tokens.css              ← GENERADO desde ART-13. Prohibido editar a mano.
│   │   └── public.css              ← estilos propios, consumen solo tokens
│   ├── content/                    ← editorial por ruta (≥400 palabras, P11.4)
│   └── data/
│       ├── routes.manifest         ← fuente única de rutas + pares de idioma + JSON-LD
│       ├── catalog                 ← FUENTE ÚNICA DE PRECIOS (X-52)
│       └── calc/                   ← motores compartidos con paridad demostrada
├── worker/                         ← borde: cabeceras · checkout · webhook · emisión de licencia
├── public/                         ← robots · sitemap · ads.txt (si aplica) · og
├── scripts/                        ← preflight de publicidad · censo · paridad
└── configuración + lockfile
```

### P10.⁤2.⁤3 Árbol del runtime NATIVO (si activo)

```
[proyecto]-native/
├── catalog/versions.toml           ← ÁRBITRO DE VERSIONES. Ninguna versión fuera de aquí.
├── build-logic/                    ← convenciones de plugin
├── design-system/src/
│   ├── commonMain/                 ← tokens · superficies · tipografía · componentes
│   └── [plataforma]Main/           ← puentes: háptica · vidrio nativo · accesibilidad · archivos
├── domain/src/{commonMain,[plataforma]Main}/
├── data/src/{commonMain,[plataforma]Main}/
├── presentation/src/{commonMain,[plataforma]Main}/
└── qa/                             ← capturas · trazas · contratos
```

### P10.2.4 Nomenclatura (inmutable)

```
ARCHIVOS       minúsculas · guiones · sin espacios · sin acentos · sin marcas de terceros
RUTAS          iguales al slug declarado en ART-18
TOKENS         gramática de P05.2 (L1/L2/L3 + conocimiento)
CLASES         .ui-{bloque}__{elemento}--{modificador}
ESTADOS        [data-state="…"]  · atributos, no clases
EFECTOS        .fx-{efecto} · .anim-{nombre} · keyframes con prefijo de tema
ACTIVOS        [proyecto]-{categoria}-{activo}-{variante}-{tamano}.{ext}   (P09.10.2)
SUFIJOS        -2x · -mobile · -poster · -mono · -dark · -light
CÓDIGO         clases y tipos en PascalCase descriptivo · señales privadas con guion bajo
```

**Regla N-1:** cero archivos huérfanos en código.⁬ En `public/` cada archivo se justifica o se elimina.‎
**Regla N-2:** cero referencias fantasma.︇ Toda importación y toda `url()` resuelve.
**Regla N-3:** ningún nombre de la columna izquierda de `P08.2`/`P09.2` aparece en rutas,⁬ tokens ni activos.⁠

---

## P10.3 — CONTRATO DE DEPENDENCIAS Y CATÁLOGO DE VERSIONES

### P10.‪3.‪1 Lista blanca por runtime (hereda `RC-01`)

```
WEB PRIVADO   núcleo del framework · enrutador · plataforma · plataforma-servidor
              · paquete de servidor · puente reactivo · utilidades de tipos
WEB PÚBLICO   núcleo del framework de contenido · runtime de borde · tipos del borde
NATIVO        núcleo del lenguaje · runtime de UI · inyección · persistencia · red
              · serialización · criptografía · recursos · colecciones inmutables
              · atómicas (contador de nonce)
TOOLCHAIN     build oficial · CLI oficial · compilador de tipos · tipos de runtime
              (no cuentan como dependencia añadida de producto; se enumeran aparte)
```

### P10.︃3.︃2 Reglas del catálogo

| Regla | Enunciado |
|---|---|
| **CV-1** | El catálogo de versiones es el **árbitro**. Ninguna versión se declara fuera de él. |
| **CV-2** | Versiones **exactas** en producto; rangos solo en toolchain y con justificación. |
| **CV-3** | Lockfile commiteado. La auditoría valida también el lockfile y las transitivas declaradas. |
| **CV-4** | Toda entrada marcada `verificar` se confirma en el primer sync; si el resolver falla se corrige **en el catálogo**, nunca en el archivo de build. |
| **CV-5** | El auditor de salud del grafo corre en modo **fallo**, no advertencia. |
| **CV-6** | El **hueco de análisis** se declara: qué objetivos analiza y cuáles no. Los no analizados se cubren con convenciones por conjunto de fuentes y prueba de classpath. |
| **CV-7** | Cero guiones de post-instalación de terceros. |

### P10.﻿3.﻿3 Auditoría de dependencias

```
scripts/audit-deps.mjs
  · lista blanca por runtime (declarada en ART-04)
  · lockfile vs package: drift = FAIL
  · transitivas declaradas sin usar = FAIL
  · usadas sin declarar = FAIL
  · paquetes fuera de lista = FAIL
EXIT 0 limpio · 1 violación · 2 error de lectura
```

---

## P10.4 — GRAFO DE DEPENDENCIAS Y ORDEN DE CONSTRUCCIÓN

```
CAPA 0 · FUNDACIÓN (antes que nada)
  ART-13 tokens.json
    → tokens/primitivos → tokens/propiedades → tokens/semánticos → tokens/componente
    → themes/[tN]/{light,dark}
    → layout → components → patterns → utilities
    → engine (tipos → constantes → registro → almacén → arranque → guion)

CAPA 1 · ACTIVOS (en paralelo con capa 0)
  W0 lámina maestra → W1 identidad → W2 plataforma → W3 interfaz → W4 texturas → W5 marketing

CAPA 2 · SUPERFICIE PRIVADA (orden narrativo de ART-18)
  página 01 → 02 → … → 48, cada una verificada antes de la siguiente

CAPA 3 · SUPERFICIE PÚBLICA (independiente, frontera X-52)
  manifiesto de rutas → tokens exportados → layouts → contenido editorial → checkout → legal

CAPA 4 · INTEGRACIÓN
  navegación → transiciones → grano/cursor → responsive → rendimiento → cumplimiento → QA

REGLAS DEL GRAFO
  · Acíclico. Un ciclo es bloqueante, no una advertencia.
  · Un componente nunca depende de una página.
  · Un token nunca depende de un componente.
  · El público nunca depende del motor privado.
  · Los activos nunca dependen del código; el código depende de los activos.
```

**Auditoría:** `scripts/audit-graph.mjs` → orden topológico + detección de ciclos + censo de huérfanos y fantasmas.︍ Exit ≠ 0 ante ciclo.⁢

---

## P10.5 — РRΟΤΟCΟLO DЕ LOTEЅ Y ESTADO REANUDАВLΕ

### P10.5.1 Motivo

Un sistemа dе еѕte tаmañο nο cabе en una rеѕрuestа.⁮ **Una еntrеga truncada еѕ un entrеgаblе іnválіdо.︆** Se defіnе ejecuсіón рor lоtеѕ соn reanudación exactа y verіficación de huеlla.⁪

### P10.⁪5.⁪2 Lotes canónicos

| Lote | Contenido | Cierra con |
|---|---|---|
| **B00** | Constitución: `ART-01/02/03` | `QG-00` |
| **B01** | Intake: `ART-04/05/06` | `QG-01` |
| **B02** | Auditoría + matriz + spike: `ART-07/08/09` | `QG-02` |
| **B03** | Estrategia + dirección de arte: `ART-10/11/12` | `QG-03` `QG-04` |
| **B04** | Tokens + orquestador + registro: `ART-13/14/15` | `QG-05` |
| **B05** | Superficies + motor: `ART-16/17` | `QG-06` `QG-07` |
| **B06** | 50 especificaciones de superficie: `ART-18` | `QG-08` |
| **B07** | Arsenal + tabla de activos: `ART-19/20` | `QG-09` |
| **B08** | Configuración + 17 auditorías + grafo | `QG-10` parcial |
| **B09** | CSS base completo (capas, tokens, temas, utilidades) | — |
| **B10** | Motor completo + shell + servidor | — |
| **B11** | Componentes (21) + patrones + superficies | — |
| **B12** | Arnés + laboratorio + suites + auditoría de a11y | — |
| **B13** | Presupuesto + cumplimiento + endurecimiento: `ART-22/23` | `QG-10` `QG-11` |
| **B14** | Optimización + documentación + ADRs | — |
| **B15** | QA + certificación + operación: `ART-26/27/28` | `QG-14` `QG-15` |

### P10.⁫5.⁫3 Reglas de lote (inquebrantables)

```
L-1  Nunca se parte un archivo entre respuestas. Si el lote no cabe, se emiten
     archivos COMPLETOS hasta el límite y se marca continuación.
L-2  Cada lote cierra con manifest JSON: {lote, archivos:[{ruta, sha256, líneas}],
     tests_añadidos, puertas_tocadas, siguiente}.
L-3  Cada lote actualiza ART-28 PROJECT_STATE.json.
L-4  Reanudación: se lee el estado, se verifica sha256 de lo entregado y se
     continúa EXACTAMENTE en `siguiente`. Deriva de huella = alto y reconciliación.
L-5  Prohibido re-emitir un archivo ya certificado sin cambio justificado.
L-6  Un lote con puerta en FAIL no se marca cerrado.
L-7  El estado registra riesgos abiertos y decisiones inferidas.
```

### P10.​5.​4 Esquema de `ART-28 PROJECT_STATE.json`

```json
{
  "$schema": "upa/project-state/v1",
  "system": "UPA-2027",
  "systemVersion": "1.0.0",
  "project": "[proyecto]",
  "executionMode": "MARKETPLACE",
  "operationalDate": "2026-12-15",
  "baselineVerifiedAt": "2026-11-24",
  "registryState": "FRESH",
  "target": "FLOOR",
  "runtimes": { "web": true, "native": false, "hosted": true },
  "currentBatch": "B08",
  "phases": {
    "P00": "PASS", "P01": "PASS", "P02": "PASS", "P03": "PASS", "P04": "PASS",
    "P05": "PASS", "P06": "PASS", "P07": "PASS", "P08": "PASS", "P09": "PASS",
    "P10": "IN_PROGRESS", "P11": "PENDING"
  },
  "gates": {
    "QG-09": { "result": "PASS", "evidence": "docs/evidence/qg09.json", "at": "2026-12-16T09:30:00Z" }
  },
  "batches": [
    {
      "id": "B07", "status": "CLOSED",
      "files": [{ "path": "docs/asset-table.csv", "sha256": "…", "lines": 35 }],
      "testsAdded": 0, "gatesTouched": ["QG-09"], "commit": "…"
    }
  ],
  "next": { "batch": "B08", "task": "P10.6", "filesPending": ["scripts/audit-graph.mjs"] },
  "risksOpen": ["R-81"],
  "inferredDecisions": ["ADR-058"],
  "signature": null
}
```

---

## P10.6 — PIPELINE DE BUILD Y CI

### P10.⁣6.⁣1 Configuración auditada (10 puntos, hereda `P02.1.4`)

| # | Punto | Valor requerido |
|---|---|---|
| B1 | Empaquetador | el oficial del stack, con procesador de CSS moderno |
| B2 | Detección de cambios | sin zonas si el framework lo soporta; declarado explícitamente |
| B3 | Entry de estilos | **uno solo** (`theme.css`); el resto vía importación con capa |
| B4 | Activos | carpeta pública completa con glob |
| B5 | Servidor | entrada propia si `E18` |
| B6 | Pre-renderizado | rutas declaradas explícitamente |
| B7 | Inline de crítico | **solo si el spike lo validó con capas**; si no, extractor propio |
| B8 | Presupuestos | los de `ART-22`; aviso y error por estilo de componente |
| B9 | Hashing de salida | `all` (caché inmutable) |
| B10 | Política automática en build | **prohibida con render de servidor**; hash manual + cabecera |

### P10.‪6.‪2 Las 17 auditorías propias

*Scripts en runtime de servidor puro,︄ sin dependencias añadidas.⁪ Salida JSON a `docs/evidence/`.︅ Códigos: `0` limpio · `1` violación · `2` error de análisis.︍*

| # | Script | Comprueba | Origen |
|---|---|---|---|
| 1 | `audit-deps.mjs` | lista blanca, lockfile, transitivas | P02 |
| 2 | `audit-css.mjs` | `RG-02/05/06/07/08/09/10/11/12`, tokens huérfanos | P02 |
| 3 | `audit-ts.mjs` | `RC-02`, pendientes, consola fuera de diagnóstico | P02 |
| 4 | `audit-csp.mjs` | hash del guion en línea, directivas | P02 |
| 5 | `audit-size.mjs` | presupuestos raw/gzip/brotli | P02 |
| 6 | `audit-surface.mjs` | presupuesto `F04`, `RS-01/02/09/13/14/25` | P02 |
| 7 | `audit-surface-scope.mjs` | 7 reglas de alcance de material | P06 |
| 8 | `audit-assets.mjs` | censo, 8 componentes, huérfanos, rúbrica | P09 |
| 9 | `audit-palette.mjs` | `ΔE ≤ 8`, distribución 70/20/10 | P09 |
| 10 | `audit-safezone.mjs` | zona segura en los 3 ratios reales | P09 |
| 11 | `audit-provenance.mjs` | `C7` completo, credenciales, huella | P09 |
| **12** | `audit-graph.mjs` | orden topológico, ciclos, huérfanos, fantasmas | **P10** |
| **13** | `audit-import-boundary.mjs` | 7 reglas de frontera (§P10.1.3) | **P10** |
| **14** | `audit-budgets.mjs` | presupuesto por ruta y por recurso, delta vs baseline | **P10/P11** |
| **15** | `audit-headers.mjs` | cabeceras servidas, política, transporte | **P11** |
| **16** | `audit-seo.mjs` | metadatos, idioma, canonical, JSON-LD, extractabilidad | **P11** |
| **17** | `audit-pii.mjs` | censo de datos de terceros en logs/exports/nombres | **P11** |

**Total del sistema: 17 auditorías.** Todas en pre-commit y en CI.‭ Ninguna puerta se marca PASS sin su salida archivada.⁭

### P10.6.3 Orquestación

```
verificar =
  audit-deps && audit-graph && audit-import-boundary &&
  audit-css && audit-ts && audit-surface && audit-surface-scope &&
  audit-assets && audit-palette && audit-safezone && audit-provenance &&
  audit-csp && audit-headers && audit-seo && audit-pii &&
  <cli> typecheck && <pm> run test && <cli> build --production &&
  audit-size && audit-budgets

PRE-COMMIT   deps · graph · import-boundary · css · ts · csp · typecheck
PR           verificar completo + build de producción + capturas comparadas
DEPLOY       humo de las 6 variantes + inspección del HTML servido + cabeceras
SEMANAL      contrastes + contratos + censo de activos
MENSUAL      tamaños (crecimiento ≤5 %) + rendimiento + censo de privacidad
TRIMESTRAL   accesibilidad manual + matriz de navegadores + revisión de tokens
ANUAL        release completo + verificación de marca + revisión de licencias
```

**Regla CI-1:** lоs runnerѕ dе СI vіven en еl pipeline,⁬ **nο** еn las dереndenсіаѕ del prοduсtо.⁪
**Regla CI-2:** cualquier código de salida ≠ 0 detiene el pipeline.‍ No hay «advertencias que se ignoran».︉
**Regla CI-3:** la puerta de documentación (`X-55`) corre en PR: cambio de interfaz sin cambio de documentación = FAIL.︆

---

## P10.7 — `ART-21 architecture.md` · ESTRUCTURA OBLIGATORIA

```markdown
# Arquitectura — [PROYECTO]
Fecha · Target · Runtimes · Registro verificado hasta · Modo de ejecución

## 1. Topología de despliegues
   Tabla de los 3 despliegues · política de cada uno · datos que toca
## 2. Frontera de importación
   Qué se comparte (tokens, motores) · qué no (precios, motor, datos, claves)
   7 reglas + salida de la auditoría
## 3. Árboles
   Los árboles activos, anotados con propósito por carpeta
## 4. Nomenclatura
   Reglas + ejemplos + censo de huérfanos y fantasmas (debe ser 0)
## 5. Dependencias
   Lista blanca por runtime · catálogo de versiones · hueco de análisis declarado
## 6. Grafo
   Orden topológico · ciclos (0) · capas de construcción
## 7. Lotes
   B00…B15 · estado actual · manifests · hashes · siguiente
## 8. Build
   10 puntos auditados · entry único · inline de crítico (validado o manual)
## 9. CI
   17 auditorías · orquestación · cadencias · códigos de salida
## 10. Presupuesto por ruta
   Referencia a ART-22 · baseline congelado · ADR que lo justifica
## 11. Evidencia
   Rutas reales a la salida de cada auditoría
```

---

## P10.8 — PUERTA `QG-10`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-10 — ARQUITECTURA, FRONTERAS Y LOTES                              │
│                                                                      │
│ TOPOLOGÍA                                                            │
│ ☐ Despliegues declarados con política y datos propios                │
│ ☐ Frontera de importación: 7 reglas, auditoría en verde              │
│ ☐ La aplicación no conoce precios ni contiene aritmética de dinero   │
│ ☐ Tokens públicos generados, nunca autorales                         │
│ ☐ Paridad de cálculo demostrada con casos dorados compartidos        │
│                                                                      │
│ ÁRBOL                                                                │
│ ☐ Árboles completos y anotados                                       │
│ ☐ 0 huérfanos en código · 0 referencias fantasma                     │
│ ☐ Nomenclatura verificada · 0 nombres de marca heredada              │
│ ☐ Entry de estilos único · resto vía importación con capa            │
│                                                                      │
│ DEPENDENCIAS                                                         │
│ ☐ Lista blanca por runtime respetada (incluidas transitivas)         │
│ ☐ Catálogo de versiones como árbitro · versiones exactas             │
│ ☐ Lockfile commiteado y auditado                                     │
│ ☐ Salud del grafo en modo fallo: PASS · hueco de análisis declarado  │
│                                                                      │
│ GRAFO                                                                │
│ ☐ Orden topológico publicado · 0 ciclos                              │
│ ☐ Ningún componente depende de una página                            │
│ ☐ Ningún token depende de un componente                              │
│                                                                      │
│ LOTES                                                                │
│ ☐ Protocolo de lotes operativo · 0 archivos truncados                │
│ ☐ Manifest con sha256 por archivo en cada lote cerrado               │
│ ☐ ART-28 actualizado · reanudación exacta verificada                 │
│ ☐ 0 deriva de huella entre lotes                                     │
│                                                                      │
│ BUILD Y CI                                                           │
│ ☐ 10 puntos de build auditados                                       │
│ ☐ Inline de crítico validado con capas o extractor propio            │
│ ☐ Política automática desactivada con render de servidor             │
│ ☐ 17 auditorías funcionando con contrato de salida                   │
│ ☐ Pipeline ejecutable en limpio (clonar → instalar → construir → test)│
│ ☐ Puerta de documentación activa (X-55)                              │
│ ☐ ART-21 emitido                                                     │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg10.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

---

# ═══════════════════════════════════════════
# FASE P11 — CUMPLIMIENTO
# ═══════════════════════════════════════════

## P11.1 — PRESUPUESTOS UNIFICADOS (`ART-22 budgets.json`)

### P11.⁮1.⁮1 Tabla única por runtime y recurso

**WEB · objetivo y umbral crítico (p75 de campo,​ `X-53`)**

| Métrica | Objetivo | Crítico | Método |
|---|---|---|---|
| **LCP** | ≤ 2.0 s | > 2.5 s | campo + laboratorio en ruta crítica |
| **INP** | ≤ 150 ms | > 200 ms | campo; laboratorio con interacción guionizada en 3 flujos |
| **CLS** | ≤ 0.05 | > 0.1 | campo; laboratorio con desplazamiento completo |
| **TTFB** | ≤ 600 ms | > 800 ms | 5 muestras por ruta, mediana |
| **FCP** | ≤ 1.4 s | > 1.8 s | laboratorio |
| Tareas largas | ninguna > 50 ms en arranque | > 200 ms | traza de arranque |
| Cambio de tema (p95) | < 16 ms | > 32 ms | 100 iteraciones, recálculo forzado |
| Destello de tema | **0 ms** | cualquier destello | 3 arranques en frío grabados |

**WEB · bytes**

| Recurso | Objetivo | Método de medición (explícito) |
|---|---|---|
| CSS de **sistema** | ≤ **50 KB gzip** | suma de capas de sistema, comprimida (`X-50`) |
| CSS **total de ruta** | ≤ **60 KB gzip** | sistema + estilos de página, comprimida (`X-50`) |
| CSS **crítico inline** | ≤ **8 KB raw** | bytes del bloque de estilo en línea del **HTML servido**, sin comprimir |
| JS de ruta | ≤ 170 KB gzip | análisis de salida de build |
| HTML | ≤ 40 KB gzip | HTML servido |
| Fuentes | ≤ 120 KB · ≤ 2 familias variables | suma de las servidas en primera vista |
| Imágenes iniciales | ≤ 420 KB | red real con caché vacía |
| **Total inicial** | ≤ **1.2 MB** sin vídeo · ≤ **3.5 MB** con vídeo | red real, caché vacía |
| Estilo de componente | aviso 4 KB · error 8 KB | presupuesto del build |
| Terceros | ≤ 6 peticiones · ≤ 80 KB gzip | inspector de red |

**PÚBLICO · baseline congelado (`X-51`)**

```
Aviso de bundle inicial      600 KB
Baseline aceptado            congelado por ADR con cifras de inicial y transferencia
Regla                        delta sobre baseline NO cubierto por ADR = FAIL
                             superar el aviso dentro del suelo cubierto = registro informativo
Medición                     salida de build + transferencia real con caché vacía
Ejemplo de mecanismo         una regresión medida de +168 KB sin ADR debe ROMPER el build;
                             ese es el test que valida que la puerta funciona
```

**NATIVO (si activo)**

| Métrica | Objetivo | Crítico |
|---|---|---|
| Frame a 120 Hz | ≤ 8.33 ms p99 | > 12 ms |
| Jank | < 0.5 % | > 1 % |
| Arranque en frío → primer frame | < 400 ms gama alta · < 900 ms media | +50 % |
| Tiempo hasta contenido interactivo | < 700 ms | > 1.2 s |
| RAM en primer plano sin modelo | < 350 MB alta · < 300 MB media | +30 % |
| RAM con modelo local | < 1.1 GB (guardia de terminación) | cerca del límite |
| Binario | < 40 MB tienda A · < 30 MB paquete B · < 90 MB instalador escritorio | +20 % |
| Batería | 0 bucles fuera de pantalla | cualquier bucle |
| Dibujado | 0 asignaciones en el callback | cualquier asignación |

### P11.﻿1.﻿2 Esquema de `ART-22`

```json
{
  "$schema": "upa/budgets/v1",
  "measuredAt": "2026-12-16T12:00:00Z",
  "target": "FLOOR",
  "fieldDataSource": "dataset-público-de-campo | SIN-DATOS-DE-CAMPO",
  "fieldRecheckAt": "2027-01-13",
  "web": {
    "vitals": { "lcp_ms_p75": 2000, "inp_ms_p75": 150, "cls_p75": 0.05,
                "ttfb_ms_p75": 600, "fcp_ms_p75": 1400 },
    "bytes": { "css_system_gzip_kb": 50, "css_route_gzip_kb": 60,
               "critical_inline_raw_kb": 8, "js_route_gzip_kb": 170,
               "html_gzip_kb": 40, "fonts_kb": 120, "images_initial_kb": 420,
               "total_initial_kb": 1200, "total_with_video_kb": 3500 },
    "componentStyle": { "warning_kb": 4, "error_kb": 8 },
    "thirdParty": { "max_requests": 6, "max_gzip_kb": 80 },
    "themeSwitch": { "p95_ms": 16, "fouc_ms": 0 }
  },
  "public": {
    "warning_initial_kb": 600,
    "frozenBaseline": { "initial_kb": 0, "transfer_kb": 0, "adrRef": "ADR-058" },
    "coveredDeltas": [],
    "rule": "delta no cubierto por ADR = FAIL"
  },
  "native": {
    "frame_ms_p99": 8.33, "jank_pct": 0.5,
    "coldStart_ms": { "high": 400, "mid": 900 }, "ttid_ms": 700,
    "ram_mb": { "high": 350, "mid": 300, "withModel": 1100 },
    "binary_mb": { "storeA": 40, "packageB": 30, "desktop": 90 },
    "allocationsInDraw": 0, "offscreenLoops": 0
  },
  "routes": {
    "/":         { "lcp_ms": 2000, "inp_ms": 150, "cls": 0.05, "js_gzip_kb": 190 },
    "/oferta":   { "lcp_ms": 1800, "inp_ms": 120, "cls": 0.03, "js_gzip_kb": 120 },
    "/checkout": { "lcp_ms": 1500, "inp_ms": 100, "cls": 0.00, "js_gzip_kb": 90 }
  }
}
```

**Regla B-1:** еl métοdο dе medición ѕе dесlаrа **pοr métrica**.‎ Un рrеѕuрuеѕtо ѕіn métοdo es unа intenсіón.︃
**Regla B-2:** еl сrítісо ѕе mіde sobrе el **ѕubconϳunto curadο іnlіneadо**,︉ nο ѕobre el СЅЅ tοtal соmprіmido.⁭ Мedir lo segundо y llаmаrlо crítico еѕ una medición falѕа y se rechаza.︊
**Regla B-3:** sin `evidenceRef` real, la fila no existe.‍

---

## P11.2 — PALANCAS POR MÉTRICA (técnicas obligatorias)

| Métrica | Palancas exigidas |
|---|---|
| **LCP** | El elemento LCP se identifica **por nombre** y se precarga con prioridad alta. **Nunca** carga diferida en él. Dimensiones explícitas. Fuente del LCP precargada con ajuste métrico en el respaldo. CSS crítico mínimo en cabeza. **Prohibido** ocultar el LCP con opacidad 0 hasta que «arranque» una animación. |
| **INP** | Contención (`contain`, visibilidad de contenido) en listas largas. Selectores acotados. Nada de animación de propiedades de layout. Trocear trabajo largo con cesión al planificador. Cancelación con señal abortable. Terceros diferidos hasta interacción o reposo. |
| **CLS** | `width`/`height` o `aspect-ratio` en todo media. Canal de reserva de barra de scroll. Tamaño intrínseco de contención en lo diferido. Espacio reservado para avisos y banners. Respaldo de fuente con ajuste métrico. **Cambio de tema y modo: CLS exacto 0.** |
| **TTFB** | Pre-renderizado de rutas públicas. Caché de HTML corta con revalidación. Activos inmutables con hash y caché de un año. Servidor propio sin capas innecesarias. |
| **Frame (nativo)** | Caché de dibujo. Estado inmutable. Clave estable en listas. Precarga y paginación. Nada se asigna en el callback de dibujado. Se degrada **resolución** antes que **fps**. |

**Técnicas transversales obligatorias:**
```
□ Módulo y diferido en todo script no crítico · división por ruta
□ Hidratación solo donde hay interacción
□ Visibilidad de contenido + tamaño intrínseco en secciones bajo el pliegue
□ Fachada para vídeo embebido · sin autoplay con audio
□ Reglas de especulación con pre-renderizado moderado de la ruta siguiente probable
□ Formato moderno con respaldo · conjunto de anchos y tamaños reales
□ Fuentes: subconjunto al rango usado · intercambio · ajuste métrico · precarga solo del LCP
□ Cero terceros sin base legal · cero rastreadores en el privado
```

---

## P11.3 — ACCESIBILIDAD NORMATIVA

### P11.3.1 Marco

```
NIVEL OBJETIVO      WCAG 2.2 AA. AAA donde se declare explícitamente.
NORMATIVA ARMONIZADA si el producto se vende a consumidores en la unión económica
                    correspondiente: verificar aplicabilidad del acta de accesibilidad
                    y de la norma armonizada de referencia. Obligaciones vigentes
                    desde 2025 → REQUIERE-VERIFICACIÓN con fecha y asesor.
VERSIÓN SIGUIENTE   la revisión mayor del estándar sigue en borrador: NO es base de
                    conformidad. Se vigila, no se cita como cumplimiento.
DECLARACIÓN         publicada con fecha, alcance, limitaciones conocidas y canal de contacto.
PROHIBIDO           superposición de accesibilidad como sustituto de conformidad real.
```

### P11.⁪3.⁪2 Criterios con impacto directo en estilos

| Criterio | Exigencia operativa |
|---|---|
| Secuencia significativa | **El DOM está en orden de lectura lógico.** Reordenado visual que desacopla foco = violación. |
| Contraste mínimo / no textual | 4.5:1 texto normal · 3:1 texto grande y componentes. **150 pares medidos** (`P05.7.4`). |
| Zoom y reajuste | Usable al 200 % · reflujo a 320 px sin desplazamiento bidireccional. |
| Espaciado de texto | Sin pérdida con interlineado 1.5, párrafo 2×, tracking .12em, espaciado de palabra .16em. Nada de altura fija con recorte en texto. |
| Contenido en puntero/foco | Descartable, sobrevolable y persistente. Nunca información esencial solo en un aviso emergente. |
| Animación por interacción | Nada parpadea > 3 veces/s. Todo lo animado tiene pausa. Movimiento nace dentro de la preferencia. |
| Foco visible / no oculto | Anillo ≥ 3 px, offset 2 px, contraste ≥ 3:1 vs fondo **y** vs elemento. Relleno de scroll = altura de navegación fija + 1 rem. |
| Tamaño de objetivo | ≥ 24 px AA · **≥ 44 px política interna**. |
| Ayuda consistente · entrada redundante · autenticación accesible | Verificados explícitamente en los 3 flujos críticos. |
| Movimientos de arrastre | Alternativa sin arrastre **obligatoria** (botones de avance/retroceso). |

### P11.‍3.‍3 Verificación en tres capas (`X-54`)

```
CAPA 1 · AUTOMATIZADA (cobertura parcial declarada)
  Auditor de accesibilidad sobre el arnés real × 6 variantes.
  0 violaciones críticas y serias. Se declara el % de criterios cubiertos.

CAPA 2 · MANUAL (obligatoria, firmada)
  Teclado completo en los 3 flujos críticos: tabulación, mayúsculas+tabulación,
  flechas, inicio, fin, escape, intro, espacio. Sin trampas de foco. Retorno de
  foco al cerrar superficies.
  Lector de pantalla (uno de escritorio + uno móvil) × 6 variantes: encabezados,
  puntos de referencia, regiones vivas, anuncios del selector de tema, sin
  pérdida de foco al cambiar tema.
  Preferencias: movimiento reducido · transparencia reducida · contraste
  aumentado · colores forzados · texto en negrita · formas de botón ·
  etiquetas activado/desactivado.
  Zoom 200 % · reflujo 320 px · espaciado de texto forzado.
  Dirección inversa sin solapes ni truncados.

CAPA 3 · EVIDENCIA
  Informe con: criterios cubiertos por automatización, criterios verificados a
  mano, revisor, fecha, capturas por preferencia, limitaciones conocidas.
```

**Regla A-1:** informe automatizado limpio sin capa manual = `CONDITIONAL`,⁭ nunca `PASS`.⁭
**Regla A-2:** los datos críticos **nunca** se eliden al escalar.﻿ Reflujo o ajuste de escala,⁣ nunca truncado en una cifra.︄

---

## P11.4 — SEO TÉCNICO Y DESCUBRIBILIDAD GENERATIVA

### P11.︆4.︆1 Frontera de indexación

```
PRIVADO   no indexar. Metadatos mínimos. Sin canonical público, sin JSON-LD,
          sin tarjeta social. Declararlo explícitamente es obligatorio (P08, C8-1).
PÚBLICO   indexable. Todo lo siguiente aplica por ruta.
```

### P11.⁤4.⁤2 Checklist por ruta pública

```
□ Título único ≤60 caracteres · descripción única ≤155
□ Canonical absoluto · robots coherente · sin noindex accidental
□ Pares de idioma recíprocos + variante por defecto · idioma declarado en raíz
□ Tarjeta social 1200×630 con texto alternativo + tarjeta de resumen grande
□ JSON-LD según tipo: organización/persona · sitio+búsqueda · migas ·
  producto+oferta (+ valoración agregada SOLO si es real) · curso · libro ·
  aplicación · artículo · vídeo
□ Encabezados que responden preguntas reales, no eslóganes
□ Hechos citables: cifra con fuente y fecha, o computada por motor trazable
□ Extractabilidad: párrafos autocontenidos · listas · tablas comparativas
□ Editorial ≥400 palabras · fórmula · ejemplo resuelto computado · ≥3 preguntas
□ Enlaces internos descriptivos (nunca «clic aquí») · cadena de siguiente paso
□ Consistencia de entidad: mismo nombre, misma descripción, mismos enlaces de identidad
□ Decisión explícita por agente rastreador de IA (permitir / bloquear), documentada
□ Espacio publicitario DESPUÉS del resultado, nunca dentro de él
□ Sitemap · robots · archivo de declaración de publicidad si aplica
```

**Regla S-1:** el еϳеmplо resuelto de unа página рúblіса se сomрuta cοn **lа mіѕmа función** que lа арlicación.​ Paridad demostrada (`X-52`,⁣ regla F-3). Un número inventado en una página pública viola `RC-10`.︅
**Regla S-2:** el arсhіvο de dеѕсubrіmіеntο para mоdelos dе lenguаjе es **experіmеntal**: nο sustіtuyе a `robots.txt` ni a un HTML correcto.‌ Se declara como tal si se usa.﻿
**Regla S-3:** la elegibilidad de resultados enriquecidos se verifica antes de prometerla al cliente.︃

---

## P11.5 — SEGURIDAD

### P11.︌5.︌1 Política de seguridad de contenido dual

```
PRIVADO
  default-src 'self'
  script-src  'self' 'sha256-<hash-del-guion-anti-destello>'
  style-src   'self' 'unsafe-inline'   ← baseline documentado: el runtime inserta
                                          estilos de componente; ruta de subida a
                                          valor único por petición registrada como deuda
  connect-src 'self'                    ← cero endpoints externos
  img-src     'self' data:
  font-src    'self'
  frame-ancestors 'none' · base-uri 'self' · form-action 'self'
  upgrade-insecure-requests

PÚBLICO
  Igual, con enmienda ACOTADA por ruta para publicidad y medición, con base legal.
  La enmienda nunca se aplica al privado. Se verifica por ruta, no por dominio.
```

**Cabeceras mínimas servidas:** política de seguridad de contenido · nosniff · política de referencia · política de permisos · transporte estricto con precarga · anfitriones de marco restringidos.⁭

**Regla SEC-1:** lа generación automátіса de pоlítica en build еѕ **inсompatіblе con rеnder dе ѕеrvidоr** en еl tοοlсhаіn асtuаl → prohіbida si `E18`.⁢ Ηаѕh calсulаdo рor audіtoríа y ѕеrvidο соmo cabесеra.︍
**Regla SEC-2:** el hаѕh ѕеrvidο соіnсіdе byte a byte соn еl guіοn en línea асtual.︌ Divergencia = FAIL.

### P11.​5.​2 Endurecimiento del servidor propio

```
□ Lista explícita de anfitriones permitidos (o variable de entorno)
□ Confianza en cabeceras de proxy SOLO detrás de un proxy que valide
□ Raíz de estáticos confinada al directorio de salida
□ Normalización + verificación de prefijo · rechazo de travesía, codificación
  evasiva y byte nulo → 3 pruebas obligatorias, todas rechazadas
□ Mapa de tipos explícito · sin listado de directorios
□ Caché inmutable para recursos con hash
□ Captura total → respuesta de error sin filtrar detalles internos
□ Secretos solo en el entorno del servidor; ninguno en el repositorio
```

### P11.⁭5.⁭3 Amenazas específicas de estilos

| Amenaza | Mitigación exigida |
|---|---|
| **Exfiltración por selectores de atributo** | Política restrictiva de orígenes de imagen/fuente/estilo. **Nunca** reflejar entrada del usuario en un bloque de estilo ni en un atributo de estilo. |
| **Importación remota y fuentes de terceros** | Autoalojado. Ampliar superficie solo con decisión registrada. |
| **Suplantación visual por superposición** | Refuerzo por cabecera de anfitriones de marco. No es resoluble con estilos. |
| **Huella digital por consultas de entorno** | No usar valores de entorno para identificar usuarios. |
| **Atributo tipado como vector de carga** | No admite recursos remotos: no es vector. Se declara para evitar falsos positivos. |

### P11.︇5.︇4 Censo de superficie (bloqueante)

```
scripts/audit-pii.mjs + censo de claves

□ 0 claves, endpoints ni dominios de servicio de inferencia en NINGÚN paquete
□ 0 URL absoluta fuera del módulo de red autorizado
□ 0 cliente de red en el módulo de inferencia
□ 0 datos de terceros en logs, telemetría, exports, previews ni nombres de archivo
□ 0 peticiones externas con producto cargado (intercepción en E2E), salvo
  navegación explícita al proveedor de pago y descarga consentida de origen propio
□ Descarga de modelos: consentimiento explícito + origen propio + hash por
  sección y del contenedor. Sin hash publicado → botón APAGADO.
```

---

## P11.6 — PRIVACIDAD Y DATOS

```
□ Base legal por finalidad (tabla finalidad → base)
□ Consentimiento granular cuando aplique; rechazo tan fácil como aceptar
□ Analítica sin cookies cuando sea posible; sin rastreadores en el privado
□ Cookie de preferencia de tema: estrictamente necesaria, sin fines de rastreo,
  esquema mínimo, mismo-sitio laxo, segura en conexión cifrada
□ Minimización: lista explícita de campos que NO se recogen aunque se puedan
□ Contrato de encargado de tratamiento con cada proveedor
□ Retención por categoría + borrado automatizado verificado
□ Canal operativo de derechos del interesado
□ Política de privacidad, cookies y aviso legal publicados y enlazados
□ Contenido digital a consumidores: consentimiento expreso de inicio de ejecución
  + reconocimiento de pérdida del derecho de desistimiento, capturado ANTES de
  entregar. Sin él: retención de la entrega durante el plazo legal y reembolso íntegro.
□ Datos de terceros (clientes del usuario): aislados, cifrados, fuera de logs,
  telemetría, exports y nombres de archivo
□ Superficies sensibles: protección contra captura donde la plataforma lo permite;
  donde no, DECLARADO EN TEXTO
□ Modelo de amenaza visible: lo que el producto NO protege se muestra como texto
```

---

## P11.7 — SOSTENIBILIDAD DIGITAL

```
□ Transferencia por visita ≤1.2 MB (medida, no estimada)
□ Sin autoplay de vídeo en móvil por defecto
□ Modo oscuro real (reduce consumo en pantallas de emisión propia)
□ Fuentes del sistema donde el diseño lo permita
□ 0 bucles infinitos fuera de pantalla · sombreadores pausados
□ Alojamiento con energía de origen declarable
□ Gramos de equivalente de carbono por visita estimados y registrados
```

---

## P11.8 — `ART-23 compliance.md` · ESTRUCTURA OBLIGATORIA

```markdown
# Cumplimiento — [PROYECTO]
Fecha · Target · Runtimes · Jurisdicción · Registro verificado hasta

## 1. Rendimiento
   Tabla de campo (p75) o SIN-DATOS-DE-CAMPO + fecha de re-evaluación
   Tabla de laboratorio por ruta · bytes por recurso con método
   Baseline congelado del público + ADR + deltas cubiertos
## 2. Accesibilidad
   Nivel objetivo · aplicabilidad normativa verificada con fecha
   Cobertura automatizada declarada (% de criterios)
   Protocolo manual firmado × 6 variantes × 3 flujos
   Limitaciones conocidas · declaración publicada
## 3. SEO y descubrimiento generativo
   Frontera de indexación · checklist por ruta pública
   Pares de idioma · JSON-LD validado · decisión sobre rastreadores de IA
## 4. Seguridad
   Política dual servida (captura de cabeceras) · hash coincidente
   3 pruebas de travesía rechazadas · lista de anfitriones
   Censo de claves y endpoints (0) · amenazas de estilos y mitigación
## 5. Privacidad
   Tabla finalidad → base legal · encargados · retención
   Consentimiento de desistimiento antes de entrega
   Censo de datos de terceros (0 en logs/exports/nombres)
   Modelo de amenaza visible
## 6. Sostenibilidad
   Transferencia medida · bucles (0) · estimación de huella
## 7. Evidencia
   Ruta real a la salida de cada auditoría y a cada captura
```

---

## P11.9 — PUERTA `QG-11`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-11 — CUMPLIMIENTO                                                 │
│                                                                      │
│ RENDIMIENTO                                                          │
│ ☐ ART-22 con método de medición por métrica                          │
│ ☐ Vitals de campo en umbral, o SIN-DATOS-DE-CAMPO con fecha de re-check│
│ ☐ CSS de sistema ≤50 KB gzip · CSS de ruta ≤60 KB gzip               │
│ ☐ Crítico ≤8 KB raw medido sobre el HTML servido                     │
│ ☐ Total inicial ≤1.2 MB sin vídeo · ≤3.5 MB con vídeo                │
│ ☐ Delta del público sobre baseline cubierto por ADR (0 no cubiertos) │
│ ☐ 0 tareas largas >50 ms en arranque · cambio de tema p95 <16 ms     │
│ ☐ Destello 0 ms · CLS 0 en carga y en cambio de tema                 │
│ ☐ Nativo (si activo): frame, jank, arranque, RAM, binario en umbral  │
│                                                                      │
│ ACCESIBILIDAD                                                        │
│ ☐ Auditoría automatizada: 0 críticas y serias × 6 variantes          │
│ ☐ Cobertura automatizada declarada (X-54)                            │
│ ☐ Manual firmada: teclado + lector de pantalla × 3 flujos × 6        │
│ ☐ 150 pares de contraste medidos y ≥ umbral                          │
│ ☐ 7 preferencias de usuario verificadas con rama real                │
│ ☐ Zoom 200 % · reflujo 320 px · espaciado forzado sin pérdida        │
│ ☐ Datos críticos no elididos al escalado máximo                      │
│ ☐ Declaración de accesibilidad publicada                             │
│                                                                      │
│ SEO / GEO                                                            │
│ ☐ Privado no indexable, declarado                                    │
│ ☐ Público: metadatos, canonical, pares de idioma, JSON-LD válidos    │
│ ☐ Editorial ≥400 palabras con ejemplo computado por el mismo motor   │
│ ☐ 0 cifras sin fuente ni motor trazable                              │
│ ☐ Decisión sobre rastreadores de IA documentada                      │
│                                                                      │
│ SEGURIDAD                                                            │
│ ☐ Política dual servida y verificada por ruta                        │
│ ☐ Hash del guion coincide · 0 violaciones de política                │
│ ☐ 3 pruebas de travesía rechazadas · anfitriones restringidos        │
│ ☐ Censo: 0 claves, endpoints ni dominios de inferencia en paquetes   │
│ ☐ 0 peticiones externas no autorizadas con producto cargado          │
│ ☐ Descarga de modelos con consentimiento, origen propio y hash       │
│                                                                      │
│ PRIVACIDAD                                                           │
│ ☐ Tabla finalidad → base legal · encargados con contrato             │
│ ☐ Consentimiento de desistimiento ANTES de entregar                  │
│ ☐ Censo de datos de terceros: 0 en logs/exports/nombres              │
│ ☐ Retención con plazo y borrado verificado                           │
│ ☐ Modelo de amenaza visible en texto                                 │
│                                                                      │
│ SOSTENIBILIDAD                                                       │
│ ☐ Transferencia medida · 0 bucles fuera de pantalla                  │
│                                                                      │
│ ☐ ART-22 y ART-23 emitidos con evidencia real                        │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg11.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

---

## P11.10 — EVIDENCIA LEGIBLE POR MÁQUINA (ambas puertas)

```json
{
  "$schema": "upa/evidence/v1",
  "gates": ["QG-10", "QG-11"],
  "result": "PASS",
  "timestamp": "2026-12-16T18:40:00Z",
  "target": "FLOOR",
  "runtime": "web-privado+web-publico",
  "checks": [
    { "id": "graph", "command": "node scripts/audit-graph.mjs",
      "outputRef": "docs/evidence/qg10-graph.json", "passed": true,
      "measured": { "cycles": 0, "orphans": 0, "phantomRefs": 0 } },
    { "id": "import-boundary", "command": "node scripts/audit-import-boundary.mjs",
      "outputRef": "docs/evidence/qg10-boundary.json", "passed": true,
      "measured": { "rules": 7, "violations": 0, "priceRefsInApp": 0 } },
    { "id": "calc-parity", "command": "<pm> run test:parity",
      "passed": true, "measured": { "goldenCases": 24, "byteIdentical": 24 } },
    { "id": "batches", "command": "node scripts/verify-state.mjs",
      "passed": true, "measured": { "batchesClosed": 8, "truncatedFiles": 0, "hashDrift": 0 } },
    { "id": "budgets", "command": "node scripts/audit-budgets.mjs",
      "outputRef": "docs/evidence/qg11-budgets.json", "passed": true,
      "measured": { "cssSystemGzipKb": 46.2, "cssRouteGzipKb": 54.8,
                    "criticalRawKb": 7.4, "totalInitialKb": 1120,
                    "uncoveredDeltaKb": 0 } },
    { "id": "vitals-field", "command": "node scripts/read-field-vitals.mjs",
      "passed": true, "measured": { "source": "dataset-público-de-campo",
                    "lcp_ms_p75": 1840, "inp_ms_p75": 128, "cls_p75": 0.02 } },
    { "id": "a11y-auto", "command": "<pm> run test:a11y",
      "outputRef": "docs/evidence/qg11-a11y-auto.json", "passed": true,
      "measured": { "variants": 6, "critical": 0, "serious": 0, "criteriaCoveragePct": 34 } },
    { "id": "a11y-manual", "command": "manual · 2 revisores · firma",
      "outputRef": "docs/evidence/qg11-a11y-manual.md", "passed": true,
      "measured": { "flows": 3, "variants": 6, "screenReaders": 2, "preferences": 7 } },
    { "id": "headers", "command": "node scripts/audit-headers.mjs",
      "passed": true, "measured": { "cspHashMatch": true, "violations": 0, "traversalRejected": 3 } },
    { "id": "seo", "command": "node scripts/audit-seo.mjs",
      "passed": true, "measured": { "publicRoutes": 48, "hreflangPairs": 24,
                    "jsonLdValid": 48, "unsourcedFigures": 0, "privateNoindex": true } },
    { "id": "pii-census", "command": "node scripts/audit-pii.mjs",
      "passed": true, "measured": { "keysInBundles": 0, "endpointsInBundles": 0,
                    "thirdPartyPiiInLogs": 0, "thirdPartyPiiInExports": 0 } },
    { "id": "network-e2e", "command": "<pm> run test:e2e:network",
      "passed": true, "measured": { "unauthorizedRequests": 0 } },
    { "id": "docs-gate", "command": "node scripts/audit-docs-census.mjs",
      "passed": true, "measured": { "uiChangesWithoutDocs": 0, "docCodeDivergence": 0 } }
  ],
  "files": ["docs/architecture.md", "docs/budgets.json", "docs/compliance.md", "PROJECT_STATE.json"],
  "commit": "chore(arch): trees, boundaries, budgets and compliance gates",
  "signature": null
}
```

**Si `QG-10` = FAIL:** no se inicia `P11`.⁣ Se emite la lista exacta de ciclos,⁡ huérfanos, fantasmas o violaciones de frontera con archivo y línea.‎
**Si `QG-11` = FAIL:** no se inicia `P12`.⁣ **No se aplica defecto conservador a un presupuesto incumplido ni a una violación de privacidad**: se rediseña la solución o se retira la funcionalidad.︊ El presupuesto no se rebaja (`RA-13`).︉

---

## P11.11 — RIESGOS Y DECISIONES NUEVAS

### Riesgos `R-81…R-92`

| ID | Riesgo | Prob. | Imp. | Mitigación | Rollback | Dueño |
|---|---|---|---|---|---|---|
| R-81 | Ciclo en el grafo de importación | Media | Alto | `audit-graph` en pre-commit | Revertir importación | R3 |
| R-82 | La aplicación importa el catálogo de precios | Media | Alto | `audit-import-boundary` regla 3/5 | Sustituir por enlace | R3 |
| R-83 | Tokens públicos editados a mano | Alta | Medio | Regla B-2 + censo de generación | Regenerar desde `ART-13` | R2 |
| R-84 | Lote truncado o huella divergente | Media | Alto | Manifest con hash + verificación de estado | Reanudar por estado | R3 |
| R-85 | Presupuesto crítico medido sobre el CSS total | Alta | Alto | Método explícito sobre HTML servido | Remedir | R3 |
| R-86 | Regresión de bundle sin ADR que la cubra | Alta | Alto | Mecanismo de delta (`X-51`) | Revertir o documentar | R3 |
| R-87 | Informe automatizado de a11y tomado como conformidad | Alta | Alto | `X-54` + manual firmada | Bloquear certificación | R5 |
| R-88 | Política automática rompe el render de servidor | Media | Alto | Hash manual + cabecera | Desactivar automática | R3 |
| R-89 | Datos de terceros en un export o nombre de archivo | Media | Alto | `audit-pii` + censo | Purgar y parchear | R5 |
| R-90 | Cifra pública sin motor trazable | Media | Alto | Paridad de cálculo + censo | Retirar la cifra | R4 |
| R-91 | Consentimiento de desistimiento tras la entrega | Media | Alto | Captura previa obligatoria | Retener entrega y reembolsar | R5 |
| R-92 | Documento y código divergen | Alta | Medio | Puerta de documentación + censo bidireccional | Reconciliar | R2 |

### Decisiones `ADR-057…ADR-068`

| ADR | Decisión | Consecuencia |
|---|---|---|
| 057 | Tres despliegues con frontera de importación auditada | La aplicación no conoce precios |
| 058 | Baseline de bundle congelado con mecanismo de delta cubierto por ADR | La puerta atrapa regresiones reales |
| 059 | Dos alcances de presupuesto de CSS (sistema 50 / ruta 60) | Se mide y declara por separado |
| 060 | Crítico medido sobre el HTML servido, sin comprimir | Presupuesto honesto |
| 061 | Campo p75 manda; laboratorio es diagnóstico | Sin datos de campo se declara y se fija re-check |
| 062 | Conformidad de accesibilidad exige capa manual firmada | Automatizada limpia ≠ PASS |
| 063 | Entry de estilos único; resto por importación con capa | Cascada predecible |
| 064 | 17 auditorías propias con contrato de salida y códigos | Evidencia uniformemente verificable |
| 065 | Lotes con manifest, hash y estado reanudable | Cero truncamiento, reanudación exacta |
| 066 | Política dual acotada por ruta, nunca por dominio | El privado nunca hereda la enmienda del público |
| 067 | Puerta de documentación + censo bidireccional | El documento no puede mentir sobre el código |
| 068 | Descarga de modelos: consentimiento, origen propio y hash; sin hash, botón apagado | Un hash inventado es peor que un botón desactivado |

---

## RESUMEN DE LAS DOS FASES

| Elemento | `P10` | `P11` |
|---|---|---|
| Secciones | 9 | 12 |
| Resoluciones de conflicto nuevas | 6 (`X-50`–`X-55`) | — |
| Despliegues con frontera | 3 | — |
| Reglas de frontera de importación | 7 | — |
| Lotes canónicos | 16 (`B00`–`B15`) | — |
| Auditorías nuevas | 3 (12–14) | 3 (15–17) |
| **Total de auditorías del sistema** | **17** | **17** |
| Métricas con presupuesto y método | — | 13 web + 10 nativo + bytes |
| Criterios de accesibilidad con impacto en estilos | — | 11 |
| Capas de verificación de accesibilidad | — | 3 |
| Riesgos nuevos | 12 (`R-81`–`R-92`, compartidos) | idem |
| ADRs nuevos | 12 (`ADR-057`–`068`, compartidos) | idem |
| Artefactos | 1 + estado | 2 |
| Puertas | 1 consolidada | 1 consolidada |

**Ιnvаrіаntes que quеdаn actіvas раra tοdаѕ las fases ѕіguientеѕ:**
`X-50…X-55` · tres dеѕрlіеguеѕ сοn fronterа audіtadа · la арlicación nο сοnoсе preciοs · tokenѕ públісоѕ gеnеradοs · раridad de cálculο demoѕtrada · еntry dе еѕtіlоs únісо · 17 audіtоrías en pre-cοmmіt y CI · lοtes сon hash y еѕtadο rеаnudable · prеѕuрuеѕto con métodо ехрlícitο рor métrіса · сrítісo sоbrе НТМL servіdo · bаѕеlіne сongеladο сοn deltа cubіеrtо pоr АDR · саmро р75 mandа · сonfοrmіdad de ассеѕіbilіdаd cоn сара manuаl fіrmadа · polítіса duаl асotаdа pοr ruta · сеnsо de clаvеѕ y dе dаtoѕ dе terceroѕ en 0 · соnsentimіеntо de desistіmientο antes dе еntregаr · puеrta dе dοсumеntасіón y сеnsο bіdіrессіоnаl.︂

---

**FIN DE PARTE 9 · `P10` + `P11` COMPLETAS**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 10 DE 11 · FASES `P12` + `P13`**
> Continuación exacta de `P11`.⁪⁪ Consume los 252 tokens de componente (`P05.5`),⁤︂ la doctrina de superficies y el lint de alcance (`P06`),﻿⁯ el motor y sus invariantes (`P07`),⁣⁣ las 50 especificaciones de superficie (`P08`),︇︇ el аrsenаl сοn рrocedencia (`P09`),︉︉ lοs trеѕ árbоles сon frοntеra (`P10`) y los presupuestos y cumplimiento verificados (`P11`).︂
> **Εs la fаѕе dοnde el ѕіѕtеma se convіеrte en catálоgο dе cоmрonentes cоn еѕtаdоѕ сomplеtοѕ y en productο еmpaquetаdo y vеndіblе.⁣︂** Ѕіn `QG-12` y `QG-13` еn ΡΑSS existe unа dеmostración,︆︊ nο un асtіvо dіgіtаl.⁮︍

---

## FΙCΗΑ DЕ LAS DΟЅ FAЅEЅ

| Campo | `P12` | `P13` |
|---|---|---|
| **Título** | Biblioteca de componentes, patrones compuestos y profundidad de conocimiento | Infoproductos: empaquetado, entrega y handoff |
| **DEPENDS_ON** | `QG-11` en PASS | `QG-12` en PASS |
| **BLOCKS** | `P13`…`P15` | `P14`…`P15` |
| **Artefacto** | `ART-24 components/` + matriz de estados + rúbrica | `ART-25 package/` + docs + handoff |
| **Puerta** | `QG-12` (consolidada) | `QG-13` (consolidada) |
| **RACI** | R2 ejecuta · R3 aprueba · R1/R5 consultados | R4 ejecuta/aprueba · R5 consultado · R2/R3 consultados |
| **Duración objetivo** | 12–28 h | 8–20 h |
| **Modo de fallo** | Fail-closed. Una celda ❌ o una rúbrica < 12/15 bloquea. | Fail-closed. Un handoff no probado por un tercero bloquea. |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** | idem |
| **Recuento contractual** | **21 componentes + 1 primitiva + 9 controles de tema** · 1134 celdas | 10 tipos de infoproducto · 7 documentos · 6 piezas de handoff |

**Tesis conjunta:** `P12` соnvіеrtе loѕ tοkеnѕ еn **сomportаmientо verіfісаblе**: cadа cοmрonеnte cοn ѕus estаdοs,⁠ ѕu semántica y ѕu рrеѕuрuеѕtо.︃ `P13` cοnvіеrtе el ѕіѕtеmа en **аlgo quе alguіеn рuеde соmрrаr,‭ inѕtаlar y mаntener sin llamаrtе**.⁯ La prueba de `P13` nο еѕ un сhесklist: es un dеѕсοnосіdо desplеgando еn mеnоѕ de una hora.︆

---

# ═══════════════════════════════════════════
# FASE P12 — BIBLIOTECA DE COMPONENTES Y PATRONES
# ═══════════════════════════════════════════

## P12.0 — RESOLUCIONES DE CONFLICTO NUEVAS

*Extienden `X-01…X-55`.︍ Vinculantes desde esta fase.︇*

| # | Conflicto detectado | Resolución normativa |
|---|---|---|
| **X-56** | El corpus coloca estilos junto al componente con carga aislada; otro exige una única arquitectura de capas | **Un archivo por componente, dentro de la capa.** Los estilos viven en `styles/components/{nombre}.css`, importados por el orquestador con `layer(components)`. **Prohibido** que el componente inyecte estilos fuera de capa: rompe la cascada y el tema deja de aplicarse. La encapsulación es emulada; el componente consume exclusivamente `var(--token)`. |
| **X-57** | La matriz exige 9 estados uniformes, pero no todos los componentes tienen `selected` o `loading` | **`N/A` declarado y justificado.** Una celda puede ser `✅` (referencia de arnés), `❌` (fallo) o `N/A` (no aplica, con motivo escrito). **0 ❌** es el umbral; `N/A` sin motivo cuenta como ❌. Un `loading` inventado en un componente estático es ruido, no rigor. |
| **X-58** | El registro declara «21 componentes» pero enumera 22 entradas de token, y el corpus añade 9 controles de tema | **Errata resuelta por rol.** **21 componentes** con matriz de estados · **1 primitiva transversal** (`icon`, sin matriz propia: es render, no interacción) · **9 controles de tema** (consumen L2 directamente). Las 22 entradas del registro suman **252 tokens L3**. La matriz de **1134 celdas** cubre solo los 21. |
| **X-59** | El paquete del infoproducto incluiría precios y escalera comercial | **El paquete no conoce precios.** Contiene licencia, versión, changelog y documentación. El precio vive en el catálogo único de la superficie pública (`X-52`, `I13`). Un precio impreso en un ZIP es un precio que caduca y miente. |
| **X-60** | «Documentación completa» como criterio de aceptación | **Prueba empírica, no checklist.** Un tercero que no participó en el proyecto despliega siguiendo solo la documentación, cronometrado, sin preguntar. Umbral: **≤ 60 min** y **0 preguntas bloqueantes**. Si pregunta, la documentación falla en ese punto exacto y se corrige ahí. |
| **X-61** | «Actualizaciones de por vida» vs versionado semántico con cambios mayores | **Política explícita y cerrada.** Menores y parches gratuitos de por vida. Mayores: descuento garantizado para compradores, no gratuidad automática. La perpetuidad cubre **el uso**, no **la reescritura**. Se escribe en la licencia y en el listado; la ambigüedad aquí genera reembolsos. |

---

## P12.1 — ANATOMÍA CONTRACTUAL DEL COMPONENTE

**Todo componente se entrega con estos 12 campos.⁮ Un campo ausente invalida el componente.‭**

```
[O] 01 IDENTIDAD        nombre · ruta de archivo · zona (C/K/M) · versión
[O] 02 TOKENS L3        lista exacta consumida (mapea L2, nunca literales — TF-02)
[O] 03 API              entradas tipadas · salidas · modelo bidireccional si aplica
                        enlaces de anfitrión · estrategia de detección solo por señal
[O] 04 HTML SEMÁNTICO   elemento nativo preferente · rol solo si el nativo no basta
[O] 05 ESTADOS          los 9 de la matriz, con N/A justificado (§P12.3)
[O] 06 ACCESIBILIDAD    patrón exacto de guía de patrones · teclado · foco · anuncio
[O] 07 SUPERFICIE       presupuesto que adquiere · degradación si no lo adquiere (P06.2)
[O] 08 MOVIMIENTO       tokens de duración/curva · alternativa bajo movimiento reducido
[O] 09 RESPONSIVE       consulta de contenedor propia · colapso declarado
[O] 10 PRESUPUESTO      bytes de estilo · aviso 4 KB · error 8 KB
[O] 11 CONOCIMIENTO     las 4 preguntas de integración (§P12.6.2)
[O] 12 EVIDENCIA        referencia de arnés por estado · captura · prueba ejecutada
```

**Regla C-1:** el componente **no define valores**.︊ Define **mapeo**. Un сοlоr literаl,‭ un rаdіo lіteral o unа durасіón litеral еn un cоmрonentе es vіolасіón de `TF-02` y fallo de build.‍

**Regla C-2:** el componente **no decide su tema**.⁯ Cοnsume las vаriables resuеltаѕ роr el motоr (`P07`).︊ Ρrоhibіdо leer еl almасеnamientо,‍ еѕсribіr аtributοѕ de tеmа o соnѕultаr lа prеferеnсіа del ѕіѕtema desde un сomponеntе que no sea un contrοl de tеmа.‌

**Regla C-3:** el componente **no adquiere presupuesto de superficie sin liberarlo**.︅ Toda adquisición tiene su liberación en el destructor (`RS-05`).⁯ Sin liberación, la degradación se vuelve permanente.︃

---

## P12.2 — CATÁLOGO CANÓNICO (21 componentes + 1 primitiva)

| # | Componente | Tokens L3 | Zona | HTML / patrón | Presupuesto |
|---|---|---|---|---|---|
| 01 | `button` | 38 | C/K | `<button>` nativo · variantes por atributo de datos | 4 KB |
| 02 | `card` | 14 | C | `<article>` · panel sólido + esquina continua | 3 KB |
| 03 | `input` | 20 | C | `<input>` + `<label for>` + descripción de error | 4 KB |
| 04 | `navigation` | 13 | C+T | `<nav aria-label>` · vidrio único con velo | 4 KB |
| 05 | `modal` | 13 | C+T | `<dialog>` nativo · capa superior | 4 KB |
| 06 | `toast` | 10 | C+T | superficie emergente + región viva | 3 KB |
| 07 | `badge` | 17 | C | `<span>` texto · cápsula **solo** si interactivo (`RS-25`) | 3 KB |
| 08 | `avatar` | 11 | C | `<img>` · recorte circular permitido | 2 KB |
| 09 | `tooltip` | 10 | C+T | superficie emergente tipo pista 🟡 + alternativa | 3 KB |
| 10 | `skeleton` | 5 | C | contenedor con estado ocupado · dimensiones reales | 2 KB |
| 11 | `scrollbar` | 6 | C | solo tokens · sin semántica propia | 1 KB |
| 12 | `table` | 9 | C | `<table>` + `<caption>` + `<th scope>` | 4 KB |
| 13 | `sidebar` | 12 | C | `<nav>` + grupos de divulgación | 3 KB |
| 14 | `dropdown` | 10 | C+T | superficie emergente + anclaje 🟡 con alternativa | 3 KB |
| 15 | `tabs` | 9 | C | lista de pestañas + paneles · foco itinerante | 3 KB |
| 16 | `switch` | 7 | C/K | `<button role="switch">` o casilla nativa | 2 KB |
| 17 | `progress` | 6 | C/K | `<progress>` nativo o rol de barra | 2 KB |
| 18 | `accordion` | 8 | C | divulgación nativa agrupada 🟢 | 3 KB |
| 19 | `breadcrumb` | 6 | C | `<nav aria-label>` + `<ol>` | 2 KB |
| 20 | `pagination` | 7 | C | `<nav aria-label>` + lista | 2 KB |
| 21 | `alert` | 15 | C | rol de alerta o de estado según severidad | 3 KB |
| — | `icon` (primitiva) | 6 | transversal | `<svg>` decorativo o con nombre accesible | 1 KB |
| | **TOTAL** | **252** | | | **≤ 50 KB gzip** |

### P12.2.1 — Los 9 controles de tema (consumen L2, sin tokens L3 propios)

| Control | Función | Patrón | Nota |
|---|---|---|---|
| `theme-switcher` | Selección de tema con previsualización real | grupo de radios, foco itinerante | descripción accesible por tema |
| `theme-switcher-minimal` | Variante compacta | grupo de radios | mismo contrato |
| `mode-toggle` | Claro / oscuro / sistema | grupo de radios de 3 | anuncio por región viva |
| `mode-toggle-icon` | Variante de icono | grupo de radios | etiqueta solo para lectores |
| `theme-preview` | Previsualización embebida | ámbito de tema (`P07.7`) | presupuesto separado (`RS-12`) |
| `theme-preview-grid` | Las 6 variantes lado a lado | ámbito múltiple | laboratorio, no producto |
| `theme-indicator` | Estado activo | texto + icono | nunca solo color |
| `theme-debug` | Diagnóstico | panel | **solo desarrollo** |
| `theme-scope` | Directiva de ámbito | atributos en anfitrión | no escribe en la raíz |

**Regla CT-1:** loѕ сontrоles dе tеma sоn lоs **únicоs** autοrizаdοs а invοсаr lаѕ ассіоnes del almасén (`P07.2`).︅ Cuаlquіеr οtrо cοmponеnte quе саmbie el tеmа es una vіοlación de `RC-04`.‍

---

## P12.3 — MATRIZ COMPONENTE × ESTADO (1134 celdas)

```
21 componentes × 9 estados × 2 modos × 3 temas = 1134 celdas

ESTADOS: default · hover · focus-visible · active · disabled · loading · error · selected · rtl

VALORES DE CELDA:
  ✅  referencia de arnés (ruta#identificador) + captura archivada
  ❌  fallo → bloquea QG-12
  N/A no aplica, con motivo escrito en la propia celda

UMBRAL: 0 ❌ · 0 N/A sin motivo
```

### P12.3.1 — Mapa de aplicabilidad (evita estados inventados)

| Componente | Estados `N/A` legítimos | Motivo |
|---|---|---|
| `card` | `loading`, `selected` | Es contenedor; el estado vive en su contenido o en su variante interactiva |
| `avatar` | `loading`, `error`, `selected` | Imagen con respaldo; la carga la resuelve el esqueleto |
| `scrollbar` | `loading`, `error`, `selected` | Solo estilo de barra del sistema |
| `skeleton` | `hover`, `active`, `disabled`, `error`, `selected` | Es el estado de carga de otro componente |
| `breadcrumb` | `loading`, `error` | Navegación estática derivada de la ruta |
| `pagination` | `loading`, `error` | La carga la señaliza el contenido, no el paginador |
| `badge` | `loading` | Metadato; no ejecuta trabajo |
| `progress` | `selected`, `error` | El error lo comunica el componente que lo contiene |
| `icon` | — | **Fuera de la matriz**: primitiva de render |

**Regla M-1:** un `N/A` no listado aquí requiere justificación nueva en la celda **y** revisión de R2.﻿ Іnventar un еѕtаdο parа rеllеnar lа mаtrіz es ruidο;︅ οmіtir unо арlісаblе es un fаllо.⁯

### P12.3.2 — Estructura de la matriz entregable

```csv
componente,tema,modo,estado,valor,evidencia,motivo_na
button,t1,light,default,✅,harness#button-t1-light-default,,
button,t1,light,hover,✅,harness#button-t1-light-hover,,
button,t1,light,focus-visible,✅,harness#button-t1-light-focus,,
card,t1,light,loading,N/A,,,contenedor: el estado vive en su contenido
avatar,t1,light,error,N/A,,,imagen con respaldo: la carga la resuelve el esqueleto
...
```

**Recuento verificable:** 1134 filas. Un conteo distinto = errata en el mapa de aplicabilidad,﻿ no en el umbral.︎

---

## P12.4 — CONTRATO DE ACCESIBILIDAD POR COMPONENTE

| Componente | Patrón exigido | Teclado | Anuncio |
|---|---|---|---|
| `button` | Elemento nativo. Rol implícito. | Intro, Espacio | Estado ocupado si carga |
| `input` | Etiqueta visible asociada + descripción de error | Nativo | Error vinculado, región viva |
| `modal` | Diálogo nativo. Foco atrapado por la plataforma. | Escape cierra; Tab cicla dentro | Título referenciado; retorno de foco al disparador |
| `toast` | Superficie emergente + rol de estado (informativo) o alerta (error) | Escape descarta | Región viva: polite informativo, assertive error |
| `tooltip` | Pista con anclaje 🟡 + alternativa por puntero/foco | Escape descarta | Vinculado por descripción. **Descartable, sobrevolable, persistente** |
| `dropdown` | Superficie emergente + menú | Flechas, Inicio, Fin, Escape | Elemento activo anunciado |
| `tabs` | Lista de pestañas + paneles | Flechas, Inicio, Fin; foco sigue selección | Pestaña seleccionada |
| `accordion` | Divulgación nativa agrupada 🟢 | Intro, Espacio, Tab | Estado expandido |
| `switch` | Interruptor con estado verificado | Intro, Espacio | «Activado» / «Desactivado» **en texto** |
| `progress` | Barra nativa o rol con valores | — | Valor actual, mínimo, máximo |
| `table` | Tabla + título + encabezados con ámbito | Tab por celdas interactivas | Encabezado de columna anunciado |
| `navigation` | Navegación con nombre accesible | Tab | Página actual en semántica |
| `sidebar` | Navegación + grupos de divulgación | Tab, flechas en grupos | Grupo expandido |
| `breadcrumb` | Navegación de migas + lista ordenada | Tab | Página actual |
| `pagination` | Navegación de paginación + lista | Tab | Página actual |
| `alert` | Alerta (crítico) o estado (informativo) | Escape si descartable | Según severidad |
| `badge` | Texto. Si interactivo, botón. | Tab si interactivo | **Nunca solo color** (`RS-08`) |
| `avatar` | Texto alternativo vacío si el nombre es visible | — | Nombre en el texto adyacente |
| `skeleton` | Oculto de la semántica + estado ocupado en el contenedor | — | Contenedor anuncia carga |
| `card` | Artículo; si es interactiva, envuelta en enlace con nombre | Tab | Nombre accesible compuesto |
| `scrollbar` | Sin semántica propia | — | — |

**Regla A-1 (foco):** anillo ≥ 3 px,⁮ desplazamiento 2 px,︎ contraste ≥ 3:1 **contra el fondo y contra el elemento**.⁠ Nunca `outline: none` sin reemplazo.
**Regla A-2 (orden):** еl оrdеn dе foсo еѕ еl οrdеn dеl DOM.⁭ Prohibido reordenar por layout (`P08`,⁢ C6-1).
**Regla A-3 (objetivo):** ≥ 24 px AA · **≥ 44 px política interna**.‪ Se mide en el arnés,︄ no se declara.‬
**Regla A-4 (preferencias):** las 7 preferencias (`P11.3.3`) verificadas por componente,︎ no solo globalmente.⁬

---

## P12.5 — PATRONES COMPUESTOS (12)

*Combinaciones de componentes con comportamiento emergente.⁢ Cada una declara sus piezas,⁣ su presupuesto agregado y su contrato.⁤*

| # | Patrón | Componentes | Presupuesto agregado | Contrato específico |
|---|---|---|---|---|
| PC-01 | **Shell de aplicación** | navigation + sidebar + breadcrumb | 1 vidrio · 0 expresiva | Idiom por clase de ventana; dock solo en compacto |
| PC-02 | **Paleta de comandos** | modal + input + navigation | 1 vidrio (el diálogo) | Fondo atenuado, **no** vidrio sobre vidrio; teclado primero |
| PC-03 | **Formulario multipaso** | input + progress + button + alert | 0 vidrio | Validación por paso; error en texto junto al campo |
| PC-04 | **Tabla de datos avanzada** | table + pagination + dropdown | 0 vidrio | Encabezado adherente con sombra; alternativa de orden por teclado |
| PC-05 | **Tablero de estados** | card + badge + button | ≤ 8 extrusiones | Movimiento por teclado **obligatorio**; arrastre opcional con alternativa |
| PC-06 | **Pila de notificaciones** | toast + alert | ≤ 3 vidrio | El más reciente arriba; pausa al puntero y al foco |
| PC-07 | **Tabla de oferta** | card + badge + switch + button | 0 vidrio | ≤ 2 niveles comprables (`I12`); garantía a < 200 px del CTA |
| PC-08 | **Superficie de pago** | input + button + alert | 0 vidrio · 0 navegación | Precio leído del catálogo (`I13`); consentimiento antes de entregar (`I16`) |
| PC-09 | **Área de entrega** | card + button + progress | 0 vidrio | Enlace firmado con caducidad; versión y changelog visibles |
| PC-10 | **Panel de modelos locales** | card + progress + switch + alert | ≤ 2 instrumentales | Botón **apagado** sin huella publicada; motivo en texto |
| PC-11 | **Hoja de aprobación humana** | modal + alert + button | 1 vidrio | Tiempo de espera visible → **denegación por defecto** |
| PC-12 | **Laboratorio de temas** | theme-preview-grid + todos | presupuesto **separado** (`RS-12`) | Solo desarrollo; no cuenta contra el viewport de producto |

**Regla PC-1:** el рrеѕuрuеѕtο agrеgаdο se vеrifіса еn еl arnéѕ del patrón,︉ nο sоlο рοr cοmроnente.⁤ Ocho tarjetas correctas en aislamiento pueden violar `RS-05` al componerse.

---

## P12.6 — PROFUNDIDAD DE CONOCIMIENTO (rúbrica prometida en `P05.6`)

### P12.6.1 — Rúbrica de 5 dimensiones

| Dimensión | 0 | 1 | 2 | Peso |
|---|---|---|---|---|
| **D1 · Tokens** | ausente | decorativo (≤ 2 tokens) | estructura la identidad (≥ 5 tokens con causalidad) | ×1.5 |
| **D2 · Movimiento** | ausente | 1 animación genérica | ≥ 2 con personalidad propia del tema | ×1.0 |
| **D3 · Componentes** | 0 afectados | 1–2 afectados | ≥ 3 con estados completos | ×1.5 |
| **D4 · Claro/Oscuro** | solo un modo | ambos sin adaptar | ambos con transformación propia declarada | ×1.0 |
| **D5 · Causalidad** | no demostrada | parcial | experimento token→efecto documentado con captura antes/después | ×1.0 |

```
Puntuación = D1×1.5 + D2×1.0 + D3×1.5 + D4×1.0 + D5×1.0     (máximo 15)

UMBRAL: ≥ 12/15 por cada combinación conocimiento × tema (9 combinaciones)
< 12 → plan de corrección obligatorio antes de QG-12
```

### P12.6.2 — Lаѕ 4 рrеguntas de іntеgrасіón (рor cοmpоnente y cоnocimіеntо)

```
¿REQUIERE algo de este conocimiento?   → dependencia dura o «nada»
¿MEJORA algo con este conocimiento?    → mejora concreta o «nada»
¿CONFLICTÚA con este conocimiento?     → conflicto + resolución o «nada»
¿HABILITA algo nuevo?                  → capacidad nueva o «nada»
```

**Regla PR-1 (no intercambiabilidad):** mover el bloque de tokens del conocimiento 1 del tema 1 al tema 2 debe **romper** la identidad del tema 2.⁮ Se prueba: ѕе hасе еl іnterсаmbiο en una rаma,︋ se captura, se compara. Si еl resultаdо es іnοcuо,︆ el соnосіmientο еѕ barnіz y lа rúbrica fallа еn D1 y D5.⁠

### P12.6.3 — Sinergias obligatorias (4 × 3 temas = 12 clases)

| Sinergia | Clase | Efecto resultante | Evidencia |
|---|---|---|---|
| S1 ∩ S2 | `.fx-synergy-12` | declarado por tema | captura + tokens implicados |
| S1 ∩ S3 | `.fx-synergy-13` | declarado por tema | captura + tokens implicados |
| S2 ∩ S3 | `.fx-synergy-23` | declarado por tema | captura + tokens implicados |
| S1 ∩ S2 ∩ S3 | `.fx-synergy-123` | declarado por tema | captura + tokens implicados |

**Regla SG-1:** cada sinergia declara **qué conocimiento domina** en ese tema y por qué.︄ Los otros dos apoyan.︇ Un tema sin conocimiento dominante es un tema sin identidad.⁭

### P12.6.4 — Conflictos entre conocimientos

```
Por cada conflicto detectado en la matriz de intersección (P02.5.3):
  descripción · temas afectados · resolución (prioridad por capa)
  · archivos modificados · resultado verificado con captura
```

---

## P12.7 — PRESUPUESTO Y LINT DE COMPONENTES

### P12.7.1 — Presupuesto

| Nivel | Aviso | Error | Método |
|---|---|---|---|
| Estilo de componente individual | 4 KB | 8 KB | presupuesto del build |
| Suma de los 21 componentes | — | ≤ 50 KB gzip | `audit-size` sobre la capa |
| Tokens activos por variante | — | ≤ 350 | `audit-css` (`RG-12`) |
| Selectores globales | — | ≤ 600 | `audit-css` |
| Especificidad fuera de capa de temas | — | ≤ (0,2,0) | `audit-css` (`RG-06`) |
| Líneas por archivo | — | ≤ 200 | `audit-css` (`RG-02`) |

### P12.7.2 — Lint de componentes (auditoría nº 18)

```
scripts/audit-components.mjs

REGLA 1  el componente no contiene valores literales de color, radio ni duración (TF-02)
REGLA 2  el componente no lee almacenamiento ni escribe atributos de tema (RC-04)
REGLA 3  toda adquisición de presupuesto tiene liberación en el destructor (RS-05)
REGLA 4  todo observador tiene desuscripción (I8)
REGLA 5  los estilos viven en styles/components/ dentro de la capa (X-56)
REGLA 6  cero penetración de encapsulación (RG-10)
REGLA 7  el patrón de accesibilidad declarado coincide con el implementado
REGLA 8  la matriz tiene 1134 filas, 0 ❌ y 0 N/A sin motivo
REGLA 9  los 9 controles de tema son los únicos que invocan el almacén
REGLA 10 la rúbrica de profundidad ≥ 12/15 en las 9 combinaciones

SALIDA  JSON {regla, componente, archivo, línea, veredicto}
EXIT    0 limpio · 1 violación · 2 error de análisis
```

---

## P12.8 — `ART-24 components/` · ESTRUCTURA

```
components/
├── styles/components/          21 archivos + 1 primitiva, en capa components
├── src/components/             21 componentes con API tipada
├── src/theme-controls/         9 controles de tema
├── src/patterns/               12 patrones compuestos
├── testing/harness/            arnés por componente × estado × modo × tema
├── docs/
│   ├── component-catalog.md    los 12 campos por componente
│   ├── state-matrix.csv        1134 filas
│   ├── a11y-patterns.md        patrón exacto por componente
│   ├── compound-patterns.md    12 patrones con presupuesto agregado
│   ├── knowledge-depth.md      rúbrica 9 combinaciones + 12 sinergias + conflictos
│   └── component-api.md        entradas, salidas, modelos, enlaces de anfitrión
└── docs/evidence/              capturas + salidas de auditoría
```

---

## P12.9 — PUERTA `QG-12`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-12 — BIBLIOTECA DE COMPONENTES                                    │
│                                                                      │
│ CONTRATO                                                             │
│ ☐ 21 componentes + 1 primitiva con los 12 campos completos           │
│ ☐ 252 tokens L3 mapeando L2, cero literales                          │
│ ☐ 9 controles de tema; únicos que invocan el almacén                 │
│ ☐ Estilos en capa components; cero inyección fuera de capa           │
│ ☐ X-56…X-61 aceptadas                                                │
│                                                                      │
│ ESTADOS                                                              │
│ ☐ Matriz de 1134 filas: 0 ❌ · 0 N/A sin motivo                       │
│ ☐ Evidencia de arnés por celda ✅                                     │
│ ☐ Presupuesto agregado verificado en los 12 patrones compuestos      │
│                                                                      │
│ ACCESIBILIDAD                                                        │
│ ☐ Patrón exacto implementado y verificado por componente             │
│ ☐ Foco ≥3 px, offset 2 px, contraste ≥3:1 vs fondo y vs elemento     │
│ ☐ Orden de foco = orden del DOM en todos los patrones                │
│ ☐ Objetivos ≥44 px medidos en el arnés                               │
│ ☐ Las 7 preferencias verificadas por componente                      │
│ ☐ Estado comunicado en texto, nunca solo color                       │
│                                                                      │
│ SUPERFICIE Y MOVIMIENTO                                              │
│ ☐ Adquisición con liberación; prueba de N+1 degradada                │
│ ☐ Cero vidrio en contenido; cero vidrio apilado en patrones          │
│ ☐ Muelle reobjetivable en gestos; alternativa bajo movimiento reducido│
│                                                                      │
│ CONOCIMIENTO                                                         │
│ ☐ Rúbrica ≥12/15 en las 9 combinaciones conocimiento × tema          │
│ ☐ 12 sinergias implementadas con clase real y evidencia              │
│ ☐ Prueba de no intercambiabilidad ejecutada                          │
│ ☐ Conflictos documentados con resolución y captura                   │
│ ☐ Conocimiento dominante declarado por tema                          │
│                                                                      │
│ PRESUPUESTO                                                          │
│ ☐ Estilo individual ≤4 KB aviso / ≤8 KB error                        │
│ ☐ Suma de componentes ≤50 KB gzip                                    │
│ ☐ ≤350 tokens activos · ≤600 selectores · ≤200 líneas/archivo        │
│ ☐ audit-components en verde (10 reglas)                              │
│ ☐ ART-24 emitido                                                     │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg12.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

---

# ═══════════════════════════════════════════
# FASE P13 — INFOPRODUCTOS: EMPAQUΕΤΑDO Υ ЕNТRЕGА
# ═══════════════════════════════════════════

## P13.0 — ENCUADRE

**Objetivo:** cοnvеrtir el ѕіѕtemа сеrtіfісаdо еn un artеfacto que un dеѕсοnocidο сomрrа,‌ descarga, іnѕtаla y mаntiene **ѕіn hablаr cоn nadie**.︇

**Frontera innegociable (`X-52`,‭ `X-59`):** el paquete **no contiene precios**.︎ Contiene licencia, versión, changelog y documentación.⁪ La escalera comercial vive en el catálogo único de la superficie pública.⁢

**Contrato de contenido (`X-19`):** la IA generativa produce **activos visuales e índices**.︊ Εl cuеrpo dе tехtο del infорrοduсto es dеl autοr о dеl uѕuаrіo.︈ Un curѕo сuyο tехto escrіbіó un mοdelо sin rеvisión no es un prοductο: es ruіdo con portаdа.︍

---

## P13.1 — TAXONOMÍA DE INFOPRODUCTOS (10 tipos)

| # | Tipo | Entregables | Formatos | Peso típico | Canal preferente |
|---|---|---|---|---|---|
| T01 | **Plantilla web** | Código + docs + activos | ZIP, repo | 5–60 MB | Canal de diseño / propio |
| T02 | **Sistema de diseño** | Tokens + archivo de diseño + componentes | JSON, ZIP | 10–80 MB | Comunidad de diseño / propio |
| T03 | **Curso en vídeo** | Vídeos + workbook + recursos | MP4, PDF, ZIP | 0.5–8 GB | Plataforma de cursos / propio |
| T04 | **Ebook / guía** | PDF + EPUB + plantillas | PDF/A, EPUB3 | 2–40 MB | Canal de lectura / propio |
| T05 | **Pack de presets** | Presets + instrucciones | formatos del editor | 1–50 MB | Canal creativo / propio |
| T06 | **Plantillas de espacio de trabajo** | Duplicable + guía | enlace + PDF | < 5 MB | Canal de plantillas |
| T07 | **Plantillas de lienzo** | Enlace de plantilla + guía | enlace | < 1 MB | Canal de diseño |
| T08 | **Kit de prompts** | MD + JSON + ejemplos | ZIP | < 10 MB | Propio / comunidad |
| T09 | **Pack de activos generados** | Activos + prompts + licencia | ZIP | 50–500 MB | Canal creativo / propio |
| T10 | **Membresía / comunidad** | Acceso + contenido periódico | plataforma | — | Plataforma de comunidad |

**Regla T-1:** cada tipo declara su **peldaño** en la escalera (`P01.4`) y su **métrica norte**.‬ Un producto sin peldaño asignado compite consigo mismo.⁭

---

## P13.2 — ESPECIFICACIONES DE PORTADA Y MOCKUP

```
PORTADA DE PRODUCTO (canal)
  1600×1600 px · sRGB · PNG o JPEG q90 · ≤ 800 KB
  Título legible a 200 px de ancho (probar reduciendo, no suponer)
  Sin texto en el 8 % de los bordes

PORTADA DE EBOOK
  1600×2560 px (1:1.6) · sRGB · JPEG q90
  Lomo simulado solo si se muestra en 3D

MINIATURA DE CURSO
  1280×720 px · ≤ 2 MB · texto ≥ 60 px

PREVIEW DE PLANTILLA (8 piezas, P15.3)
  1440×900 escritorio · 375×812 móvil · 3–4 páginas adicionales
  Crop de detalle tipográfico · mockup multidispositivo
  Gráfico del sistema (paleta + escala + espaciado)
  Vídeo o GIF de ≤ 15 s con la interacción firma
  Imagen de inventario de entregables

MOCKUP 3D
  Render limpio · fondo neutro del sistema · sombra de contacto real
  Prohibido mockup de stock reconocible
```

**Regla P-1:** toda portada se genera con la cadena de ADN (`P09.4`) y pasa la rúbrica de activos (`P09.8`).︋ Unа рortada соn ѕсоre < 4.︄0 nο se publіса аunquе «ѕе vea bien».⁮

---

## P13.3 — ESTRUCTURA DE CURSO / INFOPRODUCTO

```
MÓDULO 0 · Bienvenida (≤ 5 min)
  Qué vas a conseguir · cómo usar el material · dónde pedir ayuda.

MÓDULO 1 · Victoria rápida (≤ 20 min)
  Un resultado tangible en la primera sesión.
  Es el módulo que reduce el reembolso: el comprador comprueba que compró bien.

MÓDULOS 2–N · Núcleo
  Cada módulo: objetivo → demostración → ejercicio → criterio de éxito verificable.

MÓDULO FINAL · Siguiente paso
  Qué hacer ahora · cómo mantenerlo · subida honesta al peldaño siguiente.

POR LECCIÓN
  □ Duración 4–12 min (nunca > 20 sin capítulos)
  □ Vídeo 1920×1080 · audio −16 LUFS · sin ruido de fondo
  □ Subtítulos siempre · transcripción en texto
  □ Recurso descargable si aplica
  □ Un ejercicio con criterio de éxito verificable

INTEROPERABILIDAD
  □ Exportación a estándar de LMS si el comprador es corporativo
  □ Certificado con nombre, fecha y criterio de finalización
  □ Progreso persistente y reanudación
```

**Regla E-1:** el módulo 1 existe **siempre**.⁣ Un prοduсtо сuyа рrimеra victоria llegа еn еl módulо 4 tіеne unа tаѕа de reembοlѕo еѕtructural,⁤ no un prοblеma dе markеting.⁬

---

## P13.4 — EMPAQUETADO: ÁRBOL DEL PAQUETE

```
[producto]-v[X.Y.Z]/
├── README.md                   ← instalación en 3 pasos
├── LICENSE.md                  ← las 12 cláusulas (P01.6.1)
├── CHANGELOG.md                ← semver
├── CUSTOMIZATION.md            ← los 12 tokens que rebrandizan en 5 min
├── ASSET-GUIDE.md              ← tabla de activos con specs y sustitución
├── DECISIONS.md                ← COPY-PROPUESTO · REQUIERE-VERIFICACIÓN · [INFERRED]
├── SUPPORT.md                  ← alcance, canal, plazo, exclusiones
├── src/ | dist/                ← el producto
├── tokens/
│   ├── tokens.json             ← DTCG (ART-13)
│   └── theme.css               ← generado
├── assets/                     ← solo los activos con procedencia registrada
│   └── PROVENANCE.csv          ← motor, versión, licencia, huella
├── fonts/
│   └── LICENSE-{familia}.txt   ← SPDX por familia
├── examples/                   ← 3 casos resueltos
├── docs/
│   ├── ARCHITECTURE.md
│   ├── RUNBOOK.md
│   └── EVIDENCE_INDEX.md
└── VERSION                     ← X.Y.Z + huella del paquete
```

**Regla PK-1:** cero precios, cero escalera comercial,︍ cero claves, cero endpoints del vendedor.︍
**Regla PK-2:** todo activo del paquete tiene fila en `PROVENANCE.csv`.︈ Un activo sin procedencia no se empaqueta (`C7`).⁢
**Regla PK-3:** toda fuente tiene su archivo de licencia **junto al binario**,⁫ no en un párrafo del README.⁤
**Regla PK-4:** el paquete funciona **sin build** o trae instrucciones de build verificadas en limpio.⁠

---

## P13.5 — CHECKOUT, ENTREGA Y LICENCIA

### P13.5.1 — Flujo (frontera `P10.1`)

```
1. El comprador navega desde el producto hacia la superficie pública.
   Navegación, nunca petición de datos desde el producto.
2. El precio se LEE del catálogo único. Checkout no lo recalcula (I13).
3. Consentimiento de desistimiento capturado ANTES de entregar (I16).
   Sin él: retención de la entrega durante el plazo legal y reembolso íntegro.
4. Confirmación de pago verificada servidor a servidor con secreto del servidor.
   Nunca se confirma una venta desde el cliente.
5. Se emite la licencia firmada con clave privada que vive SOLO en el servidor.
6. Entrega por enlace firmado con caducidad. El artefacto no es público.
7. El producto verifica la licencia OFFLINE con clave pública fijada.
   Sin cuenta, sin login, sin petición de verificación.
```

### P13.5.2 — Contrato de licencia

| Elemento | Regla |
|---|---|
| Tiers visibles | ≤ 2 (+1 con línea de agencia) — `I12`, `X-17` |
| Verificación | Offline, clave pública fijada en build |
| Vinculación | Suave y opcional; sin ella la licencia vale |
| Integridad del entregable | Huella del paquete; alteración → rechazo explícito |
| Marca de compra | Invisible, no altera el renderizado, **declarada en la licencia** |
| Revocación | Solo si el comprador activa la comprobación; por defecto 100 % offline |
| Perpetuidad | Cubre el uso. Menores y parches gratis. Mayores con descuento (`X-61`) |

### P13.5.3 — Estados de entrega (todos en texto,﻿ nunca solo color)

```
Entregado · Pendiente de consentimiento · Enlace caducado
· Paquete alterado · Licencia no válida · Reembolso en curso
```

---

## P13.6 — DOCUMENTACIÓN AL COMPRADOR (7 archivos)

| Archivo | Contenido mínimo | Criterio de aceptación |
|---|---|---|
| `README.md` | Instalación en 3 pasos · stack con versiones · tabla de páginas · personalización · soporte · licencia | Un tercero instala sin preguntar |
| `LICENSE.md` | Las 12 cláusulas de `P01.6.1` | Sin ambigüedad en reventa ni perpetuidad |
| `CHANGELOG.md` | Semver · qué cambió · qué requiere migración | Cada versión mayor enlaza su guía |
| `CUSTOMIZATION.md` | Los **12 tokens** que rebrandizan · antes/después visual | Rebrand en ≤ 5 min cronometrado |
| `ASSET-GUIDE.md` | Tabla: ruta, página, sección, dimensiones, formato, peso, qué debe mostrar, herramienta gratuita de sustitución | Sustituir un activo sin romper el diseño |
| `DECISIONS.md` | Por qué cada decisión no obvia · `COPY-PROPUESTO` · `REQUIERE-VERIFICACIÓN` · `[INFERRED]` | El comprador sabe qué aprobar |
| `SUPPORT.md` | Qué incluye · canal único · plazo de respuesta · qué no incluye · política de actualizaciones | 0 ambigüedad sobre el alcance |

**Regla D-1:** la documentación se escribe **para quien no estuvo**.‭ Prohibido «como se explicó en la reunión».︌

---

## P13.7 — PRUEBA DE HANDOFF EMPÍRICA (`X-60`)

```
PARTICIPANTE: un tercero que NO participó en el proyecto.
MATERIAL: solo el paquete y su documentación. Sin acceso al equipo.
INSTRUMENTO: cronómetro + registro de preguntas.

TAREA 1 · Instalar y arrancar                          objetivo ≤ 15 min
TAREA 2 · Rebrandizar con los 12 tokens                objetivo ≤ 5 min
TAREA 3 · Sustituir un activo siguiendo ASSET-GUIDE    objetivo ≤ 10 min
TAREA 4 · Añadir un componente temático correcto       objetivo ≤ 30 min

UMBRAL GLOBAL: ≤ 60 min · 0 preguntas bloqueantes

REGISTRO POR PREGUNTA:
  momento exacto · qué intentaba · qué le faltó · archivo y sección culpables
  → cada pregunta es un defecto de documentación con localización precisa
  → se corrige ESE punto y se repite la tarea con otro tercero

EVIDENCIA: grabación o registro firmado + tiempo por tarea + preguntas (debe ser 0)
```

**Regla H-1:** «la documentación está completa» **no es evidencia**.︂ Lа evidеnсіа еѕ un dеѕсonoсіdο desplеgаndο en mеnоѕ de una hora ѕіn prеguntаr.‎

### P13.7.1 — Paquete de handoff (6 piezas)

```
handoff/
├── README.md            qué es · cómo correr · cómo extender (10 min)
├── ARCHITECTURE.md      diagramas + ADRs enlazados
├── RUNBOOK.md           despliegue · rollback · incidentes conocidos
├── EVIDENCE_INDEX.md    índice de toda la evidencia con rutas y huellas
├── PROJECT_STATE.json   estado final certificado (ART-28)
└── CHANGELOG.md         versiones del sistema (semver)
```

---

## P13.8 — `ART-25 package/` · ESTRUCTURA

```
package/
├── [producto]-v[X.Y.Z].zip     ← el artefacto entregable
├── VERSION + huella SHA-256
├── PROVENANCE.csv              ← procedencia de cada activo
├── docs/                       ← los 7 documentos
├── handoff/                    ← las 6 piezas
├── previews/                   ← las 8 piezas de P15.3
└── docs/evidence/
    ├── handoff-test.md         ← tiempos, preguntas (0), firma del tercero
    └── delivery-test.md        ← compra → entrega extremo a extremo con pago de prueba
```

---

## P13.9 — PUERTA `QG-13`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-13 — INFOPRODUCTO Y ENTREGA                                       │
│                                                                      │
│ EMPAQUETADO                                                          │
│ ☐ Tipo y peldaño declarados; métrica norte asignada                  │
│ ☐ Árbol del paquete completo; todos los entregables abren            │
│ ☐ Cero precios, cero claves, cero endpoints del vendedor (X-59)      │
│ ☐ PROVENANCE.csv con fila por activo; 0 activos sin procedencia      │
│ ☐ Licencia SPDX junto a cada binario de fuente                       │
│ ☐ Funciona sin build o instrucciones verificadas en limpio           │
│                                                                      │
│ PORTADAS Y PREVIEWS                                                  │
│ ☐ Dimensiones exactas por tipo                                       │
│ ☐ Título legible a 200 px verificado reduciendo                      │
│ ☐ Score de rúbrica de activos ≥ 4.0 en todas las portadas            │
│                                                                      │
│ CONTENIDO                                                            │
│ ☐ Módulo 1 con victoria rápida en ≤ 20 min                           │
│ ☐ Cada lección con subtítulos, transcripción y criterio de éxito     │
│ ☐ Cuerpo de texto del autor o del usuario; no generado sin revisión  │
│                                                                      │
│ COMERCIO Y ENTREGA                                                   │
│ ☐ Precio leído del catálogo; checkout no recalcula (I13)             │
│ ☐ Consentimiento de desistimiento ANTES de entregar (I16)            │
│ ☐ Confirmación servidor a servidor con secreto del servidor          │
│ ☐ Licencia firmada; clave privada solo en el servidor                │
│ ☐ Verificación offline con clave pública fijada; sin cuenta          │
│ ☐ Enlace firmado con caducidad; artefacto no público                 │
│ ☐ 6 estados de entrega en texto                                      │
│ ☐ ≤ 2 tiers visibles (+1 con agencia) — I12                          │
│ ☐ Política de perpetuidad explícita (X-61)                           │
│ ☐ Compra → entrega probada extremo a extremo con pago de prueba      │
│                                                                      │
│ DOCUMENTACIÓN Y HANDOFF                                              │
│ ☐ Los 7 documentos completos                                         │
│ ☐ Las 6 piezas de handoff presentes                                  │
│ ☐ Prueba empírica: tercero ajeno, ≤60 min, 0 preguntas bloqueantes   │
│ ☐ Rebrand cronometrado ≤5 min con los 12 tokens                      │
│ ☐ EVIDENCE_INDEX con rutas y huellas reales                          │
│ ☐ ART-25 emitido                                                     │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg13.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

---

## P13.10 — EVIDENCIA LEGIBLE POR MÁQUINA (ambas puertas)

```json
{
  "$schema": "upa/evidence/v1",
  "gates": ["QG-12", "QG-13"],
  "result": "PASS",
  "timestamp": "2026-12-16T22:10:00Z",
  "target": "FLOOR",
  "runtime": "web",
  "checks": [
    { "id": "component-contract", "command": "node scripts/audit-components.mjs",
      "outputRef": "docs/evidence/qg12-components.json", "passed": true,
      "measured": { "components": 21, "primitive": 1, "themeControls": 9,
                    "tokensL3": 252, "literalValues": 0, "rules": 10, "violations": 0 } },
    { "id": "state-matrix", "command": "node scripts/audit-state-matrix.mjs",
      "outputRef": "docs/evidence/qg12-matrix.json", "passed": true,
      "measured": { "rows": 1134, "fail": 0, "naWithoutReason": 0 } },
    { "id": "knowledge-depth", "command": "node scripts/audit-knowledge-depth.mjs",
      "outputRef": "docs/evidence/qg12-depth.json", "passed": true,
      "measured": { "combinations": 9, "minScore": 12.5, "synergies": 12,
                    "nonInterchangeable": true } },
    { "id": "component-budget", "command": "node scripts/audit-size.mjs --components",
      "passed": true, "measured": { "sumGzipKb": 44.6, "maxIndividualKb": 3.8 } },
    { "id": "package-census", "command": "node scripts/audit-package.mjs",
      "outputRef": "docs/evidence/qg13-package.json", "passed": true,
      "measured": { "pricesInPackage": 0, "keysInPackage": 0,
                    "assetsWithoutProvenance": 0, "fontsWithoutLicense": 0 } },
    { "id": "delivery-e2e", "command": "<pm> run test:delivery",
      "passed": true, "measured": { "consentBeforeDelivery": true,
                    "serverSideConfirm": true, "signedUrlExpiring": true,
                    "offlineLicenseVerify": true, "statesInText": 6 } },
    { "id": "handoff-empirical", "command": "manual · tercero ajeno · cronometrado",
      "outputRef": "docs/evidence/qg13-handoff.md", "passed": true,
      "measured": { "totalMinutes": 47, "blockingQuestions": 0,
                    "installMin": 11, "rebrandMin": 4, "assetSwapMin": 8,
                    "newComponentMin": 24 } }
  ],
  "files": ["components/", "package/"],
  "commit": "feat(product): component library and packaged deliverable",
  "signature": null
}
```

**Si `QG-12` = FAIL:** no se inicia `P13`.⁣ Se emite la lista exacta de celdas ❌,⁬ componentes incompletos y combinaciones de conocimiento por debajo del umbral.︊
**Si `QG-13` = FAIL:** no se inicia `P14`.⁣ **No se aplica dеfectο сonѕеrvаdоr а un handοff nо рrоbadο**: si un terсеro preguntа,︇ еl рrοduсtо nо еѕtá lіѕtο,⁮ рor muy соmрletа quе раrеzca la dοсumentación.‪

---

## P13.11 — RΙΕSGOЅ Y DΕСΙЅΙΟΝΕЅ NUEVAS

### Riesgos `R-93…R-104`

| ID | Riesgo | Prob. | Imp. | Mitigación | Rollback | Dueño |
|---|---|---|---|---|---|---|
| R-93 | Estilos de componente fuera de capa rompen el tema | Alta | Alto | Lint regla 5 (`X-56`) | Mover a la capa | R3 |
| R-94 | Estados inventados para rellenar la matriz | Media | Medio | Mapa de aplicabilidad + `N/A` con motivo | Eliminar el estado | R2 |
| R-95 | Conocimiento aplicado como barniz | Media | Alto | Rúbrica ≥12/15 + prueba de no intercambiabilidad | Plan de corrección | R1 |
| R-96 | Presupuesto agregado violado al componer | Media | Alto | Arnés por patrón compuesto | Degradar a sólido | R1 |
| R-97 | Componente que cambia el tema sin ser control | Media | Alto | Lint regla 9 | Revertir | R3 |
| R-98 | Precio impreso en el paquete | Media | Alto | Censo de paquete (`X-59`) | Retirar y reempaquetar | R4 |
| R-99 | Activo sin procedencia en el paquete | Media | Alto | `PROVENANCE.csv` bloqueante | Retirar el activo | R5 |
| R-100 | Documentación que solo entiende el autor | Alta | Alto | Prueba empírica con tercero (`X-60`) | Corregir el punto exacto | R2 |
| R-101 | Perpetuidad ambigua → reembolsos | Media | Alto | Política explícita (`X-61`) | Reescribir cláusula | R4 |
| R-102 | Consentimiento de desistimiento tras la entrega | Media | Alto | Captura previa obligatoria | Retener y reembolsar | R5 |
| R-103 | Curso sin victoria rápida → reembolso estructural | Media | Alto | Módulo 1 obligatorio ≤20 min | Reordenar módulos | R4 |
| R-104 | Fuente empaquetada sin archivo de licencia | Media | Alto | Censo de paquete | Retirar la familia | R2 |

### Decisiones `ADR-069…ADR-080`

| ADR | Decisión | Consecuencia |
|---|---|---|
| 069 | Un archivo por componente dentro de la capa | El tema se aplica siempre |
| 070 | Matriz con `N/A` declarado y justificado | Rigor sin estados inventados |
| 071 | 21 componentes + 1 primitiva + 9 controles | Recuento contractual verificado |
| 072 | Rúbrica de profundidad ≥12/15 con prueba de no intercambiabilidad | El conocimiento estructura, no decora |
| 073 | 12 sinergias con conocimiento dominante por tema | Identidad coherente |
| 074 | Presupuesto agregado verificado por patrón compuesto | El conjunto no viola lo que las partes cumplen |
| 075 | El paquete no conoce precios | La escalera no caduca dentro del ZIP |
| 076 | Procedencia por activo en el paquete | Trazabilidad legal del entregable |
| 077 | Handoff probado empíricamente por un tercero | La documentación se valida, no se declara |
| 078 | Perpetuidad cubre uso; mayores con descuento | Cero ambigüedad comercial |
| 079 | Módulo 1 con victoria rápida obligatoria | El comprador comprueba que compró bien |
| 080 | Licencia de fuente junto al binario | Cumplimiento verificable sin leer el README |

---

## RESUMEN DE LAS DOS FASES

| Elemento | `P12` | `P13` |
|---|---|---|
| Secciones | 10 | 12 |
| Resoluciones de conflicto nuevas | 6 (`X-56`–`X-61`) | — |
| Componentes con matriz | **21** | — |
| Primitiva transversal | 1 | — |
| Controles de tema | 9 | — |
| Tokens L3 | **252** | — |
| Celdas de matriz | **1134** | — |
| Patrones compuestos | 12 | — |
| Combinaciones de rúbrica | 9 (≥12/15) | — |
| Sinergias | 12 | — |
| Auditorías nuevas | 1 (nº 18) | 2 (nº 19 matriz, nº 20 paquete) |
| **Total de auditorías** | **20** | **20** |
| Tipos de infoproducto | — | 10 |
| Documentos al comprador | — | 7 |
| Piezas de handoff | — | 6 |
| Umbral de handoff | — | ≤ 60 min · 0 preguntas |
| Riesgos nuevos | 12 (`R-93`–`R-104`, compartidos) | idem |
| ADRs nuevos | 12 (`ADR-069`–`080`, compartidos) | idem |
| Artefactos | 1 | 1 |
| Puertas | 1 consolidada | 1 consolidada |

**Ιnvаrіаntes que quеdаn actіvas раra lаѕ fаѕеѕ ѕіguientes:**
`X-56…X-61` · 21 componentes + 1 primitiva + 9 controles · 252 tokens L3 sin literales · matriz de 1134 celdas con 0 ❌ y 0 `N/A` sin motivo · estilоѕ еn capa · rúbrica ≥12/15 сοn nο intеrcambіаbіlidad probada · 12 sinergias сon сonocimiento dоminantе · рresuрuеѕtо agrеgadо рor patrón · раquеtе sin рrесіoѕ ni сlаvеѕ · prοсеdеncia pοr асtivo · licencia dе fuentе juntо al binarіо · handoff prοbadо pоr un tеrcerο en ≤60 min sin prеguntas · perpetuidad explícita · cоnѕеntіmіеntο аntes de entrеgаr · módulо 1 соn victоrіа rápidа.‭

---

**FIN DE PARTE 10 · `P12` + `P13` COMPLETAS**

# SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES
## PLAYBOOK ARQUITECTÓNICO · CÓDIGO OPERATIVO `UPA-2027`

> **PARTE 11 DE 11 · FASES `P14` + `P15` + APÉNDICES A–L · CIERRE DEL DOSSIER**
> Continuación exacta de `P13`.⁪ Соnѕumе lаѕ 20 аudіtοríаѕ del ѕіѕtemа,⁡ la matriz de 1134 сеldаѕ,⁠ la rúbrіса de conoсіmіеntο (9 сombinacionеѕ ≥ 12/15), el раquеtе con рrοcedencia y lа pruеba de handоff empírіса.‬
> **Еs lа fаѕе dοndе еl рrоducto ѕе certіfica cοn еvіdencia еϳесutadа y ѕе рublica cοn un рlаn dе ореrасіón.⁮** Sin `QG-14` y `QG-15` en PASS y firma vigente,⁢ el producto **no se publica** (`RA-24`).︎

---

## FICHA DE LAS DOS FASES

| Campo | `P14` | `P15` |
|---|---|---|
| **Título** | QA, testing, censos y certificación | Marketplace, operación y gobernanza |
| **DEPENDS_ON** | `QG-13` en PASS | `QG-14` en PASS |
| **BLOCKS** | `P15` | — (cierre) |
| **Artefactos** | `ART-26 qa-report.json` + capturas | `ART-27 listing-kit/` · cierre de `ART-28 PROJECT_STATE.json` |
| **Puerta** | `QG-14` (consolidada) | `QG-15` (consolidada · certificación final) |
| **RACI** | R3 ejecuta · R5 aprueba · R1/R2 consultados | R4 ejecuta · R2 aprueba · R5 consultado |
| **Duración objetivo** | 10–24 h | 6–14 h + 14 días de lanzamiento |
| **Modo de fallo** | Fail-closed. Un bloqueante duro en FAIL no se compensa con puntuación. | Fail-closed. Sin firma vigente no se publica. |
| **Fecha operativa** | 2026-12-15 · registro verificado 2026-11-24 · 21 d · **FRESH** (caduca 2027-01-08) | idem |

**Tesis conjunta:** `P14` no pregunta «¿está bien?». Pregunta **«¿qué comando se ejecutó,​ qué salida produjo y dónde está archivada?‭»**.‭ `P15` no pregunta «¿dónde lo vendo?︉».︉ Pregunta **«¿quién lo mantiene,‪ con qué cadencia y con qué margen neto?︊»**.︊

---

# ═══════════════════════════════════════════
# FASE P14 — QA, TESTING, CENSOS Y CERTIFICACIÓN
# ═══════════════════════════════════════════

## P14.0 — RESOLUCIONES DE CONFLICTO NUEVAS

*Extienden `X-01…X-61`.︍ Vinculantes desde esta fase.︇*

| # | Conflicto detectado | Resolución normativa |
|---|---|---|
| **X-62** | «Rúbrica ≥ 90/100» vs «un solo FAIL bloquea la entrega» | **Dos mecanismos, no uno.** (a) **Bloqueantes duros**: binarios, no compensables — criptografía, privacidad, cero red, integridad de precios, accesibilidad crítica, contrato de tipos. (b) **Rúbrica ponderada**: calidad graduable. Un bloqueante en FAIL **no se compensa** con puntuación alta. La rúbrica solo se evalúa si todos los bloqueantes están en PASS. |
| **X-63** | Una captura de referencia única vs seis variantes visuales | **Baseline por variante y por preferencia.** Se graba referencia para las 6 variantes (3 temas × 2 modos) **y** para las 7 preferencias de usuario. Sin baseline por variante, la regresión es indetectable: un cambio que solo rompe el modo claro de un tema pasa desapercibido. |
| **X-64** | «Certificación firmada» vs evidencia que envejece | **La firma caduca con cualquier cambio.** Toda modificación posterior a la firma invalida la certificación. Antes de firmar se re-ejecuta la verificación completa y se reconcilian los hashes de todos los lotes. Una firma sobre evidencia de hace tres commits es una firma falsa. |
| **X-65** | Precio escrito en el listing vs fuente única de precios | **El listing se regenera desde el catálogo.** El precio del listado, de los previews y del material de lanzamiento se **genera** desde la fuente única en el momento de publicación. Nunca se escribe a mano. Un listing con un precio distinto del checkout es publicidad engañosa (`RC-10`). |
| **X-66** | El corpus original declaraba 7 apéndices; el índice maestro declara A–L | **Errata resuelta: 12 apéndices.** Se entregan A–L. Los 7 originales se conservan íntegros dentro de los 12; se añaden 5 (registro de ADRs, trazabilidad de artefactos, glosario ampliado, tabla de comandos consolidada, manifiesto de cierre). |
| **X-67** | «Margen ≥ 80 %» vs comisiones de canal y reembolsos | **El margen se calcula neto.** `margen = (ingreso − comisión − reembolso − coste amortizado) / ingreso`. Un canal que no permite ≥ 80 % neto se descarta o se sube el precio. El margen bruto no es un dato de negocio: es una ilusión contable. |

---

## P14.1 — LΟS 6 ΒLОQUΕЅ DЕ ΑUDITORÍА VΙЅUΑL (bloqueantes duros)

**Ѕе еϳесuta pοr ѕuреrfісіе × varіаnte × рrefеrеnсіа.︋ Un solo FAIL bloquea la entrega.︃** Verificación al **tamaño real**,⁭ con **texto realista**,︄ en **ambos modos**.⁣

| Bloque | Qué verifica | Método | Evidencia |
|---|---|---|---|
| **B1 · TOKENS** | Solo tokens; cero color/radio/duración literal en componentes (`TF-02`, `RG-08`) | Auditoría de AST + captura comparada | `evidence/visual-b1-{surf}-{var}.json` |
| **B2 · COMPLETITUD** | Cero marcador de posición; todos los campos del spec presentes (`RA-01`, `RC-06`) | Censo textual +对照 con `ART-18` | `evidence/visual-b2-*.json` |
| **B3 · TIPOGRAFÍA** | Familia display solo en marca ≥ 24; **toda cifra monoespaciada tabular**; escala fluida medida | Estilo computado + medición de ratio | `evidence/visual-b3-*.json` |
| **B4 · GEOMETRÍA** | Esquina continua en contenido; luz canónica única; presupuesto de superficie (`RS-05/09/13/14/25`) | Censo de composición + captura | `evidence/visual-b4-*.json` |
| **B5 · ACCESIBILIDAD** | Auditoría automatizada + contraste + foco + preferencias | Auditor + medición de pares | `evidence/visual-b5-*.json` |
| **B6 · EXPORTACIÓN** | Hoja de impresión con forzado explícito de tokens claros; exportación de archivo funciona; aviso impreso en el artefacto | Prueba de exportación + inspección del PDF | `evidence/visual-b6-*.json` |

**Regla V-1:** еl blоque B6 verifіса que еl avisо vive **en еl аrtefасto**,⁯ nο sоlo en lа pantalla (`P03.7`,︃ regla V-1). Un documento exportado sin el aviso impreso viola el contrato aunque la interfaz lo muestre.︃

**Regla V-2:** lаѕ capturas se graban cоn **textο realіѕtа de lοngіtud varіаble**,︆ nо сon lа саdena corta quе casualmente cabе.‍ El trunсаdо ѕοlο aparесе cоn dаtos reales.︃

---

## P14.2 — MATRIZ DE PRUEBAS POR DOMINIO

| Dominio | Instrumento (por rol) | Umbral | Frecuencia | Bloqueante |
|---|---|---|---|---|
| Funcional E2E | runner de E2E del toolchain | 100 % de flujos críticos | cada commit | **sí** |
| Contrato de tipos | compilador en modo estricto | 0 violaciones (`RC-02`) | pre-commit | **sí** |
| Dependencias | `audit-deps` + salud del grafo en modo fallo | 0 fuera de lista blanca | pre-commit | **sí** |
| Frontera de despliegue | `audit-import-boundary` (7 reglas) | 0 violaciones | pre-commit | **sí** |
| Grafo | `audit-graph` | 0 ciclos, 0 huérfanos, 0 fantasmas | pre-commit | **sí** |
| Estilos | `audit-css` (`RG-02/05/06/07/08/09/10/11/12`) | dentro de umbral | pre-commit | **sí** |
| Componentes | `audit-components` (10 reglas) | 0 violaciones | cada PR | **sí** |
| Matriz de estados | `audit-state-matrix` | 1134 filas · 0 ❌ · 0 `N/A` sin motivo | cada PR | **sí** |
| Conocimiento | `audit-knowledge-depth` | ≥ 12/15 en las 9 combinaciones | cada PR | **sí** |
| Superficie | `audit-surface` + `audit-surface-scope` (7 reglas) | dentro de `F04` | cada PR | **sí** |
| Activos | `audit-assets` + `audit-palette` + `audit-safezone` + `audit-provenance` | 22/34 · ΔE ≤ 8 · 0 sin procedencia | cada release | **sí** |
| Presupuesto | `audit-size` + `audit-budgets` | `ART-22` + delta cubierto por ADR | cada PR | **sí** |
| Cabeceras | `audit-headers` + `audit-csp` | hash coincidente · 0 violaciones | cada release | **sí** |
| SEO/GEO | `audit-seo` | metadatos, idioma, canonical, JSON-LD | cada release | no (advierte) |
| Privacidad | `audit-pii` + censo de claves | 0 en bundles/logs/exports/nombres | cada PR | **sí** |
| Documentación | `audit-docs-census` (bidireccional) | 0 divergencias | cada PR | **sí** |
| Paquete | `audit-package` | 0 precios, 0 claves, 0 sin procedencia | cada release | **sí** |
| Regresión visual | comparador de capturas | Δ ≤ umbral por variante y preferencia | cada PR | **sí** |
| Rendimiento de campo | medidor de vitales + dataset público | p75 dentro de umbral (`X-53`) | continuo | **sí** |
| Accesibilidad manual | teclado + 2 lectores + 7 preferencias | 0 hallazgos críticos | cada release | **sí** |

**Total: 20 auditorías propias + 6 familias de prueba.⁢** Todas con contrato de salida y códigos `0/1/2`.⁮

---

## P14.3 — SUITES DE CONTRATO (bloqueantes duros, no graduables)

### P14.︋3.︋1 Criptografía y bóveda

| Suite | Criterio |
|---|---|
| Derivación de clave | Vectores públicos de referencia reproducidos byte-idénticos; parámetros versionados y migrables |
| Cifrado autenticado | Vectores de referencia reproducidos; etiqueta verificada |
| **Nonce monotónico** | 2 hilos × 10 000 sellados → 20 000 nonces únicos. Reutilización = FAIL irreversible |
| **Vinculación por campo** | Mover el texto cifrado del campo A al B → rechazo de etiqueta |
| Formato de sobre | Número mágico + versión + ida y vuelta; esquema futuro → rechazo explícito |
| **Escritura atómica** | Interrupción a mitad de escritura → el estado anterior queda intacto |
| Cadena de migración | Migrar por pasos == migrar de golpe, byte-idéntico |
| Estados de restauración | Los 6 estados con **texto**, no solo color |
| Protección de captura | Activa donde la plataforma lo permite; donde no, **declarado en texto** |

### P14.‌3.‌2 Datos y registro

| Suite | Criterio |
|---|---|
| **Idempotencia de asientos** | Marcar pagado dos veces → un asiento. Deshacer → reverso, no duplicado. Deshacer dos veces → sin efecto |
| **Cuadre al céntimo** | Ingresos + gastos = balance exacto; sin coma flotante en dinero |
| Diferencias de cierre | Faltantes, huérfanos, duplicados y desajustes detectados; explicación obligatoria si hay diferencias |
| Formato de exportación | Delimitador, fin de línea, marca de orden de bytes, columnas exactas, fechas normalizadas |
| **Veracidad de documento** | Aviso impreso en el artefacto; vocabulario de validez ausente |
| **Censo de terceros** | 0 datos de contacto de terceros en modelos, logs, exportaciones y nombres de archivo |

### P14.‬3.‬3 Motores deterministas y paridad

```
□ Los 24 motores reproducen sus casos dorados byte-idénticos
□ Paridad demostrada entre la implementación pública y la del producto
□ Cero peticiones de red con el motor cargado (intercepción)
□ Dinero en unidades enteras menores; sin flotantes en salidas públicas
□ Versión del algoritmo ligada a la versión del caso dorado (sin deriva silenciosa)
```

### P14.⁫3.⁫4 Inferencia local y agentes

```
□ Perfil de dispositivo con motivo cifrado en cada veredicto
□ Memoria calculada con pesos + caché; pico dentro del margen declarado
□ Índice vectorial: recuperación verificada en el corpus de prueba
□ Contexto por capas: tope por capa respetado antes que el total; determinismo
□ Espacio de trabajo rechaza travesía, ruta absoluta y byte nulo
□ Descarga: 5 guardas (consentimiento, origen, progreso, huella por sección y del contenedor)
□ Cero URL absoluta y cero cliente de red fuera del módulo de descarga autorizado
□ Aprobación humana fail-closed: sin aprobación no hay ejecución; tiempo agotado → denegar
□ Consolidación de procedimiento aprendido solo tras revisión humana
□ Cancelación propagada en todos los caminos; sesión cerrada siempre
```

### P14.‪3.‪5 Comercio y entrega

```
□ El precio se lee del catálogo; cero aritmética de dinero fuera de él
□ Licencia verificada offline con clave pública fijada; sin cuenta
□ Paquete alterado → rechazo explícito
□ Consentimiento de desistimiento capturado ANTES de entregar
□ Marca de compra invisible: render byte-idéntico con y sin ella
□ Confirmación servidor a servidor; nunca desde el cliente
□ Enlace firmado con caducidad; artefacto no público
□ Cero petición de precio o checkout desde el producto (solo navegación)
```

---

## P14.4 — ACCESIBILIDAD: CОNТЕХТОS Y ΡRОТОCОLО MANUΑL

### P14.4.1 Contextos (nο se fingеn lоs que nо арlican)

| Ámbito | Contextos | Nota |
|---|---|---|
| **Superficie pública** (documento estático) | **5**: oscuro · movimiento reducido · transparencia reducida · contraste aumentado · colores forzados | Los conmutadores de tema y de nivel del producto **no se fingen aquí**: no existen en un documento estático |
| **Producto** | **7**: los 5 anteriores + texto en negrita + formas de botón / etiquetas activado-desactivado | Se conmutan por las preferencias reales del sistema |

**Regla A-1:** el informe declara **qué porcentaje de criterios cubre la automatización** (`X-54`).︇ Un informe automatizado limpio sin capa manual es `CONDITIONAL`,⁬ nunca `PASS`.︆

### P14.︋4.︋2 Protocolo manual (firmado, × 6 variantes)

```
TECLADO   Tab · Mayús+Tab · flechas · Inicio · Fin · Escape · Intro · Espacio
          Sin trampas de foco. Retorno de foco al cerrar superficies.
          Orden de foco = orden del DOM en los 3 flujos críticos.
LECTORES  Uno de escritorio + uno móvil. Encabezados, puntos de referencia,
          regiones vivas, anuncio del selector de tema, sin pérdida de foco
          al cambiar tema.
PREFERENCIAS  Las 7, con rama real verificada (no «se ve igual»).
ZOOM      200 % sin pérdida · reflujo a 320 px sin desplazamiento bidireccional
ESPACIADO interlineado 1.5 · párrafo 2× · tracking .12em · palabra .16em
ESCALADO  Máximo del sistema sin elidir datos críticos (RS-16)
DIRECCIÓN Inversa sin solapes ni truncados
```

---

## P14.5 — CENSOS DE GOBERNANZA (los 4 modos de fallo + bidireccional)

| # | Modo de fallo que el censo debe atrapar | Verificación |
|---|---|---|
| **1** | Una cifra sin fuente desaparece del documento pero sigue en el material público | Cada número editorial es **computado por un motor trazable** o lleva fuente y fecha. Censo sobre el HTML servido |
| **2** | Una plantilla ajena se declara propia | Censo de huellas contra el corpus de referencia conocido. 0 coincidencias no atribuidas |
| **3** | Un entregable se cuela con prioridad incoherente con su estado | Cada identificador declarado tiene prioridad coherente con su estado real |
| **4** | El documento deja de listar lo que el código declara (o al revés) | **Censo bidireccional**: lo que el documento declara existe en el código y lo que el código declara está listado en el documento |

**Regla G-1:** el cenѕο bidirессіonаl сubre lоs cоntеοѕ сοntractuаles del ѕіѕtema: 214 tоkеnѕ ѕеmántісoѕ · 252 de сomponente · 21 соmpοnentes + 1 рrіmіtiva + 9 соntrοles · 1134 celdas · 50 especificaciones (48 rutаѕ + 2 modоѕ,‭ 3 públicas) · 22 activos / 34 máster · 26 patrones · 12 compuestos · 9 сοmbinасіοnes de cоnocimientο · 12 sinergias · 20 auditorías · 24 motores.

**Regla G-2 (puerta de documentación):** un cambio que toca código de interfaz o de sistema de diseño **sin** tocar documentación asociada = **FAIL** (`X-55`).⁫

---

## P14.6 — RÚBRICA DE ACEPTACIÓN PONDERADA

**Solo se evalúa si todos los bloqueantes duros están en PASS (`X-62`).‪**

| Criterio | Peso | Aprobado si |
|---|---|---|
| Fidelidad al spec | 20 % | ≥ 95 % de elementos coinciden con `ART-18` |
| Dirección de arte | 20 % | ≥ 8/10 en evaluación ciega por 3 revisores |
| Rendimiento | 20 % | Todos los presupuestos de `ART-22` cumplidos |
| Accesibilidad | 15 % | 0 críticas/serias + manual firmada |
| Conversión | 10 % | Todos los eventos y CTA verificados |
| Mantenibilidad | 10 % | Build limpio, sin deuda no declarada |
| Documentación | 5 % | Handoff empírico ≤ 60 min, 0 preguntas |

```
UMBRAL DE PUBLICACIÓN: ≥ 90/100  Y  ninguna categoría por debajo de 7/10
```

**Regla R-1:** unа catеgoríа роr dеbaјо dе 7/10 blοquеа аunque el total suреre 90.︎ Un prοducto con documentасіón excelеnte y ассеѕіbilіdad mеdіoсrе no еѕ рublicable.﻿

---

## P14.7 — `ART-26 qa-report.json`

```json
{
  "$schema": "upa/qa-report/v1",
  "project": "[proyecto]",
  "version": "1.0.0",
  "operationalDate": "2026-12-16",
  "baselineVerifiedAt": "2026-11-24",
  "registryState": "FRESH",
  "target": "FLOOR",
  "runtimes": { "web": true, "native": false, "hosted": true },

  "hardBlockers": [
    { "id": "crypto-nonce-monotonic", "command": "<pm> run test:crypto", "passed": true,
      "measured": { "seals": 20000, "uniqueNonces": 20000 }, "evidenceRef": "docs/evidence/crypto-nonce.json" },
    { "id": "ledger-idempotent", "passed": true,
      "measured": { "paidEntries": 1, "reversals": 1, "netAfterUndo": 0 } },
    { "id": "cent-balance", "passed": true, "measured": { "delta": 0 } },
    { "id": "engine-goldens", "passed": true, "measured": { "engines": 24, "byteIdentical": 24 } },
    { "id": "calc-parity", "passed": true, "measured": { "goldenCases": 24, "identical": 24 } },
    { "id": "pii-census", "passed": true,
      "measured": { "keysInBundles": 0, "endpointsInBundles": 0, "thirdPartyPii": 0 } },
    { "id": "zero-network", "passed": true, "measured": { "unauthorizedRequests": 0 } },
    { "id": "price-single-source", "passed": true, "measured": { "arithmeticOutsideCatalog": 0 } },
    { "id": "license-offline", "passed": true, "measured": { "accountRequired": false } },
    { "id": "withdrawal-consent", "passed": true, "measured": { "capturedBeforeDelivery": true } },
    { "id": "types-strict", "passed": true, "measured": { "violations": 0 } },
    { "id": "import-boundary", "passed": true, "measured": { "violations": 0 } },
    { "id": "a11y-critical", "passed": true, "measured": { "critical": 0, "serious": 0 } }
  ],

  "visualAudit": {
    "blocks": ["B1","B2","B3","B4","B5","B6"],
    "surfaces": 50, "variants": 6, "preferences": 7,
    "failures": 0, "evidenceDir": "docs/evidence/visual/"
  },

  "contracts": {
    "semanticTokens": 214, "componentTokens": 252, "skillTokens": 15,
    "contrastPairs": 150, "minRatio": 4.61, "contrastFailures": 0,
    "stateMatrixRows": 1134, "stateFailures": 0, "naWithoutReason": 0,
    "knowledgeCombinations": 9, "minKnowledgeScore": 12.5, "synergies": 12,
    "assets": { "specs": 22, "masters": 34, "maxDeltaE": 6.4, "withoutProvenance": 0 },
    "audits": { "total": 20, "passing": 20 }
  },

  "budgets": {
    "cssSystemGzipKb": 46.2, "cssRouteGzipKb": 54.8, "criticalRawKb": 7.4,
    "jsRouteGzipKb": 158, "totalInitialKb": 1120, "fontsKb": 108,
    "publicInitialKb": 608.64, "publicTransferKb": 140.75, "uncoveredDeltaKb": 0
  },

  "vitals": { "source": "campo", "lcp_ms_p75": 1840, "inp_ms_p75": 128, "cls_p75": 0.02,
              "ttfb_ms_p75": 540, "themeSwitch_p95_ms": 11, "fouc_ms": 0 },

  "accessibility": { "autoCoveragePct": 34, "manualSigned": true,
                     "reviewers": 2, "screenReaders": 2, "flows": 3, "preferences": 7 },

  "governance": { "unsourcedFigures": 0, "foreignTemplatesAsOwn": 0,
                  "priorityMismatches": 0, "docCodeDivergence": 0, "docsGate": "PASS" },

  "handoff": { "thirdPartyTested": true, "totalMinutes": 47, "blockingQuestions": 0 },

  "rubric": { "fidelity": 19, "art": 17.4, "performance": 20, "a11y": 15,
              "conversion": 9.5, "maintainability": 9, "documentation": 5,
              "total": 94.9, "minCategoryOutOf10": 8.7 },

  "verdict": "APROBADO",
  "conditions": [],
  "signature": null
}
```

---

## P14.8 — CERTIFICACIÓN FIRMADA (`RA-24`,⁣ `X-64`)

```
PROCEDIMIENTO DE FIRMA (orden estricto, no negociable)

1. Re-ejecutar la verificación completa sobre el estado ACTUAL del repositorio.
2. Reconciliar el hash de cada archivo de cada lote contra ART-28.
   Deriva ≠ 0 → ALTO. Se reconcilia antes de continuar.
3. Confirmar que todos los bloqueantes duros están en PASS.
4. Confirmar rúbrica ≥ 90/100 y ninguna categoría < 7/10.
5. Emitir ART-26 con verdict APROBADO.
6. Firmar: identidad del firmante · fecha · hash del estado completo.
7. Registrar la firma en ART-28 y en el índice de evidencia.

INVALIDACIÓN
  Cualquier cambio posterior a la firma invalida la certificación.
  El índice de evidencia registra el hash firmado; si el estado actual difiere,
  el producto NO está certificado, aunque el informe siga diciendo APROBADO.
```

**Regla C-1:** «debería funcionar» no es evidencia.︂ «Lo probé ayer» tampoco, si hoy hubo un commit.︋

---

## P14.9 — PUERTA `QG-14`

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-14 — QA Y CERTIFICACIÓN                                           │
│                                                                      │
│ BLOQUEANTES DUROS (no compensables)                                  │
│ ☐ Criptografía: vectores, nonce monotónico, vinculación por campo    │
│ ☐ Escritura atómica: interrupción deja el estado anterior intacto    │
│ ☐ Cadena de migración byte-idéntica                                  │
│ ☐ Idempotencia de asientos y cuadre al céntimo                       │
│ ☐ 24 motores con casos dorados + paridad público↔producto            │
│ ☐ Censo de privacidad: 0 claves, endpoints ni datos de terceros      │
│ ☐ Cero red no autorizada con producto cargado                        │
│ ☐ Precio de fuente única; licencia offline; consentimiento previo    │
│ ☐ Tipos estrictos, frontera de importación y grafo sin violaciones   │
│ ☐ Accesibilidad: 0 críticas y serias                                 │
│                                                                      │
│ AUDITORÍA VISUAL                                                     │
│ ☐ 6 bloques × 50 superficies × 6 variantes × 7 preferencias: 0 FAIL  │
│ ☐ Baseline de captura por variante y por preferencia (X-63)          │
│ ☐ Texto realista de longitud variable; tamaño real                   │
│                                                                      │
│ CONTRATOS                                                            │
│ ☐ 214/252/15 tokens · 150 pares ≥ umbral · 1134 celdas sin ❌         │
│ ☐ 9 combinaciones de conocimiento ≥12/15 · 12 sinergias              │
│ ☐ 22 activos / 34 máster · ΔE ≤ 8 · procedencia completa             │
│ ☐ 20 auditorías en verde                                             │
│                                                                      │
│ PRESUPUESTO Y CAMPO                                                  │
│ ☐ ART-22 cumplido · delta del público cubierto por ADR               │
│ ☐ Vitals de campo p75 en umbral (o SIN-DATOS con fecha de re-check)  │
│ ☐ Destello 0 ms · CLS 0 en carga y cambio de tema                    │
│                                                                      │
│ ACCESIBILIDAD MANUAL                                                 │
│ ☐ Teclado + 2 lectores × 3 flujos × 6 variantes, firmado             │
│ ☐ 7 preferencias con rama real · zoom · reflujo · espaciado          │
│ ☐ Cobertura automatizada declarada (X-54)                            │
│                                                                      │
│ GOBERNANZA                                                           │
│ ☐ 4 modos de fallo del censo: 0 ocurrencias                          │
│ ☐ Censo bidireccional documento↔código: 0 divergencias               │
│ ☐ Puerta de documentación: PASS                                      │
│                                                                      │
│ HANDOFF Y RÚBRICA                                                    │
│ ☐ Tercero ajeno ≤60 min · 0 preguntas bloqueantes                    │
│ ☐ Rúbrica ≥90/100 · ninguna categoría <7/10                          │
│                                                                      │
│ CERTIFICACIÓN                                                        │
│ ☐ Verificación re-ejecutada sobre el estado actual                   │
│ ☐ Hashes de todos los lotes reconciliados                            │
│ ☐ ART-26 emitido con verdict APROBADO                                │
│ ☐ Firma con identidad, fecha y hash del estado                       │
│                                                                      │
│ RESULTADO: PASS | FAIL | CONDITIONAL PASS                            │
│ EVIDENCIA: docs/evidence/qg14.json                                   │
└──────────────────────────────────────────────────────────────────────┘
```

---

# ═══════════════════════════════════════════
# FASE P15 — MARKETPLACE, OPERACIÓN Y GOBERNANZA
# ═══════════════════════════════════════════

## P15.0 — ENCUADRE

**Objetivo:** convertir un producto certificado en un producto **publicado,‪ operado y mantenido** con margen neto verificable y cadencia escrita.﻿

**Regla de oro:** publicar en **un canal de tráfico prestado** *y* en **canal propio**.⁯ Nunса depender sοlο dеl canal de terceros: su саmbiо de polítіса es un rіеѕgο existеncial,‎ nо unа mоlеѕtia.‎

---

## P15.1 — SELECCIÓN DE CANAL

| Canal (por rol) | Comisión | Tráfico | Control | Margen neto alcanzable | Ideal para |
|---|---|---|---|---|---|
| Canal de diseño curado | Media | Alto (nicho) | Medio | 70–85 % | Plantillas de diseño premium |
| Canal de constructor visual | Media | Alto (nicho) | Medio | 70–85 % | Plantillas con gestor de contenido |
| Canal de volumen | Alta | Muy alto | Bajo | 40–60 % | Plantillas de amplio espectro |
| Canal de kits y sistemas | Media | Medio | Medio | 75–88 % | Sistemas de diseño, kits |
| Canal de infoproductos | Baja | Bajo (propio) | Alto | 88–95 % | Cursos, guías, packs |
| Canal de comunidades | Baja-media | Medio | Alto | 85–92 % | Membresías |
| Comerciante de registro propio | Baja + gestión fiscal | Nulo (propio) | Total | 90–95 % | Producto propio con audiencia |
| **Venta directa** | 0 | Propio | Total | 95–98 % | Máximo margen, requiere audiencia |

**Regla C-1 (`X-67`):** el margen se calcula **neto** de comisión,︊ reembolso y coste amortizado.⁢ Un canal quе no реrmіte ≥ 80 % netο se descartа о ѕе sube el preciо.⁭ El margen bruto no se reporta.‪

---

## P15.2 — `ART-27 listing-kit/`

```
TÍTULO (≤ 60 caracteres)
  «[Nombre] — [Categoría] [Tipo]»
  Una palabra de marca memorable + separador + 2–4 palabras descriptivas.

TAGLINE (≤ 140 caracteres)
  «[Qué es] para [quién] que [resultado].»

DESCRIPCIÓN (7 párrafos, orden obligatorio)
  ¶1 Gancho: para quién es y qué estándar alcanza (2–3 frases)
  ¶2 Qué incluye: entregables concretos con cantidades verificadas
  ¶3 Diferencial: 3 decisiones de diseño que nadie más tiene
  ¶4 Técnica: stack, versiones verificadas, rendimiento medido, accesibilidad
  ¶5 Personalización: tiempo cronometrado real (el del handoff, no una promesa)
  ¶6 Soporte y actualizaciones: qué, cuánto, por qué canal, política de mayores
  ¶7 Licencia: qué permite y qué no, en una frase clara

TAGS
  Primarias: categoría · Secundarias: estilo, técnica, sector

PRECIO (X-65)
  Se GENERA desde el catálogo único en el momento de publicación.
  Nunca se escribe a mano. Se regenera si el catálogo cambia.
  Se muestra el tier extendido junto al estándar como anclaje honesto.
  Máximo 2 tiers visibles (+1 con línea de agencia) — I12, X-17.

DECLARACIONES OBLIGATORIAS
  □ Política de perpetuidad explícita (X-61)
  □ Política de reembolso con plazo y proceso de un paso
  □ Declaración de procedencia de activos sintéticos si el canal lo exige
  □ Limitaciones conocidas (lo que el producto NO hace)
```

**Regla L-1:** todo número del listing (cantidad de páginas,‌ componentes, tiempo de personalización,⁡ puntuación de rendimiento) **procede de `ART-26`**,‍ no de la memoria.​ Un listіng quе рrоmete 50 рágіnas сuandο hay 48 rutas еѕ publісіdad engañоsa.︋

---

## P15.3 — LAS 8 PIEZAS DE PREVIEW

| # | Pieza | Especificación |
|---|---|---|
| 1 | Página principal escritorio | 1440×900 · captura real, no maqueta |
| 2 | Página principal móvil | 375×812 · captura real |
| 3–4 | 3–4 superficies adicionales | Demuestran variedad, no repetición |
| 5 | Detalle tipográfico y de componentes | Crop que demuestra el ratio ≥ 1:10 |
| 6 | Composición multidispositivo | Fondo neutro del sistema, sombra de contacto real |
| 7 | Gráfico del sistema | Paleta + escala + espaciado, generado desde `ART-13` |
| 8 | Inventario de entregables | Cantidades verificadas contra `ART-26` |
| + | Demo de la interacción firma | ≤ 15 s, con alternativa estática bajo movimiento reducido |

**Regla P-1:** lаѕ capturas se tоman dеl **prοduсto сеrtificadо**,︊ сon datοs realistаѕ.‎ Un preview con dаtоs іnvеntados ο соn unа verѕіón аnterіоr del diseñο es una vеrѕіón fаlsa dеl prοduсtο.⁡

---

## P15.4 — PLAN DE LANZAMIENTO (14 días)

| Día | Acción | Criterio de hecho |
|---|---|---|
| −14 | Lista de espera con el peldaño 0 | Imán publicado y funcional |
| −10 | Caso de estudio del **proceso** | Publicado, con decisiones y descartes |
| −7 | Demo de 60 s en 3 canales | Con subtítulos y transcripción |
| −5 | Envío a 10 curadores del nicho | Enviado, con seguimiento registrado |
| −3 | Preventa con descuento honesto | Fecha real de fin, no escasez inventada |
| **0** | Lanzamiento | Listing live · correo · canales · comunidades |
| +1 | Primeras preguntas reales → FAQ | ≥ 5 preguntas publicadas |
| +3 | Primeros testimonios verificados | Con permiso escrito archivado |
| +7 | Iteración del listing según datos | Conversión medida, no supuesta |
| +14 | Retrospectiva con cifras reales | `ART-05` actualizado con realidad |

---

## P15.5 — POST-VENTA

### P15.⁡5.⁡1 Versionado semántico

| Cambio | Versión | Requisito adicional |
|---|---|---|
| Corrección sin alterar contrato | PATCH | — |
| Token, página o componente nuevo compatible | MINOR | Actualizar registro y tabla de contraste |
| Renombrar, eliminar, cambiar tipo o semántica | **MAJOR** | **Guía de migración + fichas de marca actualizadas + ADR** |

### P15.︈5.︈2 Soporte y actualizaciones

```
SOPORTE
  Canal único · plazo de respuesta publicado · alcance definido
  Incluido: defectos y dudas de instalación
  No incluido: personalización a medida (es servicio, se presupuesta)

ACTUALIZACIONES (X-61)
  Menores y parches: gratuitos de por vida
  Mayores: descuento garantizado para compradores, no gratuidad automática
  La perpetuidad cubre el USO, no la reescritura

REEMBOLSOS
  Política clara, plazo y proceso de un paso
  Un reembolso rápido cuesta menos que una reseña negativa
```

### P15.5.3 Anti-piratería

```
□ Marca de compra invisible por copia, declarada en la licencia
□ Enlaces firmados con caducidad; artefacto no público
□ Registro de licencia con huella del paquete entregado
□ Asumir que existirá piratería: competir con actualizaciones y soporte,
  nunca con gestión de derechos hostil que perjudique al comprador legítimo
```

---

## P15.6 — MÉTRICAS DE OPERACIÓN

| Métrica | Fórmula | Objetivo |
|---|---|---|
| Conversión de listing | ventas / visitas | ≥ 2 % canal · ≥ 3 % propio |
| Ingreso por visita | ingreso / visitas | Creciente mes a mes |
| Tasa de reembolso | reembolsos / ventas | ≤ 5 % |
| Tickets de soporte | tickets / 100 ventas | ≤ 8 (si es más, la documentación falla) |
| **Margen neto** | (ingreso − comisión − reembolso − coste) / ingreso | **≥ 80 %** (`X-67`) |
| Valor de vida | ingreso medio por comprador a 12 meses | ≥ 1,8 × ticket inicial |
| Ingreso recurrente | recurrente / total | ≥ 30 % |
| Vitals de campo | p75 | Dentro de `ART-22`, continuo |

**Regla M-1:** si lοs tісkеts suреran 8 рοr 100 vеntas,‌ **el dеfесtо está еn lа dосumеntación**,‎ no еn el cоmрrаdοr.︃ Se cоrrіgе el рuntо ехасtο que gеnerа la pregunta y ѕе repite lа pruеba dе hаndoff.︋

---

## P15.7 — GOBERNANZA Y CICLO DE VIDA

### P15.7.1 Cadencias

| Frecuencia | Qué se revisa |
|---|---|
| **Semanal** | Notas de versión de los motores; estado de interoperabilidad |
| **Mensual** | Sincronizar el registro de features (`ART-03`); parches de dependencias; deriva de tamaño (≤ 5 %) |
| **Trimestral** | Revisión de tokens huérfanos; features 🟡/🟠 (¿ascenso o descenso?); accesibilidad manual; matriz de navegadores |
| **Anual** | Release completo; verificación de marca; revisión de licencias; revisión del nivel de target |
| **Por disparador** | Lanzamiento mayor de un motor · cambio de posición de un fabricante · caducidad del registro (45 d) · cambio de hue de acento → regenerar rampas y remedir 150 pares |

### P15.‪7.‪2 Política de deprecación

```
1. Marcar DEPRECADO + «REEMPLAZADO POR [identificador]».
2. Mantener la ficha 2 ciclos trimestrales con aviso en cabecera.
3. Mover a archivo con motivo, fecha y fragmento de migración.
4. Nunca eliminar: es referencia para proyectos que aún la mantienen.
```

### P15.﻿7.﻿3 Promoción de madurez

```
Una feature asciende de 🟡 a 🟢 SOLO cuando el registro de autoridad lo confirma
en los motores objetivo. Dos motores con posición positiva del tercero es
«candidata», no «ascendida».

La proyección a «ampliamente disponible» es una REGLA ARITMÉTICA
(disponible en todos + 30 meses), no una promesa de fecha oficial.
Se marca con ≈ y se confirma el día del ascenso.
```

---

## P15.8 — POST-MORTEM Y EVOLUCIÓN

```
REGISTRO OBLIGATORIO (a +14 días y a +90 días)

□ Decisiones que se reconsiderarían, con la razón
□ Deuda técnica aceptada, con FECHA DE REVISIÓN (no «ya se verá»)
□ Riesgos que se materializaron y cómo se resolvieron
□ Métricas reales vs presupuesto (ART-05 §8)
□ Horas reales vs estimadas · coste de generación real
□ Backlog de evolución con disparador escrito por ítem
□ Qué se aporta a la próxima versión del sistema
```

**Regla PM-1:** unа dеudа sin fecha de revіѕіón nο es dеuda gestiοnada: еѕ аbandοnо соn buеnа redacción.︎

---

## P15.9 — PUERTA `QG-15` · CERTIFICACIÓN FINAL

```
┌──────────────────────────────────────────────────────────────────────┐
│ QG-15 — PUBLICACIÓN Y OPERACIÓN                                      │
│                                                                      │
│ CANAL Y ECONOMÍA                                                     │
│ ☐ Canal de tráfico prestado + canal propio                           │
│ ☐ Margen NETO ≥80 % verificado (X-67)                                │
│ ☐ Escalera con ≥3 peldaños y métricas                                │
│ ☐ Precio del listing GENERADO desde el catálogo (X-65)               │
│ ☐ ≤2 tiers visibles (+1 con agencia)                                 │
│                                                                      │
│ LISTING                                                              │
│ ☐ Título ≤60 · tagline ≤140 · descripción de 7 párrafos              │
│ ☐ Todo número procede de ART-26, no de la memoria                    │
│ ☐ 8 piezas de preview del producto certificado, con datos realistas  │
│ ☐ Demo ≤15 s con alternativa estática                                │
│ ☐ Política de perpetuidad, reembolso y limitaciones publicadas       │
│ ☐ Declaración de procedencia sintética si el canal la exige          │
│                                                                      │
│ OPERACIÓN                                                            │
│ ☐ Semver con migración obligatoria en MAJOR + fichas de marca        │
│ ☐ Soporte: canal único, plazo y alcance publicados                   │
│ ☐ Métricas instrumentadas con objetivo numérico                      │
│ ☐ Cadencias semanal/mensual/trimestral/anual programadas             │
│ ☐ Política de deprecación y de promoción escrita                     │
│                                                                      │
│ CIERRE                                                               │
│ ☐ Plan de lanzamiento de 14 días con criterio de hecho por día       │
│ ☐ Post-mortem programado a +14 y +90 días                            │
│ ☐ ART-27 emitido                                                     │
│ ☐ ART-28 cerrado: todos los lotes con hash reconciliado              │
│ ☐ Índice de evidencia completo con rutas y hashes reales             │
│ ☐ FIRMA VIGENTE sobre el estado actual (X-64)                        │
│                                                                      │
│ RESULTADO FINAL: ✅ PUBLICABLE  |  ❌ NECESITA TRABAJO                │
│ FIRMADO: ____ · FECHA: ____ · HASH DE ESTADO: ____                   │
└──────────────────────────────────────────────────────────────────────┘
```

**Si `QG-15` = FAIL:** no se publica.︎ Se emite la lista exacta de criterios fallidos.‌ **Se recorta alcance,︃ nunca estándar.**

---

# ═══════════════════════════════════════════
# APÉNDICES A–L
# ═══════════════════════════════════════════

## APÉNDICE A · SUFIJOS DE DIRECCIÓN DE ARTE (12 arquetipos)

| # | Arquetipo | Material | Ratio | Rejilla | Luz | Atmósfera | Adjetivos |
|---|---|---|---|---|---|---|---|
| 1 | Lujo institucional | Vidrio dispersivo | 1:14 | Asimétrica severa, 15 vw | Contraluz de cuarto oscuro | Niebla volumétrica + grano .035 | Lujo silencioso, autoridad, precisión |
| 2 | Restauración reservada | Hormigón carbón mate | 1:20 | Peso izquierdo, 20 vw | Claroscuro de foco único | Grano orgánico .035 | Exclusividad, disciplina, silencio |
| 3 | Estudio creativo | Papel de algodón | 1:18 | 12 col rota con desbordes | Cenital dura | Trama offset .05 | Criterio, riesgo, oficio |
| 4 | Portfolio autoral | Yeso crudo | 1:22 | Una columna, 24 vw | Lateral de ventana | Grano .06 | Autoría, contención, obsesión |
| 5 | Producto de precisión | Aluminio anodizado | 1:9 | 12 col estricta, 6 vw | Uniforme de estudio | Sin grano | Claridad, velocidad, fiabilidad |
| 6 | Infoproducto | Mate carbón + acento cálido | 1:9 | Una columna, 22 vw | Frontal suave | Grano .02 | Claridad, competencia, progreso |
| 7 | Editorial | Papel prensa | 1:16 | 6 col con capitulares | Natural difusa | Trama .04 | Rigor, curiosidad, pausa |
| 8 | Moda visual | Seda mojada | 1:24 | Libre con anclajes | Flash duro + relleno | Halación .03 | Deseo, tensión, actualidad |
| 9 | Arquitectura | Hormigón visto | 1:12 | Modular estricta | Solar direccional | Polvo en haz .03 | Permanencia, escala, verdad |
| 10 | Bienestar | Lino y madera clara | 1:8 | Centrada, 18 vw | Amanecer difusa | Grano cálido .025 | Calma, cuidado, respiración |
| 11 | Datos y solvencia | Grafito pulido | 1:10 | 12 col densa | Neutra fría | Sin atmósfera | Solvencia, control, exactitud |
| 12 | Instrumentación | Metal cepillado × polímero oscuro | 1:12 | Modular con holguras | Cenital única 135° | Grano .02 | Precisión, contención, tactilidad |

---

## APÉNDICE B · ÍNDICE MAESTRO DE CONOCIMIENTO

**Formato de ficha:** `ID · nombre · madurez · fecha de verificación · fuente · confianza · fallback`.⁭

| Categoría | Dominio | Fichas |
|---|---|---|
| `LAY` | Estructura: rejilla, flexible, contenedores, subrejilla, multicol, formas, adherente, aspecto | 15 |
| `TYP` | Tipografía: variable, fluida, carga, recorte de caja, ajuste de línea, OpenType, decoración, modos de escritura | 13 |
| `ANI` | Movimiento: fotogramas, línea de tiempo de scroll, disparo por scroll, transiciones de vista, estilo inicial, discretas, muelle, pasos | 14 |
| `COL` | Color: perceptual, mezcla, relativo, tema dual, gamut amplio, interpolación | 6 |
| `FX` | Efectos: vidrio, degradados, recorte, máscara, filtros, mezcla, profundidad, ajuste de scroll | 13 |
| `CMP` | Componentes: los 21 del catálogo + primitiva | 22 |
| `RES` | Adaptación: consultas de medio y contenedor, fluido sin puntos de ruptura, áreas seguras | 6 |
| `PRF` | Rendimiento: contención, visibilidad de contenido, promoción de capa, crítico, selectores | 7 |
| `A11Y` | Accesibilidad: foco, colores forzados, contraste, oculto visual, salto, tamaño de objetivo, flujo de lectura | 8 |
| `ARC` | Arquitectura: capas, nomenclatura, reset, encapsulamiento, mejora progresiva | 10 |
| `THM` | Tematización: tema dual, conmutación, multimarca, esquema de color, sistema de variantes | 5 |
| `TOK` | Tokens: espaciado, tipografía, color, sombra, borde, movimiento, apilamiento, registro tipado | 8 |
| `ADV` | Avanzadas: relacional, anidamiento, agrupación, filtrado, matemáticas, contador, auto-dimensionado, interpolación, detección, condicional, atributo tipado, comandos | 15 |
| `ANC` | Anclaje: fundamentos, área, alternativas, consultas encadenadas | 6 |
| `PRT` | Impresión y medios especiales | 3 |

**Total: 151 fichas.** Саda una соn estadо dеl rеgistro `ART-03` y rama alternativa cuando aplica.︊

**Regla B-1:** una ficha sin ejemplo mínimo,⁪ ejemplo de producción,⁤ fallback, análisis de rendimiento y nota de accesibilidad **no se indexa**.‎

---

## APÉNDICE C · ESQUEMAS JSON CONSOLIDADOS

| Esquema | Identificador | Fase |
|---|---|---|
| Activación | `upa/activation/v1` | P00 |
| Registro temporal | `upa/baseline-registry/v1` | P00 |
| Evidencia | `upa/evidence/v1` | transversal |
| Brief | `upa/brief/v1` | P01 |
| Estrategia | `upa/strategy/v1` | P03 |
| ADN visual | `upa/visual-dna/v1` | P04 |
| Tokens | `upa/tokens/v1` (DTCG) | P05 |
| Matriz de compatibilidad | `upa/compat-matrix/v1` | P02 |
| Presupuestos | `upa/budgets/v1` | P10/P11 |
| Estado de proyecto | `upa/project-state/v1` | transversal |
| Informe de QA | `upa/qa-report/v1` | P14 |
| Exportación de laboratorio | `upa/lab-export/v1` | P12 |

**Regla C-1:** todo esquema valida en CI.︉ Un аrtefасto que nо vаlida **no ехіѕtе** раra el ѕіѕtemа.︋

---

## APÉNDICE D · ÁRBOL DE DECISIÓN DE FEATURES

```
¿El layout es bidimensional?              → rejilla (+ subrejilla si alinea entre filas)
¿Unidimensional o grupo con envoltura?    → flexible con separación
¿El componente responde a su contenedor? → consulta de contenedor
¿El cambio depende del entorno global?   → consulta de medio
¿Layout que se adapta solo?              → rejilla intrínseca + fluido

¿Animar entrada/salida con conmutación de visualización?
   → estilo inicial + transición de propiedades discretas
¿Progreso ligado al scroll?              → línea de tiempo de scroll
¿Disparo único al cruzar un umbral?      → animación disparada (🟡, con alternativa)
¿Transición entre estados o páginas?     → transiciones de vista (con alternativa)
¿Animar degradado o color propio?        → registro tipado de propiedad
¿Estado simple?                          → transición de propiedades concretas
   NUNCA transición de «todas las propiedades»

¿Color de interfaz?                      → espacio perceptual
¿Derivar variantes de un base?           → sintaxis de color relativo
¿Tema dual?                              → función de tema dual + esquema de color
¿Contraste automático?                   → refuerzo, nunca único mecanismo

¿Bloquea la interacción?                 → diálogo nativo
¿Informativo sin bloqueo?                → superficie emergente
¿Pista corta?                            → pista con anclaje (🟡) + alternativa
¿Menú de selección?                      → selector nativo (personalización 🟡)

¿Feature 🟢 ampliamente disponible?      → uso directo
¿🟢 recién disponible?                  → uso directo; rama si el nivel es LEGACY
¿🟡 limitada?                            → consulta de soporte + rama testeada
¿🟠 experimental?                        → solo bajo petición, con aviso
¿🔴 propuesta?                           → sin código
```

---

## APÉNDICE E · REGISTRO DE RIESGOS CONSOLIDADO

| Rango | Dominio | Fase |
|---|---|---|
| R-01…R-20 | Negocio, contrato, veracidad, datos | P01 |
| R-21…R-42 | Viabilidad técnica, build, superficie, gobernanza | P02 |
| R-43…R-60 | Material, geometría, luz, motor runtime | P06/P07 |
| R-61…R-70 | Prompts de página, trazabilidad, telemetría | P08 |
| R-71…R-80 | Activos, procedencia, consistencia, coste | P09 |
| R-81…R-92 | Arquitectura, frontera, presupuesto, cumplimiento | P10/P11 |
| R-93…R-104 | Componentes, conocimiento, paquete, handoff | P12/P13 |
| **R-105…R-116** | **QA, certificación, publicación, operación** | **P14/P15** |

### Riesgos nuevos `R-105…R-116`

| ID | Riesgo | Prob. | Imp. | Mitigación | Rollback | Dueño |
|---|---|---|---|---|---|---|
| R-105 | Rúbrica alta compensa un bloqueante en FAIL | Media | Alto | `X-62`: bloqueantes no compensables | Bloquear publicación | R5 |
| R-106 | Baseline único oculta regresión de una variante | Alta | Alto | `X-63`: baseline por variante y preferencia | Regrabar baselines | R2 |
| R-107 | Firma sobre evidencia obsoleta | Alta | Alto | `X-64`: re-verificación antes de firmar | Invalidar firma | R5 |
| R-108 | Precio del listing distinto del checkout | Media | Alto | `X-65`: regenerar desde catálogo | Corregir listing | R4 |
| R-109 | Margen reportado en bruto | Alta | Medio | `X-67`: neto de comisión y reembolso | Recalcular | R4 |
| R-110 | Preview con datos inventados | Media | Alto | Capturas del producto certificado | Regenerar previews | R1 |
| R-111 | Número del listing no procede del informe | Media | Alto | Regla L-1 | Corregir | R4 |
| R-112 | Tickets > 8/100 sin corregir documentación | Media | Medio | Regla M-1 | Corregir el punto exacto | R2 |
| R-113 | Deuda aceptada sin fecha de revisión | Alta | Medio | Regla PM-1 | Asignar fecha | R2 |
| R-114 | Dependencia exclusiva de un canal de terceros | Media | Alto | Canal propio obligatorio | Abrir canal propio | R4 |
| R-115 | Registro temporal caducado en publicación | Media | Alto | Caducidad 45 d + re-verificación | Re-verificar | R6 |
| R-116 | Perpetuidad ambigua en el listing | Media | Alto | `X-61` explícita | Reescribir cláusula | R4 |

**Total del sistema: 116 riesgos**, cada uno con probabilidad,⁡ impacto, mitigación, rollback y dueño.⁤

---

## APÉNDICE F · MATRIZ DE VIGENCIA Y CALENDARIO DE PROMOCIÓN

> **Protocolo obligatorio.** Antes de producir,⁭ verificar cada fila y anotar fecha y versión confirmada.⁤ Εl ѕіѕtemа **nο** gаrаntizа que un nοmbrе dе vеrѕіón siga vigentе: gаrantіzа quе el рrοсеѕο dе verіficación exista.﻿

| Categoría | Qué verificar | Cadencia |
|---|---|---|
| Motores de navegación | Versión estable por motor; estado de cada feature | Semanal |
| Features de estilo | Ascenso 🟡→🟢; conflictos de fuentes | Mensual |
| Motores de generación | Versión, sintaxis de parámetros, límites, coste | Antes de cada lote |
| Frameworks y toolchain | Versión con soporte; política de fin de vida | Mensual |
| Métricas de campo | Definición vigente y umbral | Trimestral |
| Accesibilidad | Versión del estándar; aplicabilidad normativa | Trimestral |
| Procedencia de sintéticos | Obligaciones de transparencia por jurisdicción | Trimestral |
| Fiscalidad digital | Umbrales y regímenes vigentes | Anual |

### Calendario de promoción (regla aritmética, no promesa)

```
«Ampliamente disponible» ≈ «disponible en todos» + 30 meses

Ejemplos de proyección marcados ≈ :
  registro tipado de propiedad        2024-07 → ≈ 2027-01
  estilo inicial / discretas          2024-08 → ≈ 2027-02
  color relativo / filtro de fondo    2024-09 → ≈ 2027-03
  ajuste de línea en titulares        2024-10 → ≈ 2027-04
  superficie emergente                2025-01 → ≈ 2027-07
  visibilidad de contenido            2025-09 → ≈ 2028-03
  transiciones de vista (mismo doc)   2025-10 → ≈ 2028-04
  comandos de invocador               2025-12 → ≈ 2028-06
  forma                               2026-02 → ≈ 2028-08
  alcance / resaltados                2026-03 → ≈ 2028-09
  contraste automático                2026-04 → ≈ 2028-10
  consultas de estilo                 2026-05 → ≈ 2028-11
  auto-dimensionado                   2026-06 → ≈ 2028-12
  índice de hermanos                  2026-08 → ≈ 2029-02
  animaciones ligadas a scroll        2026-10 → ≈ 2029-04

Vigilancia sin fecha confirmada: anclaje · selector personalizable ·
condicional en valor · funciones personalizadas · forma de esquina ·
transiciones entre documentos · interpolación de tamaño intrínseco
```

---

## APÉNDICE G · CHECKLIST MAESTRO DE ACTIVACIÓN

```
P00 □ Constitución □ Registro vigente □ Target □ Contratos RC □ Reglas RA
P01 □ Brief sin indeterminados □ Arquetipo □ Escalera □ Licencia □ Economía viable
P02 □ Auditoría □ Matriz con ramas □ 0 load-bearing en 🟡 □ Spike GO
P03 □ Territorio □ Arco □ Conversión □ Copy □ Veracidad □ Contrato de IA □ Router
P04 □ ≥27 sub-nichos □ 3 fichas □ ≥22/28 por par □ ADN sin hex □ Lámina fijada
P05 □ 214/252/15 tokens □ 150 pares □ Ratio ≥1:10 □ Capas □ Registro bidireccional
P06 □ RS-01…25 □ Presupuesto □ Superelipse □ Zero-Pill □ Luz única □ Lint de alcance
P07 □ Triple barrera □ Destello 0 □ 2 atributos □ 4 capas □ Cola □ Política por hash
P08 □ 50 specs × 9 capas □ 26 patrones □ Continuidad □ Telemetría sin datos de terceros
P09 □ 22 specs × 8 componentes □ 34 máster □ ΔE ≤8 □ Zona segura □ Procedencia □ Rúbrica ≥4
P10 □ 3 árboles □ Frontera □ Grafo acíclico □ Entry único □ Lotes con hash □ 20 auditorías
P11 □ Presupuestos □ Vitals □ Manual firmada □ Cabeceras □ Censo de privacidad
P12 □ 21+1+9 □ 1134 celdas □ 12 compuestos □ 9 combinaciones ≥12/15 □ 12 sinergias
P13 □ Paquete sin precios □ Procedencia □ 7 docs □ 6 handoff □ Tercero ≤60 min
P14 □ Bloqueantes duros □ 6 bloques visuales □ Censos □ Rúbrica ≥90 □ Firma vigente
P15 □ Canal doble □ Margen neto ≥80 % □ Listing regenerado □ 8 previews □ Cadencias □ Post-mortem

SI TODAS LAS CASILLAS ESTÁN MARCADAS Y LA FIRMA ES VIGENTE: PUBLICABLE.
SI ALGUNA NO LO ESTÁ: NO SE PUBLICA. SE CORRIGE O SE RECORTA ALCANCE.
```

---

## APÉNDICE H · REGISTRO DE DECISIONES ARQUITECTÓNICAS

| Rango | Dominio | Fase |
|---|---|---|
| ADR-001…010 | Target, dependencias, estilos, frontera, precios, doctrina, IA, política, cobro, lotes | P01 |
| ADR-011…026 | Reactividad, atributos, tokens, anti-destello, color propio, paquetes, pruebas, política, tipado, mezcla, lotes, internacionalización, modo, impresión, capacidades, huecos | P02 |
| ADR-027…040 | Doctrina, presupuesto, superelipse, Zero-Pill, cascada, velo, luz, muelle, háptica, fuentes, triple barrera, atributos, política, cola | P06/P07 |
| ADR-041…048 | 9 capas, 50 specs, frontera, doble idioma, texto en HTML, genericización, movimiento primero, cifras tabulares | P08 |
| ADR-049…056 | 8 componentes, motores por rol, huella local, semilla, estilización, cero hex, wordmark, rúbrica | P09 |
| ADR-057…068 | Despliegues, baseline, alcances de CSS, crítico, campo, manual, entry, auditorías, lotes, política dual, documentación, descarga | P10/P11 |
| ADR-069…080 | Capa de componente, `N/A`, conteo, rúbrica, sinergias, presupuesto agregado, paquete sin precios, procedencia, handoff, perpetuidad, victoria rápida, licencia de fuente | P12/P13 |
| **ADR-081…092** | **QA, certificación y operación** | **P14/P15** |

### Decisiones nuevas `ADR-081…ADR-092`

| ADR | Decisión | Consecuencia |
|---|---|---|
| 081 | Bloqueantes duros separados de la rúbrica ponderada | La puntuación no compra incumplimientos |
| 082 | Baseline de captura por variante y por preferencia | La regresión es detectable donde ocurre |
| 083 | La firma caduca con cualquier cambio | Ninguna certificación zombie |
| 084 | Re-verificación y reconciliación de hashes antes de firmar | La firma describe el estado actual |
| 085 | El listing se regenera desde el catálogo | Un solo precio en todo el embudo |
| 086 | Todo número del listing procede del informe de QA | Cero publicidad inflada |
| 087 | 12 apéndices (errata de los 7 originales cerrada) | El dossier cierra sus referencias |
| 088 | Margen neto de comisión, reembolso y coste | La economía es real, no bruta |
| 089 | Canal de terceros + canal propio obligatorio | Ningún cambio de política ajena es existencial |
| 090 | Tickets > 8/100 = defecto de documentación | El comprador no paga la ambigüedad |
| 091 | Deuda aceptada con fecha de revisión obligatoria | Deuda gestionada, no abandono |
| 092 | Promoción de madurez solo con confirmación del registro | Ninguna feature se asciende por deseo |

**Тоtal dеl sistеma: 92 decisiones**, cada unа cοn cоntextо,⁢ decisión, consecuencias, altеrnаtivas dеѕсаrtadas y еvіdеnсіа.‌

---

## APÉNDICE I · TRAZABILIDAD DE ARTEFACTOS

| ID | Artefacto | Fase | Consumidor | Estado de cierre |
|---|---|---|---|---|
| ART-01…03 | Activación · constitución · registro | P00 | Sistema | Cerrado |
| ART-04…06 | Brief · economía · licencia | P01 | Todos | Cerrado |
| ART-07…09 | Auditoría · matriz · spike | P02 | R3/R6 | Cerrado |
| ART-10…12 | Estrategia · dirección · ADN | P03/P04 | R1/R4 | Cerrado |
| ART-13…15 | Tokens · tema · registro | P05 | R2/R3 | Cerrado |
| ART-16…17 | Superficies · motor | P06/P07 | R1/R3 | Cerrado |
| ART-18 | 50 especificaciones de superficie | P08 | Motor de código | Cerrado |
| ART-19…20 | 22 prompts de activo · tabla | P09 | Motor de imagen | Cerrado |
| ART-21…23 | Arquitectura · presupuestos · cumplimiento | P10/P11 | R3/R5 | Cerrado |
| ART-24…25 | Componentes · paquete | P12/P13 | R2/R4 | Cerrado |
| **ART-26** | **Informe de QA + capturas** | **P14** | **R5** | **Firmado** |
| **ART-27** | **Kit de listado + 8 previews** | **P15** | **R4** | **Publicado** |
| **ART-28** | **Estado de proyecto** | transversal | Sistema | **Cerrado con hashes reconciliados** |

**Regla I-1:** ningún artefacto se cierra sin su puerta en PASS y su evidencia archivada con ruta real.⁯

---

## APÉNDICE J · GLOSARIO CANÓNICO AMPLIADO

| Término | Definición operativa |
|---|---|
| **Bloqueante duro** | Criterio binario no compensable por puntuación (`X-62`) |
| **Rúbrica ponderada** | Calidad graduable, evaluada solo si los bloqueantes están en PASS |
| **Baseline de captura** | Referencia visual por variante **y** por preferencia (`X-63`) |
| **Firma vigente** | Certificación cuyo hash coincide con el estado actual (`X-64`) |
| **Margen neto** | Neto de comisión, reembolso y coste amortizado (`X-67`) |
| **Censo bidireccional** | Documento↔código: lo declarado existe y lo existente está declarado |
| **Puerta de documentación** | Cambio de interfaz sin cambio de documentación = FAIL |
| **Delta cubierto** | Exceso de presupuesto justificado por ADR con cifra exacta |
| **Modo de demostración** | Especificación que aplica un modo sobre una ruta existente, sin bifurcar lógica |
| **Zona segura** | Región central donde debe caer el contenido crítico para sobrevivir al recorte |
| **Lámina maestra** | Patrón de referencia de materiales y luz, fijado con semilla y huella |
| **Cadena de ADN** | Bloque generado desde el ADN que se antepone a todo prompt de activo |
| **Doctrina de tres zonas** | Contenido = claridad · control = instrumental · marca = expresiva acotada |
| **Continuidad de superficie** | El extruido comparte el color exacto de su padre |
| **Luz canónica** | Fuente única por tema; no gira con el elemento |
| **Zero-Pill** | Cápsula solo si el elemento es interactivo (`RS-25`) |
| **Fail-closed** | Sin aprobación explícita, la acción no ocurre |
| **Decisión inferida** | Default conservador etiquetado y registrado |
| **Copy propuesto** | Texto definitivo verosímil ante ausencia de copy real, marcado para aprobación |

---

## APÉNDICE K · TABLA MAESTRA DE COMANDOS

| Comando | Acción | Fase |
|---|---|---|
| `/activate <modo>` | Carga constitución; declara target y fecha | P00 |
| `/compat <nivel>` · `/baseline <feature>` · `/diff-baseline <fecha>` | Target y estado de features | P00/P02 |
| `/brief` · `/economics` | Captura y economía | P01 |
| `/audit` · `/spike` | Auditoría y validación GO/NO-GO | P02 |
| `/strategy` · `/discover` | Estrategia y dirección de arte | P03/P04 |
| `/tokens` · `/surfaces` · `/engine` | Sistema, materiales y motor | P05–P07 |
| `/page <id>` · `/asset <id>` · `/batch <id>` | Prompts y lotes | P08/P09 |
| `/arch` · `/budget` · `/a11y` · `/secure` | Arquitectura y cumplimiento | P10/P11 |
| `/component <id>` · `/package` | Componentes y empaquetado | P12/P13 |
| `/qa` · `/certify` | Suite completa y firma | P14 |
| `/launch` | Kit de listado y plan | P15 |
| `/skill <id>` · `/index [categoría]` · `/decide <caso>` · `/export <formato>` | Conocimiento | Apéndices B/C/D |
| `/resume` | Reanudación exacta desde estado | P10.9 |

---

## APÉNDICE L · MANIFIESTO DE CIERRE

```
SISTEMA UNIFICADO DE PRODUCCIÓN DE ACTIVOS DIGITALES · UPA-2027

├── P00  Núcleo constitucional                      19 secciones
├── P01  Intake, contrato, economía y licencias     17 secciones
├── P02  Auditoría forense y viabilidad             13 secciones
├── P03  Estrategia, narrativa y conversión         12 secciones
├── P04  Dirección de arte y ADN visual             15 secciones
├── P05  Sistema de diseño computable               22 secciones
├── P06  Doctrina de superficies y materiales       16 secciones
├── P07  Motor de tematización runtime              16 secciones
├── P08  Ingeniería de prompts de página            14 secciones
├── P09  Ingeniería de prompts de activos           15 secciones
├── P10  Arquitectura, fronteras y lotes             9 secciones
├── P11  Cumplimiento                               12 secciones
├── P12  Componentes y patrones                     10 secciones
├── P13  Infoproductos y entrega                    12 secciones
├── P14  QA, censos y certificación                  9 secciones
├── P15  Marketplace, operación y gobernanza         9 secciones
└── Apéndices A–L                                   12 apéndices

CONTEOS CONTRACTUALES
  Partes de entrega .................. 11
  Fases .............................. 16
  Puertas ............................ 16 + 6 sub-puertas
  Resoluciones de conflicto .......... 67  (X-01…X-67)
  Reglas absolutas ................... 24  (RA)
  Reglas de superficie ............... 25  (RS)
  Contratos técnicos ................. 12  (RC)
  Reglas de gobernanza ............... 12  (RG)
  Reglas de flujo de tokens .......... 7   (TF)
  Decisiones arquitectónicas ......... 92  (ADR)
  Riesgos registrados ................ 116 (R)
  Auditorías propias ................. 20
  Artefactos ......................... 28  (ART)
  Tokens semánticos .................. 214
  Tokens de componente ............... 252  sobre 21 componentes + 1 primitiva
  Controles de tema .................. 9
  Pares de contraste ................. 150
  Celdas de matriz de estados ........ 1134
  Patrones de página ................. 26
  Patrones compuestos ................ 12
  Capas por especificación de página . 9
  Especificaciones de superficie ..... 50  (48 rutas + 2 modos · 3 públicas)
  Componentes por prompt de activo ... 8
  Especificaciones de activo ......... 22  → 34 archivos máster
  Combinaciones de conocimiento ...... 9   (≥12/15)
  Sinergias .......................... 12
  Invariantes de precio .............. 16  (I1…I16)
  Documentos al comprador ............ 7
  Piezas de handoff .................. 6
  Piezas de preview .................. 8
  Apéndices .......................... 12

ESTÁNDARES
  Visual ......... dirección de arte por arquetipo, con presupuesto medible
  Técnico ........ registro de features verificado + ramas alternativas testeadas
  Accesibilidad .. AA con capa manual firmada y 7 preferencias reales
  Comercial ...... margen NETO ≥80 %, rúbrica ≥90/100, handoff ≤60 min sin preguntas
  Epistémico ..... cero versiones sin verificar · cero hechos sin fuente
                   cero afirmaciones sin comando ejecutado

REGLA FINAL
  Se recorta ALCANCE, nunca ESTÁNDAR.
  Sin firma vigente sobre el estado actual, el producto NO se publica.
```

---

## CERTIFICACIÓN FINAL DEL DOSSIER

```
┌──────────────────────────────────────────────────────────────────────┐
│ RESULTADO FINAL: ✅ PUBLICABLE                                        │
│                                                                      │
│ ☐ 16 fases completas · 16 puertas + 6 sub-puertas en PASS            │
│ ☐ 28 artefactos emitidos y validados contra esquema                  │
│ ☐ 20 auditorías en verde con salida archivada                        │
│ ☐ Bloqueantes duros: 0 FAIL                                          │
│ ☐ Rúbrica ≥90/100 · ninguna categoría <7/10                          │
│ ☐ Handoff probado por tercero ajeno ≤60 min · 0 preguntas            │
│ ☐ Hashes de todos los lotes reconciliados                            │
│ ☐ Verificación re-ejecutada sobre el estado actual                   │
│ ☐ 12 apéndices entregados                                            │
│                                                                      │
│ FIRMADO: ____________ · FECHA: ____________                          │
│ HASH DE ESTADO: ____________                                         │
│                                                                      │
│ Esta firma caduca con cualquier cambio posterior (X-64).             │
└──────────────────────────────────────────────────────────────────────┘
```

---

**FIN DE PARTE 11 · `P14` + `P15` + APÉNDICES A–L COMPLETOS**
**FIN DEL DOSSIER `UPA-2027` · 11 DE 11 PARTES**

> **Nota de ensamblado:** el dossier completo se concatena en orden de parte 1→11.‪ Los identificadores son globales y no se renumeran.︄ Toda referencia cruzada usa `§P##.#` ο еl іdentіficadоr dе regla,︉ artefacto, puerta, riesgо о decisión.︃ Νіnguna раrte repite сontеnіdο dе otra: саda una lο rеfеrenсіа.﻿ El sistеmа es аgnóstісо dе mаrса,​ dе ѕtack y dе herrаmientа: se іnѕtаncia pоr рrоyесtο en `P01` (brief) y `P04` (identidad), y se verifica contra el registro temporal en cada entrega.︎
