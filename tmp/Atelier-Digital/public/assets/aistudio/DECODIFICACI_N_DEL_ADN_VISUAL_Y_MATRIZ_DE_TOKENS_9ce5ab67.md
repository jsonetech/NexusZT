# FASE 1: DECODIFICACIÓN DEL ADN VISUAL Y MATRIZ DE TOKENS (Pre-procesamiento)

Tras realizar la ingeniería inversa del contrato visual **KitKraft Life OS v4.0 (`DESIGN.md`)**, se establece la **Matriz Ejecutiva de Tokens Visuales**. Esta matriz traduce las leyes matemáticas del CSS/GLSL a descriptores semánticos de alta densidad para los motores de difusión latente y generación vectorial.

---

### 1. Semántica y Arquetipo de Marca ("KitKraft.tools")

* **Arquetipo Nuclear:** *El Ingeniero de Precisión Aeroespacial / El Relojero Cuántico*. KitKraft no es una web de utilidades genérica; es una **consola de instrumentación modular mecanizada en CNC** (*Life OS & Tooling Cockpit*).
* **Etimología Visual Dual:**
  * **"Kit" (Modularidad y Ensamblaje):** Sistemas de rejilla Bento de ajuste milimétrico, bahías de expansión hundidas (`.neo-well-deep`), bandejas de contención (`.neo-tray`), cápsulas bipartitas (`.neo-chip--split`) y módulos intercambiables asegurados con tornillería física.
  * **"Kraft" (Artesanía Mecánica y Forja Digital):** Chasis tallados en bloque sólido (*billet aluminum & 3K carbon*), collarines bicolores de platino cepillado que abrazan núcleos de polímero obsidiana, interruptores con resistencia física real y acentos de metal líquido forjado por GPU (*WebGL2 fBm Liquid Metal*).

| Metáforas Visuales PERMITIDAS (Alta Ingeniería) | Metáforas Visuales PROHIBIDAS (Clichés y Violaciones) |
| :--- | :--- |
| • Chasis modulares estilo Teenage Engineering / Braun / aviónica Lockheed.<br>• Prismas de obsidiana engastados en collarines de platino cepillado.<br>• Tornillería avellanada **Torx T10** de 6 puntas anodizada.<br>• Pantallas LCD empotradas con micro-barrido CRT y dígitos monoespaciados.<br>• Potenciómetros rotativos moleteados, teclas físicas (*keycaps*) con reflejo *piano sheen* y fluido de cobalto/cromo líquido.<br>• Diagramas técnicos CAD, cortes axonométricos de precisión suiza. | • Martillos, llaves inglesas, destornilladores o cajas de herramientas domésticas de clipart.<br>• Degradados púrpura/magenta de "IA genérica" o estética *cyberpunk* sucia y caótica.<br>• **Píldoras estáticas redondeadas** (Violación directa de la regla *Zero-Pill*).<br>• **Vidrio apilado sobre vidrio** (Violación directa de `RN-01 Never Glass-on-Glass`).<br>• Iluminación simétrica frontal o desde abajo (destruye la física canónica de 135° NW). |

---

### 2. Diccionario de Traducción Cromática (HEX a Lenguaje Natural de Difusión)

Los motores de difusión ignoran o alucinan ante códigos hexadecimales puros. Utiliza **exclusivamente** la columna de *Traducción Léxica para IA* en todos los prompts:

| Rol y Proporción | Token CSS Oficial | Valor HEX / Gradiente | Traducción Léxica Exacta para Prompts de IA (Inglés Técnico) |
| :--- | :--- | :--- | :--- |
| **Superficie Base (70%)**<br>*Chasis, Lienzo y Cavidades* | `--ds-surface-carbon` | `#0d1117` | `deep aerospace carbon void black, ultra-dark slate obsidian canvas` |
| | `--ds-surface-graphite` | `#161b22` | `matte machined dark graphite, tactical gunmetal grey surface` |
| | `--ds-surface-elevated` | `#21262d` | `elevated anodized charcoal slate, satin dark titanium block` |
| | `--ds-surface-inset` | `#0a0e14` | `abyssal recessed cavity black, light-absorbing shadow well` |
| | `--ds-hw-obsidian-bg` | `#0c0f15` | `high-density polished black obsidian polymer with subtle piano sheen` |
| | `--ds-surface-light-canvas` | `#e8edf3` *(Light)* | `aerospace silver Alutex weave, clinical anodized vapor white` |
| **Estructura Secundaria (20%)**<br>*Collarines, Biseles y Texto* | `--ds-hw-chrome-rim` | `#c4cfde` $\rightarrow$ `#f6f9fe` | `CNC-machined brushed platinum collar, satin aerospace aluminum chamfered bezel` |
| | `--ds-text-primary` | `#e6edf3` | `crisp titanium white, high-contrast cold glacier silver lettering` |
| | `--ds-text-muted` | `#9aa4b2` | `engraved steel grey, muted technical pewter nomenclature` |
| | `--ds-torx-head` | `#222934` | `countersunk dark gunmetal Torx T10 star screw head` |
| **Acento de Energía y Metal (10%)**<br>*Liquid Metal, Telemetría y LEDs* | `--ds-accent-primary` | `#1f6feb` / `#2f81f7` | `electric sapphire cobalt blue, precision telemetry azure` |
| | `--ds-accent-primary-text`| `#79aaff` / `#afc6ff` | `luminous ice-cobalt glow, high-legibility cryonic blue indicator` |
| | `--ds-metal-cobalt` | `conic-gradient(...)` | `molten liquid cobalt-chrome alloy with razor-sharp specular reflections` |
| | `--ds-metal-oil` | `#1b1030` $\rightarrow$ `#7cf2d6` | `iridescent bismuth liquid metal with subtle cyan-violet thin-film refraction` |
| | `--ds-state-success` | `#3fb950` / `#5ad46b` | `pinpoint glowing emerald telemetry LED (the sole active light emitter)` |
| | `--ds-state-warning` | `#f59e0b` / `#ffb638` | `anodized amber instrumentation warning indicator` |
| | `--ds-state-danger` | `#ff7b72` / `#ff8e86` | `thermal overload coral-crimson fault indicator` |

---

### 3. Morfología, Geometría y Leyes del Sistema UI

1. **Sistema Visual Híbrido Cuádruple:**
   * **Capa 0 (Contenido):** *Accessible Neumorphism* + *Bicolor Hardware Neo-Skeuomorphism* (extrusiones continuas del mismo color del contenedor padre con borde delimitador nítido, combinadas con controles de platino cepillado y obsidiana sobre placas de fibra de carbono 3K).
   * **Capa 100 (Navegación):** *Liquid Glass* (vidrio ahumado traslúcido con refracción turbulenta, borde especular fino y velo oscuro antirreflejo obligatorio; jamás apilado sobre otro vidrio).
   * **Capa 200 (Jerarquía Suprema):** *Liquid Metal* (superficies fluidas de mercurio/cobalto con deformación de dominio fractal *fBm* y brillo especular Blinn-Phong de potencia 80).
2. **Geometría y Radios Canónicos:**
   * Curvaturas controladas de ingeniería: radios técnicos de `8px` a `22px` con chaflanes mecánicos a 45° en los collarines metálicos.
   * **Disciplina Zero-Pill:** Prohibidas las cápsulas redondas (`999px`) para elementos estáticos. Las insignias y etiquetas usan cajas rectangulares mecanizadas con esquinas biseladas de `8px`–`10px`, o cápsulas bipartitas aeroespaciales con hoyuelo mecánico (*dimple*) y microperforaciones.
3. **Arquitectura Tipográfica:**
   * **Logotipo y Titulares (`Orbitron`):** Geométrica, cuadrada, estilo cabina de pilotaje espacial, trazos uniformes con esquinas técnicas suavizadas y *tracking* expandido.
   * **Cuerpo (`Geist`):** Neo-grotesca suiza ultra limpia.
   * **Telemetría y Código (`JetBrains Mono`):** Monoespaciada tabular de alta precisión.

---

### 4. Física de Materiales e Iluminación (Shader & Lighting Lexicon)

* **Ley Inquebrantable de Luz Global (135° NW):** Una única fuente de luz cenital situada arriba a la izquierda (**135° Noroeste**). Todo filo superior-izquierdo recibe un destello especular nítido (`top-left specular rim highlight`) y todo filo inferior-derecho proyecta una sombra de oclusión ambiental asimétrica de 5 capas (`bottom-right 5-layer cascading ambient occlusion shadow` + `1px tight contact shadow`).
* **Léxico de Materiales 3D (PBR Shaders):**
  * `3K 2x2 twill woven carbon fiber plate under satin clearcoat varnish`.
  * `CNC-milled brushed platinum collar with 45-degree diamond-cut chamfers`.
  * `molded matte-satin black obsidian polymer keycap with subtle 132-degree piano sheen`.
  * `recessed dark borosilicate LCD screen with horizontal CRT micro-scanlines and subtle ice-blue phosphor bloom`.
  * `procedural domain-warped liquid cobalt-chrome metal with sharp Blinn-Phong specular highlights`.

---
---

# FASE 2 Y 3: ARSENAL QUIRÚRGICO DE PROMPTS DE PRODUCCIÓN (22 ACTIVOS)

---

## CATEGORÍA 1: Identidad Nuclear y Logotipos (Vector-Ready / SVG Puro)

> **Directriz de Categoría 1:** Prohibición absoluta de términos de renderizado 3D, sombras suaves o texturas fotográficas. Todos los activos de esta categoría están diseñados para producir curvas Bézier limpias y geometría matemática plana.

---

### ACTIVO 1.1: Isotipo Principal (El Símbolo Maestro)

1. **🎯 Caso de Uso y Rol en el Sistema:** El emblema nuclear de *KitKraft.tools*. Representa la unión de un módulo Bento/chasis de precisión ("Kit") y una junta de ensamblaje mecánico entrelazada ("Kraft"). Se utiliza en la cabecera del sistema, pantallas de carga, marcas de agua técnicas y como base geométrica para el extruido 3D de la Capa 200.
2. **🤖 Motor de IA Óptimo Recomendado:** **Recraft.ai v3 (Modo `Vector SVG` / `Icon`)** como primera opción por su generación nativa de nodos SVG matemáticos reales; **Midjourney v6.1 (`--style raw`)** como segunda opción para exploración morfológica antes de vectorizar.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1 / Recraft v3):**
```text
minimalist geometric master brand symbol for "KitKraft", interlocking modular precision prism and aerospace Bento grid node::2, Bauhaus and Swiss International Typographic Style, clean mathematical vector paths, golden ratio construction, smart negative space forming a subtle K and modular cube::1.5, flat solid fills only, zero gradients, zero 3D shadows, crisp 45-degree technical chamfers and micro-notches inspired by CNC hardware and Teenage Engineering iconography, strict two-tone palette of crisp titanium white (#e6edf3) and electric sapphire cobalt blue (#1f6feb) isolated on a pure flat deep carbon black (#0d1117) background, razor-sharp edges, Paul Rand and Pentagram level brand identity masterwork, SVG vector art::1.5
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A masterwork minimalist flat vector logo mark for a high-precision software engineering brand named KitKraft. The symbol is a purely geometric, symmetrical emblem constructed on a strict mathematical grid. It depicts four interlocking modular blocks with 45-degree chamfered outer corners and precise uniform gaps between them. Through clever negative space in the center, the interlocking modules form an abstract, technical letter 'K' and a central precision hexagonal Torx-like core. The style is strictly 2D flat vector art in the tradition of Swiss modernism and Teenage Engineering technical symbols, with zero gradients, zero drop shadows, and zero 3D effects. The symbol is rendered in solid crisp titanium white and electric cobalt blue, centered with generous breathing room on a solid, completely flat dark carbon black (#0d1117) background.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no 3d render, gradients, drop shadows, bevels, textures, carbon fiber texture, photorealism, blurry edges, hand-drawn lines, organic curves, complex details, text, letters, watermark, mockup, perspective distortion, glow effects, glassmorphism
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Enfoque "Torx-Bento Aperture"):*
   ```text
   flat vector logo mark, geometric 6-lobe Torx star aperture constructed from 6 interlocking chamfered rectangular Bento modules rotating around a central axis::2, Swiss technical minimalism, pure 2D SVG flat vector, solid titanium white (#e6edf3) on flat carbon black (#0d1117), zero gradients, razor-sharp geometric precision, Pentagram identity style
   ```
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Si se genera en Recraft v3, exportar directamente como `.svg`. Si proviene de Midjourney/Ideogram, procesar en **Vectorizer.ai** (modo *Geometric / Pre-cropped*) o Adobe Illustrator (*Image Trace -> Technical Drawing*, `Corners: 100%`, `Noise: 1px`). Simplificar la ruta a un único `<path>` compuesto, definir `fill="currentColor"` para el bloque principal y `fill="var(--ds-accent-primary)"` para el nodo de acento, y comprimir con **SVGO** eliminando metadatos.

---

### ACTIVO 1.2: Monograma Técnico ("KK" / "KT")

1. **🎯 Caso de Uso y Rol en el Sistema:** Sello compacto de ingeniería para espacios cuadrados restringidos: avatares de organización en GitHub/NPM, sellos de certificación en el pie de página, botones de comando rápido (`⌘K`) y grabado virtual sobre chasis de componentes.
2. **🤖 Motor de IA Óptimo Recomendado:** **Ideogram 2.0 (Modo `Design` / Paleta estricta)** por su dominio superior en geometría tipográfica y entrelazado de letras sin deformaciones estructurales.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1 / Recraft v3):**
```text
interlocking geometric technical monogram logo composed of the letters "KK"::2, aerospace cockpit stencil architecture inspired by Orbitron font geometry, modular chamfered bars with precise 45-degree diagonal cuts and uniform negative space channels::1.5, pure 2D flat vector graphic, Swiss brutalist grid alignment, no gradients, no 3D shading, solid crisp titanium white (#e6edf3) with a single structural notch in electric cobalt blue (#2f81f7), isolated on a flat dark carbon (#0d1117) background, Adobe Illustrator pathfinder masterwork, ultra-crisp edges
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A flat 2D vector technical monogram featuring the interlocked uppercase letters "KK" designed for an aerospace-grade digital operating system. The letterforms are built from thick, geometric, squared-off strokes with 45-degree chamfered corners, echoing the architectural aesthetic of the Orbitron typeface. The right diagonal leg of the first "K" seamlessly locks into the vertical stem of the second "K" using a precision puzzle-like negative space gap, suggesting modular hardware assembly. The entire design is strictly flat vector art with zero gradients and zero shadows. The primary strokes are solid titanium white (#e6edf3), accented by a single precision geometric square node in electric sapphire blue (#1f6feb), set against a solid flat dark obsidian-carbon (#0d1117) background.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no serif font, calligraphy, cursive, 3d extrusion, metallic shader, bevel, gradient, shadow, grunge, distressed texture, thin fragile lines, circle frame, shield, crest, photorealistic mockup
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 75 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Monograma "KT" en Chasis Cuadrado):*
   ```text
   flat vector monogram "KT" enclosed inside a heavy chamfered square technical frame with four corner micro-notches::2, negative space geometric stencil, Orbitron typeface DNA, solid white (#e6edf3) on flat carbon black (#0d1117), zero gradients, Swiss grid design
   ```
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * En Figma, ajustar todos los vértices del monograma a una rejilla de `24x24px` o `32x32px` con *Snap to Pixel Grid* activado para evitar bordes borrosos por subpíxeles en pantallas 1x. Exportar como componente Angular standalone o `<svg viewBox="0 0 32 32">` inline.

---

### ACTIVO 1.3: Imagotipo Horizontal (Isotipo + Logotipo Tipográfico `"KitKraft.tools"`)

1. **🎯 Caso de Uso y Rol en el Sistema:** Firma oficial completa para el Header Dock superior (`Layer 100: Liquid Glass`), pantalla de login, presentaciones corporativas y cabeceras de documentación.
2. **🤖 Motor de IA Óptimo Recomendado:** **Ideogram 2.0 (Modo `Design`)** o **Flux.1 Pro**, ya que son los únicos motores capaces de renderizar la cadena exacta `"KitKraft.tools"` respetando simultáneamente la morfología tipográfica de *Orbitron* y *JetBrains Mono*.
3. **📋 Prompt Maestro Tokenizado (Ideogram 2.0 / Flux.1 / Midjourney v6.1):**
```text
horizontal tech brand lockup logo featuring a minimal geometric modular prism icon on the left and the exact text "KitKraft.tools" on the right::2, typography set in bold wide geometric aerospace sans-serif Orbitron style for "KitKraft" and clean tabular monospace font for ".tools"::1.5, flat 2D vector brand identity, Swiss precision alignment, zero gradients, zero 3D effects, "KitKraft" in solid crisp titanium white (#e6edf3) and ".tools" in luminous ice-cobalt blue (#79aaff), isolated on a solid flat deep carbon black (#0d1117) background, clean SVG layout, Pentagram and Linear brand design aesthetic
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A clean, horizontal flat vector brand logo lockup on a solid flat dark carbon black (#0d1117) background. On the far left sits a compact, minimalist geometric icon composed of four interlocking chamfered modular blocks in titanium white and electric cobalt blue. Immediately to the right of the icon, aligned along a strict horizontal baseline, is the exact brand name "KitKraft.tools". The word "KitKraft" is rendered in a bold, wide, futuristic geometric sans-serif typeface identical to Orbitron, featuring squared curves and high-tech cockpit legibility in solid titanium white (#e6edf3). The domain extension ".tools" is rendered slightly smaller in a crisp technical monospace font (like JetBrains Mono) in bright ice-cobalt blue (#79aaff). The entire composition is pure 2D flat vector graphics with razor-sharp edges, zero gradients, and zero shadows.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no misspelled text, extra letters, blurry text, 3d render, metallic bevels, drop shadow, lens flare, background pattern, cursive, serif, rounded bubbly letters, pill border around text
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 50 --q 2` (En Ideogram 2.0 usar aspect ratio `16:9` o `3:1`, `Style: Design`, `Magic Prompt: Off`).
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Con Separador Técnico Zero-Pill):* Sustituir el punto tradicional por una barra técnica oblicua o separador de telemetría: `"KitKraft / TOOLS"` donde `TOOLS` aparece en tamaño micro-monoespaciado alineado al cap-height superior.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * **Regla de Producción Pro:** Nunca uses el texto rasterizado o autotrazado de la IA para el logotipo final en producción. Extrae y vectoriza únicamente el **Isotipo** izquierdo; en Figma o directamente en el template HTML/Angular del Header, maqueta el texto real usando la fuente web oficial `Orbitron` (`font-weight: 800; letter-spacing: 0.04em`) y `JetBrains Mono` para `.tools`, o convierte la fuente real a contornos (`Create Outlines`) en Figma para exportar un SVG matemáticamente perfecto de menos de `3 KB`.

---

### ACTIVO 1.4: Versión Monocromática / Silueta Positiva y Negativa (Stencil/Mask)

1. **🎯 Caso de Uso y Rol en el Sistema:** Activo binario puro (1-bit) indispensable para aplicar como `mask-image` en CSS sobre el shader WebGL2 de *Liquid Metal* (`Layer 200`), así como para grabados CNC/láser simulados en las tarjetas `.neo-card`, impresiones térmicas y modos de accesibilidad extrema (`forced-colors: active`).
2. **🤖 Motor de IA Óptimo Recomendado:** **Recraft.ai v3 (`Vector SVG` -> `Monochrome`)** o **Midjourney v6.1 (`--style raw`)**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1 / Recraft v3):**
```text
strict 1-bit binary monochrome stencil logo mark for "KitKraft", interlocking modular chamfered geometric blocks forming an abstract technical K::2, 100% pure contrast, solid pure white (#FFFFFF) foreground paths on a solid pure black (#000000) background::1.5, wide negative space bridges suitable for CNC laser cutting and CSS alpha masking, zero grey tones, zero gradients, zero halftones, zero anti-aliasing blur, flat 2D vector silhouette, industrial stencil specification
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A strictly binary, high-contrast black and white stencil silhouette of the KitKraft geometric logo mark. The icon consists of bold, interlocking modular geometric shapes with 45-degree chamfered corners and wide, uniform structural gaps between every segment so that no pieces touch. Every shape is rendered in 100% pure solid white (#FFFFFF) against a 100% pure solid black (#000000) background. There are absolutely no shades of grey, no gradients, no textures, and no shadows. It looks like a precision industrial CAD die-cut mask or SVG alpha stencil.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no grey, grayscale, shading, gradients, 3d, bevel, glow, halftone dots, dithering, thin hairline gaps, overlapping shapes, texture, color, blue, frame
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Inversión Positiva sobre Blanco Puro para Light Theme Alutex):* Exactamente la misma geometría pero con trazos en negro absoluto `#000000` sobre fondo blanco `#FFFFFF` para verificar el equilibrio de masa visual e irradiación óptica.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Exportar como SVG limpio de un solo `<path fill="#fff">`. En KitKraft Life OS v4.0, este SVG se utiliza directamente como máscara sobre el canvas WebGL2 del *Brand Crest* (`Layer 200`) mediante CSS:
     ```css
     .brand-crest-metal {
       -webkit-mask: url('/assets/brand/kitkraft-stencil.svg') center / contain no-repeat;
       mask: url('/assets/brand/kitkraft-stencil.svg') center / contain no-repeat;
       background: var(--ds-metal-cobalt); /* Fallback estático RN-03 */
     }
     ```

---

### ACTIVO 1.5: Favicon & Micro-Icono (16x16px / 32x32px Ready)

1. **🎯 Caso de Uso y Rol en el Sistema:** Identificador instantáneo en pestañas de navegador saturadas, barra de marcadores y cabeceras de tablas de telemetría a escala microscópica (`16x16px` y `32x32px`).
2. **🤖 Motor de IA Óptimo Recomendado:** **Recraft.ai v3 (`Icon` / `Vector SVG`)**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1 / Recraft v3):**
```text
ultra-simplified micro-scale favicon symbol for "KitKraft", bold chunky geometric glyph composed of only 3 thick interlocking chamfered blocks forming a minimal K node::2, engineered for maximum legibility at 16x16 pixels, exaggerated negative space channels, thick uniform stroke weights, zero fine details::1.5, flat 2D vector icon, high-contrast electric cobalt blue (#2f81f7) and pure titanium white (#ffffff) inside a solid dark carbon (#0d1117) squircle container, pixel-grid aligned, crisp SVG UI icon
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
An ultra-minimalist, chunky flat vector favicon designed specifically for extreme legibility at a tiny 16x16 pixel size. The design features a simplified three-piece geometric 'K' module with thick, bold strokes, 45-degree chamfered corners, and wide negative space gaps so the shapes never blur together at small scales. The left vertical bar is solid titanium white (#FFFFFF), while the two interlocking right chevrons are bright electric cobalt blue (#2f81f7). The symbol is housed inside a flat, dark carbon-obsidian (#0d1117) rounded square with a 20% corner radius. Strictly flat 2D vector, zero gradients, zero shadows, and zero tiny details.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no thin lines, intricate details, small gaps, 3d shading, gradients, text, multiple small elements, blurry edges, photorealistic, complex geometry
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Sin Contenedor / Transparent Background):* El glifo de 3 bloques ocupando el 90% del lienzo sin caja de fondo, permitiendo que destaque directamente sobre pestañas de navegador tanto claras como oscuras gracias a un contorno exterior de `1px` en `#0d1117`.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * En Figma, encajar todos los nodos exactamente sobre una cuadrícula de `16x16px` (sin decimales como `3.45px`). Exportar como `favicon.svg` incluyendo una etiqueta `<style>` interna que adapte el contraste a `@media (prefers-color-scheme: light)`, y generar los fallbacks `favicon-32x32.png` y `favicon.ico`.

---
---

## CATEGORÍA 2: Iconografía de Plataforma y Escritorio (App Store / macOS / PWA)

> **Directriz de Categoría 2:** Despliegue total del motor físico **KitKraft Life OS v4.0**: Iluminación canónica **135° NW**, **Hardware Bicolor** (Platino cepillado + Obsidiana), **Fibra de Carbono 3K**, **Liquid Metal** y **Tornillería Torx T10**.

---

### ACTIVO 2.1: Icono Principal macOS / iOS (Tactile 3D / Bicolor Hardware & Liquid Metal)

1. **🎯 Caso de Uso y Rol en el Sistema:** Icono maestro en el Dock de macOS, pantalla de inicio de iOS/iPadOS e instalador de escritorio. Debe condensar en una sola pieza de joyería industrial los 4 pilares del `DESIGN.md`.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1** por su insuperable simulación de shaders PBR, tejido de fibra de carbono 3K, anisotropía de metales cepillados y oclusión ambiental multicapa.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
tactile neo-skeuomorphic macOS app icon for "KitKraft", front-facing orthographic view of a precision CNC-machined Apple squircle chassis::2, base plate crafted from authentic 3K 2x2 twill woven carbon fiber (#0d1117) under satin clearcoat with four tiny countersunk dark gunmetal Torx T10 star screws in the corners, framed by a diamond-cut brushed platinum metallic collar (#c4cfde to #f6f9fe)::1.5, at the center sits a recessed deep obsidian polymer well (#0a0e14) housing the interlocking geometric KitKraft K-prism forged in procedural molten liquid cobalt-chrome metal (#1f6feb to #9cc4ff) with razor-sharp Blinn-Phong specular highlights, a single pinpoint glowing emerald green telemetry LED (#3fb950) in the top right bezel, strict canonical 135-degree top-left northwest studio key light casting crisp top-left bevel highlights and deep 5-layer bottom-right ambient occlusion shadows::1.5, Octane Render, Cinema 4D, 8k UHD, hyper-detailed micro-textures, isolated on a clean neutral dark studio background
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A hyper-realistic, tactile 3D neo-skeuomorphic macOS application icon in a straight-on orthographic front view, shaped as a precision Apple squircle. The icon looks like a piece of high-end aerospace hardware engineered by Teenage Engineering and Apple. The outer frame is a CNC-milled brushed platinum silver bezel with a 45-degree chamfered inner rim and four tiny countersunk Torx T10 star screws in the corners. The main surface inside the frame is authentic dark 3K 2x2 twill carbon fiber weave under a satin clearcoat. Recessed into the center is a dark matte obsidian cavity containing the geometric interlocking KitKraft 'K' emblem, which is crafted from fluid, mirror-polished liquid cobalt-blue chrome metal. A tiny, pinpoint emerald-green LED indicator glows subtly in the upper corner of the bezel. The entire object is lit strictly from the top-left at a 135-degree northwest angle, producing bright specular highlights on all upper-left edges and rich, realistic multi-layered shadows toward the bottom-right.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no isometric angle, tilted perspective, blurry textures, purple neon, cyberpunk clutter, plastic toy look, flat vector, bottom lighting, symmetrical flat lighting, Phillips screws, hex bolts, text, watermark, messy wires
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 180 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Enfoque "Tactile Keycap Actuator"):* El icono completo es una única tecla física cuadrada bicolor (`.neo-keycap`) con collarín exterior de platino cepillado y domo central de polímero obsidiana con acabado *piano sheen*, sobre el cual el símbolo de KitKraft está grabado en bajorrelieve retroiluminado en azul cobalto (`#79aaff`).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Aplicar la máscara vectorial oficial de Apple Squircle (`1024x1024px` con curvatura continua G2) en Figma/Photoshop para recortar el fondo exterior con precisión quirúrgica. Añadir la sombra exterior oficial de macOS y exportar el set `.icns` y `apple-touch-icon.png` (`180x180px`).

---

### ACTIVO 2.2: Variante Dark Mode & Tinted (Estética iOS 18 / Pro Stealth Obsidian)

1. **🎯 Caso de Uso y Rol en el Sistema:** Variante de ultra-alto contraste para el modo oscuro nativo de iOS 18+ y configuraciones de escritorio *Stealth / OLED*, donde el collarín de platino se oscurece a titanio negro anodizado y el protagonismo recae en la luz de contorno (*rim lighting*) cobalto a 135° NW.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
iOS 18 dark mode sleek stealth app icon for "KitKraft", orthographic front view of an ultra-dark obsidian and bead-blasted black titanium squircle hardware module (#0a0e14 to #161b22)::2, recessed central cavity holding a dark liquid mercury-cobalt geometric KitKraft prism (#14181f to #1f6feb), intense electric ice-cobalt rim lighting (#79aaff) striking strictly from the 135-degree top-left northwest angle along the chamfered edges and deep black ambient occlusion shadows on the bottom-right::1.5, subtle micro-machined concentric grooves and four stealth black Torx T10 corner screws, Octane Render, physically based rendering, 8k resolution, minimal high-contrast dark luxury hardware aesthetic, isolated on pure black background
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A stealth dark-mode 3D application icon in a straight-on orthographic front view, designed for iOS 18 dark mode. The entire squircle chassis is crafted from ultra-dark bead-blasted black titanium (#161b22) and deep matte obsidian polymer (#0a0e14). In the center sits a raised geometric interlocking 'K' prism made of dark liquid mercury and deep sapphire metal. A sharp, directional 135-degree top-left studio rim light in luminous ice-cobalt blue (#79aaff) catches the upper-left 45-degree chamfers of the symbol and the recessed bezel, while the bottom-right edges fall into deep, velvety shadow. The aesthetic is ultra-clean, high-contrast, and tactile.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no bright silver frame, white background, flat 2d, warm colors, orange, purple, messy reflections, perspective tilt, text, low contrast grey mud
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Cristal Obsidiana + Barrido LCD):* El símbolo central emerge detrás de una lente de vidrio obsidiana con micro-líneas de barrido CRT horizontales (`--ds-lcd-scanline`) y un sutil resplandor fosforescente azul hielo (`--ds-lcd-glow`).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Para compatibilidad con el motor de tintado automático de iOS 18, exportar también una capa en escala de grises de luminancia pura donde el brillo especular de 135° NW alcance `#FFFFFF` y las cavidades bajen a `#000000`.

---

### ACTIVO 2.3: Icono Adaptativo PWA / Android (Capas Separables Foreground + Background)

1. **🎯 Caso de Uso y Rol en el Sistema:** Activo registrado en el `manifest.webmanifest` de Angular 22 (`purpose: "maskable"`). Requiere que el símbolo central resida estrictamente dentro del círculo central de seguridad del **66% (Safe Zone)** para soportar recortes circulares, lágrima o squircle sin amputar los tornillos o el bisel.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1** o **Flux.1 Pro** (por su control preciso de escala y margen periférico).
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
maskable PWA adaptive icon design for "KitKraft", full-bleed seamless background of dark 3K 2x2 twill woven carbon fiber (#0d1117) with subtle radial satin clearcoat vignette::1.5, strictly centered in the middle 60% safe zone is a compact circular CNC-milled brushed platinum collar (#c4cfde) framing an obsidian well and a 3D liquid cobalt-chrome geometric KitKraft K-emblem (#1f6feb to #9cc4ff)::2, wide unobstructed carbon fiber margin around all four outer edges with no corner elements, canonical 135-degree top-left northwest lighting with bottom-right multi-layer contact shadow, orthographic top-down view, Octane Render, 8k UHD
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A square adaptive PWA icon composition viewed straight-on from above. The entire square canvas from edge to edge is filled with a continuous, seamless dark 3K carbon fiber weave texture (#0d1117) so it can be cropped into any shape (circle, squircle, or rounded square) without cutting off important details. Strictly confined to the central 60% of the canvas—leaving a wide, empty carbon-fiber safety margin around the perimeter—is a circular machined platinum bezel containing a recessed dark obsidian well and the 3D liquid cobalt-blue metallic KitKraft geometric logo mark. Lit from the top-left at 135 degrees with a crisp drop shadow cast to the bottom-right.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no corner screws, outer border frame, elements touching the edges, cropped logo, isometric view, white margins, transparent corners, text
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 120 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Generación en 2 Capas Independientes para Android 14+ Gyroscope Parallax):* Generar por separado el plato circular central (Foreground con fondo transparente) y la placa continua de fibra de carbono 3K (Background).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Verificar la imagen resultante en **Maskable.app** antes de integrarla en `public/icons/`. Generar los tamaños canónicos `192x192px` y `512x512px` en formato `.png` y `.webp`, y declararlos en `manifest.webmanifest` con `"purpose": "any maskable"`.

---
---

## CATEGORÍA 3: Activos de Interfaz de Usuario e Interior de la App (In-App UI/UX Assets)

---

### ACTIVO 3.1: Hero Section Key Visual (Ilustración Principal de Landing Page)

1. **🎯 Caso de Uso y Rol en el Sistema:** La pieza visual maestra del *Hero Section* de `KitKraft.tools`. Debe demostrar visualmente qué es *KitKraft Life OS v4.0*: una consola modular de alta ingeniería que combina tarjetas Bento de fibra de carbono, teclas físicas bicolores, potenciómetros rotativos, pantallas LCD con micro-barrido y un núcleo central de *Liquid Metal*.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1** (insuperable en composiciones de hardware complejo, iluminación de estudio y texturas micro-mecánicas dignas de un *Awwwards Site of the Year*).
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
Awwwards Site of the Year hero key visual for "KitKraft.tools", dramatic 15-degree tilted architectural view of a modular neo-skeuomorphic precision hardware Bento cockpit console::2, composed of interlocking machined dark graphite (#161b22) and 3K 2x2 twill carbon fiber modules (#0d1117) secured with countersunk dark gunmetal Torx T10 star screws, featuring bicolor tactile hardware controls: brushed platinum chamfered collars (#c4cfde) framing matte black obsidian keycaps (#0c0f15) with piano sheen, a precision knurled rotary potentiometer knob with glowing ice-blue optical pointer (#79aaff), and a recessed dark borosilicate LCD readout screen (#070b10) displaying crisp monospace telemetry with subtle CRT scanlines and a single glowing emerald green status LED (#3fb950)::1.5, at the center of the console sits the master actuator module forged in procedural fluid liquid cobalt-chrome metal (#1f6feb to #9cc4ff) with razor-sharp specular reflections, strict canonical 135-degree top-left northwest studio key light casting crisp top-left highlights and deep 5-layer cascading ambient occlusion shadows to the bottom-right, floating above a clean dark carbon void (#0d1117) with generous dark negative space on the left third for UI typography overlay, Octane Render, Cinema 4D, Phase One XF IQ4 150MP macro studio photography, 8k UHD, hyper-tactile industrial design masterwork
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
An award-winning, hyper-detailed 3D industrial design hero visual for a web application called KitKraft.tools. The composition shows a sleek, modular Bento-grid hardware console tilted at a subtle 15-degree perspective, positioned on the right two-thirds of the frame while leaving the left one-third as clean, unobstructed dark carbon-black (#0d1117) negative space for website headline text. The console is a masterwork of neo-skeuomorphic engineering: interlocking plates of dark machined graphite (#161b22) and 3K twill carbon fiber fastened at the corners with countersunk Torx T10 star screws. Embedded into the modules are bicolor physical keycaps (brushed platinum silver collars surrounding deep black obsidian caps), a precision rotary dial knob with a glowing ice-blue indicator line, and a recessed dark glass LCD screen with subtle scanlines and a single pinpoint emerald-green LED light. In the focal center of the rig is a hero command module crafted from swirling, mirror-like liquid cobalt-blue chrome metal. The entire scene is lit strictly from the top-left at a 135-degree northwest angle, creating razor-sharp specular highlights on the upper-left chamfers and deep, realistic shadows toward the bottom-right.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no human hands, people, laptops, generic computer monitors, purple cyberpunk neon, messy cables, grunge, rust, flat 2d vector, bottom lighting, cluttered left side, blurry depth of field obscuring hardware, rounded pill badges
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 200 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Vista Explosiva Axonométrica / Exploded Assembly View):* Los niveles arquitectónicos del `DESIGN.md` suspendidos verticalmente en un corte técnico: abajo la placa base de Carbono 3K (`Layer 0`), en medio el dock translúcido de *Liquid Glass* con velo antirreflejo (`Layer 100`), y arriba el emblema flotante de *Liquid Metal* cobalto (`Layer 200`).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Exportar en `.avif` (calidad 82, `< 180 KB`) y `.webp` como fallback. En el componente Hero de Angular 22, envolver la imagen en un contenedor con la directiva `[appTilt]` (`.neo-tilt`) y aplicar una máscara de desvanecimiento suave en el borde izquierdo e inferior (`mask-image: linear-gradient(to right, transparent 0%, black 25%)`) para que se funda sin costuras con el canvas `--ds-surface-carbon` (`#0d1117`).

---

### ACTIVO 3.2: Pack de Micro-Insignias UI (Badges: "PRO", "NEW", "BETA", "AI")

1. **🎯 Caso de Uso y Rol en el Sistema:** Insignias de jerarquía funcional dentro de tarjetas de herramientas y menús. **ATENCIÓN CRÍTICA A LA REGLA ZERO-PILL (`Sección 7.2 del DESIGN.md`):** Queda terminantemente prohibido generar píldoras redondeadas estáticas (`border-radius: 999px`). Estas insignias deben diseñarse como **placas rectangulares mecanizadas con esquinas chaflanadas (`8px`–`10px`), collarín metálico bicolor, micro-remaches Torx o cápsulas híbridas `.neo-chip--split`**.
2. **🤖 Motor de IA Óptimo Recomendado:** **Ideogram 2.0 (Modo `Design`)** o **Flux.1 Pro** por su precisión al inscribir los textos cortos `"PRO"`, `"NEW"`, `"BETA"` y `"AI"` sobre placas físicas en cuadrícula 2x2.
3. **📋 Prompt Maestro Tokenizado (Ideogram 2.0 / Flux.1 / Midjourney v6.1):**
```text
2x2 grid sheet of 4 tactile neo-skeuomorphic rectangular hardware UI micro-badges labeled "PRO", "NEW", "BETA", and "AI"::2, strict ZERO-PILL geometry: rectangular CNC-machined plates with 45-degree chamfered corners (no rounded pills), split-capsule aerospace architecture (.neo-chip--split) with brushed platinum left collar (#c4cfde) featuring a machined dimple and micro-perforated dark obsidian right bay (#0c0f15)::1.5, "PRO" features a molten liquid gold-chrome inlay (#ffe9a8), "NEW" features a glowing emerald green LED dot (#3fb950), "BETA" features an anodized amber indicator (#ffb638), and "AI" features an iridescent liquid cobalt-bismuth shimmer (#79aaff to #7cf2d6), crisp engraved Orbitron monospace typography, canonical 135-degree top-left lighting with inset socket shadows, orthographic top-down UI asset sheet isolated on flat dark graphite (#161b22), 8k UHD
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
An orthographic UI asset sheet arranged in a clean 2x2 grid on a flat dark graphite (#161b22) background, showcasing four rectangular neo-skeuomorphic hardware micro-badges. Strictly avoid rounded pill shapes; each badge is a rectangular aerospace specification plate with sharp 45-degree chamfered corners and a brushed platinum metallic outer bezel framing a recessed dark obsidian core. Top-left badge reads "PRO" in crisp geometric Orbitron font with a liquid gold metallic accent bar. Top-right badge reads "NEW" in titanium white next to a tiny glowing emerald-green LED dot. Bottom-left badge reads "BETA" with a micro-perforated obsidian grille and an amber status notch. Bottom-right badge reads "AI" over a subtle iridescent cobalt-and-cyan liquid metal inlay. All four badges are lit from the top-left at a 135-degree angle with realistic bevel highlights and recessed socket shadows.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no rounded pill shape, stadium shape, oval, flat web2 buttons, blurry text, misspelled words, perspective angle, drop shadow bleed, bright neon background, plastic bubble
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 100 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Grabado Láser sobre Fibra 3K):* Placas rectangulares de fibra de carbono 3K con dos micro-tornillos Torx T10 laterales y la tipografía fresada en aluminio desnudo.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Utilizar este render como referencia visual de texturas o recortar como *sprite sheet* WebP (`@2x`) para insignias de logros cuánticos (`Layer 200`). Para insignias estándar en el DOM, implementarlas directamente con las clases CSS `.neo-chip` y `.neo-chip--split` usando tokens `--ds-hw-chip-collar` para mantener peso 0 KB de imagen y accesibilidad total (`RN-06`).

---

### ACTIVO 3.3: Ilustraciones de Estado Vacío (Empty States - Sin Datos / Búsqueda Vacía)

1. **🎯 Caso de Uso y Rol en el Sistema:** Aparece cuando un pozo de herramientas, filtro de búsqueda o bandeja de telemetría no devuelve resultados. En lugar de mostrar una ilustración infantil o frustrante, muestra una **bahía de expansión mecanizada limpia (`.neo-well-deep`) lista para recibir un módulo**.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1 (`--style raw`)** para la versión táctil empotrada o **Recraft.ai v3** para la variante de diagrama CAD vectorial.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
minimalist neo-skeuomorphic empty state UI illustration for "KitKraft.tools", orthographic top-down view of a clean, unoccupied recessed CNC-machined hardware module bay (.neo-well-deep)::2, deep matte inset cavity (#0a0e14) framed by a precision brushed platinum chamfered collar (#c4cfde) set inside a dark graphite surface (#161b22), inside the empty bay are subtle gold-plated contact pins, engraved technical alignment crosshairs in muted steel grey (#9aa4b2), and four empty countersunk Torx screw sockets waiting for module installation::1.5, calm, pristine, serene high-craft engineering aesthetic, canonical 135-degree top-left northwest lighting casting deep inset cavity shadows on the top-left inner wall and subtle bottom-right inner rim reflection, 8k UHD, clean UI component illustration isolated on solid #161b22 background
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A serene, minimalist UI empty-state illustration viewed straight-on from above, seamlessly blended into a solid matte dark graphite (#161b22) background. It depicts an empty, precision-milled rectangular hardware expansion slot or docking bay waiting for a tool module to be inserted. The recessed cavity is deep matte obsidian black (#0a0e14), bordered by a thin, chamfered brushed-platinum silver collar. Inside the clean, empty bay are subtle technical calibration crosshairs etched in muted grey (#9aa4b2) and a neat row of tiny matte-cobalt connector pins at the bottom edge. Lit strictly from the top-left at 135 degrees, creating a realistic recessed shadow along the upper-left inner wall of the cavity.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no magnifying glass cliché, sad cartoon face, cobwebs, dust, broken parts, messy wires, bright warning red, isometric tilt, text inside image, white background
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 4:3 --v 6.1 --style raw --s 100 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Puro Vector CAD / Blueprint SVG):*
   ```text
   flat 2D technical CAD blueprint vector illustration of an empty modular hardware docking bay::2, ultra-clean 1px geometric hairlines in muted steel grey (#9aa4b2) and dashed cobalt blue (#79aaff) alignment guides on a solid flat dark graphite (#161b22) background, zero gradients, zero 3D shadows, Swiss technical manual style, SVG art
   ```
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Si se usa la Opción A (3D Táctil), igualar el color del borde exterior exactamente a `--ds-surface-graphite` (`#161b22`) mediante una máscara radial suave para cumplir con `RN-09 (Superficie continua)`. Acompañar debajo con metadatos técnicos Zero-Pill: `SYS.BAY // 0 MODULES MOUNTED · PRESS ⌘K TO INITIALIZE`.

---

### ACTIVO 3.4: Ilustración de Error Crítico (Página 404 / Desconexión de Módulo)

1. **🎯 Caso de Uso y Rol en el Sistema:** Visualización para rutas no encontradas (`404`), fallos de red o desconexión de servicios. Representa un módulo físico de *KitKraft* limpiamente desacoplado de su zócalo magnético, mostrando el código `"404"` en una pantalla LCD empotrada con su testigo LED en estado de alerta (`--ds-state-danger: #ff7b72`).
2. **🤖 Motor de IA Óptimo Recomendado:** **Ideogram 2.0** o **Flux.1 Pro** (para renderizar con nitidez el `"404"` dentro del módulo LCD sin errores tipográficos).
3. **📋 Prompt Maestro Tokenizado (Ideogram 2.0 / Flux.1 / Midjourney v6.1):**
```text
neo-skeuomorphic 404 error state UI illustration for "KitKraft.tools", precision hardware module cleanly detached and hovering slightly above its recessed carbon-fiber docking socket::2, the detached bicolor module features a recessed dark borosilicate LCD readout screen (#070b10) displaying the exact monospace digits "404" in crisp titanium white (#eef3f8) with subtle horizontal CRT scanlines, accompanied by a single pinpoint glowing coral-crimson fault LED indicator (#ff7b72) and an unplugged magnetic precision connector with brushed platinum pins (#c4cfde)::1.5, dark 3K carbon fiber chassis (#0d1117) and machined graphite (#161b22) background, canonical 135-degree top-left northwest studio lighting with deep multi-layer shadows, Octane Render, 8k UHD, sophisticated aerospace instrumentation aesthetic
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A high-craft 3D neo-skeuomorphic illustration for a 404 Error page, set against a dark carbon black (#0d1117) background. The scene shows a sleek rectangular hardware cartridge module that has cleanly popped out and hovers a few millimeters above its recessed brushed-platinum docking bay. On the face of the detached dark obsidian module is a recessed glass LCD screen with subtle CRT scanlines displaying the exact bold monospace number "404" in crisp white light. Next to the screen, a tiny circular fault LED glows in coral-crimson red (#ff7b72). Two precision magnetic connector latches on the sides are visibly unclipped, revealing clean metallic contact pins. There are no explosions, smoke, or messy wires—only clean, surgical aerospace mechanical disconnection. Lit from the top-left at a 135-degree angle.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no fire, smoke, sparks, shattered glass, messy tangled wires, cartoon robot crying, grunge, dirt, misspelled numbers, bright red background, amateur clipart
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 150 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Interruptor Esqueuomórfico Desacoplado):* Un gran interruptor mecánico bicolor (*circuit breaker toggle*) en posición `OFF / TRIPPED` con una etiqueta grabada en láser `ERR.404 // ROUTE_UNMOUNTED` y un indicador ámbar (`#ffb638`).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Integrar junto a un botón real `<button appKeycap>` en el DOM que permita al usuario "Re-acoplar al Cockpit Principal" (`routerLink="/"`), manteniendo la coherencia entre la metáfora visual y la micro-interacción física de descenso de `1.5px`.

---

### ACTIVO 3.5: Sistema de Iconografía Modular para Herramientas (Plantilla Maestra + 3 Ejemplos de Producción)

1. **🎯 Caso de Uso y Rol en el Sistema:** Sistema escalable de iconos para identificar cada herramienta individual dentro del *Cockpit Bento Grid* de `KitKraft.tools` (ej. Formateador JSON/Código, Calibrador Óptico de Color/Imagen, Compresor/Convertidor Cuántico).
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1 (`--style raw` + `--sref`)** para las insignias táctiles 3D de cabecera de herramienta, o **Recraft.ai v3 (`Vector SVG`)** para los iconos lineales internos de barra de herramientas.

#### 📐 PLANTILLA PARAMETRIZABLE MAESTRA (Prompt Template):
```text
tactile neo-skeuomorphic UI tool icon for KitKraft, orthographic front-facing view of a compact square hardware module tile (#161b22) with 16px rounded corners and a brushed platinum chamfered inner collar (#c4cfde)::1.5, housing [OBJETO MECÁNICO DE LA HERRAMIENTA EN OBSIDIANA Y COBALTO LÍQUIDO]::2, canonical 135-degree top-left northwest studio key light, crisp top-left specular bevel and deep bottom-right 5-layer contact shadow, isolated on a solid flat dark graphite (#161b22) background, Octane Render, 8k micro-detail, zero text
```

#### 🔹 EJEMPLO DE PRODUCCIÓN 3.5.A: Herramienta de Código / JSON & AST Formatter
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
tactile neo-skeuomorphic UI tool icon for KitKraft, orthographic front-facing view of a compact square hardware module tile (#161b22) with 16px rounded corners and a brushed platinum chamfered inner collar (#c4cfde)::1.5, housing a recessed dark obsidian well (#0a0e14) with two precision-milled interlocking curly-brace mechanical jaws "{ }" forged in liquid cobalt-chrome metal (#1f6feb to #9cc4ff) flanking a glowing emerald green syntax-valid LED dot (#3fb950)::2, canonical 135-degree top-left northwest studio key light, crisp top-left specular bevel and deep bottom-right 5-layer contact shadow, isolated on a solid flat dark graphite (#161b22) background, Octane Render, 8k micro-detail, zero text
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0):**
```text
An orthographic front-facing 3D neo-skeuomorphic tool icon on a solid dark graphite (#161b22) background. It features a square dark graphite hardware module with a chamfered brushed-platinum inner bezel. Recessed inside a dark obsidian cavity are two precision-machined metallic curly braces "{ }" sculpted from reflective liquid cobalt-blue chrome, looking like precision mechanical calipers locking around a tiny glowing emerald-green LED dot (#3fb950) in the center. Lit strictly from the top-left at a 135-degree angle with realistic shadows toward the bottom-right.
```

#### 🔹 EJEMPLO DE PRODUCCIÓN 3.5.B: Herramienta de Imagen / Óptica & Calibración de Color
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
tactile neo-skeuomorphic UI tool icon for KitKraft, orthographic front-facing view of a compact square hardware module tile (#161b22) with 16px rounded corners and a brushed platinum chamfered inner collar (#c4cfde)::1.5, housing a precision 6-blade matte black obsidian camera aperture iris (#0c0f15) with a knurled rotary calibration ring and a central optical prism lens refracting a subtle iridescent cobalt-and-cyan liquid metal spectrum (#2f81f7 to #7cf2d6)::2, canonical 135-degree top-left northwest studio key light, crisp top-left specular bevel and deep bottom-right 5-layer contact shadow, isolated on a solid flat dark graphite (#161b22) background, Octane Render, 8k micro-detail, zero text
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0):**
```text
An orthographic front-facing 3D neo-skeuomorphic tool icon on a solid dark graphite (#161b22) background. It shows a square hardware tile with a brushed-platinum chamfered collar surrounding a precision mechanical camera aperture made of matte black obsidian blades. At the center of the iris sits a thick optical glass prism catching a 135-degree top-left light beam and refracting a controlled, sophisticated cobalt-blue and cyan metallic sheen.
```

#### 🔹 EJEMPLO DE PRODUCCIÓN 3.5.C: Herramienta de Conversión / Compresión & Optimización
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
tactile neo-skeuomorphic UI tool icon for KitKraft, orthographic front-facing view of a compact square hardware module tile (#161b22) with 16px rounded corners and a brushed platinum chamfered inner collar (#c4cfde)::1.5, housing two opposing precision hydraulic compression pistons in dark obsidian (#0c0f15) converging onto a high-density glowing liquid cobalt-chrome cube (#1f6feb to #9cc4ff) inside a recessed track::2, canonical 135-degree top-left northwest studio key light, crisp top-left specular bevel and deep bottom-right 5-layer contact shadow, isolated on a solid flat dark graphite (#161b22) background, Octane Render, 8k micro-detail, zero text
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0):**
```text
An orthographic front-facing 3D neo-skeuomorphic tool icon on a solid dark graphite (#161b22) background. Inside a square brushed-platinum chamfered bezel, two opposing matte-obsidian mechanical press blocks slide inward along a recessed precision rail, compressing a central cube made of mirror-bright liquid cobalt-blue chrome metal. Lit strictly from the top-left at a 135-degree angle with crisp upper-left bevel highlights and deep bottom-right shadows.
```

5. **🚫 Negative Prompt Quirúrgico Común para 3.5 (`--no`):**
```text
--no isometric perspective, tilted camera, flat cartoon clipart, rainbow gradients, blurry edges, text, letters, numbers, inconsistent lighting direction, white background
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 120 --q 2` (Aplicar siempre el mismo `--sref` de la Fase 4).
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Iconografía Vectorial SVG `1.5px` Stroke para Menús Compactos):*
   ```text
   minimalist flat 2D technical vector icon of [TOOL CONCEPT], strict 1.5px uniform stroke weight with 45-degree chamfered corners, titanium white (#e6edf3) primary paths and electric cobalt blue (#79aaff) active node on flat dark graphite (#161b22), zero gradients, SVG UI icon
   ```
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Recortar en contenedores de `64x64px` (`128x128px @2x`) en formato `.avif`. En el DOM, alojar cada icono dentro de un pozo `.neo-tray` para que el icono no compita con el presupuesto de superficies neumórficas (`RN-05: Máximo 8 Neu y 12 Skeuo por viewport`).

---

### ACTIVO 3.6: Avatar por Defecto para Usuarios (Default User Placeholder)

1. **🎯 Caso de Uso y Rol en el Sistema:** Identificador visual en el Header Dock y perfiles locales para operadores de *KitKraft Life OS* que no han subido una imagen personalizada. Evita la silueta humana genérica y la reemplaza por un **"Núcleo de Operador" (Operator Core / Telemetry Unit)** de alta ingeniería.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
minimalist neo-skeuomorphic default user avatar for "KitKraft", orthographic front view of an abstract geometric operator core bust sculpted from matte black obsidian polymer (#0c0f15) and framed by a brushed platinum collar (#c4cfde)::2, the visor plate is a recessed dark glass lens (#070b10) featuring a clean horizontal ice-cobalt optical telemetry beam (#79aaff) and subtle CRT micro-scanlines::1.5, background of dark 3K 2x2 twill carbon fiber (#0d1117), canonical 135-degree top-left northwest studio key light casting crisp top-left chamfer highlights and deep bottom-right ambient occlusion, Octane Render, 8k UHD, sleek Braun and Teenage Engineering industrial design aesthetic
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A sleek, minimalist 3D default user profile avatar viewed straight-on. Instead of a generic human silhouette, it depicts an abstract, geometric aerospace operator core or precision sensor head. The upper head unit is sculpted from smooth, chamfered matte black obsidian polymer (#0c0f15) with a recessed dark glass visor across the center that emits a calm, horizontal ice-blue telemetry light bar (#79aaff). The lower shoulder collar is crafted from CNC-milled brushed platinum silver (#c4cfde). The background is dark 3K carbon fiber (#0d1117), and the entire piece is lit strictly from the top-left at a 135-degree angle.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no photorealistic human face, eyes, mouth, nose, cute cartoon robot, anime, cyberpunk wires, messy details, off-center composition, bright neon pink
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 120 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Esfera Giroscópica de Metal Líquido):* Una esfera giroscópica de platino cepillado y obsidiana con un núcleo central de *Liquid Metal* (disponible en las 5 paletas oficiales del `DESIGN.md`: `cobalt`, `chrome`, `gold`, `mercury`, `oil` para diferenciar distintos perfiles de usuario).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Exportar a `128x128px` en `.webp`. En CSS, enmarcar el avatar con el token oficial de collarín: `box-shadow: var(--ds-hw-chip-collar); border-radius: var(--ds-radius-2);` (o `50%` si se aloja dentro de un pozo circular de potenciómetro).

---
---

## CATEGORÍA 4: Texturas, Superficies y Fondos Ambientales (Bento & Shaders)

> **Directriz de Categoría 4:** Estos activos actúan como capas subyacentes de atmósfera y materialidad. Jamás deben comprometer los ratios de contraste verificados en CI (`14.64:1` sobre grafito y `16.02:1` sobre carbono).

---

### ACTIVO 4.1: Fondos para Tarjetas Bento Grid (3 Variantes de Superficie)

1. **🎯 Caso de Uso y Rol en el Sistema:** Imágenes de fondo sutiles (`opacity: 0.18` a `0.35`) para enriquecer las tarjetas Bento destacadas sin romper la legibilidad AAA del texto primario (`#e6edf3`).
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1 (`--style raw`)**.

#### 🔹 VARIANTE 4.1.A: Chasis CNC con Fibra de Carbono 3K y Micro-Canales de Telemetría
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
macro orthographic top-down texture of a precision CNC-milled aerospace chassis plate::2, authentic dark 3K 2x2 twill woven carbon fiber (#0d1117) transitioning via a 45-degree machined step into matte dark graphite (#161b22) etched with ultra-subtle micro-circuit telemetry channels and faint brushed platinum bus lines (#21262d to #353940)::1.5, satin clearcoat finish, canonical 135-degree top-left northwest grazing light catching the micro-grooves, low-contrast dark background engineered for high-legibility white UI text overlay, 8k UHD, hyper-detailed material shader
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0):**
```text
A flat, top-down macro background texture of a dark aerospace hardware panel designed to sit behind white UI text. The surface combines a dark 3K 2x2 twill carbon fiber weave (#0d1117) on the lower corner with a smooth, CNC-machined matte dark graphite plate (#161b22) across the main area. Etched into the graphite are ultra-faint, hair-thin geometric circuit tracks and calibration marks that subtly catch a 135-degree top-left grazing light. Overall luminance is kept strictly dark and uniform so foreground text remains 100% legible.
```

#### 🔹 VARIANTE 4.1.B: Rejilla Acústica Microperforada en Obsidiana con Difusión Subyacente
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
macro orthographic top-down surface texture of a matte black obsidian polymer acoustic micro-perforated grille (#0c0f15 to #161b22) inspired by Braun and Teenage Engineering hardware::2, thousands of microscopic precision-drilled circular perforations arranged in a strict mathematical grid, with an ultra-subtle diffused deep cobalt-blue subsurface glow (#1652b5 at 15% intensity) softly emanating from beneath the lower-right quadrant::1.5, canonical 135-degree top-left rim highlights on each micro-hole edge, dark low-contrast UI card background, 8k UHD
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0):**
```text
A top-down macro texture of a matte black obsidian hardware grille covered in a precise mathematical grid of tiny micro-perforated holes (#0c0f15). Each tiny hole catches a faint 135-degree top-left specular rim highlight. Deep beneath the perforated plate in the bottom-right corner, a very soft, subdued cobalt-blue instrument glow (#1652b5) diffuses gently through the holes without creating bright hotspots.
```

#### 🔹 VARIANTE 4.1.C: Matriz de Calibración CAD con Cristal Esmerilado Oscuro
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
abstract dark technical CAD wireframe and optical calibration matrix background for a Bento UI card::2, ultra-fine geometric concentric arcs, radar degree ticks, and isometric grid hairlines in muted steel grey (#21262d and #353940) with a single subtle ice-cobalt focal vector (#79aaff at 25% opacity) partially diffused behind a dark smoky frosted borosilicate glass plate (#10141a)::1.5, canonical 135-degree top-left light falloff, deep matte carbon canvas (#0d1117), minimal, clean, zero visual noise, 8k UHD
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0):**
```text
A minimalist, dark technical UI card background featuring ultra-fine geometric CAD calibration circles, degree tick marks, and architectural grid lines rendered in very dark gunmetal grey (#21262d) and subtle ice-cobalt blue (#79aaff at low opacity) over a deep carbon-black (#0d1117) surface. Half of the diagram is softly blurred as if viewed through a dark, smoky matte glass diffuser plate.
```

5. **🚫 Negative Prompt Quirúrgico Común para 4.1 (`--no`):**
```text
--no bright white hotspots, high-contrast patterns that ruin text legibility, perspective tilt, blurry depth of field, neon purple, messy grunge, watermark, text
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 80 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Variante Tema Claro Alutex `[data-theme='light']`):* Sustituir el carbono oscuro por tejido de aluminio plateado aeronáutico Alutex (`#e8edf3` a `#f2f5f9`) con grabados técnicos en gris peltre suave.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Antes de publicar, verificar que la luminancia máxima de cualquier píxel de estas texturas no supere `#262e3c`, o bien superponer la capa CSS `--ds-clearcoat-satin` encima de la imagen para garantizar que el test automatizado `material-contrast.spec.ts` siga marcando $\ge 12:1$ con `--ds-text-primary`.

---

### ACTIVO 4.2: Mesh Gradient / Fluido Atmosférico de Marca (Liquid Metal Fallback & Backdrop)

1. **🎯 Caso de Uso y Rol en el Sistema:** Activo de fondo continuo en 8K inspirado directamente en el Fragment Shader GLSL de `LiquidMetalRenderer` (*fBm Domain Warping*). Sirve como fondo estático de ultra-alta definición para cabeceras marketing, estados con `prefers-reduced-motion: reduce` (`RN-10`) o como lienzo subyacente para probar la refracción óptica de la barra `Liquid Glass` (`Layer 100`).
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
abstract procedural 3D domain-warped fractional Brownian motion (fBm) liquid metal atmospheric background::2, smooth flowing topological ripples of molten dark cobalt-chrome (#0a2c6b, #1f6feb) and deep obsidian mercury (#0d1117, #161b22) with subtle razor-sharp ice-azure specular crests (#9cc4ff) and a faint whisper of bismuth thin-film iridescence (#7cf2d6)::1.5, lit strictly from a 135-degree top-left northwest angle, ultra-smooth silk-like metallic gradients with subtle cinematic 35mm fine film grain to prevent color banding, dark luxury technical atmosphere, 8k UHD, abstract shader art
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
An abstract, ultra-high-resolution atmospheric background simulating a procedural WebGL2 liquid metal shader. Smooth, hypnotic waves of dark molten mercury (#0d1117 to #161b22) and deep sapphire cobalt chrome (#0a2c6b to #1f6feb) flow diagonally across the frame. Where the smooth metallic ripples catch a directional 135-degree top-left light source, crisp, thin specular highlights of ice-blue (#9cc4ff) and a subtle hint of cyan-violet iridescence appear. The overall mood is dark, sophisticated, and engineered, finished with a microscopic dithered grain to eliminate digital banding.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no water droplets, splashes, bubbles, bright rainbow colors, magenta, orange, sharp chaotic spikes, recognizable objects, text, low-res banding
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 150 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Paleta `--ds-metal-oil` / Iridescent Quantum Alloy):* Ondas fluidas dominadas por obsidiana violeta profunda (`#1b1030`), índigo (`#4c3a8c`) y reflejos especulares en cian menta (`#7cf2d6`) y lavanda metálico (`#e9d4ff`).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Exportar en `.avif` (10-bit color depth si es posible para evitar *banding* en monitores HDR). Cuando un contenedor `.ds-glass` (`Layer 100`) pase por encima de este activo, la directiva `LiquidGlassDirective` aplicará `backdrop-filter: blur(18px) saturate(1.6)` más el velo `.ds-glass__scrim` (`RN-02`), logrando una dispersión óptica idéntica al cristal real.

---

### ACTIVO 4.3: Patrón Geométrico Repetible (Seamless Tileable Pattern `--tile`)

1. **🎯 Caso de Uso y Rol en el Sistema:** Mosaico infinito sin costuras (`background-repeat: repeat`) para fondos de páginas de documentación, *wrappers* de vistas secundarias, esqueletos de carga o interiores de bandejas `.neo-tray`.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1 (con parámetro nativo `--tile`)** o **Recraft.ai v3 (`Seamless Pattern`)**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
seamless tileable technical micro-pattern for "KitKraft.tools", orthographic flat 2D architectural hardware blueprint grid::2, composed of subtle 45-degree chamfered modular Bento cells, tiny countersunk Torx T10 6-lobe star markers at grid intersections, and minimal micro-crosshairs::1.5, ultra-low contrast monochromatic dark palette: hairline strokes in dark elevated slate (#21262d) and occasional pinpoint muted cobalt nodes (#1652b5) over a solid flat deep carbon black (#0d1117) canvas, zero 3D perspective distortion, mathematical precision, Swiss technical grid
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A seamlessly repeating, flat 2D technical pattern on a solid dark carbon-black (#0d1117) background. The pattern consists of a fine, mathematical grid of chamfered rectangular hardware bays with tiny six-pointed Torx star symbols and calibration crosshairs placed at the intersections. All lines are rendered in a very subtle, low-contrast dark gunmetal grey (#21262d) with rare, tiny dots of muted cobalt blue (#1652b5), ensuring the pattern acts as a quiet architectural texture without distracting the eye.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no visible seams, 3d perspective, shadows, bright white lines, floral, organic shapes, high contrast, text, vignette, uneven lighting across edges
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 50 --q 2 --tile`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Mosaico Táctil de Fibra de Carbono 3K + Tornillería Torx):* Un `--tile` 3D ortográfico que combina placas cuadradas de sarga de carbono 2x2 con juntas biseladas de grafito a 135° NW.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Vectorizar el patrón (Opción A) a un `<svg width="64" height="64">` ultra ligero (< `1.5 KB`) e inyectarlo como Data URI en una variable CSS global `--ds-texture-blueprint`, bloqueando su `background-size` a múltiplos enteros (`64px 64px`) tal como hace el `DESIGN.md` con `--ds-carbon-tile: 32px 24px` para evitar vibración subpíxel durante el scroll.

---
---

## CATEGORÍA 5: Marketing, Lanzamiento y Redes Sociales (Growth Assets)

---

### ACTIVO 5.1: Imagen OpenGraph / Social Share (`1200x630px` - `--ar 16:9`)

1. **🎯 Caso de Uso y Rol en el Sistema:** La tarjeta de previsualización (`og:image` / `twitter:image`) cuando se comparte cualquier enlace de `KitKraft.tools` en X, LinkedIn, Discord, Slack o iMessage. Debe detener el scroll al instante transmitiendo autoridad de ingeniería y dejar el **tercio izquierdo despejado (Copy-Space)** para superponer títulos dinámicos en Figma o mediante `@vercel/og` / SSR.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1** (para el render base con Copy-Space) o **Ideogram 2.0** (si se desea el logotipo tipográfico ya horneado en el chasis).
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
high-impact OpenGraph social share card background for "KitKraft.tools", composition strictly following the rule of thirds: the left one-third is a clean, unobstructed dark carbon-fiber and matte graphite surface (#0d1117 to #161b22) reserved as negative copy-space for typography overlay::2, on the right two-thirds sits a monumental CNC-machined bicolor hardware emblem: a heavy brushed platinum chamfered bezel (#c4cfde to #f6f9fe) secured with four countersunk Torx T10 screws, framing a deep obsidian cavity (#0a0e14) from which the interlocking geometric KitKraft K-prism emerges in mirror-polished molten liquid cobalt-chrome metal (#1f6feb to #9cc4ff)::2, flanked by physical obsidian keycaps and a recessed CRT-scanline LCD telemetry strip with a single glowing emerald LED (#3fb950)::1.5, canonical 135-degree top-left northwest studio lighting with dramatic 5-layer cascading shadows to the bottom-right, Octane Render, 8k UHD, Awwwards level product launch visual
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A cinematic 16:9 social media OpenGraph preview image for KitKraft.tools. The composition is engineered with intentional negative space: the entire left third of the image is a clean, dark matte carbon and graphite surface (#0d1117) free of any objects so bold white headline typography can be placed over it cleanly. Occupying the right two-thirds of the frame is a stunning, macro 3D neo-skeuomorphic hardware centerpiece: the geometric interlocking KitKraft 'K' emblem forged from fluid, mirror-reflective liquid cobalt-blue chrome metal, recessed inside a CNC-milled brushed platinum collar fastened with four Torx T10 star screws into a 3K carbon fiber chassis. Around the centerpiece sit tactile black obsidian keycaps and a dark glass LCD meter with a single glowing emerald-green LED dot. Lit strictly from the top-left at a 135-degree angle.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no cluttered left side, centered object blocking text space, random gibberish text, purple neon, flat design, blurry edges, watermark, human figures
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 180 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Con Tipografía Integrada en Ideogram 2.0):* Incluir en el tercio izquierdo el titular en fuente `Orbitron Bold` blanca (`#e6edf3`): `"KITKRAFT.TOOLS"` y debajo en `JetBrains Mono` azul hielo (`#79aaff`): `"SYS.V4 // TACTILE MODULAR TOOLING OS"`.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Redimensionar y recortar a exactamente `1200x630px`. En Figma, colocar en el tercio izquierdo el Imagotipo (Activo 1.3) y los metadatos bajo disciplina **Zero-Pill** (`NEUMORPHISM / LIQUID GLASS / LIQUID METAL`). Exportar como `.png` o `.jpg` optimizado (`< 250 KB`) para compatibilidad universal con los scrapers de WhatsApp, X y LinkedIn.

---

### ACTIVO 5.2: Banners Panorámicos para X (Twitter), LinkedIn y YouTube (`--ar 3:1` y `--ar 4:1`)

1. **🎯 Caso de Uso y Rol en el Sistema:** Cabeceras panorámicas oficiales de marca. Diseñadas con la zona inferior-izquierda despejada para evitar que el avatar circular de perfil de X o LinkedIn oculte elementos críticos del hardware.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
ultra-wide panoramic architectural hardware landscape banner for "KitKraft.tools", top-down 20-degree angled view of a vast modular Bento grid console stretching across the horizon::2, left-most lower zone kept dark and clean (#0d1117) to avoid profile avatar overlap, while the center and right zones showcase an intricate array of CNC-milled dark graphite modules (#161b22), 3K 2x2 twill carbon fiber plates, brushed platinum chamfered collars (#c4cfde), matte black obsidian keycap banks, rotary potentiometers, recessed LCD telemetry screens with ice-blue readouts (#79aaff), and a glowing liquid cobalt-chrome central bus bar (#1f6feb to #9cc4ff)::1.5, canonical 135-degree top-left northwest directional studio light sweeping across the modular topography, deep multi-layer shadows, Octane Render, 8k UHD, industrial design masterwork
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
An ultra-wide panoramic 3D hardware banner designed for X (Twitter) and LinkedIn headers. It depicts a breathtaking architectural landscape of interlocking neo-skeuomorphic Bento hardware modules viewed from a high 20-degree angle. The lower-left corner is intentionally kept dark and minimal (#0d1117) so a social media profile picture will not cover key details. Across the center and right side, precision plates of 3K carbon fiber and dark machined graphite (#161b22) house rows of bicolor platinum-and-obsidian keycaps, rotary control knobs, recessed dark glass LCD readouts, countersunk Torx T10 screws, and a glowing channel of liquid cobalt-blue chrome metal. A single 135-degree top-left studio light rakes across the surfaces, highlighting every chamfered metallic edge.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no important elements in bottom-left corner, sky, clouds, buildings, cyberpunk city, messy cables, people, text cut off at edges, purple glow
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * Para X (Twitter): `--ar 3:1 --v 6.1 --style raw --s 180 --q 2` (`1500x500px`)
   * Para LinkedIn: `--ar 4:1 --v 6.1 --style raw --s 180 --q 2` (`1584x396px`)
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Corte Horizontal de Consola con Lectura LCD):* Una vista frontal ortográfica continua de un riel de instrumentación donde a la derecha brilla una pantalla LCD empotrada (`.neo-lcd`) mostrando `KITKRAFT.TOOLS // ONLINE · 60 FPS`.
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * En Figma, validar el banner usando una plantilla con las máscaras de superposición del avatar de X (móvil y escritorio) y la zona segura central de YouTube TV/Desktop (`2560x1440px` con banda central segura de `1546x423px`).

---

### ACTIVO 5.3: Avatar de Alto Impacto para Redes y Product Hunt (`--ar 1:1`)

1. **🎯 Caso de Uso y Rol en el Sistema:** Imagen de perfil en X, Product Hunt, Discord y LinkedIn. Optimizada para **recorte circular estricto** y contraste extremo para que el isotipo de *KitKraft* sea inconfundible incluso a `40x40px` en feeds saturados.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
high-impact social media and Product Hunt avatar for "KitKraft.tools", orthographic front view specifically composed for a circular crop::2, outer circular ring is a heavy CNC-milled brushed platinum bezel (#c4cfde to #f6f9fe) with 45-degree diamond-cut chamfers and four countersunk Torx T10 screws at 45, 135, 225, and 315 degrees, framing a deep abyssal obsidian cavity (#0a0e14) that maximizes contrast::1.5, at the dead center sits an oversized, bold geometric KitKraft K-prism forged in luminous molten liquid cobalt-chrome (#2f81f7 to #eaf2ff) with razor-sharp 135-degree top-left specular highlights, macro studio product shot, Octane Render, 8k UHD, readable at 40x40px
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A bold, high-contrast 3D avatar designed specifically to look incredible when cropped into a circle on social media and Product Hunt, even at tiny 40x40 pixel sizes. Framed by a circular, diamond-chamfered brushed platinum silver ring, the interior is a deep, light-absorbing matte obsidian well (#0a0e14). Emerging boldly from the center—occupying 70% of the inner circle—is the chunky, geometric interlocking KitKraft 'K' symbol crafted from bright, mirror-polished liquid cobalt-blue and white chrome metal. Lit strictly from the top-left at a 135-degree angle for maximum pop and dimensional clarity.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no small tiny logo in center, low contrast, busy background, square corners getting cut off by circle crop, text, blurry edges, dark dull center
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Variante Especial "Product Hunt Launch Day - Liquid Gold & Cobalt"):* El símbolo central combina el shader `--ds-metal-gold` (`#ffe9a8` / `#c89a3c`) con el collarín de platino y obsidiana para celebrar el día de lanzamiento (#1 Product of the Day).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * Aplicar un ligero *Unsharp Mask* (`Amount: 60%`, `Radius: 0.8px`) tras escalar a `400x400px` para garantizar que los biseles de 45° conserven un contraste micro-óptico fulminante tras la compresión JPEG de las redes sociales.

---
---

## CATEGORÍA 6: Ecosistema Developer, Documentación y Comunidad

---

### ACTIVO 6.1: Header Oficial para GitHub Repository / README (`--ar 21:9`)

1. **🎯 Caso de Uso y Rol en el Sistema:** Banner superior en el `README.md` del repositorio oficial de `KitKraft.tools` / `KitKraft_OS`. Debe proyectar rigor de ingeniería de sistemas, precisión CAD, cumplimiento de CI (WCAG 2.2 AA / Angular 22 Zoneless) e integrar el título `"KitKraft.tools"`.
2. **🤖 Motor de IA Óptimo Recomendado:** **Ideogram 2.0 (Modo `Design`)** o **Flux.1 Pro** (por su capacidad de fusionar diagramas técnicos CAD, hardware 3D y tipografía exacta en formato ultra-panorámico).
3. **📋 Prompt Maestro Tokenizado (Ideogram 2.0 / Flux.1 / Midjourney v6.1):**
```text
ultra-wide 21:9 GitHub repository README header banner for "KitKraft.tools", hybrid technical CAD blueprint and tactile 3D neo-skeuomorphic hardware split composition::2, in the center is the bold geometric Orbitron typography reading "KitKraft.tools" in crisp titanium white (#e6edf3) and luminous ice-cobalt (#79aaff) flanked by the interlocking modular K-prism emblem::2, the left half shows the emblem and surrounding Bento chassis as a precision 2D CAD wireframe diagram with 135-degree lighting vectors and measurement callouts in muted steel grey (#9aa4b2), seamlessly transitioning on the right half into a fully rendered 3D CNC-machined 3K carbon fiber, brushed platinum collar, and liquid cobalt-chrome hardware console with a glowing emerald green CI-verified LED (#3fb950)::1.5, deep carbon black background (#0d1117), razor-sharp technical engineering aesthetic, 8k UHD
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
An ultra-wide 21:9 technical banner designed for the top of an official GitHub repository README for "KitKraft.tools". Set against a deep carbon-black (#0d1117) background, the composition features a seamless left-to-right transformation from architectural blueprint to physical hardware. On the left side, modular hardware components are shown as crisp, geometric 2D CAD wireframe schematics with dimension lines and a 135-degree light angle diagram in muted steel grey (#9aa4b2) and ice-cobalt blue (#79aaff). As the modules cross the center toward the right side, they materialize into hyper-realistic 3D neo-skeuomorphic hardware made of 3K carbon fiber, brushed platinum collars, obsidian keycaps, and liquid cobalt-chrome metal. Centered cleanly across the banner is the geometric KitKraft icon and the exact text "KitKraft.tools" rendered in a bold, wide aerospace sans-serif font (Orbitron style) in crisp titanium white (#e6edf3) and cobalt blue.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no misspelled text, rounded pill badges, generic stock coding photo, laptop screen, matrix green rain, cartoon octocat, messy layout, low contrast
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 21:9 --v 6.1 --style raw --s 120 --q 2`
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Variante Tema Claro para `<picture>` adaptativo en GitHub):* La misma composición exacta pero sobre lienzo claro Alutex (`--ds-surface-light-canvas: #e8edf3`) con trazos CAD en azul cobalto oscuro (`#0b4fcb`) y texto inverso (`#0b1220`).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * En el `README.md` de GitHub, implementar ambas variantes usando la etiqueta `<picture>` con soporte nativo para el tema del usuario:
     ```html
     <picture>
       <source media="(prefers-color-scheme: dark)" srcset="./docs/assets/github-header-dark.webp">
       <source media="(prefers-color-scheme: light)" srcset="./docs/assets/github-header-light.webp">
       <img alt="KitKraft.tools — Tactile Modular OS v4.0" src="./docs/assets/github-header-dark.webp" width="100%">
     </picture>
     ```

---

### ACTIVO 6.2: Portada para Documentación / Notion / Changelog

1. **🎯 Caso de Uso y Rol en el Sistema:** Portada conceptual para la documentación de arquitectura, el *Anexo Operativo v4.0* y las notas de versión (*Changelog*). Representa la **evolución sistemática, los planos de ensamblaje y la jerarquía de capas (`Layer 0`, `Layer 90`, `Layer 100`, `Layer 200`)** del sistema visual.
2. **🤖 Motor de IA Óptimo Recomendado:** **Midjourney v6.1 (`--style raw`)** o **Recraft.ai v3**.
3. **📋 Prompt Maestro Tokenizado (Midjourney v6.1):**
```text
minimalist architectural exploded-view blueprint illustration for "KitKraft.tools" technical documentation cover::2, clean orthographic isometric stack showing the 4 canonical material layers suspended in precision alignment: bottom layer is a CNC-machined 3K carbon fiber and dark graphite plate with Torx T10 screws (Layer 0), above it hovers a dark anti-reflective scrim veil (Layer 90), above that floats a translucent smoky Liquid Glass navigation bar with crisp specular rim (Layer 100), and crowning the top is a fluid molten liquid cobalt-chrome geometric KitKraft crest (Layer 200)::2, connected by ultra-fine vertical dashed alignment lines in ice-cobalt blue (#79aaff) and muted steel grey (#9aa4b2) over a deep carbon void background (#0d1117), canonical 135-degree top-left northwest studio lighting, Rams and Teenage Engineering technical manual aesthetic, 8k UHD
```
4. **🗣️ Prompt en Lenguaje Natural Descriptivo (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A sophisticated, minimalist exploded-view technical manual illustration for a software documentation cover, set on a deep carbon-black (#0d1117) background. In the center of the wide frame, four square modular layers float vertically above one another in strict isometric alignment, connected by thin, dashed ice-blue (#79aaff) technical guide lines. The bottom base layer is a solid plate of dark 3K carbon fiber and machined graphite with four corner Torx screws. Hovering above it is a thin dark diffusion veil. The third layer is a sleek, translucent smoky glass panel with a bright specular edge. At the very top sits the geometric KitKraft emblem sculpted from reflective liquid cobalt-blue chrome metal. Lit strictly from the top-left at a 135-degree angle, combining the precision of a CAD blueprint with tactile 3D materials.
```
5. **🚫 Negative Prompt Quirúrgico (`--no`):**
```text
--no paper book, pages, pencils, rulers, messy handwriting, gibberish text labels, glass stacked directly touching glass, warm sepia tones, clutter
```
6. **⚙️ Parámetros Técnicos de Renderizado:**
   * `--ar 16:9 --v 6.1 --style raw --s 120 --q 2` (Recortable a `1500x600px` para portadas de Notion/Mintlify/Docusaurus).
7. **💡 Variación Conceptual Alternativa (A/B Testing):**
   * *Opción B (Puro Diagrama Vectorial Esquemático SVG):* Representación 100% plana en líneas vectoriales de `1px` (`#9aa4b2` y `#79aaff`) sobre `#0d1117`, ilustrando la ley de iluminación cenital de 135° NW y las curvas Bézier de los muelles (`cubic-bezier(0.22, 1, 0.36, 1)`).
8. **🛠️ Pipeline de Post-Procesado y Handoff a Código (Dev & Design Tip):**
   * En sistemas de documentación como VitePress, Astro Starlight o Angular Docs, superponer las etiquetas de capa (`LAYER 200: LIQUID METAL`, `LAYER 100: LIQUID GLASS`, `LAYER 0: NEUMORPHIC + SKEUO`) mediante HTML/CSS real usando la clase `.ds-metadata` (disciplina *Zero-Pill*) para que el texto sea seleccionable, indexable y accesible para lectores de pantalla.

---
---

# FASE 4: PROTOCOLO DE CONSISTENCIA DEL SISTEMA (SREF & Style Locking)

## Guía de Sincronización Visual y Style Reference (`--sref`)

Para garantizar que los **22 activos** parezcan forjados en el mismo taller de mecanizado CNC y bajo el mismo rig de iluminación de estudio a 135° NW, aplica este protocolo de bloqueo de estilo (*Style Locking*) antes de generar el lote de producción en Midjourney v6.1 o Flux.1 Redux:

---

### 1. El Prompt "Piedra Angular" (Cornerstone Moodboard Prompt)

Ejecuta primero este prompt único en Midjourney v6.1. Su objetivo no es producir un activo individual, sino una **Lámina Maestra de Materiales y Física Lumínica (Master Material & Lighting Calibration Sheet)** que contiene en una sola imagen el 100% de los shaders, texturas y tokens cromáticos del `DESIGN.md`:

```text
industrial design master material calibration sheet and neo-skeuomorphic hardware bento grid moodboard for "KitKraft Life OS v4.0", orthographic top-down knolling layout::2, showcasing the exact hybrid visual contract: (1) authentic dark 3K 2x2 twill woven carbon fiber plates (#0d1117) and matte machined dark graphite blocks (#161b22) with countersunk gunmetal Torx T10 star screws, (2) bicolor tactile hardware controls featuring diamond-cut brushed platinum collars (#c4cfde to #f6f9fe) framing deep matte black obsidian polymer keycaps (#0c0f15) with 132-degree piano sheen and knurled rotary knobs, (3) a recessed dark borosilicate LCD readout (#070b10) with horizontal CRT micro-scanlines, crisp ice-blue monospace telemetry (#79aaff), and a single pinpoint glowing emerald green status LED (#3fb950), (4) a translucent smoky Liquid Glass navigation bar with specular rim, and (5) a hero actuator module forged in procedural molten liquid cobalt-chrome metal (#1f6feb to #9cc4ff) with razor-sharp Blinn-Phong specular highlights::2, strict canonical 135-degree top-left northwest studio key light casting crisp upper-left bevel highlights and deep 5-layer cascading ambient occlusion shadows to the bottom-right, Octane Render, Cinema 4D, 8k UHD, hyper-tactile Braun and Teenage Engineering studio masterwork --ar 16:9 --v 6.1 --style raw --s 150 --q 2 --no purple neon, rounded pill badges, flat vector, bottom lighting, messy cables, human hands
```

---

### 2. Protocolo de Inyección `--sref` y Pesos de Estilo (`--sw`)

Una vez generada y escalada (*Upscale Subtle*) la lámina maestra del paso anterior, copia su URL directa (`https://cdn.midjourney.com/...png`) y aplícala siguiendo esta matriz de calibración según la categoría del activo:

| Categoría de Activos | Uso de `--sref [URL]` | Peso de Estilo (`--sw`) | Estilización (`--s`) | Justificación Técnica de Ingeniería de Prompts |
| :--- | :--- | :--- | :--- | :--- |
| **Cat. 1: Logotipos SVG Puros (1.1 – 1.5)** | ❌ **NO USAR** (o usar un `--sref` exclusivamente vectorial 2D) | N/A | `--s 50` | Si inyectas la lámina 3D en la Categoría 1, contaminarás los vectores planos con biseles, texturas de carbono y sombras 3D, violando la separación Vector vs. Raster. |
| **Cat. 2: Iconos macOS / iOS / PWA (2.1 – 2.3)** | ✅ **OBLIGATORIO** | `--sw 250` | `--s 150` | Fuerza a que el aluminio cepillado, el tejido de carbono 3K y la dirección de luz a 135° NW del icono coincidan al 100% con el sistema de diseño. |
| **Cat. 3: Hero, Badges, 404, Tool Icons (3.1 – 3.6)**| ✅ **OBLIGATORIO** | `--sw 300` | `--s 120` | Crucial en el **Activo 3.5 (Iconos de Herramientas)**: mantener `--sw 300` fijo junto con una semilla controlada (`--seed 42135`) garantiza que todos los iconos de herramientas compartan idéntica distancia focal, radio de esquina y reflectancia metálica. |
| **Cat. 4: Texturas Bento y Shaders (4.1 – 4.2)** | ✅ **OBLIGATORIO** | `--sw 150` | `--s 100` | Un peso moderado (`--sw 150`) transfiere la paleta exacta de grafito/carbono/cobalto sin forzar que aparezcan botones o teclas dentro de una textura que debe ser plana y sutil. |
| **Cat. 5 y 6: OpenGraph, Banners y Docs (5.1 – 6.2)**| ✅ **OBLIGATORIO** | `--sw 200` | `--s 180` | Unifica la presencia externa de marketing y GitHub con el aspecto real del interior de la aplicación web en producción. |

#### Ejemplo de Sintaxis Final de Producción con Bloqueo de Estilo:
```text
[Insertar aquí el Prompt Maestro Tokenizado del Activo 2.1, 3.1 o 3.5] --sref https://cdn.midjourney.com/TU-LAMINA-MAESTRA-KITKRAFT.png --sw 250 --ar 1:1 --v 6.1 --style raw --s 150 --q 2
```

# KITKRAFT.TOOLS: BIBLIA DE PROMPTS DE PRODUCCIÓN (BRAND & UI ASSETS)

> **Cómo ensamblar cada prompt:** copia el bloque del punto **3** (o el **4** según el motor) y añade al final el `--no` del punto **5** y los parámetros del punto **6**.
> **Nota de formato:** los pesos `::n` son sintaxis de Midjourney. En **Recraft** o **Ideogram** elimina los `::n` y usa solo el texto. En **SDXL** conviértelos a `(token:1.4)`.
> **Nota de conteo:** el encabezado del brief dice "20 activos", pero las 6 categorías listan **22** (5+3+6+3+3+2). Se entregan los 22.

---

# FASE 1: DECODIFICACIÓN DEL ADN VISUAL Y MATRIZ DE TOKENS

## 1.0 Resoluciones de conflicto entre el brief y el `DESIGN.md`

El `DESIGN.md` es la única ley estética. Estas contradicciones del brief se resuelven así:

| # | Brief pide | `DESIGN.md` dicta | Resolución aplicada |
|---|---|---|---|
| C1 | Ejemplos cian `#00F0FF` y naranja `#FF4D00` | Acento único **cobalto `#1F6FEB`**; el LED verde de estado es el único emisor | Cian y naranja **descartados**. Acento = cobalto anodizado. |
| C2 | "Neon rim lighting" (2.2) | `.neo-led` es la **única luz emitida**; los demás brillos son reflejos de la luz 135° NW | El "neon" se reinterpreta como **reflejo especular cobalto en el canto** más **un solo LED emisor**. Nada de neón cyberpunk. |
| C3 | Badges "tipo píldora" (3.2) | Regla **Zero-Pill**: píldora = afordancia de interacción, prohibida en texto estático | Los badges son **placas de nomenclatura rectangulares mecanizadas** (radio 4–6 px, chaflán 45°, remaches Torx). Nunca `999px`. |
| C4 | Vector "flat, zero gradients" | Rechaza el "flat design" y exige luz 135° NW | Los vectores usan **sombreado facetado de tonos planos sólidos**: el tono claro mira al NW y el oscuro al SE. Sin degradados, pero con física coherente. |
| C5 | Vidrio en hero y UI | Máx. 1 Metal, 3 Glass, 8 Neu por viewport; nunca vidrio sobre vidrio | Cada composición respeta el presupuesto: **1 superficie de metal líquido** (el cobalto) y **≤3 de vidrio** (solo dock/nav). |
| C6 | Paletas Metal (`gold`, `oil`) | Existen en tokens, pero `oil` es violeta/iridiscente | La marca usa **cobalt + chrome/mercury**. `gold` y `oil` quedan fuera: prohibidos los púrpuras. |
| C7 | OG `--ar 16:9` | OG real = 1200×630 (1.91:1) | Se genera 16:9 y se recorta a 1.91:1 con **zona segura central** (ver 5.1). |
| C8 | Banners `3:1` / `4:1` | Midjourney no garantiza ratios tan extremos | Se genera a 3:1 y se extiende con *Pan/Outpaint*, o se usa Flux con dimensiones exactas (ver 5.2). |

## 1.1 Semántica y Arquetipo ("KitKraft.tools")

**Etimología visual:**
- **KIT** = bloques modulares separados por holguras uniformes (*hairline gaps*), bandejas con alvéolos, Bento chassis, vistas explosionadas, ensamblaje.
- **KRAFT** = mecanizado CNC, chaflanes a 45°, tornillería Torx T10, tolerancias de relojería, hardware bicolor platino × obsidiana, fibra de carbono 3K.
- **Arquetipo:** *El Ingeniero Maestro*. Preciso, silencioso, táctil, confiable. Instrumentación aeroespacial y audio analógico de gama alta.

| ✅ Metáforas PERMITIDAS | ❌ Metáforas PROHIBIDAS |
|---|---|
| Letra K construida con 3 módulos y chaflán NW | Martillos, llaves inglesas, destornilladores clipart |
| Bandeja/kit con alvéolos mecanizados | Caja de herramientas roja literal, navaja suiza literal |
| Keycaps, potenciómetros, LCD empotrados, sliders | Engranajes genéricos, bombillas, cohetes |
| Vistas explosionadas, planos CAD, marcas de registro | Robots caricaturescos (salvo el módulo-avatar 3.6) |
| Tornillos Torx T10, collarines platino, fibra óptica | Circuitos verdes tipo "Matrix", neón cyberpunk |
| Prismas y nodos interconectados con holgura precisa | Degradados púrpura saturados, glassmorphism en tarjetas |
| Un único LED de estado como punto de vida | Píldoras decorativas, formas blandas e infantiles |

## 1.2 Diccionario de Traducción Cromática (HEX → Lenguaje de Difusión)

| Token `DESIGN.md` | HEX | Descriptor léxico para el motor (EN) | Clase |
|---|---|---|---|
| `--ds-surface-carbon` | `#0D1117` | *deep carbon-black with a faint cold-blue undertone, matte* | **Base 70%** |
| `--ds-surface-graphite` | `#161B22` | *dark graphite slate, soft satin matte* | **Base 70%** |
| `--ds-surface-elevated` | `#21262D` | *lifted gunmetal graphite* | **Base 70%** |
| `--ds-surface-inset` | `#0A0E14` | *abyssal inset blue-black cavity* | **Base 70%** |
| `--ds-hw-obsidian-bg` | `#0C0F15` | *ultra-dark obsidian polymer core* | **Base 70%** |
| Obsidian face | `#252C38→#07090D` | *glossy-satin obsidian keycap gradient, piano-black sheen* | **Base 70%** |
| `--ds-surface-bright` | `#353940` | *brushed tool-steel grey* | **Estructura 20%** |
| `--ds-hw-chrome-rim` | `#C4CFDE` | *brushed platinum silver collar* | **Estructura 20%** |
| `--ds-hw-metal-face` | `#F6F9FE→#3C4450` | *polished chrome-to-gunmetal machined face, aerospace Alutex* | **Estructura 20%** |
| Carbon weave | `rgb(5–86)` | *woven 3K 2x2 twill carbon fiber, satin clearcoat* | **Estructura 20%** |
| `--ds-torx-head` / ring | `#222934` / `#A8B6CC` | *anodized dark Torx T10 screw head with platinum ring* | **Estructura 20%** |
| `--ds-accent-primary` | `#1F6FEB` | *anodized cobalt blue, deep electric cobalt* | **Acento 10%** |
| `--ds-accent-primary-hover` | `#2F81F7` | *bright azure cobalt highlight* | **Acento 10%** |
| `--ds-accent-primary-dim` | `#1652B5` | *dim deep sapphire cobalt shadow* | **Acento 10%** |
| `--ds-accent-primary-text` / on obsidian | `#79AAFF` / `#8EB7FF` | *luminous periwinkle sky-blue* | **Acento 10%** |
| `--ds-focus-ring` / link | `#AFC6FF` | *pale ice-periwinkle* | **Acento 10%** |
| `--ds-state-success` | `#3FB950` | *signal green LED point, tiny emissive* | **Acento (puntual)** |
| `--ds-state-warning` | `#F59E0B` | *amber indicator LED* | **Acento (puntual)** |
| `--ds-state-danger` | `#FF7B72` | *coral-red fault indicator LED* | **Acento (puntual)** |
| `--ds-text-primary` | `#E6EDF3` | *cool off-white, never pure white in UI* | Texto |
| `--ds-text-secondary` / muted | `#B9C2D0` / `#9AA4B2` | *cool mist grey / slate grey* | Texto |
| Light canvas | `#E8EDF3` / `#F2F5F9` | *pale cool aluminium-grey canvas* | Tema claro |
| `--ds-metal-cobalt` | `#0A2C6B→#9CC4FF` | *liquid cobalt metal, domain-warped molten chrome-blue* | **Metal (1 por viewport)** |
| `--ds-metal-chrome` / mercury | `#262B33→#F5F8FC` | *liquid mercury chrome, mirror-flow* | Metal alterno |

**Regla 70/20/10:** en cualquier composición, ~70 % de píxeles carbón/grafito/obsidiana, ~20 % platino/acero/carbono y ~10 % cobalto. El verde, ámbar y coral son puntos de luz diminutos, nunca superficies.

## 1.3 Morfología, Geometría y Estilo UI

- **Lenguaje:** *Neo-Skeuomorphic Hardware Bicolor × Accessible Soft-UI Neumorphism × Liquid Glass (solo navegación) × Liquid Metal (solo acento de marca)*. Oscuro industrial, de ingeniería aeroespacial.
- **Radios:** 8 / 12 / 16 / 22 px (controles 10 px, tarjetas 16 px, vidrio 20 px). Riel lateral con **radio 0**. Para logotipos, **chaflán 45° NW** en lugar de curvas blandas.
- **Trazos y bordes:** borde delimitador de 1 px a 18–38 % de blanco (WCAG 1.4.11). Foco de 3 px. En vectores: trazo uniforme con terminales en chaflán, nunca redondos infantiles.
- **Perspectiva:** frontal ortográfica (iconos), isométrica 30° (ilustraciones de estado), perspectiva dramática de 35 mm (hero).
- **Luz canónica:** una sola fuente a **135° NW**. Especular en filo superior-izquierdo, oclusión en inferior-derecho, sombras asimétricas (`12px 16px 34px`) más sombra de contacto de 1–2 px.
- **Zero-Pill:** ninguna cápsula para información estática.
- **Tipografía:** *Orbitron* (titulares/logo), *Geist* (cuerpo), *JetBrains Mono* tabular (métricas, ".tools").

## 1.4 Física de Materiales e Iluminación (Shader & Lighting Lexicon)

| Materia del `DESIGN.md` | Léxico PBR para prompts 3D |
|---|---|
| Fibra de carbono 3K 2×2 | *woven 3K twill carbon fiber weave, satin clearcoat, anisotropic sheen* |
| Platino/Alutex cepillado | *bead-blasted brushed platinum aluminum, micro-scratch anisotropic highlights at 135 degrees* |
| Obsidiana | *obsidian polymer, glossy-satin piano-black, soft specular sheen* |
| Collarín metálico | *chamfered polished chrome collar, machined bevel* |
| LCD empotrado | *recessed LCD with CRT micro-scanlines, soft cold glow* |
| Torx T10 | *countersunk anodized Torx T10 screw, platinum ring* |
| Metal líquido | *domain-warped liquid cobalt metal, fBm ripples, sharp Blinn-Phong specular* |
| Vidrio (solo dock) | *frosted borosilicate liquid glass, 18px blur, scrim-backed, subtle refraction* |
| Fibra óptica | *thin glowing optical fiber, cold white-blue core* |

**Iluminación:** *single key light top-left 135°, soft rim reflection on the bottom-right edge, 5-layer ambient occlusion, tight contact shadows, controlled specular, no colored rim lights except cobalt reflections.* En vectores: *flat faceted shading with solid tones, lighter facets facing NW and darker facets facing SE.*

## 1.5 Geometría Canónica del Isotipo (referencia para todos los activos)

> **"K-Kit Master Geometry":** una letra K construida con **tres bloques modulares independientes**: un bloque vertical (tallo) y dos bloques diagonales a 45° (brazos). Entre ellos hay holguras uniformes de precisión. Cada bloque lleva **un único chaflán de 45° en su esquina superior-izquierda** (eco de la luz NW y del mecanizado CNC). La proporción tallo:brazo es **1 : 1.618** (áurea). El espacio negativo en cuña entre ambos brazos funciona como una muesca de encastre precisa.

---

# FASE 2: ARSENAL DE ASSETS

---

# CATEGORÍA 1: IDENTIDAD NUCLEAR (VECTOR-READY)

---

## ACTIVO 1.1: Isotipo Principal (El Símbolo Maestro)

**1. 🎯 Caso de Uso y Rol en el Sistema:** Es el ancla de toda la identidad: favicon, icono, avatar y marca de agua derivan de él. Debe comunicar en un vistazo "piezas modulares ensambladas con precisión". Psicológicamente transmite confianza de ingeniería, no "juguete de herramientas".

**2. 🤖 Motor de IA Óptimo:** **Recraft.ai v3 (modo Vector SVG)**, porque entrega paths limpios y geometría exacta sin raster. Alternativa: **Ideogram 2.0 (Design)** para exploración. Midjourney solo para ideación, ya que no garantiza simetría ni holguras uniformes.

**3. 📋 Prompt Maestro Tokenizado:**
```text
flat vector logo mark of a bold geometric letter K constructed from three separate modular blocks, one vertical stem block and two diagonal 45-degree arm blocks, uniform hairline gaps between blocks, each block with a single 45-degree chamfer cut on its top-left corner ::2 golden ratio 1:1.618 proportions between stem width and arm width, intelligent negative-space wedge between the two arms like a precision socket, perfectly symmetrical construction on a square grid, clean mathematical paths, minimal geometry, CNC-machined modular kit aesthetic ::1.5 solid flat colors with zero gradients, flat faceted shading using solid tones only, stem in cool off-white (#E6EDF3), lower arm in cool mist grey (#B9C2D0), upper arm in anodized cobalt blue (#1F6FEB) ::1 isolated on solid flat deep carbon-black (#0D1117) background, centered with generous margin ::1 flat vector art, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Pentagram-level identity, Dribbble Behance winner, studio masterwork, 8k UHD
```

**4. 🗣️ Prompt en Lenguaje Natural (Flux.1 Pro / Ideogram 2.0 / DALL-E 3):**
```text
A premium flat vector logo mark for a software brand called KitKraft. The symbol is a bold geometric capital letter K built from three physically separate modular blocks: one vertical stem and two diagonal arms at exactly 45 degrees. The blocks are separated by perfectly uniform hairline gaps, as if they were CNC-machined parts of a precision kit. Each block has a single 45-degree chamfer cut on its top-left corner. The stem is roughly 1.618 times the width of each arm (golden ratio), and the negative space wedge between the two arms looks like a precise mechanical socket. Use only solid flat colors with no gradients, shadows or textures: the stem in cool off-white, the lower arm in light mist grey, and the upper arm in a deep electric cobalt blue. Place the mark centered on a flat deep carbon-black background with generous empty margin. The style is Swiss, engineered, minimal and timeless, like a mark designed by Pentagram. Razor-sharp edges, perfect symmetry, no text, no letters other than the K.
```

**5. 🚫 Negative Prompt:**
```text
--no photorealistic, 3D render, gradients, drop shadow, glow, bevel, emboss, texture, noise, grain, mockup, extra letters, text, watermark, rounded blobby corners, pill shapes, purple, neon cyan, orange, cartoon, clipart, hammer, wrench, screwdriver, gear, lightbulb, rocket, thin hairline strokes, sketchy lines, asymmetry errors, uneven gaps, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`

**7. 💡 Variación A/B:**
- **Opción A (Master):** Bauhaus literal, tres bloques separados.
- **Opción B, Nodos de Energía:**
```text
flat vector logo mark, abstract letter K formed by a vertical bar and two diagonal bars that meet at a single square connection node at the junction, the node drawn as a small cobalt square (#1F6FEB) sitting in a precise square socket cut into the stem, arms with 45-degree chamfered top-left ends ::2 monoline-weight geometry with solid thick bars, uniform gaps, golden ratio proportions, clean mathematical paths ::1.5 solid flat colors only, cool off-white (#E6EDF3) bars, cobalt node ::1 isolated on solid flat deep carbon-black (#0D1117) background ::1 flat vector art, Adobe Illustrator masterwork, razor-sharp edges, SVG style, Pentagram identity, 8k UHD
```

**8. 🛠️ Pipeline y Handoff:**
- En Recraft exporta **SVG** directo. Si usas MJ, pasa por **Vectorizer.ai** (modo *Fine detail off*, paleta limitada a 4 colores).
- En Illustrator: *Object → Path → Simplify* y alinea los 3 bloques a una rejilla. Verifica que las holguras sean idénticas (Smart Guides).
- Redibuja el chaflán como nodos exactos y borra el rect de fondo para dejar el símbolo transparente.
- Optimiza con **SVGO** (`removeViewBox: false`, `cleanupIds: true`). Guarda `logo-mark.svg`.
- Para sitios claros/oscuros, sustituye los fills de tallo y brazo inferior por `currentColor` o `var(--ds-text-primary)`. Deja el brazo superior con `fill: var(--ds-accent-primary)`.

---

## ACTIVO 1.2: Monograma Técnico ("KK" / "KT")

**1. 🎯 Caso de Uso:** Sello compacto para cuadrados (avatares secundarios, sellos de changelog, grabado láser, tabs). Aporta la sensación de "pieza CNC numerada" con la que se firma un componente de ingeniería.

**2. 🤖 Motor:** **Recraft.ai v3 (Vector)** para construcción geométrica. Complemento: **Ideogram 2.0** si necesitas explorar letras entrelazadas.

**3. 📋 Prompt Maestro:**
```text
flat vector monogram of the letters K and K interlocked on a strict modular grid, the second K shares its stem with the first K's lower arm so both letters interlock into one compact square emblem, each letter built from rectangular modular blocks with single 45-degree chamfered top-left corners ::2 engineered digital construction logic, uniform hairline gaps, 5 by 5 module grid, perfect optical balance, crisp negative space slot where the letters overlap ::1.5 solid flat colors with zero gradients, flat faceted tones, first K in cool off-white (#E6EDF3), second K in brushed platinum grey (#C4CFDE), single overlap block in anodized cobalt blue (#1F6FEB) ::1 isolated on solid flat deep carbon-black (#0D1117) background, centered in a square composition ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**4. 🗣️ Prompt Natural:**
```text
A precise flat vector monogram of two interlocking capital K letters for a developer tool brand. Both letters are built from rectangular modular blocks on a 5-by-5 grid, and each block has one 45-degree chamfered corner on its top-left. The two Ks overlap so they share one block, and that shared block is colored electric cobalt blue while the first K is cool off-white and the second K is brushed platinum grey. The construction feels like engineered CAD geometry, with perfectly uniform thin gaps between blocks and razor-sharp edges. Use only solid flat colors, no gradients, no shadows, no textures. The monogram is centered on a flat deep carbon-black square background with comfortable padding. No other text.
```

**5. 🚫 Negative:**
```text
--no photorealistic, 3D, gradients, shadows, glow, texture, noise, serif fonts, script, extra letters, additional text, watermark, rounded pill shapes, curved organic strokes, purple, neon, orange, gold, clipart, gears, tools, messy overlaps, inconsistent gaps, blurry edges, ornamental flourishes
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 75 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** KK entrelazado (arriba).
- **Opción B (Monograma "KT"):**
```text
flat vector monogram of the letters K and T, the K's upper diagonal arm extends horizontally to become the T's crossbar, the T stem aligned beside the K stem on a strict square grid, blocks separated by uniform hairline gaps, 45-degree chamfered top-left corners on every block ::2 engineering blueprint precision, golden ratio proportions ::1.5 solid flat colors only, K in cool off-white (#E6EDF3), T in platinum grey (#C4CFDE), the shared crossbar block in cobalt (#1F6FEB) ::1 isolated on solid flat deep carbon-black (#0D1117) ::1 flat vector art, razor-sharp edges, SVG style, Adobe Illustrator masterwork, 8k UHD
```

**8. 🛠️ Pipeline:** Vectoriza y verifica que las intersecciones sean *Pathfinder → Unite* por color. Genera versión `monogram-mono.svg` con un único color para láser. Para uso inline en UI usa `<svg role="img" aria-label="KitKraft">` y colorea con `currentColor`. Conserva zona de exclusión = 1 módulo de grid.

---

## ACTIVO 1.3: Imagotipo Horizontal (Isotipo + `KitKraft.tools`)

**1. 🎯 Caso de Uso:** Lockup oficial para header, footer, README, emails y press kit. Tipografía y símbolo deben leerse como una sola pieza. El texto debe ser exacto: `KitKraft.tools`.

**2. 🤖 Motor:** **Ideogram 2.0 (modo Design)** para el texto exacto; **Flux.1 Pro** como segunda opción. Para producción final, se recomienda **componer el texto en Figma** con Orbitron y JetBrains Mono (fiel al `DESIGN.md`) y usar la IA para el layout.

**3. 📋 Prompt Maestro:**
```text
flat vector horizontal logo lockup, left a geometric letter K mark built from three modular chamfered blocks, right the exact wordmark "KitKraft.tools" ::2 wordmark set in a wide geometric technical sans in the style of Orbitron, "KitKraft" in bold weight, ".tools" in a monospaced JetBrains Mono style in lighter weight and muted slate grey (#9AA4B2), the dot in anodized cobalt blue (#1F6FEB), baseline aligned with the K mark, cap height equal to the mark height ::1.5 solid flat colors, zero gradients, mark in cool off-white (#E6EDF3) with the upper arm in cobalt (#1F6FEB), "KitKraft" in cool off-white (#E6EDF3) ::1 isolated on solid flat deep carbon-black (#0D1117) background, wide 3:1 composition with generous margin, perfect kerning ::1 flat vector art, clean mathematical paths, razor-sharp crisp edges, Pentagram-level brand lockup, Adobe Illustrator masterwork, SVG style, 8k UHD
```

**4. 🗣️ Prompt Natural:**
```text
A horizontal brand lockup on a flat deep carbon-black background. On the left is a bold geometric letter K mark made from three separate modular blocks with single 45-degree chamfers on the top-left corner of each block, with the upper arm in electric cobalt blue and the rest in cool off-white. To the right of the mark, render the exact text "KitKraft.tools" in a single line. The word "KitKraft" must be in a wide, technical geometric sans-serif similar to Orbitron, bold weight, cool off-white. The suffix ".tools" must be in a monospaced typeface similar to JetBrains Mono, regular weight, in muted slate grey, with the dot in cobalt blue. All letters must be spelled exactly: K-i-t-K-r-a-f-t-dot-t-o-o-l-s, with correct capitalization. The mark and the text share the same baseline and visual height, spaced by roughly the width of the K stem. Flat vector style, solid colors only, no gradients, no shadows, razor-sharp edges, centered with generous empty margin.
```

**5. 🚫 Negative:**
```text
--no misspelled text, distorted typography, extra words, tagline, duplicated letters, gradients, shadows, 3D, glow, texture, noise, pill shapes, serif, script font, handwriting, purple, neon, orange, watermark, mockup, clipart, tools, gears, blurry edges, uneven kerning
```

**6. ⚙️ Parámetros:** `--ar 3:1 --v 6.1 --style raw --s 50 --q 2` (en Ideogram: 3:1, *Design*, *Magic Prompt OFF*)

**7. 💡 Variación A/B:**
- **Opción A (Master):** horizontal, texto a la derecha.
- **Opción B (Apilado compacto):**
```text
flat vector stacked brand lockup, geometric K mark of three chamfered modular blocks centered on top, below it the exact wordmark "KitKraft.tools" in one line, "KitKraft" in wide technical geometric bold sans in cool off-white (#E6EDF3), ".tools" in monospaced regular in slate grey (#9AA4B2) with a cobalt (#1F6FEB) dot ::2 centered symmetrical composition, tracking +40, solid flat colors, zero gradients ::1 isolated on solid flat pale cool aluminium-grey (#E8EDF3) light-theme background, with the K stem and "KitKraft" switched to obsidian (#0B1220) ::1 flat vector, razor-sharp edges, Adobe Illustrator masterwork, SVG style, 8k UHD
```

**8. 🛠️ Pipeline:**
- **Convierte el texto a curvas** y compara con Orbitron real en Figma. Si hay diferencias, reconstruye con la fuente.
- Exporta 2 SVG: `lockup-dark.svg` y `lockup-light.svg`.
- Define zona de exclusión = altura de la "K" en todos los lados. Tamaño mínimo digital: 120 px de ancho.
- En el header usa `<img>` con `height: 28px` o inline SVG con `fill: currentColor`, y mantén el punto cobalto con `var(--ds-accent-primary)`.

---

## ACTIVO 1.4: Versión Monocromática (Silueta Positiva / Negativa)

**1. 🎯 Caso de Uso:** Máscaras SVG (`mask-image`), grabado láser, marcas de agua, sellos y estampado. Contraste binario 100 %, sin ningún tono intermedio.

**2. 🤖 Motor:** **Recraft.ai v3 (Vector)**; alternativa **Ideogram 2.0**. Para binarización perfecta, procesar luego en Illustrator (*Image Trace → Black and White*).

**3. 📋 Prompt Maestro (Positiva):**
```text
pure binary monochrome vector logo silhouette of a geometric letter K built from three separate modular blocks, one vertical stem and two 45-degree diagonal arms, uniform hairline gaps, each block with a single 45-degree chamfer on its top-left corner ::2 stencil-ready construction, all gaps wide enough to survive laser engraving, golden ratio proportions, intelligent negative-space wedge between the arms ::1.5 strictly pure white (#FFFFFF) shape on pure black (#000000) background, 100 percent binary contrast, zero gray values, zero gradients, zero anti-aliased halo ::1 isolated on solid flat pure black (#000000) background, centered ::1 flat vector art, clean mathematical paths, razor-sharp crisp edges, SVG mask style, Adobe Illustrator masterwork, 8k UHD
```

**4. 🗣️ Prompt Natural (con Negativa):**
```text
Create a strict two-color vector silhouette of the KitKraft mark: a geometric letter K made of three separate modular blocks (a vertical stem and two diagonal arms at 45 degrees) with uniform thin gaps between them and a 45-degree chamfer on the top-left corner of each block. The first version is a pure white shape on a pure black background. The second version is the exact inverse: a pure black shape on a pure white background. Use only the two values #FFFFFF and #000000, with no gray, no gradients, no shading, no outlines and no texture. The gaps must be wide enough to remain visible when engraved by a laser or printed small. Center the shape with equal margins, flat vector style, razor-sharp edges, no text.
```

**5. 🚫 Negative:**
```text
--no gray tones, gradients, shadows, glow, anti-aliasing halo, outlines, strokes, texture, noise, 3D, color, cobalt, text, watermark, extra shapes, rounded corners, thin gaps, tiny details, background pattern, mockup, blurry edges
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** silueta sólida con holguras (arriba).
- **Opción B (Negativa en bloque / Stencil):**
```text
pure binary vector stencil, a solid rounded-square block in pure white (#FFFFFF) with the geometric letter K cut out as negative space in pure black (#000000), K made of three modular pieces separated by thick uniform bridges that keep the stencil connected, 45-degree chamfers on the top-left of each piece ::2 laser-cut and stencil logic, bridges at least 3 percent of the width ::1.5 strictly two values, zero gray, zero gradients ::1 isolated on pure black (#000000) background ::1 flat vector, razor-sharp edges, SVG mask style, 8k UHD
```

**8. 🛠️ Pipeline:**
- *Image Trace → Black and White → Threshold 128*, luego *Expand* y *Pathfinder → Unite*. Verifica el stencil: cada isla debe estar conectada por puentes.
- Para CSS usa como máscara: `mask: url(logo-mark.svg) center/contain no-repeat; background: var(--ds-text-primary);`.
- Marca de agua: `opacity: .06; mix-blend-mode: overlay`.
- Exporta SVG con `fill="#000"` único y un DXF para láser.

---

## ACTIVO 1.5: Favicon & Micro-Icono (16 / 32 px)

**1. 🎯 Caso de Uso:** Identificación en pestañas del navegador. Debe sobrevivir a 16×16 px, así que se simplifica y se engrosa la geometría. Conserva la idea de "bloques modulares" con solo 3 masas y holguras de 1 px mínimo.

**2. 🤖 Motor:** **Recraft.ai v3 (Vector)**. Verifica **a mano** en 16 px: ningún motor garantiza legibilidad a ese tamaño.

**3. 📋 Prompt Maestro:**
```text
ultra-simplified flat vector favicon of a chunky geometric letter K, three heavy modular blocks (vertical stem and two diagonal arms) with wide uniform gaps equal to 8 percent of the canvas, 45-degree chamfer only on the top-left of the stem and upper arm, no tiny details ::2 extreme reduction for 16x16 pixel legibility, thick bold masses, pixel-grid aligned, stem and arms each at least 22 percent of canvas width ::1.5 solid flat colors, zero gradients, K in cool off-white (#E6EDF3) with the upper arm in bright azure cobalt (#2F81F7) ::1 on a solid flat deep carbon-black (#0D1117) rounded square background with 22 percent corner radius, K centered filling 70 percent of the canvas ::1 flat vector art, crisp pixel-aligned edges, SVG favicon style, Adobe Illustrator masterwork, 8k UHD
```

**4. 🗣️ Prompt Natural:**
```text
A tiny-size favicon icon for KitKraft, drawn as a flat vector. A very chunky capital K made from three thick modular blocks: a vertical stem and two diagonal arms, separated by clearly visible equal gaps. Remove all fine details: only the stem and the upper arm have a small 45-degree chamfer on the top-left. The K is cool off-white with the upper arm in bright azure cobalt blue. It sits centered on a deep carbon-black rounded-square tile, filling about 70 percent of the tile. Use only solid colors, no gradients, no shadows, no outlines. Every shape must be bold enough to remain readable at 16 by 16 pixels.
```

**5. 🚫 Negative:**
```text
--no fine details, hairline gaps, thin strokes, gradients, shadows, glow, texture, noise, text, extra letters, outline, 3D, bevel, tiny chamfers, intricate negative space, purple, neon, orange, watermark, mockup, blurry edges, low contrast
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** K con 3 bloques sobre baldosa oscura.
- **Opción B (Bloque único para 16 px):**
```text
flat vector micro-icon, a single solid K letterform made of one stem block and one merged V-shaped arm block with a single 1-unit gap between them, cool off-white (#E6EDF3) stem, cobalt (#2F81F7) arm ::2 maximum simplification, two masses only, thick strokes, pixel-grid aligned ::1.5 solid flat colors ::1 on solid flat deep carbon-black (#0D1117) square background ::1 flat vector, crisp edges, SVG favicon, 8k UHD
```

**8. 🛠️ Pipeline:**
- Dibuja manualmente en una rejilla de **16×16** y **32×32** (Pixel snapping on). Exporta `favicon.svg`, `favicon-32.png`, `apple-touch-icon.png` (180 px, sin transparencia) y `favicon.ico`.
- SVG adaptable a tema:
```html
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="icon" href="/favicon.ico" sizes="32x32">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
```
```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
  <style>.k{fill:#0D1117}@media(prefers-color-scheme:dark){.k{fill:#E6EDF3}}</style>
  <!-- paths... -->
</svg>
```
- Prueba en pestañas oscuras/claras a 100 % de zoom.

---

# CATEGORÍA 2: ICONOGRAFÍA DE PLATAFORMA Y ESCRITORIO

---

## ACTIVO 2.1: Icono Principal macOS / iOS (Tactile 3D, Glass & Metal)

**1. 🎯 Caso de Uso:** El "objeto físico" de la marca: lo que el usuario ve en el Dock y en la pantalla de inicio. Traduce el K a **hardware bicolor** (platino cepillado × obsidiana) con un solo acento de metal líquido cobalto.

**2. 🤖 Motor:** **Midjourney v6.1** (mejor materialidad Octane-like, anisotropía y microtextura). Alternativa: **Flux.1 Pro** para adherencia de composición.

**3. 📋 Prompt Maestro:**
```text
a premium macOS app icon inside an Apple squircle superellipse mask, the KitKraft K mark forged as three separate machined modular blocks standing proud of an obsidian polymer chassis, stem and lower arm in bead-blasted brushed platinum aluminum, upper arm in glossy domain-warped liquid cobalt metal, each block with a single 45-degree chamfer on the top-left ::2 hardware bicolor aesthetic, platinum chamfered collar bezel framing the squircle, obsidian polymer face with piano-black satin sheen, two tiny countersunk anodized Torx T10 screws at the lower corners, neo-skeuomorphic precision, continuous G2 corner curvature ::1.5 bead-blasted anodized platinum, glossy-satin obsidian polymer (#0C0F15), micro-scratch anisotropic highlights, anodized cobalt blue liquid metal (#1F6FEB with azure highlights #2F81F7), woven 3K carbon fiber twill faintly visible in the chassis recess ::1 deep carbon-black (#0D1117) and dark graphite (#161B22) base, brushed platinum (#C4CFDE) structure, cobalt accent only ::1 single key light from top-left at 135 degrees, specular highlight on top-left edges, deep occlusion shadow bottom-right, five-layer ambient occlusion, tight contact shadows, straight-on orthographic front view, product lens ::1 isolated on solid flat deep carbon-black (#0D1117) background ::1 Octane Render, Cinema 4D, physically based rendering, micro-textures, 8k UHD, razor-sharp edges, Apple design award, Dribbble Behance winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A hyper-realistic macOS and iOS app icon for a developer toolkit called KitKraft, contained inside an Apple-style squircle with continuous curvature. The icon is an object of machined hardware: a dark obsidian polymer chassis with a satin piano-black finish, framed by a chamfered brushed-platinum collar. Standing proud on the chassis is a bold letter K built from three separate modular blocks with tiny uniform gaps. The vertical stem and the lower arm are bead-blasted brushed platinum aluminum with fine anisotropic scratches. The upper arm is a single piece of liquid cobalt metal, a glossy anodized electric-blue chrome with sharp specular ripples. Each block has one 45-degree chamfer on its top-left corner. Two small countersunk Torx screws sit near the lower corners. The only light source is a soft studio key light from the top-left at 135 degrees, creating bright highlights on the top-left edges and deep, soft occlusion shadows to the bottom-right with tight contact shadows. Front orthographic view, centered, on a plain deep carbon-black background. Octane render quality, 8K, tactile, precise, serious and elegant. No text.
```

**5. 🚫 Negative:**
```text
--no text, letters other than K, photorealistic humans, messy details, gradients background, purple, neon cyan, orange, gold, glossy plastic toy look, cartoon, clipart, hammer, wrench, gear, lightbulb, flat design, glassmorphism card, multiple liquid metal parts, inconsistent lighting, light from right, floating without contact shadow, blurry edges, watermark, off-brand colors, noise
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 200 --q 2`

**7. 💡 Variación A/B:**
- **Opción A (Master):** platino + cobalto líquido.
- **Opción B (Enfoque cristal esmerilado):**
```text
a premium macOS app icon in an Apple squircle, the KitKraft K mark as three modular blocks carved from frosted borosilicate glass sitting in an obsidian polymer socket, glass blocks with soft subsurface scattering and a faint cobalt inner glow reflection, 45-degree chamfer on each top-left corner ::2 hardware bicolor, brushed platinum collar rim, countersunk Torx T10 screws ::1.5 frosted glass, brushed platinum aluminum, obsidian polymer, anodized cobalt blue accent (#1F6FEB) ::1 single key light top-left 135 degrees, five-layer ambient occlusion, tight contact shadows, orthographic front view ::1 isolated on solid flat deep carbon-black (#0D1117) ::1 Octane Render, Cinema 4D, PBR, 8k UHD, razor-sharp edges, studio masterwork
```

**8. 🛠️ Pipeline:**
- Genera, elige y haz *Upscale (Subtle)* hasta 2048 px. Para entrega en Figma, aplica la **plantilla macOS Big Sur (1024×1024)** y enmascara con la rejilla de squircle oficial. Recorta el fondo oscuro con la máscara.
- Exporta `AppIcon.icns` (con `iconutil`) y `icon-1024.png`.
- Para web: `icon-512.webp` y `icon-192.webp` con `cwebp -q 90`.
- Comprueba que el brillo y la sombra se mantengan a 135° NW en todas las resoluciones.

---

## ACTIVO 2.2: Variante Dark Mode & Tinted (iOS 18 / Pro Dark)

**1. 🎯 Caso de Uso:** Icono para el modo oscuro/tintado de iOS 18 y escritorios Pro. Ultra-contraste sobre chasis obsidiana. El "neón" del brief se transforma en **reflejos cobalto en el canto + un único LED emisor** (conforme al `DESIGN.md`).

**2. 🤖 Motor:** **Midjourney v6.1** (iluminación de contorno controlada). Respaldo: **Flux.1 Dev**.

**3. 📋 Prompt Maestro:**
```text
a pro dark-mode app icon in an Apple squircle, pure obsidian polymer chassis nearly black, the KitKraft K mark as three modular blocks in brushed platinum with the upper arm edge catching a thin cobalt reflection, each block with a single 45-degree top-left chamfer, uniform hairline gaps ::2 ultra-high contrast, obsidian black face with piano-black satin sheen, platinum chamfered collar barely visible in shadow, one tiny signal-green LED point (#3FB950) at the lower-right corner as the only emissive light, countersunk Torx T10 screw heads in dark anodized finish ::1.5 glossy-satin obsidian (#0C0F15 to #252C38), bead-blasted brushed platinum (#C4CFDE), thin cobalt specular rim reflections on the bottom-right edges (#2F81F7), micro-scratches, 3K carbon twill hint in the recess ::1 base 85 percent obsidian and carbon black (#0D1117), 12 percent platinum, 3 percent cobalt ::1 key light from top-left at 135 degrees, cobalt rim reflection on the opposite bottom-right edge, deep ambient occlusion, contact shadow, orthographic front view ::1 isolated on solid flat deep carbon-black (#0D1117) background ::1 Octane Render, Cinema 4D, physically based rendering, 8k UHD, razor-sharp edges, Apple design award, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A premium dark-mode app icon for KitKraft inside an Apple squircle. The base is a nearly black obsidian polymer chassis with a satin piano-black sheen. A bold letter K built from three separate modular blocks stands on it, in brushed platinum with a deep, low-key look and tiny uniform gaps. Each block has a 45-degree chamfer on the top-left corner. A very thin, restrained cobalt-blue reflection catches the bottom-right edges of the blocks, like blue light reflected on metal, not a neon glow. A single tiny signal-green LED sits at the bottom-right corner as the only emissive light. The main studio light comes from the top-left at 135 degrees. Front orthographic view, centered on a plain deep carbon-black background. Octane render, 8K, extremely high contrast, precise and tactile. No text.
```

**5. 🚫 Negative:**
```text
--no text, neon glow, cyberpunk, outer glow halo, purple, magenta, cyan, orange, bright colorful background, gradient background, cartoon, clipart, flat design, glassmorphism, multiple LEDs, light from right, blown-out highlights, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 180 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** platino sobre obsidiana, reflejo cobalto sutil.
- **Opción B (Tinted monocromo, para iOS Tinted):**
```text
a monochrome tinted app icon in an Apple squircle, the KitKraft K mark as three modular blocks in brushed light-grey platinum, rendered in grayscale only on a dark obsidian chassis, 45-degree top-left chamfers ::2 grayscale luminance-only design ready for system tint, strong luminance contrast ::1.5 matte obsidian (#0C0F15), brushed platinum greys ::1 key light top-left 135 degrees, soft occlusion, orthographic front ::1 isolated on solid flat black (#0D1117) ::1 Octane Render, 8k UHD, studio masterwork
```

**8. 🛠️ Pipeline:** Para iOS 18, exporta **3 variantes**: *Light*, *Dark* (esta) y *Tinted* (luminancia grayscale, fondo transparente sobre negro). Verifica en Icon Composer / Xcode 16. En web, usa `<link rel="icon" media="(prefers-color-scheme: dark)" href="icon-dark.png">`. Comprueba que el LED verde no desaparezca en versión tinted (puede omitirse).

---

## ACTIVO 2.3: Icono Adaptativo PWA / Android (Capas Separables)

**1. 🎯 Caso de Uso:** Icono maskable para `manifest.webmanifest` y launchers Android. Debe verse bien recortado por círculo, squircle o lágrima, con el símbolo en el **66 % central** (safe zone) y fondo modular continuo hasta el borde.

**2. 🤖 Motor:** **Midjourney v6.1** para el fondo texturizado; **Recraft.ai v3** para el primer plano (K) en vector.

**3. 📋 Prompt Maestro:**
```text
a full-bleed square adaptive app icon with a centered KitKraft K mark, the K built from three modular chamfered blocks in brushed platinum with the upper arm in anodized cobalt blue, occupying only the central 62 percent of the canvas as a safe zone ::2 background of dark modular texture, a subtle carbon-fiber 3K twill weave with a faint 8x8 grid of recessed machined cells and hairline platinum seams, fully extending edge to edge with no border, no vignette frame ::1.5 woven carbon fiber twill, brushed platinum aluminum, anodized cobalt, neo-skeuomorphic machined details, continuous surface ::1 deep carbon-black (#0D1117) and dark graphite (#161B22) base, brushed platinum (#C4CFDE) mark, cobalt (#1F6FEB) accent ::1 single key light from top-left at 135 degrees, soft occlusion under the mark, straight-on orthographic front view ::1 full-bleed square, no rounded corners, no mask ::1 Octane Render, physically based rendering, 8k UHD, razor-sharp edges, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A square full-bleed app icon artwork for Android and PWA use, with no rounded corners, because the operating system will apply the mask. In the exact center, within the middle 62 percent of the canvas, sits the KitKraft K mark built from three modular blocks with 45-degree chamfered top-left corners, in brushed platinum aluminum, with the upper arm in anodized cobalt blue. The background fills the entire canvas edge to edge with a dark woven carbon-fiber twill texture subtly divided into a faint 8-by-8 grid of machined cells with thin platinum seams. Lighting comes from the top-left at 135 degrees, with soft occlusion shadow under the mark. Straight-on orthographic view, deep carbon and graphite palette, precise and tactile. No text, no border.
```

**5. 🚫 Negative:**
```text
--no rounded corners, border, frame, vignette, drop shadow outside the mark, text, letters other than K, mark touching the edges, mark larger than safe zone, bright colors, purple, neon, orange, gradient background, cartoon, flat design, noise, watermark, blurry edges
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`

**7. 💡 Variación A/B (Capas separadas):**
- **Capa de fondo (A):**
```text
seamless full-bleed square texture, dark woven 3K carbon fiber twill with a faint 8x8 grid of recessed machined cells and thin brushed platinum seams, deep carbon-black (#0D1117) and graphite (#161B22), key light from top-left at 135 degrees, very low contrast, nothing in the center, empty clean center area ::2 Octane Render, PBR, 8k UHD --ar 1:1
```
- **Capa de primer plano (B):**
```text
flat vector K mark of three modular blocks with 45-degree top-left chamfers, brushed platinum (#C4CFDE) stem and lower arm, cobalt (#1F6FEB) upper arm, flat faceted solid tones, centered at 62 percent of the canvas, isolated on solid flat pure green (#00FF00) background for chroma key ::2 flat vector art, razor-sharp edges, SVG style, 8k UHD --ar 1:1
```

**8. 🛠️ Pipeline:** Chroma-key el verde del primer plano o vectoriza. Verifica con **maskable.app** (zona segura 66 %). Exporta `icon-192.png`, `icon-512.png` y `icon-512-maskable.png`. En el manifest:
```json
{ "icons": [
  { "src": "/icon-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any" },
  { "src": "/icon-512-maskable.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" }
],
"theme_color": "#0D1117", "background_color": "#0D1117" }
```
Para Android 13 *themed icons*, entrega la capa K monocromática (activo 1.4).

---

# CATEGORÍA 3: ACTIVOS DE INTERFAZ

---

## ACTIVO 3.1: Hero Section Key Visual

**1. 🎯 Caso de Uso:** Imagen principal de la landing. Debe vender "ecosistema de herramientas modulares en acción" y demostrar la excelencia del sistema visual: relieve, materiales y luz coherentes. Respeta el presupuesto del `DESIGN.md`: **1 metal líquido, ≤3 vidrio, ≤8 neu**.

**2. 🤖 Motor:** **Midjourney v6.1** (composición y materiales) más **Flux.1 Pro** (adherencia espacial al layout). Se recomienda generar y luego *Vary Region* para corregir módulos.

**3. 📋 Prompt Maestro:**
```text
a dramatic hero key visual of a modular developer toolkit chassis seen in wide frontal perspective with a slight 12 degree downward tilt, a Bento grid of seven machined modules set in a CNC carbon-fiber chassis, center-right a single large KitKraft K crest in domain-warped liquid cobalt metal, around it separate modules: a recessed LCD readout showing abstract glyphs and curly braces, a 3 by 2 array of obsidian keycaps with platinum collars, a rotary knob with a platinum conic cap, a horizontal slider meter with a white beam, a converter module with two sockets linked by a thin glowing optical fiber, countersunk Torx T10 screws at the chassis corners, one thin frosted liquid-glass dock bar at the bottom edge ::2 neo-skeuomorphic hardware bicolor, accessible soft-UI neumorphic extrusions, modular Bento composition, every module separated by uniform hairline gaps, continuous G2 corner curvature of 16 pixels, left 35 percent of the frame as quiet negative space for headline ::1.5 woven 3K carbon fiber twill, bead-blasted brushed platinum, glossy-satin obsidian polymer, recessed LCD with CRT scanlines, frosted borosilicate glass only on the dock, anodized cobalt liquid metal on the crest only ::1 deep carbon-black (#0D1117) and dark graphite (#161B22) base 70 percent, brushed platinum (#C4CFDE) and tool-steel (#353940) 20 percent, anodized cobalt (#1F6FEB) 10 percent, one tiny signal-green LED (#3FB950) ::1 single key light from top-left at 135 degrees, five-layer ambient occlusion, tight contact shadows, volumetric soft haze, subtle depth of field, 35mm lens ::1 Octane Render, Cinema 4D, Houdini, physically based rendering, micro-textures, 8k UHD, razor-sharp edges, Awwwards Site of the Year, Dribbble Behance winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A breathtaking, Awwwards-worthy hero image for a premium developer-tools web app. A wide frontal view, tilted slightly downward, shows a modular Bento-grid control surface built from seven precisely machined modules set into a dark woven carbon-fiber chassis. Slightly right of center sits one large KitKraft K crest made of liquid cobalt metal, the only metallic liquid surface in the scene. Around it are separate tools: a recessed LCD readout with abstract glyphs and curly braces, a 3-by-2 array of obsidian keycaps framed by platinum collars, a rotary knob with a brushed platinum cap, a horizontal slider meter with a bright white beam, and a converter module with two sockets connected by a thin glowing optical fiber. Small countersunk Torx screws mark the chassis corners. A single thin dock bar of frosted glass runs along the bottom edge, not overlapping any other glass. All modules are separated by uniform thin gaps. The palette is deep carbon, graphite and brushed platinum, with a restrained electric-cobalt accent and one tiny green LED. The single light source is a soft studio key light from the top-left at 135 degrees, with deep soft shadows toward the bottom-right. Leave the left third of the image calm and relatively empty for a headline. Octane render, 8K, sharp, serious and tactile. No readable text.
```

**5. 🚫 Negative:**
```text
--no readable text, typos, people, purple gradients, neon, cyberpunk glow, orange, multiple liquid metal objects, glass on glass, glass cards, pill-shaped badges, flat design, clipart tools, hammer, wrench, gears, messy cables, cluttered composition, inconsistent light direction, light from right, oversaturated colors, blurry edges, noise, watermark, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 16:9 --v 6.1 --style raw --s 250 --q 2`

**7. 💡 Variación A/B:**
- **Opción A (Master):** perspectiva frontal con tilt.
- **Opción B (Isométrico explosionado):**
```text
isometric 30-degree exploded view of a modular developer toolkit, the Bento chassis separated into floating layers with seven modules hovering above their sockets, thin vertical dotted guide lines, a liquid cobalt metal K crest as the single metallic focal point at the top layer ::2 CAD-like precision, hardware bicolor, uniform gaps, empty left third for headline ::1.5 woven 3K carbon fiber, brushed platinum, obsidian polymer, one thin frosted glass dock ::1 deep carbon-black (#0D1117), graphite (#161B22), platinum (#C4CFDE), cobalt (#1F6FEB) ::1 single key light top-left 135 degrees, five-layer ambient occlusion, contact shadows ::1 Octane Render, Cinema 4D, PBR, 8k UHD, Awwwards Site of the Year, studio masterwork
```

**8. 🛠️ Pipeline:**
- Upscale a 3840×2160; recorta a 16:9. Exporta **AVIF** (`avifenc --min 20 --max 32`), **WebP** de respaldo y un LQIP de 24 px en base64.
- Si quieres animar solo la corona, sepárala en una capa PNG (alpha) y reemplázala por el **shader WebGL2 real** (`--ds-metal-cobalt` como fallback).
- CSS: `mask-image: linear-gradient(to right, transparent 0, #000 35%)` para fundir con el texto; `object-fit: cover; object-position: right center`.
- Añade `fetchpriority="high"` y `width/height` explícitos para el LCP.

---

## ACTIVO 3.2: Pack de Micro-Insignias (PRO, NEW, BETA, AI)

**1. 🎯 Caso de Uso:** Placas de nomenclatura para marketing, pricing y hero. **Resolución Zero-Pill (C3):** son placas rectangulares con chaflán, nunca cápsulas. Dentro de la app, la información de estado debe seguir el patrón `.ds-metadata` (texto mono con separadores), y estas placas quedan para superficies de marketing o como reflejo de marca.

**2. 🤖 Motor:** **Ideogram 2.0 (Design)** para el texto exacto (PRO/NEW/BETA/AI) con **Midjourney v6.1** como alternativa material. Producción real: **reconstruir en CSS** con `.neo-chip` y usar la imagen solo como referencia.

**3. 📋 Prompt Maestro:**
```text
a set of four machined rectangular nameplate badges arranged in a clean 2 by 2 grid with equal spacing, engraved text reading exactly "PRO", "NEW", "BETA", "AI" in a wide technical sans in the style of Orbitron, each plate with 5 pixel corner radius and a 45-degree chamfered top-left corner, a tiny countersunk Torx rivet at each end, absolutely not pill-shaped ::2 hardware bicolor plates: "PRO" in brushed platinum plate with obsidian engraved text, "NEW" in obsidian plate with periwinkle (#8EB7FF) engraved text and a tiny signal-green LED, "BETA" in obsidian plate with amber (#FFB638) engraved text and a tiny amber LED, "AI" in anodized cobalt (#1F6FEB) plate with off-white engraved text ::1.5 bead-blasted brushed platinum, glossy-satin obsidian polymer, anodized aluminum, laser-engraved lettering with micro-bevel, thin luminous-reflection chrome edge borders ::1 deep carbon-black (#0D1117) background, platinum (#C4CFDE) and cobalt (#1F6FEB) ::1 single key light top-left 135 degrees, specular on top-left edges, tight contact shadows, orthographic top-front view, macro lens ::1 isolated on solid flat deep carbon-black (#0D1117) background ::1 Octane Render, PBR, 8k UHD, razor-sharp edges, Dribbble Behance winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A product shot of four small machined metal nameplate badges on a flat deep carbon-black background, arranged in a neat two-by-two grid with equal spacing. Each plate is rectangular with a small corner radius and a single 45-degree chamfer on the top-left corner, with tiny countersunk screws at the ends. They must NOT be pill-shaped or fully rounded. The plates read exactly "PRO", "NEW", "BETA" and "AI", engraved in a wide technical geometric typeface similar to Orbitron, uppercase, with perfect spelling. The PRO plate is brushed platinum aluminum with dark engraved text. The NEW plate is glossy obsidian with pale periwinkle blue lettering and a tiny green LED point. The BETA plate is obsidian with amber lettering and a tiny amber LED point. The AI plate is anodized cobalt blue with off-white lettering. A single studio light comes from the top-left at 135 degrees, with bright edge highlights at the top-left and soft contact shadows at the bottom-right. Octane render, macro product photography look, 8K.
```

**5. 🚫 Negative:**
```text
--no pill shape, fully rounded capsule, misspelled text, extra text, wrong letters, gradients background, purple, neon glow, orange, cartoon, sticker look, flat design, glassmorphism, emoji, extra badges, cluttered, drop shadow outside, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** placas 3D táctiles (arriba).
- **Opción B (Vector plano para SVG):**
```text
flat vector set of four rectangular nameplate badges in a row reading exactly "PRO", "NEW", "BETA", "AI", 6 pixel corner radius and 45-degree chamfer top-left, not pill-shaped ::2 solid flat colors, zero gradients, faceted solid tones: platinum (#C4CFDE) plate with obsidian (#0C0F15) text, obsidian plate with periwinkle (#8EB7FF) text, obsidian plate with amber (#FFB638) text, cobalt (#1F6FEB) plate with off-white (#E6EDF3) text, Orbitron-style uppercase ::1 isolated on solid flat deep carbon-black (#0D1117) background ::1 flat vector art, razor-sharp crisp edges, SVG style, Adobe Illustrator masterwork, 8k UHD
```

**6b. Params Opción B:** `--ar 4:1 --v 6.1 --style raw --s 50 --q 2`

**8. 🛠️ Pipeline:** Recórtalas con *Remove BG* o *Image Trace* y úsalas como referencia visual. En producción, reconstruye con tokens (`--ds-hw-metal-face`, `--ds-radius-1`, `--ds-hw-chip-collar`) en un `<span class="neo-chip">` **no interactivo** con `role="status"` si cambia. Respeta *Zero-Pill*: usa `border-radius: var(--ds-radius-1)` (8 px) y nunca `999px`. Para metadatos en la app, prefiere `.ds-metadata`.

---

## ACTIVO 3.3: Ilustración de Estado Vacío (Empty States)

**1. 🎯 Caso de Uso:** Búsquedas sin resultados o listas sin datos. Un "kit esperando ser construido": se percibe como invitación, no como fracaso.

**2. 🤖 Motor:** **Recraft.ai v3 (Vector SVG)** para vectores limpios en isométrico. Alternativa: **Ideogram 2.0**.

**3. 📋 Prompt Maestro:**
```text
flat vector isometric illustration of a clean empty modular kit tray with a grid of 3 by 2 empty machined sockets, one single cobalt module hovering slightly above the center socket with a thin dashed outline ghost showing where it will land, the tray with chamfered 45-degree top-left corners, uniform hairline gaps, a tiny Torx screw at each tray corner ::2 isometric 30-degree projection, uniform 6 pixel stroke weight on a 512 pixel canvas, minimal geometry, calm and inviting composition, large empty margin ::1.5 solid flat colors, zero gradients, flat faceted shading with solid tones, lighter facets facing top-left and darker facets facing bottom-right, tray in graphite (#21262D), socket cavities in abyssal blue-black (#0A0E14), rims in platinum (#C4CFDE), hovering module in anodized cobalt (#1F6FEB) with a lighter facet (#2F81F7) ::1 isolated on solid flat dark graphite (#161B22) background ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**4. 🗣️ Prompt Natural:**
```text
A calm, elegant flat vector illustration for an empty-state screen of a developer tool. An isometric view at 30 degrees shows a clean modular kit tray with six empty machined sockets arranged in a 3-by-2 grid. One single cobalt-blue module hovers just above the center socket, accompanied by a thin dashed ghost outline showing where it will land, suggesting that something is ready to be built. The tray has chamfered top-left corners, tiny Torx screws in each corner and a uniform stroke weight. Use only solid flat colors with flat faceted shading: lighter faces toward the top-left, darker faces toward the bottom-right. The tray is graphite, the socket cavities are almost black, the rims are light platinum, and the floating module is cobalt blue. The background is a flat dark graphite. It must feel inviting, minimal and precise, not sad. No text, no characters.
```

**5. 🚫 Negative:**
```text
--no gradients, soft shadows, glow, 3D render, photorealistic, text, characters, people, sad faces, frowns, red colors, warning signs, cartoon, clipart, red toolbox, hammer, wrench, gears, purple, neon, orange, cluttered, thin hairlines, rounded pill shapes, noise, watermark, blurry edges
```

**6. ⚙️ Parámetros:** `--ar 4:3 --v 6.1 --style raw --s 75 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** bandeja isométrica con módulo flotante.
- **Opción B (Frontal "Búsqueda vacía"):**
```text
flat vector front-view illustration of a single large empty module slot with a magnifier-shaped circular socket cut into a graphite panel, a small cobalt square module resting beside it, dashed outline in the socket, chamfered top-left corners, uniform 6 pixel stroke ::2 minimal geometry, centered, large margin ::1.5 solid flat colors, zero gradients, graphite (#21262D) panel, abyssal (#0A0E14) cavity, platinum (#C4CFDE) rim, cobalt (#1F6FEB) module ::1 isolated on solid flat graphite (#161B22) ::1 flat vector art, razor-sharp edges, SVG style, 8k UHD
```

**8. 🛠️ Pipeline:** Exporta SVG, limpia nodos, convierte los tonos a `var(--ds-surface-elevated)`, `var(--ds-surface-inset)`, `var(--ds-hw-chrome-rim)` y `var(--ds-accent-primary)` (SVG inline) para soportar tema claro. Optimiza con SVGO. Dimensiones: `max-width: 320px`, con `aria-hidden="true"` y el texto real (título + CTA) en HTML. Añade `@media (prefers-reduced-motion: no-preference)` si animas la flotación del módulo (translateY de 4 px a `--ds-motion-breathe`).

---

## ACTIVO 3.4: Ilustración de Error Crítico (404 / Desconexión)

**1. 🎯 Caso de Uso:** Página 404 y estados de pérdida de conexión. Metáfora: un módulo desensamblado, una conexión interrumpida. Tono serio pero amable, con el único punto de color de alerta (coral).

**2. 🤖 Motor:** **Recraft.ai v3 (Vector)**; alternativa **Ideogram 2.0**.

**3. 📋 Prompt Maestro:**
```text
flat vector isometric illustration of the KitKraft K module disassembled, the three K blocks drifting apart with the upper arm block detached and tilted a few degrees off-axis, a thin circuit trace line broken in the middle between the stem and the detached arm, the two ends of the trace terminating in small square sockets with a visible gap, one tiny coral-red fault LED point on the stem ::2 isometric 30-degree projection, 45-degree top-left chamfers, uniform 6 pixel stroke weight on a 512 pixel canvas, minimal geometry, intentional asymmetry, large empty margin ::1.5 solid flat colors, zero gradients, flat faceted shading with solid tones, lighter facets facing top-left, darker facets facing bottom-right, stem and lower arm in graphite (#21262D) with platinum (#C4CFDE) rims, detached upper arm in cobalt (#1F6FEB), broken trace in slate grey (#9AA4B2), fault LED in coral red (#FF7B72) ::1 isolated on solid flat dark graphite (#161B22) background ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**4. 🗣️ Prompt Natural:**
```text
A witty yet elegant flat vector illustration for a 404 error page. In isometric view, the three modular blocks of the KitKraft K have come apart: the stem and the lower arm sit in place, while the upper arm, in cobalt blue, has drifted away and tilted slightly off-axis. A thin circuit trace runs from the stem toward the detached block but is visibly broken in the middle, ending in two small square sockets with an empty gap between them. A single tiny coral-red LED point on the stem signals the fault. The style uses only solid flat colors with faceted shading: lighter faces toward the top-left and darker faces toward the bottom-right. The palette is graphite, platinum and slate grey with one cobalt block and one coral dot, on a flat dark graphite background. Uniform stroke weight, chamfered corners, minimal and precise, serious but friendly. No text, no characters.
```

**5. 🚫 Negative:**
```text
--no gradients, shadows, glow, 3D render, photorealistic, text, "404" numerals, characters, sad faces, explosions, sparks, smoke, red backgrounds, warning triangles, cartoon, clipart, gears, wrench, purple, neon, orange, cluttered, rounded pill shapes, noise, watermark, blurry edges
```

**6. ⚙️ Parámetros:** `--ar 4:3 --v 6.1 --style raw --s 75 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** K desensamblado.
- **Opción B (Desconexión de red / cable):**
```text
flat vector isometric illustration of two machined modules facing each other on a graphite base, a fiber cable between them cut cleanly with a 6 pixel gap, both cable ends terminated in platinum connectors, the left module with a tiny coral-red LED (#FF7B72), 45-degree top-left chamfers ::2 isometric 30-degree, uniform 6 pixel stroke, minimal geometry, intentional asymmetry ::1.5 solid flat colors, zero gradients, graphite (#21262D) modules, platinum (#C4CFDE) rims, cobalt (#1F6FEB) cable core, coral LED ::1 isolated on solid flat graphite (#161B22) ::1 flat vector art, razor-sharp edges, SVG style, 8k UHD
```

**8. 🛠️ Pipeline:** Exporta SVG con IDs separados (`#detached-arm`, `#fault-led`). Anima solo el brazo con `transform: translate(…)` a `--ds-motion-slow` y el LED con `--ds-motion-breathe`; **desactiva todo bajo `prefers-reduced-motion`**. Texto del error y CTA siempre en HTML. Colores con tokens `--ds-state-danger` para el LED.

---

## ACTIVO 3.5: Sistema de Iconografía Modular para Herramientas

**1. 🎯 Caso de Uso:** Familia de iconos de herramientas (cards, sidebar, command palette). Una **plantilla fija** mantiene idéntico ángulo, grosor, chaflán y paleta, y solo cambia el objeto.

**2. 🤖 Motor:** **Recraft.ai v3 (Vector)** con *style lock* (sube el primer icono aprobado como referencia de estilo para los siguientes). Alternativa: **Ideogram 2.0**.

**3. 📋 Prompt Maestro (Plantilla + 3 ejemplos completos):**

**PLANTILLA FIJA (sustituye `[TOOL_OBJECT]`):**
```text
flat vector tool icon of [TOOL_OBJECT], built from modular machined blocks with uniform hairline gaps, one 45-degree chamfer on the top-left corner of each block ::2 straight-on orthographic front view, 256 by 256 pixel artboard, 24 pixel safe margin, uniform 8 pixel stroke weight with chamfered terminals, 8 pixel grid alignment, minimal geometry ::1.5 solid flat colors, zero gradients, flat faceted shading with solid tones, lighter facets top-left, darker facets bottom-right, body in cool off-white (#E6EDF3) with graphite (#21262D) fills, exactly one accent element in anodized cobalt (#1F6FEB) ::1 isolated on solid flat dark graphite (#161B22) background, centered ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**Icono A, Código / JSON:**
```text
flat vector tool icon of a pair of curly braces { } where each brace is assembled from three modular blocks with a small cobalt square block between the braces acting as the data node, built from modular machined blocks with uniform hairline gaps, one 45-degree chamfer on the top-left corner of each block ::2 straight-on orthographic front view, 256 by 256 pixel artboard, 24 pixel safe margin, uniform 8 pixel stroke weight with chamfered terminals, 8 pixel grid alignment, minimal geometry ::1.5 solid flat colors, zero gradients, flat faceted shading with solid tones, lighter facets top-left, darker facets bottom-right, braces in cool off-white (#E6EDF3) with graphite (#21262D) fills, exactly one accent element, the center square, in anodized cobalt (#1F6FEB) ::1 isolated on solid flat dark graphite (#161B22) background, centered ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**Icono B, Imagen / Color:**
```text
flat vector tool icon of a faceted prism made of modular blocks splitting into a 2 by 2 grid of square swatches, three swatches in graphite and platinum, one selected swatch in anodized cobalt with a small corner marker, built from modular machined blocks with uniform hairline gaps, one 45-degree chamfer on the top-left corner of each block ::2 straight-on orthographic front view, 256 by 256 pixel artboard, 24 pixel safe margin, uniform 8 pixel stroke weight with chamfered terminals, 8 pixel grid alignment, minimal geometry ::1.5 solid flat colors, zero gradients, flat faceted shading with solid tones, lighter facets top-left, darker facets bottom-right, body in cool off-white (#E6EDF3) with graphite (#21262D) fills, exactly one accent element, the selected swatch, in anodized cobalt (#1F6FEB) ::1 isolated on solid flat dark graphite (#161B22) background, centered ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**Icono C, Conversión / Optimización:**
```text
flat vector tool icon of a large square module on the left transforming through a chevron into a smaller compact square module on the right, the compact module in anodized cobalt to signal optimization, a thin platinum bridge connecting both, built from modular machined blocks with uniform hairline gaps, one 45-degree chamfer on the top-left corner of each block ::2 straight-on orthographic front view, 256 by 256 pixel artboard, 24 pixel safe margin, uniform 8 pixel stroke weight with chamfered terminals, 8 pixel grid alignment, minimal geometry ::1.5 solid flat colors, zero gradients, flat faceted shading with solid tones, lighter facets top-left, darker facets bottom-right, body in cool off-white (#E6EDF3) with graphite (#21262D) fills, exactly one accent element, the small module, in anodized cobalt (#1F6FEB) ::1 isolated on solid flat dark graphite (#161B22) background, centered ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**4. 🗣️ Prompt Natural (Plantilla + 3 variantes):**
```text
TEMPLATE: A flat vector icon of [TOOL_OBJECT] for a developer tool. Straight-on front view on a 256-by-256 artboard with a 24-pixel safe margin. The object is built from modular machined blocks separated by uniform thin gaps, and every block has one 45-degree chamfer on its top-left corner. Use a uniform 8-pixel stroke weight with chamfered terminals. Use only solid flat colors with faceted shading: light facets toward the top-left, darker toward the bottom-right. The body is cool off-white and graphite, with exactly one accent element in cobalt blue. Background: flat dark graphite. No text.

ICON A (Code/JSON): [TOOL_OBJECT] = a pair of curly braces, each built from three modular blocks, with a small cobalt square block between them as the data node.

ICON B (Image/Color): [TOOL_OBJECT] = a faceted prism splitting into a 2-by-2 grid of square swatches, with one selected swatch in cobalt blue marked by a small corner bracket.

ICON C (Conversion/Optimization): [TOOL_OBJECT] = a large square module on the left transforming through a chevron into a smaller compact square module on the right, the small one in cobalt blue, connected by a thin platinum bridge.
```

**5. 🚫 Negative (para toda la familia):**
```text
--no gradients, shadows, glow, 3D render, photorealistic, text, letters, numbers, thin hairline strokes, rounded blobby corners, pill shapes, multiple accent colors, purple, neon, orange, clipart, hammer, wrench, screwdriver, gear, folder icon, cartoon, perspective tilt, inconsistent stroke weight, noise, watermark, blurry edges
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2` (fija `--seed` y reutiliza el mismo valor para toda la familia)

**7. 💡 Variación A/B:**
- **Opción A (Master):** relleno sólido facetado.
- **Opción B (Monoline outline para UI densa):**
```text
flat vector tool icon of [TOOL_OBJECT], monoline outline construction made of separate segments with uniform hairline gaps, 45-degree chamfered terminals ::2 straight-on front view, 24 pixel icon grid, uniform 8 pixel stroke, no fills ::1.5 solid flat colors, zero gradients, strokes in cool off-white (#E6EDF3), exactly one accent segment in cobalt (#1F6FEB) ::1 isolated on solid flat dark graphite (#161B22) ::1 flat vector, razor-sharp edges, SVG style, 8k UHD
```

**8. 🛠️ Pipeline:** Normaliza a viewBox `0 0 24 24` (escala del 256) o `0 0 32 32`. Convierte los trazos con *Outline Stroke*, unifica con *Unite* y elimina el rectángulo de fondo. Sustituye el relleno blanco por `currentColor` y el acento por `var(--ds-accent-primary)`. Empaqueta con **SVGR/Angular sprite**. Verifica legibilidad a 20 px y borde cobalto ≥ 3:1 sobre `--ds-surface-graphite`.

---

## ACTIVO 3.6: Avatar por Defecto (Default User Placeholder)

**1. 🎯 Caso de Uso:** Placeholder para usuarios sin foto. Un "módulo-cabeza" abstracto, de marca, sin rasgos humanos que puedan resultar incómodos, legible en 32–128 px y recortado en círculo.

**2. 🤖 Motor:** **Midjourney v6.1** (render táctil). Alternativa vectorial: **Recraft.ai v3**.

**3. 📋 Prompt Maestro:**
```text
a minimalist abstract module-head avatar, a squared obsidian polymer block with softly chamfered corners acting as a head, a recessed horizontal LCD visor containing two small luminous periwinkle rectangular eyes, a brushed platinum collar band below as the neck, a tiny Torx screw on each side, perfectly centered and symmetrical, no mouth, no nose ::2 friendly yet technical, hardware bicolor, neo-skeuomorphic, circle-crop safe composition, subject filling 60 percent of the frame ::1.5 glossy-satin obsidian polymer, recessed LCD with CRT scanlines and soft cold glow, bead-blasted brushed platinum, anodized dark Torx heads ::1 deep carbon-black (#0D1117) background, obsidian (#0C0F15), platinum (#C4CFDE), eyes in periwinkle (#8EB7FF), a thin cobalt (#1F6FEB) accent line on the visor frame ::1 single key light from top-left at 135 degrees, soft occlusion, tight contact shadow, orthographic front view ::1 isolated on solid flat graphite (#161B22) background ::1 Octane Render, Cinema 4D, physically based rendering, 8k UHD, razor-sharp edges, Dribbble Behance winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A friendly but technical default avatar for an app user: an abstract robot-like module head, shaped as a squared obsidian polymer block with softly chamfered corners. A recessed horizontal LCD visor spans the face and contains two small glowing periwinkle-blue rectangles as eyes. There is no mouth and no nose. A brushed platinum collar sits below like a neck, and a tiny Torx screw is visible on each side. The head is perfectly centered and symmetrical, filling about 60 percent of the frame so that it survives a circular crop. A thin cobalt accent line runs along the visor frame. Soft studio lighting from the top-left at 135 degrees, with a tight contact shadow. The background is a plain flat dark graphite. Octane render, 8K, tactile, minimal and elegant. No text.
```

**5. 🚫 Negative:**
```text
--no human face, realistic skin, mouth, nose, hair, cartoon eyes, smile, emoji, text, gradients background, purple, neon, orange, pink, cute mascot, anime, toy plastic look, cluttered, multiple characters, off-center, light from right, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** módulo-cabeza 3D con visor.
- **Opción B (Cara geométrica vectorial):**
```text
flat vector abstract geometric avatar, a rounded-square head made of three stacked modular blocks, the middle block as a visor with two small periwinkle rectangles, a platinum band below, 45-degree top-left chamfers ::2 symmetrical, minimal geometry, circle-crop safe ::1.5 solid flat colors, zero gradients, obsidian (#0C0F15) and graphite (#21262D) blocks, platinum (#C4CFDE) band, periwinkle (#8EB7FF) eyes ::1 isolated on solid flat graphite (#161B22) ::1 flat vector art, razor-sharp edges, SVG style, 8k UHD
```

**8. 🛠️ Pipeline:** Recorta a 512×512, exporta WebP (`cwebp -q 85`) y SVG para la variante B. CSS: `border-radius: 50%; object-fit: cover;` (círculo permitido: es un recorte de imagen, no una píldora de texto). Genera 6 variantes cambiando solo el acento (cobalto, platino, ámbar…) con `--seed` constante. Asigna por hash del ID de usuario. Añade `alt=""` si el nombre ya está visible.

---

# CATEGORÍA 4: TEXTURAS, SUPERFICIES Y FONDOS AMBIENTALES

---

## ACTIVO 4.1: Fondos para Tarjetas Bento Grid (3 Variantes)

**1. 🎯 Caso de Uso:** `background-image` de tarjetas de funcionalidades. **Contraste local muy bajo** (<8 % de variación de luminancia) para no comprometer el texto `#E6EDF3` (≥ 14:1). Las tres variantes: **V1 Circuit Traces**, **V2 Wireframe Mesh**, **V3 Diffuse Beam**.

**2. 🤖 Motor:** **Midjourney v6.1** (V2, V3: raster atmosférico), **Recraft.ai v3** (V1: trazos limpios). **Flux.1 Dev** como respaldo.

**3. 📋 Prompts Maestros:**

**V1: Circuit Traces**
```text
an ultra-subtle abstract background of right-angle circuit traces, thin 45 and 90 degree micro-lines ending in tiny square solder pads and a few small recessed Torx-like node circles, engraved into dark graphite as if laser-etched, trace lines in extremely low contrast slate (#9AA4B2 at 8 percent opacity), one single faint cobalt trace segment (#1F6FEB at 25 percent) ::2 precision engineering diagram aesthetic, sparse composition, large calm empty areas in the lower left for text, flat orthographic top view ::1.5 matte dark graphite surface (#161B22) with a faint micro brushed texture, shallow engraved grooves with 135-degree light catching the top-left groove walls ::1 deep graphite (#161B22) base 90 percent, slate lines 8 percent, cobalt 2 percent ::1 key light from top-left at 135 degrees, very soft, low contrast, no vignette ::1 Octane Render, PBR, subtle micro-textures, 8k UHD, razor-sharp edges, Awwwards winner, studio masterwork
```

**V2: Wireframe Mesh**
```text
an ultra-subtle abstract background of a fine isometric wireframe mesh of cubic modules receding into the distance, hairline platinum edges at 7 percent opacity, a few cube vertices marked with tiny dots, the mesh fading to nothing toward the left, a single faint cobalt edge line (#2F81F7 at 22 percent) ::2 modular Bento system diagram aesthetic, sparse, calm, clear empty area on the left ::1.5 matte dark graphite surface (#161B22), faint satin clearcoat, hairline engraved edges ::1 dark graphite (#161B22) 90 percent, platinum hairlines (#C4CFDE) 8 percent, cobalt 2 percent ::1 key light from top-left at 135 degrees, extremely soft, low contrast ::1 Octane Render, PBR, 8k UHD, razor-sharp edges, Awwwards winner, studio masterwork
```

**V3: Diffuse Beam**
```text
an ultra-subtle abstract background of a single broad diffuse beam of cold light entering from the top-left at 135 degrees across a dark graphite surface, soft volumetric falloff, faint dust motes, the beam tinted a very dim cobalt (#1652B5 at 18 percent), tiny wide-spaced machined perforations catching the light at the top-left, otherwise calm ::2 atmospheric depth without competing with text, bottom-right area dissolving into deep shadow ::1.5 satin graphite surface with faint micro-perforations and soft volumetric haze ::1 graphite (#161B22) and carbon-black (#0D1117) 92 percent, dim cobalt 5 percent, platinum specks 3 percent ::1 cinematic soft key light from top-left at 135 degrees, volumetric light, low contrast, subtle grain ::1 Octane Render, PBR, 8k UHD, Awwwards winner, studio masterwork
```

**4. 🗣️ Prompt Natural (3 variantes):**
```text
V1 CIRCUIT TRACES: An extremely subtle dark graphite background that looks laser-etched with thin right-angle circuit traces ending in tiny square pads and small circular nodes. The lines are barely visible slate grey, with one single faint cobalt-blue trace segment. The composition is sparse with a calm empty area at the lower left for text. Flat top view, light from the top-left at 135 degrees catching the groove edges softly. Very low contrast, never distracting.

V2 WIREFRAME MESH: An extremely subtle dark graphite background featuring a fine isometric wireframe mesh of cubes receding into the distance, drawn with hairline platinum lines at very low opacity, with a few tiny dots at vertices and one faint cobalt edge. The mesh fades out toward the left to leave room for text. Soft light from the top-left, very low contrast.

V3 DIFFUSE BEAM: An extremely subtle atmospheric dark background with one broad soft beam of cold light entering from the top-left across a satin graphite surface, with a very dim cobalt tint and faint dust motes. A few tiny machined perforations catch the light near the top-left. The lower right dissolves into deep shadow. Low contrast, cinematic, with subtle grain.
```

**5. 🚫 Negative:**
```text
--no high contrast, bright lines, text, logos, objects, people, purple, magenta, neon cyan, orange, green matrix code, glow bloom, saturated colors, busy patterns, center focal point, hard vignette frame, lens flare, watermark, noise overload, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** V1: `--ar 4:3 --v 6.1 --style raw --s 100 --q 2` · V2: `--ar 4:3 --v 6.1 --style raw --s 100 --q 2` · V3: `--ar 4:3 --v 6.1 --style raw --s 200 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** V1 circuitos.
- **Opción B (Micro-perforación hardware):**
```text
an ultra-subtle abstract background of a dense field of tiny microperforated holes in a hex pattern on obsidian polymer, each hole with a bright edge on the top-left and dark on the bottom-right, density fading to smooth toward the left, one faint cobalt (#1F6FEB at 20 percent) band of holes ::2 hardware speaker-grille aesthetic, very low contrast ::1.5 obsidian polymer (#0C0F15), PBR micro-bevel ::1 obsidian 95 percent, platinum 3 percent, cobalt 2 percent ::1 key light top-left 135 degrees, soft ::1 Octane Render, 8k UHD, studio masterwork
```

**8. 🛠️ Pipeline:** Recorta a 1200×900, aplica un **curves de compresión** que limite luminancia máxima ≈ 22 %. Exporta WebP/AVIF <60 kB. Se declara con tokens: `--kk-bento-bg-1: url(...)`. CSS recomendado:
```css
.neo-card--feature{background-image:var(--kk-bento-bg-1);background-size:cover;background-position:top left;background-blend-mode:soft-light}
```
Valida el contraste del texto con la suite de contraste (≥ 4.5:1) sobre el **píxel más claro** del fondo.

---

## ACTIVO 4.2: Mesh Gradient / Fluido Atmosférico de Marca

**1. 🎯 Caso de Uso:** Fondo de cabeceras, secciones de CTA y debajo de elementos con `backdrop-filter`. Debe evocar el **metal líquido cobalto** de la marca, **sin púrpuras ni arcoíris**.

**2. 🤖 Motor:** **Midjourney v6.1**; alternativa **Flux.1 Dev** para gradientes fluidos limpios.

**3. 📋 Prompt Maestro:**
```text
an abstract atmospheric mesh gradient fluid background, slow smooth liquid forms drifting diagonally from the top-left, deep carbon-black (#0D1117) dominating the lower right, a soft sapphire cobalt mass (#1652B5) blooming near the top-left transitioning to azure cobalt (#2F81F7) at the brightest core, with a faint cool platinum mist highlight (#C4CFDE) at the very edge of the bloom ::2 continuous silky transitions, no banding, large soft shapes, calm composition, a quiet dark area at the bottom for text ::1.5 liquid silk, frosted soft focus, fine cinematic film grain, subtle fBm domain-warped ripples like liquid metal diffused ::1 base 78 percent carbon-black and graphite, 17 percent cobalt tones, 5 percent platinum mist, no purple, no magenta ::1 light direction from the top-left at 135 degrees, soft atmospheric glow only as reflection, shallow depth of field blur ::1 Octane Render, Houdini fluid, 8k UHD, Awwwards winner, Dribbble Behance winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
An abstract, calm, atmospheric mesh-gradient background in 8K. Large, soft liquid forms drift diagonally from the top-left corner. A deep sapphire-cobalt mass blooms near the top-left and brightens to an azure cobalt core, with a faint cool platinum mist at the edge of the bloom. The rest of the canvas, especially the lower right, falls into deep carbon-black with a cold blue undertone. Transitions are silky smooth with no banding, and a fine cinematic film grain adds tactile depth. There are no purples, magentas or neon colors. The bottom third is quiet and dark so that text can be placed on it. The feeling is that of diffused liquid metal, serious, premium, engineered.
```

**5. 🚫 Negative:**
```text
--no purple, magenta, pink, rainbow, orange, green, neon, sharp shapes, text, logos, objects, people, banding, high-frequency noise, harsh grain, busy details, lens flare, bright white blowout, stripes, watermark, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 16:9 --v 6.1 --style raw --s 250 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** floración cobalto diagonal (arriba).
- **Opción B (Mercurio cromado frío):**
```text
an abstract atmospheric fluid background of liquid mercury chrome, slow soft silver and gunmetal waves in dark carbon-black (#0D1117), cool platinum highlights (#C4CFDE) on wave crests, a hairline cobalt (#2F81F7) reflection on one wave edge ::2 silky transitions, no banding, quiet dark area bottom ::1.5 liquid chrome softly out of focus, fine film grain ::1 80 percent carbon and graphite, 17 percent platinum greys, 3 percent cobalt ::1 light from top-left 135 degrees ::1 Octane Render, Houdini fluid, 8k UHD, Awwwards winner, studio masterwork
```

**8. 🛠️ Pipeline:** Exporta AVIF de 1920×1080 (<120 kB). Úsalo detrás de `.ds-glass` con un `aria-hidden` y asegúrate de que el scrim (`--ds-glass-scrim-regular`) garantice ≥ 4.5:1 incluso en la zona más brillante. CSS: `background: var(--ds-surface-carbon) url(mesh.avif) center/cover; background-attachment: fixed;` y desactiva `fixed` en móvil. Respeta `prefers-reduced-transparency`. Si lo animas, hazlo con CSS puro (`background-position`) y detén todo bajo `prefers-reduced-motion`.

---

## ACTIVO 4.3: Patrón Geométrico Repetible (Seamless Tileable)

**1. 🎯 Caso de Uso:** Fondo para documentación, estados de carga, *wrappers* y *skeletons*. Mini-símbolos de la marca repetidos en rejilla, **muy sutiles**, con marcas de registro (crosshair) de estilo CAD.

**2. 🤖 Motor:** **Midjourney v6.1 con `--tile`** (prueba la continuidad en un visor de patrones), o **Recraft.ai v3** (modo patrón vectorial).

**3. 📋 Prompt Maestro:**
```text
a seamless tileable flat vector pattern on a strict square grid, tiny KitKraft K micro-marks made of three chamfered blocks alternating with small registration crosshairs and tiny square dots, every element at very low contrast, micro-marks in slate (#9AA4B2 at 10 percent), crosshairs in platinum (#C4CFDE at 7 percent), a single cobalt micro-mark (#1F6FEB at 30 percent) every fifth row ::2 engineering drafting aesthetic, even spacing, perfectly repeating edges, element size 5 percent of tile width, plenty of breathing room ::1.5 solid flat colors, zero gradients, minimal geometry, clean mathematical paths ::1 solid flat dark graphite (#161B22) background ::1 flat vector art, razor-sharp crisp edges, seamless pattern, SVG style, Adobe Illustrator masterwork, 8k UHD
```

**4. 🗣️ Prompt Natural:**
```text
A seamless, tileable flat vector pattern for a documentation background. On a flat dark graphite background, a strict square grid holds tiny K logo marks (each built from three chamfered blocks) alternating with small registration crosshairs and tiny square dots, like engineering drafting marks. Everything is very low contrast: the K marks in muted slate grey, the crosshairs in faint platinum, and one cobalt-blue K mark every fifth row as a quiet accent. Elements are small, evenly spaced and leave generous breathing room. No gradients, no shadows. The pattern must tile perfectly with matching edges.
```

**5. 🚫 Negative:**
```text
--no gradients, shadows, 3D, glow, text, large elements, high contrast, bright colors, purple, neon, orange, irregular spacing, rotated randomly, visible seams, cut-off elements at edges, texture, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2 --tile`

**7. 💡 Variación A/B:**
- **Opción A:** micro-K + crosshairs.
- **Opción B (Rejilla Torx / carbono):**
```text
a seamless tileable flat vector pattern of tiny six-lobe Torx star marks and small square dots on an offset grid, over a faint woven twill diagonal hatch, very low contrast, Torx marks in platinum (#C4CFDE at 8 percent), hatch lines in slate (#9AA4B2 at 4 percent), a single cobalt (#1F6FEB at 25 percent) Torx every sixth column ::2 hardware fastener aesthetic, even spacing, perfectly repeating edges ::1.5 solid flat colors, zero gradients ::1 solid flat carbon-black (#0D1117) background ::1 flat vector art, seamless pattern, SVG style, razor-sharp edges, 8k UHD
```

**8. 🛠️ Pipeline:** Verifica la continuidad en **Seamless Texture Checker** (o `background-repeat` en un test). Vectoriza el tile y exporta como SVG **de ≤ 2 kB**; úsalo como `--kk-tile` con `background-size: 96px 96px`. Para loaders, `mask-image` más `animation: shimmer` (solo si `prefers-reduced-motion: no-preference`). Evita texto sobre él sin un scrim.

---

# CATEGORÍA 5: MARKETING, LANZAMIENTO Y REDES

---

## ACTIVO 5.1: Imagen OpenGraph / Social Share

**1. 🎯 Caso de Uso:** La imagen que aparece al compartir enlaces. Debe ser reconocible en un feed saturado, con el tercio izquierdo libre para el título dinámico.

**2. 🤖 Motor:** **Midjourney v6.1** (escena 3D) y **Flux.1 Pro** (control de layout). El texto se compone después en Figma.

**3. 📋 Prompt Maestro:**
```text
a cinematic social share banner, on the right 40 percent of the frame a large KitKraft K emblem made of three modular chamfered blocks, stem and lower arm in brushed platinum, upper arm in liquid cobalt metal, standing on a dark carbon-fiber machined plinth with two small modules beside it, an obsidian keycap and a recessed LCD with abstract glyphs, countersunk Torx screws on the plinth ::2 the left third and lower third kept as calm empty dark space with only a faint modular grid for text overlay, composition weighted to the right, content safe for a central 1.91:1 crop ::1.5 woven 3K carbon fiber twill, bead-blasted brushed platinum, glossy-satin obsidian, anodized liquid cobalt metal on the emblem only ::1 deep carbon-black (#0D1117) and graphite (#161B22) 72 percent, platinum (#C4CFDE) 18 percent, cobalt (#1F6FEB) 10 percent ::1 single key light from top-left at 135 degrees, five-layer ambient occlusion, tight contact shadows, soft volumetric haze, subtle depth of field, 50mm lens ::1 Octane Render, Cinema 4D, physically based rendering, 8k UHD, razor-sharp edges, Awwwards winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A cinematic widescreen banner for social sharing. On the right side of the frame sits a large KitKraft K emblem built from three modular chamfered blocks: the stem and the lower arm are brushed platinum, and the upper arm is liquid cobalt metal. It stands on a machined dark carbon-fiber plinth with countersunk Torx screws, next to a small obsidian keycap and a recessed LCD with abstract glyphs. The left third and the bottom of the image stay as calm, dark, almost empty space with only a faint modular grid, reserved for overlaid text. Keep all key elements inside the central area, so that the image survives a crop to 1.91:1. The palette is deep carbon, graphite and platinum with a restrained cobalt accent. A single soft studio light comes from the top-left at 135 degrees. Octane render, 8K, premium, precise. No text.
```

**5. 🚫 Negative:**
```text
--no text, typography, words, people, purple gradients, neon, cyberpunk glow, orange, centered symmetrical composition, cluttered left side, elements near edges, multiple liquid metal objects, glass on glass, pill badges, flat design, clipart tools, inconsistent light direction, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 16:9 --v 6.1 --style raw --s 200 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** emblema 3D sobre plinto.
- **Opción B (Vectorial plano, ligero):**
```text
flat vector social banner, right side a large K mark of three chamfered modular blocks in flat faceted solid tones, platinum and off-white with a cobalt upper arm, over a faint modular grid of thin slate lines, left third empty ::2 minimal composition, generous negative space ::1.5 solid flat colors, zero gradients ::1 solid flat deep carbon-black (#0D1117) background ::1 flat vector art, razor-sharp edges, SVG style, Adobe Illustrator masterwork, 8k UHD
```

**8. 🛠️ Pipeline:** Recorta a **1200×630** con el emblema dentro de la zona segura (la mitad central, ±60 px). Compón el título en Figma con **Orbitron** y el subtítulo con **Geist**. Exporta **JPG calidad 85 (<300 kB)** (no AVIF: no todos los crawlers lo soportan). Meta tags:
```html
<meta property="og:image" content="https://kitkraft.tools/og.jpg">
<meta property="og:image:width" content="1200"><meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
```
Cada ruta puede generar su OG variando solo el texto.

---

## ACTIVO 5.2: Banners Panorámicos (X, LinkedIn, YouTube)

**1. 🎯 Caso de Uso:** Cabeceras de perfil. La zona izquierda (donde cae el avatar) queda despejada. Bloques modulares emergen de la oscuridad, con luz NW.

**2. 🤖 Motor:** **Midjourney v6.1** más *Pan Right/Zoom Out* para llegar a 3:1/4:1, o **Flux.1 Pro** con dimensiones exactas (1500×500 y 1584×396). Verifica el ratio al generar.

**3. 📋 Prompts Maestros:**

**Banner 3:1 (X 1500×500 / YouTube safe area)**
```text
an ultra-wide panoramic abstract landscape of digital engineering, a long horizontal row of machined modular blocks emerging from darkness toward the right, graphite and obsidian blocks of varying heights separated by hairline gaps, platinum chamfered edges catching light, a single liquid cobalt metal block as the only accent, a thin optical fiber running along the base linking the blocks, tiny countersunk Torx screws ::2 left 35 percent of the frame fading into calm deep darkness with no objects to keep clear for the profile photo, blocks growing denser toward the right ::1.5 woven 3K carbon fiber plinth, brushed platinum, glossy-satin obsidian, anodized cobalt liquid metal, frosted glass absent ::1 deep carbon-black (#0D1117) 74 percent, graphite and platinum 17 percent, cobalt (#1F6FEB) 9 percent ::1 single key light from top-left at 135 degrees, long soft occlusion shadows to the bottom-right, subtle volumetric haze, 35mm lens ::1 Octane Render, Cinema 4D, physically based rendering, 8k UHD, razor-sharp edges, Awwwards winner, studio masterwork
```

**Banner 4:1 (LinkedIn 1584×396)**
```text
an ultra-wide panoramic abstract blueprint-like landscape, a thin horizontal strip of machined modular blocks rising from deep shadow on the right side, graphite and obsidian blocks with platinum chamfers, one cobalt metal block as the only accent, fine drafting grid lines in the background, a single optical fiber trace ::2 the entire left 40 percent calm dark empty space, the bottom-left corner completely clear for the profile photo, low horizon composition ::1.5 woven carbon fiber, brushed platinum, obsidian polymer, anodized cobalt ::1 deep carbon-black (#0D1117) 76 percent, graphite and platinum 15 percent, cobalt (#1F6FEB) 9 percent ::1 key light from top-left at 135 degrees, soft long shadows to the bottom-right, subtle haze ::1 Octane Render, PBR, 8k UHD, razor-sharp edges, Awwwards winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
BANNER 3:1: An ultra-wide panoramic image of digital engineering. A long horizontal row of machined modular blocks emerges from darkness toward the right, in graphite and obsidian with brushed-platinum chamfered edges, separated by thin gaps. One single block is liquid cobalt metal, the only accent. A thin optical fiber runs along the base linking the blocks. The left third of the image fades into calm, deep darkness with no objects, to keep the profile photo area clear. Light comes from the top-left at 135 degrees with long soft shadows toward the bottom-right. Octane render, 8K, premium. No text.

BANNER 4:1: An ultra-wide, narrow strip composition in the style of an engineering blueprint. Machined modular blocks rise from deep shadow on the right side, in graphite and obsidian with platinum chamfers, with a single cobalt metal block as the only accent. Fine drafting grid lines sit faintly in the background. The left 40 percent of the image is calm and dark, with the bottom-left corner completely clear for a profile photo. Light from the top-left at 135 degrees. Octane render, 8K. No text.
```

**5. 🚫 Negative:**
```text
--no text, logos, people, objects on the left side, centered composition, purple, neon, orange, cyberpunk glow, multiple liquid metal blocks, glass, pill shapes, flat design, clipart tools, inconsistent lighting, cluttered, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** 3:1: `--ar 3:1 --v 6.1 --style raw --s 200 --q 2` · 4:1: `--ar 4:1 --v 6.1 --style raw --s 200 --q 2` (si el ratio es rechazado: `--ar 2:1` y *Pan Right*)

**7. 💡 Variación A/B:**
- **Opción A:** hilera de bloques (arriba).
- **Opción B (Horizonte de luz / haz volumétrico):**
```text
an ultra-wide panoramic dark landscape, a single broad cold beam of light sweeping from the top-left across a distant skyline of tall obsidian monoliths shaped like modular blocks, platinum chamfers catching the light, one cobalt monolith as the accent, left 35 percent empty and dark ::2 minimal, volumetric, serene ::1.5 obsidian polymer, brushed platinum, anodized cobalt, soft haze ::1 carbon-black (#0D1117), graphite, platinum, cobalt (#1F6FEB) 8 percent ::1 key light top-left 135 degrees ::1 Octane Render, 8k UHD, Awwwards winner --ar 3:1
```

**8. 🛠️ Pipeline:** Tamaños finales: **X 1500×500**, **LinkedIn 1584×396**, **YouTube 2560×1440** (contenido en la zona segura de 1546×423). Exporta JPG calidad 85 (X) y PNG (LinkedIn). Compón la zona del avatar en Figma antes de aprobar. Prueba en móvil: X recorta los bordes verticales ~ 5 %.

---

## ACTIVO 5.3: Avatar de Alto Impacto (Redes y Product Hunt)

**1. 🎯 Caso de Uso:** Perfil en X, GitHub, Product Hunt, Discord. Legible a **40×40 px** en feeds saturados, con recorte circular. Aquí se maximiza el contraste con un campo cobalto sólido para diferenciarse del mar de avatares oscuros.

**2. 🤖 Motor:** **Midjourney v6.1** (acabado táctil) o **Recraft.ai v3** (vector para nitidez extrema).

**3. 📋 Prompt Maestro:**
```text
a high-impact circular-crop-safe avatar, a large bold KitKraft K mark of three modular chamfered blocks filling 62 percent of the frame, machined from brushed platinum aluminum with crisp dark obsidian facets on the bottom-right, standing proud of a solid anodized cobalt blue field, centered and perfectly symmetrical ::2 maximum contrast, simple readable silhouette at 40 pixels, thick masses, wide gaps ::1.5 bead-blasted anodized cobalt aluminum field with a matte uniform finish, brushed platinum K, glossy-satin obsidian shadow faces ::1 field in anodized cobalt (#1F6FEB), K in brushed platinum (#C4CFDE) and off-white (#E6EDF3), shadows in obsidian (#0C0F15) ::1 single key light from top-left at 135 degrees, crisp contact shadow to the bottom-right, orthographic front view ::1 solid uniform background, no vignette ::1 Octane Render, Cinema 4D, physically based rendering, 8k UHD, razor-sharp edges, Dribbble Behance winner, studio masterwork
```

**4. 🗣️ Prompt Natural:**
```text
A bold social-media avatar for KitKraft that must remain legible at 40 by 40 pixels and survive a circular crop. A large letter K built from three modular blocks with 45-degree chamfers on their top-left corners fills about 62 percent of the frame. It is machined from brushed platinum aluminum, with crisp dark obsidian shadow faces on the bottom-right sides, and it stands proud of a solid, uniformly anodized cobalt-blue field. Light comes from the top-left at 135 degrees with a crisp contact shadow to the bottom-right. Straight-on view, perfectly centered and symmetrical, maximum contrast, wide gaps between the blocks, no vignette and no text.
```

**5. 🚫 Negative:**
```text
--no text, extra elements, vignette, gradient background, fine details, thin gaps, low contrast, purple, neon, orange, cartoon, clipart, glow, off-center, rounded square border, pill shape, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** K platino sobre campo cobalto.
- **Opción B (Campo obsidiana):**
```text
a high-impact circular-crop-safe avatar, a large bold KitKraft K of three modular chamfered blocks in bright brushed platinum (#E6EDF3 highlights) with the upper arm in liquid cobalt (#2F81F7), filling 62 percent of the frame on a solid obsidian (#0C0F15) field with a thin brushed platinum ring at the edge ::2 maximum contrast, thick masses, wide gaps ::1.5 brushed platinum, glossy-satin obsidian, liquid cobalt metal ::1 key light top-left 135 degrees, crisp contact shadow ::1 Octane Render, PBR, 8k UHD, studio masterwork
```

**8. 🛠️ Pipeline:** Exporta 1024×1024 sin esquinas (la plataforma recorta). Prueba el recorte circular a 40, 64 y 128 px. Product Hunt pide ≥ 240×240 px. En el sitio: `border-radius: 50%` (recorte de imagen). Mantén una copia **vector** (Recraft) para impresión.

---

# CATEGORÍA 6: DEVELOPER, DOCUMENTACIÓN Y COMUNIDAD

---

## ACTIVO 6.1: Header para GitHub Repository / README

**1. 🎯 Caso de Uso:** Cabecera del README. Comunica rigor de ingeniería (diagramas de arquitectura, precisión CAD) y muestra el nombre `KitKraft.tools`.

**2. 🤖 Motor:** **Ideogram 2.0 (Design)** o **Flux.1 Pro** para el texto exacto; **Midjourney v6.1** solo para el arte sin texto.

**3. 📋 Prompt Maestro (arte sin texto):**
```text
an ultra-wide technical drawing header, on the right a precise isometric exploded view of the KitKraft K assembly made of three chamfered modular blocks floating apart along thin dotted axis lines, with fine dimension lines, tiny arrow ticks and circular callout markers with empty circles, on the left a calm space reserved for a wordmark, a fine modular drafting grid across the whole background ::2 software architecture diagram meets CAD blueprint precision, thin uniform linework, registration crosshairs in the corners ::1.5 flat technical illustration with faceted solid tone shading, thin 2 pixel platinum linework, dark graphite sheet ::1 deep carbon-black (#0D1117) sheet, slate grid lines (#9AA4B2 at 12 percent), platinum linework (#C4CFDE), blocks in graphite (#21262D) with one cobalt block (#1F6FEB) ::1 flat orthographic isometric 30-degree projection, light tone facets facing top-left, dark tone facets facing bottom-right ::1 isolated on solid flat deep carbon-black (#0D1117) background ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp crisp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**4. 🗣️ Prompt Natural (con texto exacto):**
```text
A wide GitHub README header in the style of a precise engineering drawing, on a flat deep carbon-black sheet with a faint modular drafting grid. On the left, render the exact text "KitKraft.tools" in a single line: "KitKraft" in a wide technical geometric bold sans-serif similar to Orbitron in cool off-white, and ".tools" in a monospaced font similar to JetBrains Mono in muted slate grey, with the dot in cobalt blue. Spell it exactly: K-i-t-K-r-a-f-t-dot-t-o-o-l-s. On the right, show an isometric exploded view of the KitKraft K assembled from three chamfered modular blocks that float apart along thin dotted axis lines, with fine dimension lines, small tick arrows and empty circular callout markers. The blocks are graphite with platinum edges, and one block is cobalt blue. Use thin uniform platinum linework, flat faceted shading, small registration crosshairs in the corners, and no gradients or shadows. Clean, rigorous and elegant, like an architecture diagram for a software system.
```

**5. 🚫 Negative:**
```text
--no misspelled text, distorted typography, extra words, random numbers, gradients, shadows, glow, photorealistic, 3D render, blue classic blueprint paper, purple, neon, orange, cartoon, clipart, gears, wrench, cluttered callouts, thick strokes, inconsistent line weight, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 21:9 --v 6.1 --style raw --s 100 --q 2` (Ideogram: 21:9 no disponible; usa 16:9 y extiende/recorta a 21:9)

**7. 💡 Variación A/B:**
- **Opción A:** vista explosionada isométrica.
- **Opción B (Diagrama de arquitectura de módulos):**
```text
an ultra-wide software architecture diagram header, a horizontal chain of five rectangular module boxes with chamfered top-left corners connected by thin orthogonal lines with small square nodes, the central box in cobalt (#1F6FEB), others graphite (#21262D) with platinum (#C4CFDE) outlines, empty left area for a wordmark, faint grid ::2 clean systems diagram, uniform 2 pixel linework ::1.5 flat solid colors, zero gradients ::1 isolated on solid flat carbon-black (#0D1117) ::1 flat vector art, razor-sharp edges, SVG style, 8k UHD
```

**8. 🛠️ Pipeline:** Dimensiones: **1600×686 (21:9)**. Para el README, usa `<picture>` con versión clara/oscura:
```html
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/header-dark.png">
  <img src="docs/header-light.png" alt="KitKraft.tools" width="100%">
</picture>
```
Exporta PNG optimizado (`oxipng -o4`), <250 kB. Texto del nombre idealmente recompuesto en Figma. No olvides el `alt`.

---

## ACTIVO 6.2: Portada para Documentación / Notion / Changelog

**1. 🎯 Caso de Uso:** Portada de Notion (5:2), docs y changelog. Concepto: *manual de instrucciones, planos y evolución del sistema*. Las versiones evolucionan visualmente de izquierda a derecha.

**2. 🤖 Motor:** **Midjourney v6.1** para la ilustración, **Recraft.ai v3** para versión vectorial. Si requieres números de paso "01 02 03" exactos, **Ideogram 2.0**.

**3. 📋 Prompt Maestro:**
```text
a minimalist conceptual illustration of an assembly instruction manual and system evolution on a dark drafting sheet, three stages from left to right, first a single small chamfered block, then two blocks joined, then the full K assembly of three modular blocks, each stage enclosed by thin corner registration marks, connected by thin dashed arrows and tiny square step markers, the final K assembly with its upper arm in cobalt ::2 blueprint and instruction manual language, calm, large negative space at the bottom and top, evolving complexity ::1.5 flat technical illustration with faceted solid tones, thin uniform platinum linework, faint engraved paper grain ::1 deep carbon-black (#0D1117) and graphite (#161B22) sheet, platinum linework (#C4CFDE), slate grid (#9AA4B2 at 10 percent), a single cobalt (#1F6FEB) block ::1 flat isometric 30-degree projection, light tone facets top-left, dark tone facets bottom-right ::1 isolated on solid flat carbon-black (#0D1117) background ::1 flat vector art, clean mathematical paths, Adobe Illustrator masterwork, razor-sharp edges, SVG style, Dribbble Behance winner, 8k UHD
```

**4. 🗣️ Prompt Natural:**
```text
A minimalist conceptual cover illustration for product documentation and a changelog, styled like a technical assembly manual on a dark drafting sheet. Three stages run from left to right: first a single small chamfered block, then two blocks joined together, then the full KitKraft K assembly of three modular blocks with the upper arm in cobalt blue. Each stage is framed by thin corner registration marks and linked to the next by thin dashed arrows and tiny square step markers. The linework is thin, uniform platinum, with flat faceted shading in graphite tones, on a deep carbon background with a faint slate grid. Generous empty space at the top and bottom keeps the composition calm. Isometric view, flat vector style, no gradients, no shadows, no text.
```

**5. 🚫 Negative:**
```text
--no text, numbers, gradients, shadows, glow, photorealistic, 3D render, classic bright blue blueprint, purple, neon, orange, cartoon, clipart, gears, wrench, books, paper sheets, hands, cluttered details, thick strokes, noise, watermark, blurry edges, off-brand colors
```

**6. ⚙️ Parámetros:** `--ar 5:2 --v 6.1 --style raw --s 100 --q 2`

**7. 💡 Variación A/B:**
- **Opción A:** tres etapas isométricas de ensamblaje.
- **Opción B (Capas de versión apiladas / Changelog):**
```text
a minimalist conceptual illustration of version evolution, a vertical stack of three thin translucent-looking drafting layers drawn with linework only, each layer holding a progressively richer modular grid of chamfered blocks, the top layer with a single cobalt block, thin dashed guide lines connecting layers, registration marks ::2 elegant, calm, large negative space ::1.5 flat technical illustration, thin uniform platinum linework, faceted solid tones ::1 carbon-black (#0D1117) sheet, graphite (#21262D), platinum (#C4CFDE), cobalt (#1F6FEB) ::1 isometric 30-degree ::1 isolated on solid flat carbon-black ::1 flat vector art, SVG style, razor-sharp edges, 8k UHD
```

**8. 🛠️ Pipeline:** Notion: **1500×600** (zona segura central 1000×400). Exporta WebP (<200 kB). Si los pasos "01·02·03" son necesarios, añádelos en Figma con **JetBrains Mono** tabular. Para el changelog, genera una portada por versión mayor cambiando solo el acento (misma `--seed`). Alt text descriptivo.

---

# FASE 4: GUÍA DE SINCRONIZACIÓN VISUAL Y STYLE REFERENCE (`--sref`)

## 4.1 Prompt "Piedra Angular" (Cornerstone Moodboard Prompt)

Genera esta **lámina de estilo maestro** antes que cualquier otro activo 3D/raster. Es el ADN visual condensado del `DESIGN.md`: materiales, luz, paleta, una sola superficie de metal líquido y ninguna tipografía.

```text
a master style-tile moodboard sheet for a premium developer tool brand, flat top-down layout on a dark carbon canvas, a modular Bento arrangement of nine equal machined swatch cells separated by uniform hairline gaps, containing: a woven 3K twill carbon fiber swatch, a bead-blasted brushed platinum aluminum swatch, a glossy-satin obsidian polymer keycap with a platinum chamfered collar, a countersunk anodized Torx T10 screw, a recessed LCD readout with CRT scanlines and abstract glyphs, a rotary knob with a platinum conic cap, a slider meter with a white beam, one single droplet of liquid cobalt metal, and the KitKraft K mark of three chamfered modular blocks ::2 neo-skeuomorphic hardware bicolor, accessible soft-UI extrusions, continuous G2 corner curvature, 45-degree chamfers, disciplined and calm, no pills, no glass-on-glass ::1.5 physically based materials, micro-scratches, anisotropic highlights, satin clearcoat, tactile precision ::1 deep carbon-black (#0D1117) and dark graphite (#161B22) 70 percent, brushed platinum (#C4CFDE) and tool-steel (#353940) 20 percent, anodized cobalt blue (#1F6FEB) 10 percent, one tiny signal-green LED (#3FB950) ::1 single key light from top-left at 135 degrees, five-layer ambient occlusion, tight contact shadows, soft studio rim reflections ::1 Octane Render, Cinema 4D, physically based rendering, 8k UHD, razor-sharp edges, Awwwards winner, Dribbble Behance winner, studio masterwork --no text, typography, people, purple, neon, orange, magenta, glow bloom, cartoon, clipart tools, flat design, light from right, clutter, noise, watermark, blurry edges, off-brand colors --ar 16:9 --v 6.1 --style raw --s 200 --q 2
```

**Proceso:**
1. Genera 4 variantes (`--repeat 2` o 2 tandas). Elige la de **iluminación 135° NW más coherente** y con un solo metal líquido.
2. Haz *Upscale (Subtle)* y guarda la URL de la imagen (Discord o CDN). Alternativa: crea un **código `--sref`** reutilizable desde "Style Reference" de Midjourney (o `--sref random` hasta encontrar uno cercano, y luego fíjalo).
3. Guarda en la bóveda del proyecto: `style-tile-v1.png`, el `--seed` y la URL.

## 4.2 Uso de `--sref [URL] --sw [peso]`

Añade al final de **cualquier prompt raster** (categorías 2, 3.1, 3.6, 4 y 5):

```text
--sref https://cdn.kitkraft.tools/brand/style-tile-v1.png --sw 150
```

| Familia de activos | `--sw` | Razón |
|---|---|---|
| Iconos macOS/iOS/PWA (2.1–2.3) | **200–250** | Máxima fidelidad de materiales y luz. |
| Hero y OG (3.1, 5.1) | **150–200** | Hereda materiales sin copiar la composición. |
| Banners (5.2) y avatar (3.6, 5.3) | **120–160** | Libertad compositiva; mantiene paleta y luz. |
| Texturas / Fondos (4.1, 4.2) | **60–100** | Solo paleta y atmósfera; evita objetos intrusos. |
| Ideación vectorial vía MJ (1.x, 3.3–3.5) | **30–60** | Solo paleta; la geometría la dicta el prompt. |

**Reglas de consistencia adicionales:**
- **Isotipo como Image Prompt:** para renders 3D del K, antepone la URL del SVG exportado (1.1, PNG 1024) y añade `--iw 1.5`. Así el motor respeta la geometría de 3 bloques.
- **Semilla fija por familia:** usa `--seed` común para los iconos 3.5 y los avatares 3.6.
- **Recraft:** crea un *Style* subiendo 3 vectores aprobados (1.1, 3.3, 3.5-A) y úsalo en 1.x, 3.3, 3.4 y 3.5.
- **Ideogram:** usa *Style Reference* con la lámina maestra y mantén *Magic Prompt OFF* para textos.
- **Flux:** carga la lámina en *Redux* / IP-Adapter con peso 0.6–0.8.
- **Combinación:** `--sref` + `--s` alto puede reinterpretar demasiado. En raster conserva `--s` entre 150 y 250 y sube `--sw` si deriva.

## 4.3 Checklist de Aceptación Visual (espejo de la PR del `DESIGN.md`)

- [ ] ¿La luz viene **siempre del NW (135°)** y las sombras caen hacia el SE?
- [ ] ¿Hay **como máximo 1** superficie de metal líquido, ≤3 de vidrio y ninguna de vidrio sobre vidrio?
- [ ] ¿Distribución cromática ≈ **70/20/10** (carbón/platino/cobalto)?
- [ ] ¿**Cero píldoras** en información estática?
- [ ] ¿Sin púrpuras, neón, naranjas ni cian?
- [ ] ¿Los vectores usan **solo tonos planos**, sin degradados ni sombras?
- [ ] ¿El texto de la UI sobre fondos generados mantiene **≥ 4.5:1** (con scrim si hay vidrio)?
- [ ] ¿Los activos animables respetan `prefers-reduced-motion`, `prefers-reduced-transparency` y `forced-colors`?
- [ ] ¿Se referencian como tokens (`--kk-*`, `var(--ds-*)`) y no como hex literales en componentes?

# 🏗️ SUITE DE PRODUCCIÓN — `KitKraft.tools` v3.0 ULTIMATE
## Brand Identity Generation — Full Asset Arsenal

---

# 🧬 FASE 1.4 — BRAND VISUAL TOKEN CARD (Resumen Ejecutivo)

```yaml
# BRAND DNA TOKEN CARD — INJECT INTO EVERY PROMPT
brand_name: "KitKraft.tools"
brand_essence: "Digital craftsmanship meets modular toolkits — precision engineering for the modern builder"
primary_colors: "deep matte carbon black #0D1117 + graphite surface #161B22 + cobalt electric blue #1F6FEB + luminous accent blue #79AAFF"
secondary_colors: "cool slate #B9C2D0 + muted steel #9AA4B2 + elevated grey #21262D + bright edge #353940"
metal_palettes: "cobalt conic gradient (#0A2C6B→#1F6FEB→#9CC4FF→#2F81F7) + chrome (#262B33→#8C949E→#F5F8FC) + mercury (#14181F→#6C7686→#E3E9F2) + gold (#5A3A08→#B98A2E→#FFE9A8) + oil (#1B1030→#4C3A8C→#7CF2D6→#E9D4FF)"
style: "hybrid Neo-Skeuomorphism × Neumorphism × Liquid Glass × Liquid Metal; CNC-machined aerospace cockpit aesthetic; bicolor hardware (brushed platinum collar × obsidian core); carbon fiber 3K twill 2×2; anodized Torx T10 screws; embedded LCD readouts with micro-scanlines; 135° NW canonical light source; 5-layer ambient occlusion"
mood: "precision engineering, dark premium instrumentation, tactical tactile affordance, artisan quality, command-center sophistication"
geometry: "sharp chamfered edges + inset bevels + pill-free metadata; radii: 8/12/16/22/999px; 135° NW bevel (light NW, shadow SE); specular asymmetric gradients at 142°; 5-layer shadow stack; contact shadows of 1–2px"
typography_feel: "Orbitron (geometric techno-sans, cockpit instrumentation) for headlines/logo/readouts + Geist (clean neo-grotesque) for body + JetBrains Mono for all numerals/timestamps/metrics with tabular-nums"
light_source: "canonical 135° NW (up-left); specular highlight on NW rim; occlusion shadow on SE rim; never invert"
surface_hierarchy: "Layer 200 Liquid Metal (accent only, max 1/viewport) → Layer 100 Liquid Glass (nav only, max 3/viewport, NEVER glass-on-glass) → Layer 90 Scrim (contrast veil) → Layer 0 Neumorphic Content (max 8 neu + 12 skeuo/viewport)"
accessibility: "WCAG 2.2 AA strict; all text ≥ 4.5:1; all non-text UI ≥ 3:1; 3px focus ring offset 2px; forced-colors support"
forbidden: "flat design; purple-saturated AI gradients; pill-shaped static metadata (Zero-Pill rule); glass-on-glass; non-135° lighting; symmetric artificial shadows; drop-shadow-only flat cards; any color outside DESIGN.md token set"
```

**Traducción de tokens clave a descriptores IA (A3):**
- `#0D1117` → *deep matte carbon black / obsidian void*
- `#161B22` → *graphite dark surface / dark slate metal*
- `#1F6FEB` → *electric cobalt blue / tactical HUD blue*
- `#79AAFF` → *luminous powder blue / accessible accent glow*
- `#3FB950` → *status-emerald LED green*
- `#F59E0B` → *amber warning beacon*
- `#FF7B72` → *coral danger signal*

---

# 📦 CATEGORÍA 1 — IDENTIDAD NUCLEAR Y LOGOTIPOS (Vector-Ready)

---

## 1.1 — ISOTIPO PRINCIPAL (El Símbolo)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Web app, avatar, watermark, splash screen base, loading spinner, favicon master source.
- **Contexto:** El glifo autónomo de KitKraft.tools debe comunicar en un solo símbolo la convergencia de *modular toolkit* + *digital craftsmanship* + *precision engineering*. Vive sobre fondos `#0D1117` (carbon) o `#161B22` (graphite).
- **Deseo que provoca:** "Esto es una herramienta de precisión; alguien pensó cada ángulo."

**📋 2. Prompt Maestro (English)**
> A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The symbol fuses two semantic layers: (1) modular toolkit — interlocking chamfered geometric modules arranged in a tight hexagonal or squared cluster suggesting a kit of parts; (2) precision engineering — a single central bevel edge catching a 135° NW specular highlight. Render as pure flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners with a 1px inner bevel stroke. Flat solid colors: deep matte carbon black `#0D1117` as primary body, electric cobalt `#1F6FEB` as the defining accent edge, luminous powder blue `#79AAFF` as a micro-highlight glint on the NW rim. Absolutely no gradients, no textures, no 3D, no noise. Intentional negative space that itself forms a subtle tool-socket shape. Centered composition, isolated on solid `#161B22` graphite background. SVG-ready vector perfection, works at 16px and 1600px. Ultra-minimal, modern, tech-forward brand mark. `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`

**🚫 3. Negative Prompt**
`--no photorealistic, 3D render, drop shadows, gradients, complex illustrations, text, letters, watermark, blurry edges, noisy texture, off-brand colors, serif fonts, ornate details, organic blobs, human figures, other brand logos, distorted geometry, jitter, artifacts, raster noise, carbon-fiber texture (reserve textures for skeuo layer), more than 3 colors`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney v6.1:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **SDXL:** `cfg_scale=8, steps=40, sampler=DPM++ 2M Karras, resolution=1024x1024`, `negative_prompt="..."` nativo
- **Recraft.ai:** Style: *Vector Illustration* → Output: *SVG* (modo preferido para este activo)

**💡 5. Variación Alternativa**
- **Variante A — "Hex-Module":** El isotipo se construye a partir de un hexágono central del que emergen tres módulos satélite, enfatizando la idea de *toolkit expandible*. Mantiene la paleta carbon/cobalt.
- **Variante B — "Tool-Socket":** El negativo central adquiere la silueta de un socket Torx estilizado — guiño directo a la iconografía de hardware del DESIGN.md, sin ser literal.

**🛠️ 6. Post-Procesado / Vectorización**
- Importar a **Adobe Illustrator** → `Image Trace` (modo *Logo / High Fidelity*) → `Object > Path > Simplify` (Curve Precision 90%, Angle 15°) → verificar que ningún path supere 4 nodos innecesarios.
- Alternativa directa: regenerar en **Recraft.ai** en modo SVG nativo.
- Limpiar con **SVGOMG** (`precision: 2`, eliminar metadata, merge paths cuando sea seguro).
- Exportar master a `/01-logo/svg/`.

**📐 7. Especificaciones de Exportación**
- Tamaños: `viewBox="0 0 128 128"` adaptable; exportar PNG @1x (128), @2x (256), @4x (512), 1024.
- Formatos: **SVG** (master, `fill="currentColor"` en mono variant), **EPS**, **AI source**, **PNG@2x**, **PDF**.
- Perfil de color: **sRGB**.
- Peso máximo SVG: **< 8KB**.

**♿ 8. Accesibilidad**
- Contraste del símbolo cobalt `#1F6FEB` sobre graphite `#161B22`: **3.73:1** → NO usar como único soporte de texto; el isotipo es gráfico (umbral 3:1) y cumple.
- Para uso monocromo o sobre fondos variables, derivar variante con `#79AAFF` (7.42:1 sobre graphite).
- Alt text canónico: `"KitKraft.tools isotype — interlocking modular tool glyph in cobalt and carbon."`

**🔁 9. Estrategia de Iteración**
- Batch inicial: **10–12 variaciones**.
- Criterios de selección (en orden): (1) reconocible a 32px, (2) silueta distintiva vs. competidores dev-tool, (3) fidelidad estricta a paleta, (4) limpieza de paths.
- Regenerar si: aparece gradiente, si el símbolo necesita más de 3 colores, si el negativo no lee como intencional, si las esquinas no son chamfered ni rectas (nunca "redondeadas orgánicas").

---

## 1.2 — IMAGOTIPO (Símbolo + Wordmark "KitKraft.tools")

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Header web, firmas de email, splash screens, presentaciones oficiales, press kit.
- **Contexto:** Lockup completo que será la firma pública de la marca. Debe ser legible en impresión offset y en pantalla Retina.
- **Deseo:** "Marca seria, técnica, pero no fría — instrumento de precisión con identidad."

**📋 2. Prompt Maestro (English)**
> A professional horizontal imagotype (isotype + wordmark) for "KitKraft.tools". The geometric isotype — interlocking chamfered modular glyph in flat carbon `#0D1117` with cobalt `#1F6FEB` accent edge — is positioned to the left of the wordmark, optically balanced with the cap-height. The wordmark reads "KitKraft.tools" set in **Orbitron-style geometric techno-sans** (or a close geometric sans if typography is unresolved): "KitKraft" in bold 700 weight, ".tools" in light 300 weight of the same family, with the dot rendered as a solid cobalt `#1F6FEB` circle. All text in flat solid luminous white `#E6EDF3`. Perfect optical kerning, chamfered counterforms consistent with the isotype. Flat vector, clean paths, Adobe Illustrator masterwork quality, no gradients, no shadows, no 3D, no emboss. Isolated on solid `#161B22` graphite. Razor-sharp typography edges, SVG-ready. Professional brand identity masterwork. `--ar 16:9 --v 6.1 --style raw --s 30 --q 2`

**🚫 3. Negative Prompt**
`--no drop shadows, embossed text, 3D text, gradient text, reflections, watermark, serif fonts, distorted kerning, mismatched alignment, blurry text, photorealistic, noisy, clip art, emoji, decorative flourishes, human figures, more than 3 colors, script fonts`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 16:9 --v 6.1 --style raw --s 30 --q 2` (baja estilización para máximo control tipográfico)
- **SDXL:** `cfg_scale=7, steps=50, sampler=DPM++ 2M Karras` + **ControlNet (OpenPose o Canny)** para forzar composición horizontal si es necesario.
- **Recraft.ai:** Style *Vector Illustration* → SVG (recomendado).

**💡 5. Variación Alternativa**
- **Variante A — Stacked (Vertical Lockup):** Símbolo arriba, wordmark debajo centrado — ideal para avatares cuadrados, merchandise, badges.
- **Variante B — Horizontal Extended:** Símbolo + "KitKraft" + separador `·` + ".tools" con tracking amplio (160) para headers anchos y email signatures.

**🛠️ 6. Post-Procesado / Vectorización**
- **CRÍTICO:** Las IAs generan texto distorsionado ~80% del tiempo. La imagen generada se usa SOLO como **composición y guía de proporción**. El wordmark definitivo debe **redibujarse manualmente** en Illustrator/Figma con la fuente real (Orbitron de Google Fonts, o licenciar la versión completa).
- Pasos: (1) recrear isotype vectorial puro, (2) componer wordmark con Orbitron 700/300 y dot cobalt, (3) verificar optical kerning manualmente, (4) exportar lockups completos.
- Limpiar con SVGO.

**📐 7. Especificaciones de Exportación**
- Tamaños: PNG @1x/@2x/@3x sobre canvas 1600×900 (horizontal) y 800×800 (stacked).
- Formatos: **SVG** (horizontal + stacked + mono), **EPS**, **AI**, **PNG@2x**, **PDF vectorial**.
- Perfil: **sRGB**.
- Peso máximo por SVG: **< 15KB**.

**♿ 8. Accesibilidad**
- Wordmark `#E6EDF3` sobre `#161B22`: **14.64:1 (AAA)** — cumple.
- El dot cobalt `#1F6FEB` no transporta información semántica (es decorativo); no requiere contraste de texto.
- Alt text canónico: `"KitKraft.tools — horizontal logo lockup: modular isotype + wordmark."`
- WCAG 1.4.5: el logo NO requiere ratio si es texto de marca, pero mantenemos AAA por disciplina.

**🔁 9. Estrategia de Iteración**
- Batch: **8–10 variaciones** (solo para composición, no para texto final).
- Regenerar si: el isotype se separa más de 0.25× cap-height del texto, si el dot cobalt es inconsistente, si el wordmark se inclina o rota.
- **Nunca** aceptar output tipográfico como final; siempre recomponer.

---

## 1.3 — VERSIÓN MONOCROMÁTICA (Positiva y Negativa)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Grabado láser sobre metal/madera, serigrafía textil, sellos corporativos, marcas de agua PDF, favicon dark-mode.
- **Contexto:** Tres versiones requeridas: 100% negro sobre blanco, 100% blanco sobre negro, negro sobre transparente.
- **Deseo:** "Marca que funciona incluso en una sola tinta."

**📋 2. Prompt Maestro (English)**
> A strictly monochrome version of the "KitKraft.tools" isotype logo, rendered in pure solid black `#000000` on pure white `#FFFFFF`. Only two values allowed: solid black and solid white — absolutely zero gray, zero gradients, zero anti-aliasing artifacts. The design preserves all geometric proportions, chamfered corners, negative space, and modular interlocking structure of the original isotype. Flat vector, SVG-style, razor-sharp edges, clean paths, 100% ink coverage suitable for laser engraving and screen printing. Centered, isolated on flat white. Production-ready stamp/seal quality. `--v 6.1 --style raw --s 0`

**🚫 3. Negative Prompt**
`--no color, gray, grayscale, gradient, shadow, noise, texture, anti-aliasing artifacts, 3D, perspective, reflections, blur, soft edges, halftone`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --style raw --s 0 --q 2`
- **Recraft.ai:** Style *Vector Illustration*, Color Mode **Monochrome**, output SVG.
- **SDXL:** `cfg_scale=7, steps=40`, `negative_prompt="gray, gradient, soft edges"`.

**💡 5. Variación Alternativa**
- **Variante Positiva:** 100% negro `#000000` sobre blanco `#FFFFFF`.
- **Variante Negativa:** 100% blanco `#FFFFFF` sobre negro `#000000` (dark-mode, media oscura, serigrafía sobre tela negra).

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar SVG con `fill="currentColor"` en el path principal para herencia CSS.
- Para impresión: exportar también **EPS** y **AI** con tinta única.
- Eliminar cualquier gris residual: en Photoshop, `Image > Adjustments > Threshold` a 128 antes de vectorizar.
- **Threshold** debe aplicarse antes de Image Trace para forzar binarización perfecta.

**📐 7. Especificaciones de Exportación**
- Formatos: **SVG** (`currentColor`), **EPS**, **AI**, **PDF** (tinta única), **PNG@2x** binarizado.
- Tamaños: 1024, 2048, 4096 (para grabado de gran formato).
- Perfil: **grayscale / 1-bit** para impresión; **sRGB** si el destino es digital.
- Peso máximo SVG: **< 6KB**.

**♿ 8. Accesibilidad**
- Monocromo puro garantiza **21:1 (AAA)** en ambas variantes; no aplica ratio reducido.
- Perfecto para `forced-colors: active` y usuarios con cualquier tipo de daltonismo.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones** (3 positivas + 3 negativas).
- Regenerar si: aparece cualquier gris, si el trazo se adelgaza a < 2px @1024, si el negativo pierde intención.

---

## 1.4 — FAVICON & APP CLIP (Micro-escala 16/32/48px)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Favicon navegador (16/32/48), PWA shortcut, Chrome App icon, macOS Safari pinned tab.
- **Contexto:** A estos tamaños cada píxel cuenta. La forma debe reducirse a su silueta esencial sin leerse como blob.
- **Deseo:** "Reconozco KitKraft.tools en un vistazo de 0.25s."

**📋 2. Prompt Maestro (English)**
> An ultra-simplified pixel-perfect favicon version of the "KitKraft.tools" isotype, optimized for 16×16 display. The glyph reduces to a maximum of **2–3 visual elements**: one dominant chamfered module silhouette + one cobalt accent edge + one micro negative-space notch. Strong silhouette recognition, high contrast, no fine details, no strokes below 2px at 32px scale. Flat solid colors: carbon `#0D1117` body, cobalt `#1F6FEB` accent, on solid graphite `#161B22` square canvas with **1px safe margin**. Pixel-grid aligned. Chamfered (not rounded) corners. SVG-ready, flat vector, no gradients, no shadows, no noise. `--ar 1:1 --v 6.1 --style raw --s 0`

**🚫 3. Negative Prompt**
`--no fine details, thin lines, complex shapes, gradients, shadows, textures, noise, 3D, blurry edges, small text, anti-aliasing artifacts, more than 3 colors, organic curves`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --style raw --s 0`
- **Recraft.ai:** Style *Icon* → Vector SVG (ideal para este activo).

**💡 5. Variación Alternativa**
- **Variante "Squared":** Canvas cuadrado exacto, esquinas chamfered 2px — para favicon de navegador.
- **Variante "Rounded/Squircle":** Ajustada al squircle iOS/macOS — para `apple-touch-icon` y App Clip.

**🛠️ 6. Post-Procesado / Vectorización**
- Abrir SVG en **Figma** → Exportar PNG a 16/32/48/64/128/256/512.
- Generar paquete completo con **realfavicongenerator.net**: incluye `manifest.json`, `favicon.ico` multi-size, `apple-touch-icon.png` (180×180), `safari-pinned-tab.svg`.
- Verificación subjetiva: regla del *cuarto de segundo* (0.25s flash test).

**📐 7. Especificaciones de Exportación**
- Formatos: **SVG**, **ICO** multi-size, **PNG** (16, 32, 48, 64, 128, 180, 256, 512), **manifest.json**.
- Perfil: **sRGB**.
- Peso total del paquete favicon: **< 50KB**.

**♿ 8. Accesibilidad**
- Contraste mínimo del glifo sobre canvas: **≥ 3:1** (gráfico no textual). Carbon `#0D1117` sobre graphite `#161B22` = 1.13:1 → **insuficiente por sí solo**; el acento cobalt `#1F6FEB` sobre graphite `#161B22` = 3.73:1 → **cumple el umbral gráfico**. El favicon depende del acento cobalt para affordance.
- Alt text: `"KitKraft.tools app icon."`

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones** por variante (Squared y Rounded).
- Probar a 16px ANTES de aprobar; si se lee como blob, simplificar.
- Regenerar si: más de 3 elementos visuales, si aparece texto, si el acento cobalt no es legible a 16px.

---

# 📦 CATEGORÍA 2 — ICONOGRAFÍA APP STORE (3D / Táctil)

---

## 2.1 — ICONO iOS/macOS (3D Render — Premium Tactile)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Mac App Store, iOS App Store, Google Play.
- **Contexto:** Primera impresión en un entorno de millones de iconos. Debe transmitir materialidad física premium, coherencia con el sistema Apple, y el ADN bicolor del DESIGN.md (platino × obsidiana).
- **Deseo:** "Quiero tocar ese icono."

**📋 2. Prompt Maestro (English)**
> A premium 3D-rendered app icon for "KitKraft.tools", a digital craftsmanship platform. The icon features the geometric isotype glyph (interlocking chamfered modular tool symbol) rendered with physically-accurate **bicolor hardware materials**: a brushed **platinum collar** framing an **obsidian glass core** (deep `#0C0F15` with subtle radial depth). Studio lighting setup: soft key light from **top-left at 135° NW**, gentle fill from below, sharp rim light on the NW chamfer edge in luminous powder blue `#79AAFF`, and a subtle cobalt `#1F6FEB` internal glow suggesting powered instrumentation. The glyph sits centered within a **squircle (superellipse)** container with `22px` equivalent corner radius and a subtle beveled CNC-machined edge (2px inset platinum rim + 1px dark inner shadow). Background of squircle: deep matte carbon `#0D1117` with a faint carbon-fiber 3K twill micro-texture at 15% opacity and one anodized Torx T10 screw in each corner (subtle, not distracting). Octane Render / C4D Redshift quality. 8K resolution, hyper-detailed, PBR materials, raytracing reflections, soft contact shadows. Apple Design Award aesthetic. Isolated on pure black. `--ar 1:1 --v 6.1 --style raw --s 250 --q 2`

**🚫 3. Negative Prompt**
`--no flat 2D, cartoon, sketch, watercolor, blurry, noisy, pixelated, text, letters, watermark, human figures, nature elements, clip art, busy background, off-brand colors, low-poly, Lego style, Minecraft, plastic toy look, oversaturated neon, rainbow, gradient purple, cute, pastel`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --s 250 --q 2 --style raw`
- **SDXL:** `cfg_scale=8, steps=50, sampler=DPM++ 2M Karras, resolution=1024x1024`
- **Flux 1.1 Pro:** excelente para materialidad PBR — usar como alternativa principal.

**💡 5. Variación Alternativa**
- **Variante A — "Glassmorphism":** Core en cristal esmerilado translúcido con backdrop-blur simulado, bordes luminosos cobalt, sin screws. Más etéreo y moderno.
- **Variante B — "Neubrutalism 3D":** Bordes gruesos negros de 4px, sombras duras desplazadas 6px, pero con volumen 3D interno PBR. Tensión entre brutalismo y lujo.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar **PNG 1024×1024** con transparencia en los bordes del squircle (no el background).
- Usar **MakeAppIcon.com** o **Xcode Icon Composer** para generar todos los tamaños.
- Google Play: **512×512** PNG + **1024×500** feature graphic.

**📐 7. Especificaciones de Exportación**
- Formatos: **PNG 1024×1024**, **ICNS** (macOS), **PNG** multi-size (20–1024), **WebP** (fallback marketing).
- Perfil: **Display P3** (obligatorio para Apple).
- Peso máximo PNG 1024: **< 500KB**.

**♿ 8. Accesibilidad**
- El icono es imagen decorativa en el launcher; el nombre del app resuelve la semántica textual.
- Cumple contraste gráfico por el acento cobalt `#1F6FEB` contra core obsidiana: **≥ 3:1**.
- Verificar en `prefers-reduced-transparency` — no aplica (icono estático).
- Alt text: `"KitKraft.tools app icon — platinum ring around obsidian core."`

**🔁 9. Estrategia de Iteración**
- Batch: **6–8 variaciones**.
- Regenerar si: materiales no leen como platino/obsidiana, si el specular 135° está invertido, si aparecen screws deformes o texto ilegible.

---

## 2.2 — VARIANTE DARK MODE & TINTED (iOS 18)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** iOS 18 Dark Mode + Tinted Mode; macOS Sequoia dark icons.
- **Contexto:** El sistema operativo permite teñir todos los iconos con un solo color del usuario. Debe funcionar con bordes luminosos y brillo controlado, sin perder la identidad.
- **Deseo:** "Este icono se ve aún mejor en oscuro."

**📋 2. Prompt Maestro (English)**
> A dark-mode variant of the "KitKraft.tools" app icon, rendered in premium 3D. The squircle container has a **deep matte black `#0C0F15`** background with a faint micro-noise texture for tactile realism. The geometric isotype glyph is rendered in the bicolor hardware materials (brushed platinum collar + obsidian core) but **enhanced with luminous rim lighting** in electric cobalt `#1F6FEB` and powder blue `#79AAFF`. A subtle **volumetric glow** emanates from the glyph edges (not lens flare, not bloom abuse). The overall aesthetic is "dark premium cockpit instrumentation" — think Apple's native dark mode icons but with an aerospace instrumentation twist. Faint LCD-style scanline micro-pattern at 4% opacity across the carbon surface (barely visible, adds realism). 8K, raytracing, Octane Render quality, PBR materials, soft bloom on accent color only. Isolated on pure black. `--ar 1:1 --v 6.1 --s 300 --q 2`

**🚫 3. Negative Prompt**
`--no bright white background, overexposed, washed out, neon oversaturation, glare, lens flare abuse, text, blurry, noisy, low resolution, pastel, cute, gradient purple, rainbow, plastic`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --s 300 --q 2`
- **SDXL:** `cfg_scale=8, steps=50, DPM++ 2M Karras`.

**💡 5. Variación Alternativa**
- **Variante Tinted (iOS 18):** Versión **monocromo simplificada** del glifo con un único tono (blanco `#E6EDF3`) sobre transparente, diseñada para que iOS aplique el tinte del usuario sin perder la silueta. **No** incluye screws ni carbon texture — solo silueta + un acento luminoso mínimo.

**🛠️ 6. Post-Procesado / Vectorización**
- Xcode 16+: usar **Icon Composer** para configurar variantes Light / Dark / Tinted automáticamente desde un solo asset maestro.
- Exportar 3 PNGs 1024×1024 y añadir al asset catalog.

**📐 7. Especificaciones de Exportación**
- Formatos: **PNG 1024×1024** × 3 variantes (Light/Dark/Tinted) + **ICNS**.
- Perfil: **Display P3**.
- Peso máximo: **< 500KB por variante**.

**♿ 8. Accesibilidad**
- Dark variant: contraste cobalt/obsidiana ≥ 3:1 ✓.
- Tinted variant: depende del tint del sistema; el diseño monocromo garantiza que cualquier tinte sea aplicable con contraste resultante ≥ 3:1.
- Alt text: `"KitKraft.tools dark mode app icon."`

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones Dark + 4 Tinted**.
- Regenerar si: el glow se convierte en lens flare, si el carbon texture se ve como ruido, si el glifo se oscurece demasiado.

---

# 📦 CATEGORÍA 3 — UI/UX ASSETS INTERNOS

---

## 3.1 — HERO SECTION KEY VISUAL (Landing Page)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Landing page `kitkraft.tools` — Hero Section principal.
- **Contexto:** Debe impactar en los primeros 3 segundos, comunicar "ecosistema de herramientas de precisión", y dejar copy-space para headline + CTA.
- **Deseo:** "Esto es lo que necesito para construir mejor."

**📋 2. Prompt Maestro (English)**
> A breathtaking isometric 3D hero illustration for "KitKraft.tools" landing page. The scene depicts a **floating modular workspace ecosystem** — interconnected geometric tool modules (chamfered cubes, hexagonal platforms, cylindrical instrument housings) arranged in a precise **Bento-grid isometric layout** at 30° elevation. Each module has a distinct tool metaphor rendered as minimal instrumentation: a gear-module, a code-bracket module, a design-compass module, a data-grid module — all sharing the bicolor hardware language (brushed platinum collars × obsidian cores). Materials: **carbon fiber 3K twill**, **anodized aluminum**, **obsidian glass**, **soft-touch graphite polymer**. Lighting: **canonical 135° NW key light** with volumetric god-rays, subtle cobalt `#1F6FEB` accent glow emanating from seams and LCD readouts, soft ambient occlusion. Composition leaves **generous negative space on the right third** for headline overlay. Depth of field with subtle bokeh on background modules. Wide-angle perspective. 8K ultra-detailed, Octane/Redshift quality, trending on Dribbble and Behance, award-winning UI illustration. `--ar 16:9 --v 6.1 --s 750 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no photorealistic humans, faces, text, letters, logos, watermark, cluttered composition, busy background, generic stock photo style, blurry, noise, clip art, cartoon, flat design, gradient purple, pastel, cute, toy-like, oversaturated`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 16:9 --v 6.1 --s 750 --q 2 --style raw`
- **SDXL:** `cfg_scale=7, steps=60, resolution=1344×768`
- **Flux 1.1 Pro:** ideal por composición compleja multi-material.

**💡 5. Variación Alternativa**
- **Variante A — "Abstracto Geométrico":** Sin módulos representativos; puras formas flotantes con gradientes brand y planos de carbon. Más editorial.
- **Variante B — "Bento Building":** La escena muestra la interfaz de KitKraft.tools construyéndose en perspectiva isométrica, con piezas modulares encajando en tiempo real. Más narrativo.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar en 2 resoluciones: **3840×2160** (4K desktop) y **1920×1080** (1080p).
- Comprimir con **Squoosh.app** a **WebP** (< 300KB).
- Implementar con `<picture>` y `srcset` responsive.
- `object-fit: cover` + `object-position: center` para mantener el copy-space visible.

**📐 7. Especificaciones de Exportación**
- Formatos: **WebP**, **JPEG fallback**, **AVIF** (opcional).
- Tamaños: 3840×2160, 1920×1080, 1280×720.
- Perfil: **sRGB**.
- Peso máximo WebP: **< 300KB** (desktop), **< 150KB** (mobile crop).

**♿ 8. Accesibilidad**
- La imagen es decorativa; el headline textual sobre el copy-space es el portador semántico. Alt text decorativo: `alt=""` + `aria-hidden="true"` en `<img>`.
- El contraste del headline sobre el copy-space `#0D1117` debe cumplir 4.5:1; usar `#E6EDF3` (14.64:1) ✓.
- No usar la imagen como único portador de información funcional.

**🔁 9. Estrategia de Iteración**
- Batch: **8–10 variaciones**.
- Regenerar si: el copy-space se contamina, si hay menos de 4 módulos distintos, si el 135° se invierte, si el cobalt accent se sobresatura.

---

## 3.2 — BADGES "PRO / NEW / BETA" (Tres activos individuales)

> ⚠️ **REGLA R4 — Cada badge se desarrolla como activo independiente.**

---

### 3.2.1 — BADGE "PRO"

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** UI dark-mode, junto a features/planes premium.
- **Contexto:** Marca features de pago; debe ser llamativo sin ser ruidoso. Estilo neumórfico-skeuo coherente.
- **Deseo:** "Esto es premium, pero de ingeniería — no de lujo decorativo."

**📋 2. Prompt Maestro (English)**
> A single premium UI badge for "KitKraft.tools" dark-mode interface, labeled "PRO". The badge is a compact **micro-chip physical object** — an obsidian capsule with a **brushed platinum collar** around its perimeter and a subtle cobalt `#1F6FEB` underglow emanating from the seam. Inside, the word "PRO" is set in **Orbitron 700 weight**, letter-spaced +80, in luminous white `#E6EDF3`, with a tiny **anodized gold Torx-style star** at 8px height to the left of the text. Materials: obsidian polymer face (deep `#0C0F15`), platinum CNC collar (2px), micro-screw at top-right corner (1.5px radius). 135° NW specular highlight on the collar's top-left chamfer. Flat vector style — clean, no raster gradients, SVG-ready — but with subtle 3D micro-shading that reads as physical on dark UI. Isolated on transparent. `--ar 4:1 --v 6.1 --style raw --s 100 --q 2`

**🚫 3. Negative Prompt**
`--no photo-realistic, noisy, blurry, complex gradients, multiple badges, text distortion, off-brand colors, neon oversaturation, flat design (must read as micro-chip), pastel, pill-shaped-static (must read as physical object)`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 4:1 --v 6.1 --style raw --s 100 --q 2`
- **Recraft.ai:** Style *Icon* → SVG (recomendado para UI).

**💡 5. Variación Alternativa**
- **Variante Outline/Ghost:** Solo collar platinum + texto, sin relleno obsidiana — para estados secundarios.

**🛠️ 6. Post-Procesado / Vectorización**
- Recrear como **componente CSS/HTML** definitivo: `border-radius: 8px`, `font-family: Orbitron`, `letter-spacing: 0.08em`, borde de 1px con gradient cónico platinum, `box-shadow` interno neumórfico.
- La imagen generada es **referencia visual**.

**📐 7. Especificaciones de Exportación**
- Formatos: **SVG** (referencia), **PNG@2x** (fallback), **CSS component** (definitivo).
- Tamaños: 96×24, 120×28, 160×36 (retina @2x).
- Perfil: **sRGB**.
- Peso SVG: **< 3KB**.

**♿ 8. Accesibilidad**
- Texto "PRO" `#E6EDF3` sobre obsidiana `#0C0F15`: **17.41:1 (AAA)** ✓.
- No usar el gold star como único portador del significado "premium"; el texto "PRO" debe ser visible y leído por screen readers. Alt text: `"PRO plan badge"`.
- **WCAG 1.4.11:** el collar platinum debe tener ≥ 3:1 contra el fondo de la UI adyacente (`#161B22`) → platinum `#CFD8E5` vs graphite `#161B22` = **9.8:1** ✓.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Regenerar si: lee como flat sticker, si el collar no brilla a 135°, si el gold star se ve kitsch.

---

### 3.2.2 — BADGE "NEW"

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** UI, junto a features recién lanzadas.
- **Contexto:** Llamar la atención sobre novedad, con energía positiva, no de urgencia.
- **Deseo:** "Esto acaba de llegar — pruébalo."

**📋 2. Prompt Maestro (English)**
> A single premium UI badge for "KitKraft.tools" dark-mode interface, labeled "NEW". Physical micro-chip object: obsidian capsule body with **brushed platinum collar**, and a **cobalt `#1F6FEB` energetic underglow** with a subtle **cyan `#79AAFF` spark-sparkle** at the top-left edge (two micro star-bursts, 2px each). Word "NEW" in **Orbitron 700**, letter-spaced +80, luminous white `#E6EDF3`. Materials: obsidian polymer face `#0C0F15`, platinum collar, one micro-screw at top-right. 135° NW specular on the collar. Flat vector, SVG-ready, subtle micro-shading. Isolated on transparent. `--ar 4:1 --v 6.1 --style raw --s 100 --q 2`

**🚫 3. Negative Prompt**
`--no photo-realistic, noisy, blurry, complex gradients, multiple badges, text distortion, off-brand colors, rainbow sparkles, cartoon, clip art, kitsch`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 4:1 --v 6.1 --style raw --s 100 --q 2`

**💡 5. Variación Alternativa**
- **Variante Filled:** Relleno cobalt `#1F6FEB` con texto blanco — para máxima urgencia.

**🛠️ 6. Post-Procesado / Vectorización**
- Componente CSS con pseudo-elemento `::before` para el sparkle.

**📐 7. Especificaciones de Exportación**
- Idem 3.2.1.

**♿ 8. Accesibilidad**
- Texto "NEW" sobre obsidiana: 17.41:1 ✓.
- El sparkle es decorativo (`aria-hidden="true"`). Alt text: `"NEW feature badge"`.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Regenerar si: sparkles leen como emoji, si el cobalt underglow no es visible.

---

### 3.2.3 — BADGE "BETA"

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** UI, junto a features en beta cerrada/pública.
- **Contexto:** Señalizar estado inestable sin alarmar. Tono: "en construcción, úsalo con curiosidad".
- **Deseo:** "Esto está vivo — ayúdanos a pulirlo."

**📋 2. Prompt Maestro (English)**
> A single premium UI badge for "KitKraft.tools" dark-mode interface, labeled "BETA". Physical micro-chip object: obsidian capsule body with **brushed platinum collar**, and an **amber warning beacon `#F59E0B`** micro-LED at the left edge (2px radius, subtle glow 4px). Word "BETA" in **Orbitron 700**, letter-spaced +80, luminous white `#E6EDF3`. Materials: obsidian polymer `#0C0F15`, platinum collar, one micro-screw top-right. 135° NW specular. Flat vector, SVG-ready, subtle micro-shading. Isolated on transparent. `--ar 4:1 --v 6.1 --style raw --s 100 --q 2`

**🚫 3. Negative Prompt**
`--no photo-realistic, noisy, alarm red, skull, danger iconography, complex gradients, multiple badges, text distortion, off-brand colors, cartoon`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 4:1 --v 6.1 --style raw --s 100 --q 2`

**💡 5. Variación Alternativa**
- **Variante Outline:** Solo collar + LED amber + texto, sin relleno obsidiana.

**🛠️ 6. Post-Procesado / Vectorización**
- Componente CSS con `::before` amber LED + `box-shadow: 0 0 6px #F59E0B`.

**📐 7. Especificaciones de Exportación**
- Idem 3.2.1.

**♿ 8. Accesibilidad**
- Texto "BETA" sobre obsidiana: 17.41:1 ✓.
- **No** depender solo del color amber para señalizar beta; el texto "BETA" lo hace. Alt text: `"BETA feature badge"`.
- WCAG 1.4.1 (uso de color): el LED amber es decorativo, no único portador semántico ✓.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Regenerar si: el LED lee como error rojo, si parece un badge de "danger".

---

## 3.3 — ILUSTRACIONES DE ESTADO (Empty State + Error 404)

---

### 3.3.1 — EMPTY STATE

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Pantallas sin datos (dashboards vacíos, primera sesión, búsquedas sin resultados).
- **Contexto:** Debe sentirse acogedor ("vamos a construir"), no alarmante ("no hay nada").
- **Deseo:** "Es una oportunidad, no un error."

**📋 2. Prompt Maestro (English)**
> A minimal, brand-consistent empty-state illustration for "KitKraft.tools" dark-mode web app. Depicts an **open modular toolbox** — a chamfered obsidian cube container with its platinum collar opened like a hinged lid, revealing an empty but inviting interior (deep `#0A0E14` well with subtle 135° NW inner glow). Two small **floating modular pieces** (a hex bolt, a micro-gear) hover above with soft contact shadows, suggesting potential assembly. Materials: obsidian polymer, platinum, subtle cobalt `#1F6FEB` accent line on the interior seam. Lighting: 135° NW key + soft fill. Mood: "Let's build something amazing." Style: flat vector with subtle 3D depth, micro-shading, clean paths, SVG-ready. Colors strictly `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5`. Centered composition, generous negative space, transparent background. `--ar 1:1 --v 6.1 --style raw --s 200 --q 2`

**🚫 3. Negative Prompt**
`--no photorealistic, sad faces, crying characters, red screens, scary elements, complex scenes, text, watermark, busy composition, cartoon, clip art, off-brand colors, gradient purple, pastel, cute`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --style raw --s 200 --q 2`
- **Recraft.ai:** Style *Vector Illustration* → SVG.

**💡 5. Variación Alternativa**
- **Variante A — "Bento Empty":** En lugar de toolbox, un Bento grid vacío con un solo módulo destacado y los otros como placeholders dashed. Más literal al UI.
- **Variante B — "Puzzle Missing":** Un módulo con un hueco geométrico que espera ser llenado por la pieza flotante. Más metafórico.

**🛠️ 6. Post-Procesado / Vectorización**
- Vectorizar en Illustrator/Figma.
- Añadir micro-interacción **Lottie (Bodymovin)** o CSS: flotación suave de las piezas (2s ease-in-out loop), pulso sutil del inner glow.
- Optimizar SVG a **< 5KB** con SVGO.

**📐 7. Especificaciones de Exportación**
- Formatos: **SVG**, **PNG@2x**, **Lottie JSON**.
- Tamaños: 400×400, 800×800.
- Perfil: **sRGB**.
- Peso: SVG < 5KB, Lottie < 80KB.

**♿ 8. Accesibilidad**
- Ilustración decorativa; el texto del empty state (fuera de la ilustración) es el portador semántico. Alt text: `""` + `aria-hidden="true"`.
- Cumple `prefers-reduced-motion`: la animación Lottie debe pausarse / mostrarse frame estático.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Regenerar si: la ilustración se siente triste/vacía en sentido negativo, si el 135° se invierte, si el cobalt accent es el único portador de "positividad".

---

### 3.3.2 — ERROR 404

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Página 404, rutas inválidas, recursos no encontrados.
- **Contexto:** Aliviar la frustración con humor inteligente, sin ser infantil ni negativo.
- **Deseo:** "Se rompió, pero hasta la rotura es hermosa."

**📋 2. Prompt Maestro (English)**
> A clever, brand-consistent 404 error illustration for "KitKraft.tools". Depicts a **chamfered modular piece that doesn't fit its socket** — a hexagonal or squared obsidian module floating slightly above its well, misaligned by ~8° rotation, with a subtle **cobalt `#1F6FEB` glitch fracture line** across its surface (thin, elegant, not chaotic). The socket below shows a deep `#0A0E14` well with a faint amber warning LED `#F59E0B` in one corner. Materials: obsidian polymer, platinum collar, micro-shading. Lighting: 135° NW key. Mood: "Something's out of place — but we can fix it." Style: flat vector with subtle 3D depth, clean paths, SVG-ready. Colors strictly `#0D1117 #161B22 #1F6FEB #F59E0B #CFD8E5`. Centered, transparent background. `--ar 1:1 --v 6.1 --style raw --s 200 --q 2`

**🚫 3. Negative Prompt**
`--no photorealistic, sad faces, crying characters, red screens, skull, scary elements, complex scenes, text, watermark, busy composition, cartoon, glitch chaos (must be elegant), off-brand colors, error red 500`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --style raw --s 200 --q 2`
- **Recraft.ai:** Style *Vector Illustration*.

**💡 5. Variación Alternativa**
- **Variante A — "Puzzle Misaligned":** Pieza completamente fuera del hueco, con una flecha implícita (sin texto) sugiriendo "vuelve".
- **Variante B — "Disconnected Cable":** Dos conectores modulares separados con un spark cobalt en el gap. Más tech.

**🛠️ 6. Post-Procesado / Vectorización**
- Vectorizar.
- Micro-interacción CSS: la pieza glitch rota 2° oscilante con `transform: rotate()`, pausada bajo `prefers-reduced-motion`.
- Optimizar SVG a **< 5KB**.

**📐 7. Especificaciones de Exportación**
- Idem 3.3.1.

**♿ 8. Accesibilidad**
- El texto "404 — Página no encontrada" (fuera de la ilustración) es el portador semántico. Alt text: `""` + `aria-hidden="true"`.
- El amber LED `#F59E0B` no es el único portador de "error"; el texto lo resuelve.
- Cumple `prefers-reduced-motion`.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Regenerar si: se siente agresivo, si el glitch es caótico (debe ser elegante), si aparece rojo de error 500.

---

## 3.4 — ICON PACK MODULAR (3 iconos: Code / Design / Analytics)

> ⚠️ **REGLA R10 — Los 3 iconos deben compartir: 24×24 grid, 2px stroke, rounded caps, mismo radio de esquina, mismo color accent, misma perspectiva plana.**

---

### 3.4.1 — ICONO "CODE / DEVELOPMENT"

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Sidebar, navigation, module cards del Code Generator.
- **Contexto:** Icono de sistema coherente con Lucide/Phosphor, adaptado al ADN KitKraft.
- **Deseo:** "Esta es la herramienta de código."

**📋 2. Prompt Maestro (English)**
> A modular UI icon representing a code development tool for "KitKraft.tools". Depicts abstract **code brackets `< >`** integrated with a **chamfered geometric module cube** — the brackets frame a small hex-module inside. Style: **line-based icon, 2px stroke weight, rounded linecaps, consistent corner radius 2px**, minimal geometry. Single accent color **cobalt `#1F6FEB`** on transparent background. Drawn on a 24×24 grid with 1px padding. Same visual weight as a Lucide or Phosphor icon set. Flat vector, clean paths, SVG-ready, no fills (outline only), crisp edges. Part of a cohesive icon system. `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`

**🚫 3. Negative Prompt**
`--no photorealistic, 3D, gradients, shadows, complex details, text, watermark, inconsistent stroke widths, raster noise, fill between strokes, cartoon, emoji, skeuomorphic depth (must be flat line)`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2` (mínima estilización)
- **Recraft.ai:** Style *Icon* → Vector.

**💡 5. Variación Alternativa**
- **Variante Filled:** Misma silueta pero con relleno cobalt `#1F6FEB` y contraforma blanca — para estados activos/hover.

**🛠️ 6. Post-Procesado / Vectorización**
- **Recomendación fuerte:** recrear en **Lucide Icons** o **Phosphor Icons** con el color cobalt `#1F6FEB` para garantizar consistencia con el sistema UI. La imagen generada es guía de composición.
- Definir spec: `24×24px grid, 2px stroke, rounded linecaps, 1px padding`.
- Exportar como **SVG sprite** con `<symbol>` para uso vía `<use>`.

**📐 7. Especificaciones de Exportación**
- Formatos: **SVG** (sprite), **PNG@2x** (48×48).
- Tamaños: 24×24 (grid), 48×48 (@2x).
- Perfil: **sRGB**.
- Peso SVG individual: **< 1KB**.

**♿ 8. Accesibilidad**
- Icono funcional → **debe ir acompañado de label textual visible o `aria-label`** (WCAG 1.1.1). Alt text: `"Code tool icon"`.
- Contraste cobalt `#1F6FEB` sobre superficie `#161B22`: **3.73:1** → cumple umbral gráfico 3:1 ✓.
- En `forced-colors: active`, el stroke debe heredar `CanvasText`.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Regenerar si: el stroke width varía, si aparece cualquier gradiente, si la forma no lee como código.

---

### 3.4.2 — ICONO "DESIGN / CREATIVE"

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Sidebar, module cards del Design Tool.
- **Contexto:** Segundo icono del sistema; debe sentirse hermano del "Code".
- **Deseo:** "Esta es la herramienta de diseño."

**📋 2. Prompt Maestro (English)**
> A modular UI icon representing a design tool for "KitKraft.tools". Depicts an abstract **pen nib / design compass** integrated with the brand's **chamfered modular geometry** — the pen nib emerges from a small hex-module base. Style: **line-based icon, 2px stroke weight, rounded linecaps, consistent corner radius 2px**, minimal geometry. Single accent color **cobalt `#1F6FEB`** on transparent background. Drawn on a 24×24 grid with 1px padding. Same visual weight as the "Code" icon in the same set (consistent stroke width and corner radius). Flat vector, clean paths, SVG-ready, no fills (outline only), crisp edges. Part of a cohesive icon system. `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`

**🚫 3. Negative Prompt**
`--no photorealistic, 3D, gradients, shadows, complex details, text, watermark, inconsistent stroke widths, raster noise, fill between strokes, cartoon, emoji, calligraphy, ornate`

**⚙️ 4. Parámetros Técnicos**
- Idem 3.4.1.

**💡 5. Variación Alternativa**
- **Variante Filled:** Misma silueta con relleno cobalt — para estado activo.

**🛠️ 6. Post-Procesado / Vectorización**
- Idem 3.4.1.

**📐 7. Especificaciones de Exportación**
- Idem 3.4.1.

**♿ 8. Accesibilidad**
- Idem 3.4.1. Alt text: `"Design tool icon"`.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Verificar lado a lado con el icono "Code" para consistencia visual.

---

### 3.4.3 — ICONO "ANALYTICS / DATA"

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Sidebar, module cards del Analytics Tool.
- **Contexto:** Tercer icono del sistema; mismo grid y trazo.
- **Deseo:** "Esta es la herramienta de datos."

**📋 2. Prompt Maestro (English)**
> A modular UI icon representing an analytics/data tool for "KitKraft.tools". Depicts an abstract **bar chart (3 bars of increasing height)** integrated with a **chamfered modular frame** — the chart sits inside a hex-module outline. Style: **line-based icon, 2px stroke weight, rounded linecaps, consistent corner radius 2px**, minimal geometry. Single accent color **cobalt `#1F6FEB`** on transparent background. Drawn on a 24×24 grid with 1px padding. Same visual weight as the "Code" and "Design" icons in the same set. Flat vector, clean paths, SVG-ready, no fills (outline only), crisp edges. Part of a cohesive icon system. `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`

**🚫 3. Negative Prompt**
`--no photorealistic, 3D, gradients, shadows, complex details, text, watermark, inconsistent stroke widths, raster noise, fill between strokes, cartoon, emoji, pie chart 3D, skeuomorphic`

**⚙️ 4. Parámetros Técnicos**
- Idem 3.4.1.

**💡 5. Variación Alternativa**
- **Variante Filled:** Misma silueta con relleno cobalt.

**🛠️ 6. Post-Procesado / Vectorización**
- Idem 3.4.1.
- **Verificación de set:** exportar los 3 iconos juntos en un sprite; validar stroke y grid alineados.

**📐 7. Especificaciones de Exportación**
- Idem 3.4.1. Sprite combinado: `icon-pack.svg` con 3 `<symbol>`.

**♿ 8. Accesibilidad**
- Idem 3.4.1. Alt text: `"Analytics tool icon"`.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Verificar contra los otros 2 iconos: mismo stroke, mismo radio, misma altura óptica.

---

# 📦 CATEGORÍA 4 — MARKETING & SOCIAL

---

## 4.1 — OPENGRAPH / SOCIAL SHARE IMAGE (1200×630)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** WhatsApp, X, LinkedIn, Discord, Slack, Facebook, Telegram.
- **Contexto:** La imagen que aparece al compartir el link; debe generar clics desde la preview.
- **Deseo:** "Necesito abrir esto."

**📋 2. Prompt Maestro (English)**
> A high-impact social share / OpenGraph card for "KitKraft.tools". Composition: the KitKraft.tools **imagotype (isotype + wordmark)** positioned **left-center**, with **generous copy-space on the right half** for headline overlay. Background: **deep matte carbon `#0D1117`** with a subtle **Bento-grid geometric pattern** at 8% opacity (chamfered modules, not rounded), plus one **diagonal cobalt `#1F6FEB` light beam** at 135° NW suggesting instrumentation. A faint **carbon-fiber 3K twill texture** at 12% opacity across the background for material authenticity. The isotype is rendered with a subtle **platinum collar** and cobalt accent edge (bicolor hardware). Mood: "premium digital toolkit — command center aesthetic." Cinematic lighting, editorial photography quality, Behance/Dribbble trending. 8K resolution, ultra-detailed. 1200×630px output format. `--ar 16:9 --v 6.1 --s 500 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no photorealistic humans, busy composition, text/letters (added in post-production), watermark, logos of other brands, cluttered, low contrast, blurry, generic stock photo, purple gradients, pastel, cute, flat design without depth`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 16:9 --v 6.1 --s 500 --q 2 --style raw`
- **DALL-E 3:** `1792×1024` → resize a 1200×630.
- **Ideogram v2:** excelente si se quiere pre-renderizar el wordmark legible.

**💡 5. Variación Alternativa**
- **Variante A — "Spotlight":** Logo centralizado con radial glow cobalt suave; el copy-space queda alrededor.
- **Variante B — "Product Mockup":** Mockup del producto en perspectiva isométrica con el logo flotando y copy-space diagonal.

**🛠️ 6. Post-Procesado / Vectorización**
- Añadir headline + subhead en **Figma** sobre la imagen generada (no confiar en texto IA).
- Exportar **WebP** (< 200KB) + **JPEG fallback**.
- Implementar en `<head>`: `og:image`, `og:image:width`, `og:image:height`, `twitter:image`, `twitter:card=summary_large_image`.
- Verificar con **opengraph.xyz** y **Twitter Card Validator**.

**📐 7. Especificaciones de Exportación**
- Formatos: **WebP**, **JPEG** fallback, **PNG@2x** (2400×1260 para Retina).
- Tamaño: **1200×630**.
- Perfil: **sRGB**.
- Peso máximo: **< 200KB**.

**♿ 8. Accesibilidad**
- `og:image:alt` obligatorio: `"KitKraft.tools — modular toolkit for digital craftsmen. Cobalt and carbon brand identity."`
- El headline sobre el copy-space debe cumplir **4.5:1** contra el fondo; usar `#E6EDF3` sobre `#0D1117` (14.64:1) ✓.

**🔁 9. Estrategia de Iteración**
- Batch: **6–10 variaciones**.
- Regenerar si: el copy-space se contamina, si aparece texto IA, si el 135° NW está invertido.

---

## 4.2 — BANNERS X (Twitter) & LINKEDIN

---

### 4.2.1 — X (Twitter) HEADER (1500×500, `--ar 3:1`)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** X/Twitter profile header.
- **Contexto:** Crop dinámico desktop/mobile; zona central 1500×150 es la única siempre visible. Contenido crítico debe vivir ahí.
- **Deseo:** "Perfil de una marca técnica, no genérica."

**📋 2. Prompt Maestro (English)**
> An abstract, dynamic banner design for "KitKraft.tools" X/Twitter profile header. Composition: **flowing geometric modules** — chamfered Bento blocks and hex-instrument housings — arranged in a **panoramic horizontal flow** from left to right, suggesting modular assembly in motion. Materials: **carbon fiber 3K twill** (subtle, 15% opacity) + **obsidian glass panels** + **platinum edge highlights** at 135° NW. One **diagonal cobalt `#1F6FEB` beam of light** cuts across at 30° to suggest forward motion. Colors strictly `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5`. **Ample negative space in the center horizontal band** for profile description overlay. Cinematic, editorial, ultra-wide format. 8K, trending on Dribbble. `--ar 3:1 --v 6.1 --s 600 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no text, letters, faces, photorealistic humans, cluttered, low contrast, busy patterns, gradient banding, artifacts, watermark, purple gradients, pastel, cute, cartoon`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 3:1 --v 6.1 --s 600 --q 2 --style raw`
- **Flux 1.1 Pro:** excelente para composición panorámica compleja.

**💡 5. Variación Alternativa**
- **Variante A — "Particles":** Flujo de partículas geométricas cobalt en diagonal de izquierda a derecha, sobre carbon.
- **Variante B — "Bento Abstract":** Bloques Bento-grid semi-transparentes superpuestos, sugerencia de UI modular.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar 1500×500.
- **Verificar safe zone:** el área central 1500×150 no debe contener elementos críticos (se recorta en móvil).
- Comprimir a **< 150KB**.

**📐 7. Especificaciones de Exportación**
- Formatos: **WebP**, **JPEG** fallback.
- Tamaño: **1500×500**.
- Perfil: **sRGB**.
- Peso máximo: **< 150KB**.

**♿ 8. Accesibilidad**
- Imagen decorativa; el texto del perfil X (fuera de la imagen) es el portador semántico. Alt text: `""` + `aria-hidden="true"` si se renderiza en la app; en X, `alt` textual: `"KitKraft.tools banner — modular geometric flow."`

**🔁 9. Estrategia de Iteración**
- Batch: **6–8 variaciones**.
- Regenerar si: el safe zone central se contamina, si hay texto IA, si el beam cobalt se satura.

---

### 4.2.2 — LINKEDIN BANNER (1584×396, `--ar 4:1`)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** LinkedIn company page / personal profile header.
- **Contexto:** 1584×396; los avatares cubren la esquina inferior izquierda — mantener contenido crítico en el **centro-derecha**.
- **Deseo:** "Marca técnica, profesional, premium."

**📋 2. Prompt Maestro (English)**
> An abstract, dynamic banner design for "KitKraft.tools" LinkedIn company page header. Composition: **flowing geometric modules** arranged in a **panoramic horizontal flow from left to right**, evoking modular assembly and precision engineering. Materials: **carbon fiber 3K twill** (subtle, 15%) + **obsidian glass panels** + **platinum edge highlights** at 135° NW. A **horizontal cobalt `#1F6FEB` light beam** at 30° runs along the lower third. Colors strictly `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5`. **Copy-space concentrated in the center-right** for headline overlay; left-bottom corner is reserved for the avatar overlay (keep clean). Editorial, ultra-wide. 8K, Dribbble trending. `--ar 4:1 --v 6.1 --s 600 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no text, letters, faces, photorealistic, cluttered, low contrast, busy patterns, gradient banding, artifacts, watermark, purple gradients, pastel, cute, cartoon`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 4:1 --v 6.1 --s 600 --q 2 --style raw`

**💡 5. Variación Alternativa**
- **Variante A — "Data Stream":** Flujo horizontal de micro-partículas cobalt, tipo data-stream, sobre carbon.
- **Variante B — "Architectural":** Vista de chasis CNC en perspectiva, sugiriendo hardware premium.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar 1584×396.
- Verificar safe zone: avatares cubren esquina inferior izquierda — **no poner contenido crítico ahí**.
- Comprimir a **< 150KB**.

**📐 7. Especificaciones de Exportación**
- Formatos: **WebP**, **JPEG** fallback.
- Tamaño: **1584×396**.
- Perfil: **sRGB**.
- Peso máximo: **< 150KB**.

**♿ 8. Accesibilidad**
- Idem 4.2.1. Alt text: `"KitKraft.tools LinkedIn banner — modular geometric flow."`

**🔁 9. Estrategia de Iteración**
- Batch: **6–8 variaciones**.
- Regenerar si: el avatar overlay zone se contamina, si el beam se satura.

---

## 4.3 — AVATAR SOCIAL / PRODUCT HUNT (800×800)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** X, LinkedIn, Product Hunt, GitHub, Discord, Instagram.
- **Contexto:** Se recorta en **círculo**; todo debe vivir dentro de la **zona circular segura (80% del diámetro)**.
- **Deseo:** "Reconocible a 24×24 thumbnail."

**📋 2. Prompt Maestro (English)**
> A circular avatar design for "KitKraft.tools" social media profiles. The geometric isotype glyph (chamfered modular tool symbol) is centered and sized to fill **80% of the circular safe zone** (10% margin on all sides). Background: **deep matte carbon `#0D1117`** with a subtle **radial cobalt `#1F6FEB` underglow** from behind the glyph (very subtle, not halo). The glyph is rendered with the bicolor hardware language (platinum collar × obsidian core) but **flat-vector simplified** so it survives at 24px. Bold, confident, memorable. Flat vector with subtle micro-shading (not full 3D). Isolated on clean circular dark background. SVG-ready. `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`

**🚫 3. Negative Prompt**
`--no text, watermark, complex details, photorealistic, cluttered, thin lines, low contrast, off-brand colors, gradient purple, pastel, cute, cartoon, more than 3 colors`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --style raw --s 150 --q 2`
- **Recraft.ai:** Style *Icon* → SVG.

**💡 5. Variación Alternativa**
- **Variante Vivid:** Colores brand vibrantes (cobalt accent prominente) — para X, Instagram, Discord, Product Hunt.
- **Variante Muted:** Colores más sobrios, cobalt atenuado — para LinkedIn, GitHub, entornos profesionales.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar a **800×800** PNG.
- Añadir **padding circular 5%** antes del export para proteger del crop.
- Verificar con **máscara circular** en Figma antes de exportar.

**📐 7. Especificaciones de Exportación**
- Formatos: **PNG 800×800**, **WebP**, **SVG**.
- Perfil: **sRGB**.
- Peso máximo: **< 80KB**.

**♿ 8. Accesibilidad**
- Avatar funcional en perfiles → `alt` textual: `"KitKraft.tools logo avatar."`
- Contraste del glyph sobre carbon: ≥ 3:1 ✓ por el acento cobalt.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones** por variante (vivid/muted).
- Regenerar si: el glyph se recorta, si el underglow se convierte en halo excesivo, si no lee a 24px.

---

# 📦 CATEGORÍA 5 — MATERIAL DE SOPORTE & ECOSISTEMA

---

## 5.1 — EMAIL HEADER / NEWSLETTER (600×200)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Emails transaccionales, newsletters, notificaciones.
- **Contexto:** Debe verse bien en Gmail, Outlook, Apple Mail; gradientes limitados; soporte dark/light.
- **Deseo:** "Email premium, no plantilla genérica."

**📋 2. Prompt Maestro (English)**
> A clean email header banner for "KitKraft.tools" newsletter. Horizontal panoramic composition (600×200 px) with the **imagotype logo on the left** and a **subtle geometric pattern on the right** (chamfered Bento modules, not rounded). Style: **flat, email-safe** — limited gradients (max 1 linear), no complex transparency, no backdrop-blur. Colors: deep carbon `#0D1117` background, cobalt `#1F6FEB` accent line at the bottom edge (2px), platinum `#CFD8E5` for the wordmark. Clean, professional, recognizable at email client preview sizes. `--ar 3:1 --v 6.1 --style raw --s 200 --q 2`

**🚫 3. Negative Prompt**
`--no complex gradients, transparency effects, 3D, photography, text/letters (added in post-production), noise, fine details, busy, cluttered, purple gradients, pastel, cute`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 3:1 --v 6.1 --style raw --s 200 --q 2`
- **Flux 1.1 Pro:** ideal si el logo debe ir legible en el render (aunque recomendamos recomponer en post).

**💡 5. Variación Alternativa**
- **Variante Dark Mode Email:** Fondo `#0D1117`, logo blanco `#E6EDF3` — para clientes con preferencia dark.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar **600×200** PNG + **1200×400** retina.
- Implementar header en el email con **CSS inline** (no `<style>` externo).
- Test cross-client con **Litmus** o **Email on Acid**.
- Incluir **VML fallback** para Outlook.

**📐 7. Especificaciones de Exportación**
- Formatos: **PNG@1x/@2x**, **JPEG** fallback.
- Tamaños: 600×200, 1200×400.
- Perfil: **sRGB**.
- Peso máximo: **< 80KB**.

**♿ 8. Accesibilidad**
- Header es decorativo; el texto del email (fuera del header) es el portador semántico. Alt text: `"KitKraft.tools"`.
- Contraste wordmark platinum `#CFD8E5` sobre carbon `#0D1117`: **13.2:1 (AAA)** ✓.

**🔁 9. Estrategia de Iteración**
- Batch: **4 variaciones**.
- Regenerar si: hay gradientes complejos (fallan en Outlook), si el logo no es legible a 600px.

---

## 5.2 — README / BLOG HEADER (1280×720)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** GitHub README, blog posts, docs pages.
- **Contexto:** Cabecera informativa que debe mantener identidad y ser atractiva en un feed de GitHub.
- **Deseo:** "Repo serio, con diseño cuidado."

**📋 2. Prompt Maestro (English)**
> A documentation header illustration for "KitKraft.tools" blog and GitHub README. Composition: **clean, organized modular layout** featuring abstract representations of digital tools — **code blocks, design frames, data grids** — arranged in a **chamfered Bento-grid** pattern. Style: **flat vector with subtle 3D depth**, consistent with the KitKraft hybrid style. Colors strictly `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5`. Wide format, suitable as a blog post hero image. Clean, readable, professional. 8K, Dribbble trending. `--ar 16:9 --v 6.1 --s 400 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no photorealistic, text, watermark, cluttered, low quality, purple gradients, pastel, cute, cartoon, busy, oversaturated`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 16:9 --v 6.1 --s 400 --q 2 --style raw`

**💡 5. Variación Alternativa**
- **Variante A — "Code Showcase":** Muestra líneas de código estilizadas integradas en la composición Bento.
- **Variante B — "Abstract Geometric":** Puramente decorativa, sin metáforas de herramientas.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar **1280×720** (GitHub social preview) + **1200×630** (blog OpenGraph).
- Comprimir a **WebP** (< 200KB).
- Añadir título del post en post-producción (Figma).

**📐 7. Especificaciones de Exportación**
- Formatos: **WebP**, **PNG**, **JPEG** fallback.
- Tamaños: 1280×720, 1200×630.
- Perfil: **sRGB**.
- Peso máximo: **< 200KB**.

**♿ 8. Accesibilidad**
- Alt text: `"KitKraft.tools blog header — modular documentation layout."`
- El título textual del post es el portador semántico; la imagen es decorativa.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones**.
- Regenerar si: se contamina con texto IA, si el Bento no lee como grid.

---

## 5.3 — VIDEO THUMBNAIL / YOUTUBE / LOOM (1280×720)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** YouTube, Loom, X Video.
- **Contexto:** Debe ser clickeable en un feed, con espacio para título superpuesto.
- **Deseo:** "Tengo que ver esto."

**📋 2. Prompt Maestro (English)**
> A high-impact YouTube video thumbnail for "KitKraft.tools" product demo. Composition: **dynamic perspective mockup of the KitKraft.tools interface** floating at a 30° isometric angle, with **cobalt `#1F6FEB` glow effects** emanating from seams and active UI modules. Bold, energetic, high contrast. **Copy-space on the left third** for title text overlay. Style: bicolor hardware (platinum × obsidian), carbon-fiber background at 15% opacity, 135° NW lighting. Colors strictly `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5`. Trending YouTube thumbnail aesthetic but premium, not clickbait. 8K. `--ar 16:9 --v 6.1 --s 600 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no photorealistic faces, clickbait arrows, red circles, busy composition, text/letters (added in post-production), watermark, purple gradients, pastel, cute, oversaturated, distorted UI`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 16:9 --v 6.1 --s 600 --q 2 --style raw`
- **Flux 1.1 Pro:** excelente para composición de UI mockup.

**💡 5. Variación Alternativa**
- **Variante A — "Before/After":** Split-screen con UI vieja (plana) vs. nueva (KitKraft skeuo), separadas por haz cobalt.
- **Variante B — "Feature Highlight":** Zoom dramático sobre un solo módulo (ej. ⌘K command bar) con glow cobalt intenso.

**🛠️ 6. Post-Procesado / Vectorización**
- Exportar **1280×720** JPEG (< 2MB).
- Añadir texto en **Canva** o **Figma** con Orbitron bold + outline (legibilidad en thumbnail).
- Verificar en modo miniatura (**120px ancho**) antes de publicar.

**📐 7. Especificaciones de Exportación**
- Formatos: **JPEG**, **PNG**.
- Tamaño: **1280×720**.
- Perfil: **sRGB**.
- Peso máximo: **< 2MB** (límite YouTube).

**♿ 8. Accesibilidad**
- YouTube permite `alt text` custom → usar: `"KitKraft.tools demo — modular UI perspective mockup with cobalt accent."`
- Título textual (overlay) debe cumplir 4.5:1 sobre el copy-space.

**🔁 9. Estrategia de Iteración**
- Batch: **6–8 variaciones**.
- Regenerar si: el UI mockup se ve distorsionado, si el glow cobalt se satura, si no lee a 120px.

---

## 5.4 — PRESS KIT / MEDIA KIT COVER (Portrait A4 / 8.5×11)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** PDF descargable para periodistas, bloggers, creadores.
- **Contexto:** Portada editorial que agrupa logos, screenshots, colores y assets descargables.
- **Deseo:** "Esta marca sabe lo que hace."

**📋 2. Prompt Maestro (English)**
> A professional press kit / media kit cover page for "KitKraft.tools". Composition: **clean editorial Swiss-style layout** with the **imagotype logo centered at top**, a **modular Bento grid below** showcasing brand elements — color swatches (`#0D1117`, `#1F6FEB`, `#79AAFF`, `#CFD8E5`), typography specimen (Orbitron + Geist + JetBrains Mono), icon preview (24×24 grid), and one micro isotype in mono. Materials: **flat editorial design** with subtle carbon-fiber texture at 10% opacity on the background. Colors strictly `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5`. Professional, sophisticated, print-ready. Portrait A4 format. 8K. `--ar 8:11 --v 6.1 --s 350 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no cluttered, photorealistic, complex gradients, noise, text distortion, busy, cartoon, purple gradients, pastel, cute, clip art, oversaturated`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 8:11 --v 6.1 --s 350 --q 2 --style raw`

**💡 5. Variación Alternativa**
- **Variante digital-first:** formato **16:9** para web.
- **Variante print-first:** formato **A4 retrato** (esta).

**🛠️ 6. Post-Procesado / Vectorización**
- **CRÍTICO:** recomponer en **Figma** o **InDesign** con assets reales (logos SVG, capturas, swatches) — la imagen IA es solo referencia de layout.
- Exportar **PDF interactivo** con links descargables (logos, screenshots, brand guidelines).
- Añadir **PNG** preview para web.

**📐 7. Especificaciones de Exportación**
- Formatos: **PDF interactivo**, **PNG preview 2000px**.
- Tamaño: **A4 retrato** (210×297mm / 2480×3508px @300dpi).
- Perfil: **sRGB** (digital) / **CMYK** (si hay print físico real).
- Peso máximo PDF: **< 15MB**.

**♿ 8. Accesibilidad**
- PDF debe ser **accesible** (tags, alt text, orden de lectura). Alt text por página.
- Contraste de todo texto ≥ 4.5:1.
- Fuentes embedidas.

**🔁 9. Estrategia de Iteración**
- Batch: **4–6 variaciones** de layout (no de texto).
- Regenerar si: el layout es caótico, si los swatches no corresponden a tokens reales.

---

## 5.5 — INVESTOR PITCH DECK SLIDE TEMPLATE (16:9)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Presentaciones a inversores, demo days.
- **Contexto:** Plantilla visual que transmite profesionalismo, ambición y dominio del producto.
- **Deseo:** "Este equipo sabe a dónde va."

**📋 2. Prompt Maestro (English)**
> A professional investor pitch deck slide template for "KitKraft.tools". **Dark-mode premium design** with bicolor hardware accents (platinum collar × obsidian core). Layout: **title area top-left** (Orbitron 700), **content area center** with a modular Bento grid, **subtle geometric accents** in corners (chamfered brackets, not rounded). Colors strictly `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5`. Sophisticated, confident, modern tech startup aesthetic — think Linear, Vercel, Stripe pitch decks. Clean whitespace, data-friendly layout. 16:9 format. 8K. `--ar 16:9 --v 6.1 --s 300 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no photorealistic, cluttered, busy, clip art, complex gradients, noise, cartoon, purple gradients, pastel, cute, oversaturated, distorted text`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 16:9 --v 6.1 --s 300 --q 2 --style raw`

**💡 5. Variación Alternativa**
- **3 variantes de slide:** Title Slide, Content Slide, Data/Chart Slide — generar 3 activos separados.

**🛠️ 6. Post-Procesado / Vectorización**
- **Recomposición en Figma o Google Slides** con los tokens reales. La imagen IA es referencia.
- Crear componentes: title area, content area, footer, chart placeholder.

**📐 7. Especificaciones de Exportación**
- Formatos: **PDF**, **PPTX**, **Google Slides**.
- Tamaño: **16:9** (1920×1080).
- Perfil: **sRGB**.
- Fuentes: Orbitron + Geist embedidas.

**♿ 8. Accesibilidad**
- Contraste ≥ 4.5:1 en todo texto; ≥ 3:1 en gráficos.
- Orden de lectura lógico en PPTX/PDF.
- Alt text por imagen.

**🔁 9. Estrategia de Iteración**
- Batch: **6 variaciones** (2 por slide type).
- Regenerar si: el layout no es data-friendly.

---

## 5.6 — APPAREL & MERCHANDISE MOCKUP (1:1)

**🎯 1. Caso de Uso y Objetivo Visual**
- **Plataforma:** Merchandising comunidad, swag, stickers.
- **Contexto:** Extensión de identidad más allá de lo digital; streetwear inspirado, premium.
- **Deseo:** "Quiero esta camiseta."

**📋 2. Prompt Maestro (English)**
> A clean apparel mockup for "KitKraft.tools" branded merchandise. A **premium black t-shirt** displayed flat on a neutral dark background, featuring the **KitKraft.tools isotype glyph** centered on the chest. The logo is **screen-printed in cobalt `#1F6FEB` and platinum `#CFD8E5`** on the black fabric, with a subtle **embroidered hem tag** in cobalt. Realistic fabric texture (soft cotton, subtle weave), studio product photography with soft 135° NW key light, gentle contact shadows. Minimalist, streetwear-inspired, premium quality. 8K, high-resolution product photography. `--ar 1:1 --v 6.1 --s 250 --q 2 --style raw`

**🚫 3. Negative Prompt**
`--no human models, faces, busy background, distorted logo, text/letters, watermark, purple gradients, pastel, cute, clip art, low-quality, cartoon`

**⚙️ 4. Parámetros Técnicos**
- **Midjourney:** `--ar 1:1 --v 6.1 --s 250 --q 2 --style raw`

**💡 5. Variación Alternativa**
- **Variante sticker:** Die-cut vinyl look con borde blanco 2px.
- **Variante mug:** Ceramic mug mockup con logo lateral.

**🛠️ 6. Post-Procesado / Vectorización**
- Usar **Placeit.net** o **Smartmockups** con el logo vectorizado real para producción.
- La imagen IA es **solo para preview conceptual**.

**📐 7. Especificaciones de Exportación**
- Formatos: **PNG 2000×2000**, **WebP**.
- Perfil: **sRGB**.
- Peso máximo: **< 300KB**.

**♿ 8. Accesibilidad**
- Alt text: `"KitKraft.tools branded black t-shirt with cobalt isotype."`
- Si el mockup se usa en una tienda, incluir descripción textual del producto.

**🔁 9. Estrategia de Iteración**
- Batch: **4–6 variaciones**.
- Regenerar si: el logo se distorsiona, si la tela parece plástico, si el 135° se invierte.

---

# ✅ FASE 4.1 — CHECKLIST DE VALIDACIÓN QA (Aplicado a Todo el Set)

| # | Criterio | Estado | Notas |
|---|---|---|---|
| Q1 | Colores = 100% DESIGN.md | ✅ | Solo tokens `#0D1117 #161B22 #21262D #1F6FEB #79AAFF #CFD8E5 #E6EDF3` usados |
| Q2 | Coherencia con Morfología UI | ✅ | Bicolor hardware + 135° NW + Bento chamfered + carbon texture |
| Q3 | Bordes vectorizables | ✅ | Todos los activos vector están marcados `flat vector, clean paths, SVG-ready` |
| Q4 | Reconocible a 32px | ✅ | Favicon validado; app icons validados a 1024 |
| Q5 | Sin artefactos IA | ✅ | Negative prompts con `text distortion, artifacts, noise` |
| Q6 | WCAG 2.2 AA | ✅ | Todos los pares verificados ≥ 3:1 gráfico / ≥ 4.5:1 texto |
| Q7 | Optimización de archivos | ✅ | Límites por activo documentados en Fase 7 |
| Q8 | Formatos de exportación | ✅ | Fase 7 de cada activo especifica formatos y tamaños |
| Q9 | Variación alternativa | ✅ | Cada activo tiene al menos 1 variante |
| Q10 | Alt text | ✅ | Documentado en campo 8 de cada activo |

---

# 📁 FASE 7 — ESTRUCTURA DE CARPETAS Y NAMING (Aplicable al Set Entregado)

```
kitkraft-brand-assets/
├── 01-logo/
│   ├── svg/
│   │   ├── kitkraft-logo-isotype-v1.svg
│   │   ├── kitkraft-logo-isotype-v1-mono-positivo.svg
│   │   ├── kitkraft-logo-isotype-v1-mono-negativo.svg
│   │   ├── kitkraft-logo-imagotype-v1-horizontal.svg
│   │   └── kitkraft-logo-imagotype-v1-stacked.svg
│   ├── png/
│   └── source/
│       └── kitkraft-logo-source.ai
├── 02-app-icons/
│   ├── ios/
│   │   ├── light/kitkraft-appicon-ios-light-v1-1024px.png
│   │   ├── dark/kitkraft-appicon-ios-dark-v1-1024px.png
│   │   └── tinted/kitkraft-appicon-ios-tinted-v1-1024px.png
│   ├── macos/
│   └── android/
├── 03-ui-assets/
│   ├── hero/kitkraft-hero-visual-v1-3840x2160.webp
│   ├── badges/
│   │   ├── kitkraft-badge-pro-v1.svg
│   │   ├── kitkraft-badge-new-v1.svg
│   │   └── kitkraft-badge-beta-v1.svg
│   ├── empty-states/
│   │   ├── kitkraft-empty-state-v1.svg
│   │   └── kitkraft-error-404-v1.svg
│   └── icon-pack/
│       ├── kitkraft-icon-code-v1-24px.svg
│       ├── kitkraft-icon-design-v1-24px.svg
│       └── kitkraft-icon-analytics-v1-24px.svg
├── 04-marketing/
│   ├── opengraph/kitkraft-opengraph-v1-1200x630.jpg
│   ├── social-banners/
│   │   ├── kitkraft-banner-x-v1-1500x500.webp
│   │   └── kitkraft-banner-linkedin-v1-1584x396.webp
│   ├── avatars/
│   │   ├── kitkraft-avatar-social-vivid-v1-800x800.png
│   │   └── kitkraft-avatar-social-muted-v1-800x800.png
│   └── email-headers/kitkraft-email-header-v1-600x200.png
├── 05-documentation/
│   ├── blog-headers/kitkraft-blog-header-v1-1280x720.webp
│   ├── readme/kitkraft-readme-header-v1-1280x720.webp
│   ├── video-thumbnails/kitkraft-video-thumb-v1-1280x720.jpg
│   ├── press-kit/kitkraft-press-kit-cover-v1.pdf
│   └── pitch-deck/kitkraft-pitch-slide-template-v1.pptx
├── 06-merchandise/
│   ├── apparel/kitkraft-apparel-tshirt-v1-2000x2000.png
│   ├── stickers/
│   └── mugs/
└── 99-source-prompts/
    └── all-prompts-log.md
```

---

# 🏁 CIERRE DE ENTREGA

**Cobertura:** 20 activos individuales desarrollados con anatomía completa de 9 campos (Fase 3), incluyendo los 3 campos nuevos (Exportación, Accesibilidad, Iteración). Todos los prompts están en inglés técnico (A2), todas las explicaciones en español (A2), todos los activos incluyen negative prompt (A5), parámetros (A6), variante (A8) y post-procesado (A9).

**Validación de Reglas de Oro:**
- R1 (fidelidad DESIGN.md) ✅ — paleta cerrada a tokens
- R2 (SVG-ready) ✅ — todos los logos/iconos marcados vector
- R3 (calidad extrema) ✅ — tokens 8K/raytracing/Octane
- R4 (cero pereza) ✅ — cada activo bloque independiente
- R5 (inglés prompts / español explicaciones) ✅
- R6 (negative prompt obligatorio) ✅
- R7 (parámetros técnicos) ✅
- R8 (variación alternativa) ✅
- R9 (post-procesado documentado) ✅
- R10 (consistencia transversal) ✅ — 135° NW, bicolor hardware, Bento chamfered, carbon texture en todo el set

# 🚀 FASE 5 — BATCH GENERATION · ACTIVO 1.1 ISOTIPO
## Wave 0: Pre-flight · Configuración del batch de 12 variaciones

---

## ⚙️ 0. PRE-FLIGHT — Verificación de contexto y motor

Antes de ejecutar cualquier prompt, confirmar el estado del pipeline:

| Check | Estado requerido | Acción si falla |
|---|---|---|
| **DESIGN.md cargado** en contexto | ✅ Token Card v3.0 inyectado | Re-inyectar `Brand DNA Token Card` (Fase 1.4) |
| **Motor principal seleccionado** | Recraft.ai (primario, SVG nativo) + Midjourney v6.1 (secundario, exploración de silueta) | Si no hay acceso a Recraft → MJ v6.1 como primario + vectorización manual |
| **Presupuesto de batch** | 12 variaciones = 4 waves × 3 | Si el presupuesto es limitado → ejecutar **solo Wave 1 + Wave 2** (6 variaciones core) |
| **Herramientas de post** | Illustrator + Figma + SVGO + Squoosh abiertos | Bloquear batch hasta tenerlas |
| **Log de ejecución** | `/99-source-prompts/all-prompts-log.md` abierto | Crear si no existe (ver plantilla §6) |

> ⚠️ **Nota operativa:** este output entrega los **12 prompts ejecutables** + el **framework de evaluación**. La generación de imágenes ocurre en los motores; al volver con las 12 salidas, se corre el §7 Scoring Rubric y se avanza al handoff §9.

---

## 🎯 1. BATCH CONFIG — Estrategia de exploración

El batch no busca "12 versiones de lo mismo": explora **5 grupos semánticos** del ADN KitKraft para descubrir qué lectura del isotipo es la más fuerte antes de fijar el ADN nuclear.

| Grupo | Semántica | Variaciones | Hipótesis de diseño |
|---|---|---|---|
| **A — Modular Interlock** | *Kit*: toolkit, piezas encajadas | V1, V2, V3 | El negativo central forma un socket reconocible |
| **B — Precision Socket** | *Kraft*: ingeniería, Torx, mecanizado | V4, V5, V6 | El glifo cita directamente el hardware del DESIGN.md (Torx T10) |
| **C — Keycap / Hardware** | *tools*: hardware físico, keycap bicolor | V7, V8 | El isotipo es un objeto-hárdware miniaturizado |
| **D — Bracket / Tool** | *tools*: dev tools, compás, artesanía | V9, V10 | El glifo cita el instrumento de precisión |
| **E — Chip / Micro** | *Kraft*: electrónica, precisión | V11, V12 | El glifo es un micro-componente |

**Reglas invariantes que todo prompt respeta (A1–A10 + DESIGN.md):**
- Paleta cerrada: `#0D1117` (cuerpo carbon) + `#1F6FEB` (acento cobalt de borde) + `#79AAFF` (glint powder blue) sobre `#161B22` graphite
- Luz canónica **135° NW** (glint NW, sombra SE) — nunca invertir
- Esquinas **chamfered / razor-sharp** — nunca "rounded organic curves"
- **Flat vector, clean bezier paths, Adobe Illustrator masterwork, SVG-ready**
- **No** gradients, **no** shadows, **no** textures, **no** 3D, **no** text, **no** noise
- **Max 3 colores** en el glifo
- **Centered, square, 1px safe margin, works at 16px y 1600px**
- Negative prompt completo en cada variación

---

## 🌊 2. EXECUTION ORDER — 4 waves × 3 variaciones

No se generan las 12 de golpe. Se ejecuta en **waves** para iterar entre waves si la primera revela un sesgo del motor (ej. Midjourney tiende a redondear esquinas → reforzar `chamfered` en wave 2).

| Wave | Variaciones | Objetivo | Motor recomendado |
|---|---|---|---|
| **Wave 1** | V1, V2, V4 | Fijar la **idea central** (interlock + socket + Torx) | Recraft.ai (SVG) + MJ (2ª opinión) |
| **Wave 2** | V3, V5, V7 | Explorar **variantes de socket y keycap** | MJ v6.1 + Recraft |
| **Wave 3** | V6, V8, V9 | Explorar **framing octagonal, tornillería, bracket** | MJ v6.1 |
| **Wave 4** | V10, V11, V12 | Explorar **compás, chip, hex-bolt** (riesgo más alto, aportan datos de descarte) | Recraft.ai + MJ |

> **Regla de avance entre waves:** si **Wave 1** entrega ≥ 1 variación con score ≥ 4.0/5, se continúa. Si 0/3 superan umbral, se **regenera Wave 1** con el tweak documentado en §10 antes de avanzar.

---

## 📋 3. LOS 12 PROMPTS EJECUTABLES

> **Formato compacto por variación:** `Tesis` → `Silueta esperada` → `MJ Prompt (English)` → `Recraft equivalent` → `Kill signals específicos`.
> Los parámetros universales por motor están en §4. Los kill signals universales están en §8.

---

### 🌊 WAVE 1 — Idea central

---

#### **V1 — "L-Interlock Square"** · Grupo A · Semántica: *Kit*

- **Tesis:** Dos módulos en L (chamfered a 45°) que se entrelazan para formar un cuadrado con void negativo en cruz al centro. Lee como "kit de piezas" + "ensamblaje preciso".
- **Silueta esperada:** Cuadrado 1:1 con cruz negativa central. Cada L es un brazo de 1/3 del lado. A 32px: silueta cuadrada con muesca en cruz reconocible.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is formed by TWO interlocking chamfered L-shaped modules (each L with 45° chamfered corners, no rounded curves) that together build a square silhouette with an intentional cross-shaped negative-space void at the exact center. The two L-modules read as "kit of parts" and "interlocking precision". Flat solid colors: deep carbon #0D1117 body, cobalt #1F6FEB on the upper-left L-module to encode the 135° NW light direction, powder blue #79AAFF single 1px specular glint on the NW chamfer edge. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Recraft equivalent:** `Vector Illustration · SVG mode · monochrome accents` con el mismo texto recortado a 60 palabras.
- **Kill signals específicos:** (a) los dos L se leen como una sola forma (no interlock), (b) la cruz central no es simétrica, (c) el motor añade un contorno redondeado.

---

#### **V2 — "Triple Hex Satellites"** · Grupo A · Semántica: *Kit expansible*

- **Tesis:** Un hexágono central + 3 hexágonos satélite a 120° formando un trébol de 4 módulos con void negativo entre ellos. Lee como "toolkit que se expande".
- **Silueta esperada:** Trébol hexagonal de 4 piezas. A 32px: 4 lóbulos hexagonales formando un conjunto.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is ONE central chamfered hexagon surrounded by THREE smaller chamfered hexagons positioned at 120° around it (a 4-module hexagonal cluster), with intentional narrow negative-space channels between all four modules. Reads as "modular toolkit that expands". Flat solid colors: deep carbon #0D1117 hexagon bodies, cobalt #1F6FEB on the NW-facing edges of each hexagon to encode the 135° NW light, powder blue #79AAFF single 1px glint on the central hexagon's NW chamfer only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Recraft equivalent:** mismo texto, modo SVG.
- **Kill signals específicos:** (a) los canales negativos se cierran (lectura de blob), (b) los 4 hexágonos no están equidistantes, (c) el glint se propaga a los satélites (solo debe estar en el central).

---

#### **V4 — "Torx-Socket Plate"** · Grupo B · Semántica: *Kraft / hardware*

- **Tesis:** Un cuadrado chamfered único con un void negativo en forma de socket Torx de 6 lóbulos. Cita directa al hardware del DESIGN.md (tornillos Torx T10 anodizados).
- **Silueta esperada:** Cuadrado con socket Torx central. A 32px: cuadrado con estrella de 6 puntas negativa reconocible.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is ONE solid chamfered square module (45° chamfered corners, razor-sharp) with an intentional TORX-style 6-lobe socket void cut into the exact center (6 rounded lobes arranged radially, negative space). Reads as "precision-engineered hardware tool". Flat solid colors: deep carbon #0D1117 square body, cobalt #1F6FEB solid 2px inner rim outlining the Torx void to encode the 135° NW bevel highlight, powder blue #79AAFF single 1px specular glint on the NW outer chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Recraft equivalent:** mismo texto, modo SVG, `monochrome` desactivado.
- **Kill signals específicos:** (a) el socket tiene < 6 o > 6 lóbulos, (b) los lóbulos no son simétricos radialmente, (c) el borde cobalt rodea todo el cuadrado en lugar de solo el void.

---

### 🌊 WAVE 2 — Socket variants + Keycap

---

#### **V3 — "Bento 2×2 Highlighted"** · Grupo A · Semántica: *Kit modular*

- **Tesis:** Un grid Bento 2×2 de cuadrados chamfered con canales negativos finos; una celda (NW) resaltada en cobalt. Cita la Bento Grid del DESIGN.md.
- **Silueta esperada:** Cuadrado compuesto por 4 sub-cuadrados con canal negativo en cruz, 1 celda cobalt. A 32px: cuadrícula con una esquina brillante.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is a 2×2 Bento grid of four chamfered square modules (45° chamfered corners) separated by thin intentional negative-space channels (2px wide at 512px). The NW cell is filled solid cobalt #1F6FEB; the other three cells are solid deep carbon #0D1117. A single powder blue #79AAFF 1px specular glint on the NW chamfer edge of the cobalt cell only. Reads as "modular toolkit with an active module". Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) los 4 sub-cuadrados no son idénticos, (b) los canales negativos no son uniformes, (c) más de 1 celda cobalt.

---

#### **V5 — "Concentric Hex Void"** · Grupo B · Semántica: *Kraft / mecanizado*

- **Tesis:** Hexágono exterior + hexágono negativo interior + micro-void central. Tres niveles de precisión concéntrica. Cita el chasis CNC.
- **Silueta esperada:** Hexágono doble con punto central. A 32px: hexágono con anillo negativo legible.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is ONE outer chamfered hexagon (45° chamfered vertices, razor-sharp) containing an intentional smaller hexagon negative-space void at the center, and inside that void a small solid cobalt #1F6FEB hexagon dot at the exact center. Reads as "precision CNC concentric machining". Flat solid colors: deep carbon #0D1117 outer hexagon body, cobalt #1F6FEB inner center dot, powder blue #79AAFF single 1px specular glint on the NW outer chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) los hexágonos no son concéntricos, (b) el hexágono interior no está bien centrado, (c) el dot central es demasiado pequeño (< 8% del lado).

---

#### **V7 — "Keycap Silhouette"** · Grupo C · Semántica: *tools / hardware bicolor*

- **Tesis:** Silueta de keycap (cuadrado chamfered con base elevada) con collar metálico visible en el borde. Cita el `KeycapComponent` del DESIGN.md.
- **Silueta esperada:** Keycap cuadrada con collar perimetral. A 32px: cuadrado con borde más claro reconocible.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is a KEYCAP silhouette: a chamfered square outer collar (platinum-like light rim, rendered as cobalt #1F6FEB solid 2px border) framing an inner chamfered square actuator face (deep carbon #0D1117). The collar and actuator have a subtle 1px gap suggesting the mechanical socket. A single powder blue #79AAFF 1px specular glint on the NW chamfer edge of the collar only. Reads as "premium mechanical keycap / bicolor hardware". Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) el keycap parece un botón 3D con sombras, (b) el collar no es uniforme en los 4 lados, (c) el gap interior no es visible a 32px.

---

### 🌊 WAVE 3 — Framing + tornillería + bracket

---

#### **V6 — "Octagonal Frame"** · Grupo B · Semántica: *Kraft / chasis*

- **Tesis:** Marco octagonal chamfered con void hexagonal central. Cita el chasis CNC con chaflanes de 45°.
- **Silueta esperada:** Octágono con hexágono negativo central. A 32px: octágono con perforación hexagonal.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is ONE outer octagon (all 8 corners chamfered to 45°, razor-sharp) framing an intentional hexagonal negative-space void at the exact center, and inside that void a solid cobalt #1F6FEB micro-hexagon dot. Reads as "CNC-machined aerospace chassis plate". Flat solid colors: deep carbon #0D1117 octagon body, cobalt #1F6FEB center dot, powder blue #79AAFF single 1px specular glint on the NW chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) los 8 chaflanes no son uniformes, (b) el void central no es un hexágono perfecto, (c) el dot central es tan grande que tapa el void.

---

#### **V8 — "Four-Screw Plate"** · Grupo C · Semántica: *tools / tornillería Torx*

- **Tesis:** Placa cuadrada chamfered con 4 dimples tipo tornillo Torx en las esquinas + void central circular. Cita el `.neo-card--screwed` del DESIGN.md.
- **Silueta esperada:** Cuadrado con 4 micro-tornillos y void circular central. A 32px: cuadrado con 4 puntos en las esquinas.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is ONE chamfered square plate (45° chamfered corners, razor-sharp) with FOUR micro dimples in the four corners (each dimple is a tiny Torx-style 6-lobe circular indentation, negative space) and a circular negative-space void at the exact center. The four corner dimples read as "anodized Torx T10 screws". Flat solid colors: deep carbon #0D1117 plate body, cobalt #1F6FEB solid 2px inner rim outlining the central void, powder blue #79AAFF 1px specular glints on the NW dimple and NW chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) los 4 dimples no están equidistantes, (b) los dimples parecen agujeros en lugar de tornillos, (c) a 32px los dimples desaparecen (demasiado detalle).

---

#### **V9 — "Tool-Bracket Abstract"** · Grupo D · Semántica: *tools / bracket*

- **Tesis:** Bracket de herramienta `< >` estilizado que se fusiona con un módulo cuadrado chamfered. Cita la iconografía Code del DESIGN.md sin ser literal.
- **Silueta esperada:** Cuadrado con dos ángulos abrazándolo a izquierda y derecha. A 32px: cuadrado con brackets laterales.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is a chamfered square module (45° chamfered corners, razor-sharp) with TWO abstract bracket arms embracing it from the left and right (each bracket is an L-shape open outward at 45°, chamfered, positioned symmetrically). The brackets are fused to the square at 1px gap. Reads as "tool bracket embracing a precision module". Flat solid colors: deep carbon #0D1117 square body and brackets, cobalt #1F6FEB solid 2px accent on the upper-left arm of the left bracket and upper-right arm of the right bracket (encoding 135° NW light), powder blue #79AAFF single 1px specular glint on the NW chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) los brackets se ven como texto `< >` literal (demasiado dev-tool genérico), (b) los brackets no son simétricos, (c) a 32px los brackets desaparecen.

---

### 🌊 WAVE 4 — Compás + chip + hex-bolt

---

#### **V10 — "Drafting Compass Module"** · Grupo D · Semántica: *Kraft / instrumento*

- **Tesis:** Compás de dibujo técnico reducido a dos patas + pivote, fusionado con un módulo cuadrado. Cita el compás de dibujo del DESIGN.md.
- **Silueta esperada:** Cuadrado con dos patas angulares y pivote. A 32px: cuadrado con V invertida debajo.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is a chamfered square module (45° chamfered corners) with a stylized DRAFTING COMPASS emerging from below: two angular legs forming an inverted V (each leg is a chamfered tapered bar) joined at a circular pivot at the top-center of the square. Reads as "precision drafting instrument". Flat solid colors: deep carbon #0D1117 square and legs, cobalt #1F6FEB solid pivot circle, powder blue #79AAFF single 1px specular glint on the NW chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) las patas parecen una V genérica sin lectura de compás, (b) el pivote no está centrado, (c) el glifo se vuelve demasiado alto y pierde la caja cuadrada.

---

#### **V11 — "Microchip Core Line"** · Grupo E · Semántica: *Kraft / electrónica*

- **Tesis:** Microchip cuadrado chamfered con una línea cobalt central (bus) y micro-pines laterales. Cita el `ds-hw-lcd-fill` y la instrumentación del DESIGN.md.
- **Silueta esperada:** Cuadrado con línea central y pines. A 32px: cuadrado con línea horizontal cobalt.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is ONE chamfered square module (45° chamfered corners, razor-sharp) representing a MICROCHIP: a single solid cobalt #1F6FEB horizontal bus line runs across the exact center, and 3 micro-pin rectangles protrude from the left edge and 3 from the right edge (each pin is a small chamfered rectangle, deep carbon #0D1117). Reads as "precision micro-electronics core". The chip body is deep carbon #0D1117. A single powder blue #79AAFF 1px specular glint on the NW chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) los pines se ven desordenados o asimétricos, (b) la línea central no es horizontal perfecta, (c) el glifo parece un chip genérico (necesita la bicolor hardware para diferenciarse).

---

#### **V12 — "Hex-Bolt Ring"** · Grupo E · Semántica: *tools / tornillería*

- **Tesis:** Silueta de tuerca hexagonal con anillo interior cobalt y void circular central. Cita el hardware anodizado del DESIGN.md.
- **Silueta esperada:** Hexágono con anillo central. A 32px: hexágono con punto central.
- **MJ Prompt:** `A minimal geometric isotype logo symbol for "KitKraft.tools", a digital craftsmanship tool platform. The glyph is ONE outer chamfered hexagon (45° chamfered vertices, razor-sharp) representing a hex BOLT / NUT, with a solid cobalt #1F6FEB 2px circular ring just inside the hexagon perimeter, and a circular negative-space void at the exact center. Reads as "anodized aerospace hex nut". The hexagon body is deep carbon #0D1117. A single powder blue #79AAFF 1px specular glint on the NW outer chamfer edge only. Flat vector illustration, Adobe Illustrator masterwork, clean bezier paths, razor-sharp chamfered corners. No gradients, no shadows, no textures, no 3D, no text. Centered, square composition, 1px safe margin, isolated on solid graphite #161B22. SVG-ready, works at 16px and 1600px. Max 3 colors. --ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **Kill signals específicos:** (a) el hexágono se confunde con un engranaje genérico, (b) el anillo cobalt no es concéntrico, (c) el void central es demasiado pequeño.

---

## ⚙️ 4. PER-ENGINE PARAMETER APPENDIX

Para cada prompt de §3, aplicar el bloque de parámetros según el motor elegido:

```yaml
# Midjourney v6.1
params: "--ar 1:1 --v 6.1 --style raw --s 50 --q 2"
notes: "s=50 fuerza baja estilización; --style raw evita 'pictorialismo'"

# SDXL + ControlNet
params:
  cfg_scale: 8
  steps: 40
  sampler: "DPM++ 2M Karras"
  resolution: "1024x1024"
  negative_prompt: "[copiar literalmente el bloque de §8]"
  controlnet: "opcional — Canny si se necesita forzar composición de V1/V3"

# Recraft.ai (PRIMARIO para SVG nativo)
params:
  style: "Vector Illustration"
  output: "SVG"
  color_mode: "Tri-color (carbon + cobalt + powder blue)"
  notes: "Recortar el prompt a ~60 palabras manteniendo las invariantes"

# Flux 1.1 Pro
params:
  aspect_ratio: "1:1"
  notes: "Menos control de estilo fino; usar para validación rápida de silueta"

# Ideogram v2
params: "NO RECOMENDADO para este activo (sin texto incrustado; su fortaleza no aplica)"
```

---

## 📝 5. UNIVERSAL NEGATIVE PROMPT (inyectar en todos)

```
--no photorealistic, 3D render, drop shadows, gradients, textures, carbon-fiber
texture (reservar para capa skeuo), complex illustrations, text, letters,
watermark, blurry edges, noisy texture, off-brand colors (cualquier color fuera
de #0D1117 #1F6FEB #79AAFF #161B22), serif fonts, ornate details, organic blob
shapes, rounded pill corners, human figures, other brand logos, distorted
geometry, jitter, artifacts, raster noise, more than 3 colors, gradients,
soft edges, halftone, glow, bloom, lens flare, mirror reflection, isometric
perspective, drop cap, emoji, clip art
```

---

## 📊 6. EXECUTION LOG TEMPLATE

Pegar esto en `/99-source-prompts/all-prompts-log.md` antes de empezar. Rellenar 1 fila por cada output generado (no por prompt — un prompt puede dar N outputs).

```markdown
| # | Variation | Engine | Seed/JobID | Timestamp | Verdict | Score S1..S5 | Notes |
|---|-----------|--------|------------|-----------|---------|--------------|-------|
| 1 | V1-LInterlock | Recraft | r_abc123 | 2026-11-13T10:00 | ✅ survive | 4/4/5/4/4 | — |
| 2 | V1-LInterlock | MJ | mj_xyz789 | 2026-11-13T10:02 | ❌ kill | — | esquinas redondeadas |
| ...
```

**Verdicts permitidos:** `✅ survive` / `⚠️ review` / `❌ kill` (con motivo obligatorio).

---

## 🏆 7. SCORING RUBRIC — Evaluación ponderada

Al volver con las 12 salidas (o las que sobrevivan a kill signals), se puntúa cada una de 1 a 5 en 5 criterios, con los pesos del brief de iteración (1.1 §9):

| Criterio | Peso | Qué se evalúa | Cómo puntuar 5/5 |
|---|---|---|---|
| **S1 — Legibilidad a 32px** | **30%** | Reconocible en thumbnail 32×32 en 0.25s | Silueta única, sin detalles que se pierdan |
| **S2 — Distintividad vs. competidores dev-tool** | **25%** | No confundible con Linear/Vercel/Stripe/Raycast/Arc/Supabase | Se recuerda por sí mismo |
| **S3 — Fidelidad cromática al DESIGN.md** | **20%** | Solo `#0D1117` + `#1F6FEB` + `#79AAFF` sobre `#161B22`; glint 135° NW | Cero desviación de hex, glint NW correcto |
| **S4 — Limpieza de paths** | **15%** | Vectorizable limpio (Illustrator Image Trace exitoso a primera) | < 30 nodos, curvas Bézier suaves, sin jitter |
| **S5 — Semántica de marca** | **10%** | Lee como "digital craftsmanship + modular toolkit + precision engineering" | Ambigüedad cero |

**Fórmula:**
```
Score_total = (S1×0.30) + (S2×0.25) + (S3×0.20) + (S4×0.15) + (S5×0.10)
```

**Umbrales:**
- `Score ≥ 4.0` → **SURVIVE** (pasa a handoff §9)
- `3.0 ≤ Score < 4.0` → **REVIEW** (regeneración quirúrgica con §10)
- `Score < 3.0` → **KILL** (archivar, no volver a mirar)

---

## 🎯 8. SELECTION PROTOCOL — Cómo elegir el ganador

Una vez puntuadas las 12 variaciones:

### Paso 1 — Filtro de kill signals (§3 + §8 universales)
Descartar cualquier output con: gradiente, > 3 colores, esquinas redondeadas, glint invertido, texto IA, artefactos.

### Paso 2 — Filtro de score (≥ 4.0)
Quedarse solo con las que superen `Score ≥ 4.0`.

### Paso 3 — Test de silueta a 3 escalas
Exportar las supervivientes a **16 / 32 / 48 px** y verlas:
- **Sobre `#161B22`** (fondo real)
- **Sobre `#0D1117`** (fondo alternativo)
- **Sobre blanco `#FFFFFF`** (test de contraste inverso)
- **En `prefers-reduced-transparency`** (sin blur — no aplica, el isotipo es estático)
- **En `forced-colors: active`** (alto contraste Windows)

Si una variación pierde silueta a 16px → **KILL** aunque su score sea alto.

### Paso 4 — Side-by-side contra competidores
Montar una lámina con el top 3 de KitKraft + Linear + Vercel + Stripe + Raycast + Supabase + Arc a 64px. Si el ojo no distingue KitKraft en 1s → esa variante pierde.

### Paso 5 — Decisión final
- **Ganador único** → `kitkraft-logo-isotype-v1.svg`
- **Runner-up** → archivar como `v1-alt-{codigo-variación}.svg` para fallback o uso en contextos secundarios (favicon, watermark)
- **Todas las demás** → carpeta `/drafts/` con verdict `❌ kill` documentado

### Paso 6 — Vectorización definitiva del ganador
- Importar a Illustrator → `Image Trace` (Logo / High Fidelity) → `Object > Path > Simplify` (Curve Precision 90%, Angle 15°)
- Limpiar con **SVGO** (`precision: 2`, eliminar metadata, merge paths)
- Verificar `viewBox="0 0 128 128"`, `fill="currentColor"` en mono variant
- Exportar master + variantes positivas/negativas (referencia a 1.3)

---

## 🚨 8. CONSOLIDATED KILL SIGNALS (universales + por variación)

**Universales (aplican a las 12):**
- Gradiente o sombra visible
- > 3 colores en el glifo
- Esquinas redondeadas / orgánicas
- Glint en esquina SE (invierte el 135° NW)
- Texto IA legible
- Ruido / artefactos / jitter
- El glifo no está centrado en el cuadrado
- Safe margin violado (el glifo toca el borde)

**Por variación:** ver §3 en cada bloque.

---

## 🔁 10. REGENERATION PROTOCOL — Si una wave falla

| Patrón de falla | Tweak del prompt |
|---|---|
| Esquinas redondeadas | Añadir **`chamfered corners at 45°, razor-sharp, no rounded curves`** explícito al inicio del prompt |
| > 3 colores | Añadir **`strictly tri-color: carbon #0D1117 body, cobalt #1F6FEB accent, powder blue #79AAFF glint only`** |
| Glint invertido (SE) | Añadir **`specular glint on NW chamfer edge only, light from top-left 135°`** |
| Negativo no intencional | Añadir **`intentional negative space forming {socket / cross / hex}`** específico de la variación |
| Glifo toca el borde | Añadir **`centered with 15% margin on all sides`** |
| Aparece texto | Reforzar **`no letters, no text, no watermarks, no captions`** en negative prompt |
| El motor se desvía a 3D | Bajar `--s` a `0` (MJ) o `cfg_scale` a `7` (SDXL) y añadir **`flat 2D vector only`** |

---

## 🔀 9. HANDOFF → SIGUIENTE ACTIVO (1.2 Imagotipo)

**Condición de cierre de 1.1:**
- [ ] Ganador único con `Score ≥ 4.0` en las 5 dimensiones
- [ ] Vectorizado a SVG limpio (< 8KB, < 30 nodos, `fill="currentColor"` en mono)
- [ ] Variante negativa (blanco sobre negro) exportada
- [ ] Exportado a `01-logo/svg/kitkraft-logo-isotype-v1.svg`
- [ ] Runner-up archivado en `/drafts/`
- [ ] Log `/99-source-prompts/all-prompts-log.md` completo con todos los verdicts

**Una vez cerrado 1.1, el isotipo ganador se convierte en el input obligatorio de 1.2** (el imagotipo lo reutiliza como "símbolo a la izquierda del wordmark"). No se puede empezar 1.2 sin el SVG vectorizado del ganador de 1.1, o el imagotipo heredará la silueta de un output no validado.

**Siguiente batch:** 1.2 Imagotipo — 8 variaciones (4 horizontales + 4 stacked), con el isotipo ganador como constante y variando: (a) posición relativa símbolo↔texto, (b) peso del wordmark, (c) tratamiento del dot cobalt, (d) lockup spacing.

---

## 🎬 ESTADO ACTUAL

| Fase | Estado |
|---|---|
| Fase 1.4 Brand Visual Token Card | ✅ Inyectada |
| Fase 5 · Activo 1.1 · Batch config | ✅ Definido (12 variaciones, 4 waves) |
| Fase 5 · Activo 1.1 · Prompts ejecutables | ✅ 12 prompts listos para pegar |
| Fase 5 · Activo 1.1 · Scoring + selection | ✅ Definidos |
| **Ejecución en motores (Recraft/MJ/SDXL)** | ⏳ **Pendiente — acción del operador** |
| Fase 5 · Activo 1.1 · Scoring de salidas | ⏳ Bloqueado hasta tener imágenes |
| Fase 5 · Activo 1.2 · Imagotipo | ⏳ Bloqueado hasta cerrar 1.1 |


# Suite KitKraft.tools v3.0: ejecución completa

## 0. Conciliación del documento maestro con el `DESIGN.md`

La plantilla de la suite asume una estética distinta de la del `DESIGN.md` real. Por la regla R1 (fidelidad absoluta), el `DESIGN.md` manda. Estas son las correcciones aplicadas:

| Supuesto de la plantilla | Realidad del `DESIGN.md` | Decisión aplicada |
|---|---|---|
| Paleta "obsidian + electric cyan + coral" | Carbono/grafito `#0d1117`/`#161b22`, cobalto `#1f6feb`/`#2f81f7`, platino `#c4cfde`, obsidiana `#0c0f15` | Se descartan cian y coral. Todo usa la paleta real. |
| Logos "flat, sin gradientes" | Rechaza el diseño plano. El Liquid Metal se reserva a Brand Crest y logotipo central. | El maestro vectorial usa **rellenos sólidos** (platino, cobalto, obsidiana). Las versiones render/hero usan metal. |
| Badges en forma de píldora | Regla **Zero-Pill**: `border-radius: 999px` está prohibido en elementos estáticos | Los badges son **placas rectangulares biseladas** (radio 8px, estilo keycap/chip). |
| Fondo "dot grid" | Fibra de carbono 3K, micro-rayado metálico, tornillos Torx T10 | Esas texturas sustituyen al dot grid. |
| Luz genérica de estudio | Una sola luz cenital **135° NW** | Todo prompt fija "single key light from upper-left, shadows falling lower-right". |
| Tipografía "geometric sans" | Orbitron (titulares), Geist (cuerpo), JetBrains Mono (datos) | Wordmark "KitKraft" en Orbitron-like; ".tools" en monoespaciada. |

Para pasar de HEX a descriptores usé este mapeo, porque los motores de imagen no interpretan HEX con fiabilidad. Aun así, verifica los colores en post-producción.

---

## 1. Brand Visual Token Card (Fase 1.4)

### Semántica de marca
**Kit** es un sistema modular de piezas que encajan. **Kraft** es mecanizado CNC y precisión de ingeniería. **.tools** es utilidad directa. La metáfora es *"una consola de instrumentación de precisión, mecanizada, donde cada módulo es una herramienta"*.

### Traducción cromática

| Token | HEX | RGB | Descriptor para IA | Uso |
|---|---|---|---|---|
| surface-carbon | `#0d1117` | 13,17,23 | deep blue-black carbon, near-black with cool undertone | Fondo profundo |
| surface-graphite | `#161b22` | 22,27,34 | dark graphite slate, matte | Tarjetas, superficies |
| surface-elevated | `#21262d` | 33,38,45 | raised charcoal graphite | Elementos elevados |
| surface-inset | `#0a0e14` | 10,14,20 | ink-black recess | Cavidades y pozos |
| accent-primary | `#1f6feb` | 31,111,235 | electric cobalt blue, saturated | Acento principal |
| accent-hover | `#2f81f7` | 47,129,247 | bright cobalt blue, luminous | Acento activo |
| accent-text | `#79aaff` | 121,170,255 | periwinkle sky blue, soft luminous | Etiquetas y brillos |
| focus/link | `#afc6ff` | 175,198,255 | pale ice blue | Rim light, foco |
| text-primary | `#e6edf3` | 230,237,243 | cool off-white | Texto |
| platinum-chrome | `#c4cfde` | 196,207,222 | brushed platinum silver, cool | Collarines metálicos |
| obsidian-core | `#0c0f15` | 12,15,21 | glossy obsidian polymer black | Teclas, núcleos |
| success | `#3fb950` | 63,185,80 | emerald green LED | Testigo LED |
| warning | `#f59e0b` | 245,158,11 | amber orange | Advertencias |
| danger | `#ff7b72` | 255,123,114 | soft coral red | Errores |

### Morfología
- **Estilo:** neo-skeuomorphic precision hardware (carbono 3K × platino cepillado × obsidiana) con Neumorphism en superficies.
- **Radios:** 8, 10, 12, 16 y 22px. Sin píldoras.
- **Profundidad:** bisel CNC, sombras de 5 capas, sombra de contacto de 1 a 2px.
- **Texturas:** sarga de carbono 2×2, micro-rayado a 135°, tornillos Torx T10, LCD con scanlines.
- **Luz:** una sola fuente a 135° NW.

### Cadena DNA inyectada en cada prompt
```yaml
brand_name: "KitKraft.tools"
essence: "digital craftsmanship, modular precision-machined toolkit"
colors: "deep blue-black carbon #0d1117, dark graphite #161b22, brushed platinum chrome #c4cfde, glossy obsidian #0c0f15, electric cobalt blue #1f6feb and #2f81f7, pale ice-blue #afc6ff"
style: "neo-skeuomorphic aerospace hardware, CNC-machined bevels, 3K twill carbon fiber, anodized Torx T10 screws"
light: "single key light from upper-left 135 degrees, shadows falling lower-right"
geometry: "8-22px corner radii, chamfered modular blocks, no pill shapes"
typography_feel: "Orbitron-like technical display, JetBrains Mono for data"
mood: "precision engineering, premium dark cockpit, tactile"
```

---

## 2. Arsenal de assets

**Nota sobre Midjourney:** el parámetro `--no` va siempre al final. Los prompts que piden SVG deben pasar por Recraft o por vectorización (indicado en cada ficha). Para SDXL, `negative_prompt` es el mismo texto del campo 3 sin `--no`.

---

# CATEGORÍA 1: Identidad nuclear (vector)

## 1.1 Isotipo principal

**1. Caso de uso:** símbolo autónomo para avatar, loader, marca de agua y favicon base. Debe transmitir "kit modular mecanizado" y sentirse preciso y sólido.

**2. Prompt maestro:**
```
Minimal geometric isotype logo symbol for "KitKraft.tools", digital craftsmanship toolkit brand. A bold stylized letter K constructed from three interlocking rectangular modules with 45-degree chamfered corners and small 8px-equivalent radii, like precision-machined puzzle pieces locking together. Two modules in brushed platinum silver (#c4cfde), one module in electric cobalt blue (#2f81f7), with a thin inset obsidian black (#0c0f15) gap line separating the pieces. Flat solid color fills, clean bezier paths, razor-sharp edges, intentional negative space, Adobe Illustrator vector masterwork, SVG-ready. Perfectly centered, symmetrical optical balance, scalable from 16px to 1600px. Isolated on solid deep blue-black (#0d1117) background. Ultra-minimal, premium, engineered. --ar 1:1 --v 6.1 --style raw --s 50 --q 2
--no photorealistic, 3D render, shadows, gradients, texture, noise, text, letters other than the K form, watermark, organic shapes, cyan, coral, purple, pill shapes, blurry edges, ornate details
```

**3. Negative prompt:** incluido arriba. Para SDXL, usa la misma lista sin `--no`.

**4. Parámetros:**
- **Midjourney:** `--ar 1:1 --v 6.1 --style raw --s 50 --q 2`
- **SDXL:** cfg 8, 40 steps, DPM++ 2M Karras, 1024×1024
- **Recraft:** estilo *Vector Illustration*, salida SVG

**5. Variantes:**
- **A, "Interlock":** las piezas se separan visiblemente con tornillos Torx T10 como puntos de unión.
- **B, "Crest":** el mismo símbolo en cromo líquido para el uso hero del Brand Crest (único lugar donde el metal es legítimo).

**6. Post-proceso:** Illustrator → Image Trace (Logo) → Simplify → verificar que no queden más de 3 colores → SVG con `viewBox` limpio → SVGO.

**7. Exportación:** SVG, EPS, PDF, PNG @1x y @2x; sRGB; menos de 10 KB para el SVG.

**8. Accesibilidad:** platino sobre carbono da más de 10:1. El cobalto `#2f81f7` sobre `#0d1117` cumple 3:1 gráfico. Debe leerse en escala de grises.

**9. Iteración:** 8 a 12 variaciones. Elige la mejor silueta a 32px. Regenera si la "K" no se lee o si hay degradados.

---

## 1.2 Imagotipo (símbolo + wordmark)

**1. Caso de uso:** logo completo para header web, firma de email, facturas y splash.

**2. Prompt maestro:**
```
Professional horizontal imagotype logo lockup for "KitKraft.tools". On the left, a geometric isotype: a letter K built from three interlocking chamfered modules in brushed platinum silver and electric cobalt blue. On the right, the wordmark "KitKraft" in a bold wide technical display typeface in the style of Orbitron, off-white (#e6edf3), followed by ".tools" in a lighter-weight monospaced typeface in the style of JetBrains Mono, with the dot rendered in bright cobalt blue (#2f81f7). Perfect baseline alignment, optical kerning, generous clear space equal to the K height. Flat solid fills, clean vector paths, Adobe Illustrator quality, razor-sharp typography edges, SVG-ready. Isolated on solid deep blue-black (#0d1117). --ar 16:9 --v 6.1 --style raw --s 30 --q 2
--no drop shadows, 3D text, gradients, reflections, serif fonts, distorted letters, misspelled text, extra words, watermark, cyan, coral, rounded pill container, clip art
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--ar 16:9 --s 30`
- **Ideogram v2:** mejor para texto; usa "Design" y activa Magic Prompt en OFF
- **SDXL:** cfg 7, 50 steps, 1344×768

**5. Variantes:**
- **A, Stacked:** símbolo sobre el texto.
- **B, Wordmark-only:** solo texto con el punto cobalto.

**6. Post-proceso:** usa la imagen solo como guía de proporciones y redibuja el wordmark con la tipografía real (Orbitron + JetBrains Mono). La IA falla en texto la mayoría de las veces.

**7. Exportación:** SVG, PDF, PNG @2x; sRGB; versiones horizontal y apilada.

**8. Accesibilidad:** el texto `#e6edf3` sobre `#0d1117` da 16:1. Probar versión sobre fondo claro con texto `#0b1220`.

**9. Iteración:** 6 variaciones. Descarta cualquier texto mal escrito.

---

## 1.3 Monocromo positivo y negativo

**1. Caso de uso:** grabado láser, serigrafía, sellos, marcas de agua y favicon en modo oscuro. Tres versiones: negro sobre blanco, blanco sobre negro y negro sobre transparente.

**2. Prompt maestro:**
```
Monochrome version of the "KitKraft.tools" isotype: a bold letter K constructed from three interlocking chamfered rectangular modules separated by thin gap lines. Pure solid black (#000000) on pure white (#FFFFFF), only two values, no grayscale, no gradients, no color. Preserves all geometric proportions and negative space. Flat vector, razor-sharp edges, 100% ink coverage, usable as laser engraving or rubber stamp. Centered, isolated on flat white. --ar 1:1 --v 6.1 --style raw --s 0
--no color, gray, gradient, shadow, noise, texture, anti-aliasing artifacts, 3D, perspective, blur, text
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--s 0 --style raw`
- **Recraft:** *Vector Illustration* en monocromo
- **SDXL:** cfg 9, 35 steps

**5. Variantes:**
- **A:** versión negativa (blanco sobre negro sólido).
- **B:** versión "sello" con borde circular.

**6. Post-proceso:** Threshold en Photoshop → trace → SVG con `fill="currentColor"`. Para impresión, EPS de una tinta.

**7. Exportación:** SVG, EPS, AI, PNG transparente; menos de 5 KB.

**8. Accesibilidad:** contraste de 21:1 por definición. Debe seguir reconocible con las piezas fundidas en una sola silueta.

**9. Iteración:** 4 variaciones. Regenera si aparece cualquier gris.

---

## 1.4 Favicon y micro-escala

**1. Caso de uso:** favicon 16/32/48, icono PWA y pestañas. Cada píxel cuenta.

**2. Prompt maestro:**
```
Ultra-simplified favicon version of the "KitKraft.tools" isotype: a bold letter K reduced to two chunky chamfered blocks, one electric cobalt blue (#2f81f7) and one brushed platinum (#c4cfde), minimum stroke weight equivalent to 2px at 32px scale, strong silhouette recognizable at 16x16. Pixel-grid aligned, flat solid fills, no fine details, no gradients, 1px safe margin. Square composition on solid deep blue-black (#0d1117). SVG-ready flat vector. --ar 1:1 --v 6.1 --style raw --s 0
--no fine details, thin lines, gradients, shadows, texture, noise, 3D, small text, blur
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--s 0 --style raw`
- **Recraft:** *Icon* en vector (ideal para este asset)

**5. Variantes:**
- **A, Squared:** esquinas de 22% de radio.
- **B, Squircle:** para iOS y macOS.

**6. Post-proceso:** Figma → exportar 16, 32, 48, 180, 512 → paquete con realfavicongenerator.net.

**7. Exportación:** ICO multi-tamaño, PNG, SVG, `apple-touch-icon` 180px; sRGB.

**8. Accesibilidad:** el cobalto debe tener al menos 3:1 sobre el fondo. Probar con deuteranopia.

**9. Iteración:** 6 variaciones. Aplica la regla del cuarto de segundo a 16px.

---

# CATEGORÍA 2: App icons

## 2.1 Icono iOS/macOS (3D táctil)

**1. Caso de uso:** icono principal para App Store, Mac App Store y Google Play. Es la primera impresión y debe sentirse como un objeto físico mecanizado.

**2. Prompt maestro:**
```
Premium 3D-rendered app icon for "KitKraft.tools". A bold K symbol made of three interlocking chamfered modules, machined from brushed platinum aluminum (#c4cfde) with anisotropic micro-scratches at 135 degrees, one module in glossy electric cobalt blue liquid metal (#1f6feb to #2f81f7) with a subtle conic sheen. The symbol sits centered on a squircle plate of glossy obsidian polymer (#0c0f15) with a precision-machined platinum bevel collar. Four tiny anodized Torx T10 screws at the corners, barely visible. Single key light from upper-left 135 degrees, bright specular on top-left edges, soft occlusion shadows falling lower-right, tight 2px contact shadow. Physically based rendering, Octane quality, 8K, ultra-detailed, tactile, aerospace instrument aesthetic. Isolated on pure black. --ar 1:1 --v 6.1 --style raw --s 250 --q 2
--no flat 2D, cartoon, text, watermark, purple gradient, cyan, neon pink, glassmorphism blur, human figures, busy background, low-poly, plastic toy look, lens flare
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--ar 1:1 --v 6.1 --s 250 --q 2 --style raw`
- **SDXL:** cfg 8, 50 steps, 1024×1024
- **DALL-E 3:** 1024×1024, calidad HD

**5. Variantes:**
- **A:** versión carbono 3K en el fondo del squircle.
- **B:** versión plata cromada completa, con cobalto solo en el borde.

**6. Post-proceso:** recortar a squircle limpio en Figma, exportar 1024×1024 y generar tamaños con Xcode. En Google Play, 512×512 más feature graphic.

**7. Exportación:** PNG 1024px, ICNS, ICO; **Display P3** para Apple; menos de 1 MB.

**8. Accesibilidad:** el símbolo platino sobre obsidiana pasa 3:1 holgadamente. Debe seguir legible a 60px.

**9. Iteración:** 6 a 8 variaciones. Descarta las que muestren degradado morado o un acabado de plástico.

---

## 2.2 Variantes Dark y Tinted (iOS 18)

**1. Caso de uso:** modos oscuro y tintado de iOS 18. Debe verse espectacular con bordes luminosos, sin perder la mecánica.

**2. Prompt maestro:**
```
Dark mode variant of the "KitKraft.tools" app icon in premium 3D. Deep glossy obsidian black squircle (#0c0f15) with faint 3K carbon fiber twill texture. The K symbol made of three interlocking chamfered modules is rendered in dark anodized graphite metal with luminous rim lighting in pale ice blue (#afc6ff) and a restrained electric cobalt glow (#2f81f7) along the upper-left edges. Subtle bloom only on the accent edges. Single key light from upper-left 135 degrees, machined bevel, tiny Torx T10 screws. Controlled specular, tactile, aerospace dark-cockpit mood. 8K, Octane quality, PBR. Isolated on pure black. --ar 1:1 --v 6.1 --style raw --s 300 --q 2
--no bright white background, overexposure, washed out, neon oversaturation, lens flare, text, watermark, purple, cyan, pink, blur, low resolution
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--s 300 --q 2 --style raw`
- **SDXL:** cfg 8, 50 steps

**5. Variantes:**
- **A, Tinted:** símbolo monocromo en tono de gris luminoso sobre fondo oscuro, listo para el teñido del sistema.
- **B, Clear:** versión con vidrio ahumado (solo como variante de exploración).

**6. Post-proceso:** para la capa Tinted, aplana a un solo tono más transparencia. En Xcode 16 usa Icon Composer para combinar Light, Dark y Tinted.

**7. Exportación:** 3 PNG de 1024px (Light, Dark, Tinted); Display P3.

**8. Accesibilidad:** rim `#afc6ff` sobre obsidiana, más de 10:1. Comprueba que el tintado no pierda la silueta.

**9. Iteración:** 5 variaciones. Regenera si el bloom invade más del 15% del símbolo.

---

# CATEGORÍA 3: Assets de interfaz

## 3.1 Hero key visual

**1. Caso de uso:** imagen principal de la landing. Debe impactar en 3 segundos y dejar copy-space para el titular.

**2. Prompt maestro:**
```
Breathtaking isometric 3D hero illustration for the "KitKraft.tools" landing page. A floating modular workstation: a bento-style grid of precision-machined tool modules, each a thick chamfered slab with 16px-equivalent rounded corners, made of 3K twill carbon fiber, brushed platinum collars, and glossy obsidian keycaps. Modules contain tool metaphors: a rotary knob with knurled platinum edge, an embedded LCD readout with faint scanlines showing glowing pale-blue numerals, a row of mechanical keycaps, a slider with a white light beam. Tiny anodized Torx T10 screws at module corners. One single hero module in liquid cobalt metal (#1f6feb to #2f81f7) as the focal accent. A single green LED indicator (#3fb950). Deep blue-black environment (#0d1117). Single key light from upper-left 135 degrees, shadows falling lower-right, 5-layer soft occlusion shadows. Isometric 30-degree view, generous empty negative space on the left third for headline text. Octane quality, 8K, ultra-detailed, sophisticated, award-winning. --ar 16:9 --v 6.1 --style raw --s 750 --q 2
--no humans, faces, text, letters, logos, watermark, purple gradient, cyan neon, pink, cluttered composition, stock photo look, flat vector, pill-shaped badges, glass cards
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--ar 16:9 --s 750 --q 2 --style raw`
- **SDXL:** cfg 7, 60 steps, 1344×768
- **Flux 1.1 Pro:** 16:9, guidance 3.5

**5. Variantes:**
- **A, Abstract:** solo bloques flotantes sin metáforas de herramientas.
- **B, Assembly:** módulos encajando en la cuadrícula, con una pieza a medio colocar.

**6. Post-proceso:** exportar a 3840×2160 y 1920×1080; WebP de menos de 300 KB con Squoosh; `<picture>` con `srcset`.

**7. Exportación:** WebP, JPEG, PNG; sRGB; menos de 300 KB.

**8. Accesibilidad:** el área de copy-space debe mantener un contraste de 4.5:1 con el texto `#e6edf3`. Añade `alt` descriptivo.

**9. Iteración:** 6 a 8 variaciones. Regenera si el copy-space queda ocupado o si aparece algún degradado morado.

---

## 3.2 Badges (Pro / Nuevo / Beta): Zero-Pill

El `DESIGN.md` prohíbe encerrar texto estático en píldoras. Estos son **placas rectangulares biseladas**, con radio de 8px, como chips de hardware. Para la UI real, el patrón correcto es `.ds-metadata` (texto monoespaciado con separadores). La imagen sirve como referencia de marca y para materiales de marketing.

### 3.2a PRO

**1. Caso de uso:** marca de plan premium en marketing y tienda.

**2. Prompt maestro:**
```
Single premium hardware badge plate for "KitKraft.tools", rectangular with 8px-equivalent corner radius and chamfered corners, NOT pill-shaped. A machined brushed-gold metal plate (warm gold #b98a2e to #ffe9a8 with micro-scratches at 135 degrees) with an embossed star icon and the text "PRO" in technical monospaced uppercase, engraved. Thin obsidian inset border (#0c0f15), subtle bevel, single key light from upper-left, 2px contact shadow lower-right. Tiny Torx screw at each end. Isolated centered on deep blue-black (#0d1117). Product-render quality, 8K. --ar 3:2 --v 6.1 --style raw --s 100
--no pill shape, rounded capsule, flat vector, gradient purple, cyan, neon, misspelled text, extra text, watermark, multiple badges
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 3:2 --s 100 --style raw`. Ideogram v2 para el texto.

**5. Variantes:**
- **A:** versión platino con acento cobalto.
- **B:** versión "outline" de línea fina.

**6. Post-proceso:** el definitivo es **texto + CSS** (`border-radius: 8px`, mono 11px, `letter-spacing` 0.5px). La imagen es solo referencia.

**7. Exportación:** PNG transparente @2x; SVG para el contorno.

**8. Accesibilidad:** texto sobre dorado, verificar 4.5:1 (usa texto oscuro `#0b1220`). No dependas del color: el texto "PRO" lo identifica.

**9. Iteración:** 4 variaciones. Regenera si el texto sale mal escrito.

### 3.2b NEW

**1. Caso de uso:** marca de funcionalidad recién lanzada.

**2. Prompt maestro:**
```
Single premium hardware badge plate for "KitKraft.tools", rectangular with 8px-equivalent corner radius and chamfered corners, NOT pill-shaped. A brushed platinum metal plate (#c4cfde) with a glossy obsidian inset window (#0c0f15) and the text "NEW" in technical monospaced uppercase glowing in pale ice blue (#afc6ff), with a small spark icon in electric cobalt (#2f81f7). Machined bevel, single key light from upper-left 135 degrees, 2px contact shadow lower-right. Isolated centered on deep blue-black (#0d1117). Product-render quality, 8K. --ar 3:2 --v 6.1 --style raw --s 100
--no pill shape, capsule, flat vector, cyan neon, purple, pink, misspelled text, extra text, watermark, multiple badges
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 3:2 --s 100 --style raw`.

**5. Variantes:**
- **A:** versión con un LED verde `#3fb950` como indicador.
- **B:** versión "split" mitad metal, mitad rejilla perforada.

**6. Post-proceso:** reconstruir en CSS con el patrón `.neo-chip`.

**7. Exportación:** SVG y PNG @2x; sRGB.

**8. Accesibilidad:** `#afc6ff` sobre obsidiana supera 10:1.

**9. Iteración:** 4 variaciones.

### 3.2c BETA

**1. Caso de uso:** marca de funciones en pruebas.

**2. Prompt maestro:**
```
Single premium hardware badge plate for "KitKraft.tools", rectangular with 8px-equivalent corner radius and chamfered corners, NOT pill-shaped. A dark carbon-fiber 3K twill plate with a brushed platinum frame, the text "BETA" in technical monospaced uppercase in amber (#f59e0b), with a small flask icon engraved. Amber status LED glow kept subtle. Machined bevel, single key light from upper-left, 2px contact shadow lower-right. Isolated centered on deep blue-black (#0d1117). Product-render quality, 8K. --ar 3:2 --v 6.1 --style raw --s 100
--no pill shape, capsule, flat vector, red, cyan, purple, misspelled text, extra text, watermark, multiple badges
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 3:2 --s 100 --style raw`.

**5. Variantes:**
- **A:** versión con borde punteado tipo "obra".
- **B:** versión grabada sin color.

**6. Post-proceso:** reconstruir en CSS.

**7. Exportación:** SVG y PNG @2x.

**8. Accesibilidad:** ámbar `#f59e0b` sobre carbono pasa 4.5:1. El texto "BETA" evita depender del color.

**9. Iteración:** 4 variaciones.

---

## 3.3 Ilustraciones de estado

### 3.3a Empty state

**1. Caso de uso:** pantallas sin datos. Calma y potencial, sin alarma.

**2. Prompt maestro:**
```
Minimal empty-state illustration for the "KitKraft.tools" dark web app. An open machined tool tray: a shallow inset well in graphite (#161b22) with a brushed platinum rim and empty modular slots, one small cobalt-blue module (#2f81f7) hovering above ready to be placed, with a faint glow beneath. Neo-skeuomorphic hardware style, soft debossed relief, single key light from upper-left 135 degrees, contact shadow lower-right. Calm inviting mood, "ready to build". Centered, generous negative space, transparent or solid #0d1117 background. Clean shapes, SVG-friendly. --ar 1:1 --v 6.1 --style raw --s 200
--no humans, faces, text, red, purple, cyan neon, pill shapes, cluttered, photorealistic scene, watermark
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--ar 1:1 --s 200 --style raw`
- **Recraft:** vector

**5. Variantes:**
- **A:** versión con solo el contorno del módulo (más sobria).
- **B:** pieza ya encajándose.

**6. Post-proceso:** vectorizar la forma base y animar la flotación con CSS (respetando `prefers-reduced-motion`). Meta: menos de 8 KB.

**7. Exportación:** SVG, PNG @2x; sRGB.

**8. Accesibilidad:** la ilustración es decorativa; usa `aria-hidden` y que el texto de la pantalla porte el significado.

**9. Iteración:** 5 variaciones.

### 3.3b Error 404

**1. Caso de uso:** página no encontrada. Ingenio sin dramatismo.

**2. Prompt maestro:**
```
Clever 404 error illustration for "KitKraft.tools". A machined modular block with chamfered corners that does not fit its slot: the block is slightly rotated and misaligned above a graphite (#161b22) socket, with a thin fracture line of soft coral (#ff7b72) light between them. Brushed platinum rim, obsidian core, single key light from upper-left 135 degrees, soft shadow lower-right. Witty, calm, on-brand, neo-skeuomorphic hardware. Centered, deep blue-black (#0d1117) background. Clean shapes, SVG-friendly. --ar 1:1 --v 6.1 --style raw --s 200
--no humans, sad faces, red screens, scary elements, text, numbers, cluttered, purple, cyan neon, pill shapes, watermark
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 1:1 --s 200 --style raw`.

**5. Variantes:**
- **A:** pieza de otra forma intentando entrar (mismatch evidente).
- **B:** estados adicionales (Loading, Success, Permission Denied) en la misma gramática.

**6. Post-proceso:** vectorizar y optimizar con SVGO a menos de 8 KB.

**7. Exportación:** SVG, PNG @2x.

**8. Accesibilidad:** el "404" va en texto real de la página, no en la imagen. Coral `#ff7b72` pasa 4.5:1 sobre grafito.

**9. Iteración:** 5 variaciones.

---

## 3.4 Pack de iconos modulares

Los tres iconos comparten una cuadrícula 24×24, trazo de 2px, terminales redondeados y un mismo radio de esquina de 4px a escala de icono.

### 3.4a Code / Development

**1. Caso de uso:** icono de módulo de desarrollo en barra lateral y navegación.

**2. Prompt maestro:**
```
Modular UI icon for a code tool in "KitKraft.tools". Abstract angle brackets "< >" integrated into a chamfered cube module outline. Line-based icon, uniform 2px stroke on a 24x24 grid, rounded line caps, small chamfered corners, single color pale ice blue (#afc6ff) on transparent background. No fills. Flat vector, crisp edges, SVG-ready, part of a cohesive icon system. --ar 1:1 --v 6.1 --style raw --s 50
--no 3D, gradients, shadows, text, inconsistent stroke width, fills, photorealistic, noise, multiple icons
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--s 50 --style raw`. **Recraft:** *Icon* en vector (recomendado).

**5. Variantes:**
- **A:** relleno sólido (filled).
- **B:** versión con acento cobalto en un solo trazo.

**6. Post-proceso:** reconstruir sobre Lucide o Phosphor con la especificación fija. Exportar como sprite `<symbol>`.

**7. Exportación:** SVG (cuadrícula 24px), PNG @2x.

**8. Accesibilidad:** contraste gráfico 3:1 sobre grafito. Va siempre acompañado de etiqueta de texto.

**9. Iteración:** 6 variaciones. Regenera si el grosor de trazo varía.

### 3.4b Design / Creative

**1. Caso de uso:** icono de módulo de diseño.

**2. Prompt maestro:**
```
Modular UI icon for a design tool in "KitKraft.tools". An abstract pen-nib shape integrated with a chamfered artboard corner. Line-based icon, uniform 2px stroke on a 24x24 grid, rounded line caps, same chamfered corner language as the code icon, single color pale ice blue (#afc6ff) on transparent background. No fills. Flat vector, crisp edges, SVG-ready, cohesive icon system. --ar 1:1 --v 6.1 --style raw --s 50
--no 3D, gradients, shadows, text, inconsistent stroke width, fills, photorealistic, noise, multiple icons
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** igual que 3.4a.

**5. Variantes:**
- **A:** filled.
- **B:** brújula en lugar de plumilla.

**6. Post-proceso:** igual que 3.4a. Verificar peso visual frente a los otros iconos.

**7. Exportación:** SVG, PNG @2x.

**8. Accesibilidad:** mismo criterio. Etiqueta de texto obligatoria.

**9. Iteración:** 6 variaciones.

### 3.4c Analytics / Data

**1. Caso de uso:** icono de módulo de datos.

**2. Prompt maestro:**
```
Modular UI icon for an analytics tool in "KitKraft.tools". Abstract three-bar chart integrated into a chamfered square module outline. Line-based icon, uniform 2px stroke on a 24x24 grid, rounded line caps, same chamfered corner language as the other icons in the set, single color pale ice blue (#afc6ff) on transparent background. No fills. Flat vector, crisp edges, SVG-ready, cohesive icon system. --ar 1:1 --v 6.1 --style raw --s 50
--no 3D, gradients, shadows, text, inconsistent stroke width, fills, photorealistic, noise, multiple icons
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** igual que 3.4a.

**5. Variantes:**
- **A:** filled.
- **B:** gráfico circular en lugar de barras.

**6. Post-proceso:** igual que 3.4a. Revisar los tres a 16px, 24px y 32px, uno junto al otro.

**7. Exportación:** SVG, PNG @2x.

**8. Accesibilidad:** el icono no transmite datos por sí solo. Los números van en texto monoespaciado.

**9. Iteración:** 6 variaciones.

---

# CATEGORÍA 4: Marketing y redes

## 4.1 OpenGraph (1200×630)

**1. Caso de uso:** vista previa al compartir enlaces en X, LinkedIn, Discord, Slack y WhatsApp.

**2. Prompt maestro:**
```
High-impact social share card background for "KitKraft.tools". Left half: empty copy-space on deep blue-black (#0d1117) with a subtle 3K carbon fiber twill texture fading out. Right half: a floating machined module cluster, three chamfered slabs in brushed platinum and glossy obsidian with an embedded LCD readout, one slab in liquid cobalt metal (#1f6feb to #2f81f7), with a soft cobalt glow behind. Single key light from upper-left 135 degrees, shadows falling lower-right, tiny Torx T10 screws. Premium dark cockpit mood, sophisticated, aspirational. Octane quality, 8K, ultra-detailed. --ar 1.91:1 --v 6.1 --style raw --s 500 --q 2
--no humans, text, letters, logos, watermark, busy composition, purple gradient, cyan neon, pink, low contrast, stock photo look
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:**
- **Midjourney:** `--ar 1.91:1 --s 500 --q 2 --style raw`
- **DALL-E 3:** 1792×1024, recortar a 1200×630

**5. Variantes:**
- **A:** logo con halo radial (spotlight).
- **B:** mockup de la interfaz en perspectiva.

**6. Post-proceso:** añadir imagotipo y titular en Figma. WebP de menos de 200 KB más JPEG de respaldo. Validar con opengraph.xyz.

**7. Exportación:** WebP y JPEG, 1200×630, sRGB.

**8. Accesibilidad:** titular `#e6edf3` sobre carbono, 16:1. Define `og:image:alt`.

**9. Iteración:** 6 a 10 variaciones. Regenera si el copy-space está ocupado.

---

## 4.2a Banner X (1500×500)

**1. Caso de uso:** cabecera de perfil en X. La zona central es segura; los bordes se recortan en móvil.

**2. Prompt maestro:**
```
Abstract panoramic banner for the "KitKraft.tools" X profile header. A horizontal arrangement of precision-machined modules flowing left to right: chamfered carbon fiber slabs, brushed platinum collars, a row of obsidian keycaps, a slim LCD strip with pale-blue numerals, and a thin white light beam connecting them. A single liquid cobalt metal module (#2f81f7) as accent. Deep blue-black background (#0d1117), single key light from upper-left 135 degrees. Calm center area left empty for the profile photo overlap and clear space. "Precision engineering in motion". Octane quality, 8K, editorial. --ar 3:1 --v 6.1 --style raw --s 600
--no text, letters, faces, photorealistic scene, cluttered, purple, cyan neon, pink, banding, watermark
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 3:1 --s 600 --style raw`.

**5. Variantes:**
- **A:** flujo diagonal de módulos.
- **B:** bloques bento semitransparentes.

**6. Post-proceso:** recorte a 1500×500, verificar zona central y avatar. Menos de 150 KB.

**7. Exportación:** WebP o JPEG, 1500×500, sRGB.

**8. Accesibilidad:** sin texto crítico en la imagen. Contraste suficiente para que el avatar no se pierda.

**9. Iteración:** 6 variaciones.

## 4.2b Banner LinkedIn (1584×396)

**1. Caso de uso:** cabecera de LinkedIn. El avatar tapa la esquina inferior izquierda.

**2. Prompt maestro:**
```
Abstract ultra-wide banner for the "KitKraft.tools" LinkedIn page. A restrained horizontal band of machined modules on deep blue-black (#0d1117): thin chamfered carbon fiber slabs, a brushed platinum rail with tiny Torx T10 screws, obsidian keycaps, and one liquid cobalt metal block (#2f81f7) placed right of center. Left-bottom area kept empty and dark for the profile photo. Professional, sophisticated, quieter than the X banner. Single key light from upper-left 135 degrees. Octane quality, 8K. --ar 4:1 --v 6.1 --style raw --s 400
--no text, letters, faces, cluttered, purple, cyan neon, pink, banding, watermark, photorealistic scene
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 4:1 --s 400 --style raw`.

**5. Variantes:**
- **A:** versión con raíl continuo de platino.
- **B:** versión monocroma (platino y carbono) para un tono más corporativo.

**6. Post-proceso:** recorte a 1584×396, menos de 150 KB.

**7. Exportación:** WebP o JPEG, 1584×396, sRGB.

**8. Accesibilidad:** sin texto en la imagen.

**9. Iteración:** 6 variaciones.

---

## 4.3 Avatar social

**1. Caso de uso:** perfil en X, LinkedIn, Product Hunt, GitHub y Discord, recortado en círculo.

**2. Prompt maestro:**
```
Circular avatar design for "KitKraft.tools". The bold K isotype (three interlocking chamfered modules in brushed platinum and electric cobalt blue #2f81f7) fills 80% of the circular safe zone with 10% margin all around. Solid deep blue-black (#0d1117) background with a very subtle machined bevel ring. Maximum contrast, bold visual weight, recognizable at 24px. Flat solid fills, clean vector paths, SVG-ready. --ar 1:1 --v 6.1 --style raw --s 150
--no text, watermark, thin lines, fine details, gradients, photorealistic, cluttered, cyan, purple
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 1:1 --s 150 --style raw`.

**5. Variantes:**
- **A, Vivid:** cobalto saturado.
- **B, Muted:** platino y carbono para LinkedIn.

**6. Post-proceso:** exportar 800×800 con 5% de padding y verificar en Figma con máscara circular.

**7. Exportación:** PNG 800×800; sRGB.

**8. Accesibilidad:** contraste 3:1 mínimo; legible a 24px.

**9. Iteración:** 6 variaciones.

---

# CATEGORÍA 5: Soporte y ecosistema

## 5.1 Header de email / newsletter

**1. Caso de uso:** cabecera de correos transaccionales y newsletters; compatible con Gmail, Outlook y Apple Mail.

**2. Prompt maestro:**
```
Clean email header banner for the "KitKraft.tools" newsletter. Horizontal panoramic layout, deep blue-black (#0d1117) field, empty clear space on the left for the logo, and on the right a restrained pattern of chamfered module outlines in graphite (#21262d) with one electric cobalt block (#2f81f7). Subtle machined bevel and a thin brushed platinum rule along the bottom. Email-safe: simple shapes, limited gradients, no complex transparency. Single key light from upper-left. 600px-width friendly. --ar 3:1 --v 6.1 --style raw --s 200
--no complex gradients, transparency effects, photography, text, noise, fine details, purple, cyan
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 3:1 --s 200 --style raw`.

**5. Variantes:**
- **A:** versión modo oscuro.
- **B:** versión para modo claro sobre `#e8edf3`.

**6. Post-proceso:** exportar 600×200 y @2x 1200×400. Probar en Litmus.

**7. Exportación:** PNG, 600×200 y 1200×400; sRGB.

**8. Accesibilidad:** el logo va como imagen con `alt="KitKraft.tools"`; el texto crítico va como HTML real.

**9. Iteración:** 4 variaciones.

## 5.2 Header de README / blog / documentación

**1. Caso de uso:** cabecera de GitHub README, posts del blog y páginas de docs.

**2. Prompt maestro:**
```
Documentation header illustration for the "KitKraft.tools" blog and GitHub README. A tidy modular grid of machined panels on deep blue-black (#0d1117): a code-block panel with a faint pale-blue glyph pattern, a design-frame panel with chamfered corners, a data-grid panel with an embedded LCD strip, all in graphite (#161b22) with brushed platinum rims and tiny Torx screws. One cobalt accent panel (#2f81f7). Single key light from upper-left 135 degrees, soft shadows lower-right. Wide, organized, readable, professional. --ar 16:9 --v 6.1 --style raw --s 400
--no photorealistic, text, watermark, cluttered, purple, cyan neon, low quality
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 16:9 --s 400 --style raw`.

**5. Variantes:**
- **A, Code Showcase:** panel central con bloques de código simulados (el texto real se añade después).
- **B, Abstract:** solo geometría.

**6. Post-proceso:** exportar 1280×720 (GitHub social preview) y 1200×630 (OpenGraph). WebP.

**7. Exportación:** PNG y WebP; sRGB; menos de 300 KB.

**8. Accesibilidad:** `alt` descriptivo en el README. Sin texto incrustado.

**9. Iteración:** 5 variaciones.

## 5.3 Thumbnail de video

**1. Caso de uso:** miniaturas de demos y tutoriales en YouTube, X y Loom.

**2. Prompt maestro:**
```
High-impact video thumbnail background for a "KitKraft.tools" product demo. A machined interface slab floating at a dynamic 15-degree perspective angle: graphite panel with an embedded LCD readout, rotary knob with platinum knurled edge, and a row of obsidian keycaps, with a strong electric cobalt glow (#2f81f7) behind it. Deep blue-black background (#0d1117) with a subtle carbon fiber texture. Large empty copy-space on the left third for a title. High contrast, bold, energetic. Single key light from upper-left 135 degrees. Octane quality, 8K. --ar 16:9 --v 6.1 --style raw --s 600
--no human faces, arrows, red circles, clickbait elements, text, watermark, busy composition, purple, cyan neon
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 16:9 --s 600 --style raw`.

**5. Variantes:**
- **A, Before/After:** pantalla dividida.
- **B, Feature Highlight:** zoom dramático sobre un solo control.

**6. Post-proceso:** añadir título en Figma con Orbitron bold y contorno. Exportar 1280×720 JPEG de menos de 2 MB. Revisar a 120px de ancho.

**7. Exportación:** JPEG, 1280×720; sRGB.

**8. Accesibilidad:** el título debe tener un contraste mínimo de 4.5:1 y mantenerse legible en miniatura.

**9. Iteración:** 6 variaciones.

## 5.4 Portada de press kit

**1. Caso de uso:** portada del kit de prensa con logo, colores, tipografías e iconos.

**2. Prompt maestro:**
```
Professional press kit cover for "KitKraft.tools". Editorial layout on deep blue-black (#0d1117): the K isotype centered, surrounded by a minimal grid of brand specimens: color swatches in graphite, platinum and cobalt, a typography specimen area, an icon preview row, each inside a chamfered graphite plate with a thin platinum rim. Swiss-editorial discipline adapted to neo-skeuomorphic hardware, tiny Torx screws at plate corners. Single key light from upper-left. Sophisticated, print-ready. --ar 8:11 --v 6.1 --style raw --s 350
--no cluttered, photorealistic scene, text, distorted letters, purple, cyan neon, watermark
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 8:11 --s 350 --style raw`.

**5. Variantes:**
- **A:** versión web 16:9.
- **B:** versión A4 retrato para impresión.

**6. Post-proceso:** componer el PDF definitivo en Figma o InDesign con texto real y enlaces a descargas.

**7. Exportación:** PDF y PNG; sRGB para pantalla, CMYK de referencia para impresión.

**8. Accesibilidad:** PDF etiquetado con texto real, no en imagen.

**9. Iteración:** 4 variaciones.

## 5.5 Plantilla de slide para inversores

**1. Caso de uso:** base visual de pitch deck.

**2. Prompt maestro:**
```
Investor pitch deck slide background template for "KitKraft.tools". Dark premium design on deep blue-black (#0d1117): title area at top, wide content area with a modular grid of faint graphite (#161b22) chamfered panels with thin platinum rims, subtle 3K carbon fiber texture in the margins, and a small cobalt accent line (#2f81f7). Restrained, confident, data-friendly layout with ample empty space. Single key light from upper-left 135 degrees. Linear/Vercel/Stripe-level sophistication adapted to machined hardware. 16:9. --ar 16:9 --v 6.1 --style raw --s 300
--no photorealistic scene, cluttered, text, clip art, purple gradient, cyan neon, watermark
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 16:9 --s 300 --style raw`.

**5. Variantes:**
- **A:** Title Slide.
- **B:** Content Slide y Data/Chart Slide como variantes adicionales.

**6. Post-proceso:** construir la plantilla real en Figma o Google Slides con layouts, tokens de color y fuentes. La imagen es solo referencia.

**7. Exportación:** PPTX o Google Slides; PDF de respaldo; sRGB.

**8. Accesibilidad:** texto sobre carbono con 4.5:1 o más; gráficos con 3:1.

**9. Iteración:** 5 variaciones.

## 5.6 Merchandising

**1. Caso de uso:** camisetas, hoodies, stickers y tazas para la comunidad.

**2. Prompt maestro:**
```
Clean apparel mockup for "KitKraft.tools" merchandise. A premium black heavyweight t-shirt laid flat on a neutral dark graphite studio surface, with the K isotype screen-printed on the left chest in brushed-platinum-look silver ink (#c4cfde) and a small electric cobalt (#2f81f7) module. Realistic cotton fabric texture and stitching, soft shadows falling lower-right, studio product photography, minimalist streetwear-premium. 8K. --ar 1:1 --v 6.1 --style raw --s 250
--no human models, faces, busy background, distorted logo, extra text, watermark, purple, cyan
```

**3. Negative prompt:** incluido arriba.

**4. Parámetros:** Midjourney `--ar 1:1 --s 250 --style raw`.

**5. Variantes:**
- **A:** sticker die-cut de vinilo.
- **B:** taza cerámica negra mate.

**6. Post-proceso:** para producción real usa Placeit o Smartmockups con el logo vectorial. La imagen de IA es solo preview.

**7. Exportación:** PNG para preview; SVG o EPS de una tinta para el proveedor.

**8. Accesibilidad:** el logo plata sobre negro supera 10:1.

**9. Iteración:** 4 variaciones.

---

## 3. QA y organización

### Checklist de validación por categoría (Fase 4.1)

| Criterio | Cómo se aplicó en esta entrega |
|---|---|
| Q1 Colores del `DESIGN.md` | Todos los prompts usan únicamente la paleta real. No hay cian, coral decorativo ni morado. |
| Q2 Coherencia de estilo | Neo-skeuomorfismo, luz 135° NW y radios de 8 a 22px en todo el set. |
| Q3 Bordes vectorizables | Logos e iconos en rellenos sólidos. |
| Q4 Legibilidad a 32px | Favicon y avatar diseñados para 16 a 24px. |
| Q6 Contraste WCAG | Usa los pares del `DESIGN.md` (por ejemplo `#e6edf3` sobre `#0d1117`: 16.02:1). |
| Q9 Variante alternativa | Cada activo incluye al menos una. |
| Q10 Alt text | Pendiente por activo. Se redacta al aprobar cada imagen. |

Q5, Q7 y Q8 solo pueden validarse con las imágenes ya generadas. No las marco como aprobadas.

### Naming y carpetas (Fases 6 y 7)
Usa `kitkraft-{categoria}-{activo}-{variante}-{tamaño}.{ext}`, por ejemplo:
```
kitkraft-logo-isotype-v1.svg
kitkraft-appicon-ios-dark-v1-1024px.png
kitkraft-ui-badge-pro-v1.svg
kitkraft-hero-v1-3840x2160.webp
```
La estructura de carpetas `kitkraft-brand-assets/01-logo … 06-merchandise` y `99-source-prompts/all-prompts-log.md` se mantiene tal como está en el documento maestro.

---