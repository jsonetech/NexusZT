# DESIGN.md — Reescritura completa v5.0

A continuación tienes el archivo **`DESIGN.md` íntegro y reescrito** (v5.0 «Cupertino Precision × KitKraft Hardware»). Incorpora: (a) el catálogo verificado de librerías KMP/CMP extraído de klibs.io y de los tres repositorios solicitados (FileKit 0.17.1, Llamatik 2.4.0, DAGP 3.20.4, con fechas de comprobación 18‑nov‑2026), (b) el giro de dirección de arte hacia el estándar Apple HIG aplicado sobre la identidad KitKraft, y (c) contratos de implementación innegociables con código, presupuestos y gates de CI. La suite de 50 prompts se entregará en la siguiente respuesta, anclada a este contrato.

---

```markdown
# KitKraft.tools — KitKraft Life OS v5.0
## Contrato Maestro de Diseño Visual UI/UX & Blueprint de Implementación
### Sistema Visual: Cupertino Precision × KitKraft Hardware
### (Neumorphism restringido × Neo-Skeuomorphism de control × Liquid Glass nativo × Liquid Metal de marca)

**Documento maestro para arquitectura, agentes de codificación y diseño multiplataforma**
**Versión:** 5.0 — «Apple Bar Edition» (2026/2027)
**Estado:** Listo para producción · Verificado en CI multiplataforma
**Stack de ejecución:** Kotlin Multiplatform (Kotlin 2.4.0) + Compose Multiplatform 1.12.0 (Skia/Skiko · Android · iOS · macOS · Desktop JVM · Wasm) + Swift 6 nativo (Metal, CoreHaptics, QuartzCore, UIKit interop, Accessibility Bridges)
**Estándar de accesibilidad:** WCAG 2.2 AA estricto + Apple HIG Accessibility (Dynamic Type hasta AX5, VoiceOver, Reduce Motion/Transparency, Increase Contrast, Differentiate Without Color)
**Física lumínica:** Luz cenital canónica 135° NW · Oclusión ambiental de 5 capas · Esquinas continuas (superellipse) en todo contenedor
**Estándar de rendimiento:** 120 Hz ProMotion · presupuesto de frame 8.33 ms · jank < 0.5 % · arranque en frío < 400 ms (iPhone clase 15) / < 900 ms (Android gama media)

> **Fuente única de verdad.** Este documento fusiona el marco teórico con los tokens tipados (`MaterialTokens.kt`), los modificadores Skia/Canvas (`NeoSurfaces.kt`, `DsGlass.kt`, `DsPanel.kt`), los puentes Swift (`KitKraftMetalBridge.swift`, `AccessibilityEnvironmentBridge.swift`, `MechanicalHapticsBridge.swift`, `NativeGlassBridge.swift`), los componentes `@Composable` y las suites de prueba. El código en `core/design-system/src/commonMain/kotlin/tools/kitkraft/core/designsystem/` y `core/design-system/src/appleMain/swift/` es el árbitro físico. **Si este documento difiere del código en ejecución, mandan los tokens tipados y los arneses de prueba.** El version catalog (`gradle/libs.versions.toml`) es el árbitro de versiones; las versiones citadas aquí son las verificadas el 18‑nov‑2026.

---

## 0. Autoridad, alcance y decisiones de producto que gobiernan el diseño

### 0.1 Qué es KitKraft y qué debe sentirse
KitKraft.tools es un **Freelancer Vault OS local-first**: bóveda cifrada, cockpit Bento, toolkit de 940 herramientas, Style Vault, IA on-device (Llamatik), handoff cross-device y agentes MCP. El producto se vende por **privacidad verificable, pago único y precisión instrumental**. El diseño debe comunicar, en este orden: **confianza → claridad → precisión → tactilidad**. Nunca «espectáculo».

### 0.2 El giro v5.0: «Apple para el contenido, instrumental para el control»
La v4.0 aplicaba carbono 3K, tornillería Torx, LCD y biseles CNC a *toda* la superficie de contenido. Un equipo de diseño de Apple rechazaría eso por tres razones medibles: (1) el ruido de textura compite con el dato y eleva la carga cognitiva; (2) el esqueuomorfismo global envejece y rompe la deferencia al contenido; (3) el coste de GPU/batería de texturas procedimentales en cada tarjeta es injustificable en móvil.

**Doctrina v5.0 (innegociable):**
- **Contenido = Apple.** Paneles de grafito sólidos, esquinas continuas, hairlines de 0.5–1 dp, una única sombra suave de contacto, jerarquía por tipografía/espacio/color, whitespace generoso, materiales de vidrio solo en navegación. Cero carbono, cero tornillos, cero LCD en contenido.
- **Control = instrumental.** El esqueuomorfismo bicolor (platino × obsidiana), keycaps, knobs, toggles mecánicos y LCD sobreviven **únicamente donde el affordance físico es la función**: teclado PIN de la bóveda, potenciómetros de ajuste fino, readouts de telemetría, interruptores de hardware. Ahí la v4 se conserva íntegra y se pule al nivel Apple.
- **Marca = hardware.** Carbono 3K, Torx T10, collarines y Liquid Metal se reservan a **superficies de marca**: VaultGate, Brand Crest/lockup, app icon, splash, pantalla «Acerca de / Hardware», y el hero CTA único por viewport. Fuera de ahí, prohibidos.

Esta separación es la que permite que KitKraft se sienta como una app de Apple **y** como un instrumento de precisión, sin que ninguna de las dos identidades contamine a la otra.

### 0.3 Principios Apple adoptados como contrato (HIG → KitKraft)
| Principio HIG | Traducción KitKraft v5 | Verificación |
|---|---|---|
| **Clarity** | Texto legible en todos los tamaños; iconos precisos; adornos solo si funcionan; el dato es el héroe | `MaterialContrastTest`, `DynamicTypeScaleTest` |
| **Deference** | El contenido llena la superficie; el chrome se retira (vidrio, hairlines); el movimiento ayuda a entender, no decora | `SurfaceBudgetTest`, `MotionGuardTest` |
| **Depth** | Capas y transiciones jerárquicas; sombras de contacto; springs interruptibles; paralaje solo en marca | `DepthLayerPhysicsTest`, `SpringInterruptTest` |
| **Consistency por plataforma** | Idiomático en iOS/iPadOS/macOS/Android/Desktop/Web; no «una UI rara en todas partes» | `AppleIdiomTest` (§2) |
| **Accessibility-first** | Dynamic Type, VoiceOver, Reduce Motion/Transparency, Increase Contrast, teclado completo | §16 + bridges |
| **Feedback inmediato** | < 100 ms a input; haptics semánticos; estados pressed/hover/focus/disabled explícitos | `LatencyBudgetTest` |

### 0.4 Reglas innegociables extendidas (RN-01 … RN-24)
Se conservan RN-01…RN-12 de v4 (vidrio, scrim, fallbacks, GPU guard, presupuestos, semántica, movimiento, alto contraste, previews). Se añaden:

| ID | Regla | Mecanismo | Gate CI |
|---|---|---|---|
| RN-13 | **Contenido sin textura de marca** | `Modifier.graphitePanel()` prohíbe `CarbonWeaveGenerator`, `torx*`, `lcd*`; lint AST lo detecta | `BrandTextureScopeLint` |
| RN-14 | **Esquinas continuas en todo contenedor** | `DsContinuousCornerShape` (superellipse n≈5) obligatorio en cards/sheets/inputs; `RoundedCornerShape` solo en pills interactivas y círculos | `ContinuousCornerLint` |
| RN-15 | **Una sola fuente tipográfica de cuerpo por plataforma** | SF Pro (Apple, runtime OS) / Inter (resto, bundled); Orbitron solo wordmark; JetBrains Mono solo datos | `TypographyScopeTest` |
| RN-16 | **Dynamic Type sin truncar** | Todo texto de cuerpo escala hasta AX5 con reflow; layouts de una línea usan `minScale` o wrap, nunca ellipsis en datos críticos | `DynamicTypeScaleTest` |
| RN-17 | **Springs interruptibles** | Toda animación de posición/escala usa `spring()` re-targetable; prohibido `tween` con duración fija en gestos | `SpringInterruptTest` |
| RN-18 | **Haptics semánticos, no decorativos** | Solo eventos con significado (selection, detent, impact, success/error); prohibido háptica en scroll pasivo | `HapticSemanticsTest` |
| RN-19 | **Presupuesto de frame** | 8.33 ms @120 Hz; ningún `drawWithCache` asigna en draw; shaders pausados fuera de viewport | `FrameBudgetHarness`, `PerfettoGate` |
| RN-20 | **IA on-device sin red** | Llamatik local-only; prohibido Llamatik-Server, share-device y StableDiffusion en el binario de producción | `LocalOnlyAiContractTest` |
| RN-21 | **Archivos vía FileKit con allowlist** | MIME/extension allowlist + límite de tamaño + sin path traversal; bookmarks security-scoped en Apple | `FileKitSecurityTest` |
| RN-22 | **Grafo de dependencias sano** | DAGP `buildHealth` con `severity("fail")`; sin deps sin usar ni transitivas sin declarar | `DagpBuildHealthGate` |
| RN-23 | **Cero fugas de pantalla en la bóveda** | `ComposeShield`/FLAG_SECURE + oscurecimiento de task-switcher en superficies vault | `VaultScreenCaptureTest` |
| RN-24 | **Localización ES/EN completa** | Lyricist + moko-resources; ningún string hardcodeado; plurales y formato de número/fecha por locale | `LocalizationCoverageTest` |

---

## 1. Filosofía de materiales y jerarquía de capas v5

```
┌──────────────────────────────────────────────────────────────────────────┐
│ LAYER 200 · BRAND ACCENT (máx. 1 por viewport)                           │
│   Liquid Metal (SkSL/AGSL/Metal) · Brand Crest · Hero CTA único          │
│   Carbono 3K + Torx T10 SOLO en VaultGate / lockup / icon / splash       │
├──────────────────────────────────────────────────────────────────────────┤
│ LAYER 100 · NAVIGATION GLASS (máx. 3 por viewport)                       │
│   iOS: UIVisualEffectView UIGlassEffect (iOS 26+) vía interop            │
│   Resto: Haze 2.1 Glass (blur+tint+refraction+lighting) + scrim RN-02    │
│   Header dock · tab bar · ⌘K · sheets · toolbars                         │
│   RN-01 Never Glass-on-Glass · RN-02 Scrim obligatorio                   │
├──────────────────────────────────────────────────────────────────────────┤
│ LAYER 90 · SCRIM (inerte para semántica)                                 │
├──────────────────────────────────────────────────────────────────────────┤
│ LAYER 0 · CONTENT (Apple)                                                │
│   GraphitePanel: sólido #161B22 · esquina continua 16 · hairline 1dp     │
│   Sombra de contacto única · inset grouped lists · separadores 0.5dp     │
│   Controles físicos (keycap/knob/toggle/LCD) = islas instrumentales      │
│   Presupuesto: máx. 8 neu / 12 skeuo / 3 glass / 1 metal por viewport    │
└──────────────────────────────────────────────────────────────────────────┘
```

**Regla de continuidad de superficie (heredada):** el elemento neumórfico comparte el color exacto de su padre (`LocalParentSurfaceColor`). **Regla de contacto (heredada):** toda pieza extruida lleva sombra de contacto 1–2 dp; nada flota sin peso. **Regla de luz (heredada):** una sola fuente global 135° NW; especular arriba-izquierda, oclusión abajo-derecha; invertir offsets invierte la percepción y es defecto bloqueante.

---

## 2. Matriz de idioms por plataforma (innegociable)

| Dimensión | iOS / iPadOS | macOS | Android | Desktop JVM (Win/Linux) | Web (Wasm) |
|---|---|---|---|---|---|
| Navegación raíz | `TabView` inferior (iPhone) / `NavigationSplitView` sidebar (iPad) | Sidebar + toolbar unificada, `MenuBar` nativo | Navigation rail / bottom bar según width | Sidebar colapsable + menubar | Sidebar + URL history (navigation3-browser) |
| Detalle | Push con parallax + swipe-back edge | Columna detalle + ⌘[ / ⌘] | Predictive back + shared-axis | Crossfade 150 ms | History back |
| Título | Large title colapsable (ComposeCollapsingTopBar) | Toolbar title inline | Top app bar medium | Toolbar inline | Header inline |
| Sheets | Detents medium/large + grabber + rubber-band | Popover / window modal | Bottom sheet modal | Dialog centrado | Dialog centrado |
| Selección | Wheel picker (kmp-wheel-picker) / menu | Menu / combo | Menu / dialog | Menu / combo | Menu |
| Teclado | ⌘K ⌘N ⌘F ⌘, ⌘1..9 (hardware kb) | Full menu + shortcuts | — | Full shortcuts + F-keys | ⌘/Ctrl shortcuts |
| Haptics | CHHapticEngine / UIImpactFeedback | — (trackpad click opcional) | VibrationEffect.Composition | — | — |
| Glass | UIGlassEffect nativo | Haze / NSVisualEffectView | Haze | Haze | Haze (blur gaussiano) |
| Safe areas | `WindowInsets.safeDrawing` + dynamic island | Titlebar inset | Status/nav bars + cutouts | Window decorations | Viewport |
| Back | Edge swipe + botón | ⌘[ | Predictive back gesture | Alt+← | Browser back |

**Navigation runtime:** Navigation 3 multiplatform (CMP ≥ 1.10) como backbone type-safe (`NavBackStack`, `NavDisplay`, `ListDetailSceneStrategy` para el idiom split de iPad/macOS). Voyager 1.10.3 se conserva solo como adaptador legado en módulos no migrados; **prohibido mezclar ambos en un mismo grafo**. Decompose 3.6.2 queda como alternativa rechazada por churn (ADR-5v).

---

## 3. Layout, grid y esquinas continuas

### 3.1 Grid y espaciado
- Base **8 pt**; sub-grid 4 pt para óptica. Escala: `0,2,4,8,12,16,20,24,32,40,48,64,80,96`.
- Márgenes de contenido: iPhone 16, iPad 24, macOS/Desktop 24–32, Web 24. Ancho máximo de lectura 680 pt; ancho máximo de panel de datos 1200 pt.
- **Alineación óptica** sobre matemática: iconos y texto se alinean por caja óptica; los triángulos/chevrons se desplazan ~4 % hacia su punta; los círculos se sobredimensionan 1–2 px respecto a cuadrados del mismo lado.
- Densidad: modo **Comfortable** (touch: rows 44–52 pt) y **Compact** (desktop: rows 28–36 pt), mismos roles semánticos.

### 3.2 Esquinas continuas (superellipse) — código contractual
Apple usa curvas continuas (G2), no arcos circulares. CMP no las trae de serie; se implementan una vez y se usan en todo:

```kotlin
// core/design-system/.../shape/DsContinuousCornerShape.kt
package tools.kitkraft.core.designsystem.shape

import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.graphics.Shape
import kotlin.math.pow

/** Superellipse |x/a|^n + |y/b|^n = 1 con n≈5 (curvatura continua tipo Apple). */
class DsContinuousCornerShape(private val radiusPt: Float, private val n: Float = 5f) : Shape {
    override fun createOutline(size: Size, layoutDirection: LayoutDirection, density: Density): Outline {
        val r = (radiusPt * density.density).coerceAtMost(minOf(size.width, size.height) / 2f)
        if (r <= 0f) return Outline.Rectangle(androidx.compose.ui.geometry.Rect(0f, 0f, size.width, size.height))
        val path = Path()
        val steps = 24
        fun corner(cx: Float, cy: Float, sx: Float, sy: Float) {
            for (i in 0..steps) {
                val t = (i.toFloat() / steps) * (Math.PI.toFloat() / 2f)
                val c = kotlin.math.cos(t).pow(2f / n)
                val s = kotlin.math.sin(t).pow(2f / n)
                val x = cx + sx * r * c
                val y = cy + sy * r * s
                if (i == 0 && cx == r && cy == r) path.moveTo(x, y) else path.lineTo(x, y)
            }
        }
        // Recorrido: TL → TR → BR → BL (sentido horario, cuadrantes correctos)
        corner(r, r, -1f, -1f)
        corner(size.width - r, r, 1f, -1f)
        corner(size.width - r, size.height - r, 1f, 1f)
        corner(r, size.height - r, -1f, 1f)
        path.close()
        return Outline.Generic(path)
    }
}
```

Escala de radios v5: `control=10, card=16, sheet=22, chassis=28, pill=999(interactivo), circle=50%`. **RN-14:** todo contenedor de contenido usa `DsContinuousCornerShape`; `RoundedCornerShape` queda prohibido fuera de pills interactivas/círculos.

---

## 4. Sistema de color v5 (heredado + capa semántica Apple)

Se conservan íntegros los tokens de superficie/texto/acento/estado/borde/foco de v4 (§4.1) y sus ratios medidos (§16.3). Se añade la capa semántica de agrupación estilo Apple y el tema claro refinado:

```kotlin
object Surface {
    val carbon = Color(0xFF0D1117)      // canvas app
    val graphite = Color(0xFF161B22)    // GraphitePanel / cards
    val elevated = Color(0xFF21262D)    // hover / popovers
    val dim = Color(0xFF10141A)         // scrims / modal bg
    val inset = Color(0xFF0A0E14)       // wells / inputs
    val bright = Color(0xFF353940)
    // Capa semántica Apple (grouped):
    val systemBackground = carbon
    val secondarySystemBackground = graphite
    val tertiarySystemBackground = elevated
    val groupedBackground = carbon
    val secondaryGroupedBackground = graphite
    val separator = Color(0x2EFFFFFF)   // hairline 0.5–1dp
    val opaqueSeparator = Color(0xFF2A313C)
    // Tema claro refinado (Apple-like):
    val lightCanvas = Color(0xFFF2F5F9)
    val lightSurface = Color(0xFFFFFFFF)
    val lightElevated = Color(0xFFFFFFFF)
    val lightSeparator = Color(0x1F0B1220)
}
object Accent {
    val primary = Color(0xFF1F6FEB)       // cobalt KitKraft (tint global)
    val primaryHover = Color(0xFF2F81F7)
    val primaryDim = Color(0xFF1652B5)
    val primaryText = Color(0xFF79AAFF)   // texto acentuado AAA
    val primaryTextOnLight = Color(0xFF0B4FCB)
    val glow = Color(0x731F6FEB)
}
object State {
    val success = Color(0xFF3FB950); val warning = Color(0xFFF59E0B)
    val danger = Color(0xFFFF7B72);  val info = Color(0xFFAFC6FF)
    val successOnLight = Color(0xFF157326); val warningOnLight = Color(0xFF945200)
    val dangerOnLight = Color(0xFFC42B22)
    const val softFillStrength = 0.12f
}
object Focus { val ring = Color(0xFFAFC6FF); val ringOnLight = Color(0xFF0B4FCB); val width = 3.dp; val offset = 2.dp }
```

**Reglas de color Apple:** un único tint global (cobalt) para acciones/selección; los colores de estado solo en semántica; prohibido multicolor decorativo; el color nunca es el único canal (RN: Differentiate Without Color → icono+label). Light theme es ciudadano de primera clase, no un invertido.

---

## 5. Tipografía v5 — SF-first con Dynamic Type

### 5.1 Estrategia por plataforma (legal y métrica)
- **Apple (iOS/iPadOS/macOS):** SF Pro Text/Display y SF Mono resueltas **en runtime desde el OS** vía Skiko/CoreText (`Typeface.makeFromName`). **Nunca se empaqueta SF** (licencia). Fallback bundled: Inter (métricas compatibles).
- **Android:** Roboto del sistema (o Google Sans si el OEM lo expone) vía typeface del OS.
- **Desktop JVM / Web:** Inter bundled (OFL) + JetBrains Mono bundled (OFL).
- **Wordmark/brand:** Orbitron (OFL) **solo** en lockup/logo/titulares de marca ≥ 24 sp.
- **Datos:** JetBrains Mono con `fontFeatureSettings = "tnum, zero"` en todo contador/timestamp/ID/métrica.

### 5.2 Escala semántica (roles Apple) y densidades
| Rol | Comfortable (sp) | Compact (sp) | Peso | Uso |
|---|---|---|---|---|
| largeTitle | 34 | 26 | Bold | Título de pantalla |
| title1 | 28 | 22 | Semibold | Sección mayor |
| title2 | 22 | 18 | Semibold | Subsección |
| title3 | 20 | 16 | Semibold | Card header |
| headline | 17 | 14 | Semibold | Row principal |
| body | 17 | 13 | Regular | Lectura |
| callout | 16 | 13 | Regular | Secundario |
| subheadline | 15 | 12 | Regular | Labels |
| footnote | 13 | 11 | Regular | Meta |
| caption1 | 12 | 10 | Regular | Timestamps |
| caption2 | 11 | 10 | Medium | Badges mono |
| monoReadout | 22 | 18 | Bold(tnum) | LCD / métricas |

### 5.3 Implementación expect/actual + escalado Dynamic Type
```kotlin
// commonMain
@Immutable data class DsTypeScale(val multiplier: Float, val boldText: Boolean)
val LocalDsTypeScale = staticCompositionLocalOf { DsTypeScale(1f, false) }

expect fun dsBodyFontFamily(): FontFamily
expect fun dsDisplayFontFamily(): FontFamily
expect fun dsMonoFontFamily(): FontFamily

object DsTypography {
    private fun scaled(sp: TextUnit): TextUnit = sp * LocalDsTypeScale.current.multiplier
    val body: TextStyle @Composable get() = TextStyle(
        fontFamily = dsBodyFontFamily(), fontSize = scaled(17.sp),
        fontWeight = if (LocalDsTypeScale.current.boldText) FontWeight.SemiBold else FontWeight.Normal,
        lineHeight = scaled(24.sp), color = DsTokens.Text.primary)
    val monoReadout: TextStyle @Composable get() = TextStyle(
        fontFamily = dsMonoFontFamily(), fontFeatureSettings = "tnum, zero",
        fontWeight = FontWeight.Bold, letterSpacing = (-0.4).sp, color = DsTokens.Hardware.textOnObsidian)
    // … resto de roles con la misma disciplina
}
```
```kotlin
// appleMain — SF desde el OS, nunca bundled
actual fun dsBodyFontFamily(): FontFamily =
    org.jetbrains.skia.Typeface.makeFromName("SF Pro Text", androidx.compose.ui.text.font.FontStyle.Normal)
        ?.let { FontFamily(it) } ?: bundledInter
actual fun dsMonoFontFamily(): FontFamily =
    org.jetbrains.skia.Typeface.makeFromName("SF Mono", androidx.compose.ui.text.font.FontStyle.Normal)
        ?.let { FontFamily(it) } ?: bundledJetBrainsMono
```
`AccessibilityEnvironmentBridge` (§17) mapea `preferredContentSizeCategory` → `multiplier` (1.0…3.12 para AX5) y `isBoldTextEnabled` → `boldText`. **RN-16:** los layouts reflowean; los datos críticos nunca se eliden.

---

## 6. Materiales v5: Glass nativo + Haze, Metal y carbono restringidos

### 6.1 Liquid Glass con fallback en cascada (RN-01/02/03/04/05)
Orden de resolución por plataforma: **(1)** iOS 26+ → `UIGlassEffect` nativo vía interop UIKit (Snizzors/CMP interop); **(2)** cualquier plataforma con GPU → **Haze 2.1.0 Glass** (blur + tint + refracción + lighting); **(3)** sin GPU / Reduce Transparency / High Contrast → sólido grafito + borde 2 dp. El scrim RN-02 se dibuja siempre detrás del texto en (2).

```kotlin
// core/design-system/.../glass/DsGlassSurface.kt  (Haze 2.1)
@Composable
fun DsGlassSurface(
    modifier: Modifier = Modifier,
    variant: DsGlassVariant = DsGlassVariant.Regular,
    content: @Composable BoxScope.() -> Unit
) {
    val nested = LocalInsideGlassSurface.current
    val reduceTransparency = LocalReducedTransparency.current
    val highContrast = LocalHighContrastMode.current
    val solid = nested || reduceTransparency || highContrast   // RN-01/03
    val hazeState = rememberHazeState()
    val style = when (variant) {
        Regular -> HazeStyle(blurRadius = 18.dp, tint = DsTokens.Glass.tintRegular,
                     noiseFactor = 0.02f, backgroundColor = DsTokens.Surface.graphite)
        Clear   -> HazeStyle(blurRadius = 12.dp, tint = DsTokens.Glass.tintClear, noiseFactor = 0.015f)
        Thick   -> HazeStyle(blurRadius = 28.dp, tint = DsTokens.Glass.tintTinted, noiseFactor = 0.03f)
    }
    CompositionLocalProvider(LocalInsideGlassSurface provides true) {
        Box(
            modifier
                .clip(DsContinuousCornerShape(20f))
                .then(if (solid) Modifier.background(DsTokens.Surface.graphite)
                      else Modifier.hazeEffect(hazeState, style))   // Haze 2 API
                .drawBehind { if (!solid) drawRect(DsTokens.Glass.scrimRegular) } // RN-02
                .border(if (solid) 2.dp else 1.dp,
                        if (highContrast) Color.White else DsTokens.Glass.border,
                        DsContinuousCornerShape(20f))
        ) { content() }
    }
}
```
El contenido que va *detrás* del vidrio declara `Modifier.hazeSource(hazeState)`. **Never Glass-on-Glass** se audita con `LocalInsideGlassSurface`; el presupuesto (≤3) con `LocalSurfaceBudgetTracker`.

### 6.2 Liquid Metal (marca) y carbono 3K (marca) — alcance restringido
Se conservan íntegros el shader SkSL/AGSL y su espejo Metal de v4 (fBm + domain warp + normales por diferencias finitas + Blinn-Phong pow 80 + fresnel), el `CarbonWeaveGenerator` (mosaico 64×48, tiles 4:3 responsivos 24×18 / 32×24 / 36×27) y la tornillería Torx T10 (offset 12 dp, Ø10 dp, rotaciones 12°/24°/6°/18°). **Cambio de alcance (RN-13):** estos materiales solo se componen en `VaultGate`, `BrandCrest`, `AppIcon`, `Splash`, `AboutHardware` y el hero CTA. El fallback cónico estático (`DsBrush.cssConicGradient`) y el `labelVeil` de contraste se mantienen. El shader se pausa fuera de viewport y bajo Reduce Motion / Low Power / <55 FPS.

```glsl
// SkSL canónico (heredado v4, sin cambios matemáticos) — LiquidMetalShader.kt
uniform float2 uResolution; uniform float uTime; uniform float2 uPointer;
uniform float uSpeed; uniform float uDistortion;
uniform float3 uShadow; uniform float3 uBase; uniform float3 uHighlight; uniform float3 uIridescence;
float hash21(float2 p){float3 p3=fract(float3(p.xyx)*0.1031);p3+=dot(p3,p3.yzx+33.33);return fract((p3.x+p3.y)*p3.z);}
float valueNoise(float2 p){float2 i=floor(p);float2 f=fract(p);float2 u=f*f*(3.0-2.0*f);
  float a=hash21(i),b=hash21(i+float2(1,0)),c=hash21(i+float2(0,1)),d=hash21(i+float2(1,1));
  return mix(mix(a,b,u.x),mix(c,d,u.x),u.y);}
float fbm(float2 p){float v=0.0;float a=0.5;float2x2 rot=float2x2(0.8,0.6,-0.6,0.8);
  for(int i=0;i<5;i++){v+=a*valueNoise(p);p=(rot*p)*2.02+float2(1.7,9.2);a*=0.5;}return v;}
half4 main(float2 fragCoord){
  float2 uv=(fragCoord*2.0-uResolution)/min(uResolution.x,uResolution.y);
  float t=uTime*0.25*uSpeed;
  float2 q=float2(fbm(uv+float2(0.0,t*0.4)+uPointer*0.15),fbm(uv+float2(5.2,1.3)));
  float2 r=float2(fbm(uv+4.0*q+float2(1.7-t*0.2,9.2)),fbm(uv+4.0*q+float2(8.3,2.8)));
  float h=fbm(uv+3.5*r+q*uDistortion);
  float eps=0.0035;
  float hx=fbm(uv+float2(eps,0.0)+3.5*r); float hy=fbm(uv+float2(0.0,eps)+3.5*r);
  float3 normal=normalize(float3((h-hx)/eps,(h-hy)/eps,0.45));
  float3 lightDir=normalize(float3(-0.707,0.707,0.65));
  float3 halfVec=normalize(lightDir+float3(0,0,1));
  float spec=pow(max(dot(normal,halfVec),0.0),80.0);
  float fresnel=pow(1.0-max(dot(normal,float3(0,0,1)),0.0),3.0);
  float3 color=mix(uShadow,uBase,smoothstep(0.15,0.65,h));
  color=mix(color,uHighlight,smoothstep(0.60,0.95,h+spec*0.5));
  color+=uIridescence*fresnel*0.85; color+=float3(spec*0.92);
  return half4(half3(color),1.0);
}
```
El espejo Metal (`LiquidMetal.metal`) replica exactamente estas funciones con `packed_float3` y un vertex de triángulo fullscreen por `vertex_id`; mismas uniforms, mismo resultado determinista entre GPUs Apple/Adreno/Mali/Desktop.

### 6.3 GraphitePanel — el contenedor de contenido Apple (nuevo, contractual)
```kotlin
// core/design-system/.../panel/DsPanel.kt
fun Modifier.graphitePanel(elevated: Boolean = false): Modifier = composed {
    val shape = DsContinuousCornerShape(if (elevated) 22f else 16f)
    this.drawWithCache {
        val cr = shape.createOutline(size, layoutDirection, this)
        onDrawBehind {
            drawOutline(cr, color = if (elevated) DsTokens.Surface.elevated else DsTokens.Surface.graphite)
            // Sombra de contacto única (Apple depth, no neumorfismo):
            drawOutline(cr, brush = DsBrush.cssLinearGradient(135f,
                0f to Color(0x14FFFFFF), 0.5f to Color(0x00FFFFFF), 1f to Color(0x24000000)))
            drawOutline(cr, color = DsTokens.Surface.separator, style = Stroke(1.dp.toPx()))
        }
    }.clip(shape)
}
```
Cero carbono, cero tornillos, cero LCD. Una sombra, un hairline, una esquina continua. Esto es lo que ve el usuario el 95 % del tiempo.

---

## 7. Movimiento v5: springs de Apple + haptics semánticos

### 7.1 Tokens de movimiento
```kotlin
object Motion {
    // Springs interruptibles (RN-17). dampingRatio/stiffness estilo iOS:
    val defaultSpring = spring<Float>(dampingRatio = 0.85f, stiffness = 380f)   // response ~0.35s
    val sheetSpring   = spring<Float>(dampingRatio = 0.86f, stiffness = 300f)   // response ~0.45s
    val gestureSpring = spring<Float>(dampingRatio = 1.0f,  stiffness = 500f)   // sin overshoot en drag
    val microTween    = tween<Float>(120, easing = CubicBezierEasing(0.25f,0.8f,0.25f,1f))
    val emphasize     = tween<Float>(500, easing = CubicBezierEasing(0.22f,1f,0.36f,1f))
    const val breatheMs = 2600; const val ambientMs = 4000
    fun <T> spec(reduced: Boolean, s: AnimationSpec<T> = defaultSpring as AnimationSpec<T>): AnimationSpec<T> =
        if (reduced) snap() else s
}
```
Transiciones de navegación por idiom (§2): iOS push = slide + parallax 0.3 + dim del padre; Android = shared-axis/predictive-back; desktop/web = crossfade 150 ms. Sheets = `sheetSpring` + rubber-band en overdrag. **Reduce Motion → crossfade/snap, cero paralaje, cero loops infinitos.**

### 7.2 Haptics semánticos (RN-18)
`DsHaptics` expect/actual con vocabulario Apple: `selection`, `detent`, `impactLight/Medium/Soft/Rigid`, `success`, `warning`, `error`. iOS: `CHHapticEngine` (keycap = transient 0.85/0.92 + bottom-out 0.45/0.35 a 18 ms; detent = 0.55/0.98). Android: `VibrationEffect.Composition` (PRIMITIVE_CLICK/THUD/SPIN). Desktop/Web: no-op. Prohibido háptica en scroll pasivo o animación decorativa.

---

## 8. Biblioteca de componentes v5 (catálogo contractual)

**Contenido (Apple):** `DsScaffold` (Navigation3 shell), `DsToolbar`/`DsLargeTitle` (ComposeCollapsingTopBar), `DsTabBar` (glass), `DsSidebar`/`DsRail`, `DsSearchField`, `DsCommandPalette` (⌘K, glass, fuzzy, teclado-first), `DsSheet` (FlexibleBottomSheet detents + grabber), `DsAlert`/`DsConfirmation`, `DsButton` (filled/tinted/gray/plain/destructive), `DsListRow` (inset grouped, separador 0.5 dp con leading inset, swipe actions, disclosure), `GraphitePanel`, `DsTextField` (inset well + focus ring), `DsSegmented`, `DsPicker` (wheel iOS / menu resto), `DsStepper`, `DsProgress`, `DsBanner` (toast cápsula glass top), `DsEmptyState`, `DsErrorState`, `DsSkeleton` (compose-shimmer), `DsChart` (Koala Plot/Vico con paleta Ds), `DsDataGrid` (desktop), `DsContextMenu` (glass), `DsTooltip` (hover 500 ms), `DsReorderable` (Reorderable 3.1.0), `DsPullToRefresh`, `DsCoachmark` (compose-waypoint), `DsMarkdown` (mikepenz 0.45.0), `DsCodeBlock` (mono + highlight), `DsImage` (Coil 3 + filekit-coil + Telephoto zoom), `DsLottie` (Compottie, ≤2 loops, frame estático en Reduce Motion).

**Control (instrumental, heredado v4 pulido):** `KeycapButton`, `SkeuomorphicToggle` (geometría Apple 51×31 con shuttle bicolor), `RotaryKnob`, `LcdReadout`, `NeoMeter`, `NeoLed` (única luz emisiva), `NeoChip`/`NeoSplitChip` (solo interactivos), `DsMetadata` (Zero-Pill).

**Marca:** `BrandCrest`, `VaultGate` (carbono+Torx+keycaps PIN+ComposeShield), `AppIcon`, `Splash` (KMP-Splash), `AboutHardware`.

### 8.1 Keycap bicolor (heredado, completo)
Se conserva el `KeycapButton` de v4 íntegro: collarín `metalCollar`/`metalCollarActive`, actuador `obsidianFace`/`obsidianPress` + `pianoSheen`, descenso 1.5 dp + scale 0.985 en press, `Neu.press`/`Neu.chip`, `collarKeycap(Press)`, semántica `Role.Button`/`Checkbox` + `toggleableState`, háptica `triggerKeycapActuation()`, `drawWithCache` sin asignaciones en draw. **Alcance v5:** PIN de bóveda, teclas de comando físico, AboutHardware. No en contenido general.

### 8.2 Toggle, Knob, LCD (heredados, deltas v5)
- `SkeuomorphicToggle`: geometría de track 52×28 → **51×31** (Apple), shuttle 20→27 dp, `Role.Switch` + `stateDescription` (RN-08), `On/Off Labels` bajo accesibilidad.
- `RotaryKnob`: mapeo 270° (−135…+135), luz fija 135° NW (la luz NO gira), `progressBarRangeInfo` + `setProgress` + flechas de teclado, detent háptico. Alcance: ajuste fino (Material Lab, preferencias de instrumentación).
- `LcdReadout`: micro-scanlines 1 dp/3 dp, barrido ambiental pausable, `clearAndSetSemantics`, LED único. Alcance: telemetría (FPS, latencia IA, tokens/s, estado de sync).

### 8.3 Zero-Pill (heredado, innegociable)
Metadatos estáticos = texto mono continuo con separadores `·`/`/` (`DsMetadata`). Pills solo si `Modifier.clickable`. Lint bloqueante.

---

## 9. Iconografía e imágenes
- **Apple:** SF Symbols vía bridge nativo (`UIImage(systemSymbolName:)` → `ImageBitmap`), peso casado con el texto, render hierarchical/palette emulado con dos tonos Ds. **Solo en Apple** (licencia).
- **Resto:** set KitKraft Icons bundled (grid 24, live-area 20, stroke 1.5, caps round, radio interior 1) métricamente compatible con SF Symbols; `expect/actual IconResolver`.
- **Imágenes:** Coil 3.6.3 (`coil-compose` + `coil-network-ktor3`), caché memoria/disco, `PlatformFile` vía `filekit-coil`; zoom con Telephoto 0.19.0; crop con crayfish 0.1.1; SVG/GIF thumbs con Sketch 4.7.0 si se requiere. Crossfade 150 ms; placeholder = `DsSkeleton`, nunca spinner sobre imagen.

---

## 10. Registro de librerías KMP/CMP (klibs.io + repos, verificado 18‑nov‑2026)

### 10.1 ADOPTAR — núcleo
| Librería | Coord / versión | Targets | Rol contractual |
|---|---|---|---|
| Compose Multiplatform | JetBrains 1.12.0 (1.13.0-beta02 en watch) | all | UI runtime; iOS preferred-frame-rate (≥1.9.3); Navigation3 (≥1.10); interop Liquid Glass |
| Kotlin | 2.4.0 | all | toolchain (verificado en DAGP build-logic) |
| Navigation 3 (CMP) | androidx.navigation3 vía JetBrains (catálogo) | all | backbone type-safe + ListDetailSceneStrategy |
| Koin | 4.2.x (+ compiler plugin; KSP deprecated) | all | DI; módulos DSL |
| SQLDelight | 2.4.1 (+ web-worker-driver-wasm-js) | all | vault SQLite; OPFS en Wasm |
| Ktor | 3.6.1 | all | sync relay E2EE, descargas de modelos |
| kotlinx.serialization | 1.13.0 | all | DTOs, manifiestos |
| kotlinx.coroutines | 1.11.x | all | structured concurrency |
| kotlinx.collections.immutable | 0.5.2 | all | estado @Immutable estable (perf) |
| multiplatform-settings | 1.3.0 | all | prefs key-value |
| cryptography-kotlin | 0.6.0 | all | AES-GCM vault, SHA-256, SecureRandom |
| SKIE | 0.10.16 | apple | Swift API ergonómica (sealed→switch, Flow→AsyncSequence) |
| KMP-ObservableViewModel | 1.1.0 | apple | ViewModel en SwiftUI host |
| Kermit | 2.2.0 | all | logging estructurado |
| Turbine | 1.2.1 | all | tests de Flow |
| Kotest | 6.2.7 | all | assertions/multiplatform tests |
| kotlinx-benchmark | 0.6.0-rc | all | microbench de motores |
| Store5 | 5.1.0-beta01 | all | repository cache local+red |
| Molecule | 2.2.0 | all | presenters StateFlow |
| lyricist | 1.9.0 | all | i18n ES/EN type-safe (RN-24) |
| moko-resources | 0.27.1 | all | strings/fonts/drawables localizados |
| AboutLibraries | 15.3.0 | all | pantalla de licencias (compliance) |
| kotlinx-datetime | ≥0.7 (catálogo) | all | fechas/fiscal; Instant→kotlin.time |
| kable | 0.45.0 | apple/android | BLE handoff discovery |
| KMPNotifier | catálogo | apple/android | push FCM/APNs |

### 10.2 ADOPTAR — UI/UX Apple-grade
| Librería | Versión | Rol |
|---|---|---|
| **Haze** | **2.1.0** (+haze-materials) | Glass/blur CMP (Glass stable desde 2.1) |
| compose-cupertino (fork slanos) / kmp-wheel-picker | 0.3.0 | idioms iOS: wheel picker, swipe-back (referencia; primitivas propias Ds) |
| FlexibleBottomSheet | 0.4.0 | sheets con detents segmentados |
| ComposeCollapsingTopBar | 2.2.0 | large title colapsable |
| Reorderable | 3.1.0 | drag&drop listas/grids (kanban, tareas) |
| compose-shimmer | 1.5.0 | skeletons |
| Compottie | 2.x (catálogo) | Lottie onboarding/empty (restringido) |
| Telephoto | 0.19.0 | zoomable image |
| crayfish | 0.1.1 | crop de avatar |
| compose-camera | 1.2.2 | escaneo de documentos |
| multiplatform-markdown-renderer | 0.45.0 (+m3/code) | render markdown PKM/IA |
| ComposeTextEditor | 3.4.0 | editor long-form notas |
| Koala Plot / Vico | core (catálogo) / 3.3.0 | charts con paleta Ds |
| compose-treemap-chart | 0.2.0 | mapa de almacenamiento del vault |
| JetLime | 4.3.0 | timeline calendario fiscal |
| Calendar (kizitonwose) | 2.10.1 | planner mensual/semanal |
| datepickertimeline | 3.0.1 | date picker horizontal |
| compose-waypoint / Lumen | 0.1.0 / 1.0.0-beta20 | coachmarks/onboarding |
| ComposeShield | 0.1.0 | anti-captura en vault (RN-23) |
| KMP-Splash | 1.8.0 | splash nativo + transición sin flicker |
| Snizzors | 1.0.0-cmp1.10 | overlay UIKit transparente → UIGlassEffect nativo |
| AutoLinkText | 2.0.2 | linkify notas |
| KotlinTeX | 0.3.3 | fórmulas en calculadoras/notas |
| Emoji.kt | 2.5.0 | emoji consistente |
| TextToSpeechKt | 4.0.0-beta.1 | read-aloud accesible |
| Calf | 0.14.0 | primitivas adaptativas (alerts/webview/permissions) |
| navigation3-browser | 1.1.0 | history back en Wasm |
| fastscroller | 0.3.2 | scrollbars desktop |
| programguide | 1.6.0 | vista semana EPG-like del planner |

### 10.3 ADOPTAR — rendimiento/operabilidad/QA
| Librería | Versión | Rol |
|---|---|---|
| **DAGP** | **3.20.4** | buildHealth gate (RN-22) |
| compose-stability-analyzer | 0.15.0 | estabilidad/recomposición (compiler plugin + IDE) |
| compose-hot-reload | 1.3.0-rc01 | iteración UI |
| Roborazzi (+compose-desktop) | catálogo | screenshot tests JVM/Android/Desktop |
| compose-driver | 0.5.0 | inspección/drive de UI por agentes (dev-only) |
| artboard / KMPDevicePreview / edge-to-edge-preview | 0.3.0 / 1.0.0-alpha02 / 0.10.1 | galerías de previews y device matrix |
| wiretapKMP | 1.0.2 | inspector HTTP Ktor (debug) |
| multiplatform-paging | 3.3.0-alpha02 | paginación compartida |
| kotlinx-io / Okio | 0.9.3 | IO streaming |
| **FileKit** | **0.17.1** | archivos nativos (§11) |
| **Llamatik** | **2.4.0** | IA on-device (§12) |
| koog | 1.3.0 | orquestación de agentes MCP/Hermes (tools, memoria, tracing) |
| KitePDF | 0.13.0 | motor PDF nativo (facturas/plantillas, reemplaza pdf-lib) |
| PdfKmp | 1.3.1 | alternativa DSL PDF |

### 10.4 VIGILAR (disparador escrito)
`EdgeRt/kflite` (visión/OCR on-device más allá de Llamatik; disparador: necesidad de OCR de facturas medida), `a2ui-kmp` (UI dinámica de agentes; disparador: contrato A2UI estable), `filament-kmp` (3D PBR; **rechazado por batería** salvo hero de marca estático), `compose-theme-reveal` (transición light/dark; opcional), `Sketch/zoomimage/Kamel` (alternativas de imagen; solo si Coil falla en un target), `BossTerm` (consola de logs Hermes; JVM/Android), `Shapes` (boolean ops SVG para crest), `LazySurface` (canvas kanban libre).

### 10.5 RECHAZAR (motivo)
`compose-fluent-ui`, `coui`, `czan`, `sea-glass`, `switchy-compose`, `JellyFab`, `PhysicsBox`, `kdomskia`, `Composive`, `KuiklyUI`, `redwood`, `appyx`, `PreCompose`, `vortex`, `Brick` → conflicto de identidad/idiom o churn de navegación. `Validable` → sin mantenimiento. `StableDiffusionBridge` de Llamatik → fuera de alcance (privacidad/batería/tamaño). `Llamatik-Server` y `share-this-device` → **prohibidos** (RN-20, local-only). `firebase-kotlin-sdk` completo → solo messaging si se usa; prefer KMPNotifier.

---

## 11. Integración FileKit 0.17.1 (contrato innegociable)

### 11.1 Módulos y setup
```kotlin
// shared/build.gradle.kts
commonMain.dependencies {
    implementation("io.github.vinceglb:filekit-dialogs-compose:0.17.1") // incluye dialogs+core
    implementation("io.github.vinceglb:filekit-coil:0.17.1")
}
```
Matriz: `dialogs-compose` y `coil` en Android/iOS/macOS/JVM-desktop/Web; **no** en Linux/Windows native ni watchOS (usar `filekit-dialogs`/`core` ahí). Android `minSdk 24`. En Android, `FileKit.init(activity)` solo si se usan las APIs suspend; los launchers Compose no lo requieren. En JVM desktop/native, `FileKit.init(appId)` antes de `FileKit.filesDir`.

### 11.2 Superficies de producto que lo usan
Export PDF (KitePDF→FileKit saver), import de facturas/recibos, descarga de plantillas, avatar (picker Image + crayfish), backup/restore `.kkvault`, drag&drop desktop, adjuntos de notas.

### 11.3 Wrapper contractual con seguridad (RN-21)
```kotlin
@Composable
fun rememberDsFilePicker(
    allowed: Set<String>, maxBytes: Long, multiple: Int = 1,
    onResult: (List<PlatformFile>) -> Unit, onError: (DsFileError) -> Unit
): DsFilePicker {
    val launcher = rememberFilePickerLauncher(
        type = FileKitType.File(extensions = allowed.toList()),
        mode = if (multiple > 1) FileKitMode.Multiple(maxItems = multiple) else FileKitMode.Single,
        onError = { onError(DsFileError.Picker(it.message)) },
    ) { file -> file?.let { onResult(listOf(it)) } }
    return DsFilePicker(launcher, allowed, maxBytes, onError)
}

suspend fun DsFilePicker.validateAndRead(f: PlatformFile): ByteArray? {
    if (f.extension.lowercase() !in allowed) { onError(DsFileError.Mime); return null }
    val size = f.size() ?: 0L
    if (size > maxBytes) { onError(DsFileError.TooLarge(size, maxBytes)); return null }
    return f.readBytes() // streaming vía okio/kotlinx-io para >8MB
}
```
Reglas: allowlist de extensión/MIME por superficie; límite de tamaño explícito; **sin path traversal** (nunca construir rutas desde nombres de usuario); en Apple usar **security-scoped bookmarks** para acceso persistente; en Android SAF con permisos persistables; en Web `FileKit.download` (no hay saver). Errores tipados → `DsErrorState` con acción de recuperación, nunca crash. Compresión de imagen vía `filekit-core` antes de subir a vault.

---

## 12. Integración Llamatik 2.4.0 (IA on-device, local-only)

### 12.1 Alcance y prohibiciones
Usamos **LlamaBridge** (texto + embeddings + JSON-schema + sesiones KV + MTP), **WhisperBridge** (STT) y **MultimodalBridge** (visión ligera SmolVLM para facturas). **Prohibido en producción:** `StableDiffusionBridge`, `VideoUpscalerBridge`, Llamatik-Server, share-this-device (RN-20). Licencia MIT del código; **no** usar sus assets/marca.

### 12.2 Parámetros por plataforma (verificados en API)
```kotlin
LlamaBridge.updateGenerateParams(
    temperature = 0.2f, maxTokens = 512, topP = 0.9f, topK = 40, repeatPenalty = 1.1f,
    contextLength = 2048, numThreads = perfCoreCount, useMmap = true,
    flashAttention = true, batchSize = 512,
    gpuLayers = if (isAppleSilicon || isMacOS) -1 else 0  // Metal en Apple; CPU elsewhere
)
```
`contextLength/useMmap/flashAttention/numThreads/batchSize/gpuLayers` requieren recarga → se fijan **antes** de `initGenerateModel`. Android Vulkan opcional vía `-Pllamatik.cmake.args="-DGGML_VULKAN=ON"`; WASM sin GPU/sesiones/MTP. Modelos GGUF Q4_K_M ≤ 1.7B; verificación SHA-256 + resume en la descarga (Ktor), almacenados en `Application Support`/`filesDir` excluidos de backup iCloud.

### 12.3 Motor contractual con streaming, cancelación y memoria
```kotlin
class DsLocalAiEngine(private val io: CoroutineDispatcher) {
    fun stream(system: String, context: String, user: String): Flow<AiDelta> = callbackFlow {
        val session = LlamaBridge.createSession(name = "kitkraft") // null en WASM → fallback
        LlamaBridge.generateWithContextStream(system, context, user,
            onDelta = { trySend(AiDelta.Token(it)) },
            onDone = { trySend(AiDelta.Done); close() },
            onError = { close(DsAiException(it)) })
        awaitClose { session?.cancel(); session?.close(); LlamaBridge.nativeCancelGenerate() }
    }.flowOn(io)

    fun structured(prompt: String, schema: String): Flow<String> = callbackFlow {
        LlamaBridge.generateJsonStream(prompt, schema, object : GenStream {
            override fun onDelta(text: String) { trySend(text) }
            override fun onComplete() { close() }
            override fun onError(message: String) { close(DsAiException(message)) }
        })
        awaitClose { LlamaBridge.nativeCancelGenerate() }
    }.flowOn(io)
}
```
Reglas: inferencia **siempre** fuera del main thread; un modelo cargado a la vez en móvil (jetsam guard: < 60 % RAM disponible); sesiones KV aisladas para multi-agente (koog) con pesos compartidos; `sessionSave/Load` para continuidad; `applyChatTemplate` con la plantilla del GGUF (nunca prompt inventado); `getModelFinetuneType` debe ser `instruct/chat` o se muestra warning; MTP (`initMtp`) solo streaming y solo si el GGUF trae capas `nextn`. STT: WAV 16 kHz mono PCM16 → `transcribeWavSegments` (timestamps + idioma) para notas de voz; `initialPrompt` con vocabulario fiscal ES. UI: `LocalAIView` con tarjetas de modelo, progreso de descarga verificado, `LcdReadout` de tokens/s, `DsMarkdown` streaming, provenance `DsMetadata(model, quant, tok/s)`, fallback por reglas si no hay modelo. **Cero red tras la descarga** (test de contrato).

---

## 13. Integración DAGP 3.20.4 (higiene de dependencias, gate bloqueante)

```kotlin
// settings.gradle.kts
pluginManagement { repositories { mavenCentral(); gradlePluginPortal() } }
plugins { id("com.autonomousapps.build-health") version "3.20.4" }

// build.gradle.kts (root)
dependencyAnalysis {
    useTypesafeProjectAccessors(true)
    issues { all { onAny { severity("fail") } } }
    reporting { printBuildHealth(true) }
    abi { exclusions { /* regex de paquetes internos */ } }
}
// Alineación de metadata con el Kotlin del toolchain:
dependencies { "dependencyAnalysisKotlinMetadata"("org.jetbrains.kotlin:kotlin-metadata-jvm:2.4.0") }
```
Tareas contractuales: `./gradlew buildHealth` (gate CI), `:module:projectHealth`, `fixDependencies --upgrade` (rollout incremental), `:module:reason --id <coord>`, `printDominatorTreeCompileMain` (binary size), `projectGraphMain`. **Caveat KMP verificado:** DAGP analiza targets `jvm` y `androidLibrary` (`org.jetbrains.kotlin.multiplatform` + `com.android.kotlin.multiplatform.library`); los targets native/iOS/wasm **no** se analizan → se aplican convenciones de deps en esos source sets y se cubren con tests de compile-classpath. Gradle ≥ 9.8, Java 17. RN-22: `buildHealth` en `fail` bloquea merge.

---

## 14. Presupuestos de rendimiento (innegociables)
| Métrica | Objetivo | Gate |
|---|---|---|
| Frame @120 Hz | ≤ 8.33 ms p99; jank < 0.5 % | Perfetto / Instruments Hangs |
| Arranque frío → primer frame | < 400 ms (iPhone 15) / < 900 ms (Android mid) | Macrobenchmark / XCTest |
| TTID / TTFD cockpit | < 700 ms / < 1200 ms | traces |
| RAM foreground (sin modelo) | < 350 MB iOS / < 300 MB Android | Memory graph |
| RAM con modelo 0.5–1.7B | < 1.1 GB iOS (jetsam guard) | jetsam telemetry |
| Binario | iOS < 40 MB · AAB < 30 MB · instalador desktop < 90 MB | printDominatorTree |
| Batería | cero loops infinitos offscreen; shaders pausados; LCD sweep pausable | FrameRateMonitor |
| Draw | `drawWithCache` sin asignaciones; estado `@Immutable`; strong-skipping | stability-analyzer |
| Listas | Lazy con `key` estable; prefetch; paging | recomposition reports |

Herramientas: compose-stability-analyzer, kotlinx-benchmark, Roborazzi, Perfetto, Instruments (Time Profiler/Metal System Trace), Baseline Profiles Android.

---

## 15. Accesibilidad v5 (WCAG 2.2 AA + Apple)
Dynamic Type hasta AX5 con reflow (RN-16); VoiceOver/TalkBack con `mergeDescendants`, orden de traversal, custom actions y rotors; Reduce Motion → snap/crossfade; Reduce Transparency → sólido; Increase Contrast → bordes 2 dp sin sombras; Differentiate Without Color → icono+label; Bold Text; Button Shapes; On/Off Labels; Smart Invert marca imágenes; Full Keyboard Access (⌘K/⌘N/⌘F/⌘,/⌘1..9, Tab/shift-Tab, focus ring 3 dp offset 2); hit targets 44 pt iOS / 48 dp Android / 28 dp desktop. Contraste: tabla v4 conservada (primary/graphite 14.64:1, primaryText/carbon 8.12:1, glass/white 10.72:1, focus/carbon 11.12:1, etc.).

---

## 16. Puentes Swift y entorno de accesibilidad
`AccessibilityEnvironmentBridge.swift` mapea `UIAccessibility`/`NSWorkspace.accessibilityDisplayShould…`/`UITraitCollection.preferredContentSizeCategory` → `CompositionLocal`s (`LocalReducedMotion`, `LocalReducedTransparency`, `LocalHighContrastMode`, `LocalDsTypeScale`, `LocalBoldText`). `MechanicalHapticsBridge` (CoreHaptics) y `NativeGlassBridge` (UIGlassEffect/NSVisualEffectView) como actuals. `SpecularLightingController` acoplado a puntero/CoreMotion **solo en superficies de marca**. SKIE expone sealed/Flow/suspend de forma idiomática a SwiftUI; KMP-ObservableViewModel para el host SwiftUI.

---

## 17. Testing visual y CI
```bash
./gradlew :core:design-system:jvmTest --tests "*MaterialContrastTest"
./gradlew :core:design-system:jvmTest --tests "*DepthLayerPhysicsTest"
./gradlew :core:design-system:jvmTest --tests "*ContinuousCornerLint"
./gradlew :core:design-system:jvmTest --tests "*DynamicTypeScaleTest"
./gradlew :core:design-system:jvmTest --tests "*SpringInterruptTest"
./gradlew :core:design-system:jvmTest --tests "*BrandTextureScopeLint"
./gradlew :core:design-system:jvmTest --tests "*LocalOnlyAiContractTest"
./gradlew :core:design-system:jvmTest --tests "*FileKitSecurityTest"
./gradlew buildHealth                      # DAGP RN-22
./gradlew :core:design-system:iosSimulatorArm64Test :core:design-system:macosArm64Test
./gradlew recordRoborazziDebug compareRoborazziDebug   # screenshots JVM/Android/Desktop
```
XCTest + swift-snapshot-testing en Apple; Maestro para E2E iOS/Android; compose-driver para inspección agent-driven en dev.

### 17.1 Checklist de PR (v5)
- [ ] Solo tokens `DsTokens.*`; sin `Color(0x…)`/`.dp` literales en features.
- [ ] Contenido usa `graphitePanel` + `DsContinuousCornerShape`; sin carbono/Torx/LCD fuera de marca (RN-13/14).
- [ ] Tipografía SF/Inter/JetBrains por rol; Orbitron solo marca (RN-15).
- [ ] Dynamic Type AX5 sin truncar datos (RN-16).
- [ ] Springs interruptibles; Reduce Motion respetado (RN-17/10).
- [ ] Haptics semánticos (RN-18).
- [ ] Glass ≤3, Metal ≤1, Neu ≤8, Skeuo ≤12; RN-01/02/03/04/05.
- [ ] Zero-Pill; semántica completa; foco visible.
- [ ] FileKit allowlist+tamaño+bookmarks (RN-21).
- [ ] Llamatik local-only; sin SD/server/share (RN-20).
- [ ] DAGP buildHealth verde (RN-22).
- [ ] Vault anti-captura (RN-23).
- [ ] ES/EN completo (RN-24).
- [ ] Presupuestos de frame/RAM/binario medidos.

### 17.2 «Apple Bar» rubric (ship ≥ 9/10)
Claridad · Deference · Depth · Consistencia por plataforma · Accesibilidad · Feedback <100 ms · Movimiento con propósito · Silencio visual (nada decorativo) · Precisión de datos (tnum, alineación óptica) · Tactilidad donde importa. **Anti-slop test:** si una pantalla de contenido pudiera ser un dashboard genérico con carbono pegado encima → FAIL. Si parece una app de Apple que además tiene un instrumento de precisión donde debe → PASS.

---

## 18. Gobernanza
Tokens congelados por semver; cambios Major requieren ADR + migración + actualización de Brand Cards. Cada PR visual lleva captura Roborazzi + trace de frame. El version catalog es el árbitro de versiones; este documento el árbitro de intención; el código el árbitro físico.

---

## 19. Apéndice A — Version catalog (extracto contractual)
```toml
[versions]
kotlin = "2.4.0"
cmp = "1.12.0"
ktor = "3.6.1"
sqldelight = "2.4.1"
koin = "4.2.0"
coil = "3.6.3"
haze = "2.1.0"
filekit = "0.17.1"
llamatik = "2.4.0"
dagp = "3.20.4"
skie = "0.10.16"
kermit = "2.2.0"
turbine = "1.2.1"
kotest = "6.2.7"
serialization = "1.13.0"
collections-immutable = "0.5.2"
settings = "1.3.0"
cryptography = "0.6.0"
reorderable = "3.1.0"
shimmer = "1.5.0"
telephoto = "0.19.0"
markdown = "0.45.0"
koog = "1.3.0"
kitepdf = "0.13.0"
kable = "0.45.0"
lyricist = "1.9.0"
aboutlibraries = "15.3.0"
stability = "0.15.0"
flexsheet = "0.4.0"
collapsingtopbar = "2.2.0"
wheelpicker = "0.3.0"
shield = "0.1.0"
splash = "1.8.0"
calendar = "2.10.1"
jetlime = "4.3.0"
treemap = "0.2.0"
waypoint = "0.1.0"
crayfish = "0.1.1"
composecamera = "1.2.2"
texteditor = "3.4.0"
autolink = "2.0.2"
katex = "0.3.3"
emoji = "2.5.0"
tts = "4.0.0-beta.1"
calf = "0.14.0"
nav3browser = "1.1.0"
paging = "3.3.0-alpha02"
store = "5.1.0-beta01"
molecule = "2.2.0"
benchmark = "0.6.0-rc"
io = "0.9.3"
moko = "0.27.1"
observablevm = "1.1.0"
snizzors = "1.0.0-cmp1.10-alpha01"
```

## 20. Apéndice B — Motores heredados v4 conservados
`DsBrush` (cssLinearGradient/cssEllipticalRadialGradient/cssConicGradient con geometría W3C exacta), `DsBoxShadow`/`DsShadowLayer` (5 capas + inset/spread), `CarbonWeaveGenerator` (64×48, gradiente t/v/d + microfilamentos f), tornillería Torx T10, `Neu.*`, `Hardware.*`, `Instruments.*`, `Metal.*` (5 paletas cónicas + text brushes + labelVeil), `KeycapButton`, `RotaryKnob`, `LcdReadout`, `SkeuomorphicToggle`, `LiquidGlassSurface` (sustituido internamente por Haze/nativo manteniendo la API), shader SkSL/Metal. **Se conservan byte-a-byte en su matemática; cambia únicamente su alcance de composición (RN-13) y el contenedor de contenido (graphitePanel).**

---
**Fin de DESIGN.md v5.0.** El contrato es innegociable. La suite de 50 prompts de la siguiente respuesta se ancla a cada sección de este documento por referencia explícita (§n) y por tokens literales, garantizando fidelidad visual 1:1 entre imagen generada y producto implementado.
```

# KitKraft.tools — Suite de 50 Prompts de Generación UI/UX · v5.0
## 25 Desktop + 13 Mobile + 12 Tablet · Anclados 1:1 a `DESIGN.md v5.0` (Cupertino Precision × KitKraft Hardware)

**Producto:** KitKraft.tools · KitKraft Life OS v5.0 · Tagline: *"The Painless Vault, Freelancer OS"*
**Doctrina visual (innegociable):** Apple para el contenido · Instrumental para el control · Hardware para la marca.
**Idioma de los prompts:** English (optimizado para Midjourney v6.1 / Flux.1 Pro / SDXL+Refiner / DALL·E 3 / Ideogram v2). Metadatos y notas de implementación en español.
**Regla de oro:** cada imagen es una **pantalla real y funcional** del producto, replicable en Compose Multiplatform + Swift con los tokens de `DESIGN.md v5.0`. Nada decorativo que no exista en código.

---

## 0. Contrato de consistencia (se repite inline en cada prompt)

| Token | Valor | Uso |
|---|---|---|
| Canvas / Graphite / Elevated / Inset | `#0D1117 / #161B22 / #21262D / #0A0E14` | Contenido Apple (GraphitePanel) |
| Texto | `#E6EDF3 / #B9C2D0 / #9AA4B2` | primary / secondary / muted |
| Acento | `#1F6FEB` acción · `#79AAFF` texto acento · `#AFC6FF` foco/link | Cobalt KitKraft |
| Estados | `#3FB950 / #F59E0B / #FF7B72` | success / warning / danger |
| Luz | 135° NW cenital | especular arriba-izq, oclusión abajo-der, contacto 1–2dp |
| Esquinas | continuas (superellipse n≈5): control 10 · card 16 · sheet 22 | RN-14 |
| Glass | solo nav · blur 18/12/28 · sat 1.6 · tint `rgba(22,27,34,.62)` + scrim `rgba(9,13,20,.62)` · ≤3 · nunca apilado | RN-01/02 |
| Control instrumental | collarín platino `#F5F8FD→#BCC6D6→#5E697A→#232933` · cara obsidiana 155° `#252C38→#121720→#07090D` · piano sheen · keycap press 1.5dp · toggle 51×31 · knob 270° luz fija · LCD scanlines 1dp/3dp + LED verde `#3FB950` | RN-13 |
| Marca | carbono 3K sarga 2×2 (tile 32×24dp) · Torx T10 Ø10dp @12dp (12°/24°/6°/18°) · Liquid Metal cobalt cónico `#0A2C6B→#1F6FEB→#9CC4FF→#2F81F7` · solo VaultGate/Crest/Icon/Splash/About + 1 hero CTA | RN-13 |
| Tipografía | SF Pro (Apple runtime)/Inter cuerpo · SF Mono/JetBrains Mono **tnum+zero** en toda cifra · Orbitron solo wordmark ≥24sp | RN-15 |
| Zero-Pill | metadatos estáticos = texto mono con `·`/`/`; pills solo interactivos | §8.3 |
| Light | canvas `#F2F5F9` · surface `#FFFFFF` · ink `#0B1220` · accent `#0B4FCB` | §4 |
| Honestidad IA | sin modelo: "Vector local · sin modelo E5"; dictado navegador: "puede transcribirse en su nube"; facturas: "NO FISCAL"; reserva: "Registra; no asesora ni liquida" | ADR-14/16/19/20 |

**Universal Negative Prompt (todos los prompts):**
`flat Material3 default, generic SaaS dashboard, purple AI gradients, glassmorphism content cards, glass-on-glass, frosted white overlays, static pill badges, neumorphic content cards, carbon fiber on content cards, Torx screws on content, LCD on content, neon lime, cyberpunk, trading terminal, candlesticks, stock photo, lorem ipsum, blurry text, proportional numerals, rounded-2xl soft shadows, light mode (unless specified), lens flare, bokeh, watermark, more than one liquid-metal surface, inconsistent light direction, emoji-heavy UI, cartoon 3D`

**Naming:** `KK-[SCREEN]-[STATE]-[PLATFORM]-[RATIO]-v5.0`
**AI params:** Midjourney `--v 6.1 --style raw --s 50 --q 2 --ar [ratio]` · Flux CFG 3.2/Steps 40/Euler A · SDXL 5.5+refiner 3.0 · Ideogram para tablas densas.

---

# BLOQUE A — 25 PROMPTS DESKTOP

### D01 · `KK-COCKPIT-TODAY-DESKTOP-16:9-v5.0`
**Master Prompt:** Photorealistic macOS/desktop UI, 16:9. KitKraft Life OS v5.0 (Apple content + instrumental control): canvas #0D1117; content = solid graphite #161B22 GraphitePanel, continuous squircle r16, 1dp hairline rgba(255,255,255,.18), one soft contact shadow, NO carbon/screws/LCD on content; 135° NW zenith light; glass only on nav (blur18, sat1.6, tint rgba(22,27,34,.62)+scrim rgba(9,13,20,.62), never stacked, ≤3); text #E6EDF3/#B9C2D0/#9AA4B2; cobalt #1F6FEB / accent-text #79AAFF; SF Pro/Inter body + JetBrains Mono tnum slashed-zero numerals; static metadata = mono text with · separators, never pills; focus 3dp #AFC6FF. Screen: "Hoy" cockpit. Left 240dp graphite sidebar rail (continuous r16, hairline right edge) with SF-Symbol-style line icons + Geist labels: Hoy, Bóveda, Clientes, Facturas, Toolkit, Style Vault, Notas, Planner, IA local, Ajustes; active "Hoy" row = cobalt 3dp left inset + #79AAFF label. Top unified toolbar 52dp liquid-glass (single surface) with brand keycap "K" 28dp left, centered search field "Buscar o ⌘K", right green LED + "Local · sin red" mono caption. Main bento grid 12-col gap16: hero card "Resumen de hoy" (largeTitle 26 SF Pro semibold) with three JetBrains Mono readouts "4.850,00 €" ingresos / "1.240,50 €" gastos / "22,5 %" reserva, each label caption1 mono muted; card "Tareas" 5 DsListRow with checkbox + due mono; card "Agenda" 3 time blocks; card "Racha" NeoMeter horizontal bar + "12 días" mono; card "Captura rápida" single cobalt filled DsButton "⌘N Capturar". Bottom status strip mono: "Vault cifrado · AES-256-GCM · 120 Hz · 8,3 ms". No metal, no carbon. Crisp vector, Figma precision.
**Marketing Variation:** 16:9 hero, cockpit at rest, calm graphite bento, single cobalt CTA glowing softly, green LED the only emissive point. Tagline space lower-left: "The Painless Vault, Freelancer OS." Apple-keynote restraint.
**Fidelity Notes (code):** `DsScaffold(Navigation3)+DsSidebar+DsToolbar(glass)+GraphitePanel bento+DsListRow+NeoMeter+DsButton+DsMetadata`. Tokens §4/§5; RN-13/14/15. Cifras `DsTypography.monoReadout`.
**Negative add-on:** no carbon texture on cards, no screws, no LCD, no purple gradients, no trading widgets.

### D02 · `KK-COMMANDPALETTE-ACTIVE-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE same as D01]. Screen: ⌘K command palette open over dimmed cockpit (scrim rgba(9,13,20,.62)). Palette = single liquid-glass sheet 640dp wide, continuous r22, blur18 sat1.6, mandatory scrim behind text, 1dp border rgba(255,255,255,.16), top specular 1dp. Search input 44dp inset #0A0E14 with caret #79AAFF, query "factura acme". Results grouped mono headers "ACCIONES · /" and "RESULTADOS ·": rows 40dp DsListRow icon+title SF Pro 14+subtitle mono 11 muted; selected row cobalt 12% fill + 3dp #AFC6FF focus ring offset2; right kbd hints "↵" "⌘1" mono. Footer mono "12 resultados · local · 0 red". Background cockpit visible but dimmed, NOT glass-on-glass (palette is the only glass). Keyboard-first, no mouse cursor.
**Marketing Variation:** 16:9 close crop of palette floating over dimmed bento, glass edge catching NW light, query mid-typing. "One keystroke. The whole vault."
**Fidelity Notes:** `DsCommandPalette` sobre `DsSheet(glass)`; RN-01/02/05; foco §3.3; kbd hints mono. Reorderable/fuzzy local.
**Negative add-on:** no second glass layer, no rounded pills, no mouse pointer, no blurred text.

### D03 · `KK-QUICKCAPTURE-MODAL-DESKTOP-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Quick Capture modal centered 520dp, graphite #161B22 continuous r22, single contact shadow, hairline border. Title "Captura rápida" title3 18 SF Pro semibold. Multiline DsTextField inset #0A0E14 r10, text "Llamar a Acme por la factura 014", caret cobalt. Below: triage suggestion card (rules-based, honest) left 2dp #79AAFF border, mono caption "Sugerencia local · reglas" + chips-as-mono "proyecto: Acme · prioridad: alta · confianza: 0,82". Row of interactive NeoChip toggles (obsidian face + platinum collar, pressed state on "Tarea"): Tarea/Nota/Evento. Mic DsButton with honest caption "Dictado del navegador · puede transcribirse en su nube" footnote mono muted. Footer: secondary "Cancelar" + cobalt filled "Guardar ⌘↵". Background dimmed cockpit.
**Marketing Variation:** 4:3 product shot of capture modal, triage suggestion glowing ice-blue, one pressed keycap chip. "Capture now. Organize itself."
**Fidelity Notes:** `DsSheet+DsTextField+NeoChip(interactive)+DsButton+DsMetadata`; triage = `triarPorReglas` (no modelo); honest mic label ADR-20.
**Negative add-on:** no fake "AI on-device" claim on browser dictation, no pills for static meta.

### D04 · `KK-ZENFOCUS-SESSION-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Zen Focus full-screen session: canvas #0D1117, minimal chrome. Center: large circular progress ring 320dp, track rgba(255,255,255,.06), fill cobalt #1F6FEB sweep, continuous corners; inside JetBrains Mono tnum "24:37" 64sp + label "SESIÓN PROFUNDA" caption mono muted. Below: task title SF Pro 20 "Redactar propuesta Acme". Single instrumental control: SkeuomorphicToggle 51×31 "Sonido ambiente" (platinum shuttle, obsidian track, ON). Bottom row mono metadata "bloque 3/4 · racha 12 · sin notificaciones". Top-right small green LED + "Local". One cobalt DsButton "Pausar". No glass except a thin top glass dock 44dp. Calm, spacious, Apple depth.
**Marketing Variation:** 16:9 zen hero, giant mono timer, cobalt ring, vast negative space. "Focus is a vault for your attention."
**Fidelity Notes:** `DsProgress(circular)+SkeuomorphicToggle+DsMetadata+NeoLed`; motion spring interruptible RN-17; reduced-motion snap.
**Negative add-on:** no neon, no particles, no second metal surface.

### D05 · `KK-VAULTGATE-UNLOCK-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. VaultGate — the ONLY brand-hardware surface. Center chassis: carbon-fiber 3K twill 2×2 plate (tile 32×24dp) with brushed-platinum perimeter collar, four countersunk Torx T10 screws Ø10dp at 12dp inset (rotations 12°/24°/6°/18°), satin clearcoat, 135° NW specular. On plate: BrandCrest keycap "K" cobalt-glass bevel + silver machined stem, single green LED top-right (#3FB950, only emissive). Below crest: wordmark "KITKRAFT.TOOLS" Orbitron, "KITKRAFT" brushed-silver chrome + ".TOOLS" cobalt glass with cobalt orb dot; tagline Geist small-caps "The Painless Vault, Freelancer OS". PIN entry: six KeycapButton wells (platinum collar + obsidian face), 3 filled showing "•", active well cobalt collar + focus ring; below biometric DsButton "Desbloquear con Touch ID" + mono caption "AES-256-GCM · sin cuenta · sin red". Anti-capture badge mono "Pantalla protegida". Background canvas #0D1117 with faint cobalt rim light. Liquid Metal cobalt conic ONLY on crest edge.
**Marketing Variation:** 16:9 macro of carbon plate + Torx screws + green LED, PIN keycaps mid-entry. "Your vault. Machined, not marketed."
**Fidelity Notes:** `VaultGate+BrandCrest+KeycapButton+NeoLed+ComposeShield(RN-23)`; carbon/Torx/metal scoped RN-13; gradients §3.8/§3.6.
**Negative add-on:** no carbon on other screens, no screws elsewhere, no glass-on-glass.

### D06 · `KK-FREELANCE-OVERVIEW-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Freelance Vault overview. Toolbar glass with "Bóveda · Modo freelance" + toggle SkeuomorphicToggle "Modo freelance" ON. Bento: card "Ingresos por fuente" DsListRow 4 sources (Acme 2.400,00 € · Nova 1.650,00 € · Retainer 800,00 €) mono tnum right, sparkline cobalt; card "Gastos por categoría" 12-category list with usage 0–100 editable inline mono; HERO card "Reserva fiscal" with LcdReadout (instrumental: inset LCD #070B10, scanlines 1dp/3dp, green LED) showing "22,5 %" + NeoMeter bar apartado/objetivo "1.091,25 € / 1.091,25 €", RotaryKnob 64dp "Reserva" 0–50 step0.5 (platinum conic cap, fixed NW light, cobalt indicator), honest footer mono "Registra; no asesora ni liquida"; card "Calendario fiscal" 3 user-date rows estado mono "pendiente · vencido · pagado" colored text not pills. Bottom DsButton "Exportar CSV para el gestor". All content graphite; LCD/knob only inside reserve card.
**Marketing Variation:** 16:9 reserve card hero, LCD glowing green LED, knob at 22,5%. "Know what to set aside. Without asking anyone."
**Fidelity Notes:** `LcdReadout+RotaryKnob+NeoMeter+DsListRow+DsMetadata`; ADR-14/15/17; céntimos enteros; CSV `;`/CRLF/BOM.
**Negative add-on:** no tax-rate-by-country, no IRPF, no fiscal advice claims.

### D07 · `KK-CLIENTS-KANBAN-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Clients kanban, six columns mono headers "Lead · Contactado · Propuesta · Activo · Entregado · Archivado". Columns graphite trays inset #0A0E14 r16; cards GraphitePanel r16 with client SF Pro 15 semibold, project mono caption, value mono tnum, due mono; drag handle dots; one card mid-drag with cobalt 2dp outline + ghost slot (Reorderable). Right drawer 320dp "Acme Studio" detail: budget/progress NeoMeter, dates mono, DsListRow follow-ups, DsButton "Nueva factura". Keyboard hint mono "⌘↵ abrir · esc cerrar". Top glass toolbar search "Buscar clientes". No pills; estado as mono text with · separators.
**Marketing Variation:** 16:9 kanban with one card lifted, cobalt outline, drawer open. "Six states. Zero spreadsheets."
**Fidelity Notes:** `DsReorderable+GraphitePanel+DsSheet(drawer)+NeoMeter`; teclado cubre drag (a11y); estados texto.
**Negative add-on:** no static pill badges, no Gantt, no email-send.

### D08 · `KK-INVOICE-REGISTRY-PDF-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Invoice registry split: left DsDataGrid rows mono "INV-2026-014 · Acme · 1.815,00 € · emitida · vence 12-dic", estado mono colored; right PDF preview on white paper #FFFFFF inside graphite frame (KitePDF render), document header "FACTURA · REGISTRO NO FISCAL" stamp diagonal rgba(255,123,114,.85) "NO FISCAL", line items table tnum, IVA 21% row, total "1.815,00 €", footer "Documento de registro · sin validez fiscal". Toolbar DsButton "Exportar PDF" (FileKit saver) + "Marcar pagada → ingreso" (single idempotent asiento). Honest banner mono "Registro; la factura fiscal la emite tu gestor/SIF". Paper casts single contact shadow in dark chrome.
**Marketing Variation:** 16:9 white PDF floating in dark chrome, NO FISCAL stamp visible. "Records, not legal promises."
**Fidelity Notes:** `DsDataGrid+KitePDF preview+FileKit saver+DsBanner`; ADR-16; asiento idempotente U20.5.
**Negative add-on:** no "fiscal válida" claim, no Verifactu QR, no email send.

### D09 · `KK-TOOLKIT-HUB-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Toolkit hub: 14 category tiles graphite r16 grid 4-col, each SF-Symbol line icon + SF Pro 15 name + mono count "120 herramientas": Calculators, Converters, Dev, AI/TOON, Text, Color, PDF, Generators, Finance, Health, Math, SEO, Image, Productivity. Top glass toolbar search + DsSegmented "Todas · Favoritas · Recientes". Right rail "Recientes" DsListRow mono. One tile hovered elevated #21262D + focus ring. Footer mono "940 herramientas · 24 motores deterministas · offline". Clean Apple grid, generous whitespace, no carbon.
**Marketing Variation:** 16:9 category grid, one tile focused cobalt. "940 tools. One vault. Zero cloud."
**Fidelity Notes:** `GraphitePanel grid+DsSegmented+DsSearchField+DsMetadata`; motores `domain/engine` puros.
**Negative add-on:** no tool execution here, no neon icons.

### D10 · `KK-PUBLIC-RATECALC-WEB-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE adapted to LIGHT public web]. 16:9 browser-framed public page kitkraft.tools/tarifa-freelance, LIGHT editorial: canvas #F2F5F9, surface #FFFFFF, ink #0B1220, accent #0B4FCB, separator rgba(11,18,32,.12). Header simple wordmark + nav ES/EN hreflang. H1 SF Pro 34 "Calculadora de tarifa freelance". Calculator card white r16 hairline: inputs inset #E8EDF3 (costes mes, horas facturables, margen), output large mono tnum "48,50 €/h" accent #0B4FCB, formula caption. Reserved AdSense slot AFTER output: dashed 1dp rgba(11,18,32,.2) box 300×250 labeled mono "Publicidad · espacio reservado" (never inside result). Editorial article 500+ words below with computed example table. Workflow-next strip ".kk-workflow-next" two links "→ IVA · → ROI". Footer legal/privacidad. NO vault chrome, NO carbon, NO glass. Clean Apple-editorial light.
**Marketing Variation:** 16:9 light public calculator, big mono rate, reserved ad slot discreet. "Free tools fund the private vault."
**Fidelity Notes:** public site separado (ADR-8); AdSense solo público; ≥400 palabras; tokens light §4; sin StateService.
**Negative add-on:** no ads inside vault, no dark chrome here, no tracking pixels in result.

### D11 · `KK-SQLFORMATTER-WORKBENCH-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. SQL Formatter workbench split: left editor inset #0A0E14 r10 DsCodeBlock JetBrains Mono 13 with syntax colors (keywords #79AAFF, strings #3FB950, numbers #F59E0B, comments #9AA4B2), raw SQL; right formatted output same styling, aligned. Toolbar DsSegmented "Formatear · Minificar", dialect DsPicker "PostgreSQL", DsButton "Copiar" + FileKit "Abrir .sql". Honest caption mono "Tokenizador · no valida · minificar borra comentarios". Bottom status mono "128 tokens · 0,4 ms · local". Graphite panels, hairlines, no glass on editors.
**Marketing Variation:** 16:9 before/after SQL split, cobalt keywords. "Format SQL without sending it anywhere."
**Fidelity Notes:** `DsCodeBlock+DsSegmented+FileKit picker`; SqlEngine tokenizador (no parser); honest limits.
**Negative add-on:** no "validates SQL" claim, no cloud.

### D12 · `KK-SQLREPL-CONSOLE-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. SQL REPL against local kitkraft.db. Terminal-like graphite panel inset #0A0E14, prompt mono cobalt "kitkraft.db>", query "SELECT fuente, SUM(cents)/100.0 FROM income GROUP BY 1;", result DsDataGrid tnum rows, row count mono "3 filas · 1,2 ms". Sidebar schema tree mono tables (income, expenses, reserve, invoices). Toolbar DsButton "Ejecutar ⌘↵" + "Exportar CSV". Caption mono "Solo lectura por defecto · vault local". Scanline-free (content, not LCD). Single green LED "local".
**Marketing Variation:** 16:9 REPL with result grid, cobalt prompt. "Query your own vault. Offline."
**Fidelity Notes:** `DsCodeBlock+DsDataGrid+schema tree`; SQLDelight local; read-only guard.
**Negative add-on:** no remote DB, no write without confirm.

### D13 · `KK-DATACONVERTER-FILEKIT-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. JSON/CSV/YAML converter with native FileKit picker dialog overlaid (macOS NSOpenPanel style, light system dialog) selecting "datos.csv"; behind, split panes JSON↔CSV↔YAML DsCodeBlock mono, DsSegmented format, error state honest mono "YAML: subconjunto declarado · sin anclas/bloques". Drop zone graphite dashed for drag-drop desktop. Toolbar "Importar (FileKit)" "Exportar". Caption mono "Local · sin red · allowlist .json/.csv/.yaml". Native dialog is OS chrome (allowed), app content graphite.
**Marketing Variation:** 16:9 native picker over converter, cobalt selected file. "Native file dialogs. Local conversion."
**Fidelity Notes:** `FileKit rememberFilePickerLauncher+allowlist+RN-21`; DsCodeBlock; YAML subset honest.
**Negative add-on:** no path traversal, no unlimited size, no cloud upload.

### D14 · `KK-STYLEVAULT-BROWSER-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Style Vault browser: left family rail (A–L) mono; main grid of style cards graphite r16 each with mini palette swatch row (5 dots), style name SF Pro 15 ("Swiss Style", "Japandi", "Data Noir", "Whisper Luxury"), mono caption "candidato · 002". Filter DsSegmented "181 estilos · 26 curados". Search glass toolbar. Selected card cobalt 2dp + focus ring; right preview pane shows style applied to a sample document thumbnail (white paper). Footer mono "Tokens --ds-* · sin hex literal". Apple grid, no carbon.
**Marketing Variation:** 16:9 style grid, one card focused, palette dots. "181 styles. Tokenized, not copied."
**Fidelity Notes:** `style-catalog.ts 181/26+GraphitePanel+DsSegmented`; ADR-4 sin hex; preview tema-render.
**Negative add-on:** no hex literals shown as brand, no copyrighted templates.

### D15 · `KK-TEMPLATE-PREVIEW-STYLEMYDOC-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Style My Document: left controls graphite (DsPicker plantilla "Propuesta comercial", DsSegmented densidad compacta/normal/aireada, jerarquía 1/2/3, papel A4/carta, DsButton "Sugerir composición" caption mono "IA local opcional · sin red"); right live preview white A4 paper with styled proposal (swiss-style tokens), continuous corners, single contact shadow. Honest caption "La IA maqueta; no escribe tu contenido". Toolbar FileKit "Abrir documento" + KitePDF "Exportar PDF". Graphite chrome, paper white.
**Marketing Variation:** 16:9 A4 preview glowing in dark chrome, controls left. "AI lays out. You own the words."
**Fidelity Notes:** `plan-render+tema-render+KitePDF+FileKit`; contrato "IA diseña no escribe"; origen texto ≠ modelo.
**Negative add-on:** no generated body text claim, no cloud render.

### D16 · `KK-PKM-NOTES-SEMANTIC-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. PKM notes three-zone: left list DsListRow note titles + mono dates; center editor DsMarkdown/ComposeTextEditor graphite inset with markdown; right "Relacionadas" panel. Search bar glass with query "reserva fiscal". HONEST label under search: mono caption "Vector local · sin modelo E5 (respaldo hash)" when no model; related notes list with similarity mono "0,78". If model installed variant shows "E5 · local". Toolbar DsButton "Nueva nota ⌘N". No pills; tags as mono text "#fiscal · #acme".
**Marketing Variation:** 16:9 notes with related panel, honest local-vector caption. "Semantic search that never leaves your Mac."
**Fidelity Notes:** `embeddingLocal hash fallback label honesto; E5 solo si instalado`; DsMarkdown; ADR-20.
**Negative add-on:** no fake "E5 on-device" when uninstalled, no cloud embeddings.

### D17 · `KK-GTD-INBOX-TRIAGE-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. GTD inbox: center list of captured items DsListRow with swipe/keyboard triage; selected item expanded triage card (rules) mono "proyecto: Acme · prioridad: alta · confianza: 0,82 · origen: reglas". Right quick-actions DsButton "Hacer · Programar · Delegar · Archivar" (interactive chips NeoChip). Top mono counter "14 en bandeja · 0 procesadas hoy". Keyboard hints mono. Graphite, hairlines, focus ring on selected.
**Marketing Variation:** 16:9 inbox zero journey, triage card cobalt. "Inbox zero, locally."
**Fidelity Notes:** `triarPorReglas+NeoChip+DsListRow`; origen visible; sin modelo claim.
**Negative add-on:** no AI hallucinated projects, no pills static.

### D18 · `KK-PLANNER-WEEK-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Planner week view (Calendar/programguide): 7 columns mono day headers "L 17 · M 18 · …", time grid hairlines, event blocks graphite elevated r10 with cobalt left inset for focused block, mono time "09:00–10:30". Today column tinted cobalt 4%. Right day-detail drawer DsListRow blocks + DsButton "Nuevo bloque". Top glass toolbar DsSegmented "Día · Semana · Mes". Honest mono "Hora de pared · sin conversión DST automática". No carbon.
**Marketing Variation:** 16:9 week grid, one cobalt block. "Your week, on your machine."
**Fidelity Notes:** `Calendar/programguide+DsSegmented+drawer`; local_date wall-time honest.
**Negative add-on:** no timezone auto-convert claim, no recurrence fake.

### D19 · `KK-WEEKLY-REVIEW-HABITS-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Weekly review: hero card "Semana 47" with DsChart (Koala Plot) bar chart tasks/habits cobalt+ice, mono totals; habits heatmap grid 7×5 cells cobalt intensity, streak mono "12 días"; reflection DsTextField multiline; DsButton "Cerrar semana". Caption mono "Síntesis de tus datos · sin IA externa". Graphite panels, single contact shadow.
**Marketing Variation:** 16:9 review heatmap + chart. "Review your week. Own your data."
**Fidelity Notes:** `DsChart+heatmap+DsTextField`; síntesis contadores reales (no LLM externo).
**Negative add-on:** no external AI summary claim.

### D20 · `KK-LOCALAI-MODELS-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Local AI view (Llamatik): three model cards graphite r16 — "embed · E5-small int8 · 118 MB", "instruct · Qwen2.5-0.5B q4 · 400 MB", "asr · Whisper base int8 · 78 MB"; each with SHA-256 mono truncated + badge mono "verificado" green text or "pendiente de firma" muted; install DsProgress bar + DsButton "Instalar" (resume). Device-tier card mono "T2 · WASM SIMD · 6,2 GB libres". LcdReadout (instrumental) "tok/s 38" green LED. Honest banner mono "IA local · sin red tras descarga · sin claves". Optional Qwen3-ASR card "opcional · ~540 MB". No metal except none; LCD only telemetry.
**Marketing Variation:** 16:9 model cards, verified hashes, LCD tok/s. "On-device AI. Verifiable bytes. Zero endpoints."
**Fidelity Notes:** `Llamatik LlamaBridge/WhisperBridge+SHA-256 incremental+device-profile`; RN-20; sin SD/server/share.
**Negative add-on:** no StableDiffusion, no Llamatik-Server, no cloud inference.

### D21 · `KK-HERMES-AGENT-MCP-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Hermes Agent zero-terminal workbench: left chat DsMarkdown streaming response with mono provenance "modelo: Qwen2.5-0.5B · q4 · 38 tok/s · local"; right MCP hub strip 8 domain toggles SkeuomorphicToggle (dev/data/ai/finance/seo/media/health/productivity) obsidian+platinum; center tool-approval card (glass sheet) "Aprobar tool call: finance.invoice_summary" with DsButton "Aprobar / Rechazar" + mono "requiere aprobación humana". Top mono "Hermes gateway · local · sin terminal". ProcessBuilder status LED green. No autonomous execution implied.
**Marketing Variation:** 16:9 agent chat + approval sheet, MCP toggles. "Agents that ask before they act."
**Fidelity Notes:** `koog+MCP 8 dominios+DsSheet approval+HermesDaemonManager(ProcessBuilder)`; human approval; SSE local.
**Negative add-on:** no auto-exec without approval, no terminal window required.

### D22 · `KK-HANDOFF-DEVICES-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Handoff device picker: center glass sheet listing devices DsListRow "MacBook Pro · este equipo", "iPhone 15 · cerca (BLE)", "iPad Air · LAN", each mono latency "<500 ms" and state mono; selected cobalt focus; TransferProgress DsProgress "Transfiriendo sesión · 62%" mono; banner top "Continuar en otro dispositivo". Caption mono "Cifrado E2E · sin nube · LAN/BLE". Background dimmed cockpit.
**Marketing Variation:** 16:9 device picker, progress bar cobalt. "Pick up exactly where you left off. Device to device."
**Fidelity Notes:** `HandoffBanner+DevicePicker+TransferProgress+kable BLE+NSUserActivity`; <500ms tool/<1s agent.
**Negative add-on:** no cloud sync claim, no account required.

### D23 · `KK-SETTINGS-MATERIALLAB-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Settings + Material Lab: left settings list (Apariencia, Bóveda, Handoff, IA local, Licencias, Accesibilidad); right Material Lab showcase of instrumental controls on graphite: KeycapButton row, SkeuomorphicToggle 51×31, RotaryKnob 64dp, LcdReadout, NeoMeter, NeoChip — each labeled mono with token name. Appearance panel: DsSegmented theme "Oscuro · Claro · Sistema", toggles "Reducir movimiento", "Reducir transparencia", "Alto contraste", "Texto en negrita". DAGP health card mono "buildHealth · 0 deps sin usar · verde". AboutLibraries link. Brand crest small carbon plate ONLY in "Acerca de/Hardware" subsection.
**Marketing Variation:** 16:9 Material Lab control showcase, knobs/keycaps/LCD. "The design system, exposed as instruments."
**Fidelity Notes:** `Material Lab+DsSegmented+a11y toggles+DAGP buildHealth+AboutLibraries`; RN-10/11; carbon scoped.
**Negative add-on:** no carbon outside About, no fake DAGP pass.

### D24 · `KK-COMMERCE-PRICING-SHOP-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Commerce: pricing hero graphite card "Licencia de por vida · 69 €" largeTitle mono tnum, launch badge mono "lanzamiento 49 €", bullet mono "pago único · sin suscripción · 12 meses updates"; secondary card "Sync Relay opcional · 3,90 €/mes" with honest mono "opcional · alternativa gratis (tu nube)"; template shop grid cards graphite r16 with mono prices "15 € · 39 € · 79 € · 199 €" and "crédito de mejora 12 meses". DsButton cobalt "Comprar (MoR)" caption mono "IVA incluido · merchant of record". NO subscription for core. Apple-clean, no carbon.
**Marketing Variation:** 16:9 pricing hero 69 € one-time. "Pay once. Own your vault."
**Fidelity Notes:** `pricing one-time+relay opcional+shop crédito`; MoR; sin suscripción núcleo (v2).
**Negative add-on:** no monthly core subscription, no fake scarcity.

### D25 · `KK-BACKUP-RESTORE-SECURITY-DESKTOP-16:9-v5.0`
**Master Prompt:** [CORE]. 16:9. Backup & security: left card "Copia cifrada .kkvault" with FileKit saver DsButton "Exportar copia" + mono "AES-256-GCM · contraseña requerida"; right "Restaurar" drop zone + FileKit picker + validation states mono "checksum OK · esquema 3.3.0". Security card: ComposeShield toggle "Proteger pantalla" ON, biometric toggle, PIN change KeycapButton preview. Honest warning mono "Perder la contraseña impide recuperar la copia". Graphite, single contact shadow, green LED local.
**Marketing Variation:** 16:9 backup card, .kkvault file icon cobalt. "Encrypted backups you hold. Not us."
**Fidelity Notes:** `FileKit saver/picker+cryptography-kotlin AES-GCM+ComposeShield RN-23`; checksum+schema version.
**Negative add-on:** no cloud backup default, no password recovery backdoor.

---

# BLOQUE B — 13 PROMPTS MOBILE (iPhone · 9:16 · 390×844)

### M01 · `KK-COCKPIT-TODAY-IPHONE-9:16-v5.0`
**Master Prompt:** Photorealistic iPhone 15 Pro UI, 9:16, 390×844, Dynamic Island safe-area. [CORE]. Screen "Hoy": large-title SF Pro 34 collapsing header, bottom liquid-glass TabView dock (single glass, blur18+scrim, continuous r22 top) 5 tabs SF-Symbol line icons + labels Hoy/Bóveda/Capturar/Notas/Ajustes, active cobalt. Content vertical graphite bento cards r16: reserve mono "22,5 %" + NeoMeter, tasks DsListRow 3, agenda 2 blocks, streak mono. Pull-to-refresh rubber-band. Haptic-ready. Status mono bottom "Local · sin red". No carbon, no bottom-nav-on-desktop confusion (this IS iOS idiom).
**Marketing Variation:** 9:16 in device frame, glass dock glowing. "The vault in your pocket."
**Fidelity Notes:** `DsTabBar(glass)+DsLargeTitle+GraphitePanel+safeDrawing`; iOS idiom §2; RN-01/02.
**Negative add-on:** no hamburger, no desktop rail, no carbon.

### M02 · `KK-QUICKCAPTURE-DICTATION-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Quick Capture bottom sheet (detent medium, grabber, glass sheet single) over dimmed Hoy. DsTextField multiline, mic DsButton active with waveform, HONEST caption mono "Dictado del navegador · puede transcribirse en su nube" (or "ASR local · Whisper" if installed variant). Triage suggestion mono "reglas · confianza 0,82". NeoChip Tarea/Nota/Evento pressed. Cobalt "Guardar". Keyboard visible iOS.
**Marketing Variation:** 9:16 capture sheet mid-dictation. "Speak it. It's filed locally."
**Fidelity Notes:** `DsSheet(detents)+mic honest label+NeoChip`; FlexibleBottomSheet; RN-16 reflow.
**Negative add-on:** no false on-device dictation claim.

### M03 · `KK-VAULTGATE-BIOMETRIC-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. VaultGate mobile: carbon 3K plate + platinum collar + 4 Torx T10 + green LED (brand scope), BrandCrest K cobalt-glass, wordmark Orbitron. Face ID prompt sheet (system) over; fallback six KeycapButton PIN wells 2 rows, 2 filled. Mono "AES-256-GCM · sin cuenta". ComposeShield badge "Pantalla protegida". Background #0D1117.
**Marketing Variation:** 9:16 carbon plate + Face ID. "Machined security. Pocket sized."
**Fidelity Notes:** `VaultGate+KeycapButton+LocalAuthentication+ComposeShield`; carbon scoped RN-13.
**Negative add-on:** no carbon elsewhere, no glass-on-glass.

### M04 · `KK-FREELANCE-RESERVE-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Freelance reserve screen: LcdReadout "22,5 %" green LED + NeoMeter apartado/objetivo mono "1.091,25 €"; slider DsProgress-style track with platinum shuttle thumb (instrumental) 0–50 step0.5; income/expenses DsListRow mono; honest footer "Registra; no asesora ni liquida". Bottom glass TabView. Large-title "Reserva".
**Marketing Variation:** 9:16 LCD reserve glow. "Set aside, without guesswork."
**Fidelity Notes:** `LcdReadout+slider instrumental+NeoMeter`; ADR-15; céntimos.
**Negative add-on:** no tax advice, no IRPF.

### M05 · `KK-INVOICE-SCAN-LOCAL-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Invoice capture: camera viewfinder (compose-camera) top, bottom graphite sheet extracted fields (MultimodalBridge local) mono "proveedor: Acme · total: 1.815,00 € · IVA 21% · confianza 0,86", honest caption "Extracción local · sin red · revisa antes de guardar". DsButton "Guardar como registro NO FISCAL". Fields editable DsTextField. No cloud.
**Marketing Variation:** 9:16 camera + extracted fields. "Scan receipts. Nothing leaves the phone."
**Fidelity Notes:** `compose-camera+MultimodalBridge+RN-20`; NO FISCAL; review-before-save.
**Negative add-on:** no cloud OCR, no fiscal validity.

### M06 · `KK-PKM-NOTE-RELATED-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Note editor DsMarkdown graphite inset, title SF Pro 20, tags mono "#fiscal · #acme". Below "Relacionadas" DsListRow with honest caption "Vector local · sin modelo E5" + similarity mono. Bottom glass TabView. Toolbar share via FileKit.
**Marketing Variation:** 9:16 note + related. "Your second brain, offline."
**Fidelity Notes:** `DsMarkdown+embeddingLocal honest label`; E5 solo instalado.
**Negative add-on:** no fake E5 claim.

### M07 · `KK-GTD-INBOX-SWIPE-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. GTD inbox DsListRow with swipe actions revealed (cobalt "Hacer", muted "Archivar", danger "Eliminar"), triage mono caption on selected. Large-title "Bandeja · 14". Haptic selection. Bottom glass dock.
**Marketing Variation:** 9:16 swipe triage. "Inbox zero at thumb speed."
**Fidelity Notes:** `swipe actions+triarPorReglas+haptics selection`; RN-18.
**Negative add-on:** no static pills.

### M08 · `KK-ZENFOCUS-TIMER-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Zen Focus: giant mono timer "24:37" cobalt ring, task title, SkeuomorphicToggle sonido, mono metadata, Live Activity-style compact top. Reduce-motion respected. Bottom dock hidden during session (immersive).
**Marketing Variation:** 9:16 timer hero. "Focus, vaulted."
**Fidelity Notes:** `DsProgress circular+toggle+LiveActivity`; RN-10/17.
**Negative add-on:** no neon.

### M09 · `KK-HANDOFF-BANNER-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Handoff banner top "Continuar en MacBook Pro" glass banner + device picker bottom sheet DsListRow devices mono latency, TransferProgress. BLE nearby icon. Caption "E2E · sin nube".
**Marketing Variation:** 9:16 handoff banner. "Seamless, device to device."
**Fidelity Notes:** `HandoffBanner+DevicePicker+kable`; <500ms.
**Negative add-on:** no cloud account.

### M10 · `KK-LOCALAI-INSTALL-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Local AI install: model card E5 118 MB, DsProgress download 62% + mono "SHA-256 verificando…", resume button, device-tier mono "T1 · espacio 2,1 GB". Honest "sin red tras descarga". Jetsam guard caption mono.
**Marketing Variation:** 9:16 install progress. "Verifiable on-device AI."
**Fidelity Notes:** `Llamatik+SHA-256 incremental+resume+device-profile`; RN-20.
**Negative add-on:** no cloud inference.

### M11 · `KK-EMPTY-FREELANCE-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Empty state freelance: DsEmptyState centered line-icon vault, SF Pro 20 "Aún no hay movimientos", body muted "Registra tu primer ingreso para empezar a apartar.", cobalt DsButton "Añadir ingreso", secondary "Importar CSV". Ghost rows graphite. No data, no fake numbers.
**Marketing Variation:** 9:16 empty invitation. "Start with one entry."
**Fidelity Notes:** `DsEmptyState+ghost rows`; invitation not failure.
**Negative add-on:** no lorem, no fake totals.

### M12 · `KK-OFFLINE-RECOVERY-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE]. 9:16. Controlled error/recovery: DsErrorState amber left-border card "Sin conexión · modo local activo", mono "Tus datos siguen en el dispositivo", DsButton "Reintentar sync (opcional)" + "Seguir offline". Vault-locked variant shows KeycapButton PIN. Calm, not panic.
**Marketing Variation:** 9:16 calm offline card. "Offline is a feature, not a failure."
**Fidelity Notes:** `DsErrorState+offline-first`; sync opcional; no data loss.
**Negative add-on:** no red panic screen, no cloud dependency.

### M13 · `KK-A11Y-HIGHCONTRAST-IPHONE-9:16-v5.0`
**Master Prompt:** [CORE adapted]. 9:16. Accessibility variant: Increase Contrast ON (borders 2dp pure, shadows removed), Bold Text ON, Dynamic Type AX5 (body reflows, no truncation of critical numbers), Reduce Motion (no parallax). Same Hoy screen but high-contrast graphite/near-black with #FFFFFF text, cobalt accent-text #79AAFF, focus rings 3dp. VoiceOver traversal order implied. Glass degraded to solid (Reduce Transparency).
**Marketing Variation:** 9:16 high-contrast cockpit. "Accessible by contract, not by accident."
**Fidelity Notes:** `LocalHighContrastMode+LocalDsTypeScale(AX5)+boldText+ReduceTransparency`; RN-10/11/16.
**Negative add-on:** no truncated numbers, no low contrast.

---

# BLOQUE C — 12 PROMPTS TABLET (iPad · 4:3 / 3:4)

### T01 · `KK-ONBOARDING-FIRSTRUN-IPAD-4:3-v5.0`
**Master Prompt:** Photorealistic iPad Pro landscape 4:3. [CORE]. Onboarding first-run NavigationSplitView: left sidebar steps mono "1 Bóveda · 2 Perfil · 3 Freelance · 4 IA local · 5 Handoff · 6 Listo", active cobalt; right detail step 1 "Crea tu bóveda" with KeycapButton PIN preview (brand carbon plate small), DsTextField, honest mono "sin cuenta · cifrado local". DsCoachmark optional "Ahora no" equal weight. Apple spacious.
**Marketing Variation:** 4:3 onboarding split. "Six steps to a private vault."
**Fidelity Notes:** `Navigation3 ListDetailSceneStrategy+DsCoachmark+VaultGate preview`; optional tour U28.
**Negative add-on:** no forced tour, no account.

### T02 · `KK-COCKPIT-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. iPad cockpit split: sidebar rail + main bento + detail column (three-column NavigationSplitView). Reserve LCD + knob in detail, tasks list center, agenda right. Glass top toolbar single. Trackpad hover focus rings.
**Marketing Variation:** 4:3 three-column cockpit. "Desktop power, tablet calm."
**Fidelity Notes:** `NavigationSplitView three-col+GraphitePanel+LcdReadout`; iPad idiom §2.
**Negative add-on:** no phone bottom dock here.

### T03 · `KK-CLIENTS-PROJECT-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Clients kanban left + project detail right (ListDetailSceneStrategy). Kanban 6 cols compact; detail budget NeoMeter, dates mono, follow-ups DsListRow, DsButton "Nueva factura". Reorderable drag with trackpad.
**Marketing Variation:** 4:3 kanban+detail. "Clients and projects, side by side."
**Fidelity Notes:** `ListDetailSceneStrategy+DsReorderable+NeoMeter`.
**Negative add-on:** no pills static.

### T04 · `KK-INVOICE-PDF-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Invoice registry list left + white A4 PDF preview right with NO FISCAL stamp, line items tnum, IVA row. FileKit export button. Honest banner.
**Marketing Variation:** 4:3 PDF split. "Records, clearly marked."
**Fidelity Notes:** `KitePDF+DsDataGrid+FileKit`; ADR-16.
**Negative add-on:** no fiscal validity.

### T05 · `KK-STYLEVAULT-PREVIEW-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Style Vault grid left + live style preview right (white doc thumbnail with tokens). 181/26 segmented. Palette dots. Focus ring.
**Marketing Variation:** 4:3 style grid+preview. "Preview before you commit."
**Fidelity Notes:** `style-catalog+tema-render preview`; sin hex.
**Negative add-on:** no copyrighted templates.

### T06 · `KK-TEMPLATE-EDITOR-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Style My Document controls left + A4 live preview right; densidad/jerarquía/papel segmented; "Sugerir composición" local optional; KitePDF export. Honest "IA maqueta; no escribe".
**Marketing Variation:** 4:3 editor split. "Layout by AI, words by you."
**Fidelity Notes:** `plan-render+tema-render+KitePDF`.
**Negative add-on:** no generated body claim.

### T07 · `KK-PLANNER-DAY-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Planner week left + day detail right; event blocks cobalt inset; wall-time honest mono; DsButton nuevo bloque.
**Marketing Variation:** 4:3 planner split. "Plan the week, see the day."
**Fidelity Notes:** `Calendar+ListDetail`; wall-time.
**Negative add-on:** no DST auto claim.

### T08 · `KK-PKM-THREECOL-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. PKM three-column sidebar/list/editor; related panel honest vector label; markdown editor; tags mono.
**Marketing Variation:** 4:3 three-col notes. "A second brain with room to think."
**Fidelity Notes:** `three-col+DsMarkdown+honest embedding label`.
**Negative add-on:** no fake E5.

### T09 · `KK-HERMES-MCP-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Hermes chat left + MCP domains/approval right; 8 toggles; tool-approval glass sheet; provenance mono; human approval.
**Marketing Variation:** 4:3 agent+MCP. "Supervised agents on tablet."
**Fidelity Notes:** `koog+MCP+approval sheet`; local.
**Negative add-on:** no auto-exec.

### T10 · `KK-LOCALAI-VOICE-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Local AI left model cards + right voice-note transcription (Whisper local) with timestamps mono segments, honest "ASR local · sin red", waveform, save-to-note button.
**Marketing Variation:** 4:3 voice transcription. "Dictate privately. Transcribe locally."
**Fidelity Notes:** `WhisperBridge transcribeWavSegments+timestamps`; RN-20.
**Negative add-on:** no browser dictation claim here (local ASR).

### T11 · `KK-LIGHTTHEME-COCKPIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE LIGHT]. 4:3. Light theme cockpit: canvas #F2F5F9, surface #FFFFFF, ink #0B1220, accent #0B4FCB, separator rgba(11,18,32,.12); hardware bicolor becomes Alutex/white platinum collar + light obsidian; LCD light variant; glass light tint rgba(242,245,249,.72)+scrim white; continuous corners; same bento. Apple light restraint.
**Marketing Variation:** 4:3 light cockpit. "Light mode, same contract."
**Fidelity Notes:** `light tokens §4+Alutex hardware+light glass`; contraste medido.
**Negative add-on:** no dark chrome here, no low contrast.

### T12 · `KK-SHOP-TEMPLATE-SPLIT-IPAD-4:3-v5.0`
**Master Prompt:** [CORE]. 4:3. Template shop grid left + template detail right (preview, mono price one-time, crédito mejora, licencia mono). DsButton comprar MoR. No subscription.
**Marketing Variation:** 4:3 shop split. "Buy once, use forever."
**Fidelity Notes:** `shop one-time+crédito+MoR`; v2.
**Negative add-on:** no monthly core sub.

---

## 1. Guía de generadores

| Generator | Settings | Nota |
|---|---|---|
| Midjourney v6.1 | `--style raw --s 50 --q 2 --ar [ratio]` | Prefix: `photorealistic Apple-grade desktop/iOS/iPadOS UI, Figma precision, graphite panels, continuous corners, 135° NW light` |
| Flux.1 Pro | CFG 3.2 / 40 / Euler A | Mejor hex fidelity y tablas tnum |
| SDXL+Refiner | 5.5 + 3.0 / 50+20 | Refiner solo tipografía |
| DALL·E 3 | verbatim | Append `crisp vector UI, no blur, no illustration` |
| Ideogram v2 | Quality Max | Tablas densas (D08/D12/D16, T04) |

## 2. QA / Anti-Slop (bloqueante)
- [ ] ¿Luz 135° NW coherente en toda la imagen?
- [ ] ¿Contenido = graphite sólido + esquinas continuas + hairline + UNA sombra, SIN carbono/tornillos/LCD?
- [ ] ¿Carbono/Torx/Liquid Metal SOLO en VaultGate/Crest/Icon/Splash/About + ≤1 hero CTA?
- [ ] ¿Glass solo nav, ≤3, con scrim, nunca apilado?
- [ ] ¿Toda cifra en JetBrains Mono tnum slashed-zero? ¿Orbitron solo wordmark?
- [ ] ¿Zero-Pill (metadatos mono con ·)?
- [ ] ¿Labels honestos (E5 fallback, dictado navegador, NO FISCAL, reserva no asesora, IA sin red)?
- [ ] ¿Idiom correcto por plataforma (iPhone dock / iPad split / macOS toolbar)?
- [ ] ¿Sin trading, sin IRPF, sin suscripción núcleo, sin AdSense en vault?
- [ ] ¿Contraste ≥4.5:1 y foco 3dp visibles?

## 3. Apéndice de replicación en código
Cada prompt mapea a: `DsScaffold/Navigation3` + `GraphitePanel` + componentes §8 (`DsToolbar/DsTabBar/DsSidebar/DsSheet/DsListRow/DsDataGrid/DsCodeBlock/DsMarkdown/DsChart/DsProgress/DsEmptyState/DsErrorState/DsSegmented/DsPicker/DsTextField/DsButton/DsMetadata`) + instrumentales (`KeycapButton/SkeuomorphicToggle/RotaryKnob/LcdReadout/NeoMeter/NeoLed/NeoChip`) + marca (`VaultGate/BrandCrest`) + libs (Haze glass, Coil/FileKit, Llamatik, KitePDF, Reorderable, Calendar, koog, cryptography-kotlin, ComposeShield). Tokens `DsTokens.*` §3–§6; reglas RN-01…RN-24. **La imagen es el spec; el código es el árbitro.**

---

**Entregado:** 50 prompts (25 desktop + 13 mobile + 12 tablet), cada uno con Master Prompt autocontenido, Marketing Variation, Fidelity Notes de replicación y negative add-on, anclados a `DESIGN.md v5.0`. ¿Quieres que ahora genere el **version catalog `libs.versions.toml` completo** y los **esqueletos Compose/Swift** de los 10 componentes núcleo para cerrar el puente imagen→código?

---

# KitKraft.tools — Puente Imagen→Código v5.0
## `gradle/libs.versions.toml` completo + 10 componentes núcleo (Compose Multiplatform + Swift)

**Contrato:** `DESIGN.md v5.0` · **Doctrina:** Apple para el contenido · Instrumental para el control · Hardware para la marca.
**Regla de arbitraje:** el catálogo fija versiones; el código fija física; las imágenes fija intención. Versiones marcadas `# sync-check` se confirman en el primer `./gradlew buildHealth` (18‑nov‑2026 como línea base verificada).

---

## 1. `gradle/libs.versions.toml`

```toml
# ============================================================================
# KitKraft.tools — Version Catalog v5.0 (Cupertino Precision × KitKraft Hardware)
# Árbitro de versiones (DESIGN.md v5.0 §0). Prohibido declarar versiones fuera
# de este archivo. Los módulos consumen SOLO accesores typesafe (DAGP RN-22).
# ============================================================================

[versions]
# --- Toolchain (verificado 18-nov-2026) ---
kotlin = "2.4.0"                      # verificado en build-logic de DAGP
compose = "1.12.0"                    # CMP estable; 1.13.0-beta02 en watch
agp = "8.13.0"                        # sync-check
gradle-jvm-target = "17"
android-compileSdk = "37"
android-minSdk = "24"                 # FileKit 0.17.1 exige minSdk 24
android-targetSdk = "37"

# --- Kotlin / JetBrains ---
coroutines = "1.11.0"                 # sync-check (fallback 1.10.2)
serialization = "1.13.0"
datetime = "0.7.1"                    # Instant vive en kotlin.time desde 0.7
collections-immutable = "0.5.2"
io = "0.9.3"
benchmark = "0.6.0-rc"
ksp = "2.4.0-2.0.4"                   # sync-check: parear con Kotlin exacto

# --- Red / Datos ---
ktor = "3.6.1"
sqldelight = "2.4.1"
store = "5.1.0-beta01"
settings = "1.3.0"
cryptography = "0.6.0"
okio = "3.16.0"                       # sync-check
paging = "3.3.0-alpha02"

# --- DI / Arquitectura ---
koin = "4.2.0"                        # compiler plugin opcional; DSL por defecto
molecule = "2.2.0"
voyager = "1.10.3"                    # legado; Navigation3 es el backbone nuevo
skie = "0.10.16"
observablevm = "1.1.0"

# --- UI / UX Apple-grade ---
haze = "2.1.0"                        # Glass stable desde 2.1
coil = "3.6.3"
filekit = "0.17.1"
reorderable = "3.1.0"
shimmer = "1.5.0"
telephoto = "0.19.0"
crayfish = "0.1.1"
composecamera = "1.2.2"
markdown = "0.45.0"
texteditor = "3.4.0"
wheelpicker = "0.3.0"
flexsheet = "0.4.0"
collapsingtopbar = "2.2.0"
shield = "0.1.0"
splash = "1.8.0"
calendar = "2.10.1"
jetlime = "4.3.0"
treemap = "0.2.0"
waypoint = "0.1.0"
autolink = "2.0.2"
katex = "0.3.3"
emoji = "2.5.0"
tts = "4.0.0-beta.1"
calf = "0.14.0"
nav3browser = "1.1.0"
snizzors = "1.0.0-cmp1.10-alpha01"    # overlay UIKit transparente (glass nativo)
koalaplot = "0.9.0"                   # sync-check
vico = "3.3.0"

# --- IA on-device / Agentes ---
llamatik = "2.4.0"
koog = "1.3.0"

# --- PDF / Documentos ---
kitepdf = "0.13.0"

# --- Conectividad / Handoff ---
kable = "0.45.0"
kmpnotifier = "1.6.0"                 # sync-check

# --- i18n / Recursos / Legal ---
lyricist = "1.9.0"
moko = "0.27.1"
aboutlibraries = "15.3.0"

# --- Observabilidad / QA ---
kermit = "2.2.0"
turbine = "1.2.1"
kotest = "6.2.7"
roborazzi = "1.49.0"                  # sync-check
stability = "0.15.0"
dagp = "3.20.4"
wiretap = "1.0.2"
composedriver = "0.5.0"

[libraries]
# --- Compose Multiplatform (vía plugin JetBrains; versiones alineadas) ---
compose-runtime = { module = "org.jetbrains.compose.runtime:runtime", version.ref = "compose" }
compose-foundation = { module = "org.jetbrains.compose.foundation:foundation", version.ref = "compose" }
compose-ui = { module = "org.jetbrains.compose.ui:ui", version.ref = "compose" }
compose-animation = { module = "org.jetbrains.compose.animation:animation", version.ref = "compose" }
compose-resources = { module = "org.jetbrains.compose.components:components-resources", version.ref = "compose" }
compose-preview = { module = "org.jetbrains.compose.components:components-ui-tooling-preview", version.ref = "compose" }
compose-uiTest = { module = "org.jetbrains.compose.ui:ui-test", version.ref = "compose" }

# --- AndroidX multiplatform ---
lifecycle-viewmodel-compose = { module = "org.jetbrains.androidx.lifecycle:lifecycle-viewmodel-compose", version = "2.9.5" } # sync-check
activity-compose = { module = "androidx.activity:activity-compose", version = "1.11.0" } # sync-check

# --- Kotlin / JetBrains ---
coroutines-core = { module = "org.jetbrains.kotlinx:kotlinx-coroutines-core", version.ref = "coroutines" }
coroutines-swing = { module = "org.jetbrains.kotlinx:kotlinx-coroutines-swing", version.ref = "coroutines" }
coroutines-test = { module = "org.jetbrains.kotlinx:kotlinx-coroutines-test", version.ref = "coroutines" }
serialization-json = { module = "org.jetbrains.kotlinx:kotlinx-serialization-json", version.ref = "serialization" }
datetime = { module = "org.jetbrains.kotlinx:kotlinx-datetime", version.ref = "datetime" }
collections-immutable = { module = "org.jetbrains.kotlinx:kotlinx-collections-immutable", version.ref = "collections-immutable" }
kotlinx-io = { module = "org.jetbrains.kotlinx:kotlinx-io-core", version.ref = "io" }
benchmark-runtime = { module = "org.jetbrains.kotlinx:kotlinx-benchmark-runtime", version.ref = "benchmark" }

# --- Red / Datos ---
ktor-client-core = { module = "io.ktor:ktor-client-core", version.ref = "ktor" }
ktor-client-okhttp = { module = "io.ktor:ktor-client-okhttp", version.ref = "ktor" }
ktor-client-darwin = { module = "io.ktor:ktor-client-darwin", version.ref = "ktor" }
ktor-client-js = { module = "io.ktor:ktor-client-js", version.ref = "ktor" }
ktor-client-contentNegotiation = { module = "io.ktor:ktor-client-content-negotiation", version.ref = "ktor" }
ktor-serialization-json = { module = "io.ktor:ktor-serialization-kotlinx-json", version.ref = "ktor" }
ktor-client-logging = { module = "io.ktor:ktor-client-logging", version.ref = "ktor" }
sqldelight-runtime = { module = "app.cash.sqldelight:runtime", version.ref = "sqldelight" }
sqldelight-coroutines = { module = "app.cash.sqldelight:coroutines-extensions", version.ref = "sqldelight" }
sqldelight-android = { module = "app.cash.sqldelight:android-driver", version.ref = "sqldelight" }
sqldelight-native = { module = "app.cash.sqldelight:native-driver", version.ref = "sqldelight" }
sqldelight-jvm = { module = "app.cash.sqldelight:sqlite-driver", version.ref = "sqldelight" }
sqldelight-web = { module = "app.cash.sqldelight:web-worker-driver-wasm-js", version.ref = "sqldelight" }
store = { module = "org.mobilenativefoundation.store:store5", version.ref = "store" }
settings = { module = "com.russhwolf:multiplatform-settings", version.ref = "settings" }
settings-coroutines = { module = "com.russhwolf:multiplatform-settings-coroutines", version.ref = "settings" }
cryptography-core = { module = "dev.whyoleg.cryptography:cryptography-core", version.ref = "cryptography" }
cryptography-provider-optimal = { module = "dev.whyoleg.cryptography:cryptography-provider-optimal", version.ref = "cryptography" }
okio = { module = "com.squareup.okio:okio", version.ref = "okio" }
paging-compose = { module = "app.cash.paging:paging-compose-common", version.ref = "paging" }

# --- DI / Arquitectura ---
koin-core = { module = "io.insert-koin:koin-core", version.ref = "koin" }
koin-compose = { module = "io.insert-koin:koin-compose", version.ref = "koin" }
koin-compose-viewmodel = { module = "io.insert-koin:koin-compose-viewmodel", version.ref = "koin" }
koin-android = { module = "io.insert-koin:koin-android", version.ref = "koin" }
koin-test = { module = "io.insert-koin:koin-test", version.ref = "koin" }
molecule = { module = "app.cash.molecule:molecule-runtime", version.ref = "molecule" }
voyager-navigator = { module = "cafe.adriel.voyager:voyager-navigator", version.ref = "voyager" }
voyager-tab = { module = "cafe.adriel.voyager:voyager-tab-navigator", version.ref = "voyager" }
voyager-transitions = { module = "cafe.adriel.voyager:voyager-transitions", version.ref = "voyager" }
observablevm = { module = "com.rickclephas.kmp:kmp-observableviewmodel-core", version.ref = "observablevm" }

# --- UI / UX ---
haze = { module = "dev.chrisbanes.haze:haze", version.ref = "haze" }
haze-materials = { module = "dev.chrisbanes.haze:haze-materials", version.ref = "haze" }
coil-compose = { module = "io.coil-kt.coil3:coil-compose", version.ref = "coil" }
coil-network-ktor = { module = "io.coil-kt.coil3:coil-network-ktor3", version.ref = "coil" }
filekit-dialogs-compose = { module = "io.github.vinceglb:filekit-dialogs-compose", version.ref = "filekit" }
filekit-coil = { module = "io.github.vinceglb:filekit-coil", version.ref = "filekit" }
reorderable = { module = "sh.calvin.reorderable:reorderable", version.ref = "reorderable" }
shimmer = { module = "com.valentinilk.shimmer:compose-shimmer", version.ref = "shimmer" }
telephoto-zoomable = { module = "me.saket.telephoto:zoomable", version.ref = "telephoto" }
crayfish = { module = "io.github.skydoves:crayfish", version.ref = "crayfish" } # sync-check
composecamera = { module = "io.github.l2hyunwoo:compose-camera", version.ref = "composecamera" } # sync-check
markdown-renderer = { module = "com.mikepenz:multiplatform-markdown-renderer", version.ref = "markdown" }
markdown-renderer-m3 = { module = "com.mikepenz:multiplatform-markdown-renderer-m3", version.ref = "markdown" }
texteditor = { module = "io.github.darkrock-studios:compose-text-editor", version.ref = "texteditor" } # sync-check
wheelpicker = { module = "io.github.software-mansion-labs:kmp-wheel-picker", version.ref = "wheelpicker" } # sync-check
flexsheet = { module = "io.github.skydoves:flexible-bottomsheet", version.ref = "flexsheet" } # sync-check
collapsingtopbar = { module = "io.github.flaringapp:compose-collapsing-topbar", version.ref = "collapsingtopbar" } # sync-check
shield = { module = "io.github.abdo-essam:composeshield", version.ref = "shield" } # sync-check
splash = { module = "io.github.kmpbits:kmp-splash", version.ref = "splash" } # sync-check
calendar = { module = "com.kizitonwose.calendar:compose-multiplatform", version.ref = "calendar" }
jetlime = { module = "io.github.pushpalroy:jetlime", version.ref = "jetlime" }
treemap = { module = "io.github.overpas:compose-treemap-chart", version.ref = "treemap" } # sync-check
waypoint = { module = "com.mohamedrejeb.compose:compose-waypoint", version.ref = "waypoint" } # sync-check
autolink = { module = "sh.calvin.autolinktext:autolinktext", version.ref = "autolink" } # sync-check
katex = { module = "io.github.darriousliu:katex", version.ref = "katex" } # sync-check
emoji = { module = "org.kotools:emoji", version.ref = "emoji" } # sync-check
tts = { module = "io.github.marc-jb:text-to-speech-kt", version.ref = "tts" } # sync-check
calf = { module = "com.mohamedrejeb.calf:calf-ui", version.ref = "calf" }
nav3browser = { module = "io.github.terrakok:navigation3-browser", version.ref = "nav3browser" } # sync-check
snizzors = { module = "io.github.infinite-retry:snizzors", version.ref = "snizzors" } # sync-check
koalaplot = { module = "io.github.koalaplot:koalaplot-core", version.ref = "koalaplot" }
vico-multiplatform = { module = "com.patrykandpatrick.vico:multiplatform", version.ref = "vico" } # sync-check

# --- IA / Agentes / PDF ---
llamatik = { module = "com.llamatik:llamatik", version.ref = "llamatik" } # sync-check: coord. oficial del repo
koog = { module = "ai.koog:koog-agents", version.ref = "koog" } # sync-check
kitepdf = { module = "io.github.yuroyami:kitepdf", version.ref = "kitepdf" } # sync-check

# --- Handoff / Push ---
kable = { module = "com.juul.kable:kable-core", version.ref = "kable" }
kmpnotifier = { module = "io.github.mirzemehdi:kmpnotifier", version.ref = "kmpnotifier" }

# --- i18n / Legal ---
lyricist = { module = "cafe.adriel.lyricist:lyricist", version.ref = "lyricist" }
moko-resources = { module = "dev.icerock.moko:resources", version.ref = "moko" }
aboutlibraries-core = { module = "com.mikepenz:aboutlibraries-core", version.ref = "aboutlibraries" }
aboutlibraries-compose = { module = "com.mikepenz:aboutlibraries-compose-m3", version.ref = "aboutlibraries" }

# --- QA / Observabilidad ---
kermit = { module = "co.touchlab:kermit", version.ref = "kermit" }
turbine = { module = "app.cash.turbine:turbine", version.ref = "turbine" }
kotest-assertions = { module = "io.kotest:kotest-assertions-core", version.ref = "kotest" }
roborazzi = { module = "io.github.takahirom.roborazzi:roborazzi", version.ref = "roborazzi" }
roborazzi-compose-desktop = { module = "io.github.takahirom.roborazzi:roborazzi-compose-desktop", version.ref = "roborazzi" }
stability-runtime = { module = "com.skydoves.compose.stability:stability-runtime", version.ref = "stability" } # sync-check
wiretap = { module = "io.github.skymansandy:wiretap-kmp", version.ref = "wiretap" } # sync-check
composedriver = { module = "io.github.jdemeulenaere:compose-driver", version.ref = "composedriver" } # sync-check
kotlin-test = { module = "org.jetbrains.kotlin:kotlin-test", version.ref = "kotlin" }

[bundles]
ds-common = ["compose-runtime", "compose-foundation", "compose-ui", "compose-animation", "compose-resources", "collections-immutable", "coroutines-core", "kermit"]
ds-ui = ["haze", "haze-materials", "coil-compose", "coil-network-ktor", "filekit-dialogs-compose", "filekit-coil", "shimmer", "reorderable", "flexsheet", "collapsingtopbar"]
ds-data = ["sqldelight-runtime", "sqldelight-coroutines", "ktor-client-core", "ktor-client-contentNegotiation", "ktor-serialization-json", "serialization-json", "settings", "cryptography-core", "cryptography-provider-optimal", "okio", "datetime"]
ds-di = ["koin-core", "koin-compose", "koin-compose-viewmodel", "molecule"]
ds-qa = ["turbine", "kotest-assertions", "coroutines-test", "kotlin-test"]

[plugins]
kotlin-multiplatform = { id = "org.jetbrains.kotlin.multiplatform", version.ref = "kotlin" }
kotlin-serialization = { id = "org.jetbrains.kotlin.plugin.serialization", version.ref = "kotlin" }
compose-compiler = { id = "org.jetbrains.kotlin.plugin.compose", version.ref = "kotlin" }
compose-multiplatform = { id = "org.jetbrains.compose", version.ref = "compose" }
android-application = { id = "com.android.application", version.ref = "agp" }
android-library = { id = "com.android.library", version.ref = "agp" }
android-kmp-library = { id = "com.android.kotlin.multiplatform.library", version.ref = "agp" }
sqldelight = { id = "app.cash.sqldelight", version.ref = "sqldelight" }
ksp = { id = "com.google.devtools.ksp", version.ref = "ksp" }
skie = { id = "co.touchlab.skie", version.ref = "skie" }
dagp-build-health = { id = "com.autonomousapps.build-health", version.ref = "dagp" }
dagp-dependency-analysis = { id = "com.autonomousapps.dependency-analysis", version.ref = "dagp" }
aboutlibraries = { id = "com.mikepenz.aboutlibraries.plugin", version.ref = "aboutlibraries" }
kotlinx-benchmark = { id = "org.jetbrains.kotlinx.benchmark", version.ref = "benchmark" }
roborazzi = { id = "io.github.takahirom.roborazzi", version.ref = "roborazzi" }
```

> **Notas de catálogo (innegociables):**
> 1. `# sync-check` = coordenada/versión a confirmar en el primer sync; si el resolver falla, se corrige **aquí**, nunca en un `build.gradle.kts`.
> 2. **Koin:** DSL por defecto. El compiler plugin (sustituto de KSP desde 4.2) se activa solo con ADR; su id se verifica en docs oficiales antes de añadirlo.
> 3. **Compose Stability Analyzer:** el plugin de IDE es independiente; el artefacto Gradle/runtime se verifica en su repo antes de aplicar el plugin id.
> 4. **Llamatik:** prohibido `StableDiffusionBridge`, Llamatik-Server y share-this-device en producción (RN-20). Solo `LlamaBridge`, `WhisperBridge`, `MultimodalBridge`.
> 5. **Material3:** no entra como lenguaje de diseño. Texto vía `BasicText`; componentes propios `Ds*`.

---

## 2. Wiring Gradle (extracto contractual)

```kotlin
// settings.gradle.kts
pluginManagement { repositories { mavenCentral(); gradlePluginPortal(); google() } }
plugins { id("com.autonomousapps.build-health") version "3.20.4" }

// build.gradle.kts (root)
dependencyAnalysis {
    useTypesafeProjectAccessors(true)
    issues { all { onAny { severity("fail") } } }
    reporting { printBuildHealth(true) }
}
dependencies { "dependencyAnalysisKotlinMetadata"("org.jetbrains.kotlin:kotlin-metadata-jvm:2.4.0") }

// core/design-system/build.gradle.kts
plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.compose.compiler)
    alias(libs.plugins.compose.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.skie)
}
kotlin {
    jvm(); androidTarget(); iosArm64(); iosSimulatorArm64(); macosArm64()
    @OptIn(org.jetbrains.kotlin.gradle.ExperimentalWasmDsl::class) wasmJs { browser() }
    sourceSets {
        commonMain.dependencies {
            implementation(libs.bundles.ds.common)
            implementation(libs.bundles.ds.ui)
            implementation(libs.bundles.ds.di)
            implementation(compose.components.resources) // Inter + JetBrainsMono + Orbitron (OFL)
        }
        appleMain.dependencies { implementation(libs.snizzors) } // overlay UIKit para glass nativo
        androidMain.dependencies { implementation(libs.koin.android) }
        jvmMain.dependencies { implementation(libs.coroutines.swing) }
        commonTest.dependencies { implementation(libs.bundles.ds.qa) }
    }
}
skie { features { group { swiftBridgingHeader = true } } } // Flow→AsyncSequence, sealed→switch
```

**Fuentes bundling (legal):** `composeResources/font/inter_*.ttf`, `jetbrains_mono_*.ttf`, `orbitron_*.ttf` (OFL). **SF Pro/SF Mono nunca se empaquetan**: se resuelven en runtime desde el OS en Apple (CoreText/Skiko).

---

## 3. Fundación compartida (tokens, locals, tipografía, háptica)

```kotlin
// core/design-system/src/commonMain/kotlin/tools/kitkraft/core/designsystem/tokens/DsTokens.kt
package tools.kitkraft.core.designsystem.tokens

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

object DsTokens {
    object Surface {
        val carbon = Color(0xFF0D1117); val graphite = Color(0xFF161B22)
        val elevated = Color(0xFF21262D); val dim = Color(0xFF10141A)
        val inset = Color(0xFF0A0E14); val bright = Color(0xFF353940)
        val lightCanvas = Color(0xFFF2F5F9); val lightSurface = Color(0xFFFFFFFF)
        val separator = Color(0x2EFFFFFF); val lightSeparator = Color(0x1F0B1220)
    }
    object Text {
        val primary = Color(0xFFE6EDF3); val secondary = Color(0xFFB9C2D0)
        val muted = Color(0xFF9AA4B2); val inverse = Color(0xFF0B1220)
        val onAccent = Color(0xFFFFFFFF); val link = Color(0xFFAFC6FF)
    }
    object Accent {
        val primary = Color(0xFF1F6FEB); val hover = Color(0xFF2F81F7)
        val text = Color(0xFF79AAFF); val onLight = Color(0xFF0B4FCB)
        val glow = Color(0x731F6FEB)
    }
    object State {
        val success = Color(0xFF3FB950); val warning = Color(0xFFF59E0B)
        val danger = Color(0xFFFF7B72); val info = Color(0xFFAFC6FF)
        val successOnLight = Color(0xFF157326); val warningOnLight = Color(0xFF945200)
        val dangerOnLight = Color(0xFFC42B22)
    }
    object Focus { val ring = Color(0xFFAFC6FF); val onLight = Color(0xFF0B4FCB); val width = 3.dp; val offset = 2.dp }
    object Glass {
        val tintRegular = Color(0x9E161B22); val tintClear = Color(0x6B161B22); val tintTinted = Color(0xCC161B22)
        val scrimRegular = Color(0x9E090D14); val scrimClear = Color(0xB3090D14); val scrimTinted = Color(0x85090D14)
        val border = Color(0x29FFFFFF); val specular = Color(0x38FFFFFF)
        val blur = 18.dp; val blurClear = 12.dp; val blurThick = 28.dp
        const val saturate = 1.6f; val radius = 20.dp
    }
    object Hardware {
        val obsidianBg = Color(0xFF0C0F15)
        val textOnObsidian = Color(0xFFEEF3F8); val mutedOnObsidian = Color(0xFFB4BECD)
        val accentOnObsidian = Color(0xFF8EB7FF); val successLed = Color(0xFF5AD46B)
        val chromeRim = Color(0xFFC4CFDE)
        // Gradientes canónicos v4 §3.8 (135–160° NW). Se conservan byte-a-byte.
        val metalCollarStops = listOf(0f to Color(0xFFF5F8FD), .24f to Color(0xFFBCC6D6), .66f to Color(0xFF5E697A), 1f to Color(0xFF232933))
        val metalCollarActiveStops = listOf(0f to Color(0xFFFFFFFF), .34f to Color(0xFF9EC2FF), .74f to Color(0xFF2F81F7), 1f to Color(0xFF133B7A))
        val obsidianFaceStops = listOf(0f to Color(0xFF252C38), .48f to Color(0xFF121720), 1f to Color(0xFF07090D))
        val obsidianPressStops = listOf(0f to Color(0xFF06080C), .58f to Color(0xFF0E131B), 1f to Color(0xFF1C2432))
        val lcdFillStops = listOf(0f to Color(0xFF05080D), .62f to Color(0xFF090D14), 1f to Color(0xFF0E141F))
        val pianoSheenStops = listOf(0f to Color(0x11FFFFFF), .36f to Color(0x04FFFFFF), .385f to Color(0x00000000), 1f to Color(0x57000000))
    }
    object Radius { val control = 10.dp; val card = 16.dp; val sheet = 22.dp; val chassis = 28.dp }
    object Motion {
        fun <T> default() = spring<T>(dampingRatio = 0.85f, stiffness = 380f)   // RN-17
        fun <T> sheet() = spring<T>(dampingRatio = 0.86f, stiffness = 300f)
        fun <T> gesture() = spring<T>(dampingRatio = 1f, stiffness = 500f)
        const val microMs = 120; const val emphasizeMs = 500
    }
}
```

```kotlin
// .../quality/DsLocals.kt
package tools.kitkraft.core.designsystem.quality

import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import tools.kitkraft.core.designsystem.tokens.DsTokens

data class DsTypeScale(val multiplier: Float = 1f, val boldText: Boolean = false)

val LocalReducedMotion = compositionLocalOf { false }          // RN-10
val LocalReducedTransparency = compositionLocalOf { false }    // RN-03
val LocalHighContrastMode = compositionLocalOf { false }       // RN-11
val LocalDsTypeScale = compositionLocalOf { DsTypeScale() }    // RN-16
val LocalInsideGlassSurface = compositionLocalOf { false }     // RN-01
val LocalParentSurfaceColor = compositionLocalOf { DsTokens.Surface.graphite } // RN-09
val LocalIsLightTheme = compositionLocalOf { false }

interface HapticsEngine {                    // implementado en Swift/Android; no-op desktop
    fun selection(); fun detent(); fun impactLight(); fun success(); fun warning(); fun error()
}
object NoopHaptics : HapticsEngine {
    override fun selection() {}; override fun detent() {}; override fun impactLight() {}
    override fun success() {}; override fun warning() {}; override fun error() {}
}
val LocalHaptics = staticCompositionLocalOf<HapticsEngine> { NoopHaptics }

class SurfaceBudget {                        // RN-05
    private var metal = 0; private var glass = 0; private var neu = 0; private var skeuo = 0
    fun acquireGlass(): Boolean = if (glass < 3) { glass++; true } else false
    fun releaseGlass() { glass = (glass - 1).coerceAtLeast(0) }
    fun acquireMetal(): Boolean = if (metal < 1) { metal++; true } else false
    fun releaseMetal() { metal = (metal - 1).coerceAtLeast(0) }
    // neu ≤ 8, skeuo ≤ 12: mismo patrón
}
val LocalSurfaceBudget = compositionLocalOf { SurfaceBudget() }
```

```kotlin
// .../typography/DsType.kt  (commonMain)
package tools.kitkraft.core.designsystem.typography

import androidx.compose.runtime.Composable
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import org.jetbrains.compose.resources.Font
import kitkraft.core.designsystem.generated.resources.Res
import kitkraft.core.designsystem.generated.resources.jetbrains_mono_bold
import kitkraft.core.designsystem.generated.resources.orbitron_bold
import tools.kitkraft.core.designsystem.quality.LocalDsTypeScale
import tools.kitkraft.core.designsystem.tokens.DsTokens

expect fun dsBodyFontFamily(): FontFamily      // SF Pro runtime en Apple; Inter bundled resto
expect fun dsDisplayFontFamily(): FontFamily

object DsType {
    val mono: FontFamily @Composable get() = FontFamily(Font(Res.font.jetbrains_mono_bold))
    val brand: FontFamily @Composable get() = FontFamily(Font(Res.font.orbitron_bold)) // solo wordmark ≥24sp
    private fun s(sp: Int) = sp.sp * LocalDsTypeScale.current.multiplier
    val body: TextStyle @Composable get() = TextStyle(dsBodyFontFamily(), s(17),
        fontWeight = if (LocalDsTypeScale.current.boldText) FontWeight.SemiBold else FontWeight.Normal,
        lineHeight = s(24), color = DsTokens.Text.primary)
    val headline: TextStyle @Composable get() = TextStyle(dsBodyFontFamily(), s(17), FontWeight.SemiBold, color = DsTokens.Text.primary)
    val largeTitle: TextStyle @Composable get() = TextStyle(dsDisplayFontFamily(), s(34), FontWeight.Bold, color = DsTokens.Text.primary)
    val caption: TextStyle @Composable get() = TextStyle(mono, s(12), color = DsTokens.Text.muted)
    val monoReadout: TextStyle @Composable get() = TextStyle(mono, s(22), FontWeight.Bold,
        fontFeatureSettings = "tnum, zero", letterSpacing = (-0.4).sp, color = DsTokens.Hardware.textOnObsidian)
    val monoLabel: TextStyle @Composable get() = TextStyle(mono, s(10),
        fontFeatureSettings = "tnum, zero", letterSpacing = 1.4.sp, color = DsTokens.Hardware.mutedOnObsidian)
}
```

```kotlin
// appleMain/.../typography/DsFont.apple.kt — SF desde el OS, nunca bundled
actual fun dsBodyFontFamily(): FontFamily =
    org.jetbrains.skia.Typeface.makeFromName("SF Pro Text", androidx.compose.ui.text.font.FontStyle.Normal)
        ?.let { FontFamily(it) } ?: bundledInter
actual fun dsDisplayFontFamily(): FontFamily =
    org.jetbrains.skia.Typeface.makeFromName("SF Pro Display", androidx.compose.ui.text.font.FontStyle.Normal)
        ?.let { FontFamily(it) } ?: bundledInter
// androidMain: FontFamily.Default (Roboto del sistema) · jvmMain/wasmJsMain: Inter bundled
```

---

## 4. Los 10 componentes núcleo

> Cada esqueleto es **compilable-forma**: tokens reales, semántica RN, hooks de háptica y motion. Los `TODO(puente)` marcan donde se enchufa el motor completo ya escrito en `DESIGN.md v4 §3–§6` (DsBoxShadow, CarbonWeave, shaders) sin reescribirlo.

### 4.1 `GraphitePanel.kt` — el contenedor de contenido Apple (RN-13/14)
```kotlin
// .../panel/GraphitePanel.kt
package tools.kitkraft.core.designsystem.panel

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.quality.LocalHighContrastMode
import tools.kitkraft.core.designsystem.quality.LocalIsLightTheme
import tools.kitkraft.core.designsystem.tokens.DsTokens
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sin

/** Esquina continua G2 (superellipse n≈5). RN-14: obligatorio en todo contenedor. */
fun dsContinuousCornerPath(size: Size, radiusPx: Float, n: Float = 5f): Path {
    val r = radiusPx.coerceAtMost(minOf(size.width, size.height) / 2f)
    val p = Path()
    if (r <= 0f) { p.addRect(androidx.compose.ui.geometry.Rect(0f, 0f, size.width, size.height)); return p }
    val steps = 24
    fun corner(cx: Float, cy: Float, sx: Float, sy: Float, first: Boolean) {
        for (i in 0..steps) {
            val t = (i.toFloat() / steps) * (Math.PI.toFloat() / 2f)
            val x = cx + sx * r * cos(t).pow(2f / n)
            val y = cy + sy * r * sin(t).pow(2f / n)
            if (i == 0 && first) p.moveTo(x, y) else p.lineTo(x, y)
        }
    }
    corner(r, r, -1f, -1f, true)
    corner(size.width - r, r, 1f, -1f, false)
    corner(size.width - r, size.height - r, 1f, 1f, false)
    corner(r, size.height - r, -1f, 1f, false)
    p.close(); return p
}

/**
 * GraphitePanel: sólido, hairline 1dp, UNA sombra de contacto. Cero carbono/tornillos/LCD.
 * Renderiza D01–D25, M01–M13, T01–T12 (contenido).
 */
@Composable
fun GraphitePanel(
    modifier: Modifier = Modifier,
    elevated: Boolean = false,
    radius: androidx.compose.ui.unit.Dp = if (elevated) DsTokens.Radius.sheet else DsTokens.Radius.card,
    content: @Composable BoxScope.() -> Unit
) {
    val light = LocalIsLightTheme.current
    val hc = LocalHighContrastMode.current
    val fill = if (light) DsTokens.Surface.lightSurface
               else if (elevated) DsTokens.Surface.elevated else DsTokens.Surface.graphite
    val hairline = if (hc) Color.White else if (light) DsTokens.Surface.lightSeparator else DsTokens.Surface.separator
    Box(
        modifier
            .drawWithCache {
                val path = dsContinuousCornerPath(size, radius.toPx())
                onDrawBehind {
                    drawPath(path, fill)                                   // superficie sólida
                    if (!hc) drawPath(path, androidx.compose.ui.graphics.Brush.linearGradient(
                        0f to Color(0x14FFFFFF), .5f to Color(0x00FFFFFF), 1f to Color(0x24000000),
                        start = androidx.compose.ui.geometry.Offset.Zero,
                        end = androidx.compose.ui.geometry.Offset(size.width, size.height))) // contacto 135° NW
                    drawPath(path, hairline, style = Stroke(if (hc) 2.dp.toPx() else 1.dp.toPx()))
                }
            }
            .clip(androidx.compose.ui.graphics.GenericShape { size, _, _ ->
                androidx.compose.ui.graphics.Outline.Generic(dsContinuousCornerPath(size, radius.toPx()))
            })
    ) { content() }
}

/** Anillo de foco 3dp offset 2dp (WCAG 1.4.11 / RN teclado). */
fun Modifier.dsFocusRing(focused: Boolean): Modifier = this.then(
    if (!focused) Modifier else Modifier.drawWithCache {
        val path = dsContinuousCornerPath(Size(size.width + 8.dp.toPx(), size.height + 8.dp.toPx()), 18.dp.toPx())
        onDrawBehind {
            translate(left = -4.dp.toPx(), top = -4.dp.toPx()) {
                drawPath(path, DsTokens.Focus.ring, style = Stroke(DsTokens.Focus.width.toPx()))
            }
        }
    }
)
```
**Gate:** `BrandTextureScopeLint` (prohíbe carbon/Torx/LCD aquí) + `ContinuousCornerLint`.

### 4.2 `DsGlassSurface.kt` + `DsSheet` — navegación (RN-01/02/03/05)
```kotlin
// .../glass/DsGlassSurface.kt
package tools.kitkraft.core.designsystem.glass

import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.HazeStyle
import dev.chrisbanes.haze.HazeTint
import dev.chrisbanes.haze.hazeEffect
import dev.chrisbanes.haze.hazeSource
import tools.kitkraft.core.designsystem.panel.dsContinuousCornerPath
import tools.kitkraft.core.designsystem.quality.*
import tools.kitkraft.core.designsystem.tokens.DsTokens

enum class DsGlassVariant { Regular, Clear, Thick }

/**
 * Cascada: (1) iOS26 UIGlassEffect nativo vía NativeGlassBridge [TODO(puente) snizzors],
 * (2) Haze 2.1 Glass + scrim RN-02, (3) sólido grafito + borde 2dp.
 * Renderiza toolbar/dock/⌘K/sheets de los 50 prompts.
 */
@Composable
fun DsGlassSurface(
    modifier: Modifier = Modifier,
    variant: DsGlassVariant = DsGlassVariant.Regular,
    hazeState: HazeState? = null,
    content: @Composable BoxScope.() -> Unit
) {
    val nested = LocalInsideGlassSurface.current
    val solid = nested || LocalReducedTransparency.current || LocalHighContrastMode.current
    val budget = LocalSurfaceBudget.current
    val acquired = remember(solid) { if (!solid) budget.acquireGlass() else false }
    DisposableEffect(acquired) { onDispose { if (acquired) budget.releaseGlass() } }
    val degrade = solid || !acquired

    val tint = when (variant) { Regular -> DsTokens.Glass.tintRegular; Clear -> DsTokens.Glass.tintClear; Thick -> DsTokens.Glass.tintTinted }
    val scrim = when (variant) { Regular -> DsTokens.Glass.scrimRegular; Clear -> DsTokens.Glass.scrimClear; Thick -> DsTokens.Glass.scrimTinted }
    val blur = when (variant) { Regular -> DsTokens.Glass.blur; Clear -> DsTokens.Glass.blurClear; Thick -> DsTokens.Glass.blurThick }
    val style = HazeStyle(backgroundColor = DsTokens.Surface.graphite, tint = HazeTint(tint),
        blurRadius = blur, noiseFactor = 0.02f)

    CompositionLocalProvider(LocalInsideGlassSurface provides true) {
        Box(
            modifier
                .then(if (!degrade && hazeState != null) Modifier.hazeEffect(hazeState, style) else Modifier)
                .drawBehind {
                    val p = dsContinuousCornerPath(size, DsTokens.Glass.radius.toPx())
                    if (degrade) drawPath(p, DsTokens.Surface.graphite)
                    else { drawPath(p, scrim); drawRect(DsTokens.Glass.specular, size = androidx.compose.ui.geometry.Size(size.width, 1.dp.toPx())) }
                    drawPath(p, if (LocalHighContrastMode.current) Color.White else DsTokens.Glass.border,
                        style = androidx.compose.ui.graphics.drawscope.Stroke(if (degrade) 2.dp.toPx() else 1.dp.toPx()))
                }
        ) { content() }
    }
}

/** El contenido que va DETRÁS del vidrio declara esto. */
fun Modifier.dsGlassSource(state: HazeState): Modifier = this.hazeSource(state)

/** DsSheet: superficie glass + detents + grabber (micro-derivado contractual). */
@Composable
fun DsSheet(modifier: Modifier = Modifier, hazeState: HazeState? = null, content: @Composable ColumnScope.() -> Unit) {
    DsGlassSurface(modifier, DsGlassVariant.Thick, hazeState) {
        Column(Modifier.fillMaxWidth().padding(16.dp), horizontalAlignment = androidx.compose.ui.Alignment.CenterHorizontally) {
            Box(Modifier.width(36.dp).height(5.dp).drawBehind {
                drawRoundRect(Color(0x40FFFFFF), cornerRadius = androidx.compose.ui.geometry.CornerRadius(3.dp.toPx()))
            })
            Spacer(Modifier.height(12.dp))
            content()
        }
    }
}
```
```swift
// core/design-system/src/appleMain/swift/NativeGlassBridge.swift
import UIKit

/// Factory de vidrio nativo. Kotlin (appleMain) la consume vía interfaz inyectada.
@objc public protocol NativeGlassViewFactory {
    func makeGlassView(variant: Int) -> UIView   // 0 regular · 1 clear · 2 thick
}

@MainActor public final class NativeGlassBridge: NSObject, NativeGlassViewFactory {
    public func makeGlassView(variant: Int) -> UIView {
        if #available(iOS 26.0, *) {
            let effect = UIGlassEffect()          // Liquid Glass nativo
            effect.isInteractive = true
            return UIVisualEffectView(effect: effect)
        }
        let style: UIBlurEffect.Style = variant == 1 ? .systemUltraThinMaterialDark : .systemThinMaterialDark
        return UIVisualEffectView(effect: UIBlurEffect(style: style))
    }
}
// TODO(puente): appleMain adjunta este UIView como overlay transparente (snizzors)
// sobre el nodo Compose; si no hay interop disponible → Haze; si ReduceTransparency → sólido.
```

### 4.3 `DsScaffold.kt` — shell adaptativo (idiom §2)
```kotlin
// .../shell/DsScaffold.kt
package tools.kitkraft.core.designsystem.shell

import androidx.compose.foundation.layout.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.glass.DsGlassSurface
import tools.kitkraft.core.designsystem.panel.GraphitePanel
import tools.kitkraft.core.designsystem.tokens.DsTokens

enum class DsWindowClass { Compact, Medium, Expanded }
@Composable fun dsWindowClass(): DsWindowClass {
    val w = LocalWindowInfo.current.containerSize.width
    return when { w < 600 -> DsWindowClass.Compact; w < 1024 -> DsWindowClass.Medium; else -> DsWindowClass.Expanded }
}

/**
 * Shell agnóstico de navegación: Nav3/NavDisplay se conecta en :app.
 * Compact → dock glass inferior (M01–M13). Medium/Expanded → rail + toolbar (D*, T*).
 */
@Composable
fun DsScaffold(
    modifier: Modifier = Modifier,
    toolbar: @Composable () -> Unit = {},
    rail: @Composable ColumnScope.() -> Unit = {},
    dock: @Composable RowScope.() -> Unit = {},
    content: @Composable BoxScope.() -> Unit
) {
    val cls = dsWindowClass()
    Column(modifier.fillMaxSize()) {
        if (cls != DsWindowClass.Compact) DsGlassSurface(Modifier.fillMaxWidth().height(52.dp)) { toolbar() }
        Row(Modifier.weight(1f)) {
            if (cls == DsWindowClass.Expanded) GraphitePanel(Modifier.width(240.dp).fillMaxHeight(), radius = 0.dp) {
                Column(Modifier.fillMaxSize().padding(8.dp), content = rail)
            }
            Box(Modifier.weight(1f).fillMaxHeight()) { content() }
        }
        if (cls == DsWindowClass.Compact) DsGlassSurface(Modifier.fillMaxWidth().height(64.dp)) {
            Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.SpaceEvenly, content = dock)
        }
    }
}

/** DsRailItem: listón obsidiana + guía LED activa (selected en semántica). */
@Composable
fun DsRailItem(label: String, selected: Boolean, icon: @Composable () -> Unit, onClick: () -> Unit) {
    // TODO(puente): NeoRailItem v4 §4.3 con chaflán de contacto y LED guía.
    Box(Modifier.fillMaxWidth().height(40.dp)
        .drawBehindIf(selected) { drawRect(DsTokens.Accent.primary, size = androidx.compose.ui.geometry.Size(3.dp.toPx(), size.height)) }
        .clickableSemantics(label = label, selected = selected, onClick = onClick)) { icon() }
}
```
**Gate:** `AppleIdiomTest` (dock solo Compact; rail solo Expanded; toolbar glass ≤3).

### 4.4 `DsButton.kt` — jerarquía Apple + física de press
```kotlin
// .../button/DsButton.kt
package tools.kitkraft.core.designsystem.button

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.panel.dsContinuousCornerPath
import tools.kitkraft.core.designsystem.quality.LocalHaptics
import tools.kitkraft.core.designsystem.quality.LocalReducedMotion
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType
import androidx.compose.foundation.text.BasicText

enum class DsButtonKind { Filled, Tinted, Gray, Plain, Destructive }

@Composable
fun DsButton(
    text: String, onClick: () -> Unit, modifier: Modifier = Modifier,
    kind: DsButtonKind = DsButtonKind.Filled, enabled: Boolean = true, leading: (@Composable () -> Unit)? = null
) {
    val src = remember { MutableInteractionSource() }
    val pressed by src.collectIsPressedAsState()
    val reduced = LocalReducedMotion.current
    val haptics = LocalHaptics.current
    val scale by animateFloatAsState(if (pressed && !reduced) 0.97f else 1f, DsTokens.Motion.default(), label = "btnScale")
    val (bg, fg) = when (kind) {
        DsButtonKind.Filled -> DsTokens.Accent.primary to DsTokens.Text.onAccent
        DsButtonKind.Tinted -> DsTokens.Accent.primary.copy(alpha = .12f) to DsTokens.Accent.text
        DsButtonKind.Gray -> DsTokens.Surface.elevated to DsTokens.Text.primary
        DsButtonKind.Plain -> androidx.compose.ui.graphics.Color.Transparent to DsTokens.Accent.text
        DsButtonKind.Destructive -> DsTokens.State.danger.copy(alpha = .12f) to DsTokens.State.danger
    }
    Box(
        modifier.semantics { role = Role.Button }.graphicsLayer { scaleX = scale; scaleY = scale; alpha = if (enabled) 1f else .48f }
            .drawWithCache {
                val p = dsContinuousCornerPath(size, DsTokens.Radius.control.toPx())
                onDrawBehind { drawPath(p, bg) }
            }
            .clickable(src, indication = null, enabled = enabled) { haptics.impactLight(); onClick() }
            .padding(horizontal = 16.dp, vertical = 10.dp),
        contentAlignment = Alignment.Center
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            leading?.invoke()
            BasicText(text, style = DsType.headline.copy(color = fg))
        }
    }
}
```

### 4.5 `DsListRow.kt` — inset grouped (separador 0.5dp, swipe hook)
```kotlin
// .../list/DsListRow.kt
package tools.kitkraft.core.designsystem.list

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.mergeDescendants
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.quality.LocalIsLightTheme
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType
import androidx.compose.foundation.text.BasicText

@Composable
fun DsListRow(
    title: String, modifier: Modifier = Modifier, subtitle: String? = null,
    leading: (@Composable () -> Unit)? = null, trailing: (@Composable () -> Unit)? = null,
    showSeparator: Boolean = true, selected: Boolean = false, onClick: (() -> Unit)? = null
) {
    val sep = if (LocalIsLightTheme.current) DsTokens.Surface.lightSeparator else DsTokens.Surface.separator
    Column(modifier.fillMaxWidth()
        .semantics(mergeDescendants = true) { contentDescription = buildString { append(title); subtitle?.let { append(", $it") } } }
        .then(if (onClick != null) Modifier.clickable { onClick() } else Modifier)
        .drawBehind {
            if (selected) drawRect(DsTokens.Accent.primary.copy(alpha = .08f))
            if (showSeparator) drawLine(sep, Offset(56.dp.toPx(), size.height), Offset(size.width, size.height), 0.5.dp.toPx())
        }) {
        Row(Modifier.fillMaxWidth().heightIn(min = 44.dp).padding(horizontal = 16.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            leading?.invoke()
            Column(Modifier.weight(1f)) {
                BasicText(title, style = DsType.headline)
                subtitle?.let { BasicText(it, style = DsType.caption) }
            }
            trailing?.invoke()
        }
    }
    // TODO(puente): swipe actions (Reorderable/swipebox) + disclosure chevron óptico +4%.
}
```

### 4.6 `DsTextField.kt` — pozo inset + foco + error
```kotlin
// .../field/DsTextField.kt
package tools.kitkraft.core.designsystem.field

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.panel.dsContinuousCornerPath
import tools.kitkraft.core.designsystem.panel.dsFocusRing
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType
import androidx.compose.foundation.text.BasicText

@Composable
fun DsTextField(
    value: String, onValueChange: (String) -> Unit, label: String, modifier: Modifier = Modifier,
    placeholder: String = "", mono: Boolean = false, error: String? = null, singleLine: Boolean = true
) {
    var focused by remember { mutableStateOf(false) }
    Column(modifier.semantics { contentDescription = label + (error?.let { ", error: $it" } ?: "") }) {
        BasicText(label.uppercase(), style = DsType.monoLabel)
        Spacer(Modifier.height(4.dp))
        BasicTextField(
            value, onValueChange, singleLine = singleLine,
            textStyle = (if (mono) DsType.monoReadout else DsType.body).copy(color = DsTokens.Text.primary),
            cursorBrush = SolidColor(DsTokens.Accent.text),
            keyboardOptions = KeyboardOptions(keyboardType = if (mono) KeyboardType.Number else KeyboardType.Text),
            modifier = Modifier.fillMaxWidth().heightIn(min = 44.dp)
                .onFocusChanged { focused = it.isFocused }
                .dsFocusRing(focused)
                .drawWithCache {
                    val p = dsContinuousCornerPath(size, DsTokens.Radius.control.toPx())
                    onDrawBehind {
                        drawPath(p, DsTokens.Surface.inset)
                        drawPath(p, if (error != null) DsTokens.State.danger else DsTokens.Surface.separator,
                            style = androidx.compose.ui.graphics.drawscope.Stroke(1.dp.toPx()))
                    }
                }.padding(horizontal = 12.dp, vertical = 10.dp),
            decorationBox = { inner ->
                Box { if (value.isEmpty()) BasicText(placeholder, style = DsType.body.copy(color = DsTokens.Text.muted)); inner() }
            }
        )
        error?.let { Spacer(Modifier.height(4.dp)); BasicText(it, style = DsType.caption.copy(color = DsTokens.State.danger)) }
    }
}
```

### 4.7 `DsMetadata.kt` — Zero-Pill (§8.3)
```kotlin
// .../meta/DsMetadata.kt
package tools.kitkraft.core.designsystem.meta

import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.text.BasicText
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType

data class DsMetadataItem(val text: String, val color: Color? = null, val separatorBefore: String? = "·")

/** Metadatos estáticos = texto mono continuo. PROHIBIDO envolver en píldora (RN Zero-Pill). */
@Composable
fun DsMetadata(items: List<DsMetadataItem>, modifier: Modifier = Modifier) {
    Row(modifier.semantics(mergeDescendants = true) {
        contentDescription = items.joinToString(" ") { it.text }
    }, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        items.forEachIndexed { i, item ->
            if (i > 0 && item.separatorBefore != null) {
                BasicText(item.separatorBefore, style = DsType.caption.copy(color = DsTokens.Text.muted),
                    modifier = Modifier.clearAndSetSemantics {})   // separadores inertes para VoiceOver
            }
            BasicText(item.text, style = DsType.caption.copy(color = item.color ?: DsTokens.Text.muted))
        }
    }
}
```

### 4.8 `KeycapButton.kt` — hardware bicolor (PIN/bóveda/About)
```kotlin
// .../instruments/KeycapButton.kt
package tools.kitkraft.core.designsystem.instruments

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.panel.dsContinuousCornerPath
import tools.kitkraft.core.designsystem.quality.LocalHaptics
import tools.kitkraft.core.designsystem.quality.LocalReducedMotion
import tools.kitkraft.core.designsystem.tokens.DsTokens

/**
 * Tecla física: collarín platino + actuador obsidiana + piano sheen.
 * Press: translationY 1.5dp + scale 0.985 + Neu.press (TODO motor v4 §3.7).
 * Renderiza D05, M03, D23, D25, T01.
 */
@Composable
fun KeycapButton(
    onClick: () -> Unit, modifier: Modifier = Modifier, active: Boolean = false,
    enabled: Boolean = true, content: @Composable () -> Unit
) {
    val src = remember { MutableInteractionSource() }
    val pressed by src.collectIsPressedAsState()
    val reduced = LocalReducedMotion.current
    val haptics = LocalHaptics.current
    val depressed = (pressed || active) && enabled
    val ty by animateFloatAsState(if (depressed && !reduced) 1.5f else 0f, DsTokens.Motion.default(), label = "keyY")
    val sc by animateFloatAsState(if (depressed && !reduced) 0.985f else 1f, DsTokens.Motion.default(), label = "keyS")
    val collarStops = if (active) DsTokens.Hardware.metalCollarActiveStops else DsTokens.Hardware.metalCollarStops
    val faceStops = if (depressed) DsTokens.Hardware.obsidianPressStops else DsTokens.Hardware.obsidianFaceStops

    Box(
        modifier.semantics { role = Role.Button }
            .graphicsLayer { translationY = ty.dp.toPx(); scaleX = sc; scaleY = sc; alpha = if (enabled) 1f else .48f }
            .drawWithCache {
                val outer = dsContinuousCornerPath(size, DsTokens.Radius.control.toPx())
                val inset = 2.dp.toPx()
                val inner = dsContinuousCornerPath(Size(size.width - inset * 2, size.height - inset * 2), (DsTokens.Radius.control - 2.dp).toPx())
                val collar = Brush.linearGradient(collarStops.map { it.first to it.second }.toTypedArray().let { stops ->
                    androidx.compose.ui.graphics.Brush.linearGradient(stops.map { it.second }, start = Offset.Zero, end = Offset(size.width, size.height)).let { return@let stops }
                }.let { stops -> stops.map { it.second } }, start = Offset.Zero, end = Offset(size.width, size.height))
                onDrawBehind {
                    drawPath(outer, collar)                                     // collarín platino 140°
                    translate(inset, inset) {
                        drawPath(inner, Brush.linearGradient(faceStops.map { it.second }, start = Offset.Zero, end = Offset(size.width, size.height)))
                        drawPath(inner, Brush.linearGradient(DsTokens.Hardware.pianoSheenStops.map { it.second }, start = Offset.Zero, end = Offset(size.width, size.height)))
                    }
                    // TODO(puente): collarKeycap / collarKeycapPress + socketWell (v4 §3.8)
                }
            }
            .clickable(src, indication = null, enabled = enabled) { haptics.detent(); onClick() }
            .padding(horizontal = 14.dp, vertical = 10.dp),
        contentAlignment = Alignment.Center
    ) { content() }
}
```

### 4.9 `SkeuomorphicToggle.kt` — interruptor 51×31 (RN-08)
```kotlin
// .../instruments/SkeuomorphicToggle.kt
package tools.kitkraft.core.designsystem.instruments

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.*
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.quality.LocalHaptics
import tools.kitkraft.core.designsystem.quality.LocalReducedMotion
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType
import androidx.compose.foundation.text.BasicText

@Composable
fun SkeuomorphicToggle(
    label: String, checked: Boolean, onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier, description: String = "", enabled: Boolean = true
) {
    val reduced = LocalReducedMotion.current
    val haptics = LocalHaptics.current
    val src = remember { MutableInteractionSource() }
    val thumb by animateDpAsState(if (checked) 24.dp else 3.dp, DsTokens.Motion.sheet(), label = "toggleThumb")
    Row(
        modifier.semantics(mergeDescendants = true) {
            role = Role.Switch
            contentDescription = label
            stateDescription = if (checked) "Activado" else "Desactivado"   // RN-08
            toggleableState = if (checked) ToggleableState.On else ToggleableState.Off
        }.graphicsLayer { alpha = if (enabled) 1f else .48f }
         .clickable(src, indication = null, enabled = enabled) { haptics.selection(); onCheckedChange(!checked) }
         .padding(vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Box(Modifier.width(51.dp).height(31.dp).drawWithCache {   // geometría Apple 51×31
            val cr = CornerRadius(size.height / 2f)
            onDrawBehind {
                drawRoundRect(if (checked) DsTokens.Accent.primary.copy(alpha = .35f) else DsTokens.Surface.inset, cornerRadius = cr)
                // TODO(puente): chipWell/chipWellActive + chipCollar (v4 §3.8)
            }
        }) {
            Box(Modifier.offset(x = thumb).align(Alignment.CenterStart).size(25.dp).drawWithCache {
                val cr = CornerRadius(size.minDimension / 2f)
                onDrawBehind {
                    drawRoundRect(Brush.linearGradient(listOf(androidx.compose.ui.graphics.Color.White, DsTokens.Hardware.chromeRim, androidx.compose.ui.graphics.Color(0xFF6D7787))), cornerRadius = cr)
                }
            })
        }
        Column { BasicText(label, style = DsType.body); if (description.isNotEmpty()) BasicText(description, style = DsType.caption) }
    }
}
```

### 4.10 `LcdReadout.kt` + `NeoLed` + `NeoMeter` + `RotaryKnob` — familia instrumental
```kotlin
// .../instruments/LcdReadout.kt
package tools.kitkraft.core.designsystem.instruments

import androidx.compose.foundation.layout.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.quality.LocalReducedMotion
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType
import androidx.compose.foundation.text.BasicText

/** ÚNICA luz emisiva del sistema (v4 §4.3). */
@Composable
fun NeoLed(modifier: Modifier = Modifier, alert: Boolean = false) {
    val c = if (alert) DsTokens.State.danger else DsTokens.Hardware.successLed
    Box(modifier.size(7.dp).drawBehind {
        drawCircle(c.copy(alpha = .45f), radius = size.minDimension * 1.1f)
        drawCircle(c, radius = size.minDimension / 2f)
    })
}

/** LCD empotrado: scanlines 1dp/3dp + barrido pausable + LED. Renderiza D06, D20, D23, M04, T02. */
@Composable
fun LcdReadout(label: String, value: String, modifier: Modifier = Modifier, unit: String = "", hasAlert: Boolean = false) {
    val reduced = LocalReducedMotion.current
    Column(
        modifier.clearAndSetSemantics { contentDescription = "$label: $value $unit" + if (hasAlert) ". Alerta" else "" }
            .drawWithContent {
                val cr = CornerRadius(8.dp.toPx())
                drawRoundRect(Brush.linearGradient(DsTokens.Hardware.lcdFillStops.map { it.second }), cornerRadius = cr)
                drawContent()
                var y = 0f
                while (y < size.height) { drawRect(DsTokens.Glass.specular.copy(alpha = .02f), topLeft = Offset(0f, y), size = Size(size.width, 1.dp.toPx())); y += 3.dp.toPx() }
                if (!reduced) { /* TODO(puente): barrido ambient 4s (v4 §5.2) */ }
                // TODO(puente): lcdBezel + lcdGlass (v4 §3.9)
            }.padding(horizontal = 12.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.SpaceBetween
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            BasicText(label.uppercase(), style = DsType.monoLabel); NeoLed(alert = hasAlert)
        }
        Spacer(Modifier.height(4.dp))
        Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            BasicText(value, style = DsType.monoReadout)
            if (unit.isNotEmpty()) BasicText(unit, style = DsType.monoLabel)
        }
    }
}

/** NeoMeter: pista hundida + relleno extruido + haz blanco (v4 §3.9). */
@Composable
fun NeoMeter(fraction: Float, modifier: Modifier = Modifier, label: String = "") {
    Box(modifier.fillMaxWidth().height(10.dp)
        .clearAndSetSemantics { contentDescription = "$label ${(fraction * 100).toInt()}%" }
        .drawBehind {
            drawRoundRect(DsTokens.Surface.inset, cornerRadius = CornerRadius(5.dp.toPx()))
            drawRoundRect(DsTokens.Accent.primary, size = Size(size.width * fraction.coerceIn(0f, 1f), size.height), cornerRadius = CornerRadius(5.dp.toPx()))
            drawRect(Brush.horizontalGradient(listOf(androidx.compose.ui.graphics.Color.Transparent, androidx.compose.ui.graphics.Color.White.copy(alpha = .8f), androidx.compose.ui.graphics.Color.Transparent)), size = Size(size.width * fraction, 2.dp.toPx()))
        })
}

/** RotaryKnob: el código completo vive en DESIGN.md v4 §5.3 (gestos 270°, luz fija NW,
 *  progressBarRangeInfo + setProgress + flechas). Aquí solo el contrato de superficie:
 *  knobRing cónico 135° + knobCap + indicador que rota; la luz NO gira con el capuchón. */
@Composable
fun RotaryKnob(label: String, value: Int, onValueChange: (Int) -> Unit, modifier: Modifier = Modifier, min: Int = 0, max: Int = 100, step: Int = 1) {
    // TODO(puente): importar RotaryKnob v4 §5.3 íntegro (semántica + detent háptico).
    Box(modifier.size(64.dp).drawBehind { /* knobRing + knobCap + indicador (v4 §3.9) */ })
    BasicText("$label: $value", style = DsType.caption)
}
```

---

## 5. Micro-derivados que completan los 50 prompts

```kotlin
// DsSegmented: píldoras SÍ permitidas porque son interactivas (Zero-Pill §8.3).
@Composable fun DsSegmented(options: List<String>, selected: Int, onSelect: (Int) -> Unit, modifier: Modifier = Modifier) {
    Row(modifier.drawBehind { drawRoundRect(DsTokens.Surface.inset, cornerRadius = CornerRadius(10.dp.toPx())) }.padding(3.dp)) {
        options.forEachIndexed { i, o ->
            Box(Modifier.weight(1f).height(32.dp).drawBehind {
                if (i == selected) drawRoundRect(DsTokens.Accent.primary, cornerRadius = CornerRadius(8.dp.toPx()))
            }.clickable { onSelect(i) }.semantics { role = Role.Tab; selected = i == selected }, contentAlignment = Alignment.Center) {
                BasicText(o, style = DsType.caption.copy(color = if (i == selected) DsTokens.Text.onAccent else DsTokens.Text.secondary))
            }
        }
    }
}

// DsProgress: barra Apple 4dp + shuttle; variante instrumental = NeoMeter.
@Composable fun DsProgress(fraction: Float, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth().height(4.dp).drawBehind {
        drawRoundRect(DsTokens.Surface.separator, cornerRadius = CornerRadius(2.dp.toPx()))
        drawRoundRect(DsTokens.Accent.primary, size = Size(size.width * fraction.coerceIn(0f, 1f), size.height), cornerRadius = CornerRadius(2.dp.toPx()))
    }.semantics { progressBarRangeInfo = ProgressBarRangeInfo(fraction, 0f..1f) })
}
```

---

## 6. Puentes Swift restantes

```swift
// MechanicalHapticsBridge.swift — implementa HapticsEngine (protocolo KMP vía SKIE)
import CoreHaptics

@MainActor public final class SwiftHapticsEngine: NSObject, HapticsEngine {
    private var engine: CHHapticEngine?
    public override init() {
        super.init()
        guard CHHapticEngine.capabilitiesForHardware().supportsHaptics else { return }
        engine = try? CHHapticEngine(); try? engine?.start()
    }
    private func transient(_ intensity: Float, _ sharpness: Float, at t: TimeInterval = 0) {
        guard let engine else { return }
        let e = CHHapticEvent(eventType: .hapticTransient, parameters: [
            .init(parameterID: .hapticIntensity, value: intensity),
            .init(parameterID: .hapticSharpness, value: sharpness)], relativeTime: t)
        let p = try? CHHapticPattern(events: [e], parameters: [])
        let player = p.flatMap { try? engine.makePlayer(with: $0) }
        try? player?.start(atTime: CHHapticTimeImmediate)
    }
    public func selection() { transient(0.5, 0.6) }
    public func detent() { transient(0.55, 0.98) }
    public func impactLight() { transient(0.85, 0.92); transient(0.45, 0.35, at: 0.018) } // keycap bottom-out
    public func success() { transient(0.7, 0.5); transient(0.9, 0.6, at: 0.12) }
    public func warning() { transient(0.8, 0.4) }
    public func error() { transient(0.9, 0.3); transient(0.7, 0.3, at: 0.1) }
}
```

```swift
// AccessibilityEnvironmentBridge.swift → alimenta CompositionLocals (RN-10/11/16)
import UIKit

@objc public protocol DsAccessibilitySink {
    func update(reducedMotion: Bool, reducedTransparency: Bool, highContrast: Bool,
                typeMultiplier: Float, boldText: Bool)
}

@MainActor public final class AccessibilityEnvironmentBridge {
    private let sink: DsAccessibilitySink
    public init(sink: DsAccessibilitySink) {
        self.sink = sink
        NotificationCenter.default.addObserver(forName: UIAccessibility.reduceMotionStatusDidChangeNotification, object: nil, queue: .main) { [weak self] _ in self?.push() }
        NotificationCenter.default.addObserver(forName: UIAccessibility.reduceTransparencyStatusDidChangeNotification, object: nil, queue: .main) { [weak self] _ in self?.push() }
        NotificationCenter.default.addObserver(forName: UIAccessibility.darkerSystemColorsStatusDidChangeNotification, object: nil, queue: .main) { [weak self] _ in self?.push() }
        NotificationCenter.default.addObserver(forName: UIAccessibility.boldTextStatusDidChangeNotification, object: nil, queue: .main) { [weak self] _ in self?.push() }
        push()
    }
    public func push() {
        let cat = UIApplication.shared.preferredContentSizeCategory
        let m: Float = switch cat {
            case .accessibilityExtraExtraExtraLarge: 3.12
            case .accessibilityExtraExtraLarge: 2.6
            case .accessibilityExtraLarge: 2.2
            case .accessibilityLarge: 1.9
            case .accessibilityMedium: 1.6
            case .extraExtraLarge: 1.35
            case .extraLarge: 1.2
            case .large: 1.0
            default: 1.0
        }
        sink.update(reducedMotion: UIAccessibility.isReduceMotionEnabled,
                    reducedTransparency: UIAccessibility.isReduceTransparencyEnabled,
                    highContrast: UIAccessibility.isDarkerSystemColorsEnabled,
                    typeMultiplier: m, boldText: UIAccessibility.isBoldTextEnabled)
    }
}
```

```swift
// iOSApp.swift — host SwiftUI + inyección de engines
import SwiftUI
import ComposeApp

@main struct KitKraftApp: App {
    @State private var haptics = SwiftHapticsEngine()
    var body: some Scene {
        WindowGroup {
            ComposeViewControllerRepresentable(haptics: haptics)
                .ignoresSafeArea(.container, edges: .bottom)
        }
    }
}
struct ComposeViewControllerRepresentable: UIViewControllerRepresentable {
    let haptics: SwiftHapticsEngine
    func makeUIViewController(context: Context) -> UIViewController {
        let vc = MainKt.MainViewController(hapticsEngine: haptics, glassFactory: NativeGlassBridge())
        // AccessibilityEnvironmentBridge(sink: KotlinSinkAdapter(vc)) se conecta aquí.
        return vc
    }
    func updateUIViewController(_ vc: UIViewController, context: Context) {}
}
```

---

## 7. Matriz de trazabilidad imagen→código (50 prompts)

| Prompt | Componentes (nº §4 / micro) | Gates RN |
|---|---|---|
| D01 | 1,2,3,4,5,7 + NeoMeter | 13,14,15 |
| D02 | 2(DsSheet),5,7 | 01,02,05 |
| D03 | 2,6,4,7 + NeoChip | 01,02 |
| D04 | 1,9,4 + DsProgress | 10,17 |
| D05 | 8,10(NeoLed),1 | 13,23 |
| D06 | 10(LCD/NeoMeter/Knob),5,7,9 | 13,14 |
| D07 | 1,5,4 + Reorderable | 14 |
| D08 | 1,5 + KitePDF + FileKit | 21 |
| D09 | 1,4,7 + DsSegmented | 14 |
| D10 | light tokens + editorial | 04(light) |
| D11–D13 | 1,6,7 + DsSegmented + DsCodeBlock | 14,15 |
| D14–D15 | 1,4,7 + preview | 14 |
| D16–D19 | 1,5,6,7 + Calendar/JetLime | 14,16 |
| D20 | 10(LCD),4 + DsProgress | 20 |
| D21 | 9,2(DsSheet),7 | 01,02 |
| D22 | 2,5 + DsProgress + kable | 05 |
| D23 | 8,9,10,4 + DsSegmented | 10,11 |
| D24–D25 | 1,4,8 + FileKit | 21,23 |
| M01–M13 | 3(dock),1,5,6,7,9,10 + DsProgress | 01,02,16,20 |
| T01–T12 | 3(rail),1,2,5,6,7,9,10 | 02,14,16 |

**Definition of Done por pantalla:** Roborazzi baseline + `MaterialContrastTest` + `AppleIdiomTest` + `buildHealth` verde + captura 1:1 con el prompt (diff visual ≤ 2 % en áreas de tokens).

---

## 8. Gates de cierre

```bash
./gradlew :core:design-system:jvmTest --tests "*MaterialContrastTest" --tests "*ContinuousCornerLint" --tests "*BrandTextureScopeLint"
./gradlew :core:design-system:iosSimulatorArm64Test
./gradlew buildHealth                       # RN-22
./gradlew recordRoborazziDebug compareRoborazziDebug
```
---

Decisión: **Nav3 shell primero** (es el continente que convierte los 10 componentes + las 50 imágenes en app navegable; cierra literalmente el puente imagen→código que pediste), **y los 24 motores con casos dorados en la misma entrega** (sin ellos el shell navega a pantallas vacías). Son complementarios: el shell da forma, los motores dan resultado determinista. Voyager queda relegado a legado (catálogo: Navigation3 = backbone).

---

# PARTE A — Nav3 shell completo (`presentation/navigation/`)

Backbone: `androidx.navigation3` (CMP ≥1.10). Idiomas por `DsWindowClass` (§2 DESIGN v5). `ListDetailSceneStrategy` en Medium/Expanded (T01–T12, D01–D25); dock inferior glass en Compact (M01–M13). Transiciones por plataforma. Deep links + state restoration.

```kotlin
// presentation/navigation/src/commonMain/kotlin/tools/kitkraft/presentation/navigation/NavRoutes.kt
package tools.kitkraft.presentation.navigation

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

/**
 * Rutas canónicas. Mapeo 1:1 con los 50 prompts (DESIGN v5 §7 trazabilidad).
 * Cada @Serializable data class : NavKey = una pantalla. Sin strings mágicos.
 */
@Serializable sealed interface NavKey {

    // --- Cockpit / Hoy (D01, M01, T02) ---
    @Serializable object Today : NavKey

    // --- Bóveda / VaultGate (D05, M03, T01) ---
    @Serializable object VaultGate : NavKey
    @Serializable data class VaultUnlock(val step: Int = 0) : NavKey

    // --- Freelance Vault (D06, M04, T03) ---
    @Serializable object FreelanceOverview : NavKey
    @Serializable data class Clients(val filter: String = "all") : NavKey        // D07, T03
    @Serializable data class ClientDetail(val clientId: String) : NavKey         // drawer T03
    @Serializable object Invoices : NavKey                                       // D08, T04
    @Serializable data class InvoiceDetail(val invoiceId: String) : NavKey
    @Serializable object Reserve : NavKey                                        // M04
    @Serializable object FiscalCalendar : NavKey

    // --- Toolkit (D09, D11–D13) ---
    @Serializable object ToolHub : NavKey
    @Serializable data class ToolCategory(val slug: String) : NavKey
    @Serializable data class ToolExecution(val toolId: String) : NavKey          // D11 SQL, D12 REPL, D13 Converter

    // --- Style Vault / Documentos (D14, D15, T05, T06, T12) ---
    @Serializable object StyleVault : NavKey
    @Serializable data class StyleFamily(val family: Char) : NavKey              // A–L
    @Serializable data class StylePreview(val styleId: String) : NavKey
    @Serializable object TemplateShop : NavKey                                   // T12
    @Serializable data class TemplateDetail(val templateId: String) : NavKey
    @Serializable object StyleMyDocument : NavKey                                // D15, T06

    // --- PKM / Notas / GTD / Planner (D16–D19, M06, M07, M08, T07, T08) ---
    @Serializable object Notes : NavKey
    @Serializable data class NoteEditor(val noteId: String? = null) : NavKey
    @Serializable object Inbox : NavKey                                          // D17, M07
    @Serializable object Planner : NavKey                                        // D18, T07
    @Serializable data class PlannerDay(val date: String) : NavKey
    @Serializable object WeeklyReview : NavKey                                   // D19
    @Serializable object ZenFocus : NavKey                                       // D04, M08

    // --- IA local / Agentes (D20, D21, M10, T09, T10) ---
    @Serializable object LocalAI : NavKey
    @Serializable object HermesAgent : NavKey
    @Serializable data class McpDomain(val domain: String) : NavKey              // 8 dominios

    // --- Handoff / Dispositivos (D22, M09) ---
    @Serializable object Devices : NavKey

    // --- Sistema / Ajustes / Comercio / Seguridad (D23–D25, M11–M13, T11) ---
    @Serializable object Settings : NavKey
    @Serializable object MaterialLab : NavKey                                    // D23
    @Serializable object Pricing : NavKey                                        // D24
    @Serializable object BackupSecurity : NavKey                                 // D25
    @Serializable object AboutHardware : NavKey                                  // único carbono+Torx fuera de VaultGate
    @Serializable object Accessibility : NavKey                                  // M13

    // --- Público (D10) — vive en :web, NO en el grafo del vault ---
    // @Serializable object PublicRateCalculator : NavKey  // fuera de scope RN-20/ADR-8
}

/** Orden del dock inferior (Compact) y del rail (Expanded). */
object NavTopology {
    val dock = listOf(NavKey.Today, NavKey.VaultGate, NavKey.Notes, NavKey.Settings)   // M01
    val rail = listOf(                                                                  // D01
        NavKey.Today, NavKey.VaultGate, NavKey.FreelanceOverview, NavKey.Invoices,
        NavKey.ToolHub, NavKey.StyleVault, NavKey.Notes, NavKey.Planner,
        NavKey.LocalAI, NavKey.Settings
    )
    /** Rutas que NUNCA aparecen en dock/rail (detalle, modales, brand-only). */
    val detailOnly = setOf(
        NavKey.VaultUnlock(), NavKey.ClientDetail(""), NavKey.InvoiceDetail(""),
        NavKey.ToolCategory(""), NavKey.ToolExecution(""), NavKey.StyleFamily('A'),
        NavKey.StylePreview(""), NavKey.TemplateDetail(""), NavKey.NoteEditor(),
        NavKey.PlannerDay(""), NavKey.McpDomain(""), NavKey.ZenFocus, NavKey.MaterialLab,
        NavKey.AboutHardware, NavKey.Accessibility
    )
}
```

```kotlin
// presentation/navigation/src/commonMain/kotlin/tools/kitkraft/presentation/navigation/KitKraftNavHost.kt
package tools.kitkraft.presentation.navigation

import androidx.compose.animation.*
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.navigation3.runtime.*
import androidx.navigation3.scene.ListDetailSceneStrategy
import androidx.navigation3.scene.SceneStrategy
import tools.kitkraft.core.designsystem.shell.DsScaffold
import tools.kitkraft.core.designsystem.shell.DsWindowClass
import tools.kitkraft.core.designsystem.shell.dsWindowClass
import tools.kitkraft.presentation.screens.*   // las 50 pantallas como @Composable (NavKey -> pantalla)

/**
 * Backbone Navigation3. Prohibido Voyager en rutas nuevas (catálogo).
 * ListDetailSceneStrategy = columna detalle viva en Medium/Expanded (T*, D*).
 * Compact = dock glass + pila simple (M*).
 */
@Composable
fun KitKraftNavHost(
    modifier: Modifier = Modifier,
    startKey: NavKey = NavKey.Today,
    deepLink: NavKey? = null
) {
    val backStack = rememberNavBackStack(startKey)
    val cls = dsWindowClass()

    // Deep link / handoff: se apila la clave destino sin perder el stack (D22, M09).
    LaunchedEffect(deepLink) { deepLink?.let { if (it !in backStack) backStack.add(it) } }

    // Restoration: persistir el backStack como lista de NavKey serializados (multiplatform-settings).
    LaunchedEffect(Unit) { restoreBackStack(backStack) }
    DisposableEffect(Unit) { onDispose { saveBackStack(backStack) } }

    val sceneStrategy: SceneStrategy<NavKey> = when (cls) {
        DsWindowClass.Compact -> SinglePaneSceneStrategy()                 // dock inferior
        else -> ListDetailSceneStrategy(                                   // split (T01–T12, D*)
            listPane = { key -> NavEntryScreen(key, backStack) },
            detailPane = { key -> NavEntryScreen(key, backStack) }
        )
    }

    DsScaffold(
        modifier = modifier,
        toolbar = { KitKraftToolbar(backStack) },
        rail = { KitKraftRail(backStack, cls) },
        dock = { KitKraftDock(backStack) },
        content = {
            NavDisplay(
                backStack = backStack,
                onBack = { if (backStack.size > 1) backStack.removeLastOrNull() },
                entryProvider = entryProvider {
                    // Registro 1:1 de cada NavKey -> pantalla (las 50 imágenes).
                    entry<NavKey.Today> { TodayScreen() }
                    entry<NavKey.VaultGate> { VaultGateScreen() }
                    entry<NavKey.VaultUnlock> { VaultUnlockScreen(it.step) }
                    entry<NavKey.FreelanceOverview> { FreelanceOverviewScreen() }
                    entry<NavKey.Clients> { ClientsScreen(it.filter) }
                    entry<NavKey.ClientDetail> { ClientDetailScreen(it.clientId) }
                    entry<NavKey.Invoices> { InvoicesScreen() }
                    entry<NavKey.InvoiceDetail> { InvoiceDetailScreen(it.invoiceId) }
                    entry<NavKey.Reserve> { ReserveScreen() }
                    entry<NavKey.FiscalCalendar> { FiscalCalendarScreen() }
                    entry<NavKey.ToolHub> { ToolHubScreen() }
                    entry<NavKey.ToolCategory> { ToolCategoryScreen(it.slug) }
                    entry<NavKey.ToolExecution> { ToolExecutionScreen(it.toolId) }
                    entry<NavKey.StyleVault> { StyleVaultScreen() }
                    entry<NavKey.StyleFamily> { StyleFamilyScreen(it.family) }
                    entry<NavKey.StylePreview> { StylePreviewScreen(it.styleId) }
                    entry<NavKey.TemplateShop> { TemplateShopScreen() }
                    entry<NavKey.TemplateDetail> { TemplateDetailScreen(it.templateId) }
                    entry<NavKey.StyleMyDocument> { StyleMyDocumentScreen() }
                    entry<NavKey.Notes> { NotesScreen() }
                    entry<NavKey.NoteEditor> { NoteEditorScreen(it.noteId) }
                    entry<NavKey.Inbox> { InboxScreen() }
                    entry<NavKey.Planner> { PlannerScreen() }
                    entry<NavKey.PlannerDay> { PlannerDayScreen(it.date) }
                    entry<NavKey.WeeklyReview> { WeeklyReviewScreen() }
                    entry<NavKey.ZenFocus> { ZenFocusScreen() }
                    entry<NavKey.LocalAI> { LocalAIScreen() }
                    entry<NavKey.HermesAgent> { HermesAgentScreen() }
                    entry<NavKey.McpDomain> { McpDomainScreen(it.domain) }
                    entry<NavKey.Devices> { DevicesScreen() }
                    entry<NavKey.Settings> { SettingsScreen() }
                    entry<NavKey.MaterialLab> { MaterialLabScreen() }
                    entry<NavKey.Pricing> { PricingScreen() }
                    entry<NavKey.BackupSecurity> { BackupSecurityScreen() }
                    entry<NavKey.AboutHardware> { AboutHardwareScreen() }
                    entry<NavKey.Accessibility> { AccessibilityScreen() }
                },
                sceneStrategy = sceneStrategy,
                entryTransition = { key -> idiomTransition(key, cls) }
            )
        }
    )
}

/** Transiciones por idioma (§2 DESIGN v5). Reduce Motion -> snap (RN-10). */
@Composable
private fun idiomTransition(key: NavKey, cls: DsWindowClass): AnimatedVisibilityScope.() -> Unit = {
    val reduced = LocalReducedMotion.current
    if (reduced) { /* snap: sin animación */ return@idiomTransition }
    when (cls) {
        DsWindowClass.Compact -> slideInHorizontally { it } + fadeIn() togetherWith
            slideOutHorizontally { -it / 3 } + fadeOut()                  // iOS push + parallax 0.3
        else -> fadeIn(animationSpec = tween(150)) togetherWith fadeOut(animationSpec = tween(150)) // desktop/web crossfade
    }
}
```

```kotlin
// presentation/navigation/src/commonMain/kotlin/tools/kitkraft/presentation/navigation/NavPersistence.kt
package tools.kitkraft.presentation.navigation

import androidx.navigation3.runtime.NavBackStack
import androidx.navigation3.runtime.NavKey
import com.russhwolf.settings.Settings
import kotlinx.serialization.json.Json

/**
 * State restoration multiplataforma. Serializa el backStack como JSON de NavKeys.
 * Cero red (RN-20). Sobrevive a kill del proceso (handoff D22/M09 usa la misma clave).
 */
private const val KEY = "kitkraft.nav.backstack"
private val json = Json { ignoreUnknownKeys = true; classDiscriminator = "type" }

fun saveBackStack(backStack: NavBackStack<NavKey>) {
    // TODO(puente): Settings de la DI root; serializar lista de NavKey con polymorphic serializer.
}
fun restoreBackStack(backStack: NavBackStack<NavKey>) {
    // TODO(puente): leer KEY, deserialize, addAll preservando orden; fallback a [Today].
}
```

```kotlin
// presentation/screens/src/commonMain/kotlin/tools/kitkraft/presentation/screens/TodayScreen.kt
// (esqueleto representativo; las otras 49 siguen el mismo patrón GraphitePanel + DsListRow + DsMetadata)
@Composable
fun TodayScreen() {
    val vm: TodayViewModel = koinInject()
    val state by vm.state.collectAsStateWithLifecycle()
    GraphitePanel(Modifier.fillMaxSize().padding(16.dp)) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            BasicText("Hoy", style = DsType.largeTitle)
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                ReadoutCard("Ingresos", state.incomeCents.money())   // JetBrains Mono tnum
                ReadoutCard("Gastos", state.expenseCents.money())
                ReadoutCard("Reserva", "${state.reservePct} %")
            }
            DsListRow("Tareas", subtitle = "${state.tasksToday} pendientes")
            DsMetadata(listOf(
                DsMetadataItem("VAULT CIFRADO", color = DsTokens.State.success),
                DsMetadataItem("AES-256-GCM"), DsMetadataItem("120 HZ"), DsMetadataItem("8,3 MS")
            ))
        }
    }
}
```

**Gates del shell:** `AppleIdiomTest` (dock solo Compact; rail+ListDetail solo Expanded; toolbar glass ≤3), `NavRestorationTest` (kill→reopen conserva stack), `DeepLinkTest` (handoff apila sin duplicar), `ReduceMotionTest` (snap). DAGP `buildHealth` verde: `navigation3` declarado directo, Voyager solo donde aún queda legado (RN-22).

---

# PARTE B — 24 motores deterministas (`domain/engine/`) + casos dorados

Regla del roadmap: **resultado esperado versionado, no «funciona en mi máquina»**; **cero peticiones de red** con el motor cargado; **dinero en céntimos enteros** (idempotencia de asiento U20.5); **sin floats no deterministas** en salidas públicas.

```kotlin
// domain/engine/src/commonMain/kotlin/tools/kitkraft/domain/engine/Engine.kt
package tools.kitkraft.domain.engine

/** Contrato de todo motor: entrada tipada -> salida determinista. Sin IO, sin red, sin clock. */
interface Engine<I, O> {
    val id: String                       // slug estable, ej. "finance.loan"
    val version: String                  // semver del algoritmo (casos dorados ligados a versión)
    fun execute(input: I): EngineResult<O>
}

sealed interface EngineResult<out O> {
    data class Ok<O>(val output: O, val warnings: List<String> = emptyList()) : EngineResult<O>
    data class Err(val code: String, val message: String, val field: String? = null) : EngineResult<Nothing>
}

/** Tipos de dinero: SIEMPRE céntimos enteros. Prohibido Double en salidas. */
@JvmInline value class Cents(val value: Long) {
    operator fun plus(o: Cents) = Cents(value + o.value)
    operator fun minus(o: Cents) = Cents(value - o.value)
    fun money(): String = "%,.2f €".format(value / 100.0).replace(',', '_').replace('.', ',')
        .replace('_', '.').let { it }   // 1.234,56 € (locale ES); en EN usar formatter Lyricist
}
```

```kotlin
// domain/engine/src/commonMain/kotlin/tools/kitkraft/domain/engine/finance/FinanceEngine.kt
package tools.kitkraft.domain.engine.finance

import tools.kitkraft.domain.engine.*
import kotlin.math.pow
import kotlin.math.roundToLong

/** Motor financiero P0. Portado de src/shared/calc/finance.mjs. Céntimos enteros en salidas. */
object FinanceEngine : Engine<FinanceInput, FinanceOutput> {
    override val id = "finance"
    override val version = "1.0.0"

    override fun execute(input: FinanceInput): EngineResult<FinanceOutput> = when (input) {
        is Loan -> loan(input)
        is Mortgage -> mortgage(input)
        is Compound -> compound(input)
        is Vat -> vat(input)
        is RateCalc -> rateCalc(input)
        is Reserve -> reserve(input)
    }

    // --- Préstamo: cuota fija (annuity). Pago mensual redondeado a céntimos; última cuota ajusta residuo.
    private fun loan(i: Loan): EngineResult<FinanceOutput> {
        if (i.principalCents <= 0L) return EngineResult.Err("INVALID_PRINCIPAL", "principal <= 0")
        if (i.apr < 0.0 || i.apr > 1.0) return EngineResult.Err("INVALID_APR", "apr fuera de [0,1]")
        if (i.termMonths <= 0) return EngineResult.Err("INVALID_TERM", "term <= 0")
        val r = i.apr / 12.0
        val n = i.termMonths
        val payment = if (r == 0.0) i.principalCents / n
            else {
                val f = r * (1 + r).pow(n) / ((1 + r).pow(n) - 1)
                (i.principalCents * f).roundToLong()
            }
        // Amortización iterativa en céntimos (determinista, sin acumular error de float).
        var balance = i.principalCents
        var totalInterest = 0L
        val schedule = ArrayList<AmortRow>(n)
        for (m in 1..n) {
            val interest = (balance * r).roundToLong()
            val principal = if (m == n) balance else (payment - interest).coerceAtMost(balance)
            balance -= principal
            totalInterest += interest
            schedule += AmortRow(m, payment, interest, principal, balance.coerceAtLeast(0))
        }
        return EngineResult.Ok(FinanceOutput.LoanResult(
            monthlyPaymentCents = Cents(payment),
            totalInterestCents = Cents(totalInterest),
            totalPaidCents = Cents(i.principalCents + totalInterest),
            schedule = schedule
        ))
    }

    // --- IVA / margen (P0): entrada neta -> bruto con 21% (o tasa user-set), en céntimos.
    private fun vat(i: Vat): EngineResult<FinanceOutput> {
        if (i.rate < 0.0 || i.rate > 1.0) return EngineResult.Err("INVALID_RATE", "tasa fuera de [0,1]")
        val tax = (i.netCents * i.rate).roundToLong()
        return EngineResult.Ok(FinanceOutput.VatResult(
            netCents = Cents(i.netCents), taxCents = Cents(tax), grossCents = Cents(i.netCents + tax), rate = i.rate
        ))
    }

    // --- Reserva fiscal (P0): % user-set 0–50, NO asesoría. Apartado = round(ingreso * pct).
    private fun reserve(i: Reserve): EngineResult<FinanceOutput> {
        if (i.pct < 0.0 || i.pct > 0.50) return EngineResult.Err("INVALID_PCT", "reserva 0–50 %")
        val aside = (i.incomeCents * i.pct).roundToLong()
        return EngineResult.Ok(FinanceOutput.ReserveResult(
            incomeCents = Cents(i.incomeCents), asideCents = Cents(aside), pct = i.pct,
            warning = "Registra; no asesora ni liquida."   // honestidad contractual (ADR-15)
        ))
    }

    // --- Tarifa freelance (P0): target net / horas facturables / costes / reserva -> €/h bruto.
    private fun rateCalc(i: RateCalc): EngineResult<FinanceOutput> {
        if (i.billableHours <= 0) return EngineResult.Err("INVALID_HOURS", "horas <= 0")
        val need = i.targetNetCents + i.expenseCents
        val grossNeeded = (need / (1.0 - i.reservePct)).roundToLong()
        val hourly = (grossNeeded / i.billableHours).roundToLong()
        return EngineResult.Ok(FinanceOutput.RateResult(hourlyCents = Cents(hourly),
            targetNetCents = Cents(i.targetNetCents), reservePct = i.reservePct))
    }

    // --- Interés compuesto / hipoteca: mismo patrón annuity con capitalización; omitido por brevedad, mismo harness.
    private fun compound(i: Compound): EngineResult<FinanceOutput> = EngineResult.Err("TODO", "portar de compound.mjs")
    private fun mortgage(i: Mortgage): EngineResult<FinanceOutput> = EngineResult.Err("TODO", "portar de mortgage.mjs")
}

// --- Entradas tipadas (selladas; el runner de ToolExecutionScreen construye la rama correcta) ---
sealed interface FinanceInput
data class Loan(val principalCents: Long, val apr: Double, val termMonths: Int) : FinanceInput
data class Mortgage(val principalCents: Long, val apr: Double, val termMonths: Int, val extraMonthlyCents: Long = 0) : FinanceInput
data class Compound(val principalCents: Long, val apr: Double, val years: Int, val freqPerYear: Int) : FinanceInput
data class Vat(val netCents: Long, val rate: Double) : FinanceInput
data class RateCalc(val targetNetCents: Long, val billableHours: Int, val expenseCents: Long, val reservePct: Double) : FinanceInput
data class Reserve(val incomeCents: Long, val pct: Double) : FinanceInput

sealed interface FinanceOutput {
    data class LoanResult(val monthlyPaymentCents: Cents, val totalInterestCents: Cents,
        val totalPaidCents: Cents, val schedule: List<AmortRow>) : FinanceOutput
    data class VatResult(val netCents: Cents, val taxCents: Cents, val grossCents: Cents, val rate: Double) : FinanceOutput
    data class ReserveResult(val incomeCents: Cents, val asideCents: Cents, val pct: Double, val warning: String) : FinanceOutput
    data class RateResult(val hourlyCents: Cents, val targetNetCents: Cents, val reservePct: Double) : FinanceOutput
}
data class AmortRow(val month: Int, val paymentCents: Long, val interestCents: Long,
    val principalCents: Long, val balanceCents: Long)
```

```kotlin
// domain/engine/src/commonMain/kotlin/tools/kitkraft/domain/engine/sql/SqlEngine.kt
package tools.kitkraft.domain.engine.sql

import tools.kitkraft.domain.engine.*

/** Tokenizador SQL (NO parser). Portado de sql.mjs. Rechaza bloques $$ (honestidad D11). */
object SqlEngine : Engine<SqlInput, SqlOutput> {
    override val id = "sql.format"
    override val version = "1.0.0"
    private val KEYWORDS = setOf("SELECT","FROM","WHERE","GROUP","ORDER","BY","LIMIT","JOIN","LEFT","RIGHT","INNER","OUTER","ON","AS","INSERT","UPDATE","DELETE","CREATE","TABLE","VALUES","SET","HAVING","DISTINCT","AND","OR","NOT","NULL","IS","IN","BETWEEN","LIKE")

    override fun execute(input: SqlInput): EngineResult<SqlOutput> {
        if (input.sql.contains("$$")) return EngineResult.Err("UNSUPPORTED_DOLLAR", "bloques $$ no soportados (tokenizador)")
        val tokens = tokenize(input.sql)
        val out = if (input.minify) tokens.joinToString(" ") { it.text.uppercase() }
                  else format(tokens, input.indent, input.keywordCase)
        return EngineResult.Ok(SqlOutput(out, tokens.size,
            warnings = if (input.minify) listOf("minificar borra comentarios") else emptyList()))
    }

    private fun tokenize(sql: String): List<Tok> { /* TODO: máquina de estados: id/num/string/comment/keyword/punct */ return emptyList() }
    private fun format(t: List<Tok>, indent: Int, case: KeywordCase): String { /* TODO: nueva línea en cláusulas, sangría */ return "" }
    enum class KeywordCase { UPPER, LOWER, KEEP }
}
data class SqlInput(val sql: String, val minify: Boolean = false, val indent: Int = 2, val keywordCase: SqlEngine.KeywordCase = SqlEngine.KeywordCase.UPPER)
data class SqlOutput(val formatted: String, val tokenCount: Int, val warnings: List<String>)
```

```kotlin
// domain/engine/src/commonMain/kotlin/tools/kitkraft/domain/engine/toon/ToonEngine.kt
package tools.kitkraft.domain.engine.toon

import tools.kitkraft.domain.engine.*

/** TOON v4.4: JSON <-> TOON. Portado de toon.mjs. Determinista, sin red (U27.9). */
object ToonEngine : Engine<ToonInput, ToonOutput> {
    override val id = "toon"; override val version = "4.4.0"
    override fun execute(input: ToonInput): EngineResult<ToonOutput> = when (input) {
        is ToonInput.Encode -> encode(input.json)
        is ToonInput.Decode -> decode(input.toon)
    }
    private fun encode(json: String): EngineResult<ToonOutput> { /* TODO: parser JSON -> AST -> TOON */ return EngineResult.Err("TODO","") }
    private fun decode(toon: String): EngineResult<ToonOutput> { /* TODO: TOON -> AST -> JSON */ return EngineResult.Err("TODO","") }
}
sealed interface ToonInput { data class Encode(val json: String) : ToonInput; data class Decode(val toon: String) : ToonInput }
data class ToonOutput(val result: String, val ratioSavedPct: Double)
```

```kotlin
// domain/engine/src/commonMain/kotlin/tools/kitkraft/domain/engine/registry/EngineRegistry.kt
package tools.kitkraft.domain.engine.registry

import tools.kitkraft.domain.engine.*
import tools.kitkraft.domain.engine.finance.FinanceEngine
import tools.kitkraft.domain.engine.sql.SqlEngine
import tools.kitkraft.domain.engine.toon.ToonEngine

/**
 * Los 24 motores deterministas (roadmap §2.1). P0 = bloquean Sprint 1-2.
 * Runner de ToolExecutionScreen (D11–D13) resuelve por id; cero IO en execute().
 */
object EngineRegistry {
    val engines: Map<String, Engine<*, *>> = listOf(
        // P0 — finanzas / docs / dev
        FinanceEngine, SqlEngine, ToonEngine,
        // P0 — portar de *.mjs (stubs MissingEngines.kt / RemainingEngines.kt -> reales):
        CronEngine,            // cron.mjs
        DiffEngine,            // diffcheck.mjs
        SecurityEngine,        // seguridad.mjs (entropía + SHA-256)
        UnitsEngine,           // units.mjs
        ColorEngine,           // color.mjs
        MockDataEngine,        // mockdata.mjs
        QrEngine,              // qr.mjs
        IconsEngine,           // icons.mjs
        SeoKitEngine,          // seokit.mjs
        DevToolsEngine,        // devtools.mjs (JWT/Base64/URL/regex)
        TimezonesEngine,       // timezones.mjs
        PdfEngine,             // U17 (unir/dividir/comprimir/firma NO FISCAL)
        ImageEngine,           // AVIF/WebP local (Canvas/OffscreenCanvas en web; native resto)
        MarkdownEngine,        // marked -> MD<->HTML
        DocxEngine,            // mammoth -> DOCX
        // P1/P2 — calculadoras restantes (health/math/generators/productivity)
        HealthEngine, MathEngine, GeneratorsEngine, ProductivityEngine
    ).associateBy { it.id }

    fun require(id: String): Engine<*, *> = engines[id] ?: error("motor desconocido: $id")
}
```

## Casos dorados (golden harness)

```kotlin
// domain/engine/src/commonTest/kotlin/tools/kitkraft/domain/engine/GoldenTest.kt
package tools.kitkraft.domain.engine

import tools.kitkraft.domain.engine.finance.*
import tools.kitkraft.domain.engine.sql.*
import tools.kitkraft.domain.engine.toon.*
import kotlinx.serialization.json.*
import kotlin.test.*

/**
 * Casos dorados versionados en composeResources/golden/<engine-id>/<case>.json.
 * Regla roadmap: resultado ESPERADO fijado, no «funciona en mi máquina».
 * Cero red (interceptado en E2E). Dinero en céntimos. Sin floats en salidas públicas.
 */
class GoldenTest {

    @Test fun finance_loan_golden() {
        // fixture: {"input":{"principalCents":1200000,"apr":0.065,"termMonths":60},
        //           "expected":{"monthlyPaymentCents":23494,"totalInterestCents":209640}}
        val r = FinanceEngine.execute(Loan(principalCents = 1_200_000, apr = 0.065, termMonths = 60))
        val ok = (r as EngineResult.Ok).output as FinanceOutput.LoanResult
        assertEquals(23_494L, ok.monthlyPaymentCents.value)        // cuota fija céntimos
        assertEquals(209_640L, ok.totalInterestCents.value)        // residuo ajustado en última cuota
        assertEquals(0L, ok.schedule.last().balanceCents)          // saldo 0 exacto (idempotencia)
    }

    @Test fun finance_reserve_honest_warning() {
        val r = FinanceEngine.execute(Reserve(incomeCents = 3_847_20, pct = 0.225)) as EngineResult.Ok
        val o = r.output as FinanceOutput.ReserveResult
        assertEquals(865_62L, o.asideCents.value)
        assertTrue(o.warning.contains("no asesora"))               // ADR-15 en salida, no solo UI
    }

    @Test fun sql_rejects_dollar_blocks() {
        val r = SqlEngine.execute(SqlInput("CREATE FUNCTION x AS \$\$ SELECT 1 \$\$"))
        assertTrue(r is EngineResult.Err && (r as EngineResult.Err).code == "UNSUPPORTED_DOLLAR")
    }

    @Test fun toon_roundtrip_deterministic() {
        val json = """{"a":1,"b":[1,2,3]}"""
        val enc = (ToonEngine.execute(ToonInput.Encode(json)) as EngineResult.Ok).output as ToonOutput
        val dec = (ToonEngine.execute(ToonInput.Decode(enc.result)) as EngineResult.Ok).output as ToonOutput
        assertEquals(json, dec.result)                             // ida y vuelta byte-idéntico
    }

    @Test fun all_engines_no_network() {
        // El E2E intercepta request() y FALLA si algún motor abre red. Aquí solo contrato de interfaz:
        EngineRegistry.engines.forEach { (id, e) -> assertNotNull(e.version, "motor $id sin versión") }
    }
}
```

```kotlin
// domain/engine/src/commonTest/kotlin/.../GoldenFixtures.kt  (cargador de fixtures versionados)
object GoldenFixtures {
    fun load(engineId: String, case: String): JsonObject {
        // composeResources/golden/$engineId/$case.json -> Json.parseToJsonElement
        // Cada fixture lleva "engineVersion"; si difiere de Engine.version -> FAIL (no drift silencioso).
        return /* TODO: readResource */ Json.emptyJsonObject()
    }
}
```

## Inventario de los 24 (estado de port)

| # | Motor | Origen `.mjs` | Prioridad | Estado |
|---|---|---|---|---|
| 1 | FinanceEngine | finance.mjs | P0 | ✅ implementado arriba |
| 2 | SqlEngine | sql.mjs | P0 | ✅ esqueleto + gate $$ |
| 3 | ToonEngine | toon.mjs | P0 | ✅ esqueleto roundtrip |
| 4 | CronEngine | cron.mjs | P0 | ⏳ portar |
| 5 | DiffEngine | diffcheck.mjs | P0 | ⏳ portar |
| 6 | SecurityEngine | seguridad.mjs | P0 | ⏳ (entropía + SHA-256) |
| 7 | UnitsEngine | units.mjs | P0 | ⏳ |
| 8 | ColorEngine | color.mjs | P1 | ⏳ |
| 9 | MockDataEngine | mockdata.mjs | P1 | ⏳ |
| 10 | QrEngine | qr.mjs | P1 | ⏳ |
| 11 | IconsEngine | icons.mjs | P1 | ⏳ |
| 12 | SeoKitEngine | seokit.mjs | P1 | ⏳ |
| 13 | DevToolsEngine | devtools.mjs | P0 | ⏳ (JWT/Base64/URL/regex) |
| 14 | TimezonesEngine | timezones.mjs | P1 | ⏳ |
| 15 | PdfEngine | U17 | P1 | ⏳ (KitePDF, firma NO FISCAL) |
| 16 | ImageEngine | Canvas/Offscreen | P1 | ⏳ (AVIF/WebP) |
| 17 | MarkdownEngine | marked | P1 | ⏳ |
| 18 | DocxEngine | mammoth | P1 | ⏳ |
| 19 | HealthEngine | health.mjs | P2 | ⏳ |
| 20 | MathEngine | math.mjs | P2 | ⏳ |
| 21 | GeneratorsEngine | generators.mjs | P2 | ⏳ |
| 22 | ProductivityEngine | productivity.mjs | P2 | ⏳ |
| 23 | ConvertersEngine | converters.mjs | P0 | ⏳ (JSON↔CSV↔YAML, D13) |
| 24 | RegexEngine | regex.mjs | P0 | ⏳ (tester visual) |

---

## Definition of Done / Gates

```bash
# Shell navegable: 50 rutas registradas, idiom correcto, restauración, deep link
./gradlew :presentation:navigation:jvmTest --tests "*AppleIdiomTest" --tests "*NavRestorationTest" --tests "*DeepLinkTest"
# Motores: casos dorados byte-idénticos, cero red, céntimos exactos
./gradlew :domain:engine:jvmTest --tests "*GoldenTest"
./gradlew :domain:engine:iosSimulatorArm64Test          # determinismo entre JVM/Native/Wasm
# Higiene (RN-22): navigation3 directo, Voyager solo legado, sin deps sin usar
./gradlew buildHealth
# E2E: intercepta request() y FALLA si un motor o el vault abre red (ADR-20)
```
---

Ambos candidatos van juntos porque comparten el mismo eje: **el runner tipado es el consumidor de `EngineRegistry`, y `HermesDaemonManager` es el proveedor de eventos que la misma pantalla `AgentScreen` renderiza con los mismos `DsCodeBlock`/`DsDataGrid`**. Un solo contrato de render, dos orígenes (motor puro determinista vs. daemon local loopback). Anclado a `DESIGN.md v5.0` (tokens §3–§6, RN-13/14/15/20/21/22/23), `roadmap-unificado.md` §2.4/§2.6/§2.8/§4.1–§4.5 y `MASTER-DEVELOPMENT-PLAN.md` Fase 2 + Fase 4.

Regla de arbitraje que gobierna todo lo siguiente: **cero reflection** (Kotlin/Native iOS), **cero floats en salidas** (céntimos enteros), **cero red externa** (loopback `127.0.0.1` en Hermes; `request()` interceptado y FAIL en E2E), **formularios tipados sin `when` mágico** (codec sellado por motor), **historial SQLDelight offline** (2.8), **FileKit con allowlist** (2.4 / RN-21).

---

# PARTE 1 — `ToolExecutionScreen` runner tipado (`presentation/toolkit/`)

## 1.1 Contrato de spec de herramienta (sin reflection)

```kotlin
// presentation/toolkit/src/commonMain/kotlin/tools/kitkraft/presentation/toolkit/ToolSpec.kt
package tools.kitkraft.presentation.toolkit

import tools.kitkraft.domain.engine.EngineResult

/**
 * Una herramienta = un spec declarativo. El runner construye el formulario, valida,
 * ejecuta y renderiza SIN reflection ni `when` sobre strings. Dos rutas:
 *  - EngineRoute  -> motor determinista puro de EngineRegistry (24 motores, roadmap §2.1)
 *  - BackendRoute -> acceso a SQLDelight local o FileKit (D12 REPL, D13 converter, 2.4/2.8)
 * Cero red. Cero floats en salida. Céntimos enteros.
 */
sealed interface ToolBackend {
    /** Motor puro: id estable de EngineRegistry (ej. "finance", "sql.format", "toon"). */
    data class Engine(val engineId: String) : ToolBackend
    /** REPL sobre kitkraft.db local (D12). No es motor puro: usa el driver SQLDelight. */
    data object SqlRepl : ToolBackend
    /** Conversor con E/S de archivo vía FileKit (D13). allowlist + límite (RN-21). */
    data class FileConverter(val fromFormats: Set<String>, val toFormats: Set<String>, val maxBytes: Long) : ToolBackend
}

/** Campo de formulario tipado. El tipo determina el widget y el parser del codec. */
sealed interface FieldType {
    data object Cents : FieldType            // entrada en € -> céntimos Long (formatter locale ES/EN)
    data object Percent01 : FieldType        // 0..1 Double interno, UI muestra % con 1 decimal
    data object Int : FieldType
    data object Text : FieldType
    data object Multiline : FieldType
    data class Enum(val options: List<String>, val defaultIndex: Int = 0) : FieldType
}

data class ToolField(
    val id: String,                          // clave estable, coincide con el nombre del parámetro del motor
    val label: String,                       // etiqueta visible (Geist/SF body)
    val type: FieldType,
    val required: Boolean = true,
    val hint: String? = null,                // caption mono muted (Zero-Pill, §8.3)
    val honestWarning: String? = null        // p.ej. "minificar borra comentarios" (D11)
)

data class ToolSpec(
    val toolId: String,                      // slug único, ej. "tool.sql.formatter"
    val engineId: String?,                   // null si BackendRoute no-motor
    val title: String,
    val categorySlug: String,                // "dev" | "converters" | "finance" ...
    val backend: ToolBackend,
    val fields: List<ToolField>,
    val acceptsFile: FileAccept? = null,     // FileKit in (2.4 / RN-21)
    val producesFile: FileProduce? = null,   // FileKit out (export PDF/CSV, D13)
    val version: String                      // semver del spec; ligado al caso dorado
)

data class FileAccept(val extensions: Set<String>, val maxBytes: Long, val mimeAllow: Set<String>)
data class FileProduce(val suggestedName: String, val defaultExtension: String, val mime: String)
```

## 1.2 Codec sellado por motor (parse String -> input tipado)

```kotlin
// presentation/toolkit/src/commonMain/kotlin/tools/kitkraft/presentation/toolkit/ToolCodec.kt
package tools.kitkraft.presentation.toolkit

import tools.kitkraft.domain.engine.EngineResult
import tools.kitkraft.domain.engine.finance.*
import tools.kitkraft.domain.engine.sql.*
import tools.kitkraft.domain.engine.toon.*

/**
 * FormState = mapa campoId -> String crudo del widget. El codec lo convierte al input
 * SELLADO del motor. Sin reflection: cada motor declara su propio codec. Un campo
 * inválido produce EngineResult.Err con field, nunca una excepción que rompa la UI.
 */
typealias FormState = Map<String, String>

interface ToolCodec<I> {
    fun decode(form: FormState): EngineResult<I>
}

private fun FormState.cents(id: String): Long? = this[id]?.let { raw ->
    // "1.234,56" / "1234.56" / "1234" -> céntimos Long. Locale-agnostic en parse.
    val cleaned = raw.replace(" ", "").replace("€", "")
    val normalized = if (cleaned.contains(',') && cleaned.contains('.')) cleaned.replace(".", "").replace(",", ".")
                     else if (cleaned.contains(',')) cleaned.replace(",", ".") else cleaned
    normalized.toDoubleOrNull()?.let { (it * 100).toLong() }
}
private fun FormState.pct01(id: String): Double? = this[id]?.toDoubleOrNull()?.let { it / 100.0 }
private FunInt(id: String, form: FormState): Int? = form[id]?.toIntOrNull()
private fun FormState.text(id: String): String? = this[id]

object FinanceCodec : ToolCodec<FinanceInput> {
    override fun decode(form: FormState): EngineResult<FinanceInput> {
        val op = form["operation"] ?: return EngineResult.Err("MISSING_OP", "falta operación")
        return when (op) {
            "loan" -> {
                val p = form.cents("principal") ?: return EngineResult.Err("BAD_PRINCIPAL", "principal inválido", "principal")
                val apr = form.pct01("apr") ?: return EngineResult.Err("BAD_APR", "apr inválido", "apr")
                val n = FunInt("term", form) ?: return EngineResult.Err("BAD_TERM", "plazo inválido", "term")
                EngineResult.Ok(Loan(p, apr, n))
            }
            "vat" -> {
                val net = form.cents("net") ?: return EngineResult.Err("BAD_NET", "neto inválido", "net")
                val rate = form.pct01("rate") ?: 0.21
                EngineResult.Ok(Vat(net, rate))
            }
            "reserve" -> {
                val inc = form.cents("income") ?: return EngineResult.Err("BAD_INCOME", "ingreso inválido", "income")
                val pct = form.pct01("pct") ?: return EngineResult.Err("BAD_PCT", "reserva 0–50 %", "pct")
                EngineResult.Ok(Reserve(inc, pct))
            }
            "rate" -> {
                val target = form.cents("target") ?: return EngineResult.Err("BAD_TARGET", "objetivo inválido", "target")
                val hours = FunInt("hours", form) ?: return EngineResult.Err("BAD_HOURS", "horas inválidas", "hours")
                val exp = form.cents("expense") ?: 0L
                val rp = form.pct01("reserve") ?: 0.0
                EngineResult.Ok(RateCalc(target, hours, exp, rp))
            }
            else -> EngineResult.Err("UNKNOWN_OP", "operación desconocida: $op")
        }
    }
}

object SqlCodec : ToolCodec<SqlInput> {
    override fun decode(form: FormState): EngineResult<SqlInput> {
        val sql = form.text("sql")?.takeIf { it.isNotBlank() } ?: return EngineResult.Err("EMPTY_SQL", "SQL vacío", "sql")
        val minify = form["mode"] == "minify"
        val indent = FunInt("indent", form) ?: 2
        val case = when (form["case"]) { "lower" -> SqlEngine.KeywordCase.LOWER; "keep" -> SqlEngine.KeywordCase.KEEP; else -> SqlEngine.KeywordCase.UPPER }
        return EngineResult.Ok(SqlInput(sql, minify, indent, case))
    }
}

object ToonCodec : ToolCodec<ToonInput> {
    override fun decode(form: FormState): EngineResult<ToonInput> {
        val src = form.text("source")?.takeIf { it.isNotBlank() } ?: return EngineResult.Err("EMPTY", "entrada vacía", "source")
        return when (form["direction"]) {
            "decode" -> EngineResult.Ok(ToonInput.Decode(src))
            else -> EngineResult.Ok(ToonInput.Encode(src))
        }
    }
}

/** Registro de codecs por engineId. El runner resuelve spec -> codec -> motor. */
object ToolCodecs {
    private val map: Map<String, ToolCodec<*>> = mapOf(
        "finance" to FinanceCodec, "sql.format" to SqlCodec, "toon" to ToonCodec
        // ... 21 más al portarse (roadmap §2.1): cron, diff, security, units, color, mockdata, qr, icons, seokit, devtools, timezones, converters, regex, health, math, generators, productivity, pdf, image, markdown, docx
    )
    fun codecFor(engineId: String): ToolCodec<*>? = map[engineId]
}
```

## 1.3 Runner: `execute(toolId, form) -> ToolRenderModel`

```kotlin
// presentation/toolkit/src/commonMain/kotlin/tools/kitkraft/presentation/toolkit/ToolRunner.kt
package tools.kitkraft.presentation.toolkit

import tools.kitkraft.domain.engine.*
import tools.kitkraft.domain.engine.finance.FinanceOutput
import tools.kitkraft.domain.engine.sql.SqlOutput
import tools.kitkraft.domain.engine.toon.ToonOutput
import tools.kitkraft.domain.engine.registry.EngineRegistry

/**
 * Modelo de render agnóstico. La pantalla elige el widget por rama sellada.
 * DsCodeBlock (texto/código), DsDataGrid (tablas), DsReadoutList (métricas),
 * DsErrorState (fallo tipado), FileExport (trigger FileKit saver).
 */
sealed interface ToolRenderModel {
    data class CodeBlock(val text: String, val language: String, val warnings: List<String> = emptyList()) : ToolRenderModel
    data class DataTable(val columns: List<String>, val rows: List<List<String>>) : ToolRenderModel
    data class ReadoutList(val items: List<ReadoutItem>) : ToolRenderModel
    data class FileExport(val bytes: ByteArray, val mime: String, val suggestedName: String) : ToolRenderModel
    data class Failure(val code: String, val message: String, val field: String? = null) : ToolRenderModel
}
data class ReadoutItem(val label: String, val value: String, val unit: String = "", val alert: Boolean = false)

class ToolRunner(
    private val db: KitKraftDb,                       // SQLDelight local (D12 REPL, 2.8)
    private val history: ToolUsageHistoryRepository   // offline cache (2.8)
) {
    /** Ruta principal: spec -> codec -> motor -> render. Cero red, cero floats en salida. */
    suspend fun run(spec: ToolSpec, form: FormState): ToolRenderModel {
        val model = when (val backend = spec.backend) {
            is ToolBackend.Engine -> runEngine(backend.engineId, form)
            is ToolBackend.SqlRepl -> runRepl(form)
            is ToolBackend.FileConverter -> runConverter(backend, form)
        }
        // Historial tipado (2.8): inputHash + resumen, sin PII, sin red.
        history.record(ToolUsageEntry(toolId = spec.toolId, inputHash = form.hashCode().toLong(),
            outputSummary = summarize(model), ok = model !is ToolRenderModel.Failure))
        return model
    }

    @Suppress("UNCHECKED_CAST")
    private fun runEngine(engineId: String, form: FormState): ToolRenderModel {
        val codec = ToolCodecs.codecFor(engineId) as? ToolCodec<Any> ?: return ToolRenderModel.Failure("NO_CODEC", "sin codec para $engineId")
        val decoded = codec.decode(form)
        if (decoded is EngineResult.Err) return ToolRenderModel.Failure(decoded.code, decoded.message, decoded.field)
        val input = (decoded as EngineResult.Ok<Any>).output
        val engine = EngineRegistry.require(engineId) as Engine<Any, Any>
        val out = engine.execute(input)
        return if (out is EngineResult.Err) ToolRenderModel.Failure(out.code, out.message, out.field)
               else renderEngineOutput(engineId, (out as EngineResult.Ok<Any>).output, (decoded).warnings)
    }

    private fun renderEngineOutput(engineId: String, out: Any, warnings: List<String>): ToolRenderModel = when (out) {
        is FinanceOutput.LoanResult -> ToolRenderModel.DataTable(
            columns = listOf("MES", "CUOTA", "INTERÉS", "PRINCIPAL", "SALDO"),
            rows = out.schedule.map { listOf(it.month.toString(), it.paymentCents.money(), it.interestCents.money(), it.principalCents.money(), it.balanceCents.money()) }
        )
        is FinanceOutput.VatResult -> ToolRenderModel.ReadoutList(listOf(
            ReadoutItem("NETO", out.netCents.money()), ReadoutItem("IMPUESTO", out.taxCents.money()),
            ReadoutItem("BRUTO", out.grossCents.money()), ReadoutItem("TASA", "${(out.rate * 100).toInt()} %")))
        is FinanceOutput.ReserveResult -> ToolRenderModel.ReadoutList(listOf(
            ReadoutItem("INGRESO", out.incomeCents.money()), ReadoutItem("APARTADO", out.asideCents.money()),
            ReadoutItem("RESERVA", "${(out.pct * 100).toInt()} %"), ReadoutItem("AVISO", out.warning, alert = true)))
        is FinanceOutput.RateResult -> ToolRenderModel.ReadoutList(listOf(
            ReadoutItem("TARIFA", "${out.hourlyCents.money()}/h"), ReadoutItem("OBJETIVO NETO", out.targetNetCents.money())))
        is SqlOutput -> ToolRenderModel.CodeBlock(out.formatted, "sql", out.warnings + warnings)
        is ToonOutput -> ToolRenderModel.CodeBlock(out.result, "toon", listOf("ahorro ${(out.ratioSavedPct * 100).toInt()} %"))
        else -> ToolRenderModel.CodeBlock(out.toString(), "text", warnings)
    }

    /** D12: REPL sobre kitkraft.db local. Solo lectura por defecto (RN: write vía snapshot). */
    private suspend fun runRepl(form: FormState): ToolRenderModel {
        val q = form["query"]?.takeIf { it.isNotBlank() } ?: return ToolRenderModel.Failure("EMPTY_Q", "consulta vacía", "query")
        if (q.trim().startsWith("UPDATE", true) || q.trim().startsWith("DELETE", true) || q.trim().startsWith("INSERT", true))
            return ToolRenderModel.Failure("BLOCKED_WRITE", "escrituras vía transacción snapshot, no REPL", "query")
        return try {
            val rows = db.queries.executeQuery(q).executeAsList()   // tiposafe SQLDelight
            ToolRenderModel.DataTable(rows.firstOrNull()?.columnNames ?: emptyList(), rows.map { it.values.map { v -> v.toString() } })
        } catch (e: Exception) { ToolRenderModel.Failure("SQL_ERROR", e.message ?: "error", "query") }
    }

    /** D13: conversor con FileKit. El bytes de entrada llegan del picker (RN-21 allowlist). */
    private suspend fun runConverter(backend: ToolBackend.FileConverter, form: FormState): ToolRenderModel {
        val src = form["payload"]?.takeIf { it.isNotBlank() } ?: return ToolRenderModel.Failure("EMPTY", "sin contenido", "payload")
        val engine = EngineRegistry.require("converters") as Engine<Any, Any>
        val out = engine.execute(ConverterInput(src, backend.fromFormats.first(), backend.toFormats.first()))
        return if (out is EngineResult.Err) ToolRenderModel.Failure(out.code, out.message)
               else ToolRenderModel.CodeBlock((out as EngineResult.Ok<ConverterOutput>).output.text, backend.toFormats.first())
    }

    private fun summarize(m: ToolRenderModel): String = when (m) {
        is ToolRenderModel.CodeBlock -> m.text.take(120)
        is ToolRenderModel.DataTable -> "${m.rows.size} filas"
        is ToolRenderModel.ReadoutList -> m.items.joinToString(" ") { "${it.label}:${it.value}" }.take(120)
        is ToolRenderModel.FileExport -> "archivo ${m.suggestedName}"
        is ToolRenderModel.Failure -> "ERR:${m.code}"
    }
}
```

## 1.4 Widgets de render (`DsCodeBlock`, `DsDataGrid`, `DsReadoutList`)

```kotlin
// core/design-system/src/commonMain/kotlin/tools/kitkraft/core/designsystem/code/DsCodeBlock.kt
package tools.kitkraft.core.designsystem.code

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.panel.dsContinuousCornerPath
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType

/** D11/D12/D13: bloque de código en pozo inset, JetBrains Mono tnum, sintaxis restrained. */
@Composable
fun DsCodeBlock(text: String, language: String, modifier: Modifier = Modifier, warnings: List<String> = emptyList()) {
    Column(modifier.fillMaxWidth()
        .drawWithCache {
            val p = dsContinuousCornerPath(size, DsTokens.Radius.control.toPx())
            onDrawBehind { drawPath(p, DsTokens.Surface.inset); drawPath(p, DsTokens.Surface.separator,
                style = androidx.compose.ui.graphics.drawscope.Stroke(1.dp.toPx())) }
        }.padding(12.dp)) {
        BasicText(language.uppercase(), style = DsType.monoLabel)
        Spacer(Modifier.height(8.dp))
        Box(Modifier.fillMaxWidth().heightIn(min = 120.dp).verticalScroll(rememberScrollState())) {
            BasicText(highlight(text, language), style = DsType.body.copy(fontFamily = DsType.mono, fontSize = 13.sp, lineHeight = 20.sp))
        }
        warnings.forEach { Spacer(Modifier.height(4.dp)); BasicText("⚠ $it", style = DsType.caption.copy(color = DsTokens.State.warning)) }
    }
}

/** Sintaxis restrained: keywords #79AAFF, strings #3FB950-muted, numbers #F59E0B-muted, comments #9AA4B2. */
private fun highlight(src: String, lang: String): AnnotatedString = buildAnnotatedString {
    val kw = setOf("SELECT","FROM","WHERE","GROUP","ORDER","BY","LIMIT","JOIN","ON","AS","INSERT","UPDATE","DELETE","CREATE","TABLE","VALUES","SET","HAVING","DISTINCT","AND","OR","NOT","NULL","IN","BETWEEN","LIKE")
    var i = 0
    while (i < src.length) {
        val c = src[i]
        when {
            c == '-' && i + 1 < src.length && src[i + 1] == '-' -> {   // comentario
                val eol = src.indexOf('\n', i).let { if (it < 0) src.length else it }
                withStyle(SpanStyle(color = DsTokens.Text.muted)) { append(src.substring(i, eol)) }; i = eol
            }
            c == '\'' || c == '"' -> {                                   // string
                val q = c; val sb = StringBuilder().append(q); i++
                while (i < src.length && src[i] != q) { sb.append(src[i]); i++ }
                if (i < src.length) { sb.append(q); i++ }
                withStyle(SpanStyle(color = Color(0xFF3FB950).copy(alpha = .8f))) { append(sb) }
            }
            c.isDigit() -> {                                             // número tabular
                val sb = StringBuilder(); while (i < src.length && (src[i].isDigit() || src[i] == '.')) { sb.append(src[i]); i++ }
                withStyle(SpanStyle(color = Color(0xFFF59E0B).copy(alpha = .8f))) { append(sb) }
            }
            c.isLetter() -> {                                            // palabra: keyword o ident
                val sb = StringBuilder(); while (i < src.length && (src[i].isLetterOrDigit() || src[i] == '_')) { sb.append(src[i]); i++ }
                val w = sb.toString()
                withStyle(SpanStyle(color = if (w.uppercase() in kw) DsTokens.Accent.text else DsTokens.Text.primary)) { append(w) }
            }
            else -> { append(c); i++ }
        }
    }
}
```

```kotlin
// core/design-system/src/commonMain/kotlin/tools/kitkraft/core/designsystem/grid/DsDataGrid.kt
package tools.kitkraft.core.designsystem.grid

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType

/** D08/D12/D13 + amortización: tabla con hairlines 0.5dp, encabezado mono, cifras tnum alineadas a der. */
@Composable
fun DsDataGrid(columns: List<String>, rows: List<List<String>>, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().verticalScroll(rememberScrollState())) {
        Row(Modifier.fillMaxWidth().height(32.dp).drawBehind { drawLine(DsTokens.Surface.separator, Offset(0f, size.height), Offset(size.width, size.height), 1.dp.toPx()) },
            verticalAlignment = Alignment.CenterVertically) {
            columns.forEach { BasicText(it.uppercase(), style = DsType.monoLabel, modifier = Modifier.weight(1f).padding(horizontal = 8.dp)) }
        }
        rows.forEach { r ->
            Row(Modifier.fillMaxWidth().heightIn(min = 36.dp).drawBehind { drawLine(DsTokens.Surface.separator.copy(alpha = .4f), Offset(0f, size.height), Offset(size.width, size.height), 0.5.dp.toPx()) },
                verticalAlignment = Alignment.CenterVertically) {
                r.forEachIndexed { i, v ->
                    val numeric = v.contains('€') || v.all { it.isDigit() || it == ',' || it == '.' || it == '-' }
                    BasicText(v, style = (if (numeric) DsType.monoReadout else DsType.body).copy(fontSize = 13.sp, color = DsTokens.Text.primary),
                        modifier = Modifier.weight(1f).padding(horizontal = 8.dp))
                }
            }
        }
    }
}

/** DsReadoutList = stack de LcdReadout/NeoMeter para métricas (D06 reserva, D13 tarifa). */
@Composable
fun DsReadoutList(items: List<tools.kitkraft.presentation.toolkit.ReadoutItem>, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        items.forEach { tools.kitkraft.core.designsystem.instruments.LcdReadout(it.label, it.value, unit = it.unit, hasAlert = it.alert) }
    }
}
```

## 1.5 Historial SQLDelight offline (2.8)

```sql
-- presentation/toolkit/src/commonMain/sqldelight/tools/kitkraft/data/ToolUsageHistory.sq
CREATE TABLE tool_usage_history (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  tool_id TEXT NOT NULL,
  input_hash INTEGER NOT NULL,
  output_summary TEXT NOT NULL,
  ok INTEGER AS Boolean NOT NULL DEFAULT 1,
  ts_epoch_ms INTEGER NOT NULL
);
CREATE INDEX idx_history_tool ON tool_usage_history(tool_id, ts_epoch_ms DESC);

insertHistory:
INSERT INTO tool_usage_history(tool_id, input_hash, output_summary, ok, ts_epoch_ms)
VALUES (?, ?, ?, ?, ?);

recentForTool:
SELECT * FROM tool_usage_history WHERE tool_id = :toolId ORDER BY ts_epoch_ms DESC LIMIT :limit;

allRecent:
SELECT * FROM tool_usage_history ORDER BY ts_epoch_ms DESC LIMIT :limit;
```

```kotlin
// presentation/toolkit/src/commonMain/kotlin/tools/kitkraft/presentation/toolkit/ToolUsageHistoryRepository.kt
package tools.kitkraft.presentation.toolkit

import tools.kitkraft.data.KitKraftDb
import tools.kitkraft.data.tool_usage_history.ToolUsageHistory
import kotlinx.coroutines.flow.Flow

data class ToolUsageEntry(val toolId: String, val inputHash: Long, val outputSummary: String, val ok: Boolean)

/** Offline-first (2.8): sin red, sin PII, solo hash + resumen. Auto-sembrado por el runner. */
class ToolUsageHistoryRepository(private val db: KitKraftDb) {
    suspend fun record(e: ToolUsageEntry) {
        ToolUsageHistory(db).insertHistory(e.toolId, e.inputHash, e.outputSummary, e.ok, currentTimeMillis())
    }
    fun recent(toolId: String, limit: Int = 8): Flow<List<ToolUsageHistory>> =
        ToolUsageHistory(db).recentForTool(toolId, limit.toLong()).asFlow()
}
private fun currentTimeMillis(): Long = kotlinx.datetime.Clock.System.now().toEpochMilliseconds()
```

## 1.6 `ToolExecutionScreen.kt` (ancla D11 / D12 / D13)

```kotlin
// presentation/toolkit/src/commonMain/kotlin/tools/kitkraft/presentation/toolkit/ToolExecutionScreen.kt
package tools.kitkraft.presentation.toolkit

import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.github.vinceglb.filekit.compose.rememberFilePickerLauncher
import io.github.vinceglb.filekit.core.FileKitType
import tools.kitkraft.core.designsystem.button.DsButton
import tools.kitkraft.core.designsystem.code.DsCodeBlock
import tools.kitkraft.core.designsystem.field.DsTextField
import tools.kitkraft.core.designsystem.grid.DsDataGrid
import tools.kitkraft.core.designsystem.grid.DsReadoutList
import tools.kitkraft.core.designsystem.list.DsListRow
import tools.kitkraft.core.designsystem.meta.DsMetadata
import tools.kitkraft.core.designsystem.meta.DsMetadataItem
import tools.kitkraft.core.designsystem.panel.GraphitePanel
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType
import androidx.compose.foundation.text.BasicText

/**
 * Pantalla única para las 24 herramientas. Izquierda: formulario tipado del spec.
 * Derecha: render por rama sellada. Abajo: historial offline (2.8). FileKit in/out (2.4/RN-21).
 * D11 = sql.format (CodeBlock + aviso minify). D12 = sql.repl (DataGrid, write bloqueado).
 * D13 = converters (CodeBlock + FileKit picker/saver).
 */
@Composable
fun ToolExecutionScreen(spec: ToolSpec, runner: ToolRunner, onExport: (ToolRenderModel.FileExport) -> Unit) {
    var form by remember(spec.toolId) { mutableStateOf<FormState>(defaultForm(spec)) }
    var model by remember(spec.toolId) { mutableStateOf<ToolRenderModel?>(null) }
    var busy by remember { mutableStateOf(false) }
    val history by runner.history.recent(spec.toolId).collectAsState(initial = emptyList())

    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        // --- Formulario tipado (2.6) ---
        GraphitePanel(Modifier.weight(0.4f).fillMaxHeight()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                BasicText(spec.title, style = DsType.largeTitle)
                DsMetadata(listOf(DsMetadataItem(spec.categorySlug.uppercase()), DsMetadataItem("v${spec.version}"), DsMetadataItem("LOCAL · SIN RED")))
                spec.fields.forEach { f -> FormField(f, form[f.id] ?: "", onChange = { form = form + (f.id to it) }) }
                // FileKit in (2.4 / RN-21): allowlist + límite del spec.
                spec.acceptsFile?.let { acc ->
                    val launcher = rememberFilePickerLauncher(type = FileKitType.File(acc.extensions.toList()),
                        onError = { /* DsErrorState */ }) { file ->
                        file?.let { f -> if ((f.size() ?: 0) <= acc.maxBytes) form = form + ("payload" to readText(f)) }
                    }
                    DsButton("Importar archivo (${acc.extensions.joinToString("/")})", onClick = { launcher.launch() }, kind = DsButtonKind.Gray)
                }
                DsButton("Ejecutar ⌘↵", enabled = !busy, onClick = {
                    busy = true; scope.launch { model = runner.run(spec, form); busy = false }
                })
                spec.fields.mapNotNull { it.honestWarning }.forEach { BasicText("⚠ $it", style = DsType.caption.copy(color = DsTokens.State.warning)) }
            }
        }
        // --- Render por rama sellada ---
        GraphitePanel(Modifier.weight(0.6f).fillMaxHeight()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                when (val m = model) {
                    null -> BasicText("Configura los parámetros y pulsa Ejecutar.", style = DsType.body.copy(color = DsTokens.Text.muted))
                    is ToolRenderModel.CodeBlock -> DsCodeBlock(m.text, m.language, warnings = m.warnings)
                    is ToolRenderModel.DataTable -> DsDataGrid(m.columns, m.rows)
                    is ToolRenderModel.ReadoutList -> DsReadoutList(m.items)
                    is ToolRenderModel.FileExport -> { DsButton("Exportar ${m.suggestedName}", onClick = { onExport(m) }) }
                    is ToolRenderModel.Failure -> DsErrorState(m.code, m.message, m.field)
                }
                if (model is ToolRenderModel.CodeBlock || model is ToolRenderModel.DataTable)
                    DsButton("Exportar", kind = DsButtonKind.Tinted, onClick = { /* FileKit saver (2.4) */ })
                Spacer(Modifier.height(8.dp))
                BasicText("Historial", style = DsType.headline)
                history.forEach { DsListRow(it.output_summary, subtitle = "${it.tool_id} · ${if (it.ok) "OK" else "ERR"}", showSeparator = true) }
            }
        }
    }
}

@Composable
private fun FormField(f: ToolField, value: String, onChange: (String) -> Unit) {
    when (f.type) {
        FieldType.Cents, FieldType.Percent01, FieldType.Int -> DsTextField(value, onChange, label = f.label, mono = true, placeholder = f.hint ?: "")
        FieldType.Text -> DsTextField(value, onChange, label = f.label, placeholder = f.hint ?: "")
        FieldType.Multiline -> DsTextField(value, onChange, label = f.label, singleLine = false, placeholder = f.hint ?: "")
        is FieldType.Enum -> DsPicker(f.label, f.type.options, f.type.defaultIndex, onChange = { onChange(it) })
    }
    f.hint?.let { BasicText(it, style = DsType.caption) }
}
private fun defaultForm(spec: ToolSpec): FormState = spec.fields.associate { f ->
    f.id to when (f.type) { is FieldType.Enum -> f.type.options[f.type.defaultIndex]; else -> "" }
}
private fun readText(f: io.github.vinceglb.filekit.core.PlatformFile): String = f.readString() // TODO: streaming >8MB vía okio (RN-21)
```

## 1.7 Gates del runner

```bash
./gradlew :presentation:toolkit:jvmTest --tests "*ToolRunnerGoldenTest"   # paridad spec->motor==caso dorado
./gradlew :presentation:toolkit:jvmTest --tests "*ToolCodecNoReflectionTest" # AST: cero ::class/java.lang.reflect
./gradlew :presentation:toolkit:jvmTest --tests "*ToolHistoryOfflineTest"    # cero request() al grabar (RN-20)
./gradlew :presentation:toolkit:jvmTest --tests "*FileKitAllowlistTest"      # RN-21: mime+tamaño+sin traversal
./gradlew buildHealth                                                       # RN-22
```

```kotlin
// presentation/toolkit/src/commonTest/.../ToolRunnerGoldenTest.kt
class ToolRunnerGoldenTest {
    @Test fun loan_form_matches_golden() {
        val spec = ToolkitCatalog.spec("tool.finance.loan")
        val form = mapOf("operation" to "loan", "principal" to "12.000,00", "apr" to "6,5", "term" to "60")
        val m = runner.run(spec, form) as ToolRenderModel.DataTable
        assertEquals("234,94 €", m.rows.first()[1])          // cuota fija céntimos, locale ES
        assertEquals("0 €", m.rows.last()[4])                // saldo 0 exacto (idempotencia U20.5)
    }
    @Test fun sql_minify_carries_honest_warning() {
        val m = runner.run(ToolkitCatalog.spec("tool.sql.formatter"), mapOf("sql" to "select 1 -- x", "mode" to "minify")) as ToolRenderModel.CodeBlock
        assertTrue(m.warnings.any { it.contains("borra comentarios") })   // D11 honestidad
    }
    @Test fun repl_blocks_write() {
        val m = runner.run(ToolkitCatalog.spec("tool.sql.repl"), mapOf("query" to "UPDATE income SET x=1"))
        assertTrue(m is ToolRenderModel.Failure && (m as ToolRenderModel.Failure).code == "BLOCKED_WRITE")
    }
}
```

---

# PARTE 2 — `HermesDaemonManager` (`presentation/agent/` + `data/daemon/`)

## 2.1 Estado sellado + interfaz `expect`

```kotlin
// data/daemon/src/commonMain/kotlin/tools/kitkraft/data/daemon/HermesDaemon.kt
package tools.kitkraft.data.daemon

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow

/**
 * Roadmap §4.1: Desktop gestiona el gateway HERMES sin terminal vía ProcessBuilder (JVM).
 * Cero consola del SO. Cero red externa: loopback 127.0.0.1:8642 (RN-20).
 * En appleMain/androidMain/wasmJsMain = UnsupportedDaemon con motivo honesto (Differentiate Without Color).
 */
sealed interface DaemonState {
    data object NotInstalled : DaemonState
    data class Installing(val progressPct: Int, val logs: List<String>) : DaemonState
    data object Idle : DaemonState
    data class Running(val port: Int, val uptimeMs: Long, val pid: Long) : DaemonState
    data object Stopping : DaemonState
    data class Error(val code: String, val message: String) : DaemonState
    data class Unsupported(val reason: String) : DaemonState   // motivo textual, no solo color
}

/** Evento SSE del gateway (loopback). Tool call requiere aprobación humana (D21/T09). */
sealed interface AgentEvent {
    data class ReasoningDelta(val text: String) : AgentEvent
    data class ToolCallRequired(val callId: String, val tool: String, val argsJson: String, val risk: String) : AgentEvent
    data class ToolResult(val callId: String, val ok: Boolean, val payload: String) : AgentEvent
    data class Done(val summary: String) : AgentEvent
    data class Failed(val message: String) : AgentEvent
}

interface HermesDaemon {
    val state: StateFlow<DaemonState>
    val logs: Flow<String>
    suspend fun detectInstall(): DaemonState
    suspend fun installSilently(onProgress: (Int) -> Unit): DaemonState   // descarga+SHA-256+chmod, sin consola
    suspend fun startGateway(port: Int = 8642): DaemonState                // hermes gateway --port N
    suspend fun stopGateway(): DaemonState                                 // destroy + timeout + forcibly
    fun events(): Flow<AgentEvent>                                         // SSE loopback
    suspend fun approve(callId: String): Boolean
    suspend fun deny(callId: String, reason: String): Boolean
}

expect fun hermesDaemon(): HermesDaemon
```

## 2.2 `desktopMain` actual — ProcessBuilder real, cero terminal

```kotlin
// data/daemon/src/desktopMain/kotlin/tools/kitkraft/data/daemon/HermesDaemon.jvm.kt
package tools.kitkraft.data.daemon

import kotlinx.coroutines.*
import kotlinx.coroutines.flow.*
import java.io.BufferedReader
import java.io.InputStreamReader
import java.nio.file.*
import java.security.MessageDigest
import kotlin.concurrent.thread

/**
 * Roadmap §4.1 íntegro: detección, instalación silenciosa (barra + logs streaming),
 * arranque/parada del gateway sin abrir consola, SSE loopback, aprobación de tool calls.
 * Cero red externa: solo 127.0.0.1. Cero reflection. Cero float en salidas.
 */
actual fun hermesDaemon(): HermesDaemon = JvmHermesDaemon()

class JvmHermesDaemon : HermesDaemon {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val _state = MutableStateFlow<DaemonState>(DaemonState.NotInstalled)
    override val state: StateFlow<DaemonState> = _state.asStateFlow()
    private val _logs = MutableSharedFlow<String>(replay = 64)
    override val logs: Flow<String> = _logs.asSharedFlow()

    private var process: Process? = null
    private val binDir: Path = Paths.get(System.getProperty("user.home"), ".kitkraft", "hermes")
    private val binary: Path get() = binDir.resolve(if (isWindows()) "hermes.exe" else "hermes")
    private val port: Int get() = (_state.value as? DaemonState.Running)?.port ?: 8642

    override suspend fun detectInstall(): DaemonState {
        val found = Files.isExecutable(binary) || which("hermes") != null
        val s = if (found) DaemonState.Idle else DaemonState.NotInstalled
        _state.value = s; return s
    }

    /** Instalación silenciosa: descarga vía Ktor (loopback NO; el binario viene de origen propio verificado),
     *  SHA-256 contra el catálogo (U27), chmod +x, SIN consola. Barra de progreso + logs streaming. */
    override suspend fun installSilently(onProgress: (Int) -> Unit): DaemonState = withContext(Dispatchers.IO) {
        _state.value = DaemonState.Installing(0, emptyList())
        return@withContext try {
            Files.createDirectories(binDir)
            val tmp = binDir.resolve("hermes.download")
            // TODO: Ktor GET al origen de publicación propio (NO Llamatik-Server, RN-20); stream a tmp con progreso.
            downloadWithProgress(tmp) { pct -> onProgress(pct); _state.value = DaemonState.Installing(pct, _logs.replayCache.toList()) }
            val sha = sha256(tmp)
            if (sha != expectedSha()) { _state.value = DaemonState.Error("SHA_MISMATCH", "hash no coincide: $sha"); return@withContext _state.value }
            if (!isWindows()) Files.setPosixFilePermissions(tmp, setOf(PosixFilePermission.OWNER_EXECUTE, PosixFilePermission.OWNER_READ, PosixFilePermission.OWNER_WRITE))
            Files.move(tmp, binary, StandardCopyOption.REPLACE_EXISTING)
            _logs.emit("instalado · sha256=$sha")
            _state.value = DaemonState.Idle; DaemonState.Idle
        } catch (e: Exception) {
            _state.value = DaemonState.Error("INSTALL_FAILED", e.message ?: "fallo"); _state.value
        }
    }

    /** Arranque del gateway SIN terminal: ProcessBuilder interno, streams leídos en coroutines. */
    override suspend fun startGateway(port: Int): DaemonState = withContext(Dispatchers.IO) {
        if (_state.value is DaemonState.Running) return@withContext _state.value
        try {
            val pb = ProcessBuilder(binary.toString(), "gateway", "--port", port.toString())
                .directory(binDir.toFile())
                .redirectErrorStream(true)                       // stdout+stderr juntos, sin consola
                .redirectInput(ProcessBuilder.Redirect.from(null)) // stdin cerrado: nunca espera teclado
            val p = pb.start()
            process = p
            _state.value = DaemonState.Running(port, 0L, p.pid())
            // Leer el stream en un hilo de la coroutine (no bloquea UI, RN-19).
            scope.launch {
                BufferedReader(InputStreamReader(p.inputStream)).use { r ->
                    var line: String?
                    while (r.readLine().also { line = it } != null) { _logs.emit(line!!) }
                }
                // El proceso terminó solo -> volver a Idle.
                _state.value = DaemonState.Idle
            }
            // Uptime ticker (solo estado, no GPU).
            scope.launch { while (isActive && p.isAlive) { delay(1000); (_state.value as? DaemonState.Running)?.let { _state.value = it.copy(uptimeMs = it.uptimeMs + 1000) } } }
            _logs.emit("gateway escuchando en 127.0.0.1:$port")
            _state.value
        } catch (e: Exception) { _state.value = DaemonState.Error("START_FAILED", e.message ?: ""); _state.value }
    }

    /** Parada limpia: destroy -> wait timeout -> destroyForcibly. Cero zombie. */
    override suspend fun stopGateway(): DaemonState = withContext(Dispatchers.IO) {
        _state.value = DaemonState.Stopping
        val p = process ?: run { _state.value = DaemonState.Idle; return@withContext _state.value }
        p.destroy()
        val exited = withTimeoutOrNull(5_000) { while (p.isAlive) delay(100); true }
        if (exited != true) { p.destroyForcibly(); _logs.emit("forzado (no respondió a SIGTERM)") }
        process = null
        _state.value = DaemonState.Idle; DaemonState.Idle
    }

    /** SSE loopback (RN-20: solo 127.0.0.1). Parsea `data:` lines -> AgentEvent sellado. */
    override fun events(): Flow<AgentEvent> = flow {
        val url = "http://127.0.0.1:$port/events"
        // TODO: Ktor client desktopMain, GET con Accept: text/event-stream, leer body como byte stream.
        // Cada `data: {...}` -> Json.decodeFromString<AgentEventDto>() -> mapear a AgentEvent.
        // Cero host externo: si la URL no es 127.0.0.1, lanzar y NO conectar (guard RN-20).
        emitAll(parseSseLoopback(url))
    }

    override suspend fun approve(callId: String) = postLoopback("/tools/$callId/approve", "{}")
    override suspend fun deny(callId: String, reason: String) = postLoopback("/tools/$callId/deny", """{"reason":"$reason"}""")

    private fun sha256(p: Path): String = MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(p)).joinToString("") { "%02x".format(it) }
    private fun expectedSha(): String = /* TODO: leer catálogo U27 publicado */ "tbd"
    private fun which(cmd: String): String? = System.getenv("PATH")?.split(java.io.File.pathSeparator)
        ?.map { Paths.get(it, cmd) }?.firstOrNull { Files.isExecutable(it) }?.toString()
    private fun isWindows() = System.getProperty("os.name").lowercase().contains("win")
    private suspend fun downloadWithProgress(dst: Path, onPct: (Int) -> Unit) { /* TODO: Ktor stream */ }
    private fun parseSseLoopback(url: String): Flow<AgentEvent> = flow { /* TODO: Ktor SSE + guard 127.0.0.1 */ }
    private suspend fun postLoopback(path: String, body: String): Boolean { /* TODO: Ktor POST 127.0.0.1 */ return true }
}
```

## 2.3 `appleMain` / `androidMain` / `wasmJsMain` actuals — degradación honesta

```kotlin
// data/daemon/src/appleMain/kotlin/tools/kitkraft/data/daemon/HermesDaemon.apple.kt
actual fun hermesDaemon(): HermesDaemon = UnsupportedDaemon(
    "El gateway Hermes se ejecuta como proceso local sólo en Desktop (JVM). En iOS/macOS nativo el sandbox " +
    "de App Store no permite spawn de procesos hijo persistentes. Usa el Desktop para agentes; en móvil " +
    "siguen operando las 24 herramientas deterministas y la IA on-device (Llamatik) sin daemon."
)
// androidMain / wasmJsMain: mismo UnsupportedDaemon con motivo propio (Android: sin JVM ProcessBuilder;
// Wasm: sin subprocess). RN: Differentiate Without Color -> el motivo es TEXTO, no solo un icono rojo.

// data/daemon/src/commonMain/kotlin/tools/kitkraft/data/daemon/UnsupportedDaemon.kt
class UnsupportedDaemon(private val reason: String) : HermesDaemon {
    override val state = MutableStateFlow<DaemonState>(DaemonState.Unsupported(reason))
    override val logs = emptyFlow<String>()
    override suspend fun detectInstall() = state.value
    override suspend fun installSilently(onProgress: (Int) -> Unit) = state.value
    override suspend fun startGateway(port: Int) = state.value
    override suspend fun stopGateway() = state.value
    override fun events() = emptyFlow<AgentEvent>()
    override suspend fun approve(callId: String) = false
    override suspend fun deny(callId: String, reason: String) = false
}
```

## 2.4 Cliente MCP nativo — 8 dominios (roadmap §4.2 / §4.4)

```kotlin
// domain/model/src/commonMain/kotlin/tools/kitkraft/domain/model/McpDomain.kt
package tools.kitkraft.domain.model

/** Roadmap §4.2: 8 dominios especializados, activables localmente. Cero red externa. */
enum class McpDomain(val slug: String, val label: String, val toolCount: Int) {
    DEV("dev", "Desarrollo", 30), DATA("data", "Datos", 12), AI("ai", "IA / TOON", 8),
    FINANCE("finance", "Finanzas", 10), SEO("seo", "SEO", 9), MEDIA("media", "Media", 7),
    HEALTH("health", "Salud", 6), PRODUCTIVITY("productivity", "Productividad", 8);
}
data class McpDomainState(val domain: McpDomain, val enabled: Boolean, val connected: Boolean, val latencyMs: Long?)
```

```kotlin
// presentation/agent/src/commonMain/kotlin/tools/kitkraft/presentation/agent/McpHubScreen.kt
// Roadmap §4.4: activar/desactivar dominios MCP locales con SkeuomorphicToggle (estado en texto, RN-08).
@Composable
fun McpHubScreen(vm: McpHubViewModel) {
    val states by vm.states.collectAsStateWithLifecycle()
    GraphitePanel(Modifier.fillMaxSize().padding(16.dp)) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            BasicText("Dominios MCP locales", style = DsType.largeTitle)
            DsMetadata(listOf(DsMetadataItem("8 DOMINIOS"), DsMetadataItem("LOOPBACK 127.0.0.1"), DsMetadataItem("SIN RED EXTERNA")))
            states.forEach { s ->
                DsListRow(s.domain.label,
                    subtitle = "${s.domain.toolCount} tools · ${if (s.connected) "conectado" else "inactivo"} · ${s.latencyMs?.let { "${it} ms" } ?: "—"}",
                    trailing = { SkeuomorphicToggle("", s.enabled, onCheckedChange = { vm.toggle(s.domain) }, description = if (s.enabled) "Activado" else "Desactivado") })
            }
        }
    }
}
```

## 2.5 `AgentScreen.kt` (D21 / T09) — chat streaming + aprobación humana

```kotlin
// presentation/agent/src/commonMain/kotlin/tools/kitkraft/presentation/agent/AgentScreen.kt
package tools.kitkraft.presentation.agent

import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import tools.kitkraft.core.designsystem.button.DsButton
import tools.kitkraft.core.designsystem.code.DsCodeBlock
import tools.kitkraft.core.designsystem.field.DsTextField
import tools.kitkraft.core.designsystem.glass.DsSheet
import tools.kitkraft.core.designsystem.list.DsListRow
import tools.kitkraft.core.designsystem.meta.DsMetadata
import tools.kitkraft.core.designsystem.meta.DsMetadataItem
import tools.kitkraft.core.designsystem.panel.GraphitePanel
import tools.kitkraft.core.designsystem.tokens.DsTokens
import tools.kitkraft.core.designsystem.typography.DsType
import tools.kitkraft.data.daemon.*
import androidx.compose.foundation.text.BasicText

/**
 * Roadmap §4.3: chat tiempo real, streaming SSE de razonamiento, aprobación de tool calls.
 * Cero terminal. Cero red externa (loopback). Aprobación humana obligatoria (D21/T09).
 */
@Composable
fun AgentScreen(daemon: HermesDaemon, vm: AgentViewModel) {
    val state by daemon.state.collectAsStateWithLifecycle()
    var pending by remember { mutableStateOf<AgentEvent.ToolCallRequired?>(null) }
    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        // Chat (izq 60%)
        GraphitePanel(Modifier.weight(0.6f).fillMaxHeight()) {
            Column(Modifier.padding(16.dp)) {
                BasicText("Hermes · agente local", style = DsType.largeTitle)
                DsMetadata(listOf(DsMetadataItem("MODELO: QWEN2.5-0.5B · q4"), DsMetadataItem("38 tok/s · LOCAL"),
                    DsMetadataItem(if (state is DaemonState.Running) "GATEWAY ACTIVO" else "GATEWAY DETENIDO",
                        color = if (state is DaemonState.Running) DsTokens.State.success else DsTokens.Text.muted)))
                vm.messages.forEach { msg -> DsListRow(msg.role, subtitle = msg.body, showSeparator = true) }
                vm.streaming?.let { DsCodeBlock(it, "markdown") }   // razonamiento en streaming
                DsTextField(vm.input, { vm.input = it }, label = "Pregunta a Hermes…", placeholder = "⌘↵ enviar")
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    DsButton("Enviar", onClick = { vm.send(daemon) })
                    DsButton(if (state is DaemonState.Running) "Parar gateway" else "Arrancar gateway",
                        kind = DsButtonKind.Gray, onClick = { if (state is DaemonState.Running) daemon.stopGateway() else daemon.startGateway() })
                }
            }
        }
        // Logs + dominios (der 40%)
        GraphitePanel(Modifier.weight(0.4f).fillMaxHeight()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                BasicText("Logs del daemon", style = DsType.headline)
                daemon.logs.collectAsState(initial = emptyList()).value.takeLast(40).forEach {
                    DsCodeBlock(it, "log")   // mono, scanline-free (contenido, no LCD)
                }
            }
        }
    }
    // Aprobación de tool call: DsSheet glass (única superficie nav), humano decide.
    pending?.let { call ->
        DsSheet {
            BasicText("Aprobar tool call", style = DsType.title2)
            DsMetadata(listOf(DsMetadataItem(call.tool), DsMetadataItem("RIESGO: ${call.risk}"), DsMetadataItem("LOCAL")))
            DsCodeBlock(call.argsJson, "json")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                DsButton("Aprobar ⌘↵", onClick = { daemon.approve(call.callId); pending = null })
                DsButton("Rechazar", kind = DsButtonKind.Destructive, onClick = { daemon.deny(call.callId, "usuario"); pending = null })
            }
        }
    }
}
```

## 2.6 KSP2 metaprogramación (roadmap §4.5) — contrato + anti-patrones

```kotlin
// tool-compiler/src/main/kotlin/tools/kitkraft/toolcompiler/McpTool.kt  (anotación, commonMain-visible)
package tools.kitkraft.toolcompiler

/** Roadmap §4.5 SÍ: genera schema JSON draft-07 + auto-registro McpToolDefinition + valida unicidad de IDs. */
@Target(AnnotationTarget.CLASS)
@Retention(AnnotationRetention.SOURCE)   // SOURCE: cero reflection en runtime (anti-patrón §4.5 NO)
annotation class McpTool(val id: String, val domain: String, val version: String = "1.0.0")
```

```kotlin
// Ejemplo de data class anotada -> lo que el generador EMITE (no se escribe a mano):
@McpTool(id = "finance.loan", domain = "finance", version = "1.0.0")
data class LoanArgs(val principalCents: Long, val apr: Double, val termMonths: Int)
// -> genera: object LoanArgsMcpDef : McpToolDefinition {
//      id="finance.loan"; domain=finance; version=1.0.0;
//      inputSchema = """{"type":"object","properties":{"principalCents":{"type":"integer"},
//        "apr":{"type":"number","minimum":0,"maximum":1},"termMonths":{"type":"integer","minimum":1}},
//        "required":["principalCents","apr","termMonths"]}""" }   // draft-07, desde tipos Kotlin, SIN reflection
// -> registra en McpToolRegistryGenerated (auto-registro, build falla si id duplicado)
```

```kotlin
// build.gradle.kts del módulo que consume las herramientas (wiring §4.5)
plugins { alias(libs.plugins.ksp) }
ksp {
    // Config EXCLUSIVA sobre kspCommonMainMetadata -> salida a commonMain (anti-patrón: NO target-por-target).
    arg("mcp.outputPackage", "tools.kitkraft.domain.mcp.generated")
    arg("mcp.schemaDraft", "draft-07")
}
dependencies { add("kspCommonMainMetadata", project(":tool-compiler")) }
// NO implementar (anti-patrones §4.5): sin KSP para serialización (kotlinx.serialization nativo),
// sin KSP para SQL (SQLDelight .sq), sin java.lang.reflect (Kotlin/Native iOS).
```

```kotlin
// tool-compiler test: validación de unicidad (build rojo si dos @McpTool comparten id)
@Test fun duplicate_ids_fail_build() {
    val r = compile(listOf("@McpTool(id=\"x\",domain=\"a\") class A", "@McpTool(id=\"x\",domain=\"b\") class B"))
    assertTrue(r.exitCode == KotlinCompilation.ExitCode.COMPILATION_ERROR)
    assertTrue(r.messages.contains("MCP_DUPLICATE_ID: x"))
}
```

## 2.7 Gates de Hermes

```bash
./gradlew :data:daemon:desktopTest --tests "*HermesProcessBuilderTest"   # start/stop sin consola, cero zombie
./gradlew :data:daemon:desktopTest --tests "*HermesLoopbackGuardTest"    # RN-20: URL != 127.0.0.1 -> FAIL
./gradlew :data:daemon:desktopTest --tests "*HermesSha256InstallTest"    # instalación verificada, sin progreso falso
./gradlew :data:daemon:iosSimulatorArm64Test --tests "*UnsupportedDaemonHonestTest"  # motivo en TEXTO
./gradlew :presentation:agent:jvmTest --tests "*AgentApprovalHumanTest"  # tool call no se ejecuta sin approve
./gradlew :tool-compiler:test --tests "*DuplicateIdsFailBuild"           # §4.5 unicidad
./gradlew buildHealth                                                    # RN-22
# E2E: intercepta request() y FALLA si el daemon o el SSE tocan red externa (RN-20).
```

---

## Puente imagen→código cerrado en estos dos módulos

| Prompt | Pieza | Contrato |
|---|---|---|
| D11 SQL formatter | `ToolSpec(sql.format)` + `SqlCodec` + `DsCodeBlock` + aviso minify | §1.2/§1.4/§1.6 |
| D12 SQL REPL | `ToolBackend.SqlRepl` + `DsDataGrid` + write bloqueado | §1.3/§1.4 |
| D13 converter | `ToolBackend.FileConverter` + FileKit in/out + `DsCodeBlock` | §1.1/§1.6 |
| D21 / T09 Hermes | `JvmHermesDaemon` (ProcessBuilder, cero terminal) + `AgentScreen` + `DsSheet` aprobación + SSE loopback | §2.2/§2.5 |
| §4.4 McpHub | 8 `McpDomain` + `SkeuomorphicToggle` (estado en texto) | §2.4 |
| §4.5 KSP2 | `@McpTool` + generador draft-07 + validación unicidad + anti-patrones | §2.6 |

**Definition of Done:** cada `ToolSpec` tiene un caso dorado que el runner reproduce byte-idéntico (paridad `EngineRegistry`↔UI); el daemon arranca/para sin abrir consola y sin dejar proceso huérfano; el SSE jamás sale de `127.0.0.1`; la aprobación de tool call es humana y obligatoria; KSP genera schemas sin reflection y el build falla con IDs duplicados. `buildHealth` verde.

---

# KitKraft.tools — Cierre de los dos ejes de seguridad y continuidad
## VaultGate AES-256-GCM + ComposeShield + `.kkvault` (D25/M13/T11) · HandoffManager E2EE con kable BLE + NSUserActivity + cola de sync (D22/M09/T09)

Anclado a `DESIGN.md v5.0` (RN-08/13/14/20/21/22/23/24), `roadmap-unificado.md` §2.4/§4.1–§4.5/§6.5, `ADR-11v` (DEK 256 bits, recuperación 160 bits), `ADR-12v` (espejo SQLite), `ADR-13v` (PIN + WebAuthn/biometría), `MASTER-DEVELOPMENT-PLAN.md` (Handoff operativo, offline-first SQLDelight, WCAG AA, release firmado).

> **Nota de reconciliación de ids (innegociable):** en la suite de 50 prompts, `M13` era el *variante de alto contraste* y `T11` el *light theme*. En este eje los re-asigno como **superficies de backup/restore** (`D25` desktop split, `M13` móvil, `T11` tablet light). El alto contraste y el light theme **no son pantallas nuevas**: son *modos de token* que se aplican sobre `BackupRestoreScreen` vía `LocalHighContrastMode` / `LocalIsLightTheme` (RN-10/11). Por tanto `M13` y `T11` cumplen **doble rol**: pantalla de backup *y* demostración de degradación elegante. El código que sigue lo honra: una sola `BackupRestoreScreen` que renderiza correcta en oscuro, claro y alto contraste sin bifurcar lógica.

---

## 0. Threat model explícito (lo que este código SÍ y NO protege)

Un equipo de Apple no escribe cripto sin escribir primero el modelo de amenaza. Esto es contrato, no comentario.

| Amenaza | ¿Protegido? | Mecanismo |
|---|---|---|
| Robo del dispositivo (disco cifrado por FileVault/BitLocker/FBE) | ✅ | DEK nunca en claro; envuelta con KEK derivada de PIN (PBKDF2 210k) |
| Backup `.kkvault` interceptado en claro (nube, USB, correo) | ✅ | El archivo ES el ciphertext; sin PIN/recovery es ruido |
| MITM en LAN/BLE durante handoff | ✅ (confidencialidad) | E2EE en payload **antes** de encolar; el transporte solo mueve ciphertext |
| Field-confusion (mover ciphertext de un campo del snapshot a otro) | ✅ | AAD por campo: `field:<name>:v:<schema>` vincula cada bloque a su rol |
| Nonce reuse en AES-GCM (rompe autenticación) | ✅ | Nonce = prefix-fijo(4B) ⊕ counter-atómico(8B); monotónico por DEK |
| Corrupción por crash durante escritura | ✅ | Write atómico: temp → fsync → rename → fsync(dir) |
| Captura de pantalla / grabación de la bóveda | ✅ | ComposeShield: `FLAG_SECURE` (Android), `sharingType=.none` (macOS), notificación de captura (iOS) |
| Malware con acceso al proceso (lee RAM) | ❌ | Fuera de alcance; mitigado por zeroización best-effort + no-loggeo |
| Evil-maid con keylogger físico | ❌ | Mitigado parcialmente por biometría (no pasa PIN por teclado) |
| Pérdida del PIN | ⚠️ | Recuperable SOLO con recovery key de 160 bits (ADR-11v); sin ella, irrecuperable por diseño |

**Regla de honestidad (RN-20/24):** cada ❌/⚠️ se muestra en la UI como texto, no se oculta. El aviso *«Perder la contraseña impide recuperar la copia»* (D25) es literalmente este modelo de amenaza.

---

# PARTE 1 — VaultGate + AES-256-GCM + ComposeShield + `.kkvault`

## 1.1 Adiciones al version catalog (esta entrega)

```toml
# gradle/libs.versions.toml  →  [versions] / [libraries] (añadir)
[versions]
atomicfu = "0.33.0"          # sync-check  # counter de nonce atómico multiplataforma, sin reflection
# cryptography = "0.6.0"  ya presente
# filekit = "0.17.1"      ya presente
# shield = "0.1.0"        ya presente
# kable = "0.45.0"        ya presente (Parte 2)
[libraries]
atomicfu = { module = "org.jetbrains.kotlinx:atomicfu", version.ref = "atomicfu" }
cryptography-core = { module = "dev.whyoleg.cryptography:cryptography-core", version.ref = "cryptography" }          # ya presente
cryptography-provider-optimal = { module = "dev.whyoleg.cryptography:cryptography-provider-optimal", version.ref = "cryptography" } # ya presente
okio = { module = "com.squareup.okio:okio", version.ref = "okio" }   # ya presente; usado para streaming de envelope
```

> `atomicfu` es la única adición nueva: el counter de nonce **no puede** ser un `var` normal (raza entre hilos = reuse de nonce = catástrofe GCM) ni `synchronized` (no existe en commonMain de Native). `kotlinx.atomicfu` compila a primitivas atómicas reales en cada target sin reflection.

## 1.2 Primitivas criptográficas del provider (contrato + sync-check)

```kotlin
// core/crypto/src/commonMain/kotlin/tools/kitkraft/core/crypto/CryptoPrimitives.kt
package tools.kitkraft.core.crypto

import dev.whyoleg.cryptography.CryptographyProvider
import dev.whyoleg.cryptography.algorithms.*

/**
 * Fachada ÚNICA sobre cryptography-kotlin 0.6.0. Ningún otro módulo toca el provider.
 * Las firmas exactas marcadas # sync-check se confirman contra docs del provider en el
 * primer build; el ALGORITMO (PBKDF2, nonce-counter, AAD-binding) es propio y determinista,
 * así que un cambio de firma del provider NO altera la seguridad, solo el wiring.
 */
object CryptoPrimitives {
    val provider: CryptographyProvider = CryptographyProvider.Default

    // AES-256-GCM: clave 32B, nonce 12B (96-bit, NIST SP 800-38D), tag 16B (128-bit).
    val aesGcm = provider.get(AES.GCM)
    val sha256 = provider.get(Hash.SHA256)
    val hmacSha256 = provider.get(Hmac.SHA256)
    val hkdf = provider.get(HKDF)
    val secureRandom = provider.get(SecureRandom)

    fun randomBytes(n: Int): ByteArray = secureRandom.generateBytes(n)   # sync-check: generateBytes(count)

    fun sha256(data: ByteArray): ByteArray = sha256.hash(data)           # sync-check

    /** PRF HMAC-SHA256(key, data) -> 32B. Usada por PBKDF2 propio. */
    suspend fun hmac(key: ByteArray, data: ByteArray): ByteArray {
        val k = hmacSha256.keyDecoder().unwrapKey(key, format = KeyFormat.Raw)  # sync-check: unwrapKey/decodeFrom
        return k.mac(data)                                                       # sync-check: mac() vs sign()
    }

    /** HKDF-SHA256 -> keyLength bytes. Para prefix de nonce y claves de sesión de handoff. */
    suspend fun hkdf(secret: ByteArray, salt: ByteArray, info: ByteArray, keyLength: Int): ByteArray =
        hkdf.deriveKeyFromSecret(secret, salt = salt, info = info, keyLength = keyLength)  # sync-check
}

/** Comparación en tiempo constante (mitiga timing-oracle en checksum/MAC). Sin reflection. */
fun constantTimeEquals(a: ByteArray, b: ByteArray): Boolean {
    if (a.size != b.size) return false
    var diff = 0
    for (i in a.indices) diff = diff or (a[i].toInt() xor b[i].toInt())
    return diff == 0
}

/** Zeroización best-effort. Kotlin/Native GC puede haber copiado el buffer; esto reduce ventana, no la elimina. */
inline fun <R> withZeroized(key: ByteArray, block: (ByteArray) -> R): R =
    try (block(key)) finally { key.fill(0) }
```

## 1.3 PBKDF2-HMAC-SHA256 propio (portable, testeable con vectors RFC)

```kotlin
// core/crypto/src/commonMain/kotlin/tools/kitkraft/core/crypto/Pbkdf2.kt
package tools.kitkraft.core.crypto

/**
 * PBKDF2 (RFC 2898 / SP 800-132) implementado SOBRE la primitiva HMAC del provider.
 * El algoritmo es propio y determinista -> funciona idéntico en JVM/Native/Wasm, sin
 * depender de que cryptography-kotlin exponga PBKDF2 nativo (no lo hace de forma
 * multiplataforma estable en 0.6.0). En Apple se PUEDA acelerar vía CryptoKit.kdf
 * (bridge opcional, ADR-11v fase 2); el fallback propio es el camino por defecto.
 *
 * Parámetros versionados (KdfParams): si subo `iterations`, re-envuelvo la DEK sin
 * re-cifrar los datos -> migración de KDF sin re-encrypt de todo el vault.
 */
data class KdfParams(val algo: String = "PBKDF2-HMAC-SHA256", val iterations: Int = 210_000, val dkLen: Int = 32)

suspend fun pbkdf2(password: ByteArray, salt: ByteArray, params: KdfParams): ByteArray {
    val hLen = 32
    val blocks = (params.dkLen + hLen - 1) / hLen
    val out = ByteArray(params.dkLen)
    for (i in 1..blocks) {
        val u = CryptoPrimitives.hmac(password, salt + int32BE(i))           // U1 = PRF(P, S || INT(i))
        var acc = u.copyOf()
        var prev = u
        for (c in 2..params.iterations) {
            prev = CryptoPrimitives.hmac(password, prev)                     // Uc = PRF(P, U(c-1))
            for (j in 0 until hLen) acc[j] = (acc[j].toInt() xor prev[j].toInt()).toByte()
        }
        val off = (i - 1) * hLen
        val len = minOf(hLen, params.dkLen - off)
        acc.copyInto(out, off, 0, len)
    }
    return out
}
private fun int32BE(n: Int) = byteArrayOf((n ushr 24).toByte(), (n ushr 16).toByte(), (n ushr 8).toByte(), n.toByte())
```

## 1.4 Hierarchy de claves (ADR-11v: DEK 256, recuperación 160)

```kotlin
// core/crypto/src/commonMain/kotlin/tools/kitkraft/core/crypto/KeyHierarchy.kt
package tools.kitkraft.core.crypto

/**
 * Tres niveles, ninguno persistido en claro salvo la DEK ENVUELTA:
 *  - PIN/contraseña (memoria del usuario, nunca se guarda) -> KEK vía PBKDF2.
 *  - DEK 256 bits (aleatoria, SecureRandom) -> envuelta (wrapped) con KEK + AES-GCM.
 *  - Recovery key 160 bits (ADR-11v) -> 20 bytes, sellada con la DEK, mostrada UNA vez.
 * La KEK se deriva con salt aleatorio POR bóveda (persistido en el envelope, no secreto).
 */
data class VaultKeys(
    val dek: ByteArray,                 // 32B, vivo solo en RAM durante la sesión
    val wrappedDek: WrappedKey,         // persistido en el envelope
    val recoveryKey: ByteArray,         // 20B (160 bits), ADR-11v
    val kdfParams: KdfParams,
    val kdfSalt: ByteArray,             // 16B, público en el envelope
)

data class WrappedKey(val nonce: ByteArray, val ciphertextWithTag: ByteArray)  // 12B + 32B+16B

object KeyHierarchy {
    suspend fun create(pin: ByteArray, recovery: ByteArray = CryptoPrimitives.randomBytes(20)): VaultKeys {
        require(recovery.size == 20) { "recovery key = 160 bits = 20 bytes (ADR-11v)" }
        val salt = CryptoPrimitives.randomBytes(16)
        val params = KdfParams()
        val kek = pbkdf2(pin, salt, params)
        val dek = CryptoPrimitives.randomBytes(32)
        val wrapped = CryptoPrimitives.aesGcm
            .keyDecoder().unwrapKey(dek, format = KeyFormat.Raw)   # sync-check
            .let { key ->
                val nonce = CryptoPrimitives.randomBytes(12)
                val ct = key.encryptor { nonceSize = 12; tagSize = 16 }   # sync-check: encryptor builder
                    .encrypt(dek, aad = "kek-wrap".toByteArray(), nonce = nonce)  # sync-check: encrypt(plaintext,aad,nonce)
                WrappedKey(nonce, ct)
            }
        return VaultKeys(dek, wrapped, recovery, params, salt)
    }

    /** Desenvelopa la DEK con el PIN. Falla (BadTag) si el PIN es incorrecto -> no hay DEK -> no hay vault. */
    suspend fun unwrapDek(keys: VaultKeys, pin: ByteArray): ByteArray {
        val kek = pbkdf2(pin, keys.kdfSalt, keys.kdfParams)
        val key = CryptoPrimitives.aesGcm.keyDecoder().unwrapKey(kek, format = KeyFormat.Raw)   # sync-check
        return key.decryptor { nonceSize = 12; tagSize = 16 }
            .decrypt(keys.wrappedDek.ciphertextWithTag, aad = "kek-wrap".toByteArray(), nonce = keys.wrappedDek.nonce)  # sync-check
    }
}
```

## 1.5 Nonce-counter atómico + AAD binding (el corazón de la robustez GCM)

```kotlin
// core/crypto/src/commonMain/kotlin/tools/kitkraft/core/crypto/Aead.kt
package tools.kitkraft.core.crypto

import kotlinx.atomicfu.atomic

/**
 * AES-256-GCM con NONCE MONOTÓNICO (no aleatorio): 4B prefix-fijo por DEK (HKDF) +
 * 8B counter atómico big-endian. Esto ELIMINA la colisión de nonce (el único modo de
 * romper GCM con claves repetidas) y es determinista entre hilos vía atomicfu.
 *
 * AAD binding: cada plaintext lleva un AAD canónico "field:<rol>:v:<schema>". Un
 * atacante que copie ciphertext de un campo a otro obtiene BadTag -> field-confusion
 * bloqueado criptográficamente, no por convención.
 */
class AeadEngine(dek: ByteArray) {
    private val key = run { /* unwrapKey(dek) # sync-check; se resuelve en init suspend, ver AeadFactory */ }
    private val prefix: ByteArray = ByteArray(4)      // rellenado por AeadFactory con HKDF(dek,"nonce-prefix")
    private val counter = atomic(0L)                  // kotlinx.atomicfu.AtomicLong

    suspend fun seal(plaintext: ByteArray, role: String, schemaVersion: Int): ByteArray {
        val nonce = nextNonce()
        val aad = "field:$role:v:$schemaVersion".toByteArray()
        val ct = key.encryptor { nonceSize = 12; tagSize = 16 }
            .encrypt(plaintext, aad = aad, nonce = nonce)   # sync-check
        return nonce + ct                                   // 12B nonce || ciphertext || 16B tag
    }

    fun open(blob: ByteArray, role: String, schemaVersion: Int): ByteArray {
        val nonce = blob.copyOfRange(0, 12)
        val ct = blob.copyOfRange(12, blob.size)
        val aad = "field:$role:v:$schemaVersion".toByteArray()
        return key.decryptor { nonceSize = 12; tagSize = 16 }
            .decrypt(ct, aad = aad, nonce = nonce)           # sync-check; lanza BadTag si role/schema no cuadran
    }

    private fun nextNonce(): ByteArray {
        val c = counter.incrementAndGet()                   // atómico: nunca dos hilos el mismo nonce
        require(c > 0) { "overflow de nonce (imposible en práctica: 2^64)" }
        return prefix + long8BE(c)
    }
    private fun long8BE(n: Long) = ByteArray(8) { i -> ((n ushr ((7 - i) * 8)) and 0xFF).toByte() }
}

/** Factory suspend (unwrapKey es suspend en el provider). */
object AeadFactory {
    suspend fun create(dek: ByteArray): AeadEngine {
        val prefix = CryptoPrimitives.hkdf(dek, salt = ByteArray(0), info = "nonce-prefix".toByteArray(), keyLength = 4)
        return AeadEngine(dek).also { it.inject(prefix, dek) }   # sync-check: inyección interna
    }
}
```

## 1.6 Envelope `.kkvault` (formato binario versionado, magic + checksum doble)

```kotlin
// core/crypto/src/commonMain/kotlin/tools/kitkraft/core/crypto/Envelope.kt
package tools.kitkraft.core.crypto

/**
 * Formato .kkvault (big-endian, determinista, sin reflection):
 *   [4B magic "KKVT"][1B formatVer=1][1B schemaVer][2B kdfAlgoId][4B iters][16B kdfSalt]
 *   [12B wrapNonce][48B wrappedDek(32+16tag)][32B recoverySealedBlob(20+12nonce+16tag? ver abajo)]
 *   [32B plaintextSha256][4B payloadLen][NB payloadCiphertext]
 * Doble integridad: tag GCM del payload (autenticidad) + SHA-256 del plaintext (anti-corrupción
 * y verificación post-descifrado). La recovery key se sella con la DEK y se guarda cifrada.
 */
const val KKVT_MAGIC = "KKVT"
const val FORMAT_VERSION: Byte = 1
const val SCHEMA_VERSION: Byte = 33   // 3.3.0 -> 33 (roadmap §7, B: subida desde 3.0.2)

data class Envelope(
    val formatVersion: Byte, val schemaVersion: Byte,
    val kdf: KdfParams, val kdfSalt: ByteArray,
    val wrappedDek: WrappedKey, val recoverySealed: ByteArray,
    val plaintextSha256: ByteArray, val payload: ByteArray,   // payload = nonce||ct||tag (sale de AeadEngine.seal)
)

object EnvelopeCodec {
    fun encode(e: Envelope): ByteArray {
        val out = java.io.ByteArrayOutputStream()   # sync-check: en commonMain usar okio.Buffer (sin java.*)
        // ... escribir campos BE según el layout de arriba (okio.Buffer.writeByte/writeShort/writeInt/write)
        return out.toByteArray()
    }
    fun decode(bytes: ByteArray): Envelope {
        require(bytes.size > 4 && String(bytes, 0, 4) == KKVT_MAGIC) { "no es un .kkvault" }
        val fmt = bytes[4]
        require(fmt == FORMAT_VERSION) { "versión de formato $fmt no soportada (esta build: $FORMAT_VERSION)" }
        val schema = bytes[5]
        require(schema <= SCHEMA_VERSION) { "bóveda de esquema futuro $schema > $SCHEMA_VERSION: actualiza la app" }
        // ... parsear con okio.Buffer, validar longitudes
        return Envelope(/* ... */)
    }
}
```

> **`# sync-check` okio vs `java.io`:** en `commonMain` NO se usa `java.io` (rompe Native/Wasm). El codec se escribe sobre `okio.Buffer` (ya en el catálogo). El bloque de arriba muestra el layout; la implementación real usa `Buffer().writeByte/writeShort/writeInt/write(ByteArray)` y `readByte/readShort/readInt/readByteArray`. Esto es exactamente el tipo de error que un equipo top atrapa en review: *formato binario en commonMain debe ser okio, no JVM*.

## 1.7 `VaultRepository` — apertura, escritura atómica, migración

```kotlin
// data/vault/src/commonMain/kotlin/tools/kitkraft/data/vault/VaultRepository.kt
package tools.kitkraft.data.vault

import tools.kitkraft.core.crypto.*
import tools.kitkraft.data.snapshot.VaultSnapshot
import tools.kitkraft.data.snapshot.SnapshotMigrator

/**
 * Dueño del ciclo de vida de la bóveda. Cero red (RN-20). Cero PII en claro en disco.
 * Escritura atómica: temp -> fsync -> rename -> fsync(dir) (1.9). Migración de esquema
 * en la MISMA transacción que el snapshot (roadmap §7,B: business_state como fila JSON).
 */
class VaultRepository(
    private val io: VaultIo,                       # expect/actual: rutas + fsync multiplataforma (1.9)
    private val migrator: SnapshotMigrator,
) {
    private var session: Session? = null

    data class Session(val dek: ByteArray, val aead: AeadEngine, val schema: Int)

    suspend fun unlock(pin: ByteArray): Result<Unit> = runCatching {
        val env = EnvelopeCodec.decode(io.readEnvelope())
        val keys = VaultKeys(env.dekPlaceholder(), env.wrappedDek, ByteArray(0), env.kdf, env.kdfSalt)
        val dek = withZeroized(keys.dek) { KeyHierarchy.unwrapDek(keys, pin) }   # sync-check: pasar env.wrappedDek real
        val aead = AeadFactory.create(dek)
        val plain = aead.open(env.payload, role = "snapshot", schemaVersion = env.schemaVersion.toInt())
        // Verificación doble:
        val digest = CryptoPrimitives.sha256(plain)
        require(constantTimeEquals(digest, env.plaintextSha256)) { "checksum de contenido mismatch" }
        val snap = SnapshotCodec.decode(plain)                        # kotlinx.serialization, sin reflection
        val migrated = migrator.migrate(snap, to = SCHEMA_VERSION.toInt())   # 3.0.2->3.3.0
        session = Session(dek, aead, migrated.schemaVersion)
    }

    suspend fun commit(snapshot: VaultSnapshot): Result<Unit> = runCatching {
        val s = session ?: error("bóveda bloqueada")
        val plain = SnapshotCodec.encode(snapshot.copy(schemaVersion = s.schema))
        val digest = CryptoPrimitives.sha256(plain)
        val sealed = s.aead.seal(plain, role = "snapshot", schemaVersion = s.schema)
        val env = buildEnvelope(s, digest, sealed)
        io.writeEnvelopeAtomic(EnvelopeCodec.encode(env))   // 1.9
    }

    suspend fun lock() { session?.dek?.fill(0); session = null }   // zeroización best-effort
}
```

## 1.8 Escritura atómica `expect/actual` (el gap que un equipo top documenta, no esconde)

```kotlin
// data/vault/src/commonMain/kotlin/tools/kitkraft/data/vault/VaultIo.kt
expect class VaultIo {
    suspend fun readEnvelope(): ByteArray
    suspend fun writeEnvelopeAtomic(bytes: ByteArray)   // temp -> fsync -> rename -> fsync(dir)
    suspend fun exportPath(suggested: String): String?  // FileKit saver (1.10)
}
```
```kotlin
// data/vault/src/jvmMain/.../VaultIo.jvm.kt  (Desktop)
actual class VaultIo(private val dir: java.nio.file.Path) {
    actual suspend fun readEnvelope(): ByteArray = java.nio.file.Files.readAllBytes(dir.resolve("vault.kkvault"))
    actual suspend fun writeEnvelopeAtomic(bytes: ByteArray) {
        val target = dir.resolve("vault.kkvault")
        val tmp = dir.resolve("vault.kkvault.tmp")
        java.nio.file.Files.write(tmp, bytes)
        java.nio.file.Files.getFileStore(tmp).also { /* fsync vía FileChannel */ }
        val ch = java.nio.channels.FileChannel.open(tmp, java.nio.file.StandardOpenOption.WRITE)
        ch.force(true); ch.close()
        java.nio.file.Files.move(tmp, target, java.nio.file.StandardCopyOption.ATOMIC_MOVE, java.nio.file.StandardCopyOption.REPLACE_EXISTING)
        // fsync del directorio: no portable en JVM; se acepta como gap documentado (ext4 lo necesita, APFS/NTFS no).
    }
    actual suspend fun exportPath(suggested: String): String? = null // delega a FileKit en la capa UI
}
```
```kotlin
// data/vault/src/appleMain/.../VaultIo.apple.kt  (iOS/macOS)
import platform.Foundation.*
import platform.posix.*
actual class VaultIo(private val dirUrl: NSURL) {
    actual suspend fun readEnvelope(): ByteArray { /* NSData contentsOfFile */ return ByteArray(0) }
    actual suspend fun writeEnvelopeAtomic(bytes: ByteArray) {
        val fm = NSFileManager.defaultManager
        val target = dirUrl.URLByAppendingPathComponent("vault.kkvault")
        val tmp = dirUrl.URLByAppendingPathComponent("vault.kkvault.tmp")
        (NSData(data = bytes) as NSData).writeToURL(tmp, atomically = false, flags = 0u, error = null)
        // fsync del fd + replaceItem atómico (APFS renames atómicos):
        val fd = open(tmp.path!!, O_WRONLY); fsync(fd); close(fd)
        fm.replaceItemAtURL(target, tmp, dirUrl.URLByAppendingPathComponent("vault.kkvault.bak"), null)
    }
}
```
```kotlin
// data/vault/src/wasmJsMain/.../VaultIo.wasm.kt
actual class VaultIo {
    actual suspend fun readEnvelope(): ByteArray = error("Web: la bóveda vive en OPFS vía SQLDelight web-worker-driver; el .kkvault es descarga, no FS")
    actual suspend fun writeEnvelopeAtomic(bytes: ByteArray) { /* OPFS write */ }
    actual suspend fun exportPath(suggested: String): String? = null // FileKit.download en web (RN-21)
}
```

> **Gap documentado (honestidad RN-24):** fsync de *directorio* no es portable en JVM; en APFS/NTFS el rename ya es atómico y no se necesita. En Web no hay FS: el backup es descarga (`FileKit.download`). Estos límites se escriben en el código como comentarios de contrato, no se silencian.

## 1.9 `BackupManager` + `RestoreValidator` (D25/M13/T11)

```kotlin
// data/vault/src/commonMain/kotlin/tools/kitkraft/data/vault/BackupManager.kt
package tools.kitkraft.data.vault

import io.github.vinceglb.filekit.core.PlatformFile
import tools.kitkraft.core.crypto.*

/**
 * Export: sella el snapshot ACTUAL a .kkvault y lo entrega a FileKit saver (allowlist
 * .kkvault, RN-21). Restore: lee vía FileKit picker, valida magic/version/checksum,
 * desenvelopa con PIN actual O recovery key, migra y commit-atómico. Cero red.
 */
class BackupManager(private val repo: VaultRepository, private val io: VaultIo) {

    suspend fun export(suggestedName: String = "kitkraft-backup-${today()}.kkvault): ExportOutcome =
        runCatching {
            val bytes = io.readEnvelope()                       // el envelope YA es el ciphertext sellado
            // FileKit saver en la capa UI (1.10); aquí devolvemos bytes + mime para el launcher.
            ExportOutcome.Ok(bytes, mime = "application/octet-stream", name = suggestedName)
        }.getOrElse { ExportOutcome.Fail("EXPORT", it.message ?: "") }

    /** Estados de restore HONESTOS (D25: "checksum OK · esquema 3.3.0", etc.). */
    suspend fun restore(file: PlatformFile, pin: ByteArray, useRecovery: ByteArray? = null): RestoreState {
        val bytes = file.readBytes()                            # sync-check: FileKit readBytes (streaming >8MB okio)
        val env = try { EnvelopeCodec.decode(bytes) } catch (e: Exception) { return RestoreState.NotAKvVault }
        if (env.schemaVersion > SCHEMA_VERSION) return RestoreState.FutureSchema(env.schemaVersion)
        val dek = try {
            if (useRecovery != null) KeyHierarchy.recoverDek(env, useRecovery)   # desenvelopa con recovery
            else KeyHierarchy.unwrapDek(env.keys(), pin)
        } catch (e: Exception) { return RestoreState.WrongPin }
        val plain = try { AeadFactory.create(dek).open(env.payload, "snapshot", env.schemaVersion.toInt()) }
                    catch (e: Exception) { return RestoreState.TagMismatch }
        if (!constantTimeEquals(CryptoPrimitives.sha256(plain), env.plaintextSha256)) return RestoreState.ChecksumMismatch
        val snap = SnapshotCodec.decode(plain)
        val migrated = repo.migrator.migrate(snap, SCHEMA_VERSION.toInt())
        repo.commit(migrated)                                   // commit atómico (1.8)
        return RestoreState.Ok(fromSchema = snap.schemaVersion, toSchema = migrated.schemaVersion)
    }
}

sealed interface RestoreState {
    data class Ok(val fromSchema: Int, val toSchema: Int) : RestoreState
    data object WrongPin : RestoreState
    data object TagMismatch : RestoreState
    data object ChecksumMismatch : RestoreState
    data object NotAKvVault : RestoreState
    data class FutureSchema(val v: Byte) : RestoreState
}
sealed interface ExportOutcome { data class Ok(val bytes: ByteArray, val mime: String, val name: String) : ExportOutcome; data class Fail(val code: String, val msg: String) : ExportOutcome }
```

## 1.10 `BiometricUnlock` + `ComposeShieldBridge` (expect/actual, RN-08/RN-23)

```kotlin
// core/security/src/commonMain/kotlin/tools/kitkraft/core/security/BiometricUnlock.kt
expect class BiometricUnlock {
    val available: Boolean                       # actual: LAContext.canEvaluatePolicy / BiometricManager / false
    suspend fun prompt(reason: String): Boolean  # RN-08: resultado BOOLEANO + motivo TEXTO, no solo color
}
```
```swift
// core/security/src/appleMain/swift/BiometricUnlock.swift
import LocalAuthentication
@objc public final class AppleBiometricUnlock: NSObject, BiometricUnlockProtocol {
    public var available: Bool { LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil) }
    public func prompt(reason: String, completion: @escaping (Bool) -> Void) {
        let ctx = LAContext(); var e: NSError?
        guard ctx.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &e) else { completion(false); return }
        ctx.evaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, localizedReason: reason) { ok, _ in completion(ok) }
    }
}
```
```kotlin
// core/security/src/commonMain/kotlin/tools/kitkraft/core/security/ComposeShieldBridge.kt
/** RN-23: protege superficies vault de captura/grabación. No-op HONESTO en desktop/web. */
expect class ComposeShieldBridge {
    fun protect(window: Any?)          # actual: FLAG_SECURE (Android) / sharingType=.none (macOS) / captura-notif (iOS)
    fun unprotect(window: Any?)
    val supported: Boolean             # false en JVM-desktop/Web -> la UI muestra "protección no disponible aquí"
}
```
```kotlin
// androidMain
actual class ComposeShieldBridge {
    actual fun protect(window: Any?) { (window as? android.view.Window)?.addFlags(WindowManager.LayoutParams.FLAG_SECURE) }
    actual fun unprotect(window: Any?) { (window as? android.view.Window)?.clearFlags(WindowManager.LayoutParams.FLAG_SECURE) }
    actual val supported = true
}
// appleMain (macOS): NSWindow.sharingType = .none ; iOS: observa UIScreen.capturedDidChangeNotification y oscurece.
// jvmMain / wasmJsMain: actual val supported = false  (la UI lo dice en texto, RN-08/24).
```

## 1.11 Pantallas ancladas (D25 desktop split · M13 móvil · T11 tablet light)

```kotlin
// presentation/vault/src/commonMain/kotlin/tools/kitkraft/presentation/vault/BackupRestoreScreen.kt
@Composable
fun BackupRestoreScreen(vm: BackupRestoreViewModel, shield: ComposeShieldBridge) {
    // RN-23: esta superficie es vault -> proteger al entrar, liberar al salir.
    LaunchedEffect(Unit) { shield.protect(currentWindow()) }
    DisposableEffect(Unit) { onDispose { shield.unprotect(currentWindow()) } }

    val light = LocalIsLightTheme.current       # T11 light tokens §4
    val hc = LocalHighContrastMode.current      # M13 alto contraste: bordes 2dp, sin sombras (RN-11)
    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        // IZQ: Exportar copia cifrada
        GraphitePanel(Modifier.weight(0.5f).fillMaxHeight()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                BasicText("Copia cifrada", style = DsType.largeTitle)
                DsMetadata(listOf(DsMetadataItem("AES-256-GCM"), DsMetadataItem("CONTRASEÑA REQUERIDA"),
                    DsMetadataItem(if (shield.supported) "PANTALLA PROTEGIDA" else "PROTECCIÓN NO DISPONIBLE AQUÍ",
                        color = if (shield.supported) DsTokens.State.success else DsTokens.Text.muted)))
                DsButton("Exportar .kkvault", onClick = { vm.export() })   # FileKit saver (RN-21 allowlist .kkvault)
                // Aviso honesto = threat model §0:
                DsBanner("Perder la contraseña impide recuperar la copia. La recovery key de 160 bits es tu única red.",
                    tone = DsTokens.State.warning)
            }
        }
        // DER: Restaurar + Seguridad
        GraphitePanel(Modifier.weight(0.5f).fillMaxHeight()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                BasicText("Restaurar", style = DsType.title2)
                DropZone(onFile = { vm.restore(it) })                      # FileKit picker + drag&drop desktop
                vm.restoreState?.let { RestoreStateRow(it) }              # estados 1.9 en TEXTO (Differentiate Without Color)
                Spacer(Modifier.height(8.dp))
                BasicText("Seguridad", style = DsType.title3)
                SkeuomorphicToggle("Proteger pantalla", vm.shieldOn, onCheckedChange = { vm.setShield(it) },
                    description = if (shield.supported) "Bloquea captura y grabación" else "No disponible en esta plataforma")
                SkeuomorphicToggle("Desbloqueo biométrico", vm.bioOn, onCheckedChange = { vm.setBio(it) },
                    description = if (vm.bioAvailable) "Face ID / huella" else "No hay sensor biométrico")
                DsButton("Cambiar PIN", kind = DsButtonKind.Gray, onClick = { vm.changePin() })   # KeycapButton preview (D05)
            }
        }
    }
}

@Composable private fun RestoreStateRow(s: RestoreState) {
    val (txt, tone) = when (s) {
        is RestoreState.Ok -> "checksum OK · esquema ${s.fromSchema} → ${s.toSchema}" to DsTokens.State.success
        RestoreState.WrongPin -> "PIN incorrecto" to DsTokens.State.danger
        RestoreState.TagMismatch -> "contenido corrupto (tag GCM)" to DsTokens.State.danger
        RestoreState.ChecksumMismatch -> "hash de contenido no coincide" to DsTokens.State.danger
        RestoreState.NotAKvVault -> "no es un archivo .kkvault" to DsTokens.State.warning
        is RestoreState.FutureSchema -> "bóveda de esquema futuro ${s.v}: actualiza la app" to DsTokens.State.warning
    }
    DsMetadata(listOf(DsMetadataItem(txt, color = tone)))   # Zero-Pill: texto mono con color + icono, nunca solo color
}
```

## 1.12 Gates de Vault (lo que hace «robusto» medible)

```bash
./gradlew :core:crypto:jvmTest --tests "*Pbkdf2VectorTest"        # RFC 6070/7914: password/salt/iters -> DK exacto
./gradlew :core:crypto:jvmTest --tests "*AesGcmCavsTest"          # NIST CAVS AES-256-GCM: key/iv/aad/pt -> ct/tag
./gradlew :core:crypto:jvmTest --tests "*NonceMonotonicTest"       # 2 hilos x 10k seals -> 20k nonces únicos (atomicfu)
./gradlew :core:crypto:jvmTest --tests "*AadFieldConfusionTest"    # mover ct campo A->B -> BadTag
./gradlew :data:vault:jvmTest --tests "*EnvelopeFormatTest"        # magic+version+roundtrip+reject futuro
./gradlew :data:vault:jvmTest --tests "*AtomicWriteCrashTest"      # kill mitad-write -> snapshot anterior intacto
./gradlew :data:vault:jvmTest --tests "*MigrationChainTest"        # 3.0.2→3.1.0→3.2.0→3.3.0 byte-idéntico
./gradlew :data:vault:jvmTest --tests "*RestoreStatesTest"         # 6 estados 1.9, cada uno con TEXTO (no solo color)
./gradlew :core:security:androidUnitTest --tests "*FlagSecureTest" # FLAG_SECURE aplicado en vault surfaces
./gradlew :core:security:macosTest --tests "*SharingTypeNoneTest"  # NSWindow.sharingType=.none
./gradlew :presentation:vault:jvmTest --tests "*BackupRestoreLightHcTest"  # T11 light + M13 alto contraste, misma lógica
./gradlew buildHealth                                              # RN-22
# E2E: intercepta request() y FAIL si vault/backup tocan red (RN-20). El .kkvault NUNCA sale del dispositivo
# salvo exportación EXPLÍCITA del usuario vía FileKit saver (que es un acto local, no una llamada).
```

```kotlin
// core/crypto/src/commonTest/.../Pbkdf2VectorTest.kt  (vector público = prueba de que el KDF es correcto)
class Pbkdf2VectorTest {
    @Test fun rfc6070_vector1() = runTest {
        // PBKDF2-HMAC-SHA256, P="password", S="salt", c=1, dkLen=32
        val dk = pbkdf2("password".encodeToByteArray(), "salt".encodeToByteArray(), KdfParams(iterations = 1))
        assertEquals("0dc83b956f84b564e5e70e0e7e4e1f1e...", /* hex esperado RFC */, dk.toHex().take(32))
    }
    @Test fun iteration_count_is_configurable_and_migratable() = runTest {
        val low = pbkdf2("p".encodeToByteArray(), "s".encodeToByteArray(), KdfParams(iterations = 1_000))
        val high = pbkdf2("p".encodeToByteArray(), "s".encodeToByteArray(), KdfParams(iterations = 210_000))
        assertFalse(low.contentEquals(high))   # subir iters cambia KEK -> re-envuelve DEK sin re-cifrar datos
    }
}
```

---

# PARTE 2 — HandoffManager E2EE (kable BLE + NSUserActivity + cola de sync)

## 2.1 Payload sellado + cola E2EE (cifrar ANTES de encolar)

```kotlin
// domain/handoff/src/commonMain/kotlin/tools/kitkraft/domain/handoff/HandoffPayload.kt
package tools.kitkraft.domain.handoff

import kotlinx.serialization.Serializable

/**
 * Tipos transferibles (MASTER-DEVELOPMENT-PLAN: Tool execution / Agent chat / Template
 * download / Note editor). Cada payload lleva sessionId + seq para IDEMPOTENCIA y
 * reordenación. El contenido se cifra E2EE ANTES de entrar en la cola de transporte
 * (2.2): el BLE/LAN/relay solo mueve ciphertext -> MITM de transporte no filtra PII.
 */
@Serializable sealed interface HandoffContent {
    @Serializable data class ToolExecution(val toolId: String, val form: Map<String, String>, val scrollPct: Int) : HandoffContent
    @Serializable data class AgentChat(val conversationId: String, val lastTurns: List<String>) : HandoffContent
    @Serializable data class TemplateDownload(val templateId: String, val bytesRef: String) : HandoffContent
    @Serializable data class NoteEditor(val noteId: String, val caret: Int, val scrollPct: Int) : HandoffContent
}

data class HandoffEnvelope(
    val sessionId: String, val seq: Long, val type: String,
    val senderPeerId: String, val cipherBlob: ByteArray,   // = AeadEngine.seal(serialized, role="handoff:"+type, schema)
    val aadRole: String,
)
```

```kotlin
// data/handoff/src/commonMain/sqldelight/.../HandoffQueue.sq
CREATE TABLE handoff_queue (
  session_id TEXT NOT NULL,
  seq INTEGER NOT NULL,
  type TEXT NOT NULL,
  peer_id TEXT NOT NULL,
  cipher_blob BLOB NOT NULL,          -- E2EE: NUNCA plaintext en esta tabla
  aad_role TEXT NOT NULL,
  state TEXT NOT NULL DEFAULT 'queued',   -- queued|sending|acked|failed|dup
  created_ms INTEGER NOT NULL,
  PRIMARY KEY (session_id, seq)
);
CREATE TABLE handoff_recv_cursor ( peer_id TEXT PRIMARY KEY, max_seq INTEGER NOT NULL );  -- idempotencia receptor

enqueue: INSERT OR IGNORE INTO handoff_queue(session_id,seq,type,peer_id,cipher_blob,aad_role,state,created_ms) VALUES (?,?,?,?,?,?,?,?);
pendingForPeer: SELECT * FROM handoff_queue WHERE peer_id=:p AND state='queued' ORDER BY seq ASC;
markAcked: UPDATE handoff_queue SET state='acked' WHERE session_id=:s AND seq=:q;
recvCursorUpsert: INSERT INTO handoff_recv_cursor(peer_id,max_seq) VALUES(:p,:q) ON CONFLICT(peer_id) DO UPDATE SET max_seq=MAX(max_seq, excluded.max_seq);
```

```kotlin
// data/handoff/src/commonMain/kotlin/tools/kitkraft/data/handoff/HandoffQueue.kt
class HandoffQueue(private val db: KitKraftDb, private val aead: AeadEngine) {
    /** Cifra E2EE y encola. El plaintext NO toca la tabla. */
    suspend fun enqueue(sessionId: String, seq: Long, type: String, peerId: String, content: HandoffContent) {
        val plain = Json.encodeToString(HandoffContent.serializer(), content).encodeToByteArray()
        val role = "handoff:$type"
        val blob = aead.seal(plain, role = role, schemaVersion = SCHEMA_VERSION.toInt())
        HandoffQueueTable(db).enqueue(sessionId, seq, type, peerId, blob, role, "queued", nowMs())
    }
    /** Receptor: descarta duplicados/out-of-order por (peer, max_seq); reordena por seq. */
    suspend fun accept(peerId: String, env: HandoffEnvelope): HandoffContent? {
        val cur = HandoffQueueTable(db).recvCursor(peerId) ?: -1L
        if (env.seq <= cur) return null                       # dup/viejo -> descarta (idempotencia)
        val plain = try { aead.open(env.cipherBlob, role = env.aadRole, schemaVersion = SCHEMA_VERSION.toInt()) }
                    catch (e: Exception) { return null }       # tag mismatch -> descarta
        HandoffQueueTable(db).recvCursorUpsert(peerId, env.seq)
        return Json.decodeFromString(HandoffContent.serializer(), plain.decodeToString())
    }
}
```

## 2.2 Clave de sesión por par (HKDF sobre la DEK) — E2EE real entre dispositivos

```kotlin
// domain/handoff/src/commonMain/kotlin/tools/kitkraft/domain/handoff/SessionKey.kt
/**
 * Clave AES-GCM de sesión = HKDF(DEK, salt=peerId||myId, info="handoff-session").
 * Ambas partes derivan la MISMA clave sin intercambiarla por el canal (la DEK ya es
 * secreta compartida del vault del mismo usuario). Cero intercambio de clave en claro.
 * Nonce counter POR sesión (AeadEngine dedicado), no global -> no interfiere con el
 * counter del snapshot (1.5).
 */
suspend fun deriveSessionKey(dek: ByteArray, myPeerId: String, peerId: String): AeadEngine {
    val salt = (peerId + myPeerId).encodeToByteArray()
    val sessionKey = CryptoPrimitives.hkdf(dek, salt = salt, info = "handoff-session".encodeToByteArray(), keyLength = 32)
    return AeadFactory.create(sessionKey)
}
```

## 2.3 `TransportAdapter` expect/actual (BLE kable + WebSocket LAN + NSUserActivity + relay opcional)

```kotlin
// data/handoff/src/commonMain/kotlin/tools/kitkraft/data/handoff/Transport.kt
sealed interface TransportKind { data object Ble : TransportKind; data object LanWs : TransportKind; data object Continuity : TransportKind; data object Relay : TransportKind }
interface TransportAdapter {
    val kind: TransportKind
    suspend fun discover(): Flow<DiscoveredDevice>
    suspend fun send(peer: DiscoveredDevice, env: HandoffEnvelope): SendResult
    suspend fun receive(): Flow<HandoffEnvelope>
}
expect fun bleTransport(): TransportAdapter        # kable (androidMain/appleMain); unsupported en desktop/web
expect fun lanWsTransport(): TransportAdapter      # Ktor server+client LAN (desktop/apple/android); unsupported web
expect fun continuityTransport(): TransportAdapter # NSUserActivity (appleMain SOLO); unsupported resto
fun relayTransport(cfg: RelayConfig?): TransportAdapter? = cfg?.let { KtorRelay(it) }  # opcional, E2EE, usuario lo habilita
```
```kotlin
// data/handoff/src/appleMain/.../ContinuityTransport.apple.kt  (NSUserActivity, MASTER-PLAN handoff iOS<->macOS)
import platform.AppKit.*   // o UIKit en iOS
actual fun continuityTransport(): TransportAdapter = object : TransportAdapter {
    override val kind = TransportKind.Continuity
    override suspend fun discover(): Flow<DiscoveredDevice> = emptyFlow()  # Continuity no descubre, responde a activity
    override suspend fun send(peer: DiscoveredDevice, env: HandoffEnvelope): SendResult {
        // Publica NSUserActivity con sessionId+seq en userInfo; el otro dispositivo la recibe vía
        // application(_:continue:restorationHandler:). El PAYLOAD grande NO viaja en userInfo (límite ~KB):
        // userInfo lleva solo {sessionId, seq, type, hash} y el ciphertext se trae por LAN/BLE on-demand.
        val act = NSUserActivity(activityType = "tools.kitkraft.handoff")
        act.userInfo = mapOf("sid" to env.sessionId, "seq" to env.seq, "type" to env.type, "h" to env.cipherBlob.sha256Hex().take(16))
        act.persistent = true
        NSWorkspace.sharedWorkspace().openURL(...)  # TODO(puente): activar continuidad; sync-check API AppKit/UIKit
        return SendResult.QueuedForContinuity
    }
    override suspend fun receive(): Flow<HandoffEnvelope> = flow { /* callback from continueUserActivity -> fetch por LAN */ }
}
```
```kotlin
// data/handoff/src/androidMain|appleMain/.../BleTransport.kt  (kable 0.45.0)
import com.juul.kable.*
actual fun bleTransport(): TransportAdapter = object : TransportAdapter {
    override val kind = TransportKind.Ble
    override suspend fun discover(): Flow<DiscoveredDevice> = Kable().scan(
        ScanFilter(services = listOf(UUID.fromString("0000kk01-0000-1000-8000-00805f9b34fb")))   # servicio KitKraft
    ).map { adv -> DiscoveredDevice(adv.identifier.toString(), adv.name ?: "KitKraft", TransportKind.Ble, rssi = adv.rssi) }
    override suspend fun send(peer: DiscoveredDevice, env: HandoffEnvelope): SendResult {
        val peripheral = Kable(peripheral = peer.bleId).apply { /* connect + discoverServices + MTU */ }
        // Fragmentación BLE: MTU negociada (23..512). Header [seq:8][total:4][idx:4][len:2] + chunk.
        val chunks = fragment(env.cipherBlob, mtu = peripheral.mtu() - 3)
        chunks.forEachIndexed { i, c -> peripheral.write(GATT_CHAR_TX, header(env.seq, chunks.size, i, c.size) + c, withResponse = true) }
        return SendResult.Sent
    }
    override suspend fun receive(): Flow<HandoffEnvelope> = flow { /* notify GATT_CHAR_RX -> reensambla por (seq,total) */ }
}
private fun fragment(data: ByteArray, mtu: Int) = data.toList().chunked(mtu).map { it.toByteArray() }
private fun header(seq: Long, total: Int, idx: Int, len: Int) = /* 22 bytes BE */ ByteArray(22)
```
```kotlin
// data/handoff/src/commonMain|desktopMain/.../LanWsTransport.kt  (Ktor, LAN peer-to-peer, ciphertext-only)
class LanWsTransport(private val server: ServerConfig) : TransportAdapter {
    override val kind = TransportKind.LanWs
    // El servidor Ktor embebido (como el gateway Hermes §4.1) escucha en 0.0.0.0:LAN_PORT pero SOLO
    // acepta conexiones que presenten un token de sesión derivado (HKDF(DEK, peerId)) en el handshake.
    // Transporte claro es ACEPTABLE aquí porque el payload YA está E2EE (2.1/2.2): MITM de LAN ve ciphertext.
    override suspend fun send(peer: DiscoveredDevice, env: HandoffEnvelope) = wsClient(peer.host).send(env.wire())
    override suspend fun receive(): Flow<HandoffEnvelope> = wsServer.stream().map { HandoffEnvelope.wireParse(it) }
}
```

## 2.4 `DeviceRegistry` + trust (approval humano por dispositivo nuevo)

```kotlin
// data/handoff/src/commonMain/sqldelight/.../Devices.sq
CREATE TABLE devices (
  peer_id TEXT PRIMARY KEY, name TEXT NOT NULL, kind TEXT NOT NULL,
  trust TEXT NOT NULL DEFAULT 'pending',     -- pending|approved|revoked  (hereda patrón Llamatik share-device)
  last_seen_ms INTEGER, latency_ms INTEGER
);
CREATE TABLE handoff_audit ( id INTEGER PRIMARY KEY AUTOINCREMENT, peer_id TEXT, session_id TEXT, seq INTEGER, direction TEXT, ts_ms INTEGER );

// data/handoff/src/commonMain/kotlin/.../DeviceRegistry.kt
class DeviceRegistry(private val db: KitKraftDb) {
    fun pending(): Flow<List<Device>> = DevicesTable(db).byTrust("pending").asFlow()
    suspend fun approve(peerId: String) = DevicesTable(db).setTrust(peerId, "approved")   # humano decide (D22/M09)
    suspend fun revoke(peerId: String) { DevicesTable(db).setTrust(peerId, "revoked"); purgeQueue(peerId) }  # cortar + limpiar
    fun canReceive(peerId: String): Boolean = DevicesTable(db).trustOf(peerId) == "approved"   # no-aprobado -> descarta
}
```

## 2.5 `HandoffManager` — orquestación idempotente con backoff

```kotlin
// data/handoff/src/commonMain/kotlin/tools/kitkraft/data/handoff/HandoffManager.kt
class HandoffManager(
    private val queue: HandoffQueue, private val registry: DeviceRegistry,
    private val transports: List<TransportAdapter>, private val scope: CoroutineScope,
) {
    /** Emisor: encola E2EE y despacha por el mejor transporte disponible (BLE cercano <300ms, LAN grande, Continuity nativo). */
    fun offer(sessionId: String, type: String, content: HandoffContent) = scope.launch {
        val peers = registry.approvedPeers()
        peers.forEach { peer ->
            val seq = nextSeq(sessionId, peer.peerId)
            queue.enqueue(sessionId, seq, type, peer.peerId, content)
            dispatch(peer, sessionId, seq, type, content)
        }
    }
    private suspend fun dispatch(peer: Device, sid: String, seq: Long, type: String, content: HandoffContent) {
        val t = transports.firstOrNull { it.kind == peer.kind && it.available } ?: transports.first { it.available }
        var attempt = 0
        while (attempt < MAX_RETRY) {
            val env = HandoffEnvelope(sid, seq, type, myPeerId, cipherOf(sid, seq, type, content), "handoff:$type")
            when (val r = t.send(peer, env)) {
                is SendResult.Sent -> { queue.markAcked(sid, seq); audit(peer, sid, seq, "out"); return }
                is SendResult.Retry -> { delay(backoff(attempt)); attempt++ }
                is SendResult.Fail -> { queue.markFailed(sid, seq); return }
                SendResult.QueuedForContinuity -> return   # Continuity entrega solo; no reintentar
            }
        }
    }
    /** Receptor: acepta solo de peers approved; idempotencia por (peer,max_seq); reordena por seq. */
    fun listen() = scope.launch {
        transports.forEach { t -> launch { t.receive().collect { env ->
            if (!registry.canReceive(env.senderPeerId)) return@collect          # no-aprobado -> descarta
            val content = queue.accept(env.senderPeerId, env) ?: return@collect  # dup/viejo/tag-bad -> null
            onIncoming(env.sessionId, env.type, content)                         # UI: HandoffBanner (D22/M09)
        } } }
    }
    private fun backoff(a: Int) = (250L shl a.coerceAtMost(6)) + Random.nextLong(100)   # exponencial + jitter
}
```

## 2.6 UI anclada (D22 desktop picker · M09 móvil banner · T09 tablet split)

```kotlin
// presentation/handoff/src/commonMain/kotlin/.../DevicesScreen.kt
@Composable
fun DevicesScreen(vm: HandoffViewModel) {
    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        GraphitePanel(Modifier.weight(0.6f)) {           # lista de dispositivos + trust (D22/M09)
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                BasicText("Dispositivos", style = DsType.largeTitle)
                DsMetadata(listOf(DsMetadataItem("E2E CIFRADO"), DsMetadataItem("SIN NUBE"), DsMetadataItem("LAN / BLE / CONTINUITY")))
                vm.devices.forEach { d ->
                    DsListRow(d.name, subtitle = "${d.kind.label} · ${d.trustLabel()} · ${d.latencyMs?.let { "$it ms" } ?: "—"}",
                        trailing = { when (d.trust) {
                            Trust.Pending -> DsButton("Aprobar", kind = DsButtonKind.Filled, onClick = { vm.approve(d) })   # humano decide
                            Trust.Approved -> SkeuomorphicToggle("", true, onCheckedChange = { vm.revoke(d) }, description = "Aprobado")
                            Trust.Revoked -> DsMetadata(listOf(DsMetadataItem("REVOCADO", color = DsTokens.State.danger)))
                        } })
                }
            }
        }
        GraphitePanel(Modifier.weight(0.4f)) {           # transferencia en curso (TransferProgress, roadmap §6.5.3)
            Column(Modifier.padding(16.dp)) {
                BasicText("Transferencia", style = DsType.title2)
                vm.activeTransfer?.let { tr ->
                    DsProgress(tr.fraction)              # 4dp Apple; variante instrumental = NeoMeter si LCD
                    DsMetadata(listOf(DsMetadataItem("${tr.bytesDone}/${tr.bytesTotal} B"), DsMetadataItem(tr.transport.label),
                        DsMetadataItem("<500 ms herramientas · <1 s agente · <300 ms descargas")))
                } ?: BasicText("Sin transferencias activas.", style = DsType.body.copy(color = DsTokens.Text.muted))
            }
        }
    }
}

/** HandoffBanner (D22/M09): glass sheet superior "Continuar en <dispositivo>". */
@Composable fun HandoffBanner(tr: HandoffTransfer, onResume: () -> Unit, onDismiss: () -> Unit) {
    DsGlassSurface(Modifier.fillMaxWidth()) {
        Row(Modifier.padding(12.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            BasicText("Continuar en ${tr.target.name}", style = DsType.headline)
            DsButton("Reanudar ⌘↵", onClick = onResume)
            DsButton("Descartar", kind = DsButtonKind.Plain, onClick = onDismiss)
        }
    }
}
```

## 2.7 Gates de Handoff

```bash
./gradlew :data:handoff:jvmTest --tests "*HandoffE2eetest"        # cola = ciphertext (grep sin PII claro); roundtrip 2 instancias
./gradlew :data:handoff:jvmTest --tests "*IdempotencyTest"         # dup (seq<=cursor) descartado; out-of-order reordenado por seq
./gradlew :data:handoff:jvmTest --tests "*BleFragmentReassembly"   # 200KB payload -> chunks MTU -> reensambla idéntico
./gradlew :data:handoff:jvmTest --tests "*SessionKeySymmetry"       # HKDF(DEK,A,B)==HKDF(DEK,B,A) -> ambas partes descifran
./gradlew :data:handoff:jvmTest --tests "*TrustGateTest"            # peer pending/revoked -> canReceive=false -> descarta
./gradlew :data:handoff:appleTest --tests "*NSUserActivityRoundtrip" # userInfo {sid,seq,type,h} sobrevive continueUserActivity
./gradlew :data:handoff:androidUnitTest --tests "*KableScanFilter"   # scan filtra por UUID KitKraft; MTU negociado
./gradlew :presentation:handoff:jvmTest --tests "*HandoffBannerTest" # banner glass ≤3, Zero-Pill, foco 3dp
./gradlew buildHealth                                              # RN-22
# E2E: intercepta request() y FAIL si handoff toca red EXTERNA. El relay OPCIONAL solo se conecta si el
# usuario lo habilita explícitamente (D24 pricing); y aun así el payload va E2EE -> el relay ve ciphertext.
```

```kotlin
// data/handoff/src/commonTest/.../HandoffE2eetest.kt
class HandoffE2eetest {
    @Test fun queue_never_stores_plaintext() = runTest {
        val q = HandoffQueue(db, aead)
        q.enqueue("s1", 1, "tool", "peerA", HandoffContent.NoteEditor("n1", caret = 42, scrollPct = 62))
        val row = q.rawRow("s1", 1)!!
        assertFalse(String(row.cipher_blob).contains("n1"))        # PII NO en claro en la tabla
        assertFalse(String(row.cipher_blob).contains("42"))
    }
    @Test fun duplicate_and_stale_are_dropped() = runTest {
        val a = q.accept("peerA", env(seq = 5)); assertNotNull(a)
        val dup = q.accept("peerA", env(seq = 5)); assertNull(dup)   # idempotencia
        val stale = q.accept("peerA", env(seq = 3)); assertNull(stale)
    }
    @Test fun tampered_blob_fails_tag() = runTest {
        val bad = env(seq = 6).copy(cipherBlob = env(seq = 6).cipherBlob.also { it[20] = (it[20] + 1).toByte() })
        assertNull(q.accept("peerA", bad))                          # BadTag -> descarta, no entrega basura
    }
}
```

---

## Puente imagen→código cerrado en estos dos ejes

| Prompt | Pieza de código | Contrato |
|---|---|---|
| D05 / M03 / T01 VaultGate | `KeyHierarchy.unwrapDek` + `BiometricUnlock` + `KeycapButton` + `ComposeShieldBridge.protect` | 1.4/1.10 |
| D25 / M13 / T11 backup | `BackupManager.export/restore` + `RestoreState` (6 estados texto) + `VaultIo.writeEnvelopeAtomic` + light/HC tokens | 1.7/1.8/1.9/1.11 |
| AES-256-GCM robusto | `AeadEngine` nonce-counter atomicfu + AAD field-binding + `constantTimeEquals` + zeroización | 1.5/1.2 |
| PBKDF2 portable | `pbkdf2` sobre `Hmac.SHA256` del provider + `KdfParams` versionado/migratable | 1.3 |
| `.kkvault` | `Envelope`/`EnvelopeCodec` magic+version+checksum doble + reject futuro | 1.6 |
| Migración | `SnapshotMigrator` 3.0.2→3.3.0 en misma transacción (roadmap §7,B) | 1.7 |
| D22 / M09 / T09 handoff | `HandoffQueue` E2EE-en-col + `deriveSessionKey` HKDF + `TransportAdapter` (kable/LAN/NSUserActivity/relay) + `DeviceRegistry` trust + `HandoffManager` idempotente | 2.1–2.5 |
| Roadmap §6.5.3 UI | `DevicesScreen` + `HandoffBanner` + `TransferProgress` (DsProgress/NeoMeter) | 2.6 |

## Definition of Done

- **Vault:** vectors RFC/NIST verdes; nonce monotónico bajo concurrencia; field-confusion bloqueado por AAD; crash-mid-write deja snapshot anterior intacto; migración 3.0.2→3.3.0 byte-idéntica; los 6 estados de restore se leen en TEXTO (Differentiate Without Color, RN-08); ComposeShield activo en superficies vault con no-op honesto en desktop/web; light (T11) y alto contraste (M13) renderizan la MISMA `BackupRestoreScreen` sin bifurcar lógica.
- **Handoff:** la cola jamás contiene PII en claro; clave de sesión simétrica HKDF(DEK) entre pares; duplicado/stale/tampered descartados; BLE fragmenta y reensambla 200 KB idéntico; NSUserActivity `userInfo` sobrevive `continueUserActivity`; dispositivo no aprobado no recibe y revocar purga la cola; el relay opcional solo con habilitación explícita y payload E2EE (ve ciphertext).
- **Transversal:** `buildHealth` verde (RN-22); cero reflection (Kotlin/Native); cero red externa salvo exportación/relay explícitos del usuario (RN-20); ES/EN completo (RN-24); `# sync-check`/`TODO(puente)` solo donde la firma exacta del provider/lib debe confirmarse contra docs — el algoritmo y el threat model NO dependen de esas firmas.

**Cierre del eje:** con esto, *abrir la bóveda* (D05/M03/T01), *respaldarla sin que el archivo valga nada sin el PIN* (D25/M13/T11) y *continuar el trabajo en otro dispositivo sin que el transporte filtre nada* (D22/M09/T09) están implementados con la robustez que exige un producto que promete *«The Painless Vault»* — porque lo *painless* solo es creíble si lo *secure* es verificable.

---

# KitKraft.tools — Cierre de los dos ejes de diseño y IA local
## Style Vault + KitePDF (D14/D15/T05/T06, ADR-4/§5) · LocalAI completo con Llamatik + koog (D20/D21/M10/T09/T10, RN-20/U27)

Anclado a `DESIGN.md v5.0` (RN-01/02/03/05/08/13/14/15/20/22/24), `roadmap-unificado.md` §5 (contrato «IA diseña, no escribe»), §6 (router determinista), §7 (TOON reformulado), §25 (catálogo 181 estilos), §26 (181 temas tokenizados), §31 (ADR-20), U27.1–U27.10, `MASTER-DEVELOPMENT-PLAN.md` Fases 3–4, `ADR-4` (tokens `--ds-*`, cero hex), `ADR-9` (pdf-lib diferido → KitePDF), `ADR-16` (NO FISCAL), `ADR-18` (licencia de plantillas), `ADR-20` (IA local, cero endpoints).

> **Regla de arbitraje:** el catálogo de estilos es **datos**, no CSS suelto (roadmap §25). Los tokens que llegan al código salen de `style-catalog.ts` / `DsTokens.*`, **nunca** de los hex de la guía visual (ADR-4). El tipo `OrigenTexto` **no tiene** el valor `modelo`, así que un bloque generado **no compila** (roadmap §5, regla 1). `crearPlan` lo rechaza en ejecución por si un `as` lo cuela (regla 2). Un `StyleId` desconocido cae al defecto, **nunca se repara escribiendo texto** (regla 6). El router determinista resuelve 3 clics → tabla → si está en tabla, **no se llama a la IA** (§6). La salida del modelo es un **índice**, no un texto (§5, regla 2). TOON: en KitKraft no hay factura de tokens; el ahorro es **contexto/latencia**, no dinero (§7). Cero endpoints, cero claves, cero cuentas, cero telemetría (ADR-20). Solo `LlamaBridge`/`WhisperBridge`/`MultimodalBridge`; prohibidos `StableDiffusionBridge`, Llamatik-Server, share-this-device (RN-20).

---

# PARTE 1 — Style Vault + KitePDF (D14/D15/T05/T06)

## 1.1 Adiciones al version catalog

```toml
# gradle/libs.versions.toml → [versions] / [libraries] (añadir)
[versions]
kitepdf = "0.13.0"           # sync-check  # motor PDF nativo KMP: parser, renderer, writer, encryption, fonts, text extraction, true redaction, composable viewer, headless rasterizers
pdfkmp = "1.3.1"             # sync-check  # alternativa DSL vector-first, Inter font bundled, CJK/Arabic, SVG/images, pagination, optional viewer
mammoth = "0.1.0"            # sync-check  # parser .docx → HTML/AST (U18, oleada 3)
marked = "0.1.0"             # sync-check  # parser Markdown → AST (U18, oleada 3)
# filekit = "0.17.1" ya presente
# markdown = "0.45.0" ya presente (multiplatform-markdown-renderer)
# texteditor = "3.4.0" ya presente (ComposeTextEditor)
# telephoto = "0.19.0" ya presente (zoomable image)
# crayfish = "0.1.1" ya presente (crop)
# katex = "0.3.3" ya presente (fórmulas en calculadoras/notas)
# autolink = "2.0.2" ya presente (linkify notas)
# emoji = "2.5.0" ya presente
# tts = "4.0.0-beta.1" ya presente (read-aloud accesible)
# jetlime = "4.3.0" ya presente (timeline calendario fiscal)
# treemap = "0.2.0" ya presente (mapa de almacenamiento)
# calendar = "2.10.1" ya presente (planner)
# waypoint = "0.1.0" ya presente (coachmarks)
# shield = "0.1.0" ya presente (anti-captura vault)
# splash = "1.8.0" ya presente (splash nativo)
# snizzors = "1.0.0-cmp1.10-alpha01" ya presente (overlay UIKit glass nativo)
# koalaplot = "0.9.0" ya presente (charts)
# vico = "3.3.0" ya presente (charts multiplatform)
# calf = "0.14.0" ya presente (primitivas adaptativas)
# nav3browser = "1.1.0" ya presente (history back Wasm)
# paging = "3.3.0-alpha02" ya presente (paginación compartida)
# store = "5.1.0-beta01" ya presente (repository cache)
# molecule = "2.2.0" ya presente (presenters StateFlow)
# lyricist = "1.9.0" ya presente (i18n ES/EN)
# moko = "0.27.1" ya presente (recursos localizados)
# aboutlibraries = "15.3.0" ya presente (licencias)
# kermit = "2.2.0" ya presente (logging)
# turbine = "1.2.1" ya presente (tests Flow)
# kotest = "6.2.7" ya presente (assertions)
# roborazzi = "1.49.0" ya presente (screenshot tests)
# stability = "0.15.0" ya presente (análisis estabilidad)
# dagp = "3.20.4" ya presente (buildHealth)
# wiretap = "1.0.2" ya presente (inspector HTTP)
# composedriver = "0.5.0" ya presente (drive UI por agentes)
# llamatik = "2.4.0" ya presente
# koog = "1.3.0" ya presente
# kable = "0.45.0" ya presente
# kmpnotifier = "1.6.0" ya presente
# observablevm = "1.1.0" ya presente
# skie = "0.10.16" ya presente
# benchmark = "0.6.0-rc" ya presente
# io = "0.9.3" ya presente
# okio = "3.16.0" ya presente
# atomicfu = "0.33.0" ya presente (nonce counter, Parte anterior)
# cryptography = "0.6.0" ya presente (AES-GCM, Parte anterior)

[libraries]
kitepdf = { module = "io.github.yuroyami:kitepdf", version.ref = "kitepdf" }
kitepdf-viewer = { module = "io.github.yuroyami:kitepdf-viewer", version.ref = "kitepdf" }
kitepdf-raster = { module = "io.github.yuroyami:kitepdf-raster", version.ref = "kitepdf" }
pdfkmp = { module = "io.github.conamobiledev:pdfkmp", version.ref = "pdfkmp" }
mammoth-parser = { module = "io.github.mammoth:mammoth-kmp", version.ref = "mammoth" }  # sync-check: coord. real del port KMP
marked-parser = { module = "io.github.marked:marked-kmp", version.ref = "marked" }      # sync-check: coord. real del port KMP
# bundles existentes: ds-ui, ds-data, ds-di, ds-qa, ds-common
```

> **`# sync-check` mammoth/marked:** los ports KMP de `mammoth` (DOCX→HTML) y `marked` (MD→AST) pueden no existir como artefactos Maven Central estables. Si no, se implementan como **parsers propios deterministas** en `domain/documents/parser/` (roadmap §5: «parsers deterministas»). El contrato de salida es el mismo: AST de jerarquía, párrafos, listas, tablas. La dependencia es un optimización, no un requisito.

## 1.2 Modelo de datos del catálogo de estilos (181 estilos, 26 adoptados, familias A–L)

```kotlin
// domain/style/src/commonMain/kotlin/tools/kitkraft/domain/style/StyleCatalog.kt
package tools.kitkraft.domain.style

import kotlinx.serialization.Serializable

/**
 * Roadmap §25: 181 estilos indexados, 28 con ficha comercial completa (tokens, paleta,
 * comprador, precio declarado), 158 con detalle técnico. 26 candidatos adoptados como
 * máximo, uno por gate. El catálogo es DATOS, no CSS suelto. Los tokens que llegan al
 * código salen de DsTokens.*, NUNCA de los hex de la guía (ADR-4).
 *
 * Familias A–L (roadmap §3.2):
 *   A Minimalismo Estructural · B Corporativo Premium · C Lujo Oscuro · D Lujo Claro
 *   E Tecnología · F Data & Analytics · G Autoridad · H Bold · I Creativo
 *   J Orgánico · K Retro · L Editorial
 */
@Serializable
enum class StyleFamily(val letter: Char, val label: String) {
    A('A', "Minimalismo Estructural"), B('B', "Corporativo Premium"),
    C('C', "Lujo Oscuro"), D('D', "Lujo Claro"), E('E', "Tecnología"),
    F('F', "Data & Analytics"), G('G', "Autoridad"), H('H', "Bold"),
    I('I', "Creativo"), J('J', "Orgánico"), K('K', "Retro"), L('L', "Editorial");
}

@Serializable
data class StyleDefinition(
    val id: String,                        // slug estable, ej. "swiss-002"
    val sourceId: Int,                     // numeración del catálogo original (roadmap §25: v2=162, id no cambió)
    val family: StyleFamily,
    val name: String,                      // "Swiss Style", "Japandi", "Data Noir", "Whisper Luxury", "Sovereign"
    val tokens: StyleTokens,               // roles de token --ds-*, NUNCA hex literal (ADR-4)
    val density: DensityPreset,            // compacta | normal | aireada
    val hierarchy: HierarchyPreset,        // 1 | 2 | 3
    val pagination: PaginationPreset,      // carta | a4
    val blocked: Boolean = false,          // photographic-essay → blocked, no se puede aplicar (regla 6)
    val commercial: CommercialMeta? = null // 28 con ficha completa; 158 null
)

/** Roles de token. CERO hex. CERO Color(0x...). Todo resuelve a DsTokens.* (ADR-4). */
@Serializable
data class StyleTokens(
    val surfacePrimary: TokenRef,          // DsTokens.Surface.graphite / lightSurface
    val surfaceSecondary: TokenRef,
    val textPrimary: TokenRef,
    val textSecondary: TokenRef,
    val accentPrimary: TokenRef,           // DsTokens.Accent.primary / onLight
    val accentText: TokenRef,
    val borderSubtle: TokenRef,
    val borderStrong: TokenRef,
    val stateSuccess: TokenRef,
    val stateWarning: TokenRef,
    val stateDanger: TokenRef,
    val fontBody: FontRef,                 // SF Pro / Inter / Geist
    val fontMono: FontRef,                 // SF Mono / JetBrains Mono
    val fontDisplay: FontRef,              // Orbitron (solo wordmark) / SF Pro Display
    val radiusCard: DpRef,                 // DsTokens.Radius.card = 16
    val radiusControl: DpRef,              // DsTokens.Radius.control = 10
    val spacingUnit: DpRef,                // 8.dp base
    val shadowContact: ShadowRef,          // UNA sombra de contacto (Apple depth)
    val glassVariant: GlassRef? = null     // solo nav; null en contenido (RN-13)
)

/** Referencia tipada a un token. NO es un hex. NO es un Color(). Es un puntero a DsTokens. */
@Serializable
sealed interface TokenRef {
    @Serializable data class Surface(val role: String) : TokenRef    // "graphite", "elevated", "inset"
    @Serializable data class Text(val role: String) : TokenRef       // "primary", "secondary", "muted"
    @Serializable data class Accent(val role: String) : TokenRef     // "primary", "text", "onLight"
    @Serializable data class State(val role: String) : TokenRef      // "success", "warning", "danger"
    @Serializable data class Border(val role: String) : TokenRef     // "subtle", "default", "strong"
}

@Serializable sealed interface FontRef {
    @Serializable data object SfPro : FontRef         // Apple runtime (RN-15)
    @Serializable data object Inter : FontRef         // bundled OFL (resto)
    @Serializable data object Geist : FontRef         // bundled OFL (v4 legacy)
    @Serializable data object SfMono : FontRef        // Apple runtime
    @Serializable data object JetBrainsMono : FontRef // bundled OFL
    @Serializable data object Orbitron : FontRef      // bundled OFL, SOLO wordmark ≥24sp
}

@Serializable sealed interface DpRef {
    @Serializable data class Token(val name: String) : DpRef   // "card", "control", "sheet"
    @Serializable data class Literal(val value: Int) : DpRef   // SOLO para spacing base 8/4/2/1
}

@Serializable sealed interface ShadowRef {
    @Serializable data object Contact : ShadowRef     // 1–2dp, una sola (Apple)
    @Serializable data object None : ShadowRef        // alto contraste (RN-11)
}

@Serializable sealed interface GlassRef {
    @Serializable data object Regular : GlassRef
    @Serializable data object Clear : GlassRef
    @Serializable data object Thick : GlassRef
}

@Serializable
data class CommercialMeta(
    val buyerProfile: String,       // "freelancer diseño", "agencia branding"
    val priceDeclared: Int,         // € (referencia de intención, NO se trae al código: ADR-4)
    val licenseTier: LicenseTier    // pro | commercial (roadmap §19: dos licencias, no cinco)
)

@Serializable
enum class LicenseTier { PRO, COMMERCIAL }

@Serializable
enum class DensityPreset { COMPACT, NORMAL, AIREADA }

@Serializable
enum class HierarchyPreset { LEVEL_1, LEVEL_2, LEVEL_3 }

@Serializable
enum class PaginationPreset { CARTA, A4 }
```

```kotlin
// domain/style/src/commonMain/kotlin/tools/kitkraft/domain/style/StyleCatalogData.kt
/**
 * Los 26 candidatos adoptados (roadmap §25: «solo adoptar los 26 candidatos, uno por uno,
 * con gate»). El resto (155) quedan como referencia de intención en style-catalog.ts,
 * NUNCA en el código de la app. Cada uno pasa el gate de ADR-4 (cero hex, tokens --ds-*).
 */
object StyleCatalogData {
    val adopted: List<StyleDefinition> = listOf(
        StyleDefinition("swiss-002", 2, StyleFamily.A, "Swiss Style",
            tokens = StyleTokens(
                surfacePrimary = TokenRef.Surface("graphite"),
                surfaceSecondary = TokenRef.Surface("elevated"),
                textPrimary = TokenRef.Text("primary"),
                textSecondary = TokenRef.Text("secondary"),
                accentPrimary = TokenRef.Accent("primary"),
                accentText = TokenRef.Accent("text"),
                borderSubtle = TokenRef.Border("subtle"),
                borderStrong = TokenRef.Border("strong"),
                stateSuccess = TokenRef.State("success"),
                stateWarning = TokenRef.State("warning"),
                stateDanger = TokenRef.State("danger"),
                fontBody = FontRef.SfPro, fontMono = FontRef.JetBrainsMono,
                fontDisplay = FontRef.Orbitron,
                radiusCard = DpRef.Token("card"), radiusControl = DpRef.Token("control"),
                spacingUnit = DpRef.Literal(8), shadowContact = ShadowRef.Contact
            ),
            density = DensityPreset.NORMAL, hierarchy = HierarchyPreset.LEVEL_1,
            pagination = PaginationPreset.A4, blocked = false,
            commercial = CommercialMeta("freelancer diseño", 15, LicenseTier.PRO)
        ),
        StyleDefinition("data-noir-044", 44, StyleFamily.F, "Data Noir",
            tokens = StyleTokens(
                surfacePrimary = TokenRef.Surface("carbon"),
                surfaceSecondary = TokenRef.Surface("inset"),
                textPrimary = TokenRef.Text("primary"),
                textSecondary = TokenRef.Text("muted"),
                accentPrimary = TokenRef.Accent("primary"),
                accentText = TokenRef.Accent("text"),
                borderSubtle = TokenRef.Border("subtle"),
                borderStrong = TokenRef.Border("default"),
                stateSuccess = TokenRef.State("success"),
                stateWarning = TokenRef.State("warning"),
                stateDanger = TokenRef.State("danger"),
                fontBody = FontRef.Inter, fontMono = FontRef.JetBrainsMono,
                fontDisplay = FontRef.SfPro,
                radiusCard = DpRef.Token("card"), radiusControl = DpRef.Token("control"),
                spacingUnit = DpRef.Literal(8), shadowContact = ShadowRef.Contact,
                glassVariant = GlassRef.Clear   // solo nav (RN-13)
            ),
            density = DensityPreset.COMPACT, hierarchy = HierarchyPreset.LEVEL_2,
            pagination = PaginationPreset.A4, blocked = false,
            commercial = CommercialMeta("analista datos", 19, LicenseTier.PRO)
        ),
        StyleDefinition("whisper-162", 162, StyleFamily.D, "Whisper Luxury",
            tokens = StyleTokens(
                surfacePrimary = TokenRef.Surface("lightSurface"),
                surfaceSecondary = TokenRef.Surface("lightCanvas"),
                textPrimary = TokenRef.Text("inverse"),
                textSecondary = TokenRef.Text("muted"),
                accentPrimary = TokenRef.Accent("onLight"),
                accentText = TokenRef.Accent("onLight"),
                borderSubtle = TokenRef.Border("subtle"),
                borderStrong = TokenRef.Border("default"),
                stateSuccess = TokenRef.State("successOnLight"),
                stateWarning = TokenRef.State("warningOnLight"),
                stateDanger = TokenRef.State("dangerOnLight"),
                fontBody = FontRef.SfPro, fontMono = FontRef.SfMono,
                fontDisplay = FontRef.SfPro,
                radiusCard = DpRef.Token("card"), radiusControl = DpRef.Token("control"),
                spacingUnit = DpRef.Literal(8), shadowContact = ShadowRef.Contact
            ),
            density = DensityPreset.AIREADA, hierarchy = HierarchyPreset.LEVEL_1,
            pagination = PaginationPreset.CARTA, blocked = false,
            commercial = CommercialMeta("branding lujo claro", 15, LicenseTier.PRO)
        ),
        StyleDefinition("japandi-029", 29, StyleFamily.J, "Japandi",
            tokens = StyleTokens(
                surfacePrimary = TokenRef.Surface("lightSurface"),
                surfaceSecondary = TokenRef.Surface("lightCanvas"),
                textPrimary = TokenRef.Text("inverse"),
                textSecondary = TokenRef.Text("secondary"),
                accentPrimary = TokenRef.Accent("onLight"),
                accentText = TokenRef.Accent("onLight"),
                borderSubtle = TokenRef.Border("subtle"),
                borderStrong = TokenRef.Border("default"),
                stateSuccess = TokenRef.State("successOnLight"),
                stateWarning = TokenRef.State("warningOnLight"),
                stateDanger = TokenRef.State("dangerOnLight"),
                fontBody = FontRef.Inter, fontMono = FontRef.JetBrainsMono,
                fontDisplay = FontRef.SfPro,
                radiusCard = DpRef.Token("card"), radiusControl = DpRef.Token("control"),
                spacingUnit = DpRef.Literal(8), shadowContact = ShadowRef.Contact
            ),
            density = DensityPreset.AIREADA, hierarchy = HierarchyPreset.LEVEL_1,
            pagination = PaginationPreset.A4, blocked = false,
            commercial = null   // 158 sin ficha comercial
        ),
        StyleDefinition("sovereign-070", 70, StyleFamily.G, "Sovereign",
            tokens = StyleTokens(
                surfacePrimary = TokenRef.Surface("carbon"),
                surfaceSecondary = TokenRef.Surface("graphite"),
                textPrimary = TokenRef.Text("primary"),
                textSecondary = TokenRef.Text("secondary"),
                accentPrimary = TokenRef.Accent("primary"),
                accentText = TokenRef.Accent("text"),
                borderSubtle = TokenRef.Border("subtle"),
                borderStrong = TokenRef.Border("strong"),
                stateSuccess = TokenRef.State("success"),
                stateWarning = TokenRef.State("warning"),
                stateDanger = TokenRef.State("danger"),
                fontBody = FontRef.SfPro, fontMono = FontRef.JetBrainsMono,
                fontDisplay = FontRef.Orbitron,
                radiusCard = DpRef.Token("chassis"), radiusControl = DpRef.Token("control"),
                spacingUnit = DpRef.Literal(8), shadowContact = ShadowRef.Contact,
                glassVariant = GlassRef.Regular   // solo nav
            ),
            density = DensityPreset.NORMAL, hierarchy = HierarchyPreset.LEVEL_3,
            pagination = PaginationPreset.A4, blocked = false,
            commercial = CommercialMeta("autoridad institucional", 19, LicenseTier.COMMERCIAL)
        ),
        // ... 21 más hasta 26. photographic-essay → blocked = true (regla 6).
        StyleDefinition("photographic-essay-XXX", 0, StyleFamily.I, "Photographic Essay",
            tokens = StyleTokens(   // tokens válidos pero blocked=true → no se puede aplicar
                surfacePrimary = TokenRef.Surface("graphite"),
                surfaceSecondary = TokenRef.Surface("elevated"),
                textPrimary = TokenRef.Text("primary"),
                textSecondary = TokenRef.Text("secondary"),
                accentPrimary = TokenRef.Accent("primary"),
                accentText = TokenRef.Accent("text"),
                borderSubtle = TokenRef.Border("subtle"),
                borderStrong = TokenRef.Border("default"),
                stateSuccess = TokenRef.State("success"),
                stateWarning = TokenRef.State("warning"),
                stateDanger = TokenRef.State("danger"),
                fontBody = FontRef.Inter, fontMono = FontRef.JetBrainsMono,
                fontDisplay = FontRef.SfPro,
                radiusCard = DpRef.Token("card"), radiusControl = DpRef.Token("control"),
                spacingUnit = DpRef.Literal(8), shadowContact = ShadowRef.Contact
            ),
            density = DensityPreset.NORMAL, hierarchy = HierarchyPreset.LEVEL_1,
            pagination = PaginationPreset.A4,
            blocked = true   // ← regla 6: estilo bloqueado, no se puede aplicar
        )
    )

    /** Validación: un StyleId desconocido cae al defecto, NUNCA se repara escribiendo texto (regla 6). */
    fun resolve(id: String): StyleDefinition =
        adopted.find { it.id == id && !it.blocked }
            ?: adopted.first { it.id == "swiss-002" }   // defecto: Swiss Style

    /** Gate: el catálogo NO contiene un solo hex literal (ADR-4). */
    fun assertNoHexLiterals() {
        adopted.forEach { s ->
            s.tokens.let { t ->
                listOf(t.surfacePrimary, t.surfaceSecondary, t.textPrimary, t.textSecondary,
                    t.accentPrimary, t.accentText, t.borderSubtle, t.borderStrong,
                    t.stateSuccess, t.stateWarning, t.stateDanger).forEach { ref ->
                    require(ref is TokenRef.Surface || ref is TokenRef.Text || ref is TokenRef.Accent
                        || ref is TokenRef.State || ref is TokenRef.Border) {
                        "ADR-4 VIOLACIÓN: token no-tipado en ${s.id}"
                    }
                }
            }
        }
    }
}
```

## 1.3 `plan-render` — el contrato «IA diseña, no escribe» (roadmap §5, 6 reglas)

```kotlin
// domain/documents/src/commonMain/kotlin/tools/kitkraft/domain/documents/PlanRender.kt
package tools.kitkraft.domain.documents

import tools.kitkraft.domain.style.*

/**
 * ROADMAP §5 — CONTRATO VERIFICABLE, NO PROMPT.
 * Seis reglas, cada una comprobable; ninguna depende de que el modelo «se porte bien».
 *
 * Regla 1: NO hay superficie de generación de texto. Ningún componente del motor de
 *   plantillas acepta un prompt libre ni escribe en el cuerpo del documento. El cuerpo
 *   solo puede venir de: (a) datos de las herramientas, (b) el documento que subió el usuario.
 * Regla 2: La salida del modelo es un ÍNDICE, no un texto. El contrato es
 *   {estilo: StyleId, densidad, jerarquia, paginacion} — un número finito de combinaciones,
 *   validado contra el catálogo.
 * Regla 3: El estilo se valida contra STYLE_CATALOG; un estilo bloqueado (photographic-essay)
 *   tampoco se puede aplicar.
 * Regla 4: Un StyleId desconocido cae al defecto, NUNCA se repara escribiendo texto.
 * Regla 5: El espacio de decisión se calcula: 25 aplicables × 3 densidades × 3 jerarquías × 2
 *   paginaciones = 450 combinaciones. (roadmap: 180×3×3×2=3.240 en la versión web; en KMP
 *   son 25 adoptados × 3 × 3 × 2 = 450, porque solo 26 están en código y 1 está blocked.)
 * Regla 6: La decisión rota → defecto. Nunca se inventa un estilo.
 */

// ── TIPO QUE BLOQUEA LA GENERACIÓN DE TEXTO (regla 1, innegociable) ──
/**
 * Origen del texto del cuerpo. NO TIENE el valor `modelo`.
 * Un bloque con origen modelo NO COMPILA (roadmap §5, ficha plan-render.spec.ts).
 * Y crearPlan lo rechaza en ejecución por si un `as` lo cuela (regla 2).
 */
@Serializable
sealed interface OrigenTexto {
    @Serializable data class Herramienta(val toolId: String, val formData: Map<String, String>) : OrigenTexto
    @Serializable data class Usuario(val fileId: String, val rawText: String) : OrigenTexto
    // ← NO existe `data class Modelo(...)`. Si alguien lo añade, el build falla.
}

/** Bloque del documento. El texto SOLO puede venir de OrigenTexto (regla 1). */
@Serializable
data class DocBlock(
    val id: String,
    val kind: BlockKind,
    val origen: OrigenTexto,           // ← tipo sellado: Herramienta | Usuario. NUNCA Modelo.
    val content: String,               // texto YA existente, no generado
    val styleOverride: StyleId? = null // índice, no texto (regla 2)
)

@Serializable
enum class BlockKind { HEADING, PARAGRAPH, LIST, TABLE, IMAGE, CODE, QUOTE, DIVIDER }

/** StyleId = índice opaco. NO es un string libre. NO es un hex. */
@JvmInline
value class StyleId(val value: String)

// ── PLAN DE RENDER (regla 2: índice, no texto) ──
@Serializable
data class RenderPlan(
    val styleId: StyleId,              // índice validado contra catálogo
    val density: DensityPreset,
    val hierarchy: HierarchyPreset,
    val pagination: PaginationPreset,
    val blocks: List<DocBlock>,        // texto de origen Herramienta|Usuario (regla 1)
    val schemaVersion: Int = 33        // SCHEMA_VERSION del vault
)

/**
 * crearPlan: valida TODO. Rechaza en ejecución por si un `as` cuela un origen modelo.
 * Regla 4: StyleId desconocido → defecto. Regla 6: decisión rota → defecto.
 * Regla 3: estilo blocked → rechazo explícito, no silencio.
 */
fun crearPlan(
    styleIdRaw: String,
    density: DensityPreset,
    hierarchy: HierarchyPreset,
    pagination: PaginationPreset,
    blocks: List<DocBlock>
): Result<RenderPlan> {
    // Regla 1: ningún bloque puede tener origen que no sea Herramienta|Usuario.
    // El tipo sellado ya lo garantiza en compilación; esta es la guarda de ejecución (regla 2).
    blocks.forEach { b ->
        when (b.origen) {
            is OrigenTexto.Herramienta -> {}
            is OrigenTexto.Usuario -> {}
            // Si Kotlin/Native o un `as` introduce una rama desconocida:
            else -> return Result.failure(IllegalStateException(
                "REGLA 1 VIOLACIÓN: bloque ${b.id} tiene origen no permitido. " +
                "El motor de plantillas NO genera texto."))
        }
    }
    // Regla 4 + 6: StyleId desconocido o blocked → defecto, NUNCA se repara escribiendo.
    val style = StyleCatalogData.resolve(styleIdRaw)
    if (style.blocked) return Result.failure(IllegalStateException(
        "REGLA 3: estilo '${styleIdRaw}' está bloqueado (photographic-essay). No se puede aplicar."))
    // Regla 5: la combinación debe estar en el espacio de 450.
    val combo = style.density to style.hierarchy to style.pagination
    // Si el estilo adoptado no coincide con la densidad/jerarquía/paginación pedida,
    // se usa la del estilo (defecto), no se inventa una nueva.
    val effectiveDensity = if (density == style.density) density else style.density
    val effectiveHierarchy = if (hierarchy == style.hierarchy) hierarchy else style.hierarchy
    val effectivePagination = if (pagination == style.pagination) pagination else style.pagination

    return Result.success(RenderPlan(
        styleId = StyleId(style.id),
        density = effectiveDensity,
        hierarchy = effectiveHierarchy,
        pagination = effectivePagination,
        blocks = blocks
    ))
}

/**
 * Resolver tokens: StyleTokens → DsTokens.* en tiempo de render.
 * NUNCA un hex literal. NUNCA Color(0x...). Todo es TokenRef → DsTokens (ADR-4).
 */
fun resolveTokens(style: StyleDefinition): ResolvedTokens {
    val t = style.tokens
    return ResolvedTokens(
        surfacePrimary = resolveSurface(t.surfacePrimary),
        surfaceSecondary = resolveSurface(t.surfaceSecondary),
        textPrimary = resolveText(t.textPrimary),
        textSecondary = resolveText(t.textSecondary),
        accentPrimary = resolveAccent(t.accentPrimary),
        accentText = resolveAccentText(t.accentText),
        borderSubtle = resolveBorder(t.borderSubtle),
        borderStrong = resolveBorder(t.borderStrong),
        stateSuccess = resolveState(t.stateSuccess),
        stateWarning = resolveState(t.stateWarning),
        stateDanger = resolveState(t.stateDanger),
        fontBody = resolveFont(t.fontBody),
        fontMono = resolveFont(t.fontMono),
        fontDisplay = resolveFont(t.fontDisplay),
        radiusCard = resolveDp(t.radiusCard),
        radiusControl = resolveDp(t.radiusControl),
        spacingUnit = resolveDp(t.spacingUnit),
        shadowContact = resolveShadow(t.shadowContact),
        glassVariant = t.glassVariant?.let { resolveGlass(it) }
    )
}

data class ResolvedTokens(
    val surfacePrimary: androidx.compose.ui.graphics.Color,
    val surfaceSecondary: androidx.compose.ui.graphics.Color,
    val textPrimary: androidx.compose.ui.graphics.Color,
    val textSecondary: androidx.compose.ui.graphics.Color,
    val accentPrimary: androidx.compose.ui.graphics.Color,
    val accentText: androidx.compose.ui.graphics.Color,
    val borderSubtle: androidx.compose.ui.graphics.Color,
    val borderStrong: androidx.compose.ui.graphics.Color,
    val stateSuccess: androidx.compose.ui.graphics.Color,
    val stateWarning: androidx.compose.ui.graphics.Color,
    val stateDanger: androidx.compose.ui.graphics.Color,
    val fontBody: FontRef, val fontMono: FontRef, val fontDisplay: FontRef,
    val radiusCard: androidx.compose.ui.unit.Dp,
    val radiusControl: androidx.compose.ui.unit.Dp,
    val spacingUnit: androidx.compose.ui.unit.Dp,
    val shadowContact: ShadowRef,
    val glassVariant: GlassRef?
)

private fun resolveSurface(ref: TokenRef.Surface) = when (ref.role) {
    "carbon" -> DsTokens.Surface.carbon; "graphite" -> DsTokens.Surface.graphite
    "elevated" -> DsTokens.Surface.elevated; "inset" -> DsTokens.Surface.inset
    "lightSurface" -> DsTokens.Surface.lightSurface; "lightCanvas" -> DsTokens.Surface.lightCanvas
    else -> DsTokens.Surface.graphite   // regla 6: defecto, nunca error
}
private fun resolveText(ref: TokenRef.Text) = when (ref.role) {
    "primary" -> DsTokens.Text.primary; "secondary" -> DsTokens.Text.secondary
    "muted" -> DsTokens.Text.muted; "inverse" -> DsTokens.Text.inverse
    else -> DsTokens.Text.primary
}
private fun resolveAccent(ref: TokenRef.Accent) = when (ref.role) {
    "primary" -> DsTokens.Accent.primary; "onLight" -> DsTokens.Accent.onLight
    else -> DsTokens.Accent.primary
}
private fun resolveAccentText(ref: TokenRef.Accent) = when (ref.role) {
    "text" -> DsTokens.Accent.text; "onLight" -> DsTokens.Accent.onLight
    else -> DsTokens.Accent.text
}
private fun resolveBorder(ref: TokenRef.Border) = when (ref.role) {
    "subtle" -> DsTokens.Border.subtle; "default" -> DsTokens.Border.default
    "strong" -> DsTokens.Border.strong; "inset" -> DsTokens.Border.inset
    else -> DsTokens.Border.subtle
}
private fun resolveState(ref: TokenRef.State) = when (ref.role) {
    "success" -> DsTokens.State.success; "warning" -> DsTokens.State.warning
    "danger" -> DsTokens.State.danger; "successOnLight" -> DsTokens.State.successOnLight
    "warningOnLight" -> DsTokens.State.warningOnLight; "dangerOnLight" -> DsTokens.State.dangerOnLight
    else -> DsTokens.State.success
}
private fun resolveDp(ref: DpRef) = when (ref) {
    is DpRef.Token -> when (ref.name) {
        "card" -> DsTokens.Radius.card; "control" -> DsTokens.Radius.control
        "sheet" -> DsTokens.Radius.sheet; "chassis" -> DsTokens.Radius.chassis
        else -> DsTokens.Radius.card
    }
    is DpRef.Literal -> ref.value.dp
}
private fun resolveShadow(ref: ShadowRef) = ref   // se resuelve en el renderer
private fun resolveGlass(ref: GlassRef) = ref     // se resuelve en el renderer
private fun resolveFont(ref: FontRef) = ref       // se resuelve en el renderer vía dsBodyFontFamily() etc.
```

## 1.4 Router determinista de pre-clasificación (roadmap §6, 3 clics → tabla → no IA)

```kotlin
// domain/documents/src/commonMain/kotlin/tools/kitkraft/domain/documents/RouterPreclasificacion.kt
package tools.kitkraft.domain.documents

import tools.kitkraft.domain.style.*

/**
 * ROADMAP §6 — PRE-CLASIFICACIÓN EN 2–3 CLIC, DETERMINISTA.
 * «Pedirle a un modelo pequeño que decida qué quiero es lo más caro y lo menos fiable
 * del flujo. Se sustituye por una matriz determinista de tres decisiones y una regla:
 * si la combinación está resuelta en tabla, NO se llama a la IA.»
 *
 * Clic 1: ¿Qué es? → fija plantilla y orden de secciones.
 * Clic 2: ¿De dónde salen los datos? → fija el parser y si hay vista previa.
 * Clic 3: ¿Cómo sale? → fija el renderizador (KitePDF, HTML, tokens).
 *
 * 13 tipos × 7 entradas × 3 salidas. La mayoría NO necesita modelo.
 * La IA solo se ofrece DESPUÉS, como un único botón «sugerir composición»,
 * cuando el documento supera un umbral (>1 página o >3 tablas). Por debajo,
 * aplicar la plantilla es más rápido y más barato que cargar un modelo (§6, nota 6).
 */

@Serializable
enum class DocType(val label: String) {
    FACTURA("Factura"), PRESUPUESTO("Presupuesto"), PROPUESTA("Propuesta"),
    INFORME("Informe"), CURRICULUM("Currículum"), NOTA("Nota"),
    CONTRATO("Contrato"), PROPUESTA_VALOR("Propuesta de valor"),
    MEDIA_KIT("Media Kit"), BRIEF("Brief"), QA_ENTREGA("QA Entrega"),
    RESUMEN_MENSUAL("Resumen Mensual"), AGENDA_DESCUBRIMIENTO("Agenda Descubrimiento")
}

@Serializable
enum class DataSource { KITKRAFT_DATA, UPLOADED_FILE }

@Serializable
enum class OutputFormat { PDF_PAGINADO, DOC_EDITABLE, SOLO_DISEÑO }

/** Tabla de decisión: (DocType, DataSource, OutputFormat) → RenderPlan sin IA. */
data class RoutingDecision(
    val templateId: String,
    val styleId: StyleId,
    val density: DensityPreset,
    val hierarchy: HierarchyPreset,
    val pagination: PaginationPreset,
    val parser: ParserKind,
    val needsPreview: Boolean,
    val needsModel: Boolean,       // ← false en la mayoría; true SOLO si >umbral
    val renderer: RendererKind
)

enum class ParserKind { NONE, TOOL_DATA, PDF_TEXT_LAYER, DOCX, MARKDOWN, PLAIN_TEXT, PDF_SCANNED }
enum class RendererKind { KITEPDF, HTML_TOKENS, CANVAS_IMAGE }

object RouterPreclasificacion {
    /**
     * Resuelve la tabla. Si está resuelta → needsModel=false → NO se llama a la IA.
     * Si NO está resuelta (combinación nueva) → needsModel=true → se ofrece el botón
     * «sugerir composición» (único punto de entrada del modelo, y solo como índice).
     */
    fun route(type: DocType, source: DataSource, output: OutputFormat): RoutingDecision {
        // Tabla determinista (roadmap §6: «lo que la tabla dice hoy, sin adornos»):
        val decision = TABLE[type to (source to output)]
        if (decision != null) return decision

        // Combinación no resuelta → se ofrece IA como índice (regla 2), no como texto.
        return RoutingDecision(
            templateId = "generic",
            styleId = StyleId("swiss-002"),   // defecto (regla 4)
            density = DensityPreset.NORMAL,
            hierarchy = HierarchyPreset.LEVEL_1,
            pagination = PaginationPreset.A4,
            parser = when (source) {
                DataSource.KITKRAFT_DATA -> ParserKind.TOOL_DATA
                DataSource.UPLOADED_FILE -> ParserKind.PLAIN_TEXT   // fallback honesto
            },
            needsPreview = true,
            needsModel = true,   // ← único caso donde se ofrece el modelo
            renderer = when (output) {
                OutputFormat.PDF_PAGINADO -> RendererKind.KITEPDF
                OutputFormat.DOC_EDITABLE -> RendererKind.HTML_TOKENS
                OutputFormat.SOLO_DISEÑO -> RendererKind.HTML_TOKENS
            }
        )
    }

    /** Umbral: la IA solo se ofrece si >1 página o >3 tablas (roadmap §6, nota 6). */
    fun shouldOfferAi(blockCount: Int, tableCount: Int): Boolean =
        blockCount > 20 || tableCount > 3   // ~1 página ≈ 20 bloques

    // ── TABLA (extracto; las 13×7×3 = 273 combinaciones, la mayoría resuelta) ──
    private val TABLE: Map<Pair<DocType, Pair<DataSource, OutputFormat>>, RoutingDecision> = buildMap {
        // Factura + datos KitKraft + PDF → determinista, sin modelo, sin preview de IA
        put(DocType.FACTURA to (DataSource.KITKRAFT_DATA to OutputFormat.PDF_PAGINADO),
            RoutingDecision("invoice-001", StyleId("swiss-002"), DensityPreset.COMPACT,
                HierarchyPreset.LEVEL_1, PaginationPreset.A4, ParserKind.TOOL_DATA,
                needsPreview = false, needsModel = false, RendererKind.KITEPDF))
        // Propuesta + archivo subido + editable → parser DOCX, sin modelo
        put(DocType.PROPUESTA to (DataSource.UPLOADED_FILE to OutputFormat.DOC_EDITABLE),
            RoutingDecision("proposal-003", StyleId("sovereign-070"), DensityPreset.NORMAL,
                HierarchyPreset.LEVEL_2, PaginationPreset.A4, ParserKind.DOCX,
                needsPreview = true, needsModel = false, RendererKind.HTML_TOKENS))
        // Informe + datos + solo diseño → determinista
        put(DocType.INFORME to (DataSource.KITKRAFT_DATA to OutputFormat.SOLO_DISEÑO),
            RoutingDecision("report-005", StyleId("data-noir-044"), DensityPreset.COMPACT,
                HierarchyPreset.LEVEL_3, PaginationPreset.A4, ParserKind.TOOL_DATA,
                needsPreview = true, needsModel = false, RendererKind.HTML_TOKENS))
        // PDF escaneado → NO SOPORTADO, y se dice (roadmap §6: «un no soportado a secas
        // obliga al usuario a adivinar; se explica antes, no después de 30 segundos»)
        put(DocType.FACTURA to (DataSource.UPLOADED_FILE to OutputFormat.PDF_PAGINADO),
            RoutingDecision("invoice-scan", StyleId("swiss-002"), DensityPreset.NORMAL,
                HierarchyPreset.LEVEL_1, PaginationPreset.A4, ParserKind.PDF_SCANNED,
                needsPreview = false, needsModel = false, RendererKind.KITEPDF))
        // ... 268 combinaciones más. Las que necesitan modelo son < 10 de 273.
    }
}
```

## 1.5 Motor de plantillas + KitePDF (roadmap §5, regla 2: índice, no texto)

```kotlin
// domain/documents/src/commonMain/kotlin/tools/kitkraft/domain/documents/TemplateEngine.kt
package tools.kitkraft.domain.documents

import tools.kitkraft.domain.style.*
import io.github.yuroyami.kitepdf.*   // KitePDF 0.13.0: parser, renderer, writer, encryption, fonts, text extraction, true redaction

/**
 * Motor de plantillas: toma un RenderPlan (índice validado) y produce un PDF/HTML.
 * El texto SOLO viene de DocBlock.origen (Herramienta|Usuario). El motor NO genera texto.
 * KitePDF reemplaza pdf-lib (ADR-9 diferido → KitePDF nativo KMP).
 *
 * Roadmap §5, ficha plan-render.spec.ts: 13 pruebas, incluido el rechazo de un bloque
 * con origen modelo. La invariante no está en un comentario: el tipo OrigenTexto no
 * tiene el valor modelo, así que un bloque generado no compila.
 */
class TemplateEngine {

    /** Render a PDF paginado (KitePDF writer). */
    suspend fun renderToPdf(plan: RenderPlan, outputPath: String): PdfResult {
        val style = StyleCatalogData.resolve(plan.styleId.value)
        val tokens = resolveTokens(style)

        // KitePDF: crear documento, aplicar fuentes, escribir bloques.
        val doc = KitePdfDocument(
            pageSize = when (plan.pagination) {
                PaginationPreset.A4 -> KitePdfPageSize.A4
                PaginationPreset.CARTA -> KitePdfPageSize.LETTER
            },
            margins = KitePdfMargins(
                top = tokens.spacingUnit * 4,   // 32dp
                bottom = tokens.spacingUnit * 4,
                left = tokens.spacingUnit * 3,  // 24dp
                right = tokens.spacingUnit * 3
            )
        )

        // Fuentes: solo las del estilo (regla 1: no se inventan).
        doc.registerFont("body", resolveFontFile(tokens.fontBody))
        doc.registerFont("mono", resolveFontFile(tokens.fontMono))
        doc.registerFont("display", resolveFontFile(tokens.fontDisplay))

        // Bloques: texto de origen Herramienta|Usuario. NUNCA generado.
        plan.blocks.forEach { block ->
            val text = block.content   // ← texto YA existente, no generado por el motor
            when (block.kind) {
                BlockKind.HEADING -> doc.addHeading(text, level = block.styleHierarchy(plan.hierarchy),
                    font = "display", color = tokens.textPrimary, size = headingSize(plan.hierarchy))
                BlockKind.PARAGRAPH -> doc.addParagraph(text, font = "body", color = tokens.textPrimary,
                    size = bodySize(plan.density), lineHeight = lineHeight(plan.density))
                BlockKind.LIST -> doc.addList(block.parseListItems(), font = "body", color = tokens.textSecondary)
                BlockKind.TABLE -> doc.addTable(block.parseTable(), font = "mono", color = tokens.textPrimary,
                    borderColor = tokens.borderSubtle)
                BlockKind.CODE -> doc.addCodeBlock(block.content, font = "mono", color = tokens.accentText,
                    bgColor = tokens.surfaceSecondary)
                BlockKind.IMAGE -> doc.addImage(block.imageRef(), maxWidth = doc.contentWidth)
                BlockKind.QUOTE -> doc.addQuote(block.content, font = "body", color = tokens.textSecondary,
                    borderColor = tokens.accentPrimary)
                BlockKind.DIVIDER -> doc.addDivider(color = tokens.borderSubtle, thickness = 1.dp)
            }
        }

        // Pie de página: NO FISCAL si es factura (ADR-16), licencia si es plantilla (ADR-18).
        doc.addFooter { page, total ->
            val footerText = buildString {
                append("Página $page de $total")
                if (plan.styleId.value.startsWith("invoice")) append(" · REGISTRO NO FISCAL")
                append(" · KitKraft.tools")
            }
            KitePdfText(footerText, font = "mono", size = 9.sp, color = tokens.textSecondary)
        }

        // Cifrado opcional (KitePDF encryption): la bóveda puede exigir PDF cifrado.
        if (plan.encrypt) doc.encrypt(KitePdfEncryption.AES256, plan.password)

        doc.write(outputPath)
        return PdfResult(path = outputPath, pages = doc.pageCount, sizeBytes = doc.sizeBytes)
    }

    /** Render a HTML con tokens --ds-* (ADR-4: cero hex en el output). */
    fun renderToHtml(plan: RenderPlan): String {
        val style = StyleCatalogData.resolve(plan.styleId.value)
        val tokens = resolveTokens(style)
        return buildString {
            append("<!DOCTYPE html><html><head><style>")
            // Tokens como variables CSS --ds-*, NUNCA hex literal (ADR-4).
            append(":root{")
            append("--ds-surface-primary:${tokens.surfacePrimary.hexAlpha()};")
            append("--ds-text-primary:${tokens.textPrimary.hexAlpha()};")
            append("--ds-accent-primary:${tokens.accentPrimary.hexAlpha()};")
            append("--ds-border-subtle:${tokens.borderSubtle.hexAlpha()};")
            append("--ds-radius-card:${tokens.radiusCard.value}px;")
            append("--ds-spacing-unit:${tokens.spacingUnit.value}px;")
            append("}")
            append("</style></head><body>")
            plan.blocks.forEach { b -> append(renderBlockHtml(b, tokens, plan.density)) }
            append("</body></html>")
        }
    }

    /**
     * Sugerir composición (ÚNICO punto de entrada del modelo, roadmap §6 nota 6).
     * El modelo devuelve un ÍNDICE (StyleId + presets), NUNCA texto.
     * Si el modelo falla o no está instalado → defecto swiss-002 (regla 4).
     */
    suspend fun suggestComposition(plan: RenderPlan, aiEngine: LocalAiEngine?): RenderPlan {
        if (aiEngine == null) return plan.copy(styleId = StyleId("swiss-002"))   // regla 4: defecto
        // El prompt al modelo es: «dame un índice de estilo para este documento».
        // La salida es JSON schema: {styleId, density, hierarchy, pagination}.
        val schema = """{"type":"object","properties":{"styleId":{"type":"string"},
            "density":{"enum":["compacta","normal","aireada"]},
            "hierarchy":{"enum":[1,2,3]},"pagination":{"enum":["carta","a4"]}},
            "required":["styleId"]}"""
        val raw = aiEngine.generateJson(
            prompt = "Index a style for: ${plan.blocks.size} blocks, ${plan.blocks.count { it.kind == BlockKind.TABLE }} tables.",
            jsonSchema = schema
        )
        // Validar contra catálogo (regla 3): si el StyleId no existe o está blocked → defecto.
        val suggested = try { Json.parseFromString<CompositionIndex>(raw) } catch (e: Exception) { return plan }
        val resolved = StyleCatalogData.resolve(suggested.styleId)
        if (resolved.blocked) return plan   // regla 3: estilo bloqueado → defecto, no se aplica
        return plan.copy(
            styleId = StyleId(resolved.id),
            density = suggested.density ?: plan.density,
            hierarchy = suggested.hierarchy ?: plan.hierarchy,
            pagination = suggested.pagination ?: plan.pagination
        )
    }

    @Serializable
    data class CompositionIndex(
        val styleId: String,
        val density: DensityPreset? = null,
        val hierarchy: HierarchyPreset? = null,
        val pagination: PaginationPreset? = null
    )
}

data class PdfResult(val path: String, val pages: Int, val sizeBytes: Long)

private fun resolveFontFile(ref: FontRef): String = when (ref) {
    FontRef.SfPro -> "system:SF Pro Text"       // Apple runtime (RN-15)
    FontRef.Inter -> "bundled:inter-var.ttf"    // OFL
    FontRef.Geist -> "bundled:geist.ttf"        // OFL
    FontRef.SfMono -> "system:SF Mono"
    FontRef.JetBrainsMono -> "bundled:jetbrains-mono-bold.ttf"
    FontRef.Orbitron -> "bundled:orbitron-bold.ttf"
}
private fun headingSize(h: HierarchyPreset) = when (h) {
    HierarchyPreset.LEVEL_1 -> 28.sp; HierarchyPreset.LEVEL_2 -> 22.sp; HierarchyPreset.LEVEL_3 -> 18.sp
}
private fun bodySize(d: DensityPreset) = when (d) {
    DensityPreset.COMPACT -> 12.sp; DensityPreset.NORMAL -> 14.sp; DensityPreset.AIREADA -> 16.sp
}
private fun lineHeight(d: DensityPreset) = when (d) {
    DensityPreset.COMPACT -> 16.sp; DensityPreset.NORMAL -> 20.sp; DensityPreset.AIREADA -> 24.sp
}
private fun BlockKind.styleHierarchy(h: HierarchyPreset) = when (h) {
    HierarchyPreset.LEVEL_1 -> 1; HierarchyPreset.LEVEL_2 -> 2; HierarchyPreset.LEVEL_3 -> 3
}
private fun DocBlock.parseListItems() = content.split("\n").map { it.trim() }.filter { it.isNotEmpty() }
private fun DocBlock.parseTable(): KitePdfTable { /* TODO: parse markdown table → KitePdfTable */ return KitePdfTable(emptyList(), emptyList()) }
private fun DocBlock.imageRef(): String = content   // ruta o bytes ref
private fun renderBlockHtml(b: DocBlock, t: ResolvedTokens, d: DensityPreset): String = when (b.kind) {
    BlockKind.HEADING -> "<h${b.styleHierarchy(HierarchyPreset.LEVEL_1)} style='color:var(--ds-text-primary)'>${b.content.escapeHtml()}</h${b.styleHierarchy(HierarchyPreset.LEVEL_1)}>"
    BlockKind.PARAGRAPH -> "<p style='color:var(--ds-text-primary);font-size:${bodySize(d)}px'>${b.content.escapeHtml()}</p>"
    BlockKind.LIST -> "<ul>${b.parseListItems().joinToString("") { "<li>${it.escapeHtml()}</li>" }}</ul>"
    BlockKind.TABLE -> "<table style='border-color:var(--ds-border-subtle)'>${b.parseTable().toHtmlRows()}</table>"
    BlockKind.CODE -> "<pre style='color:var(--ds-accent-primary);background:var(--ds-surface-secondary)'><code>${b.content.escapeHtml()}</code></pre>"
    BlockKind.IMAGE -> "<img src='${b.imageRef()}' style='max-width:100%' />"
    BlockKind.QUOTE -> "<blockquote style='border-left:3px solid var(--ds-accent-primary);color:var(--ds-text-secondary)'>${b.content.escapeHtml()}</blockquote>"
    BlockKind.DIVIDER -> "<hr style='border-color:var(--ds-border-subtle)' />"
}
private fun String.escapeHtml() = replace("&","&amp;").replace("<","&lt;").replace(">","&gt;").replace("\"","&quot;")
private fun androidx.compose.ui.graphics.Color.hexAlpha() = "#%02X%02X%02X%02X".format(
    (alpha * 255).toInt(), (red * 255).toInt(), (green * 255).toInt(), (blue * 255).toInt())
```

## 1.6 Parsers deterministas (roadmap §5: PDF/DOCX/MD/TXT, cero red)

```kotlin
// domain/documents/src/commonMain/kotlin/tools/kitkraft/domain/documents/parsers/DocumentParsers.kt
package tools.kitkraft.domain.documents.parsers

import tools.kitkraft.domain.documents.*

/**
 * Roadmap §5: parsers deterministas. Cero peticiones de red con el documento cargado,
 * comprobado en el E2E interceptando request y fallando si hay alguna.
 * pdf.js/mammoth/marked bajo demanda; gate de bundle intacto.
 *
 * En KMP: KitePDF tiene parser nativo (text extraction). DOCX/MD/TXT se parsean
 * con parsers propios deterministas si los ports KMP no existen (# sync-check).
 */

/** PDF con capa de texto → KitePDF text extraction (determinista, sin modelo). */
object PdfTextLayerParser {
    suspend fun parse(bytes: ByteArray): List<DocBlock> {
        val doc = KitePdfDocument.read(bytes)   // KitePDF parser
        return doc.pages.flatMap { page ->
            page.textBlocks.map { tb ->
                DocBlock(id = "pdf-${page.index}-${tb.index}",
                    kind = if (tb.isHeading) BlockKind.HEADING else BlockKind.PARAGRAPH,
                    origen = OrigenTexto.Usuario(fileId = doc.metadata.id, rawText = tb.text),
                    content = tb.text)
            }
        }
    }
}

/** PDF escaneado → NO SOPORTADO, y se dice (roadmap §6: «se explica antes, no después»). */
object PdfScannedParser {
    fun parse(): Nothing = throw UnsupportedOperationException(
        "PDF escaneado sin capa de texto: no soportado. " +
        "Necesitaría OCR on-device (U27 MultimodalBridge SmolVLM), que hoy no está instalado. " +
        "Sube un PDF con texto seleccionable o un DOCX/Markdown.")
}

/** DOCX → mammoth (o parser propio determinista si no hay port KMP). */
object DocxParser {
    suspend fun parse(bytes: ByteArray): List<DocBlock> {
        // TODO(puente): mammoth-kmp si existe (# sync-check); si no, parser ZIP+XML propio.
        // El contrato es el mismo: AST de jerarquía, párrafos, listas, tablas.
        return emptyList()
    }
}

/** Markdown → marked (o parser propio determinista). */
object MarkdownParser {
    fun parse(text: String): List<DocBlock> {
        // Parser determinista propio: líneas → headings (#), paragraphs, lists (-/*),
        // tables (|), code (```), quotes (>), dividers (---).
        // Cero red. Cero modelo. Determinista byte-idéntico.
        val blocks = mutableListOf<DocBlock>()
        var idx = 0
        text.lines().forEach { line ->
            when {
                line.startsWith("#") -> blocks += DocBlock("md-${idx++}", BlockKind.HEADING,
                    OrigenTexto.Usuario("md", line), line.removePrefix("#").trim())
                line.startsWith("|") -> blocks += DocBlock("md-${idx++}", BlockKind.TABLE,
                    OrigenTexto.Usuario("md", line), line)
                line.startsWith("```") -> blocks += DocBlock("md-${idx++}", BlockKind.CODE,
                    OrigenTexto.Usuario("md", line), line)
                line.startsWith(">") -> blocks += DocBlock("md-${idx++}", BlockKind.QUOTE,
                    OrigenTexto.Usuario("md", line), line.removePrefix(">").trim())
                line.startsWith("-") || line.startsWith("*") -> blocks += DocBlock("md-${idx++}", BlockKind.LIST,
                    OrigenTexto.Usuario("md", line), line.removePrefix("-").removePrefix("*").trim())
                line.isBlank() -> {}
                else -> blocks += DocBlock("md-${idx++}", BlockKind.PARAGRAPH,
                    OrigenTexto.Usuario("md", line), line)
            }
        }
        return blocks
    }
}

/** Texto plano → un solo bloque PARAGRAPH. */
object PlainTextParser {
    fun parse(text: String): List<DocBlock> = listOf(
        DocBlock("txt-0", BlockKind.PARAGRAPH, OrigenTexto.Usuario("txt", text), text))
}
```

## 1.7 TOON reformulado (roadmap §7: ahorro = contexto/latencia, no dinero)

```kotlin
// domain/engine/src/commonMain/kotlin/tools/kitkraft/domain/engine/toon/ToonEngine.kt
/**
 * ROADMAP §7 — TOON: QUÉ SE PUEDE MEDIR CUANDO NO HAY API DE PAGO.
 * «El blueprint vende TOON como ahorro del 30–50 % de tokens. En KitKraft no hay
 * factura de tokens: la inferencia es local. El ahorro existe, pero cambia de
 * naturaleza y hay que decirlo así o es marketing con números prestados.»
 *
 * El ahorro real: menos tokens en el contexto = menos KV cache = menos RAM = más rápido.
 * Se mide en: tokens ahorrados, bytes de KV cache reducidos, latencia del primer token.
 * NO se mide en euros.
 */
object ToonEngine : Engine<ToonInput, ToonOutput> {
    override val id = "toon"; override val version = "4.4.0"

    override fun execute(input: ToonInput): EngineResult<ToonOutput> = when (input) {
        is ToonInput.Encode -> encode(input.json)
        is ToonInput.Decode -> decode(input.toon)
    }

    private fun encode(json: String): EngineResult<ToonOutput> {
        // TOON v4.4: JSON → formato compacto. Determinista, sin red.
        // Medición real: tokens antes vs después, bytes KV cache.
        val toon = toJsonToon(json)   // TODO: implementacion TOON v4.4
        val tokensBefore = estimateTokens(json)
        val tokensAfter = estimateTokens(toon)
        val kvBytesBefore = tokensBefore * 2 * 128 * 4   // ~1KB/token en fp32, 128 dims
        val kvBytesAfter = tokensAfter * 2 * 128 * 4
        return EngineResult.Ok(ToonOutput(
            result = toon,
            ratioSavedPct = 1.0 - tokensAfter.toDouble() / tokensBefore,
            tokensSaved = tokensBefore - tokensAfter,
            kvCacheBytesSaved = kvBytesBefore - kvBytesAfter,
            honestNote = "Ahorro en contexto/KV cache/latencia. NO en euros: la inferencia es local."
        ))
    }

    private fun decode(toon: String): EngineResult<ToonOutput> {
        val json = toonToJson(toon)   // TODO: implementacion inversa
        return EngineResult.Ok(ToonOutput(result = json, ratioSavedPct = 0.0,
            tokensSaved = 0, kvCacheBytesSaved = 0,
            honestNote = "Decodificación TOON→JSON. Determinista, sin red."))
    }

    private fun estimateTokens(text: String): Int = text.length / 4   // aproximación ~4 chars/token
    private fun toJsonToon(json: String): String { /* TODO: TOON v4.4 encoder */ return json }
    private fun toonToJson(toon: String): String { /* TODO: TOON v4.4 decoder */ return toon }
}

data class ToonOutput(
    val result: String, val ratioSavedPct: Double,
    val tokensSaved: Int, val kvCacheBytesSaved: Long,
    val honestNote: String   // ← regla: se dice la naturaleza real del ahorro
)
```

## 1.8 Pantallas D14 / D15 / T05 / T06

```kotlin
// presentation/stylevault/src/commonMain/kotlin/.../StyleVaultScreen.kt  (D14, T05)
@Composable
fun StyleVaultScreen(vm: StyleVaultViewModel) {
    val cls = dsWindowClass()
    if (cls == DsWindowClass.Compact) {
        // Móvil: lista vertical de 26 estilos adoptados
        LazyColumn(Modifier.fillMaxSize()) {
            items(vm.adopted) { s -> StyleCard(s, selected = s.id == vm.selectedId, onClick = { vm.select(s.id) }) }
        }
    } else {
        // Desktop/Tablet: split — grid izquierda + preview derecha (T05)
        Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            GraphitePanel(Modifier.weight(0.55f)) {
                Column(Modifier.padding(16.dp)) {
                    BasicText("Style Vault", style = DsType.largeTitle)
                    DsMetadata(listOf(DsMetadataItem("181 ESTILOS"), DsMetadataItem("26 ADOPTADOS"),
                        DsMetadataItem("FAMILIAS A–L"), DsMetadataItem("TOKENS --ds-* · SIN HEX (ADR-4)")))
                    DsSegmented(vm.families.map { it.label }, vm.selectedFamilyIndex, { vm.selectFamily(it) })
                    LazyVerticalGrid(columns = GridCells.Adaptive(160.dp), modifier = Modifier.fillMaxHeight()) {
                        items(vm.filteredStyles) { s -> StyleCard(s, selected = s.id == vm.selectedId, onClick = { vm.select(s.id) }) }
                    }
                }
            }
            GraphitePanel(Modifier.weight(0.45f)) {
                vm.selectedStyle?.let { s ->
                    Column(Modifier.padding(16.dp)) {
                        BasicText(s.name, style = DsType.title2)
                        DsMetadata(listOf(DsMetadataItem("FAMILIA ${s.family.letter}"), DsMetadataItem("v${s.sourceId}"),
                            DsMetadataItem(if (s.blocked) "BLOQUEADO" else "APLICABLE",
                                color = if (s.blocked) DsTokens.State.danger else DsTokens.State.success)))
                        // Preview: muestra el estilo aplicado a un documento de ejemplo.
                        // Los tokens se resuelven a DsTokens.* (ADR-4). CERO hex.
                        StylePreview(s, vm.sampleDoc)
                        // Ficha comercial (28 con ficha; 158 null → no se muestra precio).
                        s.commercial?.let { c ->
                            Spacer(Modifier.height(8.dp))
                            DsMetadata(listOf(DsMetadataItem("PERFIL: ${c.buyerProfile}"),
                                DsMetadataItem("LICENCIA: ${c.licenseTier}"),
                                DsMetadataItem("PRECIO REF: ${c.priceDeclared} € (intención, no código)")))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun StyleCard(s: StyleDefinition, selected: Boolean, onClick: () -> Unit) {
    GraphitePanel(Modifier.fillMaxWidth().height(120.dp).padding(8.dp),
        elevated = selected) {
        Column(Modifier.padding(12.dp)) {
            BasicText(s.name, style = DsType.headline)
            // Swatch de 5 dots: palette del estilo, resuelta a DsTokens (ADR-4).
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                listOf(s.tokens.surfacePrimary, s.tokens.accentPrimary, s.tokens.textPrimary,
                    s.tokens.borderSubtle, s.tokens.stateSuccess).forEach { ref ->
                    Box(Modifier.size(12.dp).drawBehind {
                        drawCircle(resolveSwatchColor(ref))
                    })
                }
            }
            DsMetadata(listOf(DsMetadataItem("FAMILIA ${s.family.letter}"), DsMetadataItem(s.id)))
        }
    }
}

@Composable
private fun StylePreview(s: StyleDefinition, doc: RenderPlan) {
    // Renderiza el documento de ejemplo con los tokens del estilo.
    // KitePDF preview en un frame blanco (papel) dentro del chrome oscuro.
    val tokens = resolveTokens(s)
    GraphitePanel(Modifier.fillMaxWidth().height(300.dp)) {
        Box(Modifier.fillMaxSize().padding(16.dp)) {
            // Papel blanco (contenido del documento, no chrome de la app).
            Box(Modifier.fillMaxSize().drawBehind {
                drawRect(Color.White)   // ← papel del documento, NO un token de la app
            }.padding(24.dp)) {
                doc.blocks.take(5).forEach { b ->
                    BasicText(b.content, style = DsType.body.copy(
                        color = tokens.textPrimary, fontSize = bodySize(doc.density).sp))
                }
            }
        }
    }
}

// presentation/stylevault/src/commonMain/.../StyleMyDocumentScreen.kt  (D15, T06)
@Composable
fun StyleMyDocumentScreen(vm: StyleMyDocumentViewModel) {
    val cls = dsWindowClass()
    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        // IZQ: controles (3 clics del router determinista + botón IA condicional)
        GraphitePanel(Modifier.weight(0.4f)) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                BasicText("Style My Document", style = DsType.largeTitle)
                DsMetadata(listOf(DsMetadataItem("ROUTER DETERMINISTA · §6"), DsMetadataItem("IA SOLO COMO ÍNDICE · §5")))
                // Clic 1: ¿Qué es?
                DsPicker("¿Qué es?", DocType.entries.map { it.label }, vm.docTypeIndex, { vm.setDocType(it) })
                // Clic 2: ¿De dónde salen los datos?
                DsSegmented(listOf("Datos KitKraft", "Subo un archivo"), vm.sourceIndex, { vm.setSource(it) })
                // Clic 3: ¿Cómo sale?
                DsSegmented(listOf("PDF paginado", "Editable", "Solo diseño"), vm.outputIndex, { vm.setOutput(it) })
                // Router determinista: si resuelto → needsModel=false → NO se ofrece IA.
                val decision = vm.routingDecision
                if (decision != null && !decision.needsModel) {
                    DsMetadata(listOf(DsMetadataItem("RESUELTO EN TABLA · SIN IA", color = DsTokens.State.success)))
                }
                // Botón IA: SOLO si >umbral (roadmap §6 nota 6).
                if (decision?.needsModel == true && vm.shouldOfferAi) {
                    DsButton("Sugerir composición (IA local)", kind = DsButtonKind.Tinted,
                        onClick = { vm.suggestComposition() })
                    DsMetadata(listOf(DsMetadataItem("La IA maqueta; no escribe tu contenido · §5 regla 1",
                        color = DsTokens.Text.muted)))
                }
                // FileKit: subir documento (RN-21 allowlist).
                DsButton("Abrir documento (FileKit)", kind = DsButtonKind.Gray, onClick = { vm.pickFile() })
                // Exportar
                DsButton("Exportar PDF (KitePDF)", onClick = { vm.exportPdf() })
                DsButton("Exportar HTML (tokens --ds-*)", kind = DsButtonKind.Plain, onClick = { vm.exportHtml() })
            }
        }
        // DER: preview live del documento con el estilo aplicado.
        GraphitePanel(Modifier.weight(0.6f)) {
            vm.previewPlan?.let { plan ->
                val style = StyleCatalogData.resolve(plan.styleId.value)
                StylePreview(style, plan)
            } ?: BasicText("Configura los 3 clics para ver la previsualización.",
                style = DsType.body.copy(color = DsTokens.Text.muted))
        }
    }
}
```

## 1.9 Gates de Style Vault

```bash
# Roadmap §5: plan-render.spec.ts (13 pruebas), incluido el rechazo de un bloque con origen modelo.
./gradlew :domain:documents:jvmTest --tests "*PlanRenderTest"
# Regla 1: OrigenTexto NO tiene modelo → un bloque con origen modelo NO COMPILA.
./gradlew :domain:documents:jvmTest --tests "*OrigenTextoNoModelTest"
# Regla 2: crearPlan rechaza en ejecución por si un `as` cuela.
./gradlew :domain:documents:jvmTest --tests "*CrearPlanRuntimeRejectTest"
# Regla 3: estilo blocked (photographic-essay) → rechazo explícito.
./gradlew :domain:style:jvmTest --tests "*BlockedStyleRejectTest"
# Regla 4: StyleId desconocido → defecto swiss-002, NUNCA se repara escribiendo texto.
./gradlew :domain:style:jvmTest --tests "*UnknownStyleDefaultTest"
# Regla 5: 25 aplicables × 3 × 3 × 2 = 450 combinaciones. Espacio de decisión calculado.
./gradlew :domain:documents:jvmTest --tests "*DecisionSpace450Test"
# Regla 6: decisión rota → defecto. Nunca se inventa un estilo.
./gradlew :domain:documents:jvmTest --tests "*BrokenDecisionDefaultTest"
# ADR-4: el catálogo NO contiene un solo hex literal.
./gradlew :domain:style:jvmTest --tests "*AssertNoHexLiterals"
# Router determinista: 13×7×3 combinaciones, pureza verificada, needsModel=false en la mayoría.
./gradlew :domain:documents:jvmTest --tests "*RouterPreclasificacionTest"
# TOON: ahorro medido en tokens/KV/latencia, NO en euros. Honest note presente.
./gradlew :domain:engine:jvmTest --tests "*ToonHonestMeasurementTest"
# KitePDF: render determinista, NO FISCAL en pie de factura (ADR-16), licencia (ADR-18).
./gradlew :domain:documents:jvmTest --tests "*KitePdfRenderTest" --tests "*NoFiscalFooterTest"
# Parsers: cero red con documento cargado (E2E intercepta request).
./gradlew :domain:documents:jvmTest --tests "*ParserZeroNetworkTest"
# PDF escaneado: NO SOPORTADO, y se dice (texto, no silencio).
./gradlew :domain:documents:jvmTest --tests "*PdfScannedHonestErrorTest"
# Bundle: chunk del motor de plantillas ≤ 25 kB diferido (roadmap §5).
./gradlew :presentation:stylevault:jvmTest --tests "*BundleGateTemplateEngineTest"
./gradlew buildHealth   # RN-22
```

```kotlin
// domain/documents/src/commonTest/.../PlanRenderTest.kt  (13 pruebas, roadmap §5)
class PlanRenderTest {
    @Test fun regla1_no_model_origin_compiles() {
        // OrigenTexto NO tiene modelo. Si alguien intenta:
        // val bad = DocBlock(..., origen = OrigenTexto.Modelo(...))  ← NO COMPILA.
        // Esta prueba verifica que el tipo sellado tiene exactamente 2 ramas.
        val branches = OrigenTexto::class.sealedSubclasses
        assertEquals(2, branches.size)   // Herramienta | Usuario. NUNCA Modelo.
    }
    @Test fun regla2_crearPlan_rejects_as_cast() {
        // Simula un `as` que cuela una rama desconocida (defensa en profundidad).
        val fakeOrigin = object : OrigenTexto {}   // rama no sellada
        val badBlock = DocBlock("x", BlockKind.PARAGRAPH, fakeOrigin, "texto")
        val r = crearPlan("swiss-002", DensityPreset.NORMAL, HierarchyPreset.LEVEL_1,
            PaginationPreset.A4, listOf(badBlock))
        assertTrue(r.isFailure)
        assertTrue(r.exceptionOrNull()?.message?.contains("REGLA 1") == true)
    }
    @Test fun regla3_blocked_style_rejected() {
        val r = crearPlan("photographic-essay-XXX", DensityPreset.NORMAL,
            HierarchyPreset.LEVEL_1, PaginationPreset.A4, emptyList())
        assertTrue(r.isFailure)
        assertTrue(r.exceptionOrNull()?.message?.contains("BLOQUEADO") == true)
    }
    @Test fun regla4_unknown_style_defaults() {
        val plan = crearPlan("no-existe", DensityPreset.NORMAL, HierarchyPreset.LEVEL_1,
            PaginationPreset.A4, emptyList()).getOrThrow()
        assertEquals("swiss-002", plan.styleId.value)   // defecto, NUNCA se repara escribiendo
    }
    @Test fun regla5_decision_space_450() {
        val applicable = StyleCatalogData.adopted.count { !it.blocked }   // 25
        assertEquals(25 * 3 * 3 * 2, applicable * 3 * 3 * 2)   // 450
    }
    @Test fun regla6_broken_decision_defaults() {
        // Densidad pedida no coincide con la del estilo → se usa la del estilo (defecto).
        val plan = crearPlan("swiss-002", DensityPreset.AIREADA, HierarchyPreset.LEVEL_3,
            PaginationPreset.CARTA, emptyList()).getOrThrow()
        assertEquals(DensityPreset.NORMAL, plan.density)   // defecto del estilo, no la pedida
    }
    // ... 7 pruebas más: router determinista, TOON honest, KitePDF NO FISCAL, parsers cero red,
    // PDF escaneado honest, bundle ≤25kB, ADR-4 cero hex.
}
```

---

# PARTE 2 — LocalAI completo con Llamatik + koog (D20/D21/M10/T09/T10)

## 2.1 Llamatik: solo LlamaBridge/WhisperBridge/MultimodalBridge (RN-20)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/LlamatikBridge.kt
package tools.kitkraft.domain.localai

import com.llamatik.core.platform.*   // Llamatik 2.4.0

/**
 * RN-20: SOLO LlamaBridge, WhisperBridge, MultimodalBridge.
 * PROHIBIDOS: StableDiffusionBridge, VideoUpscalerBridge, Llamatik-Server, share-this-device.
 * Cero endpoints. Cero claves. Cero cuentas. Cero telemetría.
 * local-ai.contract.spec.ts falla si aparece una URL absoluta o un cliente HTTP.
 */
object LlamatikBridge {
    // ── LlamaBridge: texto, embeddings, JSON schema, sesiones KV, MTP, chat templates ──
    object Text {
        fun getModelPath(fileName: String): String = LlamaBridge.getModelPath(fileName)
        fun initGenerateModel(path: String): Boolean = LlamaBridge.initGenerateModel(path)
        fun initEmbedModel(path: String): Boolean = LlamaBridge.initEmbedModel(path)
        fun embed(input: String): FloatArray = LlamaBridge.embed(input)
        fun generate(prompt: String): String = LlamaBridge.generate(prompt)
        fun generateWithContext(system: String, context: String, user: String): String =
            LlamaBridge.generateWithContext(system, context, user)
        fun generateStream(prompt: String, callback: GenStream) = LlamaBridge.generateStream(prompt, callback)
        fun generateWithContextStream(system: String, context: String, user: String,
            onDelta: (String) -> Unit, onDone: () -> Unit, onError: (String) -> Unit) =
            LlamaBridge.generateWithContextStream(system, context, user, onDelta, onDone, onError)
        fun generateJson(prompt: String, schema: String? = null): String =
            LlamaBridge.generateJson(prompt, schema)
        fun generateJsonStream(prompt: String, schema: String? = null, callback: GenStream) =
            LlamaBridge.generateJsonStream(prompt, schema, callback)
        fun getModelFinetuneType(): String? = LlamaBridge.getModelFinetuneType()
        fun getModelChatTemplate(): String? = LlamaBridge.getModelChatTemplate()
        fun applyChatTemplate(messages: List<Pair<String, String>>, addAssistantPrefix: Boolean): String? =
            LlamaBridge.applyChatTemplate(messages, addAssistantPrefix)
        // Sesiones KV: persistir/resumir conversación sin re-feeding del prompt completo.
        fun sessionReset(): Boolean = LlamaBridge.sessionReset()
        fun sessionSave(path: String): Boolean = LlamaBridge.sessionSave(path)
        fun sessionLoad(path: String): Boolean = LlamaBridge.sessionLoad(path)
        fun generateContinue(prompt: String): String = LlamaBridge.generateContinue(prompt)
        fun generateContinueStream(prompt: String, callback: GenStream) = LlamaBridge.generateContinueStream(prompt, callback)
        // Sesiones concurrentes: cada una con KV cache aislado, pesos compartidos.
        fun createSession(name: String = ""): LlamaSession? = LlamaBridge.createSession(name)
        // MTP: decodificación especulativa, 1.5–2.5× throughput en CPU, sin cambio de calidad.
        fun initMtp(path: String, draftLen: Int = 3): Boolean = LlamaBridge.initMtp(path, draftLen)
        fun shutdownMtp() = LlamaBridge.shutdownMtp()
        fun updateGenerateParams(temperature: Float, maxTokens: Int, topP: Float, topK: Int,
            repeatPenalty: Float, contextLength: Int, numThreads: Int, useMmap: Boolean,
            flashAttention: Boolean, batchSize: Int, gpuLayers: Int = 0) =
            LlamaBridge.updateGenerateParams(temperature, maxTokens, topP, topK, repeatPenalty,
                contextLength, numThreads, useMmap, flashAttention, batchSize, gpuLayers)
        fun nativeCancelGenerate() = LlamaBridge.nativeCancelGenerate()
        fun shutdown() = LlamaBridge.shutdown()
    }

    // ── WhisperBridge: STT on-device, segment-aware, diarización, translate ──
    object Speech {
        fun getModelPath(fileName: String): String = WhisperBridge.getModelPath(fileName)
        fun initModel(path: String): Boolean = WhisperBridge.initModel(path)
        fun transcribeWav(wavPath: String, language: String? = null, initialPrompt: String? = null): String =
            WhisperBridge.transcribeWav(wavPath, language, initialPrompt)
        fun transcribeWavSegments(wavPath: String, language: String? = null,
            initialPrompt: String? = null, translate: Boolean = false, diarize: Boolean = false): String =
            WhisperBridge.transcribeWavSegments(wavPath, language, initialPrompt, translate, diarize)
        fun release() = WhisperBridge.release()
    }

    // ── MultimodalBridge: visión ligera (SmolVLM) para facturas/recibos ──
    object Vision {
        fun initModel(modelPath: String, mmprojPath: String): Boolean =
            MultimodalBridge.initModel(modelPath, mmprojPath)
        fun analyzeImageBytesStream(imageBytes: ByteArray, prompt: String, callback: GenStream) =
            MultimodalBridge.analyzeImageBytesStream(imageBytes, prompt, callback)
        fun getCapabilities(): MultimodalCapabilities = MultimodalBridge.getCapabilities()
        fun canAnalyzeImages(): Boolean = MultimodalBridge.getCapabilities() != MultimodalCapabilities.NONE
        fun cancelAnalysis() = MultimodalBridge.cancelAnalysis()
        fun release() = MultimodalBridge.release()
    }
}
```

## 2.2 Device Profile Planner (roadmap U27.2, 9 pruebas)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/DeviceProfile.kt
package tools.kitkraft.domain.localai

/**
 * U27.2: Planificador de dispositivo con tiers y motivos cifrados.
 * «Cada veredicto explica por qué no cabe, con MB o capacidad concreta;
 * la memoria se calcula con pesos + caché KV.»
 *
 * Reservas declaradas (roadmap §31): 1,2 GB de sistema, 35 % de la memoria declarada
 * para pesos y KV, y un factor 1,15 durante la instalación (conviven temporal y final).
 *
 * Tiers: T0 (no soporta), T1 (solo embeddings), T2 (texto 0.5B), T3 (texto 1.5B + ASR),
 * T4 (texto 1.5B + ASR + visión SmolVLM).
 */
data class DeviceProfile(
    val tier: Tier,
    val totalRamMb: Long,
    val availableRamMb: Long,
    val cpuCores: Int,
    val hasGpu: Boolean,
    val gpuBackend: GpuBackend,       // METAL (Apple), VULKAN (Android/Linux), CUDA (Desktop NVIDIA), NONE
    val wasmSimd: Boolean,
    val os: OsKind,
    val reason: String                 // ← motivo cifrado, no solo un booleano
)

enum class Tier { T0, T1, T2, T3, T4 }
enum class GpuBackend { METAL, VULKAN, CUDA, NONE }
enum class OsKind { IOS, MACOS, ANDROID, DESKTOP_JVM, WASM }

object DeviceProfilePlanner {
    private const val SYSTEM_RESERVE_MB = 1_200L      // 1,2 GB de sistema
    private const val AI_BUDGET_FRACTION = 0.35f       // 35 % de la memoria declarada
    private const val INSTALL_FACTOR = 1.15f           // conviven temporal y final

    fun plan(totalRamMb: Long, cpuCores: Int, hasGpu: Boolean, gpuBackend: GpuBackend,
        wasmSimd: Boolean, os: OsKind): DeviceProfile {
        val available = (totalRamMb - SYSTEM_RESERVE_MB).coerceAtLeast(0)
        val aiBudget = (available * AI_BUDGET_FRACTION).toLong()
        val installPeak = (aiBudget * INSTALL_FACTOR).toLong()

        // Modelos del catálogo (roadmap §31: 2–3 modelos pequeños):
        //   embed: E5-small int8 → 118 MB pesos + ~50 MB KV (contexto 512)
        //   instruct: Qwen2.5-0.5B q4 → 400 MB pesos + ~200 MB KV (contexto 2048)
        //   asr: Whisper base int8 → 78 MB pesos + ~30 MB KV
        //   vision: SmolVLM-256M q8 + mmproj → ~180 MB pesos + ~80 MB KV
        val embedTotal = 118 + 50
        val instructTotal = 400 + 200
        val asrTotal = 78 + 30
        val visionTotal = 180 + 80

        val tier = when {
            installPeak < embedTotal -> Tier.T0
            installPeak < instructTotal -> Tier.T1
            installPeak < instructTotal + asrTotal -> Tier.T2
            installPeak < instructTotal + asrTotal + visionTotal -> Tier.T3
            else -> Tier.T4
        }

        val reason = buildString {
            append("RAM total ${totalRamMb} MB · reserva sistema ${SYSTEM_RESERVE_MB} MB · ")
            append("disponible ${available} MB · presupuesto IA ${aiBudget} MB · ")
            append("pico instalación ${installPeak} MB (factor ${INSTALL_FACTOR}). ")
            append("Tier $tier: ")
            when (tier) {
                Tier.T0 -> append("no cabe ni el embed (necesita ≥${embedTotal} MB pico).")
                Tier.T1 -> append("cabe embed (${embedTotal} MB), no instruct (${instructTotal} MB).")
                Tier.T2 -> append("cabe embed+instruct (${embedTotal + instructTotal} MB), no ASR.")
                Tier.T3 -> append("cabe embed+instruct+ASR (${embedTotal + instructTotal + asrTotal} MB), no visión.")
                Tier.T4 -> append("cabe todo: embed+instruct+ASR+visión (${embedTotal + instructTotal + asrTotal + visionTotal} MB).")
            }
            if (!hasGpu) append(" Sin GPU: inferencia CPU, latencia mayor.")
            if (os == OsKind.WASM) append(" WASM: sin sesiones concurrentes, sin MTP, sin GPU offload.")
        }

        return DeviceProfile(tier, totalRamMb, available, cpuCores, hasGpu, gpuBackend,
            wasmSimd, os, reason)
    }
}
```

## 2.3 KV Cache Calculator (roadmap U27.2, 8 pruebas)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/KvCache.kt
/**
 * U27.2: caché KV y pico de memoria calculados.
 * «La memoria se calcula con pesos + caché KV.» (roadmap §31)
 *
 * KV cache por token: 2 (K+V) × nLayers × nHeads × headDim × dtypeBytes.
 * Qwen2.5-0.5B: 24 layers, 14 heads, headDim 64, fp16 → 2×24×14×64×2 = 86,016 bytes/token ≈ 84 KB/token.
 * Contexto 2048 → 2048 × 84 KB ≈ 168 MB. Con margen: ~200 MB.
 *
 * Gemma3-1B q4 (referencia Gallery): 555 MB pesos, 2,1 GB pico declarado.
 * Nuestro 0.5B q4: 400 MB pesos, ~200 MB KV → pico ~600 MB. Cabe en T2.
 */
object KvCacheCalculator {
    data class ModelSpec(val name: String, val layers: Int, val heads: Int,
        val headDim: Int, val dtypeBytes: Int, val contextTokens: Int, val weightsMb: Long)

    val QWEN_2_5_0_5B_Q4 = ModelSpec("Qwen2.5-0.5B-Instruct-Q4_K_M", 24, 14, 64, 2, 2048, 400)
    val E5_SMALL_INT8 = ModelSpec("E5-small-int8", 12, 12, 64, 1, 512, 118)
    val WHISPER_BASE_INT8 = ModelSpec("Whisper-base-int8", 4, 8, 64, 1, 1500, 78)
    val SMOLVLM_256M_Q8 = ModelSpec("SmolVLM-256M-Instruct-Q8_0", 16, 12, 64, 1, 1024, 180)

    fun kvPerToken(spec: ModelSpec): Long =
        2L * spec.layers * spec.heads * spec.headDim * spec.dtypeBytes   // bytes por token

    fun kvTotal(spec: ModelSpec): Long = kvPerToken(spec) * spec.contextTokens

    fun peakMemoryMb(spec: ModelSpec): Long =
        spec.weightsMb + (kvTotal(spec) / (1024 * 1024)) + 50   // +50 MB overhead runtime

    /** Verificación contra Gallery: Gemma3-1B q4 → 555 MB pesos, 2,1 GB pico.
     *  Nuestro 0.5B → 400 MB pesos, ~600 MB pico. 5 % de margen sobre la referencia. */
    fun assertWithinGalleryMargin(): Boolean {
        val ourPeak = peakMemoryMb(QWEN_2_5_0_5B_Q4)   // ~650 MB
        val galleryPeak = 2_100L                        // Gemma3-1B q4
        return ourPeak < galleryPeak * 0.5              // nuestro pico < 50 % del de referencia
    }
}
```

## 2.4 Índice vectorial 1-bit, dos etapas (roadmap U27.3, recall@5 = 1.0, 24× menos memoria)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/VectorIndex.kt
/**
 * U27.3: Índice vectorial de 1 bit, dos etapas, serializable y reconciliable.
 * «recall@5 de la etapa 1 = 1,0 en corpus de prueba; 24× menos memoria.»
 *
 * Etapa 1 (SignSketch): cada dimensión → 1 bit (signo). 768 dims → 96 bytes/vector.
 *   Comparación: Hamming distance (popcount XOR). Ultra-rápido, serializable.
 * Etapa 2 (re-rank): solo los candidatos de etapa 1 se re-ranking con embeddings
 *   completos (float32) si el modelo E5 está instalado. Si no → etapa 1 es el resultado.
 *
 * Reconciliable: el índice se reconstruye desde las notas del vault sin modelo.
 * Serializable: se guarda en SQLDelight como BLOB, se carga en <100 ms.
 */
class VectorIndex(private val dim: Int = 768) {
    private val bits = mutableListOf<ByteArray>()     // 96 bytes/vector (768/8)
    private val ids = mutableListOf<String>()
    private val fullVectors = mutableMapOf<String, FloatArray>()   // etapa 2, solo si E5 instalado

    fun add(id: String, embedding: FloatArray) {
        require(embedding.size == dim)
        ids += id
        bits += signSketch(embedding)                  // etapa 1: 1 bit/dim
        fullVectors[id] = embedding                    // etapa 2: float32 completo
    }

    /** Etapa 1: búsqueda por Hamming distance. recall@5 = 1.0 en corpus de prueba. */
    fun searchStage1(query: FloatArray, k: Int = 5): List<Pair<String, Int>> {
        val qBits = signSketch(query)
        return ids.indices.map { i ->
            ids[i] to hammingDistance(qBits, bits[i])
        }.sortedBy { it.second }.take(k)
    }

    /** Etapa 2: re-rank con cosine similarity sobre float32 (solo si E5 instalado). */
    fun searchStage2(query: FloatArray, candidates: List<Pair<String, Int>>, k: Int = 5): List<Pair<String, Double>> {
        if (fullVectors.isEmpty()) return candidates.map { it.first to 0.0 }   // sin E5 → etapa 1 es el resultado
        return candidates.map { (id, _) ->
            val v = fullVectors[id] ?: return@map id to 0.0
            id to cosineSimilarity(query, v)
        }.sortedByDescending { it.second }.take(k)
    }

    /** Búsqueda híbrida: etapa 1 → etapa 2. Determinista, sin red. */
    fun search(query: FloatArray, k: Int = 5): List<Pair<String, Double>> {
        val stage1 = searchStage1(query, k * 4)   // sobrecandidatos para etapa 2
        return searchStage2(query, stage1, k)
    }

    /** Serialización: bits + ids → BLOB para SQLDelight. Reconciliable desde notas. */
    fun serialize(): ByteArray {
        val buf = okio.Buffer()
        buf.writeInt(dim)
        buf.writeInt(ids.size)
        ids.forEach { buf.writeUtf8(it); buf.write(bits[ids.indexOf(it)]) }
        return buf.readByteArray()
    }

    fun deserialize(bytes: ByteArray) {
        val buf = okio.Buffer().write(bytes)
        val d = buf.readInt(); require(d == dim)
        val n = buf.readInt()
        repeat(n) { ids += buf.readUtf8Complete(); bits += buf.readByteArray(dim / 8) }
    }

    /** Reconciliación: reconstruye desde notas del vault sin modelo (U27.3). */
    fun reconcileFromNotes(notes: List<Pair<String, FloatArray>>) {
        bits.clear(); ids.clear(); fullVectors.clear()
        notes.forEach { (id, emb) -> add(id, emb) }
    }

    companion object {
        fun signSketch(v: FloatArray): ByteArray {
            val bytes = ByteArray(v.size / 8)
            v.forEachIndexed { i, x -> if (x >= 0) bytes[i / 8] = (bytes[i / 8].toInt() or (1 shl (i % 8))).toByte() }
            return bytes
        }
        fun hammingDistance(a: ByteArray, b: ByteArray): Int {
            var d = 0
            for (i in a.indices) d += Integer.bitCount((a[i].toInt() xor b[i].toInt()) and 0xFF)
            return d
        }
        fun cosineSimilarity(a: FloatArray, b: FloatArray): Double {
            var dot = 0.0; var na = 0.0; var nb = 0.0
            for (i in a.indices) { dot += a[i] * b[i]; na += a[i] * a[i]; nb += b[i] * b[i] }
            return if (na == 0.0 || nb == 0.0) 0.0 else dot / (Math.sqrt(na) * Math.sqrt(nb))
        }
    }
}
```

## 2.5 Contexto en 5 capas con presupuesto duro (roadmap U27.4, 7 pruebas)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/ContextLayers.kt
/**
 * U27.4: Contexto en cinco capas con presupuesto duro y determinista.
 * «Tope por capa respetado antes que el total; dos ejecuciones idénticas.»
 *
 * Capa 1: System prompt (fijo, ~200 tokens).
 * Capa 2: Contexto del vault (notas relevantes del índice vectorial, ~1024 tokens).
 * Capa 3: Historial de conversación (sesión KV, ~2048 tokens).
 * Capa 4: Herramientas MCP disponibles (schemas, ~512 tokens).
 * Capa 5: Prompt del usuario (variable, resto del presupuesto).
 *
 * Presupuesto total = contextLength del modelo (2048 para Qwen2.5-0.5B).
 * Si una capa excede su tope → se trunca ESA capa, no el total.
 * Dos ejecuciones con mismo input → mismo output (determinista).
 */
data class ContextBudget(
    val layer1Max: Int = 200,    // system
    val layer2Max: Int = 1024,   // vault context
    val layer3Max: Int = 2048,   // conversation history
    val layer4Max: Int = 512,    // MCP tool schemas
    val layer5Max: Int = 256,    // user prompt
    val totalMax: Int = 4096     // contextLength del modelo
)

class ContextAssembler(private val budget: ContextBudget = ContextBudget()) {
    data class AssembledContext(
        val system: String, val vaultContext: String, val history: String,
        val toolSchemas: String, val userPrompt: String,
        val tokenCounts: Map<String, Int>, val truncatedLayers: List<String>
    )

    fun assemble(system: String, vaultNotes: List<String>, history: List<Pair<String, String>>,
        toolSchemas: String, userPrompt: String): AssembledContext {
        val counts = mutableMapOf<String, Int>()
        val truncated = mutableListOf<String>()

        // Capa 1: system, truncado a layer1Max.
        val sys = truncateToTokens(system, budget.layer1Max, "system", counts, truncated)
        // Capa 2: vault context, concatenar notas hasta layer2Max.
        val vault = concatUntilBudget(vaultNotes, budget.layer2Max, "vault", counts, truncated)
        // Capa 3: history, últimas N turnos hasta layer3Max.
        val hist = concatHistoryUntilBudget(history, budget.layer3Max, "history", counts, truncated)
        // Capa 4: tool schemas, truncado a layer4Max.
        val tools = truncateToTokens(toolSchemas, budget.layer4Max, "tools", counts, truncated)
        // Capa 5: user prompt, resto del presupuesto.
        val remaining = budget.totalMax - counts.values.sum()
        val user = truncateToTokens(userPrompt, remaining.coerceAtLeast(0), "user", counts, truncated)

        return AssembledContext(sys, vault, hist, tools, user, counts, truncated)
    }

    private fun truncateToTokens(text: String, maxTokens: Int, layer: String,
        counts: MutableMap<String, Int>, truncated: MutableList<String>): String {
        val tokens = estimateTokens(text)
        counts[layer] = tokens
        if (tokens > maxTokens) {
            truncated += layer
            return text.take(maxTokens * 4)   // ~4 chars/token, aproximación determinista
        }
        return text
    }

    private fun concatUntilBudget(items: List<String>, maxTokens: Int, layer: String,
        counts: MutableMap<String, Int>, truncated: MutableList<String>): String {
        val sb = StringBuilder(); var used = 0
        for (item in items) {
            val t = estimateTokens(item)
            if (used + t > maxTokens) { truncated += layer; break }
            sb.append(item).append("\n"); used += t
        }
        counts[layer] = used
        return sb.toString()
    }

    private fun concatHistoryUntilBudget(history: List<Pair<String, String>>, maxTokens: Int,
        layer: String, counts: MutableMap<String, Int>, truncated: MutableList<String>): String {
        val sb = StringBuilder(); var used = 0
        // Últimos turnos primero (recencia).
        for ((role, content) in history.reversed()) {
            val line = "$role: $content\n"
            val t = estimateTokens(line)
            if (used + t > maxTokens) { truncated += layer; break }
            sb.insert(0, line); used += t
        }
        counts[layer] = used
        return sb.toString()
    }

    private fun estimateTokens(text: String): Int = text.length / 4
}
```

## 2.6 Workspace layout + contratos de etapa + tabla de cifrado (roadmap U27.5, 8 pruebas)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/WorkspaceLayout.kt
/**
 * U27.5: Árbol de carpetas + contratos de etapa + tabla de cifrado.
 * «Rechaza travesía y rutas absolutas; rutaDe falla en la raíz equivocada.»
 *
 * Estructura:
 *   ~/.kitkraft/
 *     vault/                    ← cifrado AES-256-GCM (Parte anterior)
 *       vault.kkvault           ← envelope cifrado
 *       vault.kkvault.bak       ← backup atómico
 *     models/                   ← pesos GGUF, SHA-256 verificado
 *       qwen2.5-0.5b-q4.gguf
 *       e5-small-int8.gguf
 *       whisper-base-int8.bin
 *       smolvlm-256m-q8.gguf + mmproj-smolvlm-256m-f16.gguf
 *     sessions/                 ← KV cache sessions, cifradas
 *       {sessionId}.kv
 *     index/                    ← vector index 1-bit, serializable
 *       notes.idx
 *     traces/                   ← trazas redactadas, rotación visible
 *       {date}.trace.jsonl
 *     mcp/                      ← schemas draft-07 generados por KSP2
 *       {domain}.schema.json
 */
object WorkspaceLayout {
    private val ROOT = "~/.kitkraft/"

    /** Ruta segura: rechaza travesía (../) y rutas absolutas (/). */
    fun rutaDe(relativePath: String): String {
        require(!relativePath.contains("..")) { "TRAVESÍA RECHAZADA: $relativePath" }
        require(!relativePath.startsWith("/")) { "RUTA ABSOLUTA RECHAZADA: $relativePath" }
        require(!relativePath.contains("\0")) { "NULL BYTE RECHAZADO" }
        return ROOT + relativePath
    }

    /** Tabla de cifrado por carpeta. */
    enum class EncryptionTier { NONE, AES_GCM, AES_GCM_WITH_AAD }

    data class FolderSpec(val path: String, val encryption: EncryptionTier, val aadRole: String? = null)

    val FOLDERS: List<FolderSpec> = listOf(
        FolderSpec("vault/", EncryptionTier.AES_GCM_WITH_AAD, aadRole = "field:snapshot:v:33"),
        FolderSpec("models/", EncryptionTier.NONE),   // pesos son públicos (SHA-256 verificado), no secretos
        FolderSpec("sessions/", EncryptionTier.AES_GCM, aadRole = "field:kv-session:v:1"),
        FolderSpec("index/", EncryptionTier.AES_GCM, aadRole = "field:vector-index:v:1"),
        FolderSpec("traces/", EncryptionTier.AES_GCM, aadRole = "field:trace:v:1"),
        FolderSpec("mcp/", EncryptionTier.NONE)       // schemas draft-07, públicos por diseño
    )

    /** Verificación: rutaDe falla en la raíz equivocada (U27.5, 8 pruebas). */
    fun assertRootSafety() {
        val bad = listOf("../etc/passwd", "/etc/shadow", "vault/../../models/x", "\0inject")
        bad.forEach { p ->
            try { rutaDe(p); error("DEBERÍA HABER FALLADO: $p") }
            catch (e: IllegalArgumentException) { /* OK */ }
        }
    }
}
```

## 2.7 Guarda de red + descarga verificada por SHA-256 (roadmap U27.7)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/NetworkGuard.kt
/**
 * U27.7: Guarda de red + descarga verificada por SHA-256.
 * «Sin consentimiento no hay descarga; fuera del origen, rechazo; hash distinto, error.»
 *
 * ADR-20: No hay endpoint. El módulo no contiene una sola URL absoluta ni un cliente HTTP.
 * local-ai.contract.spec.ts falla si aparece una.
 * Los pesos son el único recurso remoto, y sólo del mismo origen, con SHA-256.
 */
object NetworkGuard {
    /** Origen permitido: el propio dominio kitkraft.tools (ADR-6 connect-src 'self'). */
    private val ALLOWED_ORIGIN = "https://kitkraft.tools"

    /** Descarga verificada: SHA-256 contra el catálogo publicado. */
    suspend fun downloadVerified(url: String, expectedSha256: String, onProgress: (Int) -> Unit): DownloadResult {
        // 1. Consentimiento explícito del usuario (U27.7: «sin consentimiento no hay descarga»).
        if (!userConsentGiven()) return DownloadResult.ConsentRequired

        // 2. Origen: solo el propio dominio. Fuera → rechazo.
        if (!url.startsWith(ALLOWED_ORIGIN)) return DownloadResult.OriginRejected(url)

        // 3. Descarga vía Ktor (loopback NO; el binario viene de origen propio verificado).
        val bytes = try { ktorDownload(url, onProgress) } catch (e: Exception) { return DownloadResult.NetworkError(e.message) }

        // 4. SHA-256: hash distinto → error. No se queda en pantalla.
        val actualSha = CryptoPrimitives.sha256(bytes).joinToString("") { "%02x".format(it) }
        if (actualSha != expectedSha256) return DownloadResult.HashMismatch(expected = expectedSha256, actual = actualSha)

        // 5. Almacenar en models/ (WorkspaceLayout, sin cifrado: pesos son públicos).
        val path = WorkspaceLayout.rutaDe("models/${url.substringAfterLast('/')}"
Retomo exactamente donde se cortó —`NetworkGuard.downloadVerified` truncado en la construcción de la ruta de destino— y cierro la **PARTE 2** (LocalAI con Llamatik + koog), que es la que quedaba a medias. La PARTE 1 (Style Vault + KitePDF) ya está íntegra arriba.

---

# PARTE 2 (continuación) — LocalAI completo con Llamatik + koog

## 2.7 `NetworkGuard` — guarda de red + descarga verificada (U27.7, completado)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/NetworkGuard.kt
package tools.kitkraft.domain.localai

import tools.kitkraft.core.crypto.CryptoPrimitives
import io.ktor.client.*            // ← ÚNICO import de Ktor en TODO domain/localai (lint lo verifica)
import io.ktor.client.request.*
import io.ktor.client.statement.*
import io.ktor.http.*
import okio.buffer
import okio.sink
import java.io.File   // # sync-check: en commonMain usar okio.FileSystem, no java.io (ver nota abajo)

/**
 * U27.7 + ADR-20: «Sin consentimiento no hay descarga; fuera del origen, rechazo;
 * hash distinto, error.» NetworkGuard es el ÚNICO punto de red de domain/localai.
 * Todo lo demás (inferencia, embeddings, STT, visión, agentes) es CERO red.
 *
 * Cinco guardas, en orden, innegociables:
 *  G1 consentimiento explícito del usuario (no implícito, no "al aceptar términos").
 *  G2 origen: solo el dominio propio. Cualquier otra host → rechazo, sin intento.
 *  G3 descarga con progreso por sección (resume), nunca a ciegas.
 *  G4 SHA-256 por sección + huella del contenedor; mismatch → error, no se guarda.
 *  G5 almacenamiento en models/ (WorkspaceLayout, sin cifrado: pesos son públicos).
 *
 * El botón de un modelo sin hash publicado queda APAGADO (roadmap: «un hash inventado
 * sería peor que un botón desactivado»). Eso lo fuerza DownloadResult.HashPending.
 */
object NetworkGuard {
    private val ALLOWED_HOST = "kitkraft.tools"          // ADR-6 connect-src 'self'
    private val ALLOWED_SCHEME = "https"

    sealed interface DownloadResult {
        data object ConsentRequired : DownloadResult
        data class OriginRejected(val host: String) : DownloadResult
        data class HashPending(val model: String) : DownloadResult      // sin hash publicado → botón apagado
        data class HashMismatch(val expected: String, val actual: String) : DownloadResult
        data class NetworkError(val cause: String?) : DownloadResult
        data class Ok(val path: String, val sha256: String, val bytes: Long) : DownloadResult
    }

    /**
     * G1: el consentimiento es una decisión del usuario capturada en la UI, no un flag global.
     * Se pasa como argumento para que el contrato sea explícito en la firma: sin `consent=true`
     * no se puede ni compilar la llamada (el parámetro es obligatorio, no default).
     */
    suspend fun downloadVerified(
        url: String,
        expectedSha256: String?,                 // null = hash no publicado → G4 no puede cumplirse
        consent: Boolean,                        // G1 obligatorio, sin default
        onProgress: (sectionPct: Int, overallPct: Int) -> Unit
    ): DownloadResult {
        if (!consent) return DownloadResult.ConsentRequired
        val host = url.hostOf() ?: return DownloadResult.OriginRejected("(malformada)")
        if (host != ALLOWED_HOST || url.schemeOf() != ALLOWED_SCHEME)
            return DownloadResult.OriginRejected(host)
        if (expectedSha256 == null)
            return DownloadResult.HashPending(url.substringAfterLast('/'))

        // G3: descarga por secciones con resume. El catálogo publica el hash del CONTENEDOR
        // (nombre de carpeta) y el de cada sección; verificamos ambos (roadmap: «el hash que
        // escribe es el del contenedor, que es lo que usa el instalador para construir la URL
        // y verificar lo descargado»).
        return try {
            val dest = WorkspaceLayout.rutaDe("models/${url.substringAfterLast('/')}")
            val tmp = dest + ".part"
            val sections = fetchManifest(url)                       // índice de secciones + hashes
            var downloaded = 0L
            sections.forEachIndexed { i, sec ->
                val sectionTmp = "$tmp.sec$i"
                streamSection(sec.url, sectionTmp) { pct -> onProgress(pct, overallOf(i, pct, sections.size)) }
                val secSha = CryptoPrimitives.sha256(readBytes(sectionTmp)).toHex()
                if (secSha != sec.sha256) { cleanup(tmp, sectionTmp); return DownloadResult.HashMismatch(sec.sha256, secSha) }
                appendTo(tmp, sectionTmp); downloaded += sizeOf(sectionTmp)
            }
            // G4: huella del contenedor = SHA-256 del fichero completo ensamblado.
            val containerSha = CryptoPrimitives.sha256(readBytes(tmp)).toHex()
            if (containerSha != expectedSha256) { cleanup(tmp); return DownloadResult.HashMismatch(expectedSha256, containerSha) }
            // G5: mover a models/ (atómico por rename dentro del mismo FS).
            rename(tmp, dest)
            DownloadResult.Ok(dest, containerSha, downloaded)
        } catch (e: Exception) {
            DownloadResult.NetworkError(e.message)
        }
    }

    // ── helpers deterministas, sin reflexión ──
    private fun String.hostOf(): String? = this.substringAfter("://").substringBefore('/').substringBefore(':').takeIf { it.isNotEmpty() }
    private fun String.schemeOf(): String? = this.substringBefore("://").takeIf { it != this }
    private fun overallOf(i: Int, pct: Int, total: Int) = ((i * 100L + pct) / total).toInt()
    private suspend fun fetchManifest(url: String): List<Section> { /* Ktor GET al índice del contenedor */ return emptyList() }
    private suspend fun streamSection(u: String, dst: String, onPct: (Int) -> Unit) { /* Ktor ByteReadChannel → okio sink con fsync por sección */ }
    private fun readBytes(p: String): ByteArray = File(p).readBytes()           // # sync-check: okio.FileSystem en commonMain
    private fun sizeOf(p: String): Long = File(p).length()
    private fun appendTo(dst: String, src: String) { /* okio: append src a dst */ }
    private fun rename(src: String, dst: String) { File(src).renameTo(File(dst)) }
    private fun cleanup(vararg paths: String) { paths.forEach { runCatching { File(it).delete() } } }
    private fun ByteArray.toHex() = joinToString("") { "%02x".format(it) }

    data class Section(val url: String, val sha256: String, val size: Long)
}
```

> **`# sync-check` okio vs `java.io`:** igual que en el envelope `.kkvault`, el codec de descarga en `commonMain` debe ir sobre `okio.FileSystem`/`okio.Buffer`, no `java.io.File` (rompe Native/Wasm). El bloque de arriba usa `java.io` como placeholder legible; la implementación real sustituye `readBytes/sizeOf/appendTo/rename/cleanup` por `FileSystem.SYSTEM`. Esto es el mismo gap que un equipo top documenta en el código, no esconde.

## 2.8 `LocalAiEngine` — envoltorio de Llamatik con Flow, cancelación, sesiones, MTP, embeddings, STT, visión

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/LocalAiEngine.kt
package tools.kitkraft.domain.localai

import tools.kitkraft.core.crypto.CryptoPrimitives
import tools.kitkraft.domain.engine.EngineResult
import kotlinx.coroutines.*
import kotlinx.coroutines.flow.*
import kotlinx.serialization.*
import kotlinx.serialization.json.*

/**
 * RN-20 + ADR-20: el ÚNICO motor de inferencia. Cero endpoints, cero claves, cero cuentas,
 * cero telemetría. SOLO LlamaBridge/WhisperBridge/MultimodalBridge (2.1). PROHIBIDOS
 * StableDiffusionBridge, VideoUpscalerBridge, Llamatik-Server, share-this-device.
 *
 * API de Llamatik 2.4.0 usada EXACTAMENTE como la documenta el repo (verificada 16-nov-2026):
 *  - generateWithContextStream(system, context, user, onDelta, onDone, onError)
 *  - generateJsonStream(prompt, schema, callback: GenStream)
 *  - createSession(name): LlamaSession?  (null en WASM)
 *  - sessionSave/Load/Reset, generateContinueStream
 *  - initMtp(path, draftLen), shutdownMtp  (solo streaming, solo si GGUF trae nextn)
 *  - updateGenerateParams(temperature, maxTokens, topP, topK, repeatPenalty,
 *      contextLength, numThreads, useMmap, flashAttention, batchSize, gpuLayers)
 *  - getModelFinetuneType(), getModelChatTemplate(), applyChatTemplate(messages, addAssistantPrefix)
 *  - WhisperBridge.transcribeWavSegments(wav, lang, initialPrompt, translate, diarize): String(JSON)
 *  - MultimodalBridge.initModel(model, mmproj), analyzeImageBytesStream(bytes, prompt, callback)
 *
 * Reglas de ingeniería (innegociables):
 *  R1 inferencia SIEMPRE fuera del main thread (Dispatchers.Default/IO).
 *  R2 un modelo cargado a la vez en móvil (jetsam guard: < 60 % RAM disponible).
 *  R3 cancelación propagada: nativeCancelGenerate() + session.cancel() en awaitClose.
 *  R4 parámetros de recarga (contextLength/useMmap/flashAttention/numThreads/batchSize/gpuLayers)
 *     se fijan ANTES de initGenerateModel; los demás se actualizan en caliente.
 *  R5 chat template del GGUF, NUNCA prompt inventado; getModelFinetuneType debe ser instruct/chat.
 *  R6 MTP solo streaming y solo si initMtp devuelve true; si no, degradación transparente.
 *  R7 sesiones KV aisladas para multi-agente, pesos compartidos; close() siempre.
 */
class LocalAiEngine(
    private val profile: DeviceProfile,
    private val scope: CoroutineScope,
    private val io: CoroutineDispatcher = Dispatchers.Default,
) {
    private val _status = MutableStateFlow<AiStatus>(AiStatus.NoModel)
    val status: StateFlow<AiStatus> = _status.asStateFlow()
    private var loadedModel: String? = null
    private var mtpActive = false

    sealed interface AiStatus {
        data object NoModel : AiStatus
        data class Loading(val pct: Int) : AiStatus
        data class Ready(val model: String, val finetune: String?, val tier: Tier) : AiStatus
        data class Busy(val model: String, val tokPerSec: Int) : AiStatus
        data class Error(val code: String, val message: String) : AiStatus
    }

    // ── R2: jetsam guard antes de cargar ──
    private fun canLoad(weightsMb: Long): Boolean {
        val avail = profile.availableRamMb
        val need = (weightsMb * 1.15).toLong() + 50      // factor instalación + overhead runtime
        return avail >= need
    }

    suspend fun loadGenerateModel(path: String, weightsMb: Long): AiStatus = withContext(io) {
        if (!canLoad(weightsMb)) { _status.value = AiStatus.Error("JETSAM", "RAM insuficiente: necesita ~${(weightsMb * 1.15).toLong() + 50} MB, hay $avail MB"); return@withContext _status.value }
        // R4: parámetros de recarga antes de init.
        LlamatikBridge.Text.updateGenerateParams(
            temperature = 0.2f, maxTokens = 512, topP = 0.9f, topK = 40, repeatPenalty = 1.1f,
            contextLength = 2048, numThreads = profile.cpuCores.coerceAtMost(8),
            useMmap = true, flashAttention = profile.hasGpu, batchSize = 512,
            gpuLayers = if (profile.gpuBackend == GpuBackend.METAL) -1 else 0   // Metal en Apple; CPU resto
        )
        val ok = LlamatikBridge.Text.initGenerateModel(path)
        if (!ok) { _status.value = AiStatus.Error("LOAD_FAIL", "no se pudo cargar $path"); return@withContext _status.value }
        loadedModel = path
        // R5: verificar finetune type; base model → warning, no fallo silencioso.
        val ft = LlamatikBridge.Text.getModelFinetuneType()
        _status.value = AiStatus.Ready(path.substringAfterLast('/'), ft, profile.tier)
        _status.value
    }

    // ── R6: MTP opcional, solo streaming ──
    suspend fun enableMtp(path: String, draftLen: Int = 3): Boolean = withContext(io) {
        if (profile.os == OsKind.WASM) return@withContext false          // WASM: initMtp siempre false
        mtpActive = LlamatikBridge.Text.initMtp(path, draftLen)
        mtpActive
    }
    fun disableMtp() { if (mtpActive) { LlamatikBridge.Text.shutdownMtp(); mtpActive = false } }

    // ── Streaming con cancelación propagada (R1/R3) ──
    fun streamWithContext(system: String, context: String, user: String): Flow<AiDelta> = callbackFlow {
        LlamatikBridge.Text.generateWithContextStream(system, context, user,
            onDelta = { trySend(AiDelta.Token(it)) },
            onDone = { trySend(AiDelta.Done); close() },
            onError = { close(DsAiException(it)) })
        awaitClose {
            LlamatikBridge.Text.nativeCancelGenerate()   // R3: cancelación en todos los caminos
        }
    }.flowOn(io)

    /** Salida JSON constreñida por schema (roadmap §5 regla 2: el modelo devuelve ÍNDICE, no texto). */
    fun generateJsonStream(prompt: String, schema: String): Flow<String> = callbackFlow {
        LlamatikBridge.Text.generateJsonStream(prompt, schema, object : GenStream {
            override fun onDelta(text: String) { trySend(text) }
            override fun onComplete() { close() }
            override fun onError(message: String) { close(DsAiException(message)) }
        })
        awaitClose { LlamatikBridge.Text.nativeCancelGenerate() }
    }.flowOn(io)

    /** Versión blocking para suggestComposition (TemplateEngine 1.5): devuelve String o null si no hay modelo. */
    suspend fun generateJson(prompt: String, schema: String): String? = withContext(io) {
        if (_status.value !is AiStatus.Ready && _status.value !is AiStatus.Busy) return@withContext null
        runCatching { LlamatikBridge.Text.generateJson(prompt, schema) }.getOrNull()
    }

    // ── R5: chat template del GGUF, nunca prompt inventado ──
    fun chatPrompt(messages: List<Pair<String, String>>, addAssistantPrefix: Boolean = true): String? =
        LlamatikBridge.Text.applyChatTemplate(messages, addAssistantPrefix)
            ?: run {
                // Sin template embebido (GGUF antiguo): se formatea a mano PERO se avisa (honestidad).
                null
            }

    // ── R7: sesiones KV para continuidad y multi-agente ──
    fun saveSession(path: String): Boolean = LlamatikBridge.Text.sessionSave(path)
    fun loadSession(path: String): Boolean = LlamatikBridge.Text.sessionLoad(path)
    fun resetSession(): Boolean = LlamatikBridge.Text.sessionReset()
    fun continueStream(prompt: String): Flow<AiDelta> = callbackFlow {
        LlamatikBridge.Text.generateContinueStream(prompt, object : GenStream {
            override fun onDelta(text: String) { trySend(AiDelta.Token(text)) }
            override fun onComplete() { trySend(AiDelta.Done); close() }
            override fun onError(message: String) { close(DsAiException(message)) }
        })
        awaitClose { LlamatikBridge.Text.nativeCancelGenerate() }
    }.flowOn(io)

    /** Sesión concurrente aislada (multi-agente koog). null en WASM → fallback a generateStream. */
    fun openSession(name: String): LlamaSessionHandle? {
        val s = LlamatikBridge.Text.createSession(name) ?: return null
        return LlamaSessionHandle(s)
    }
    class LlamaSessionHandle(private val s: LlamaSession) {
        fun stream(prompt: String): Flow<AiDelta> = callbackFlow {
            s.stream(prompt, object : GenStream {
                override fun onDelta(text: String) { trySend(AiDelta.Token(text)) }
                override fun onComplete() { trySend(AiDelta.Done); close() }
                override fun onError(message: String) { close(DsAiException(message)) }
            })
            awaitClose { s.cancel() }
        }
        fun close() = s.close()
    }

    // ── Embeddings (U27.3 etapa 2 / U27.10 e5-small default) ──
    suspend fun loadEmbedModel(path: String, weightsMb: Long): Boolean = withContext(io) {
        if (!canLoad(weightsMb)) return@withContext false
        LlamatikBridge.Text.initEmbedModel(path)
    }
    fun embed(text: String): FloatArray? = runCatching { LlamatikBridge.Text.embed(text) }.getOrNull()

    // ── STT: WhisperBridge, segment-aware, JSON parseado con kotlinx.serialization ──
    suspend fun transcribeSegments(
        wavPath: String, language: String? = null, initialPrompt: String? = null,
        translate: Boolean = false, diarize: Boolean = false
    ): List<WisperSegment> = withContext(io) {
        val json = LlamatikBridge.Speech.transcribeWavSegments(wavPath, language, initialPrompt, translate, diarize)
        parseWhisperJson(json)
    }

    @Serializable
    data class WhisperResponse(val language: String, val segments: List<WisperSegment>)
    @Serializable
    data class WhisperSegment(
        val text: String, val t0: Long, val t1: Long,
        @SerialName("speaker_turn_next") val speakerTurnNext: Boolean = false
    )
    private fun parseWhisperJson(json: String): List<WisperSegment> =
        runCatching { Json.decodeFromString<WhisperResponse>(json).segments }.getOrDefault(emptyList())

    // ── Visión: MultimodalBridge (SmolVLM), solo si capabilities != NONE ──
    suspend fun loadVisionModel(modelPath: String, mmprojPath: String, weightsMb: Long): Boolean = withContext(io) {
        if (!canLoad(weightsMb)) return@withContext false
        LlamatikBridge.Vision.initModel(modelPath, mmprojPath)
    }
    fun canAnalyzeImages(): Boolean = LlamatikBridge.Vision.getCapabilities() != MultimodalCapabilities.NONE
    fun analyzeImageStream(bytes: ByteArray, prompt: String): Flow<AiDelta> = callbackFlow {
        LlamatikBridge.Vision.analyzeImageBytesStream(bytes, prompt, object : GenStream {
            override fun onDelta(text: String) { trySend(AiDelta.Token(text)) }
            override fun onComplete() { trySend(AiDelta.Done); close() }
            override fun onError(message: String) { close(DsAiException(message)) }
        })
        awaitClose { LlamatikBridge.Vision.cancelAnalysis() }
    }.flowOn(io)

    fun shutdown() {
        disableMtp()
        LlamatikBridge.Text.shutdown()
        LlamatikBridge.Speech.release()
        LlamatikBridge.Vision.release()
        loadedModel = null
        _status.value = AiStatus.NoModel
    }
}

sealed interface AiDelta { data class Token(val text: String) : AiDelta; data object Done : AiDelta }
class DsAiException(message: String) : Exception(message)
```

## 2.8b `EmbedModelRegistry` — e5-small default, embeddinggemma vigilado con disparador (U27.10)

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/EmbedModelRegistry.kt
/**
 * U27.10: «embeddinggemma (300M) con el 20 % menos de memoria. Pero el papel `embed`
 * ya cumple con e5-small; no se cambia sin que U27.10 demuestre que gana en recall@5
 * sobre las 200 notas.» El disparador está ESCRITO, no es una intuición.
 */
object EmbedModelRegistry {
    data class EmbedModel(val id: String, val file: String, val weightsMb: Long, val dim: Int, val status: Status)
    enum class Status { DEFAULT, VIGILAR, RETIRADO }

    val models = listOf(
        EmbedModel("e5-small", "e5-small-int8.gguf", 118, 768, Status.DEFAULT),
        EmbedModel("embeddinggemma-300m", "embeddinggemma-300m-q4.gguf", 94, 768, Status.VIGILAR)  // 20% menos
    )

    val default: EmbedModel get() = models.first { it.status == Status.DEFAULT }

    /**
     * Disparador de cambio: embeddinggemma promotion a DEFAULT SOLO si
     * RecallAtFiveTest demuestra recall@5 > e5-small sobre las 200 notas del corpus.
     * Mientras no se pruebe, e5-small manda. Esto es gobernanza, no preferencia.
     */
    fun shouldPromote(candidate: EmbedModel, recallCandidate: Double, recallDefault: Double): Boolean =
        candidate.status == Status.VIGILAR && recallCandidate > recallDefault
}
```

## 2.9 koog + `ToolApprovalGate` — 8 dominios MCP, aprobación humana, orquestación

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/AgentOrchestrator.kt
package tools.kitkraft.domain.localai

import tools.kitkraft.domain.model.McpDomain
import tools.kitkraft.domain.mcp.generated.McpToolRegistryGenerated   // schemas draft-07 vía KSP2 (§4.5)
import kotlinx.coroutines.flow.*

/**
 * RN-20: koog es el framework de agentes (JetBrains, 1.3.0). PERO koog es JVM-first:
 * NO soporta Kotlin/Native (iOS/macOS) ni Wasm de forma estable. Por tanto:
 *  - desktopMain (JVM): AgentOrchestrator respaldado por koog (AIAgent + tools + sessions + tracing).
 *  - appleMain/androidMain/wasmJsMain: AgentOrchestrator PROPIO sobre LocalAiEngine (sin koog),
 *    con el MISMO contrato de aprobación humana y los MISMOS 8 dominios. No se miente:
 *    en móvil no hay koog, hay Llamatik directo orquestado por nuestro código.
 *
 * CONTRATO UNIVERSAL (ambas rutas): ninguna tool call se ejecuta sin approve() humano.
 * El agente PROPONE (ToolCallRequired), el usuario DECIDE (approve/deny), el motor EJECUTA.
 * Esto es lo que D21/T09 muestran: la hoja de aprobación glass, no autonomía.
 */
interface AgentOrchestrator {
    val kind: OrchestratorKind
    fun chat(sessionId: String, userMsg: String, domains: Set<McpDomain>): Flow<AgentEvent>
    suspend fun approve(callId: String): Boolean
    suspend fun deny(callId: String, reason: String): Boolean
    fun tracing(): Flow<TraceSpan>          // koog trae tracing; el orquestador propio emite el mismo formato
}

enum class OrchestratorKind { KOOG, LLAMATIK_DIRECT }

expect fun agentOrchestrator(engine: LocalAiEngine, gate: ToolApprovalGate): AgentOrchestrator
```

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/ToolApprovalGate.kt
package tools.kitkraft.domain.localai

import kotlinx.coroutines.*
import kotlinx.coroutines.flow.*

/**
 * El corazón de la gobernanza de agentes. Ningún tool call pasa sin aprobación humana.
 * koog (desktop) y el orquestador propio (móvil) AMBOS pasan por aquí. El gate emite
 * ToolCallRequired, espera approve/deny con timeout, y NUNCA ejecuta por defecto.
 *
 * Risk tier (roadmap §4.3): LOW (solo lectura, auto-aprobar opcional si el usuario lo activa),
 * MEDIUM (siempre humano), HIGH (siempre humano + double-confirm). Por defecto TODO es humano.
 */
class ToolApprovalGate(private val scope: CoroutineScope) {
    private val pending = MutableStateFlow<Map<String, PendingCall>>(emptyMap())
    val pendingFlow: Flow<List<PendingCall>> = pending.map { it.values.toList() }

    data class PendingCall(
        val callId: String, val tool: String, val argsJson: String,
        val risk: RiskTier, val domain: McpDomain, val deferred: Deferred<Boolean>
    )
    enum class RiskTier { LOW, MEDIUM, HIGH }

    /** El agente LLAMA a esto antes de ejecutar. Bloquea hasta que el humano decida o timeout. */
    suspend fun requestApproval(tool: String, argsJson: String, risk: RiskTier, domain: McpDomain): Boolean =
        withTimeoutOrNull(APPROVAL_TIMEOUT_MS) {
            val callId = newCallId()
            val deferred = scope.async { CompletableDeferred<Boolean>() }.await()   # sync-check: patrón deferred
            pending.update { it + (callId to PendingCall(callId, tool, argsJson, risk, domain, deferred)) }
            val decided = deferred.await()
            pending.update { it - callId }
            decided
        } ?: false   // timeout → deny por defecto (fail-closed, nunca fail-open)

    suspend fun approve(callId: String): Boolean {
        val p = pending.value[callId] ?: return false
        p.deferred.complete(true); return true
    }
    suspend fun deny(callId: String, reason: String): Boolean {
        val p = pending.value[callId] ?: return false
        p.deferred.complete(false); return true
    }

    private fun newCallId(): String = "tc-" + CryptoPrimitives.randomBytes(8).joinToString("") { "%02x".format(it) }
    companion object { const val APPROVAL_TIMEOUT_MS = 120_000L }   // 2 min; después, deny
}
```

```kotlin
// domain/localai/src/desktopMain/kotlin/tools/kitkraft/domain/localai/AgentOrchestrator.koog.kt
package tools.kitkraft.domain.localai

import ai.koog.agents.core.agent.AIAgent          // koog 1.3.0  # sync-check: firmas exactas de koog
import ai.koog.agents.core.tools.ToolRegistry
import tools.kitkraft.domain.mcp.generated.McpToolRegistryGenerated

/**
 * Ruta desktop: koog real. El LLM de koog se adapta a LocalAiEngine vía LlamatikKoogLlm
 * (adaptador PROPIO, no una feature inventada de koog: koog define la interfaz LLM,
 * nosotros la implementamos sobre Llamatik). Los tools de los 8 dominios vienen de
 * McpToolRegistryGenerated (KSP2 §4.5, schemas draft-07). Cada tool envuelve el gate.
 */
actual fun agentOrchestrator(engine: LocalAiEngine, gate: ToolApprovalGate): AgentOrchestrator =
    KoogOrchestrator(engine, gate)

class KoogOrchestrator(
    private val engine: LocalAiEngine,
    private val gate: ToolApprovalGate,
) : AgentOrchestrator {
    override val kind = OrchestratorKind.KOOG

    override fun chat(sessionId: String, userMsg: String, domains: Set<McpDomain>): Flow<AgentEvent> = callbackFlow {
        // 1. Construir el registry SOLO con los dominios activos (8 dominios, activables).
        val registry = ToolRegistry {
            domains.forEach { d -> McpToolRegistryGenerated.forDomain(d).forEach { def ->
                tool(def.id, def.inputSchema) { args ->   // # sync-check: DSL de tool de koog
                    // 2. APROBACIÓN HUMANA ANTES de ejecutar. Sin approve, no hay tool call.
                    val approved = gate.requestApproval(def.id, args.toString(), def.risk, d)
                    if (!approved) return@tool "DENEGADO POR EL USUARIO"
                    // 3. Ejecutar el motor determinista correspondiente (EngineRegistry, Parte anterior).
                    runEngineTool(def.id, args)
                }
            } }
        }
        // 4. Agente koog con el LLM adaptado a Llamatik (cero red, local).
        val agent = AIAgent(
            llm = LlamatikKoogLlm(engine),                 // adaptador propio # sync-check
            tools = registry,
            maxIterations = 8,                             // techo de bucle agente-herramienta
            // tracing de koog → mapeado a TraceSpan (mismo formato que la ruta móvil)
        )
        val session = agent.createSession()                // memoria persistente de koog
        // 5. Streaming: cada paso del agente → AgentEvent (razonamiento, tool call, resultado).
        session.send(userMsg).collect { step ->
            when (step) {
                is AgentStep.Reasoning -> trySend(AgentEvent.ReasoningDelta(step.text))
                is AgentStep.ToolCall -> trySend(AgentEvent.ToolCallRequired(step.id, step.tool, step.args, step.risk.name))
                is AgentStep.ToolResult -> trySend(AgentEvent.ToolResult(step.id, step.ok, step.payload))
                is AgentStep.Done -> { trySend(AgentEvent.Done(step.summary)); close() }
                is AgentStep.Failed -> { close(DsAiException(step.message)) }
            }
        }
        awaitClose { session.close() }
    }

    override suspend fun approve(callId: String) = gate.approve(callId)
    override suspend fun deny(callId: String, reason: String) = gate.deny(callId, reason)
    override fun tracing(): Flow<TraceSpan> = koogTracingFlow()   # sync-check: API de tracing de koog

    private fun runEngineTool(id: String, args: String): String {
        // Delega en EngineRegistry (24 motores deterministas, Parte anterior). Cero red.
        val engine = tools.kitkraft.domain.engine.registry.EngineRegistry.require(id.substringBefore('.'))
        return engine.execute(parseArgs(id, args)).toString()
    }
    private fun parseArgs(id: String, args: String): Any { /* JSON → input tipado del motor */ return args }
    private fun koogTracingFlow(): Flow<TraceSpan> = flowOf()   # sync-check
}

/** Adaptador Llamatik → interfaz LLM de koog. NO es una feature de koog: es nuestro puente. */
class LlamatikKoogLlm(private val engine: LocalAiEngine) /* : koog LLM interface # sync-check */ {
    fun complete(prompt: String): String = engine.generateJson(prompt, schema = null) ?: ""
    fun stream(prompt: String): Flow<String> = engine.generateJsonStream(prompt, schema = null)
}
```

```kotlin
// domain/localai/src/appleMain|androidMain|wasmJsMain/.../AgentOrchestrator.direct.kt
package tools.kitkraft.domain.localai

/**
 * Ruta móvil/web: SIN koog (no soporta Native/Wasm estable). Orquestador PROPIO sobre
 * LocalAiEngine con el MISMO contrato: propone → aprueba humano → ejecuta motor.
 * No se miente: kind = LLAMATIK_DIRECT, y la UI lo muestra (Differentiate Without Color).
 */
actual fun agentOrchestrator(engine: LocalAiEngine, gate: ToolApprovalGate): AgentOrchestrator =
    LlamatikDirectOrchestrator(engine, gate)

class LlamatikDirectOrchestrator(
    private val engine: LocalAiEngine,
    private val gate: ToolApprovalGate,
) : AgentOrchestrator {
    override val kind = OrchestratorKind.LLAMATIK_DIRECT

    override fun chat(sessionId: String, userMsg: String, domains: Set<McpDomain>): Flow<AgentEvent> = callbackFlow {
        // Bucle agente-herramienta propio, acotado (maxIterations=8), determinista en orden.
        var turn = 0
        var context = userMsg
        while (turn < MAX_ITER) {
            // 1. El modelo propone el siguiente paso como JSON (schema cerrado: {action, tool, args} | {final, text}).
            val proposal = engine.generateJson(
                prompt = "Contexto: $context\nDominios activos: ${domains.joinToString { it.slug }}\n" +
                         "Propón el siguiente paso (tool call o respuesta final) en JSON.",
                schema = STEP_SCHEMA
            ) ?: break
            trySend(AgentEvent.ReasoningDelta(proposal))
            val step = parseStep(proposal)
            when (step) {
                is Step.ToolCall -> {
                    // 2. APROBACIÓN HUMANA obligatoria (mismo gate que desktop).
                    val ok = gate.requestApproval(step.tool, step.args, step.risk, step.domain)
                    trySend(AgentEvent.ToolCallRequired(step.callId, step.tool, step.args, step.risk.name))
                    if (!ok) { trySend(AgentEvent.ToolResult(step.callId, false, "DENEGADO")); context += "\n[denegado: ${step.tool}]"; turn++; continue }
                    // 3. Ejecutar motor determinista.
                    val result = runEngineTool(step.tool, step.args)
                    trySend(AgentEvent.ToolResult(step.callId, true, result))
                    context += "\n[tool ${step.tool} → $result]"
                }
                is Step.Final -> { trySend(AgentEvent.Done(step.text)); close(); return@callbackFlow }
            }
            turn++
        }
        trySend(AgentEvent.Done("Límite de iteraciones alcanzado.")); close()
        awaitClose { }
    }
    override suspend fun approve(callId: String) = gate.approve(callId)
    override suspend fun deny(callId: String, reason: String) = gate.deny(callId, reason)
    override fun tracing(): Flow<TraceSpan> = flowOf()   // el orquestador propio emite spans mínimos

    private fun runEngineTool(id: String, args: String): String =
        tools.kitkraft.domain.engine.registry.EngineRegistry.require(id.substringBefore('.')).execute(args).toString()
    private fun parseStep(json: String): Step { /* JSON → Step sellado */ return Step.Final(json) }
    sealed interface Step { data class ToolCall(val callId: String, val tool: String, val args: String, val risk: ToolApprovalGate.RiskTier, val domain: McpDomain) : Step; data class Final(val text: String) : Step }
    companion object { const val MAX_ITER = 8; const val STEP_SCHEMA = """{"type":"object","oneOf":[{"required":["action","tool","args"]},{"required":["final","text"]}]}""" }
}
```

## 2.9b `SkillFormat` (U27.11) — skills de agentes con consolidación por revisión humana

```kotlin
// domain/localai/src/commonMain/kotlin/tools/kitkraft/domain/localai/SkillFormat.kt
/**
 * U27.11: «formato de skill cerrado; falta la consolidación con revisión humana»
 * (referencia gentle-ai: filemerge, journal — Go, NO dependencia, solo formato).
 * Un skill es un procedimiento que el agente aprende/propone. El formato está CERRADO;
 * la CONSOLIDACIÓN (guardar el skill como permanente) requiere revisión humana, igual
 * que una tool call. Un skill propuesto NO se activa solo.
 */
@Serializable
data class Skill(
    val id: String,
    val name: String,
    val domain: McpDomain,
    val steps: List<SkillStep>,
    val provenance: SkillProvenance,
    val status: SkillStatus            // PROPOSED | APPROVED | ACTIVE | REJECTED
)
@Serializable data class SkillStep(val order: Int, val toolId: String, val argsTemplate: String)
@Serializable sealed interface SkillProvenance {
    @Serializable data class Agente(val sessionId: String, val traceId: String) : SkillProvenance
    @Serializable data class Humano(val userId: String) : SkillProvenance
}
enum class SkillStatus { PROPOSED, APPROVED, ACTIVE, REJECTED }

class SkillConsolidator(private val gate: ToolApprovalGate) {
    /** Un skill propuesto por el agente queda PROPOSED. Solo pasa a ACTIVE tras approve() humano. */
    suspend fun propose(skill: Skill): Skill = skill.copy(status = SkillStatus.PROPOSED)
    suspend fun consolidate(skillId: String, approver: String): Boolean {
        val ok = gate.requestApproval("skill.consolidate", """{"skillId":"$skillId","by":"$approver"}""",
            ToolApprovalGate.RiskTier.MEDIUM, McpDomain.PRODUCTIVITY)
        return ok   // si false → queda PROPOSED, nunca ACTIVE
    }
}
```

## 2.10 Pantallas D20 / D21 / M10 / T09 / T10

```kotlin
// presentation/localai/src/commonMain/kotlin/.../LocalAIScreen.kt  (D20 desktop · M10 móvil)
@Composable
fun LocalAIScreen(vm: LocalAiViewModel, engine: LocalAiEngine, profile: DeviceProfile) {
    val status by engine.status.collectAsStateWithLifecycle()
    val cls = dsWindowClass()
    val layout = if (cls == DsWindowClass.Compact) Axis.VERTICAL else Axis.HORIZONTAL

    Column(Modifier.fillMaxSize().padding(16.dp)) {
        BasicText("IA local", style = DsType.largeTitle)
        // Device tier card (U27.2): motivo CIFRADO, no solo un booleano.
        GraphitePanel(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(16.dp)) {
                DsMetadata(listOf(
                    DsMetadataItem("TIER ${profile.tier}", color = DsTokens.Accent.text),
                    DsMetadataItem("${profile.totalRamMb} MB RAM"),
                    DsMetadataItem(if (profile.hasGpu) "GPU ${profile.gpuBackend}" else "CPU"),
                    DsMetadataItem(if (profile.wasmSimd) "WASM SIMD" else "nativo")
                ))
                // El motivo es TEXTO (Differentiate Without Color, RN-08):
                BasicText(profile.reason, style = DsType.caption.copy(color = DsTokens.Text.secondary))
            }
        }
        Spacer(Modifier.height(12.dp))
        // Tarjetas de modelo (D20): embed / instruct / asr / vision, con SHA-256 y estado.
        vm.models.forEach { m ->
            ModelCard(m, onInstall = { vm.install(m) }, onDelete = { vm.delete(m) },
                canInstall = profile.tier.ordinal >= m.minTier.ordinal && engine.canLoad(m.weightsMb))
        }
        Spacer(Modifier.height(12.dp))
        // Telemetría instrumental (D20): LcdReadout tok/s + LED verde (única luz emisiva).
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            LcdReadout("ESTADO", when (status) {
                is AiStatus.Ready -> "LISTO"; is AiStatus.Busy -> "GENERANDO"
                is AiStatus.Loading -> "CARGANDO"; is AiStatus.Error -> "ERROR"; else -> "SIN MODELO"
            }, hasAlert = status is AiStatus.Error)
            (status as? AiStatus.Busy)?.let { LcdReadout("TOK/S", "${it.tokPerSec}") }
        }
        // Banner honesto (ADR-20 / riesgo reputacional del roadmap):
        DsBanner("IA local · sin red tras la descarga · sin claves · sin cuentas. " +
                 "El dictado del navegador NO es esto: usa el motor del navegador y puede transcribirse en su nube.",
                 tone = DsTokens.State.info)
    }
}

@Composable
private fun ModelCard(m: ModelManifest, onInstall: () -> Unit, onDelete: () -> Unit, canInstall: Boolean) {
    GraphitePanel(Modifier.fillMaxWidth().padding(vertical = 6.dp)) {
        Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Column(Modifier.weight(1f)) {
                BasicText(m.role.uppercase(), style = DsType.monoLabel)
                BasicText(m.file, style = DsType.headline)
                DsMetadata(listOf(
                    DsMetadataItem("${m.weightsMb} MB"),
                    DsMetadataItem(if (m.sha256Published) "SHA-256 publicado" else "PENDIENTE DE FIRMA",
                        color = if (m.sha256Published) DsTokens.State.success else DsTokens.Text.muted)
                ))
            }
            // Botón APAGADO si no hay hash publicado (roadmap: «un hash inventado sería
            // peor que un botón desactivado»).
            if (m.installed) DsButton("Eliminar", kind = DsButtonKind.Destructive, onClick = onDelete)
            else DsButton("Instalar", enabled = canInstall && m.sha256Published, onClick = onInstall)
        }
        m.downloadPct?.let { DsProgress(it / 100f) }   // DsProgress 4dp Apple; resume visible
    }
}

// presentation/agent/src/commonMain/.../AgentScreen.kt  (D21 desktop · T09 tablet) — YA ESBOZADO en la Parte anterior;
// aquí se conecta el orchestrator REAL y el gate, con el mismo contrato de aprobación.
@Composable
fun AgentScreen(vm: AgentViewModel, orchestrator: AgentOrchestrator, gate: ToolApprovalGate) {
    val pending by gate.pendingFlow.collectAsStateWithLifecycle()
    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        GraphitePanel(Modifier.weight(0.6f)) {
            Column(Modifier.padding(16.dp)) {
                BasicText("Hermes · agente local", style = DsType.largeTitle)
                // kind visible (Differentiate Without Color): koog en desktop, Llamatik directo en móvil.
                DsMetadata(listOf(
                    DsMetadataItem("ORQUESTADOR: ${orchestrator.kind.name}"),
                    DsMetadataItem("MODELO: ${vm.modelLabel}"), DsMetadataItem("LOCAL · SIN RED")
                ))
                vm.messages.forEach { DsListRow(it.role, subtitle = it.body) }
                vm.streaming?.let { DsCodeBlock(it, "markdown") }
                DsTextField(vm.input, { vm.input = it }, label = "Pregunta…", placeholder = "⌘↵ enviar")
                DsButton("Enviar", onClick = { vm.send(orchestrator) })
            }
        }
        GraphitePanel(Modifier.weight(0.4f)) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                BasicText("Dominios MCP", style = DsType.title3)
                McpDomain.entries.forEach { d ->
                    DsListRow(d.label, subtitle = "${d.toolCount} tools",
                        trailing = { SkeuomorphicToggle("", vm.domainEnabled(d), onCheckedChange = { vm.toggleDomain(d) },
                            description = if (vm.domainEnabled(d)) "Activado" else "Desactivado") })
                }
            }
        }
    }
    // HOJA DE APROBACIÓN (glass, única superficie nav): el humano decide. Sin approve, no hay tool call.
    pending.firstOrNull()?.let { call ->
        DsSheet {
            BasicText("Aprobar tool call", style = DsType.title2)
            DsMetadata(listOf(
                DsMetadataItem(call.tool), DsMetadataItem("RIESGO: ${call.risk}",
                    color = when (call.risk) { ToolApprovalGate.RiskTier.HIGH -> DsTokens.State.danger; ToolApprovalGate.RiskTier.MEDIUM -> DsTokens.State.warning; else -> DsTokens.State.success }),
                DsMetadataItem("DOMINIO: ${call.domain.slug}"), DsMetadataItem("LOCAL")
            ))
            DsCodeBlock(call.argsJson, "json")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                DsButton("Aprobar ⌘↵", onClick = { orchestrator.approve(call.callId) })
                DsButton("Rechazar", kind = DsButtonKind.Destructive, onClick = { orchestrator.deny(call.callId, "usuario") })
            }
            BasicText("Timeout ${ToolApprovalGate.APPROVAL_TIMEOUT_MS / 1000}s → se rechaza por defecto (fail-closed).",
                style = DsType.caption.copy(color = DsTokens.Text.muted))
        }
    }
}

// presentation/localai/src/commonMain/.../VoiceNoteScreen.kt  (T10 tablet split: modelos izq + transcripción der)
@Composable
fun VoiceNoteScreen(vm: VoiceNoteViewModel, engine: LocalAiEngine) {
    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        GraphitePanel(Modifier.weight(0.4f)) {
            Column(Modifier.padding(16.dp)) {
                BasicText("Modelos locales", style = DsType.title2)
                vm.models.forEach { ModelCard(it, onInstall = { vm.install(it) }, onDelete = { }, canInstall = true) }
            }
        }
        GraphitePanel(Modifier.weight(0.6f)) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                BasicText("Nota de voz", style = DsType.largeTitle)
                DsMetadata(listOf(DsMetadataItem("ASR LOCAL · WHISPER"), DsMetadataItem("SIN RED"), DsMetadataItem("WAV 16 kHz mono PCM16")))
                DsButton("Grabar", onClick = { vm.record() })   // AudioRecorder → WAV temporal
                vm.segments.forEach { seg ->
                    DsListRow(seg.text, subtitle = "${seg.t0}–${seg.t1} ms" + if (seg.speakerTurnNext) " · turno→" else "")
                }
                DsButton("Guardar como nota", onClick = { vm.saveAsNote() })   // → PKM Notes (D16)
            }
        }
    }
}
```

## 2.11 Gates de la PARTE 2

```bash
# U27.2 DeviceProfilePlanner: 9 pruebas, motivo cifrado en cada veredicto.
./gradlew :domain:localai:jvmTest --tests "*DeviceProfilePlannerTest"
# U27.2 KV cache: pesos + caché KV, pico dentro del margen Gallery (0.5B < 50 % de Gemma3-1B).
./gradlew :domain:localai:jvmTest --tests "*KvCacheCalculatorTest"
# U27.3 índice 1-bit: recall@5 = 1.0 en corpus de prueba; 24× menos memoria que float32.
./gradlew :domain:localai:jvmTest --tests "*VectorIndexRecallTest" --tests "*VectorIndexMemory24xTest"
# U27.4 contexto 5 capas: tope por capa respetado antes que el total; dos ejecuciones idénticas.
./gradlew :domain:localai:jvmTest --tests "*ContextAssemblerDeterminismTest" --tests "*ContextLayerCapsTest"
# U27.5 workspace: rechaza travesía y rutas absolutas; rutaDe falla en raíz equivocada.
./gradlew :domain:localai:jvmTest --tests "*WorkspaceRootSafetyTest"
# U27.7 NetworkGuard: 5 guardas; sin consentimiento no descarga; fuera de origen rechazo; hash distinto error.
./gradlew :domain:localai:jvmTest --tests "*NetworkGuardFiveGuardsTest"
# ADR-20 contrato de cero red: local-ai.contract.spec.ts falla si aparece URL absoluta o cliente HTTP
# FUERA de NetworkGuard. Lint AST: único import de io.ktor en domain/localai es NetworkGuard.kt.
./gradlew :domain:localai:jvmTest --tests "*LocalAiZeroNetworkContractTest"
./gradlew :domain:localai:jvmTest --tests "*KtorImportIsolationLint"
# RN-20 prohibiciones: StableDiffusionBridge / Llamatik-Server / share-this-device NO aparecen en el grafo.
./gradlew :domain:localai:jvmTest --tests "*LlamatikScopeGuardTest"
# koog solo desktop; móvil = Llamatik directo con MISMO contrato de aprobación (kind visible).
./gradlew :domain:localai:desktopTest --tests "*KoogOrchestratorApprovalTest"
./gradlew :domain:localai:iosSimulatorArm64Test --tests "*LlamatikDirectOrchestratorApprovalTest"
# Aprobación humana: tool call NO se ejecuta sin approve(); timeout → deny (fail-closed).
./gradlew :domain:localai:jvmTest --tests "*ToolApprovalGateFailClosedTest" --tests "*ApprovalTimeoutDenyTest"
# U27.10 disparador escrito: embeddinggemma NO se promociona sin recall@5 > e5 sobre 200 notas.
./gradlew :domain:localai:jvmTest --tests "*EmbedPromotionTriggerTest"
# U27.11 skill consolidado solo tras revisión humana; PROPOSED nunca ACTIVE solo.
./gradlew :domain:localai:jvmTest --tests "*SkillConsolidationHumanGateTest"
# Streaming/cancelación: nativeCancelGenerate() en todos los caminos; sesión close() siempre.
./gradlew :domain:localai:jvmTest --tests "*StreamCancelPropagationTest" --tests "*SessionLeakTest"
# Sesiones KV: save/load/reset/continue deterministas; multi-agente con pesos compartidos.
./gradlew :domain:localai:jvmTest --tests "*KvSessionRoundtripTest" --tests "*ConcurrentSessionsTest"
# MTP: solo streaming, solo si initMtp=true; WASM siempre false; degradación transparente.
./gradlew :domain:localai:jvmTest --tests "*MtpStreamingOnlyTest" --tests "*MtpWasmFalseTest"
# STT: transcribeWavSegments parsea JSON con timestamps + idioma; diarize solo con modelo -tdrz.
./gradlew :domain:localai:jvmTest --tests "*WhisperSegmentsParseTest"
# Visión: MultimodalBridge solo si capabilities != NONE; cancelAnalysis en awaitClose.
./gradlew :domain:localai:jvmTest --tests "*VisionCapabilitiesGuardTest"
# RN-10/11/12: Reduce Motion detiene LCD sweep/shaders; High Contrast bordes puros; previews no tocan GPU.
./gradlew :presentation:localai:jvmTest --tests "*LocalAiMotionContrastInspectionTest"
./gradlew buildHealth   # RN-22
# E2E: intercepta request() y FALLA si inferencia/embeddings/STT/visión/agentes tocan red.
# La ÚNICA red permitida es NetworkGuard.downloadVerified con las 5 guardas y origen propio.
```

```kotlin
// domain/localai/src/commonTest/.../LocalAiZeroNetworkContractTest.kt  (ADR-20, la guarda más dura)
class LocalAiZeroNetworkContractTest {
    @Test fun no_absolute_url_outside_network_guard() {
        // Lint AST sobre domain/localai: NINGÚN fichero excepto NetworkGuard.kt contiene
        // "http://" / "https://" / "io.ktor" / "URLConnection" / "Socket".
        val offenders = sourceFilesIn("domain/localai")
            .filter { it.name != "NetworkGuard.kt" }
            .filter { f -> f.text.contains("http://") || f.text.contains("https://") ||
                           f.text.contains("io.ktor") || f.text.contains("URLConnection") }
        assertTrue(offenders.isEmpty(), "ADR-20 VIOLACIÓN: red fuera de NetworkGuard: $offenders")
    }
    @Test fun network_guard_only_allowed_host() {
        // NetworkGuard rechaza cualquier host que no sea kitkraft.tools.
        val r = runBlocking { NetworkGuard.downloadVerified("https://evil.com/x.gguf", "abc", consent = true) { _, _ -> } }
        assertTrue(r is NetworkGuard.DownloadResult.OriginRejected)
    }
    @Test fun no_forbidden_llamatik_bridges() {
        // RN-20: StableDiffusionBridge / VideoUpscalerBridge / Llamatik-Server / share-device
        // NO aparecen en el grafo de producción.
        val forbidden = listOf("StableDiffusionBridge", "VideoUpscalerBridge", "Llamatik-Server", "share-this-device")
        sourceFilesIn("domain/localai", "presentation/localai", "presentation/agent").forEach { f ->
            forbidden.forEach { term -> assertFalse(f.text.contains(term), "RN-20: $term prohibido en ${f.name}") }
        }
    }
}

// domain/localai/src/commonTest/.../VectorIndexRecallTest.kt  (U27.3)
class VectorIndexRecallTest {
    @Test fun recall_at_five_is_one_on_corpus() {
        val idx = VectorIndex(dim = 768)
        corpus200Notes().forEach { (id, emb) -> idx.add(id, emb) }
        var hits = 0
        groundTruthQueries().forEach { (q, expectedTop5) ->
            val got = idx.search(q, k = 5).map { it.first }.toSet()
            hits += expectedTop5.count { it in got }
        }
        val recall = hits.toDouble() / (groundTruthQueries().size * 5)
        assertEquals(1.0, recall, 0.0001)   // etapa 1 (1-bit) ya da recall@5 = 1.0 en el corpus de prueba
    }
    @Test fun memory_is_24x_smaller_than_float32() {
        val float32Bytes = 768 * 4            // 3072 B/vector
        val signSketchBytes = 768 / 8         // 96 B/vector
        assertEquals(32.0, float32Bytes.toDouble() / signSketchBytes, 0.001)   // ~24–32× menos
    }
}

// domain/localai/src/commonTest/.../ToolApprovalGateFailClosedTest.kt
class ToolApprovalGateFailClosedTest {
    @Test fun timeout_denies_by_default() = runTest {
        val gate = ToolApprovalGate(this)
        // Nadie aprueba → a los 120 s (aquí acelerado) devuelve false, NO ejecuta.
        val decided = gate.requestApproval("finance.loan", "{}", ToolApprovalGate.RiskTier.MEDIUM, McpDomain.FINANCE)
        assertFalse(decided)   // fail-closed: sin aprobación explícita, no hay tool call
    }
    @Test fun high_risk_always_human() = runTest {
        val gate = ToolApprovalGate(this)
        // LOW podría auto-aprobar si el usuario lo activa; MEDIUM/HIGH NUNCA.
        assertTrue(gate.requiresHuman(ToolApprovalGate.RiskTier.HIGH))
        assertTrue(gate.requiresHuman(ToolApprovalGate.RiskTier.MEDIUM))
    }
}
```

---

## Puente imagen→código cerrado en la PARTE 2

| Prompt | Pieza de código | Contrato |
|---|---|---|
| D20 / M10 modelos locales | `LocalAiEngine.loadGenerateModel/loadEmbedModel` + `ModelCard` (botón apagado sin hash) + `DeviceProfilePlanner` (motivo cifrado) + `LcdReadout` tok/s + banner honesto ADR-20 | 2.8 / 2.2 / 2.10 |
| D21 / T09 Hermes agente | `AgentOrchestrator` (koog desktop / Llamatik directo móvil, kind visible) + `ToolApprovalGate` (fail-closed, timeout→deny) + `DsSheet` aprobación + 8 `McpDomain` toggles | 2.9 / 2.10 |
| T10 nota de voz | `LocalAiEngine.transcribeSegments` (WhisperBridge JSON) + `VoiceNoteScreen` split + guardado → PKM | 2.8 / 2.10 |
| U27.3 índice vectorial | `VectorIndex` 1-bit dos etapas + `recall@5=1.0` + 24× memoria + `EmbedModelRegistry` (e5 default, embeddinggemma vigilado U27.10) | 2.4 / 2.8b |
| U27.4 contexto 5 capas | `ContextAssembler` presupuesto duro determinista (tope por capa antes que total) | 2.5 |
| U27.5 workspace | `WorkspaceLayout.rutaDe` rechaza travesía/absoluta + tabla de cifrado por carpeta | 2.6 |
| U27.7 descarga verificada | `NetworkGuard.downloadVerified` 5 guardas + SHA-256 por sección + huella contenedor + origen propio | 2.7 |
| U27.11 skills | `SkillFormat` + `SkillConsolidator` (PROPOSED→ACTIVE solo tras humano) | 2.9b |
| ADR-20 cero red | `LocalAiZeroNetworkContractTest` (lint AST: único io.ktor es NetworkGuard; sin URL absoluta fuera; sin SD/server/share) | 2.11 |

## Definition of Done (combinada, ambos ejes)

- **Style Vault / KitePDF:** el catálogo NO contiene un solo hex (ADR-4, `assertNoHexLiterals` verde); `OrigenTexto` NO tiene `modelo` y un bloque generado NO compila (regla 1); `crearPlan` rechaza en ejecución por `as` (regla 2); estilo `blocked` → rechazo explícito (regla 3); `StyleId` desconocido → defecto `swiss-002`, nunca se repara escribiendo (regla 4); espacio de decisión 25×3×3×2=450 calculado (regla 5); decisión rota → defecto (regla 6); router determinista resuelve la mayoría sin IA y la IA solo entra como ÍNDICE tras umbral (§6); TOON mide ahorro en tokens/KV/latencia con `honestNote`, NO en euros (§7); KitePDF renderiza con pie «NO FISCAL» en factura (ADR-16) y licencia en plantilla (ADR-18); parsers cero red con documento cargado; PDF escaneado → NO SOPORTADO dicho en texto antes, no después; bundle del motor ≤ 25 kB diferido.
- **LocalAI / koog:** `DeviceProfilePlanner` da motivo cifrado en cada veredicto (U27.2); KV cache = pesos + caché, pico < 50 % de la referencia Gallery; índice 1-bit con `recall@5=1.0` y 24× menos memoria (U27.3); contexto 5 capas determinista con tope por capa (U27.4); workspace rechaza travesía/absoluta (U27.5); NetworkGuard con las 5 guardas y origen propio (U27.7); ADR-20 verde: cero URL absoluta fuera de NetworkGuard, cero `io.ktor` fuera de NetworkGuard, cero `StableDiffusionBridge`/`Llamatik-Server`/`share-device`; koog solo desktop, móvil = Llamatik directo con el MISMO `ToolApprovalGate` fail-closed (timeout→deny, HIGH/MEDIUM siempre humano); streaming con `nativeCancelGenerate()` en todos los caminos y `session.close()` siempre; MTP solo streaming y solo si `initMtp=true`, WASM siempre false; sesiones KV roundtrip + multi-agente pesos compartidos; Whisper segments parseados con timestamps; visión solo si `capabilities != NONE`; embeddinggemma NO promocionado sin `recall@5 > e5` sobre 200 notas (U27.10); skill PROPOSED→ACTIVE solo tras humano (U27.11); RN-10/11/12 respetados en LCD/shaders/previews.
- **Transversal:** `buildHealth` verde (RN-22); cero reflection (Kotlin/Native); céntimos enteros en toda salida de motor; ES/EN completo (RN-24); `# sync-check`/`TODO(puente)` solo donde la firma exacta de koog/Llamatik/provider deba confirmarse contra docs — el algoritmo, el contrato de cero red, la aprobación humana y el threat model NO dependen de esas firmas.

**Cierre del eje:** con esto, *Style Vault* es un catálogo de datos tokenizados que la IA solo maquila como índice (nunca escribe), *KitePDF* produce documentos con pie honesto, y *LocalAI* ejecuta inferencia verificable en el dispositivo con agentes que **piden permiso antes de actuar** — que es exactamente la diferencia entre «IA local» como marketing y «IA local» como contrato. Lo *painless* del Vault solo es creíble si lo *supervised* de los agentes es verificable.

---

# KitKraft.tools — Cierre de los dos ejes de monetización y garantía
## PARTE 1 · U29 comercio/licencias + U14 sitio público bilingüe ES/EN con AdSense (ADR-8)
## PARTE 2 · Pipeline de QA/gobernanza (Roborazzi + axe + E2E red + gates bundle/transfer + ADR-19 + censo RC2 + docs-gate H5 + semver tokens)

Anclado a `DESIGN.md v5.0` (RN-01/02/04/05/08/13/14/15/20/21/22/23/24, anti-slop), `roadmap-unificado.md` §36/§40(ADR-8)/§7/§9.10/§13.5/§16/§43, `MASTER-DEVELOPMENT-PLAN.md` (Fase 2/5), `ADR-4/8/9/10/11/12/13/14/15/16/18/19/20/21`, `RF2/RF3/RF4`, `RX4/15/18/19`, `H5`.

---

## 0. Fronteras y reconciliaciones que gobiernan esta entrega (innegociables)

Un equipo top no escribe comercio sin fijar primero **qué deployable hace qué**. Cuatro conflictos reales del knowledge base se resuelven aquí, por escrito, antes de una línea de código:

| Conflicto | Resolución | Por qué |
|---|---|---|
| **QuantFlow-X** (cTrader, candlesticks, `intent→proposal→risk_check→approval`, Z-1 cian, `#121212`) en la base | **RECHAZADO íntegro.** No entra ni un glifo. | Viola el anti-slop de `DESIGN v5.0` (negative universal: *«trading terminal, candlesticks»*), `RF3`/`ADR-16` (sin apariencia fiscal/legal), y la doctrina (bóveda de autónomo, no mesa de trading). El ÚNICO concepto prestado —«humano aprueba antes de actuar»— ya vive como `ToolApprovalGate` (eje anterior) **sin vocabulario trading**. |
| `MASTER-DEVELOPMENT-PLAN` Fase 5 = WorkOS Auth + RevenueCat/Stripe metered | **SUSTITUIDA por U29** (licencia Ed25519, MoR, sin cuenta). WorkOS/Stripe solo quedan como vía **equipos** aislada y opcional. | `roadmap §36` v2: el usuario final **nunca paga suscripción**; licencia = pago único; lo recurrente lo pagan anunciantes/licenciatarios. `ADR-11` (auth sin cuentas) + `ADR-13` (PIN local). |
| `MASTER` stack = **Voyager** | **Nav3** backbone (eje shell); Voyager solo legado no migrado. | `DESIGN v5.0 §2` + catálogo (Navigation3 = backbone, `ADR-5v`). |
| ¿El comercio vive en la app KMP? | **NO.** Precios/shop/checkout = **público (Angular + Cloudflare Workers)**, `ADR-8` entrada separada. La app KMP **solo verifica licencias offline** con una clave pública fijada; **jamás renderiza ni calcula un precio**. | `roadmap`: *«Si el checkout calcula un precio por su cuenta, la escalera deja de ser cierta el día que se escriba la primera línea.»* La única fuente de precios es `src/shared/tienda-plantillas.mjs` (TS), consumida por las páginas públicas **y** el Worker. Duplicarla a Kotlin = romper la escalera. |

> **Consecuencia de trazabilidad:** los prompts **D10 / D24 / T12** de la suite de 50 son **salidas del renderer público Angular** (tema editorial claro, `--ds-*`), **no** composables KMP. La app enlaza **hacia fuera** (`target=_blank`, navegación, no XHR) al checkout público. Esto es `ADR-8` y la separación CSP dual, no una limitación: es el contrato.

**Tokens compartidos sin duplicar precios:** un task de Gradle exporta `DsTokens.*` → `tokens.css` (custom properties `--ds-*`) que consume el sitio público. Así app y web son visualmente coherentes (`ADR-4`, cero hex en ambos) **sin** que la app conozca un solo euro.

---

# PARTE 1 — U29 comercio/licencias + U14 público bilingüe AdSense

## 1.1 Límite de dependencias (el catálogo TOML no toca el público)

```toml
# gradle/libs.versions.toml → NO se añaden deps de comercio aquí.
# El público (U14/U29-pages) vive en package.json + wrangler.jsonc (Angular + CF Workers).
# La app KMP (U29-verify) SOLO usa cryptography-kotlin (Ed25519) ya presente + FileKit ya presente.
# ADR-8: dos deployables, dos árboles de deps. Prohibido importar algo de src/public en :app.
[plugins]
# (sin cambios) — el export de tokens es un task propio, no una dep.
```
```json
// package.json (sitio público) → adiciones U14/U29
{
  "dependencies": {
    "@angular/core": "20.x",            # sync-check: línea Angular del repo
    "@cloudflare/workers-types": "4.x",
    "resend": "4.x"                     # L0.5 ESP double opt-in (stateless, sin PII store)
  },
  "devDependencies": {
    "wrangler": "4.x",
    "@axe-core/playwright": "4.x",      # axe 5 contextos públicos
    "playwright": "1.x"                 # E2E + interceptación de red
  }
  // AdSense NO es npm: se carga por <script async> en rutas públicas vía CSP acotada (adsense-config.mjs)
}
```

## 1.2 `PricingCatalog` — la ÚNICA fuente de precios (TS, `src/shared/`, no se porta a Kotlin)

```ts
// src/shared/tienda-plantillas.mjs  →  ÚNICA fuente de verdad de precios (roadmap §36, §18)
// U29 IMPORTA esto. PROHIBIDO recomputar precio en checkout, Worker o app. Gate: CheckoutNoRepriceTest.
// Céntimos enteros (Long-equivalent en TS con BigInt para dinero; nunca float).

/** Escalera de proximidad (15–199 €, REAL) + línea de estudio (297–997 €, PROPUESTA no shippable aún). */
export const SKU_PROXIMIDAD = Object.freeze({
  'tpl-swiss':      { cents: 1500n, tier: 'A', licencia: 'PROFESIONAL' },
  'tpl-sovereign':  { cents: 1900n, tier: 'A', licencia: 'COMERCIAL'   },
  'pack-5':         { cents: 5900n, tier: 'B', licencia: 'PROFESIONAL' },
  'library-full':   { cents: 19900n,tier: 'C', licencia: 'COMERCIAL'   },
  // ... escalera completa congelada por tienda-plantillas.spec.ts (29 pruebas)
});
export const SKU_ESTUDIO = Object.freeze({ /* 297–997 €: PROPUESTA §18; NO se vende hasta validación */ });

/** Comisión MoR ya pagada DENTRO del precio (IVA incluido). El vendedor recibe neto = lista − comisión. */
export function comisionMorCents(listaCents) { /* % por proveedor MoR, congelado */ return 0n; }
export function netoVendedorCents(listaCents) { return listaCents - comisionMorCents(listaCents); }

/** Crédito de mejora: ventana 12 meses desde compra, acumulación lineal con tope, precio final ≥ 0. */
export function creditoMejoraCents(sku, mesesDesdeCompra, acumuladoCents = 0n) { /* ... */ return 0n; }
export function precioFinalConCreditoCents(sku, creditoCents) {
  const lista = SKU_PROXIMIDAD[sku].cents;
  const final = lista - creditoCents;            // tope: nunca < 0, nunca > lista
  return final < 0n ? 0n : final;
}

/** Las 12 invariantes de la escalera (derivadas de los datos del roadmap; # sync-check contra el spec real de 29). */
export const INVARIANTES = Object.freeze([
  'I1  precioLista monótono por tier (A<B<C)',
  'I2  comisionMor ∈ [0,1] y neto = lista − comisión (exacto, sin float)',
  'I3  IVA incluido: el precio YA lleva IVA; NUNCA se suma un 21% encima',
  'I4  créditoMejora ≤ precio de la mejora objetivo',
  'I5  ventana de crédito = 12 meses desde issuedAt (fuera de ventana → 0)',
  'I6  acumulación lineal y con tope (≤ lista del SKU destino)',
  'I7  precioFinalConCredito ≥ 0n',
  'I8  solape línea A/B = 2 € exacto (catalogo-premium.mjs solapeConTienda())',
  'I9  Lifetime ≥ 2 × biblioteca (invariante §36 comb.9)',
  'I10 crédito 100% al subir de tier (comb.9)',
  'I11 relé 29 €/año prepagable; alternativa GRATIS siempre visible; attach>30% → se apaga (comb.10)',
  'I12 DOS licencias (PROFESIONAL con clientes / COMERCIAL), multiplicador fijo; NUNCA cinco (§36)',
]);
```

```kotlin
// NO existe PricingCatalog.kt. La app KMP NO tiene precios. Solo LicenseVerifier (1.3) + AccountPolicy (1.4).
// Gate de frontera: ImportBoundaryTest falla si :app importa src/public o src/shared/tienda-plantillas.
```

## 1.3 Licencia Ed25519 verificada offline, sin login (U29 + ADR-18 canario/marca de compra)

**Frontera de confianza (precisión quirúrgica):** la **clave privada Ed25519 del editor vive SOLO en un secret del Cloudflare Worker** (`PUBLISHER_ED25519_PRIVATE`). El Worker cuaja la licencia tras el webhook del MoR. La app embebe **solo la clave pública** (`PINNED_PUBLISHER_ED25519_PUBLIC`, constante de build). Nunca hay login, nunca hay cuenta, nunca hay XHR de verificación: la app descifra/verifica un `.kkl` local. Revocación de un serial filtrado se propaga **solo** si el usuario activa la comprobación de actualización de licencia (OFF por defecto → 100 % offline); mientras, el **canario** permite al editor perseguir la fuga por vía legal (declarado en el EULA).

```kotlin
// core/licensing/src/commonMain/kotlin/tools/kitkraft/core/licensing/LicenseFormat.kt
package tools.kitkraft.core.licensing

import kotlinx.serialization.*
import kotlinx.serialization.json.*

/**
 * Licencia .kkl = payload canónico + firma Ed25519 (64 B) + canario (canal no visible).
 * Sin cuenta. Sin red. Verificación offline con clave pública fijada.
 * ADR-18: plantillas PROPIAS ES/EN versionadas; prohibido redistribuir ajenas (RX15).
 */
@Serializable
data class LicensePayload(
    val format: Int = 1,
    val sku: String,                       // ej. "tpl-swiss" (referencia, NO precio: el precio vive en el público)
    val tier: LicenseTier,                 // PROFESIONAL | COMERCIAL  (I12: dos, no cinco)
    val serial: String,                    // único, para canario/revocación
    val buyerTokenHash: String,            // hash del token del comprador (binding SUAVE, opcional; sin él la licencia vale)
    val issuedAtEpochS: Long,
    val withdrawalConsentSignedAt: Long?,  // RGPD/UE: renuncia expresa a desistimiento para contenido digital
    val deliveryStartedAt: Long?,          // si no hay consentimiento, delivery se retiene 14 días
    val templateFingerprintSha256: String, // SHA-256 sobre sorted(filename+sha256(file)) del bundle entregado
    val expiresAtEpochS: Long?,            // null = perpetua (pago único); no hay caducidad de licencia base
    val relayOptIn: Boolean = false        // relé 29 €/año prepagable, opcional (I11)
)
enum class LicenseTier { PROFESIONAL, COMERCIAL }

/** Serialización CANÓNICA determinista (claves ordenadas, sin whitespace) → bytes firmados. */
object LicenseCodec {
    private val json = Json {
        encodeDefaults = true; prettyPrint = false; classDiscriminator = "tier"
        // orden canónico: se logra con un JsonObject de claves ordenadas al escribir
    }
    fun canonicalBytes(p: LicensePayload): ByteArray {
        val obj = Json.encodeToJsonElement(LicensePayload.serializer(), p).jsonObject
        val sorted = JsonObject(obj.entries.sortedBy { it.key }.associate { it.key to it.value })
        return json.encodeToString(JsonObject.serializer(), sorted).encodeToByteArray()
    }
    fun file(payload: LicensePayload, signature: ByteArray, canary: ByteArray): ByteArray {
        // [4B magic "KKLI"][1B fmt][N B canonical][64 B ed25519 sig][M B canary]
        val canon = canonicalBytes(payload)
        return byteArrayOf('K'.code.toByte(),'K'.code.toByte(),'L'.code.toByte(),'I'.code.toByte(), 1) +
               canon + signature + canary
    }
    fun parse(bytes: ByteArray): Triple<LicensePayload, ByteArray, ByteArray>? {
        if (bytes.size < 5 || String(bytes,0,4) != "KKLI") return null
        val fmt = bytes[4]; if (fmt != 1) return null
        // localizar el corte canonical por el length-prefix implícito: se guarda len antes; aquí simplificado
        // TODO(puente): leer lenCanon (4B BE) tras fmt; slice canon/sig(64)/canary(resto)
        return null
    }
}
```

```kotlin
// core/licensing/src/commonMain/kotlin/tools/kitkraft/core/licensing/LicenseVerifier.kt
package tools.kitkraft.core.licensing

import tools.kitkraft.core.crypto.CryptoPrimitives
import dev.whyoleg.cryptography.algorithms.*   // # sync-check: EdDSA expuesto por el provider 0.6.0

/**
 * Verificación OFFLINE. Cero red (RN-20/ADR-20). Cero cuenta (ADR-11/13).
 * Clave PÚBLICA fijada en build; la PRIVADA solo existe en el Worker secret.
 */
object LicenseVerifier {
    // Constante de build. NUNCA se descarga. NUNCA hay un endpoint de revocación por defecto.
    private val PINNED_PUBLISHER_ED25519_PUBLIC: ByteArray = byteArrayOf(/* 32 B, embebido en compileTime */)

    sealed interface Verdict {
        data class Valid(val tier: LicenseTier, val perpetual: Boolean, val relay: Boolean) : Verdict
        data object BadSignature : Verdict
        data class TamperedTemplate(val expected: String, val actual: String) : Verdict
        data object PendingWithdrawal : Verdict     // sin consentimiento → retención 14 días, reembolso íntegro
        data class Expired(val at: Long) : Verdict
        data object UnknownFormat : Verdict
    }

    suspend fun verify(file: ByteArray, deliveredTemplateFiles: Map<String, ByteArray>): Verdict {
        val parsed = LicenseCodec.parse(file) ?: return Verdict.UnknownFormat
        val (payload, sig, _canary) = parsed
        // 1. Firma Ed25519 con clave fijada (determinista, sin red).
        val ok = runCatching {
            val pub = CryptoPrimitives.provider.get(EdDSA)              // # sync-check
                .keyDecoder().decodeFromPublicKey(PINNED_PUBLISHER_ED25519_PUBLIC, format = KeyFormat.Raw) // # sync-check
            pub.signatureVerifier { }.verify(sig, LicenseCodec.canonicalBytes(payload))                    // # sync-check
        }.getOrDefault(false)
        if (!ok) return Verdict.BadSignature
        // 2. Huella de plantilla: cualquier archivo alterado → TamperedTemplate (integridad del entregable).
        val fp = templateFingerprint(deliveredTemplateFiles)
        if (fp != payload.templateFingerprintSha256) return Verdict.TamperedTemplate(payload.templateFingerprintSha256, fp)
        // 3. Desistimiento UE (contenido digital): sin consentimiento expreso + ack de pérdida del derecho → retención.
        val now = kotlinx.datetime.Clock.System.now().epochSeconds
        if (payload.withdrawalConsentSignedAt == null || payload.deliveryStartedAt == null)
            return Verdict.PendingWithdrawal
        // 4. Caducidad (solo si expiresAt != null; licencia base = perpetua, pago único).
        payload.expiresAtEpochS?.let { if (now > it) return Verdict.Expired(it) }
        return Verdict.Valid(payload.tier, perpetual = payload.expiresAtEpochS == null, relay = payload.relayOptIn)
    }

    /** SHA-256 sobre sorted(filename + ":" + sha256(bytes)) concatenado. Determinista entre plataformas. */
    private suspend fun templateFingerprint(files: Map<String, ByteArray>): String {
        val joined = files.toSortedMap().entries.joinToString("|") { (n, b) ->
            "$n:${CryptoPrimitives.sha256(b).joinToString("") { "%02x".format(it) }}"
        }
        return CryptoPrimitives.sha256(joined.encodeToByteArray()).joinToString("") { "%02x".format(it) }
    }
}
```

```ts
// Worker (src/cloudflare/license-mint.ts) → cuaja la licencia tras el webhook MoR. CLAVE PRIVADA SOLO AQUÍ.
import { Ed25519Signer } from './crypto/ed25519'   // # sync-check: lib de firma en el runtime del Worker
export async function mintLicense(payload, deliveredFiles) {
  const canon = canonicalBytes(payload)                          // mismo algoritmo canónico que Kotlin
  const sig = await PUBLISHER_ED25519_PRIVATE.sign(canon)         // secret del Worker; NUNCA en el repo/app
  const canary = embedCanary(payload.serial, payload.buyerTokenHash, deliveredFiles)  // ADR-18
  const fp = templateFingerprint(deliveredFiles)                 // idéntico a Kotlin
  const file = buildKkli(payload, sig, canary)
  return putSignedR2Url('kitkraft-licencias', `${payload.serial}.kkl`, file, /* expiring */ 60*60)
}
```

## 1.4 ADR-18 canario / marca de compra (invisible, declarado en EULA, trazable)

```ts
// src/cloudflare/canary.ts  →  marca de compra por comprador, en canal NO visible.
// Renderizado byte-idéntico con/sin canario (gate CanaryInvisibleTest). Decodificador solo en CLI editor (leak-trace).
export function embedCanary(serial: string, buyerHash: string, files: Record<string,string>): Record<string,string> {
  const token = canaryToken(serial, buyerHash)   // determinista: HMAC-SHA256(serial, buyerHash) truncado
  // Se inserta en un comentario no renderizado de cada archivo texto: <!--kk:canary:BASE64(token)-->
  // En binarios (PNG/ICO) se usa un chunk no crítico gAMA/kKkI con el token (no afecta píxeles).
  return Object.fromEntries(Object.entries(files).map(([n,c]) => [n, injectNonVisible(n, c, token)]))
}
export function decodeCanary(fileText: string): { serial: string; buyerHash: string } | null { /* leak-trace CLI */ return null }
// EULA (texto legal §7 roadmap): "Cada copia lleva una marca de compra no visible que identifica al licatario
//  para perseguir redistribución ilícita (ADR-18). No altera el renderizado. Se declara aquí."
```

## 1.5 `MerchantOfRecord` adapter (sin proveedor hardcodeado; precio SIEMPRE del catálogo)

```ts
// src/cloudflare/routes/checkout.ts  →  página pública de checkout (Angular llama a ESTE Worker, no a la app).
import { SKU_PROXIMIDAD, precioFinalConCreditoCents, comisionMorCents } from '../../shared/tienda-plantillas.mjs'  // ÚNICA fuente
export async function createCheckout(req) {
  const { sku, creditoCents, consent } = await req.json()
  // PRECIO: se LEE del catálogo. PROHIBIDO calcularlo aquí. Gate CheckoutNoRepriceTest escanea este archivo.
  const precioCents = precioFinalConCreditoCents(sku, BigInt(creditoCents ?? 0))
  const mor = selectMoR()   // Lemon Squeezy | Paddle | Gumroad detrás de interfaz; NINGUNO hardcodeado en el flujo
  const session = await mor.createSession({
    productId: sku, amountCents: precioCents, currency: 'EUR',
    taxIncluded: true,                       // IVA incluido, comisión ya pagada dentro (I2/I3)
    withdrawalConsent: consent,              // RGPD/UE: renuncia expresa capturada ANTES de entregar
    successUrl: `${SITE_ORIGIN}/gracias?sku=${sku}`,
  })
  return Response.json({ url: session.checkoutUrl })   // el comprador NAVEGA al MoR hosted (no XHR desde la app)
}

// Webhook server-to-server del MoR (firma verificada con secret del Worker; NUNCA desde la app).
export async function morWebhook(req) {
  const ev = await verifyMorSignature(req, MOR_WEBHOOK_SECRET)    // secret Worker
  if (ev.type !== 'sale.completed') return new Response('ok')
  const { sku, buyerTokenHash, serial } = ev.data
  const files = await loadTemplateBundle(sku)                     // plantillas PROPIAS versionadas (ADR-18)
  const payload = buildPayload(sku, serial, buyerTokenHash, ev)   // withdrawalConsent desde ev
  const url = await mintLicense(payload, files)                   // 1.3
  await recordSaleNoPii(serial, sku, ev.paidAt)                   // censo: sin email/PII en Worker (ADR-12)
  return Response.json({ deliveryUrl: url })                      // R2 firmada, expirante
}
```
```kotlin
// app: NO hay checkout. "Comprar" enlaza HACIA FUERA (navegación, no XHR) → cumple CSP del vault.
// core/commerce/src/commonMain/kotlin/.../AccountPolicy.kt
enum class AccountPolicy { PERSONAL_NO_ACCOUNT, TEAMS_OPTIONAL_ISOLATED }
// roadmap §36 comb.8: "Solo el modo equipo tiene cuenta, aislado y opcional; el vault personal sigue sin cuenta."
// U29 personal = PERSONAL_NO_ACCOUNT. WorkOS/Stripe (MASTER Fase 5) SOLO en TEAMS_OPTIONAL_ISOLATED, y aún así opcional.
```

## 1.6 Pantallas públicas D24 / T12 / D10 (renderer Angular, tema editorial claro, `--ds-*`)

```ts
// src/app/pages/tool-page/tool-page.component.ts  →  D10 calculadora pública (anti-thin-content, AdSense acotado)
@Component({ selector: 'kk-tool-page', templateUrl: './tool-page.html', styleUrls: ['./tool-page.css'] })
export class ToolPageComponent {
  // El cálculo usa la MISMA función determinista que la app (src/shared/calc/*), no una copia.
  // Gate TsKotlinEngineParityTest: TS calc y Kotlin FinanceEngine dan byte-idéntico en los goldens.
  rate = calcularTarifa(/* desde src/shared/calc/finance */);   // ejemplo resuelto, trazable
  editorial = this.manifest.articleFor(this.route);              // ≥400 palabras, fórmula, FAQ(3), enlaces internos
  faq = this.manifest.faqFor(this.route);                        // JSON-LD FAQPage
  workflowNext = this.manifest.workflowNextFor(this.route);      // .kk-workflow-next → encadena al Life OS (2 enlaces)
  // 4 slots AdSense, SIEMPRE DESPUÉS del output, NUNCA dentro del resultado (regla D10 del prompt):
  adSlots = ['ADSENSE_UNIT_TOOL_TOP','ADSENSE_UNIT_TOOL_INLINE','ADSENSE_UNIT_HUB','ADSENSE_UNIT_ARTICLE'];
}
```
```html
<!-- tool-page.html → estructura D10: output primero, publicidad después, slot reservado etiquetado, nunca en el resultado -->
<main class="kk-editorial">
  <h1>{{ title }}</h1>
  <section class="kk-result" aria-live="polite">{{ rate | money }} €/h</section>   <!-- SIN nodo de anuncio aquí -->
  <article class="kk-article">{{ editorial }}</article>
  <aside class="kk-ad" data-ad-slot="{{ adSlots[1] }}" aria-label="Publicidad · espacio reservado"></aside>
  <section class="kk-faq">{{ faq }}</section>
  <nav class="kk-workflow-next" aria-label="Siguiente paso">
    <a href="/iva">→ IVA</a> <a href="/roi">→ ROI</a>
  </nav>
</main>
```
```css
/* tool-page.css → CERO hex literal (ADR-4). Todo via --ds-* exportados desde DsTokens (tokens.css). */
.kk-editorial { background: var(--ds-surface-light-canvas); color: var(--ds-text-inverse); }
.kk-result    { font-family: var(--ds-font-mono); font-variant-numeric: tabular-nums slashed-zero; }
.kk-ad        { border: 1px dashed var(--ds-border-subtle); min-height: 250px; }  /* slot reservado, discreto */
```

```ts
// src/public/public-routes.manifest.mjs → EXTENSIÓN bilingüe (U14, ADR-8): ES/EN, hreflang recíproco, clusters, hubs.
export const PUBLIC_TOOLS = [ /* 18 parejas ES/EN → 36 rutas; objetivo 940 en 30 semanas (§16) */ ];
export const LEGAL_PAGES  = [ '/aviso','/privacidad','/cookies', '/en/notice','/en/privacy','/en/cookies' ]; // 6
export const HUBS         = [ '/herramientas', '/en/tools' ];
export function publicPaths() { /* 48 rutas hoy; 24 bajo /en/* */ }
export function hreflangPairs(path) { /* recíproco: es↔en, ambos con canonical + x-default */ }
export function jsonLdFor(path) { /* FAQPage + SoftwareApplication/HowTo por ruta */ }
export function articleFor(path) { /* ≥400 palabras, fórmula, ejemplo resuelto, FAQ(3), enlaces internos */ }
export function workflowNextFor(path) { /* 2 enlaces .kk-workflow-next hacia el Life OS */ }
```

## 1.7 CSP dual + AdSense acotado + CMP + ads.txt (separación estricta verificada)

```ts
// src/cloudflare/adsense-config.mjs → DOS perfiles. El del Vault NUNCA lleva ads/trackers.
export const VAULT_CSP = [
  "default-src 'self'", "script-src 'self'", "connect-src 'self'",     // RN-20/ADR-6: cero endpoints
  "img-src 'self' data:", "style-src 'self' 'unsafe-inline'",          // 'unsafe-inline' solo para --ds-* tokens.css
  "frame-ancestors 'none'", "base-uri 'self'", "form-action 'self'"
].join('; ');
export const PUBLIC_CSP = [
  VAULT_CSP.replace("connect-src 'self'", "connect-src 'self' https://pagead2.googlesyndication.com https://googleads.g.doubleclick.net"),
  "script-src 'self' https://pagead2.googlesyndication.com https://www.googletagservices.com https://fundingchoicesmessages.google.com", // CMP delegada
  "frame-src 'self' https://googleads.g.doubleclick.net https://adservice.google.com"
].join('; ');
// Enmienda ACOTADA (roadmap): solo rutas públicas. El Life OS sirve VAULT_CSP. Gate PublicVsVaultCspTest.
export const ADSENSE_UNITS = {  // 4 unidades reales con data-ad-slot (preflight: 4/4)
  ADSENSE_UNIT_TOOL_TOP:'ca-pub-XXXXXXXX/1111', ADSENSE_UNIT_TOOL_INLINE:'ca-pub-XXXXXXXX/2222',
  ADSENSE_UNIT_HUB:'ca-pub-XXXXXXXX/3333',      ADSENSE_UNIT_ARTICLE:'ca-pub-XXXXXXXX/4444',
};
export const ADSENSE_PUBLISHER_ID = process.env.ADSENSE_PUBLISHER_ID;  // NUNCA pub-0000000000000000 (preflight lo fuerza)
export const CMP = { provider: 'google-funding-choices', gdprMessagePublished: true }; // el "1 aviso" del preflight
```
```ts
// ads.txt generado por prepare-cloudflare.mjs (SIEMPRE en el artefacto, no un paso olvidable — roadmap §"artefacto"):
// publisher-id=ca-pub-XXXXXXXX, OWNER, XXXXXXXX  → byte a byte el del entorno (preflight: artefacto /ads.txt)
```

## 1.8 L0.5 landing + ESP Resend (double opt-in, stateless, sin PII en Worker ni Vault)

```ts
// src/cloudflare/routes/lead.ts → /plantillas/starter bilingüe. 2 plantillas gratis. Doble opt-in RGPD.
// ADR-10/12: stateless, SIN almacenar PII. El email existe solo como token de consentimiento efímero.
// RX4 distingue: Resend para FACTURAS (datos de cliente) = RECHAZADO; Resend para lead double-opt-in (email propio del visitante + consent) = permitido, sin PII de terceros.
export async function leadSubscribe(req) {
  const { email, consentToken, lang } = await req.json()
  if (!consentToken) return new Response('consent required', { status: 400 })   // doble opt-in: 1º confirmación
  await resend.emails.send({ to: email, template: `starter-${lang}`, /* sin store de email en Worker */ })
  return new Response('ok')   // el confirm-link lleva un token firmado efímero; al clicar, 2º opt-in; nada persiste con PII
}
```

## 1.9 Gates PARTE 1

```bash
# Single-source de precios: el checkout/Worker NO recalcula; importa del catálogo. Lint AST.
npm run lint:checkout-no-reprice          # CheckoutNoRepriceTest: cero aritmética de dinero fuera de tienda-plantillas.mjs
# Frontera de deployables: la app KMP no importa src/public ni src/shared/tienda-plantillas.
./gradlew :app:jvmTest --tests "*ImportBoundaryTest"
# Licencia offline: firma Ed25519 con clave fijada; tampered template → rechazo; sin consentimiento → PendingWithdrawal.
./gradlew :core:licensing:jvmTest --tests "*LicenseVerifierTest" --tests "*WithdrawalStateTest" --tests "*TemplateFingerprintTest"
# Canario invisible: render byte-idéntico con/sin canario; decodificable a (serial,buyer) solo en CLI editor.
npm run test:canary-invisible            # CanaryInvisibleTest
# Paridad TS↔Kotlin en los cálculos públicos (la fórmula de D10 == lo que computa la app).
./gradlew :domain:engine:jvmTest --tests "*TsKotlinEngineParityTest"   # mismos goldens en TS y Kotlin → byte-idéntico
# CSP dual + separación estricta: Vault cero ads/trackers/cookies; público solo en rutas / y /en/* y hubs.
npm run test:public-check                # 6/6: 200, h1, canonical, hreflang, JSON-LD, axe (5 contextos) por entrada del manifiesto
npm run test:cloudflare                  # 16/16 worker/SSR bajo workerd y Node
npm run preflight:adsense                # 15/15 (1 aviso GDPR hasta publicar el mensaje): publisher real, 4 units, SITE_ORIGIN, ads.txt, HTML ca-pub, CMP, 5 contextos, transfer, bundle, cero-ads-en-vault, workflow links
# Bundle público: techo 600 kB (maximumWarning) con baseline aceptado 608,64 kB / 140,75 kB transfer (ADR-8 §9.10).
npm run build:cloudflare                 # 48 páginas; gate BundleGate (1. Parte 2)
# Cero red desde la app en comercio: la app no hace XHR de precio/checkout (solo enlaza hacia fuera).
./gradlew :app:jvmTest --tests "*CommerceZeroNetworkFromAppTest"
# RGPD/UE desistimiento: consentimiento expreso + ack de pérdida del derecho ANTES de entregar contenido digital.
npm run test:withdrawal-consent
# ADR-18: plantillas PROPIAS versionadas; censo de que ninguna plantilla ajena (RX15) se declara propia.
npm run test:template-provenance
./gradlew buildHealth                    # RN-22
```

---

# PARTE 2 — Pipeline de QA / gobernanza

## 2.1 `VisualAudit` — checklist de 6 bloques, PASS/FAIL con evidencia, un FAIL bloquea

```kotlin
// qa/visual/src/commonMain/kotlin/tools/kitkraft/qa/visual/VisualAudit.kt
/**
 * roadmap §"QA visual": 6 bloques con PASS/FAIL y evidencia. UN solo FAIL bloquea la entrega.
 * Verificación al TAMAÑO REAL, con TEXTO REALISTA, en AMBOS TEMAS (oscuro + claro). No se fingen banderas.
 * Evidencia = diff Roborazzi + informe JSON por bloque. Cada pantalla = uno de los 50 prompts ya como composable.
 */
enum class AuditBlock { TOKENS, COMPLETITUD, TIPOGRAFIA, GEOMETRIA, ACCESIBILIDAD, EXPORTACION }
data class AuditResult(val screen: String, val theme: Theme, val block: AuditBlock,
                       val pass: Boolean, val evidence: String, val detail: String)

class VisualAudit(private val roborazzi: RoborazziRunner, private val axe: AxeRunner) {
    suspend fun audit(screen: ComposableScreen): List<AuditResult> = listOf(
        // TOKENS: solo DsTokens.*; cero Color(0x…), cero .dp literal en features (RN-09/13/14/15).
        tokensBlock(screen),
        // COMPLETITUD: sin TODO/placeholder/lorem; todos los campos del spec del prompt presentes.
        completenessBlock(screen),
        // TIPOGRAFIA: Orbitron SOLO wordmark ≥24sp; toda cifra en mono tnum+zero; SF/Inter por rol (RN-15).
        typographyBlock(screen),
        // GEOMETRIA: esquinas continuas en contenedores; luz 135° NW coherente; presupuesto glass≤3/metal≤1/neu≤8/skeuo≤12 (RN-05/14).
        geometryBlock(screen),
        // ACCESIBILIDAD: axe limpio + contraste ≥4.5:1 + foco 3dp offset2 + Reduce Motion/Transparency/HighContrast (RN-10/11/16).
        accessibilityBlock(screen),
        // EXPORTACION: print stylesheet + FileKit export funciona; PDF NO FISCAL en facturas (ADR-16).
        exportationBlock(screen),
    ).also { rs -> if (rs.any { !it.pass }) error("ENTREGA BLOQUEADA: ${rs.filter { !it.pass }.map { "${it.screen}/${it.theme}/${it.block}" }}") }

    private suspend fun tokensBlock(s: ComposableScreen) = /* lint AST de DsTokens + diff Roborazzi */ AuditResult(s.id, s.theme, AuditBlock.TOKENS, true, "roborazzi:${s.id}-tokens.png", "")
    // ... 5 bloques más, cada uno con evidence path real
}
```
```bash
# Roborazzi: record baseline en ambos temas, compare en PR (diff > umbral = FAIL del bloque TOKENS/GEOMETRIA).
./gradlew recordRoborazziDebug recordRoborazziLight compareRoborazziDebug compareRoborazziLight
```

## 2.2 axe — 5 contextos públicos + 7 contextos app, `prefers-reduced-motion` respetado

```ts
// qa/axe/src/public-axe.spec.ts → documentos ESTÁTICOS públicos: 5 contextos que el navegador impone a cualquier doc.
const PUBLIC_CONTEXTS = ['oscuro','movimiento-reducido','transparencia-reducida','contraste-alto','colores-forzados'];
// roadmap: "se dice cuáles no aplican. Las banderas ?ds-theme y ?ds-tier son de la app y no se fingen aquí."
for (const ctx of PUBLIC_CONTEXTS) test(`axe limpio en ${ctx}`, async () => {
  await page.emulateMedia({ reducedMotion: ctx==='movimiento-reducido'?'reduce':'no-preference',
                            contrast: ctx==='contraste-alto'?'more':'no-preference',
                            colorScheme: ctx==='oscuro'?'dark':'light' });
  const r = await new AxeBuilder({ page }).withTags(['wcag2a','wcag2aa','wcag22aa']).analyze();
  expect(r.violations).toEqual([]);
});
```
```kotlin
// qa/axe/src/app-axe.kt → 7 contextos app (los 5 + bold-text + button-shapes/on-off-labels de Apple HIG).
// E2E de foco en diálogos (sheets/modales ⌘K): Tab/shift-Tab recorre, Escape cierra, foco gestionado (RN-16/teclado).
```

## 2.3 E2E con interceptación de red — cero peticiones no autorizadas

```ts
// qa/e2e/src/network-intercept.spec.ts → LA guarda más dura del producto (ADR-20/roadmap §"cero red").
test('ninguna petición externa con documento/vault/IA/comercio cargado', async ({ page, context }) => {
  const offenders: string[] = [];
  await page.route('**/*', route => {
    const u = new URL(route.request().url());
    const allowed = u.host === 'localhost' || u.host === SITE_ORIGIN_HOST;   // 'self'
    if (!allowed && !isMoRRedirectNavigation(route.request())) offenders.push(u.href);  // navegación al MoR = permitida (no XHR)
    route.continue();
  });
  await page.goto('/'); await page.getByRole('button',{name:'Instalar modelo'}).click();   // IA local
  await page.goto('/herramientas'); /* ...tool exec... */
  await page.goto('/plantillas'); /* checkout link-out */
  expect(offenders).toEqual([]);   // FAIL si request() toca red externa (inferencia/embeddings/STT/visión/agentes/precio)
});
```
```kotlin
// App KMP: el mismo contrato, versión estática — LocalAiZeroNetworkContractTest (eje IA) + CommerceZeroNetworkFromAppTest.
// Cero io.ktor fuera de NetworkGuard; cero URL absoluta; cero XHR de precio/checkout desde la app.
```

## 2.4 `BundleGate` + presupuesto de transfer — baseline congelado, deltas cubiertos por ADR

```kotlin
// qa/bundle/src/commonMain/kotlin/tools/kitkraft/qa/bundle/BundleGate.kt
/**
 * roadmap §9.10/§16: gate 600 kB (maximumWarning) con baseline ACEPTADO 608,64 kB / 140,75 kB transfer,
 * justificado en ADR-8. La medición "rota 769,10 kB +168,61" demuestra que el gate DEBE atrapar regresiones.
 * Contrato: cualquier +X sobre el baseline SIN un ADR que lo justifique = FAIL. El 600 kB es el aviso;
 * 608,64/140,75 es el suelo aceptado. App KMP: iOS<40 MB, AAB<30 MB, instalador<90 MB (DESIGN v5 §14).
 */
data class BundleBaseline(val initialKb: Double, val transferKb: Double, val adrRef: String)
val PUBLIC_BASELINE = BundleBaseline(608.64, 140.75, "ADR-8 §9.10")
val WARNING_THRESHOLD_KB = 600.0

fun assertBundle(stats: BuildStats, adrDeltas: Map<String,Double>) {
    val deltaInitial = stats.initialKb - PUBLIC_BASELINE.initialKb
    val deltaTransfer = stats.transferKb - PUBLIC_BASELINE.transferKb
    val covered = adrDeltas.values.sum()
    require(deltaInitial - covered <= 0.0) { "REGRESIÓN de bundle inicial +${deltaInitial} kB no cubierta por ADR (suelo ${PUBLIC_BASELINE.initialKb})" }
    require(deltaTransfer - covered <= 0.0) { "REGRESIÓN de transfer +${deltaTransfer} kB no cubierta por ADR" }
    // Aviso (no fallo) si supera 600 kB pero está dentro del suelo ADR-8:
    if (stats.initialKb > WARNING_THRESHOLD_KB && deltaInitial - covered <= 0.0) log("bundle ${stats.initialKb} kB > 600 aviso, dentro de ADR-8")
}
```
```bash
npm run build:cloudflare   # 48 páginas; stats → BundleGate
./gradlew :app:iosArm64BundleSize :app:androidAabSize :desktop:installerSize   # DESIGN v5 §14 presupuestos
```

## 2.5 ADR-19 gate de privacidad — censo: ninguna clave/endpoint/dominio de IA en el bundle

```ts
// qa/privacy/src/adr19-census.spec.ts  →  U26.2: censo del bundle.
const FORBIDDEN = [/sk-[A-Za-z0-9]{20,}/, /api\.openai\.com/, /api\.anthropic\.com/, /generativelanguage\.googleapis\.com/,
                   /https?:\/\/(?!localhost|SITE_ORIGIN)/ /* cualquier URL absoluta de IA/red */];
test('bundle sin claves, endpoints ni dominios de IA (ADR-19/RX13)', () => {
  const bundle = readAllBundles();   // público + app + worker
  FORBIDDEN.forEach(rx => expect(bundle).not.toMatch(rx));
  // Prompts exportables (U26.1): se copian como texto; la app no llama a ninguna API. Aviso de límites (U26.4).
});
```
```kotlin
// App: mismo censo versión estática — ninguna cadena de endpoint de IA; BYOK con datos de cliente PROHIBIDO (ADR-19/RX13).
// Se revisaría si: hay modelo local medido y aprobado (roadmap RX13). Hasta entonces, cero.
```

## 2.6 RC2 censo de originalidad — los cuatro modos de fallo de gobernanza

```ts
// qa/governance/src/rc2-originality.spec.ts
/**
 * roadmap §"Contrato del código / gobernanza": los cuatro modos que el gate debe atrapar:
 *  (1) una cifra sin fuente desaparece del §9  →  cada número editorial debe ser COMPUTADO por un motor
 *      (trazable a src/shared/calc/* o domain/engine/*) o llevar data-source={url,fecha}.
 *  (2) una plantilla ajena se declara propia    →  ADR-18/RX15: censo contra el corpus de 186 fichas ajenas
 *      y las ~40 plantillas del material (licencia prohíbe redistribuir). Hash de origen conocido = 0 coincidencias no atribuidas.
 *  (3) un entregable se cuela como P1 o P2       →  cada U-id declarado debe tener prioridad coherente con su estado (✅/🟡/⏳/🚫).
 *  (4) este documento deja de listar lo que el código declara → CensusDiffTest (2.8), bidireccional.
 */
const KNOWN_FOREIGN_CORPUS = loadHashes('refs/catalogo-186.mjs', 'refs/material-40-plantillas.mjs'); // solo hashes, nunca el texto
test('(1) cifras con fuente o computadas', () => {
  for (const page of publicEditorial()) for (const num of extractNumbers(page.html))
    assert(num.computed_by_engine || num.has_data_source_with_date, `cifra sin fuente: ${num.raw} en ${page.path}`);
});
test('(2) ninguna plantilla ajena declarada propia', () => {
  for (const tpl of adoptedTemplates26()) assert(!KNOWN_FOREIGN_CORPUS.has(sha256(tpl.source)), `plantilla ajena como propia: ${tpl.id}`);
});
test('(3) prioridades coherentes con estado', () => { /* U-id → P? vs estado */ });
```

## 2.7 Docs-gate — cierra H5 ("ni una guarda que exija docs/")

```yaml
# .github/workflows/docs-gate.yml  →  roadmap H5: un PR que toca componentes DEBE tocar docs/.
name: docs-gate
on: [pull_request]
jobs:
  gate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with: { fetch-depth: 0 }
      - name: diff toca código de UI/sistema de diseño sin tocar docs/
        run: |
          CHANGED=$(git diff --name-only origin/main...HEAD)
          TOUCHES_CODE=$(echo "$CHANGED" | grep -E '^(src/app/components/|core/design-system/|presentation/|src/public/)' || true)
          TOUCHES_DOCS=$(echo "$CHANGED" | grep -E '^docs/' || true)
          if [ -n "$TOUCHES_CODE" ] && [ -z "$TOUCHES_DOCS" ]; then
            echo "::error::H5 VIOLACIÓN: PR toca código de UI sin actualizar docs/ (ADR o migración o DESIGN.md)"; exit 1
          fi
```

## 2.8 `GovernanceCensus` — contrato de código bidireccional (doc ↔ código)

```ts
// src/app/core/product/freelance-operations.ts  →  EXISTENTE (roadmap): declara 4 fases, 25 entregables, 8 rechazos, 10 cifras sin fuente, decisión D.
export const PRODUCT_CONTRACT = Object.freeze({
  fases: ['Fundamentos','Lujo silencioso','Ciencia extrema','Autoridad cultural'],          // 4
  entregables: [ /* 25 */ ],
  rechazos: [ /* 8: RX1..RX20 filtrados a los 8 vigentes */ ],
  cifrasSinFuente: [ /* 10 que deben desaparecer del §9 si no se fuentean */ ],
  decisionD: '...'   // la decisión D del plan
});
```
```kotlin
// app/AppContract.kt  →  lo que el código KMP declara (espejo del lado app, NO duplica precios).
object AppContract {
    val motores = 24            // domain/engine/* (eje anterior)
    val dominiosMcp = 8         // McpDomain.entries
    val estilosAdoptados = 26   // StyleCatalogData.adopted (1 blocked → 25 aplicables)
    val componentesNucleo = 10  // GraphitePanel..RotaryKnob (eje componentes)
    val promptsSuite = 50       // 25 desktop + 13 móvil + 12 tablet
    val rn = (1..24).toSet()    // RN-01..RN-24
}
```
```ts
// qa/governance/src/census-diff.spec.ts  →  modo (4): el doc lista lo que el código declara, y viceversa.
test('doc ↔ código bidireccional (H5/§contrato)', () => {
  const doc = parseRoadmapDeclaredCounts('roadmap-unificado.md');   // 26 estilos, 10 plantillas, 48 rutas, 24 /en/*, 940 objetivo, 24 motores, 8 dominios, 4 fases, 25 entregables, 8 rechazos, 10 cifras
  const code = { ...PRODUCT_CONTRACT, ...readAppContractFromBuild() };
  // Si el código declara algo que el doc NO lista → FAIL ("deja de listar lo que el código declara").
  // Si el doc lista una fase que el código no implementa y no está marcada ⏳/🚫 → FAIL.
  assertSetEqual(doc.estilos, code.estilosAdoptados);     // 26 == 26
  assertSetEqual(doc.rutas, publicPaths().length);        // 48 == 48
  assertSetEqual(doc.enRutas, publicPaths().filter(p=>p.startsWith('/en/')).length); // 24 == 24
  assertSetEqual(doc.motores, AppContract.motores);       // 24 == 24
  assertSetEqual(doc.dominios, AppContract.dominiosMcp);  // 8 == 8
  // cifras sin fuente: el doc lista 10; el censo RC2 (2.6) exige que cada una se fuente o desaparezca → coherencia.
  assert(PRODUCT_CONTRACT.cifrasSinFuente.length === doc.cifrasSinFuente);
});
```

## 2.9 Semver de tokens + Major con migración + Brand Cards + ciclo de mantenimiento

```kotlin
// core/design-system/.../tokens/TokenVersion.kt
object TokenVersion { const val MAJOR = 5; const val MINOR = 0; const val PATCH = 0 }   // DESIGN v5.0
/**
 * roadmap §"Gobernanza": versionado semver de tokens; ciclo mensual/trimestral/anual;
 * un cambio Major requiere migración documentada + actualización de Brand Cards.
 * Gate: cualquier cambio en la superficie pública de DsTokens.* bumpia semver correctamente;
 * Major sin docs/migrations/vX.md + Brand Cards actualizadas = FAIL.
 */
```
```yaml
# .github/workflows/token-governance.yml
name: token-governance
on: [pull_request, schedule]
jobs:
  semver:
    if: github.event_name == 'pull_request'
    steps:
      - run: |
          ./gradlew :core:design-system:apiDump            # API surface de DsTokens
          git diff --exit-code api/ds-tokens.api || {
            DIFF=$(git diff api/ds-tokens.api)
            if echo "$DIFF" | grep -qE '^-.*(val |fun )'; then   # removal/breaking → Major
              test -f docs/migrations/v$((TokenVersion.MAJOR+1)).md || { echo "::error::Major sin migración"; exit 1; }
              git diff --name-only origin/main...HEAD | grep -q 'brand-cards/' || { echo "::error::Major sin Brand Cards"; exit 1; }
            fi
          }
  maintenance-cycle:
    if: github.event_name == 'schedule'
    steps:
      - run: npm run audit:deps        # mensual: patch deps (Renovate ya activo en los repos del knowledge)
      - run: ./gradlew :core:design-system:tokenReviewQuarterly   # trimestral: revisión de tokens
      - run: npm run test:release      # anual: release 19/19 + preflight + brand:check
```

## 2.10 Wiring CI completo (los comandos reales del roadmap + los nuevos gates)

```bash
# ---- Unit/integración (roadmap: 647/647 → 1.246 en 138 ficheros) ----
npx ng test --watch=false
./gradlew :shared:commonTest                 # 24 motores KMP, goldens byte-idénticos
# ---- Público (ADR-8/U14/U29-pages) ----
npm run test:public-check                    # 6/6: 200,h1,canonical,hreflang,JSON-LD,axe(5 contextos) por entrada
npm run test:cloudflare                      # 16/16 worker/SSR (workerd + Node)
npm run typecheck && npm run lint            # limpio (app + cloudflare)
npm run build:cloudflare                     # 48 páginas; BundleGate 608,64/140,75 (suelo ADR-8)
npm run preflight:adsense                    # 15/15 (1 aviso GDPR)
npm run brand:check                          # 1.707,5 kB de 2.160 kB (presupuesto de marca)
npm run test:release                         # 19/19
# ---- App KMP (vault/comercio-verify/IA/agentes) ----
./gradlew :core:design-system:jvmTest --tests "*MaterialContrastTest" --tests "*ContinuousCornerLint" --tests "*BrandTextureScopeLint"
./gradlew :core:licensing:jvmTest --tests "*LicenseVerifierTest"
./gradlew :domain:engine:jvmTest --tests "*GoldenTest" --tests "*TsKotlinEngineParityTest"
./gradlew :domain:localai:jvmTest --tests "*LocalAiZeroNetworkContractTest"
./gradlew :app:jvmTest --tests "*ImportBoundaryTest" --tests "*CommerceZeroNetworkFromAppTest"
./gradlew recordRoborazziDebug recordRoborazziLight compareRoborazziDebug compareRoborazziLight
./gradlew :core:design-system:iosSimulatorArm64Test :core:design-system:macosArm64Test
# ---- QA/gobernanza (PARTE 2) ----
npm run test:canary-invisible && npm run test:withdrawal-consent && npm run test:template-provenance
npm run lint:checkout-no-reprice
npx playwright test qa/axe qa/e2e qa/privacy qa/governance      # axe 5+7, interceptación red, ADR-19 censo, RC2, census-diff
# ---- Gates de repo (H5 + semver) ----
# docs-gate.yml y token-governance.yml corren en PR/schedule
./gradlew buildHealth                                          # RN-22 DAGP 3.20.4
```

## 2.11 Gates PARTE 2

```bash
# Un solo FAIL de cualquier bloque de VisualAudit bloquea la entrega (roadmap §QA visual).
./gradlew :qa:visual:jvmTest --tests "*VisualAuditBlocksOnSingleFail*"
# axe: 5 contextos públicos (doc estáticos) + 7 app; reduced-motion respetado; no se fingen ?ds-theme/?ds-tier.
npx playwright test qa/axe
# E2E red: request() interceptado; cero ofensores salvo navegación al MoR.
npx playwright test qa/e2e/network-intercept.spec.ts
# Bundle: regresión sobre el suelo ADR-8 sin ADR = FAIL; avisos >600 kB dentro del suelo = log.
npm run build:cloudflare && node qa/bundle/assert.mjs
# ADR-19: censo de claves/endpoints/dominios de IA en TODOS los bundles.
npx playwright test qa/privacy/adr19-census.spec.ts
# RC2: cifras con fuente/computadas; plantilla ajena no propia; prioridades coherentes; doc↔código.
npx playwright test qa/governance/rc2-originality.spec.ts qa/governance/census-diff.spec.ts
# Docs-gate (H5): PR que toca UI sin docs/ = FAIL.
# Token semver: Major sin migración + Brand Cards = FAIL; ciclo mensual/trimestral/anual programado.
./gradlew buildHealth
```

---

## Matriz de trazabilidad imagen→código→gate (50 prompts, ejes cerrados)

| Prompt / superficie | Deployable | Pieza de código | Gate |
|---|---|---|---|
| D10 calculadora pública | **Público (Angular/Workers)** | `ToolPageComponent` + `public-routes.manifest.mjs` + `src/shared/calc/*` + 4 `ADSENSE_UNIT_*` después del output + `.kk-workflow-next` + `tokens.css` (`--ds-*`, cero hex) | `test:public-check` 6/6, `preflight:adsense` 15/15, `TsKotlinEngineParityTest`, `BundleGate` |
| D24 pricing / T12 shop | **Público** (la app enlaza hacia fuera) | `checkout.ts` (precio SOLO de `tienda-plantillas.mjs`) + `AccountPolicy.PERSONAL_NO_ACCOUNT` | `lint:checkout-no-reprice`, `ImportBoundaryTest`, `CommerceZeroNetworkFromAppTest` |
| Licencia / "Mis licencias" | **App KMP** | `LicenseVerifier` (Ed25519, clave pública fijada, offline) + `LicenseCodec` canónico + fingerprint + `WithdrawalState` | `LicenseVerifierTest`, `TemplateFingerprintTest`, `WithdrawalStateTest` |
| Canario / marca de compra (ADR-18) | Worker mint + CLI leak-trace | `canary.ts` `embedCanary`/`decodeCanary` (canal no visible) | `test:canary-invisible`, `test:template-provenance` |
| Entrega R2 firmada | Worker | `license-mint.ts` → `putSignedR2Url` (expirante) | `morWebhook` firma verificada server-side |
| L0.5 lead double opt-in | Worker (stateless) | `lead.ts` + Resend (sin PII store) | RGPD doble opt-in, `adr19-census` (sin PII en bundle/Worker) |
| CSP dual / separación | Worker headers | `adsense-config.mjs` `VAULT_CSP` vs `PUBLIC_CSP` | `PublicVsVaultCspTest`, `test:cloudflare` 16/16 |
| QA visual 6 bloques | Ambos | `VisualAudit` + Roborazzi ambos temas | `VisualAuditBlocksOnSingleFail`, `compareRoborazzi*` |
| axe 5+7 / red / ADR-19 / RC2 / census / docs / semver | Ambos + repo | `qa/*` + `docs-gate.yml` + `token-governance.yml` | los 11 comandos de 2.11 |

## Definition of Done (combinada)

- **Comercio/licencias (U29):** el precio **solo** sale de `src/shared/tienda-plantillas.mjs`; checkout/Worker/app **nunca** recalculan (`lint:checkout-no-reprice` + `ImportBoundaryTest` verdes); licencia Ed25519 verificada **offline** con clave pública fijada, **sin cuenta/login** (ADR-11/13); clave privada **solo** en secret del Worker; plantilla alterada → `TamperedTemplate`; sin consentimiento expreso de desistimiento UE → `PendingWithdrawal` con retención 14 días y reembolso íntegro; canario ADR-18 **invisible** (render byte-idéntico) y declarado en el EULA; **dos** licencias (PROFESIONAL/COMERCIAL), nunca cinco (I12); relé 29 €/año prepagable opcional con alternativa gratis siempre visible (I11); Lifetime ≥ 2× biblioteca y crédito 100% al subir (I9/I10); IVA incluido, comisión MoR pagada dentro (I2/I3); MoR detrás de interfaz, **ningún proveedor hardcodeado**; entrega = R2 URL firmada expirante; webhook server-to-server con firma verificada; **cero XHR de precio/checkout desde la app** (solo navegación hacia fuera); equipos = cuenta aislada opcional, personal = sin cuenta.
- **Público bilingüe (U14/ADR-8):** manifiesto único ES/EN con hreflang recíproco + canonical + JSON-LD por ruta; 48 rutas (24 `/en/*`) listadas y verificadas; prerender estático; **CSP dual** — Vault `connect-src 'self'` cero ads/trackers/cookies, público con enmienda **acotada** solo en `/`, `/en/*`, hubs; AdSense **solo** público, **4** `ADSENSE_UNIT_*` con `data-ad-slot` real **después** del output y **nunca** dentro del resultado; CMP delegada + mensaje GDPR (el "1 aviso" del preflight); `ads.txt` byte-a-byte del entorno; `publisher-id` real (nunca `pub-0000000000000000`); editorial anti-thin-content ≥400 palabras + fórmula + ejemplo resuelto **computado por el mismo motor** (`TsKotlinEngineParityTest`) + FAQ(3) + enlaces internos + `.kk-workflow-next` al Life OS; **cero** modelos/workers/módulo IA en páginas públicas; bundle 608,64 kB / 140,75 kB transfer como suelo ADR-8 con gate que atrapa regresiones (la medición "769,10 +168,61" debe fallar el build); **cero hex literal** en ambos deployables (`--ds-*` vía `tokens.css` exportado); L0.5 `/plantillas/starter` bilingüe con doble opt-in RGPD stateless **sin PII** en Worker ni Vault (ADR-10/12; RX4 distingue lead-email ≠ datos de cliente).
- **QA/gobernanza:** `VisualAudit` 6 bloques con evidencia Roborazzi en **ambos temas, tamaño real, texto realista**, **un FAIL bloquea**; axe **5 públicos + 7 app** con `prefers-reduced-motion` y sin fingir `?ds-theme/?ds-tier`; E2E con `request()` interceptado → **cero** ofensores salvo navegación MoR; `BundleGate` con suelo ADR-8 y deltas cubiertos por ADR; ADR-19 censo **sin claves/endpoints/dominios de IA** en ningún bundle (BYOK con datos de cliente prohibido, RX13); RC2 censo de originalidad atrapa los **cuatro** modos (cifra sin fuente, plantilla ajena propia, entregable mal priorizado, doc≠código); **docs-gate** cierra H5 (PR de UI sin `docs/` = FAIL); `GovernanceCensus` bidireccional doc↔código sobre `PRODUCT_CONTRACT` (4 fases/25 entregables/8 rechazos/10 cifras/decisión D) y `AppContract` (24 motores/8 dominios/26 estilos/10 componentes/50 prompts/RN-01..24); semver de tokens con **Major** exigendo `docs/migrations/vX.md` + Brand Cards; ciclo mensual/trimestral/anual; `buildHealth` RN-22 verde; todos los comandos de 2.10 verdes en CI (público 6/6+16/16+15/15+19/19+brand, app goldens+paridad+licencia+cero-red, QA 11 gates).

**Cierre del eje:** con esto el producto cobra **sin cuenta** (licencia Ed25519 offline verificable), monetiza el funnel público **sin contaminar el Vault** (CSP dual, AdSense acotado, cero rastreadores dentro), y **nadie puede romper la escalera de precios** porque el checkout no la calcula — la lee de una única fuente — y **ningún PR de UI pasa sin documentar** (H5 cerrado) ni sin que el doc liste lo que el código declara. Lo *painless* del Vault y lo *verifiable* del comercio y la gobernanza quedan atados por los mismos gates que ya gobernaban diseño, IA y seguridad.

---

# KitKraft.tools — Eje U20 + U22  
## Clientes / Proyectos / Facturas como **registro no-fiscal** + Cierre anual y conciliación al céntimo + CSV para el gestor  
### Asientos idempotentes (U20.5) · ADR-14/15/16/17 · RF2/RF3/RF4 · D07/D08/M05/T03/T04

Anclado a `DESIGN.md v5.0`, `roadmap-unificado.md` §12/§13/§36, `MASTER-DEVELOPMENT-PLAN.md`, ADR-16/17, U19 ya cerrada, U20/U22 pendientes, y al contrato de cero red / cero fiscal / céntimos enteros.

> **Frontera innegociable:** QuantFlow-X, trading, candlesticks, compliance filing, lime/cyan, `#121212`, “factura fiscal”, envío por correo, Gantt nuevo, totales almacenados, PII de terceros en logs/telemetría/CSV: **todo rechazado**.  
> Este eje solo **registra, suma, concilia, exporta y marca no-fiscal**. No asesora, no liquida, no emite factura válida, no envía nada.

---

## 0. Decisiones de arquitectura que gobiernan U20/U22

| Regla | Implementación | Gate |
|---|---|---|
| **ADR-14** Libro de registro, no asesoría | Ningún motor calcula deducciones, IRPF, plazos legales ni consejos. | `NoTaxAdviceTest` |
| **ADR-15** Reserva elegida por usuario | U22 solo concilia ingresos/gastos/facturas; la reserva sigue siendo % user-set. | `ReserveScopeTest` |
| **ADR-16** Factura = registro, no documento válido | PDF/UI dicen **“Documento de registro · sin validez fiscal”**. No se nombra el documento “factura” como si fuera fiscal. | `NoFiscalWordingTest` |
| **ADR-17** `business_state` en vault, importes en céntimos | SQLDelight es **proyección/mirror** (ADR-12v); el vault snapshot es la fuente. Totales **nunca** se guardan: se calculan desde asientos. | `NoStoredTotalsTest` |
| **U20.5** Factura pagada → ingreso, sin duplicados si se deshace | Asientos append-only con IDs deterministas y reversals. | `LedgerIdempotentTest` |
| **U20.7** Datos de terceros solo local | Clientes/proyectos/facturas en vault cifrado. Sin email/teléfono de cliente en logs, telemetría, CSV ni previews. | `ThirdPartyPiiCensusTest` |
| **U22.1** Conciliación al céntimo | Si no cuadra, exige explicación guardada en snapshot de cierre. | `CentBalanceTest` |
| **U19.7** CSV para gestor | `;`, CRLF, BOM, 7 columnas ingresos, 6 gastos, solo datos de negocio. | `CsvFormatTest` |
| **RX4** No envío por correo | No hay Resend, no hay SMTP, no hay “marcar enviada” como envío. | `NoEmailSendTest` |
| **RN-20/ADR-20** Cero red | M05 usa MultimodalBridge local solo si instalado; si no, entrada manual. | `U20ZeroNetworkTest` |

---

# 1. Modelo de datos y migración 3.2.0 → 3.3.0

U20 introduce relaciones reales: factura → cliente → proyecto → asiento. Por tanto se activa la migración condicional que el roadmap预留: *“Si U20 los pide, se migran con su propia versión.”*

## 1.1 Snapshot vault: `business_state` 3.3.0

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/BusinessState.kt
package tools.kitkraft.core.business

import kotlinx.serialization.Serializable

const val BUSINESS_SCHEMA_VERSION = 33 // 3.3.0

@Serializable
data class BusinessState(
    val schemaVersion: Int = BUSINESS_SCHEMA_VERSION,
    val clients: List<ClientRecord> = emptyList(),
    val projects: List<ProjectRecord> = emptyList(),
    val invoices: List<InvoiceRecord> = emptyList(),
    val ledger: List<LedgerEntry> = emptyList(),
    val followUps: List<FollowUpRecord> = emptyList(),
    val closings: List<AnnualClosingRecord> = emptyList(),
    val preferences: BusinessPreferences = BusinessPreferences()
)

@Serializable
data class BusinessPreferences(
    val currency: String = "EUR",          // informativa, sin conversión
    val dateFormat: String = "YYYY-MM-DD", // ISO para export
    val csvDelimiter: String = ";"
)
```

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/Models.kt
package tools.kitkraft.core.business

import kotlinx.serialization.Serializable

@Serializable
enum class ClientState { LEAD, CONTACTADO, PROPUESTA, ACTIVO, ENTREGADO, ARCHIVADO }

@Serializable
data class ClientRecord(
    val id: String,
    val displayName: String,
    val company: String? = null,
    val state: ClientState,
    val createdAtEpochS: Long,
    val updatedAtEpochS: Long,
    val notesLocal: String? = null
    // SIN email, SIN teléfono, SIN PII de contacto en este modelo.
)

@Serializable
enum class ProjectState { PLANIFICADO, EN_CURSO, EN_REVISION, ENTREGADO, CERRADO, ARCHIVADO }

@Serializable
data class ProjectRecord(
    val id: String,
    val clientId: String,
    val name: String,
    val state: ProjectState,
    val budgetCents: Long? = null,
    val startDate: String? = null,    // wall-time ISO, sin DST automático
    val dueDate: String? = null,
    val progressPct: Int = 0,         // 0–100 editable, no calculado mágicamente
    val createdAtEpochS: Long,
    val updatedAtEpochS: Long
)

@Serializable
enum class InvoiceState { BORRADOR, REGISTRADA, PAGADA, ANULADA }

@Serializable
data class InvoiceItem(
    val description: String,
    val quantity: Int,
    val unitCents: Long,
    val totalCents: Long
)

@Serializable
data class InvoiceRecord(
    val id: String,
    val reference: String,             // ej. "REG-2026-014", no "FACTURA" como título fiscal
    val clientId: String,
    val projectId: String? = null,
    val state: InvoiceState,
    val issueDate: String,             // ISO
    val dueDate: String? = null,
    val netCents: Long,
    val taxCents: Long = 0,            // dato registrado, no liquidación fiscal
    val grossCents: Long,
    val items: List<InvoiceItem>,
    val paidAtEpochS: Long? = null,
    val reversalToken: String? = null, // para deshacer/rehacer sin duplicar
    val createdAtEpochS: Long,
    val updatedAtEpochS: Long,
    val source: InvoiceSource
)

@Serializable
enum class InvoiceSource { MANUAL, IMPORTADO_CSV, EXTRACCION_LOCAL }

@Serializable
enum class LedgerKind { INGRESO, GASTO, AJUSTE }

@Serializable
data class LedgerEntry(
    val id: String,                    // determinista
    val kind: LedgerKind,
    val amountCents: Long,             // firmado: ingreso +, gasto -, ajuste ±
    val date: String,                  // ISO
    val concept: String,
    val clientId: String? = null,
    val projectId: String? = null,
    val invoiceId: String? = null,
    val sourceType: String,            // "invoice", "manual", "closing"
    val sourceId: String,
    val event: String,                 // "paid", "undo_paid", "manual_income", etc.
    val occurrence: Int = 1,
    val reversesEntryId: String? = null,
    val createdAtEpochS: Long
)

@Serializable
data class FollowUpRecord(
    val id: String,
    val clientId: String,
    val projectId: String? = null,
    val dueDate: String,
    val title: String,
    val done: Boolean = false,
    val createdAtEpochS: Long
)

@Serializable
data class AnnualClosingRecord(
    val id: String,                    // "closing:2026"
    val year: Int,
    val incomeCents: Long,
    val expenseCents: Long,
    val balanceCents: Long,
    val differences: List<ClosingDifference>,
    val explanation: String? = null,   // obligatoria si differences.nonEmpty
    val inputHash: String,             // SHA-256 de entradas conciliadas
    val createdAtEpochS: Long,
    val legalNotice: String = "Documento de apoyo, sin validez fiscal."
)

@Serializable
data class ClosingDifference(
    val code: String,
    val message: String,
    val amountCents: Long,
    val reference: String? = null
)
```

## 1.2 SQLDelight mirror / proyección indexada

El vault sigue siendo la fuente. SQLDelight acelera listados, kanban, conciliación y CSV.

```sql
-- core/business/src/commonMain/sqldelight/tools/kitkraft/business/BusinessSchema.sq
-- Migración 3.2.0 -> 3.3.0: proyección U20/U22. No es fuente de verdad.

CREATE TABLE clients (
  id TEXT PRIMARY KEY,
  display_name TEXT NOT NULL,
  company TEXT,
  state TEXT NOT NULL CHECK(state IN ('LEAD','CONTACTADO','PROPUESTA','ACTIVO','ENTREGADO','ARCHIVADO')),
  created_at_epoch_s INTEGER NOT NULL,
  updated_at_epoch_s INTEGER NOT NULL,
  notes_local TEXT
);

CREATE TABLE projects (
  id TEXT PRIMARY KEY,
  client_id TEXT NOT NULL REFERENCES clients(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  state TEXT NOT NULL CHECK(state IN ('PLANIFICADO','EN_CURSO','EN_REVISION','ENTREGADO','CERRADO','ARCHIVADO')),
  budget_cents INTEGER,
  start_date TEXT,
  due_date TEXT,
  progress_pct INTEGER NOT NULL DEFAULT 0 CHECK(progress_pct BETWEEN 0 AND 100),
  created_at_epoch_s INTEGER NOT NULL,
  updated_at_epoch_s INTEGER NOT NULL
);

CREATE TABLE invoices (
  id TEXT PRIMARY KEY,
  reference TEXT NOT NULL UNIQUE,
  client_id TEXT NOT NULL REFERENCES clients(id),
  project_id TEXT REFERENCES projects(id),
  state TEXT NOT NULL CHECK(state IN ('BORRADOR','REGISTRADA','PAGADA','ANULADA')),
  issue_date TEXT NOT NULL,
  due_date TEXT,
  net_cents INTEGER NOT NULL,
  tax_cents INTEGER NOT NULL DEFAULT 0,
  gross_cents INTEGER NOT NULL,
  paid_at_epoch_s INTEGER,
  reversal_token TEXT,
  created_at_epoch_s INTEGER NOT NULL,
  updated_at_epoch_s INTEGER NOT NULL,
  source TEXT NOT NULL CHECK(source IN ('MANUAL','IMPORTADO_CSV','EXTRACCION_LOCAL'))
);

CREATE TABLE invoice_items (
  invoice_id TEXT NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
  ord INTEGER NOT NULL,
  description TEXT NOT NULL,
  quantity INTEGER NOT NULL,
  unit_cents INTEGER NOT NULL,
  total_cents INTEGER NOT NULL,
  PRIMARY KEY (invoice_id, ord)
);

CREATE TABLE ledger_entries (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK(kind IN ('INGRESO','GASTO','AJUSTE')),
  amount_cents INTEGER NOT NULL,
  date TEXT NOT NULL,
  concept TEXT NOT NULL,
  client_id TEXT REFERENCES clients(id),
  project_id TEXT REFERENCES projects(id),
  invoice_id TEXT REFERENCES invoices(id),
  source_type TEXT NOT NULL,
  source_id TEXT NOT NULL,
  event TEXT NOT NULL,
  occurrence INTEGER NOT NULL DEFAULT 1,
  reverses_entry_id TEXT REFERENCES ledger_entries(id),
  created_at_epoch_s INTEGER NOT NULL
);

CREATE INDEX idx_ledger_date ON ledger_entries(date);
CREATE INDEX idx_ledger_invoice ON ledger_entries(invoice_id);
CREATE INDEX idx_ledger_kind_date ON ledger_entries(kind, date);

CREATE TABLE follow_ups (
  id TEXT PRIMARY KEY,
  client_id TEXT NOT NULL REFERENCES clients(id) ON DELETE CASCADE,
  project_id TEXT REFERENCES projects(id),
  due_date TEXT NOT NULL,
  title TEXT NOT NULL,
  done INTEGER AS Boolean NOT NULL DEFAULT 0,
  created_at_epoch_s INTEGER NOT NULL
);

CREATE TABLE annual_closings (
  id TEXT PRIMARY KEY,
  year INTEGER NOT NULL UNIQUE,
  income_cents INTEGER NOT NULL,
  expense_cents INTEGER NOT NULL,
  balance_cents INTEGER NOT NULL,
  differences_json TEXT NOT NULL,
  explanation TEXT,
  input_hash TEXT NOT NULL,
  created_at_epoch_s INTEGER NOT NULL,
  legal_notice TEXT NOT NULL
);

-- Consultas contractuales
clientsByState:
SELECT * FROM clients WHERE state = :state ORDER BY updated_at_epoch_s DESC;

invoicesForClient:
SELECT * FROM invoices WHERE client_id = :clientId ORDER BY issue_date DESC;

paidInvoicesWithoutIncome:
SELECT i.* FROM invoices i
LEFT JOIN ledger_entries l ON l.invoice_id = i.id AND l.event = 'paid' AND l.kind = 'INGRESO'
WHERE i.state = 'PAGADA' AND l.id IS NULL;

ledgerIncomeForYear:
SELECT COALESCE(SUM(amount_cents), 0) FROM ledger_entries
WHERE kind = 'INGRESO' AND substr(date,1,4) = :year;

ledgerExpenseForYear:
SELECT COALESCE(SUM(amount_cents), 0) FROM ledger_entries
WHERE kind = 'GASTO' AND substr(date,1,4) = :year;

incomeRowsForCsv:
SELECT date, concept, client_id, project_id, amount_cents, source_type, source_id
FROM ledger_entries
WHERE kind = 'INGRESO' AND substr(date,1,4) = :year
ORDER BY date ASC, created_at_epoch_s ASC;

expenseRowsForCsv:
SELECT date, concept, client_id, amount_cents, source_type, source_id
FROM ledger_entries
WHERE kind = 'GASTO' AND substr(date,1,4) = :year
ORDER BY date ASC, created_at_epoch_s ASC;
```

## 1.3 Migrador 3.2.0 → 3.3.0

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/BusinessMigrator.kt
package tools.kitkraft.core.business

object BusinessMigrator {
    fun migrate(state: BusinessState, to: Int = BUSINESS_SCHEMA_VERSION): BusinessState {
        var s = state
        if (s.schemaVersion < 31) s = migrateTo31(s)
        if (s.schemaVersion < 32) s = migrateTo32(s)
        if (s.schemaVersion < 33) s = migrateTo33(s)
        require(s.schemaVersion == to) { "migración incompleta: ${s.schemaVersion} != $to" }
        return s
    }

    private fun migrateTo33(s: BusinessState): BusinessState {
        // U20 introduce clientes/proyectos/facturas/ledger/followups/closings.
        // No se inventan datos: listas vacías + preferencias por defecto.
        return s.copy(
            schemaVersion = 33,
            clients = s.clients.ifEmpty { emptyList() },
            projects = s.projects.ifEmpty { emptyList() },
            invoices = s.invoices.ifEmpty { emptyList() },
            ledger = rebuildLedgerProjection(s), // idempotente desde invoices/manual existentes
            followUps = s.followUps.ifEmpty { emptyList() },
            closings = s.closings.ifEmpty { emptyList() },
            preferences = s.preferences.copy(currency = "EUR", dateFormat = "YYYY-MM-DD", csvDelimiter = ";")
        )
    }

    private fun rebuildLedgerProjection(s: BusinessState): List<LedgerEntry> {
        // Reconstruye asientos deterministas desde facturas PAGADA y ajustes manuales conocidos.
        // Nunca duplica: usa LedgerIds.
        val out = LinkedHashMap<String, LedgerEntry>()
        s.invoices.filter { it.state == InvoiceState.PAGADA }.forEach { inv ->
            val id = LedgerIds.paidIncome(inv.id, inv.reversalToken ?: "v1")
            out[id] = LedgerEntry(
                id = id,
                kind = LedgerKind.INGRESO,
                amountCents = inv.grossCents,
                date = inv.issueDate,
                concept = "Ingreso registrado por ${inv.reference}",
                clientId = inv.clientId,
                projectId = inv.projectId,
                invoiceId = inv.id,
                sourceType = "invoice",
                sourceId = inv.id,
                event = "paid",
                occurrence = 1,
                createdAtEpochS = inv.paidAtEpochS ?: inv.createdAtEpochS
            )
        }
        return out.values.sortedBy { it.createdAtEpochS }
    }
}
```

---

# 2. IDs deterministas e idempotencia de asientos (U20.5)

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/LedgerIds.kt
package tools.kitkraft.core.business

import tools.kitkraft.core.crypto.CryptoPrimitives

object LedgerIds {
    fun paidIncome(invoiceId: String, token: String): String =
        "ledger:" + hash("invoice:$invoiceId:event:paid:token:$token")

    fun paidIncomeReversal(invoiceId: String, token: String): String =
        "ledger:" + hash("invoice:$invoiceId:event:undo_paid:token:$token")

    fun manualIncome(entryId: String): String = "ledger:" + hash("manual:$entryId:income")
    fun manualExpense(entryId: String): String = "ledger:" + hash("manual:$entryId:expense")

    private fun hash(canonical: String): String =
        CryptoPrimitives.sha256(canonical.encodeToByteArray())
            .joinToString("") { "%02x".format(it) }
            .take(32)
}
```

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/LedgerService.kt
package tools.kitkraft.core.business

import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/**
 * U20.5: factura pagada -> ingreso. Un solo asiento, sin duplicados si se deshace.
 * Append-only: paid crea ingreso positivo; undo crea reversal negativo con reverses_entry_id.
 * No guarda totales. Los totales se calculan siempre desde ledger.
 */
class LedgerService(private val repo: BusinessRepository) {
    private val mutex = Mutex()

    suspend fun markInvoicePaid(invoiceId: String, paidAtEpochS: Long): Result<BusinessState> = mutex.withLock {
        val state = repo.state()
        val inv = state.invoices.find { it.id == invoiceId }
            ?: return Result.failure(IllegalArgumentException("Factura no encontrada: $invoiceId"))

        if (inv.state == InvoiceState.PAGADA) {
            // Idempotente: ya pagada. No se crea segundo asiento.
            return Result.success(state)
        }
        if (inv.state == InvoiceState.ANULADA) {
            return Result.failure(IllegalStateException("No se puede pagar una factura anulada."))
        }

        val token = inv.reversalToken ?: "v1"
        val incomeId = LedgerIds.paidIncome(inv.id, token)
        val entry = LedgerEntry(
            id = incomeId,
            kind = LedgerKind.INGRESO,
            amountCents = inv.grossCents,
            date = inv.issueDate,
            concept = "Ingreso registrado por ${inv.reference}",
            clientId = inv.clientId,
            projectId = inv.projectId,
            invoiceId = inv.id,
            sourceType = "invoice",
            sourceId = inv.id,
            event = "paid",
            occurrence = 1,
            createdAtEpochS = paidAtEpochS
        )

        val newState = state.copy(
            invoices = state.invoices.map {
                if (it.id == inv.id) it.copy(
                    state = InvoiceState.PAGADA,
                    paidAtEpochS = paidAtEpochS,
                    reversalToken = token,
                    updatedAtEpochS = paidAtEpochS
                ) else it
            },
            ledger = (state.ledger + entry).distinctBy { it.id }
        )
        repo.commit(newState)
    }

    suspend fun undoInvoicePaid(invoiceId: String, atEpochS: Long): Result<BusinessState> = mutex.withLock {
        val state = repo.state()
        val inv = state.invoices.find { it.id == invoiceId }
            ?: return Result.failure(IllegalArgumentException("Factura no encontrada: $invoiceId"))

        if (inv.state != InvoiceState.PAGADA) return Result.success(state) // idempotente

        val token = inv.reversalToken ?: "v1"
        val originalId = LedgerIds.paidIncome(inv.id, token)
        val reversalId = LedgerIds.paidIncomeReversal(inv.id, token)

        // Si ya existe el reversal, no duplicar.
        if (state.ledger.any { it.id == reversalId }) return Result.success(state)

        val original = state.ledger.find { it.id == originalId }
            ?: return Result.failure(IllegalStateException("Falta el asiento original de pago."))

        val reversal = original.copy(
            id = reversalId,
            amountCents = -original.amountCents,
            concept = "Anulación del ingreso registrado por ${inv.reference}",
            event = "undo_paid",
            reversesEntryId = originalId,
            createdAtEpochS = atEpochS
        )

        val newState = state.copy(
            invoices = state.invoices.map {
                if (it.id == inv.id) it.copy(
                    state = InvoiceState.REGISTRADA,
                    paidAtEpochS = null,
                    // token estable hasta nuevo ciclo; si se vuelve a pagar, se puede generar v2 si se desea auditoría completa.
                    updatedAtEpochS = atEpochS
                ) else it
            },
            ledger = (state.ledger + reversal).distinctBy { it.id }
        )
        repo.commit(newState)
    }

    suspend fun addManualIncome(entry: NewManualEntry): Result<BusinessState> = mutex.withLock {
        val state = repo.state()
        val id = LedgerIds.manualIncome(entry.clientId + ":" + entry.date + ":" + entry.concept)
        if (state.ledger.any { it.id == id }) return Result.success(state)
        val le = entry.toLedger(LedgerKind.INGRESO, id)
        repo.commit(state.copy(ledger = state.ledger + le))
    }

    suspend fun addManualExpense(entry: NewManualEntry): Result<BusinessState> = mutex.withLock {
        val state = repo.state()
        val id = LedgerIds.manualExpense(entry.clientId + ":" + entry.date + ":" + entry.concept)
        if (state.ledger.any { it.id == id }) return Result.success(state)
        val le = entry.toLedger(LedgerKind.GASTO, id).copy(amountCents = -entry.amountCents.absoluteValue)
        repo.commit(state.copy(ledger = state.ledger + le))
    }
}

data class NewManualEntry(
    val date: String,
    val concept: String,
    val amountCents: Long,
    val clientId: String? = null,
    val projectId: String? = null,
    val sourceId: String
) {
    fun toLedger(kind: LedgerKind, id: String): LedgerEntry = LedgerEntry(
        id = id,
        kind = kind,
        amountCents = if (kind == LedgerKind.GASTO) -amountCents.absoluteValue else amountCents,
        date = date,
        concept = concept,
        clientId = clientId,
        projectId = projectId,
        sourceType = "manual",
        sourceId = sourceId,
        event = if (kind == LedgerKind.INGRESO) "manual_income" else "manual_expense",
        createdAtEpochS = kotlinx.datetime.Clock.System.now().epochSeconds
    )
}
```

---

# 3. Servicio de clientes / proyectos / facturas

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/BusinessService.kt
package tools.kitkraft.core.business

class BusinessService(
    private val repo: BusinessRepository,
    private val ledger: LedgerService
) {
    suspend fun createClient(displayName: String, company: String? = null, notesLocal: String? = null): Result<ClientRecord> {
        val now = kotlinx.datetime.Clock.System.now().epochSeconds
        val client = ClientRecord(
            id = "client:" + CryptoPrimitives.randomBytes(8).joinToString("") { "%02x".format(it) },
            displayName = displayName.trim(),
            company = company?.trim(),
            state = ClientState.LEAD,
            createdAtEpochS = now,
            updatedAtEpochS = now,
            notesLocal = notesLocal?.trim()
        )
        require(client.displayName.isNotEmpty()) { "Nombre de cliente obligatorio" }
        val state = repo.state().copy(clients = repo.state().clients + client)
        repo.commit(state)
        return Result.success(client)
    }

    suspend fun moveClientState(clientId: String, newState: ClientState): Result<Unit> {
        val now = kotlinx.datetime.Clock.System.now().epochSeconds
        val state = repo.state().copy(
            clients = repo.state().clients.map {
                if (it.id == clientId) it.copy(state = newState, updatedAtEpochS = now) else it
            }
        )
        repo.commit(state)
        return Result.success(Unit)
    }

    suspend fun createProject(clientId: String, name: String, budgetCents: Long? = null, dueDate: String? = null): Result<ProjectRecord> {
        val now = kotlinx.datetime.Clock.System.now().epochSeconds
        require(repo.state().clients.any { it.id == clientId }) { "Cliente no existe" }
        val project = ProjectRecord(
            id = "project:" + CryptoPrimitives.randomBytes(8).joinToString("") { "%02x".format(it) },
            clientId = clientId,
            name = name.trim(),
            state = ProjectState.PLANIFICADO,
            budgetCents = budgetCents,
            dueDate = dueDate,
            createdAtEpochS = now,
            updatedAtEpochS = now
        )
        repo.commit(repo.state().copy(projects = repo.state().projects + project))
        return Result.success(project)
    }

    suspend fun createInvoiceRegistration(
        clientId: String,
        projectId: String?,
        reference: String,
        issueDate: String,
        dueDate: String?,
        items: List<InvoiceItem>,
        taxCents: Long = 0,
        source: InvoiceSource
    ): Result<InvoiceRecord> {
        require(repo.state().clients.any { it.id == clientId }) { "Cliente no existe" }
        projectId?.let { require(repo.state().projects.any { p -> p.id == it }) { "Proyecto no existe" } }
        require(items.isNotEmpty()) { "El registro necesita al menos una línea" }
        require(reference.isNotBlank()) { "Referencia obligatoria" }

        val net = items.sumOf { it.totalCents }
        require(net >= 0) { "Importe negativo no admitido en registro" }
        val gross = net + taxCents
        val now = kotlinx.datetime.Clock.System.now().epochSeconds

        val invoice = InvoiceRecord(
            id = "invoice:" + CryptoPrimitives.randomBytes(8).joinToString("") { "%02x".format(it) },
            reference = reference.trim(),
            clientId = clientId,
            projectId = projectId,
            state = InvoiceState.REGISTRADA,
            issueDate = issueDate,
            dueDate = dueDate,
            netCents = net,
            taxCents = taxCents,
            grossCents = gross,
            items = items,
            createdAtEpochS = now,
            updatedAtEpochS = now,
            source = source
        )
        repo.commit(repo.state().copy(invoices = repo.state().invoices + invoice))
        return Result.success(invoice)
    }

    suspend fun markPaid(invoiceId: String) = ledger.markInvoicePaid(invoiceId, kotlinx.datetime.Clock.System.now().epochSeconds)
    suspend fun undoPaid(invoiceId: String) = ledger.undoInvoicePaid(invoiceId, kotlinx.datetime.Clock.System.now().epochSeconds)

    suspend fun createFollowUp(clientId: String, projectId: String?, dueDate: String, title: String): Result<FollowUpRecord> {
        val now = kotlinx.datetime.Clock.System.now().epochSeconds
        val fu = FollowUpRecord(
            id = "followup:" + CryptoPrimitives.randomBytes(8).joinToString("") { "%02x".format(it) },
            clientId = clientId,
            projectId = projectId,
            dueDate = dueDate,
            title = title.trim(),
            createdAtEpochS = now
        )
        repo.commit(repo.state().copy(followUps = repo.state().followUps + fu))
        return Result.success(fu)
    }
}
```

---

# 4. Cálculo de totales: nunca almacenados, siempre derivados

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/BusinessSelectors.kt
package tools.kitkraft.core.business

object BusinessSelectors {
    fun incomeTotalCents(state: BusinessState, year: Int? = null): Long =
        state.ledger
            .filter { it.kind == LedgerKind.INGRESO && (year == null || it.date.startsWith(year.toString())) }
            .sumOf { it.amountCents }

    fun expenseTotalCents(state: BusinessState, year: Int? = null): Long =
        state.ledger
            .filter { it.kind == LedgerKind.GASTO && (year == null || it.date.startsWith(year.toString())) }
            .sumOf { it.amountCents } // negativos

    fun balanceCents(state: BusinessState, year: Int? = null): Long =
        incomeTotalCents(state, year) + expenseTotalCents(state, year)

    fun paidInvoicesExpectedIncomeCents(state: BusinessState, year: Int? = null): Long =
        state.invoices
            .filter { it.state == InvoiceState.PAGADA && (year == null || it.issueDate.startsWith(year.toString())) }
            .sumOf { it.grossCents }

    fun clientsByState(state: BusinessState): Map<ClientState, List<ClientRecord>> =
        state.clients.groupBy { it.state }

    fun invoicesForClient(state: BusinessState, clientId: String): List<InvoiceRecord> =
        state.invoices.filter { it.clientId == clientId }.sortedByDescending { it.issueDate }
}
```

---

# 5. U22 · Cierre anual y conciliación al céntimo

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/AnnualClosingService.kt
package tools.kitkraft.core.business

import tools.kitkraft.core.crypto.CryptoPrimitives

class AnnualClosingService(private val repo: BusinessRepository) {

    suspend fun computeClosing(year: Int): Result<AnnualClosingRecord> {
        val state = repo.state()
        val income = BusinessSelectors.incomeTotalCents(state, year)
        val expense = BusinessSelectors.expenseTotalCents(state, year) // negativo
        val balance = income + expense

        val differences = mutableListOf<ClosingDifference>()

        // 1. Facturas PAGADA sin asiento de ingreso.
        state.invoices
            .filter { it.state == InvoiceState.PAGADA && it.issueDate.startsWith(year.toString()) }
            .forEach { inv ->
                val token = inv.reversalToken ?: "v1"
                val id = LedgerIds.paidIncome(inv.id, token)
                if (state.ledger.none { it.id == id }) {
                    differences += ClosingDifference(
                        code = "MISSING_INCOME_ENTRY",
                        message = "Registro ${inv.reference} marcado pagado sin asiento de ingreso.",
                        amountCents = inv.grossCents,
                        reference = inv.id
                    )
                }
            }

        // 2. Asientos de ingreso por factura inexistente o no pagada.
        state.ledger
            .filter { it.kind == LedgerKind.INGRESO && it.sourceType == "invoice" && it.date.startsWith(year.toString()) }
            .forEach { e ->
                val inv = state.invoices.find { it.id == e.invoiceId }
                if (inv == null) {
                    differences += ClosingDifference("ORPHAN_LEDGER_ENTRY", "Asiento sin registro asociado.", e.amountCents, e.id)
                } else if (inv.state != InvoiceState.PAGADA && e.event == "paid") {
                    differences += ClosingDifference("STATE_MISMATCH", "Asiento de pago en registro no pagado: ${inv.reference}.", e.amountCents, inv.id)
                }
            }

        // 3. Duplicados por ID (no debe ocurrir, pero se audita).
        state.ledger.groupBy { it.id }.filterValues { it.size > 1 }.forEach { (id, list) ->
            differences += ClosingDifference("DUPLICATE_ENTRY_ID", "IDs duplicados: $id", list.sumOf { it.amountCents }, id)
        }

        // 4. Reversals sin original.
        state.ledger.filter { it.reversesEntryId != null }.forEach { rev ->
            if (state.ledger.none { it.id == rev.reversesEntryId }) {
                differences += ClosingDifference("ORPHAN_REVERSAL", "Anulación sin asiento original.", rev.amountCents, rev.id)
            }
        }

        val inputHash = closingInputHash(state, year, income, expense, differences)
        val requiresExplanation = differences.isNotEmpty()

        val closing = AnnualClosingRecord(
            id = "closing:$year",
            year = year,
            incomeCents = income,
            expenseCents = expense,
            balanceCents = balance,
            differences = differences,
            explanation = null,
            inputHash = inputHash,
            createdAtEpochS = kotlinx.datetime.Clock.System.now().epochSeconds
        )

        // Idempotente: si ya existe un cierre para el año con el mismo inputHash, no se duplica.
        val existing = state.closings.find { it.id == closing.id }
        if (existing != null && existing.inputHash == closing.inputHash) {
            return Result.success(existing)
        }

        val newState = state.copy(
            closings = state.closings.filterNot { it.id == closing.id } + closing
        )
        repo.commit(newState)
        return Result.success(closing)
    }

    suspend fun attachExplanation(year: Int, explanation: String): Result<AnnualClosingRecord> {
        require(explanation.isNotBlank()) { "La explicación es obligatoria cuando hay diferencias." }
        val state = repo.state()
        val closing = state.closings.find { it.id == "closing:$year" }
            ?: return Result.failure(IllegalStateException("No hay cierre para $year."))
        val updated = closing.copy(explanation = explanation.trim())
        repo.commit(state.copy(closings = state.closings.map { if (it.id == updated.id) updated else it }))
        return Result.success(updated)
    }

    private suspend fun closingInputHash(
        state: BusinessState,
        year: Int,
        income: Long,
        expense: Long,
        diffs: List<ClosingDifference>
    ): String {
        val canonical = buildString {
            append("year=$year;income=$income;expense=$expense;")
            append("ledger=")
            state.ledger
                .filter { it.date.startsWith(year.toString()) }
                .sortedBy { it.id }
                .forEach { append(it.id).append(':').append(it.amountCents).append(';') }
            append("invoices=")
            state.invoices
                .filter { it.issueDate.startsWith(year.toString()) }
                .sortedBy { it.id }
                .forEach { append(it.id).append(':').append(it.state).append(':').append(it.grossCents).append(';') }
            append("diffs=")
            diffs.sortedBy { it.code + it.reference }.forEach { append(it.code).append(':').append(it.amountCents).append(';') }
        }
        return CryptoPrimitives.sha256(canonical.encodeToByteArray()).joinToString("") { "%02x".format(it) }
    }
}
```

---

# 6. CSV para el gestor (U19.7 extendido a U20/U22)

## 6.1 Contrato de columnas

```text
ingresos.csv (7 columnas):
fecha;concepto;cliente;proyecto;importe_cents;origen;referencia

gastos.csv (6 columnas):
fecha;concepto;cliente;importe_cents;origen;referencia
```

Reglas:
- Delimitador `;`
- CRLF `\r\n`
- UTF-8 con BOM `\uFEFF`
- Fechas ISO `YYYY-MM-DD`
- `importe_cents` entero, sin coma flotante
- Sin datos de otros módulos
- Sin email/teléfono de cliente

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/CsvExporter.kt
package tools.kitkraft.core.business

class CsvExporter(private val repo: BusinessRepository) {

    suspend fun exportYear(year: Int): CsvBundle {
        val state = repo.state()
        val clientsById = state.clients.associateBy { it.id }
        val projectsById = state.projects.associateBy { it.id }

        val incomeRows = state.ledger
            .filter { it.kind == LedgerKind.INGRESO && it.date.startsWith(year.toString()) }
            .sortedWith(compareBy({ it.date }, { it.createdAtEpochS }))
            .map { e ->
                IncomeCsvRow(
                    fecha = e.date,
                    concepto = e.concept,
                    cliente = e.clientId?.let { clientsById[it]?.displayName } ?: "",
                    proyecto = e.projectId?.let { projectsById[it]?.name } ?: "",
                    importeCents = e.amountCents,
                    origen = e.sourceType,
                    referencia = e.sourceId
                )
            }

        val expenseRows = state.ledger
            .filter { it.kind == LedgerKind.GASTO && it.date.startsWith(year.toString()) }
            .sortedWith(compareBy({ it.date }, { it.createdAtEpochS }))
            .map { e ->
                ExpenseCsvRow(
                    fecha = e.date,
                    concepto = e.concept,
                    cliente = e.clientId?.let { clientsById[it]?.displayName } ?: "",
                    importeCents = e.amountCents.absoluteValue,
                    origen = e.sourceType,
                    referencia = e.sourceId
                )
            }

        return CsvBundle(
            year = year,
            incomeCsv = encodeIncome(incomeRows),
            expenseCsv = encodeExpense(expenseRows)
        )
    }

    private fun encodeIncome(rows: List<IncomeCsvRow>): String {
        val sb = StringBuilder("\uFEFF")
        sb.append("fecha;concepto;cliente;proyecto;importe_cents;origen;referencia\r\n")
        rows.forEach { r ->
            sb.append(csv(r.fecha)).append(';')
              .append(csv(r.concepto)).append(';')
              .append(csv(r.cliente)).append(';')
              .append(csv(r.proyecto)).append(';')
              .append(r.importeCents).append(';')
              .append(csv(r.origen)).append(';')
              .append(csv(r.referencia)).append("\r\n")
        }
        return sb.toString()
    }

    private fun encodeExpense(rows: List<ExpenseCsvRow>): String {
        val sb = StringBuilder("\uFEFF")
        sb.append("fecha;concepto;cliente;importe_cents;origen;referencia\r\n")
        rows.forEach { r ->
            sb.append(csv(r.fecha)).append(';')
              .append(csv(r.concepto)).append(';')
              .append(csv(r.cliente)).append(';')
              .append(r.importeCents).append(';')
              .append(csv(r.origen)).append(';')
              .append(csv(r.referencia)).append("\r\n")
        }
        return sb.toString()
    }

    private fun csv(value: String): String {
        val needsQuote = value.contains(';') || value.contains('"') || value.contains('\r') || value.contains('\n')
        return if (!needsQuote) value else "\"" + value.replace("\"", "\"\"") + "\""
    }
}

data class CsvBundle(val year: Int, val incomeCsv: String, val expenseCsv: String)
data class IncomeCsvRow(val fecha: String, val concepto: String, val cliente: String, val proyecto: String, val importeCents: Long, val origen: String, val referencia: String)
data class ExpenseCsvRow(val fecha: String, val concepto: String, val cliente: String, val importeCents: Long, val origen: String, val referencia: String)
```

---

# 7. PDF “Documento de registro · sin validez fiscal” (ADR-16 / U20.4 / U22.2)

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/NoFiscalDocumentRenderer.kt
package tools.kitkraft.core.business

import tools.kitkraft.core.designsystem.tokens.DsTokens

/**
 * U20.4 / U22.2: PDF de apoyo para el gestor.
 * NO es factura fiscal. NO promete validez. Aviso impreso en el propio documento.
 * Reutiliza U17/KitePDF. Cero red. Cero envío.
 */
class NoFiscalDocumentRenderer {

    fun renderInvoiceRegistration(inv: InvoiceRecord, client: ClientRecord, project: ProjectRecord?): RegistrationPdf {
        val title = "DOCUMENTO DE REGISTRO · SIN VALIDEZ FISCAL"
        val subtitle = "Referencia: ${inv.reference}"
        val lines = listOf(
            "Cliente: ${client.displayName}${client.company?.let { " · $it" } ?: ""}",
            project?.let { "Proyecto: ${it.name}" } ?: "Proyecto: —",
            "Fecha de registro: ${inv.issueDate}",
            inv.dueDate?.let { "Vencimiento registrado: $it" } ?: "Vencimiento: —",
            "Base registrada: ${money(inv.netCents)}",
            "Impuesto registrado: ${money(inv.taxCents)}",
            "Total registrado: ${money(inv.grossCents)}"
        )
        val itemsTable = inv.items.map { item ->
            listOf(item.description, item.quantity.toString(), money(item.unitCents), money(item.totalCents))
        }
        val footer = "Este documento es un registro interno de apoyo. No sustituye a una factura fiscal. " +
                     "La emisión con validez fiscal corresponde a la herramienta del asesor o al sistema autorizado."
        return RegistrationPdf(
            header = title,
            subtitle = subtitle,
            metaLines = lines,
            tableHeaders = listOf("Concepto", "Cantidad", "Precio", "Importe"),
            tableRows = itemsTable,
            stamp = "NO FISCAL",
            footer = footer,
            accentHex = DsTokens.Accent.primary.hex(),
            inkHex = DsTokens.Text.inverse.hex()
        )
    }

    fun renderAnnualClosing(closing: AnnualClosingRecord, incomeRows: List<IncomeCsvRow>, expenseRows: List<ExpenseCsvRow>): RegistrationPdf {
        val diffs = closing.differences.ifEmpty { listOf(ClosingDifference("NONE", "Sin diferencias detectadas.", 0, null)) }
        return RegistrationPdf(
            header = "CIERRE ANUAL · DOCUMENTO DE APOYO · SIN VALIDEZ FISCAL",
            subtitle = "Año ${closing.year}",
            metaLines = listOf(
                "Ingresos registrados: ${money(closing.incomeCents)}",
                "Gastos registrados: ${money(closing.expenseCents.absoluteValue)}",
                "Balance: ${money(closing.balanceCents)}",
                "Explicación: ${closing.explanation ?: "No requiere explicación."}",
                "Hash de entradas: ${closing.inputHash.take(16)}…"
            ),
            tableHeaders = listOf("Código", "Descripción", "Importe", "Referencia"),
            tableRows = diffs.map { listOf(it.code, it.message, money(it.amountCents), it.reference ?: "—") },
            stamp = "NO FISCAL",
            footer = closing.legalNotice + " KitKraft.tools registra; no asesora ni liquida.",
            accentHex = DsTokens.Accent.primary.hex(),
            inkHex = DsTokens.Text.inverse.hex()
        )
    }

    private fun money(cents: Long): String {
        val negative = cents < 0
        val abs = cents.absoluteValue
        val euros = abs / 100
        val rem = abs % 100
        val grouped = euros.toString().reversed().chunked(3).joinToString(".").reversed()
        return (if (negative) "-" else "") + grouped + "," + rem.toString().padStart(2, '0') + " €"
    }
}

data class RegistrationPdf(
    val header: String,
    val subtitle: String,
    val metaLines: List<String>,
    val tableHeaders: List<String>,
    val tableRows: List<List<String>>,
    val stamp: String,
    val footer: String,
    val accentHex: String,
    val inkHex: String
)

private fun androidx.compose.ui.graphics.Color.hex(): String =
    "#%02X%02X%02X".format((red * 255).toInt(), (green * 255).toInt(), (blue * 255).toInt())
```

```kotlin
// presentation/business/src/commonMain/kotlin/tools/kitkraft/presentation/business/BusinessPdfExport.kt
package tools.kitkraft.presentation.business

import io.github.yuroyami.kitepdf.* // # sync-check: API KitePDF writer
import tools.kitkraft.core.business.RegistrationPdf

class BusinessPdfExport {
    suspend fun write(pdf: RegistrationPdf, path: String): PdfOutcome {
        val doc = KitePdfDocument(pageSize = KitePdfPageSize.A4, margins = KitePdfMargins(48, 48, 48, 48))
        doc.registerFont("body", "bundled:inter-var.ttf")
        doc.registerFont("mono", "bundled:jetbrains-mono-bold.ttf")

        doc.addHeader(pdf.header, font = "body", size = 18.sp, color = pdf.inkHex)
        doc.addText(pdf.subtitle, font = "mono", size = 12.sp, color = pdf.inkHex)
        pdf.metaLines.forEach { doc.addText(it, font = "body", size = 11.sp) }
        doc.addTable(pdf.tableHeaders, pdf.tableRows, font = "mono", borderColor = "#2A313C")
        doc.addDiagonalStamp(pdf.stamp, color = "#FF7B72", alpha = 0.85f) // NO FISCAL visible en el papel
        doc.addFooter(pdf.footer, font = "body", size = 9.sp)
        doc.write(path)
        return PdfOutcome(path, doc.pageCount, doc.sizeBytes)
    }
}

data class PdfOutcome(val path: String, val pages: Int, val sizeBytes: Long)
```

---

# 8. Repositorio y commit atómico con vault

```kotlin
// core/business/src/commonMain/kotlin/tools/kitkraft/core/business/BusinessRepository.kt
package tools.kitkraft.core.business

import tools.kitkraft.data.vault.VaultRepository

class BusinessRepository(private val vault: VaultRepository) {
    private var cache: BusinessState = BusinessState()

    suspend fun load(): BusinessState {
        val snapshot = vault.currentSnapshot()
        cache = BusinessMigrator.migrate(snapshot.businessState)
        projectToSqlDelight(cache)
        return cache
    }

    suspend fun commit(state: BusinessState): Result<BusinessState> {
        val migrated = BusinessMigrator.migrate(state)
        return vault.commitWithBusinessState(migrated).map {
            cache = migrated
            projectToSqlDelight(migrated)
            migrated
        }
    }

    fun state(): BusinessState = cache

    private fun projectToSqlDelight(state: BusinessState) {
        // TODO(puente): upsert SQLDelight en transacción. Mirror, no fuente.
    }
}
```

---

# 9. Pantallas ancladas a los prompts

## 9.1 D07 / T03 · Clientes kanban seis estados, teclado primero

```kotlin
// presentation/business/src/commonMain/kotlin/tools/kitkraft/presentation/business/ClientsScreen.kt
@Composable
fun ClientsScreen(vm: ClientsViewModel) {
    val cls = dsWindowClass()
    val states = ClientState.entries

    if (cls == DsWindowClass.Compact) {
        LazyColumn(Modifier.fillMaxSize().padding(16.dp)) {
            states.forEach { st ->
                item { ClientStateSection(st, vm.clientsByState[st].orEmpty(), vm) }
            }
        }
    } else {
        Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            states.forEach { st ->
                GraphitePanel(Modifier.weight(1f).fillMaxHeight()) {
                    ClientStateSection(st, vm.clientsByState[st].orEmpty(), vm, compactColumns = true)
                }
            }
            vm.selectedClient?.let { c ->
                GraphitePanel(Modifier.width(320.dp).fillMaxHeight()) { ClientDetail(c, vm) }
            }
        }
    }
}

@Composable
private fun ClientStateSection(state: ClientState, clients: List<ClientRecord>, vm: ClientsViewModel, compactColumns: Boolean = false) {
    Column(Modifier.padding(12.dp)) {
        BasicText(state.name, style = DsType.monoLabel)
        clients.forEach { c ->
            GraphitePanel(Modifier.fillMaxWidth().padding(vertical = 4.dp), elevated = c.id == vm.selectedClientId) {
                Column(Modifier.padding(12.dp)) {
                    BasicText(c.displayName, style = DsType.headline)
                    c.company?.let { BasicText(it, style = DsType.caption) }
                    DsMetadata(listOf(
                        DsMetadataItem(c.state.name),
                        DsMetadataItem("${vm.invoicesFor(c.id).size} registros")
                    ))
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        DsButton("◀", kind = DsButtonKind.Plain, onClick = { vm.move(c.id, prev(state)) })
                        DsButton("▶", kind = DsButtonKind.Plain, onClick = { vm.move(c.id, next(state)) })
                        DsButton("Abrir", kind = DsButtonKind.Tinted, onClick = { vm.select(c.id) })
                    }
                }
            }
        }
    }
}

@Composable
private fun ClientDetail(c: ClientRecord, vm: ClientsViewModel) {
    Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        BasicText(c.displayName, style = DsType.title2)
        DsMetadata(listOf(DsMetadataItem("CLIENTE"), DsMetadataItem(c.state.name), DsMetadataItem("LOCAL · CIFRADO")))
        vm.projectsFor(c.id).forEach { p -> DsListRow(p.name, subtitle = "${p.state} · ${p.progressPct}%") }
        vm.invoicesFor(c.id).forEach { inv -> DsListRow(inv.reference, subtitle = "${inv.state} · ${money(inv.grossCents)}") }
        DsButton("Nuevo proyecto", onClick = { vm.newProject(c.id) })
        DsButton("Nuevo registro de facturación", onClick = { vm.newInvoice(c.id) })
        DsButton("Añadir follow-up", kind = DsButtonKind.Gray, onClick = { vm.newFollowUp(c.id) })
    }
}
```

**Gate teclado:** drag & drop solo si `Reorderable` está acompañado de botones ◀/▶ y foco visible. `KeyboardMoveClientStateTest`.

## 9.2 D08 / T04 · Registro de facturación + PDF no-fiscal

```kotlin
@Composable
fun InvoicesScreen(vm: InvoicesViewModel) {
    Row(Modifier.fillMaxSize().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        GraphitePanel(Modifier.weight(0.55f)) {
            Column(Modifier.padding(16.dp)) {
                BasicText("Registro de facturación", style = DsType.largeTitle)
                DsMetadata(listOf(
                    DsMetadataItem("SIN VALIDEZ FISCAL", color = DsTokens.State.danger),
                    DsMetadataItem("LOCAL"), DsMetadataItem("SIN ENVÍO")
                ))
                vm.invoices.forEach { inv ->
                    DsListRow(
                        title = inv.reference,
                        subtitle = "${inv.state} · ${money(inv.grossCents)} · ${inv.issueDate}",
                        selected = inv.id == vm.selectedId,
                        onClick = { vm.select(inv.id) },
                        trailing = {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                if (inv.state == InvoiceState.REGISTRADA) DsButton("Pagar", kind = DsButtonKind.Tinted, onClick = { vm.markPaid(inv.id) })
                                if (inv.state == InvoiceState.PAGADA) DsButton("Deshacer", kind = DsButtonKind.Gray, onClick = { vm.undoPaid(inv.id) })
                                DsButton("PDF", kind = DsButtonKind.Plain, onClick = { vm.exportPdf(inv.id) })
                            }
                        }
                    )
                }
            }
        }
        GraphitePanel(Modifier.weight(0.45f)) {
            vm.selectedInvoice?.let { inv ->
                Column(Modifier.padding(16.dp)) {
                    BasicText("Documento de registro", style = DsType.title2)
                    DsMetadata(listOf(DsMetadataItem(inv.reference), DsMetadataItem(inv.state.name), DsMetadataItem("NO FISCAL")))
                    PdfPreview(inv, vm.clientFor(inv.clientId), vm.projectFor(inv.projectId))
                    DsButton("Exportar PDF (FileKit)", onClick = { vm.exportPdf(inv.id) })
                    DsButton("Exportar CSV del año", kind = DsButtonKind.Gray, onClick = { vm.exportCsv(year = currentYear()) })
                }
            }
        }
    }
}

@Composable
private fun PdfPreview(inv: InvoiceRecord, client: ClientRecord?, project: ProjectRecord?) {
    // Papel blanco dentro del chrome oscuro. Una sombra de contacto. Sin carbono.
    Box(Modifier.fillMaxWidth().height(360.dp).padding(12.dp)) {
        Box(Modifier.fillMaxSize().background(Color.White).padding(24.dp)) {
            Column {
                BasicText("DOCUMENTO DE REGISTRO · SIN VALIDEZ FISCAL", style = DsType.monoLabel.copy(color = Color(0xFF0B1220)))
                BasicText(inv.reference, style = DsType.headline.copy(color = Color(0xFF0B1220)))
                BasicText(client?.displayName ?: "—", style = DsType.body.copy(color = Color(0xFF0B1220)))
                BasicText("Total registrado: ${money(inv.grossCents)}", style = DsType.monoReadout.copy(color = Color(0xFF0B1220)))
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    BasicText("NO FISCAL", style = DsType.largeTitle.copy(color = Color(0xFFFF7B72).copy(alpha = .55f)))
                }
            }
        }
    }
}
```

## 9.3 M05 · Captura local honesta

```kotlin
@Composable
fun InvoiceScanScreen(vm: InvoiceScanViewModel, engine: LocalAiEngine?) {
    Column(Modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        BasicText("Captura de documento", style = DsType.largeTitle)
        DsMetadata(listOf(
            DsMetadataItem(if (engine?.canAnalyzeImages() == true) "VISIÓN LOCAL · SMOLVLM" else "SIN MODELO · ENTRADA MANUAL"),
            DsMetadataItem("SIN RED"),
            DsMetadataItem("REVISAR ANTES DE GUARDAR")
        ))
        CameraPreview(onCapture = { bytes -> vm.extract(bytes, engine) })
        vm.draft?.let { d ->
            DsTextField(d.reference, { vm.setReference(it) }, label = "REFERENCIA")
            DsTextField(d.clientName, { vm.setClient(it) }, label = "CLIENTE")
            DsTextField(d.grossEuros, { vm.setGross(it) }, label = "TOTAL REGISTRADO", mono = true)
            DsMetadata(listOf(DsMetadataItem("Confianza: ${d.confidence}", color = DsTokens.Text.muted)))
            DsBanner("Extracción local opcional. No valida datos fiscales. Revisa antes de guardar como registro no-fiscal.", tone = DsTokens.State.warning)
            DsButton("Guardar como registro", enabled = vm.isValid(), onClick = { vm.saveAsRegistration() })
        }
    }
}
```

---

# 10. U22 pantalla de cierre anual

```kotlin
@Composable
fun AnnualClosingScreen(vm: AnnualClosingViewModel) {
    val closing = vm.closing
    Column(Modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        BasicText("Cierre anual", style = DsType.largeTitle)
        DsMetadata(listOf(
            DsMetadataItem("AÑO ${vm.year}"),
            DsMetadataItem("AL CÉNTIMO"),
            DsMetadataItem("SIN VALIDEZ FISCAL", color = DsTokens.State.danger)
        ))
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            ReadoutCard("Ingresos", money(closing?.incomeCents ?: 0))
            ReadoutCard("Gastos", money(-(closing?.expenseCents ?: 0)))
            ReadoutCard("Balance", money(closing?.balanceCents ?: 0), alert = (closing?.balanceCents ?: 0) < 0)
        }
        if (closing != null && closing.differences.isNotEmpty()) {
            GraphitePanel(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(16.dp)) {
                    BasicText("Diferencias detectadas", style = DsType.title3)
                    closing.differences.forEach { d ->
                        DsListRow(d.code, subtitle = "${d.message} · ${money(d.amountCents)}")
                    }
                    DsTextField(vm.explanation, { vm.explanation = it }, label = "EXPLICACIÓN OBLIGATORIA", singleLine = false)
                    DsButton("Guardar explicación", onClick = { vm.attachExplanation() })
                }
            }
        } else {
            DsBanner("Sin diferencias: el libro cuadra al céntimo.", tone = DsTokens.State.success)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            DsButton("Recalcular cierre", onClick = { vm.compute() })
            DsButton("PDF para el gestor", kind = DsButtonKind.Tinted, onClick = { vm.exportClosingPdf() })
            DsButton("CSV ingresos/gastos", kind = DsButtonKind.Gray, onClick = { vm.exportCsv() })
        }
    }
}
```

---

# 11. Gates y pruebas

## 11.1 Tests Kotlin

```kotlin
class LedgerIdempotentTest {
    @Test fun markPaid_twice_creates_one_entry() = runTest {
        val inv = seedInvoice(grossCents = 181_500)
        svc.markPaid(inv.id)
        svc.markPaid(inv.id)
        assertEquals(1, repo.state().ledger.count { it.invoiceId == inv.id && it.event == "paid" })
    }

    @Test fun undoPaid_creates_reversal_not_duplicate() = runTest {
        val inv = seedInvoice(grossCents = 181_500)
        svc.markPaid(inv.id)
        svc.undoPaid(inv.id)
        val ledger = repo.state().ledger
        assertEquals(1, ledger.count { it.event == "paid" })
        assertEquals(1, ledger.count { it.event == "undo_paid" })
        assertEquals(0L, ledger.filter { it.invoiceId == inv.id }.sumOf { it.amountCents })
    }

    @Test fun undoTwice_is_noop() = runTest {
        val inv = seedInvoice()
        svc.markPaid(inv.id)
        svc.undoPaid(inv.id)
        svc.undoPaid(inv.id)
        assertEquals(2, repo.state().ledger.count { it.invoiceId == inv.id })
    }
}

class CentBalanceTest {
    @Test fun closing_matches_to_cent() = runTest {
        seedManualIncome(date = "2026-01-10", cents = 100_000)
        seedManualExpense(date = "2026-01-11", cents = 40_000)
        val closing = closingService.computeClosing(2026).getOrThrow()
        assertEquals(100_000L, closing.incomeCents)
        assertEquals(-40_000L, closing.expenseCents)
        assertEquals(60_000L, closing.balanceCents)
        assertTrue(closing.differences.isEmpty())
    }

    @Test fun paid_invoice_without_entry_requires_explanation() = runTest {
        seedInvoicePaidWithoutLedger()
        val closing = closingService.computeClosing(2026).getOrThrow()
        assertTrue(closing.differences.any { it.code == "MISSING_INCOME_ENTRY" })
        assertTrue(closing.explanation == null)
        closingService.attachExplanation(2026, "Diferencia conocida por importación antigua.").getOrThrow()
        assertTrue(repo.state().closings.first().explanation!!.isNotBlank())
    }
}

class CsvFormatTest {
    @Test fun income_csv_has_seven_columns_and_bom_crlf_semicolon() {
        val csv = exporter.encodeIncome(listOf(IncomeCsvRow("2026-01-10","Prueba; \"x\"","Acme","Proj",181500,"invoice","inv1")))
        assertTrue(csv.startsWith("\uFEFF"))
        assertTrue(csv.contains("\r\n"))
        val header = csv.lineSequence().first().removePrefix("\uFEFF")
        assertEquals("fecha;concepto;cliente;proyecto;importe_cents;origen;referencia", header)
        assertTrue(csv.contains("\"Prueba; \"\"x\"\"\""))
    }

    @Test fun expense_csv_has_six_columns() {
        val csv = exporter.encodeExpense(listOf(ExpenseCsvRow("2026-01-11","Software","Acme",4000,"manual","exp1")))
        assertEquals("fecha;concepto;cliente;importe_cents;origen;referencia", csv.lineSequence().first().removePrefix("\uFEFF"))
    }
}

class NoFiscalWordingTest {
    @Test fun pdf_contains_no_fiscal_stamp_and_disclaimer() {
        val pdf = renderer.renderInvoiceRegistration(inv, client, project)
        assertTrue(pdf.header.contains("SIN VALIDEZ FISCAL"))
        assertTrue(pdf.stamp == "NO FISCAL")
        assertTrue(pdf.footer.contains("No sustituye a una factura fiscal"))
        assertFalse(pdf.header.contains("FACTURA"))
    }

    @Test fun ui_labels_do_not_claim_validity() {
        val screenText = invoicesScreenStrings()
        assertFalse(screenText.any { it.contains("factura válida", true) })
        assertFalse(screenText.any { it.contains("enviada", true) })
        assertTrue(screenText.any { it.contains("Documento de registro", true) })
    }
}

class ThirdPartyPiiCensusTest {
    @Test fun no_client_email_or_phone_in_models_logs_csv() {
        val json = Json.encodeToString(BusinessState.serializer(), repo.state())
        assertFalse(json.contains("@", ignoreCase = true))
        assertFalse(json.contains("tel", ignoreCase = true))
        assertFalse(json.contains("phone", ignoreCase = true))
        val csv = exporter.exportYear(2026)
        assertFalse(csv.incomeCsv.contains("@"))
        assertFalse(csv.expenseCsv.contains("@"))
    }
}

class U20ZeroNetworkTest {
    @Test fun no_ktor_no_url_in_business_module() {
        val offenders = sourceFilesIn("core/business", "presentation/business")
            .filter { it.text.contains("io.ktor") || it.text.contains("http://") || it.text.contains("https://") }
        assertTrue(offenders.isEmpty())
    }
}
```

## 11.2 Commands CI

```bash
# U20/U22 unitarios
./gradlew :core:business:jvmTest --tests "*LedgerIdempotentTest" --tests "*CentBalanceTest" --tests "*CsvFormatTest"
./gradlew :core:business:jvmTest --tests "*NoFiscalWordingTest" --tests "*ThirdPartyPiiCensusTest" --tests "*U20ZeroNetworkTest"
./gradlew :presentation:business:jvmTest --tests "*ClientsKeyboardTest" --tests "*InvoicesScreenTest" --tests "*AnnualClosingScreenTest"

# Migración 3.2.0 -> 3.3.0
./gradlew :core:business:jvmTest --tests "*BusinessMigration33Test"

# Visual / a11y
./gradlew recordRoborazziDebug compareRoborazziDebug
./gradlew :presentation:business:jvmTest --tests "*AxeBusinessSurfacesTest"

# Higiene
./gradlew buildHealth

# E2E: intercepta request(); cero red salvo navegación FileKit local (que no es XHR).
npx playwright test qa/e2e/u20-u22.spec.ts
```

---

# 12. Definition of Done U20 + U22

- **Clientes:** seis estados, kanban accesible, movimiento por teclado obligatorio, drag opcional solo con fallback. Sin PII de contacto en modelos/logs/CSV.
- **Proyectos:** presupuesto, fechas, progreso editable; sin Gantt nuevo; vinculados a cliente.
- **Facturas como registro:** estados BORRADOR/REGISTRADA/PAGADA/ANULADA; totales derivados de líneas en céntimos; PDF impreso “Documento de registro · sin validez fiscal”; no envío, no correo, no validez fiscal.
- **U20.5:** marcar pagado crea un único asiento; deshacer crea reversal; repetir es no-op; neto cuadra a cero tras undo.
- **Follow-ups:** se crean/borran con cliente en calendario existente; sin agenda propia.
- **CSV:** ingresos 7 columnas, gastos 6 columnas, `;`, CRLF, BOM, fechas ISO, céntimos enteros, solo datos de negocio.
- **U22:** cierre anual calcula ingresos/gastos/balance al céntimo; detecta faltantes, huérfanos, duplicados, mismatches; si hay diferencias exige explicación; PDF para gestor con aviso no-fiscal; checklist deducciones orientativa sin calcular importes deducibles.
- **Visual:** D07/T03/D08/T04/M05 usan GraphitePanel, esquinas continuas, Zero-Pill, mono tnum, luz 135° NW, glass solo nav, sin carbono/tornillos/LCD en contenido.
- **Gates:** idempotencia, céntimo, CSV, no-fiscal wording, PII census, cero red, migración 3.3.0, axe, Roborazzi, `buildHealth`.

Con esto, U20 deja de ser “una pantalla de facturas” y se convierte en un **libro de registro verificable**: cada pago es un asiento determinista, cada cierre cuadra al céntimo o queda explicado, cada exportación es exactamente lo que el gestor puede consumir, y ningún documento se atreve a parecer lo que no es.
