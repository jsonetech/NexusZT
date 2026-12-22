# DESIGN.md — Contrato de diseño visual de NexusZT

**Versión 3.1 · 22-12-2026 · Vinculante para `ui/` de `jsonetech/NexusZT`**

Stack obligatorio: HTML, CSS y módulos ES nativos, servidos embebidos por el gateway Rust (axum). Sin bundler, sin `npm install`, sin framework, sin CDN. Tests con `node --test` (Node 22).

---

## 0. Autoridad y lectura

**Palabras normativas.** DEBE y NO DEBE son obligatorias y bloquean el merge. DEBERÍA admite excepción justificada en el PR. PUEDE es opcional.

**Estado de cada norma.** Una norma sin marca rige todo código nuevo o modificado desde hoy. **[Objetivo]** señala lo que todavía no existe. **[Defecto]** señala código actual que incumple y tiene entrada en §18.

**Precedencia.** WCAG 2.2 AA → este documento → el manifest del widget → preferencia del autor.

**Implementación.** El código de §27 es la forma normativa de §4–§11; si un texto y el código discrepan, se abre un PR que corrija uno de los dos.

**Cambios de 3.0.** Añade los temas "sistema" y alto contraste, densidades como tokens, CSS de todos los componentes base, los nueve símbolos del Sello, la Cadena, el sprite de iconos, la prueba de contraste completa y §20–§27.

**Cambios de 3.1.** Corrige incumplimientos de la 3.0 (literales y primitivos en componentes, tamaños fuera de escala, pares de contraste sin probar, tonos del Sello distintos de §10.2). Añade tamaños del Sello, seis componentes, textos en tres idiomas y las puertas ejecutables de §28.

**Base de verificación.** Medidas y lecturas tomadas sobre el commit remoto `6aad99d`. Cambios locales sin publicar no se han revisado.

| § | Contenido | § | Contenido |
|---|---|---|---|
| 1 | Esencia | 11 | Componentes |
| 2 | Marca | 12 | Widgets |
| 3 | Arquitectura CSS | 13 | Shell y pantallas |
| 4 | Color | 14 | Voz y contenido |
| 5 | Tipografía | 15 | Accesibilidad |
| 6 | Espacio, forma, profundidad | 16 | Industrias y temas |
| 7 | Materiales | 17 | Impresión y evidencia |
| 8 | Iconografía | 18 | Deuda y migración |
| 9 | Movimiento | 19 | Verificación y definición de hecho |
| 10 | El Sello y la Cadena | 20–21 | Estados y teclado |
| 22–23 | Datos y microcopy | 24–25 | Pantallas, tema, arranque |
| 26 | Antipatrones | 27 | Implementación de referencia |
| 28 | Puertas ejecutables | A | Anexos |

---

## 1. Esencia: el instrumento sellado

NexusZT es un instrumento de precisión cerrado con tornillos a la vista. Si alguien lo abre, se nota. Esa es la promesa del producto y de su diseño.

| Elemento físico | Significado | Dónde aparece |
|---|---|---|
| Cabeza de tornillo hexalobular | Sellado, inviolabilidad | Marca, Sello |
| Carbono 3K | Chasis, estructura | Barra superior y marco |
| Platino | Marco de lo que ya es evidencia | Sello, certificado |
| Cobalto | Acción de la persona | Botón primario, selección, foco |
| Luz de estado | Un veredicto real | LED del Sello |
| Papel | El artefacto que sale del instrumento | Certificado e impresión |

**Cinco reglas de carácter**

1. **La evidencia es la protagonista.** En cada pantalla, lo registrado y su estado pesan más que cualquier adorno.
2. **Una sola pieza espectacular:** el Sello (§10). El resto es sobrio.
3. **El material indica jerarquía.** Solo el chasis y el Sello tienen textura. El contenido va sobre superficies lisas.
4. **El color significa algo.** Cobalto se puede tocar; verde, ámbar y rojo son estados. No hay color decorativo en contenido.
5. **Nada finge.** Sin LED encendido sin dato, sin "verificado" sin verificación, sin medidores inventados.

**No es:** un panel cripto, una estética gamer de neón, una plantilla de tarjetas idénticas ni un simulador de hardware donde cada botón es una tecla.

---

## 2. Marca

### 2.1 Nombre
En texto: **NexusZT**. En el logotipo: `NEXUS·ZT` con el punto dibujado, no tecleado. `NEXUS-ZT` queda solo para identificadores técnicos (binarios, variables, `aria-label` heredados). [Defecto D9]

### 2.2 Símbolo: la cabeza sellada

Disco (platino) con cavidad hexalobular recortada y núcleo cobalto. Se lee como un tornillo de seguridad y como un nodo cerrado. **Propuesta nueva: requiere tu aprobación y una búsqueda de marcas antes de registrarla.**

```svg
<!-- file: ui/brand/mark.svg -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="currentColor" fill-rule="evenodd" d="M12 1a11 11 0 1 0 0 22a11 11 0 1 0 0-22ZM12.00 4.55L12.63 4.76L13.18 5.33L13.58 6.11L13.86 6.90L14.08 7.53L14.38 7.89L14.83 7.96L15.49 7.84L16.31 7.69L17.19 7.65L17.95 7.83L18.45 8.28L18.59 8.93L18.37 9.68L17.89 10.42L17.34 11.06L16.91 11.57L16.75 12.00L16.91 12.43L17.34 12.94L17.89 13.58L18.37 14.32L18.59 15.07L18.45 15.72L17.95 16.17L17.19 16.35L16.31 16.31L15.49 16.16L14.83 16.04L14.38 16.11L14.08 16.47L13.86 17.10L13.58 17.89L13.18 18.67L12.63 19.24L12.00 19.45L11.37 19.24L10.82 18.67L10.42 17.89L10.14 17.10L9.92 16.47L9.62 16.11L9.17 16.04L8.51 16.16L7.69 16.31L6.81 16.35L6.05 16.17L5.55 15.73L5.41 15.07L5.63 14.32L6.11 13.58L6.66 12.94L7.09 12.43L7.25 12.00L7.09 11.57L6.66 11.06L6.11 10.42L5.63 9.68L5.41 8.93L5.55 8.28L6.05 7.83L6.81 7.65L7.69 7.69L8.51 7.84L9.17 7.96L9.63 7.89L9.92 7.53L10.14 6.90L10.42 6.11L10.82 5.33L11.37 4.76Z"/>
  <circle cx="12" cy="12" r="2.2" fill="var(--nx-mark-core, #38bdf8)"/>
</svg>
```

| Regla | Valor |
|---|---|
| Archivo | `ui/brand/mark.svg` [Objetivo] |
| Tamaños | 16, 20, 24, 32, 48, 96 px; a 16 px se omite el núcleo |
| Área de respeto | 1/4 del diámetro por cada lado |
| Color | `currentColor`; núcleo cobalto; monocromo en impresión |
| Prohibido | rotar (salvo la animación del Sello), deformar, sombrear, degradar, meter texto dentro |

### 2.3 Logotipo
Símbolo + `NEXUS·ZT` en Orbitron 600, interletrado `0.08em`, altura de mayúsculas igual al 50 % del símbolo, separación `--sys-space-3`. Descriptor opcional en Geist 400: "Evidencia verificable" (sustituye a "Zero-Trust Gateway" en pantallas de producto). [Objetivo]

### 2.4 Herencia que no es marca de NexusZT
La tecla **K**, la tecla **⌘**, el nombre "KitKraft" y el medallón `NX` son de otra identidad o provisionales. NO DEBEN usarse como logotipo, favicon ni imagen principal. Las texturas pueden reutilizarse como material si tienes los derechos. El término **Torx** es marca de un tercero: en textos públicos se dice "hexalobular". [Defecto D9]

---

## 3. Arquitectura CSS

### 3.1 Archivos

```
ui/design/
  layers.css        orden de capas e @import
  tokens.ref.css    primitivos y escalas
  tokens.sys.css    semántica por tema
  base.css  layout.css  components.css  seal.css  print.css
  seal.js  icon.js  icons.svg
  locales/{es,ca,en}.json
```

### 3.2 Capas

```css
@layer reset, tokens, base, layout, components, patterns, themes, utilities, print;
@import url("./tokens.ref.css") layer(tokens);
```

Lo que no está en capa gana a todo lo que sí. Por eso cada hoja heredada DEBE entrar entera con `layer()` en un mismo PR con snapshot, nunca a medias.

### 3.3 Tres niveles de token

| Nivel | Prefijo | Quién lo lee |
|---|---|---|
| Primitivo | `--ref-*` | solo `tokens.sys.css` |
| Semántico | `--sys-*` | componentes y layout |
| Componente | `--cmp-*` | su componente |

Las escalas que no cambian con el tema (espacio, radio, tipografía, movimiento, apilado) son `--sys-*` aunque se declaren con literales en `tokens.ref.css`.

`--ds-*` es el sistema heredado. Código nuevo NO DEBE usarlo; la migración es por componente (§18). Los alias `--color-*` de `console-shell.css` NO DEBEN usarse: se declaran con `@theme inline`, sintaxis de Tailwind que el CSS nativo ignora. [Defecto D6]

### 3.4 Reglas de escritura
- Fuera de `tokens.ref.css` NO DEBE haber colores, radios, sombras ni duraciones literales. [Defecto D7: 130 colores literales en `styles.css`]
- Clases nuevas: `nx-bloque__elemento`, estados por atributo (`[data-state]`, `aria-*`), no por clase inventada.
- Especificidad ≤ una clase; agrupar con `:where()`. Sin `!important` fuera de accesibilidad.
- DOM con `createElement`, `createElementNS` y `textContent`. Sin HTML sinks.
- **Todo archivo nuevo DEBE registrarse en `routes/ui.rs`**: la UI va embebida en el binario.

---

## 4. Color

### 4.1 Primitivos y semántica

```css
/* file: ui/design/tokens.ref.css */
:root {
  --ref-carbon-950: #06090e; --ref-carbon-900: #0e1218; --ref-carbon-850: #141922; --ref-carbon-800: #1c2330;
  --ref-paper-200: #e8edf3; --ref-paper-100: #f2f5f9; --ref-paper-0: #ffffff;
  --ref-ink-50: #f1f7ff; --ref-ink-300: #9ab4d0; --ref-ink-500: #768da8;
  --ref-ink-900: #0b1220; --ref-ink-800: #152033; --ref-ink-700: #1e293b;
  --ref-steel-500: #6b7c96; --ref-steel-600: #64748b;
  --ref-cobalt-300: #38bdf8; --ref-cobalt-600: #2563eb; --ref-cobalt-700: #1d4ed8; --ref-cobalt-800: #1e40af; --ref-cobalt-link: #0b4fcb;
  --ref-green-400: #3fb950; --ref-green-800: #125f29;
  --ref-amber-400: #f59e0b; --ref-amber-800: #7a4900;
  --ref-red-300: #ff8e86; --ref-red-800: #a11f15;
  --ref-blue-200: #afc6ff;
  --ref-line-on-dark: rgba(196, 214, 236, 0.16);
  --ref-line-on-light: rgba(11, 18, 32, 0.12);
}
```

```css
/* file: ui/design/tokens.sys.css */
:root {
  color-scheme: dark;
  --sys-canvas: var(--ref-carbon-900);
  --sys-surface: var(--ref-carbon-850);
  --sys-raised: var(--ref-carbon-800);
  --sys-well: var(--ref-carbon-950);
  --sys-text: var(--ref-ink-50);
  --sys-text-2: var(--ref-ink-300);
  --sys-text-3: var(--ref-ink-500);
  --sys-link: var(--ref-cobalt-300);
  --sys-action: var(--ref-cobalt-600);
  --sys-action-hover: var(--ref-cobalt-700);
  --sys-action-press: var(--ref-cobalt-800);
  --sys-on-action: var(--ref-paper-0);
  --sys-ok: var(--ref-green-400);
  --sys-warn: var(--ref-amber-400);
  --sys-danger: var(--ref-red-300);
  --sys-info: var(--ref-blue-200);
  --sys-line: var(--ref-line-on-dark);
  --sys-border-control: var(--ref-steel-500);
  --sys-focus: var(--ref-cobalt-300);
}
:root[data-theme="light"] {
  color-scheme: light;
  --sys-canvas: var(--ref-paper-200);
  --sys-surface: var(--ref-paper-100);
  --sys-raised: var(--ref-paper-0);
  --sys-well: var(--ref-paper-200);
  --sys-text: var(--ref-ink-900);
  --sys-text-2: var(--ref-ink-800);
  --sys-text-3: var(--ref-ink-700);
  --sys-link: var(--ref-cobalt-link);
  --sys-ok: var(--ref-green-800);
  --sys-warn: var(--ref-amber-800);
  --sys-danger: var(--ref-red-800);
  --sys-info: var(--ref-cobalt-link);
  --sys-line: var(--ref-line-on-light);
  --sys-border-control: var(--ref-steel-600);
  --sys-focus: var(--ref-cobalt-link);
}
```

Sin atributo `data-theme`, la aplicación sigue al sistema (§25, §27.1). El tema claro DEBE ser completo, no una inversión parcial.

### 4.2 Contraste medido

Peor caso de cada par, calculado con la fórmula WCAG a partir de los bloques de §4.1.

| Par | Mínimo | Oscuro | Claro |
|---|---|---|---|
| `--sys-text` sobre canvas, surface y raised | 4.5:1 | 14.63 | 15.90 |
| `--sys-text-2` sobre canvas, surface y raised | 4.5:1 | 7.36 | 13.87 |
| `--sys-text-3` sobre canvas, surface y raised | 4.5:1 | 4.61 | 12.43 |
| `--sys-link` sobre canvas, surface y raised | 4.5:1 | 7.36 | 5.96 |
| `--sys-ok` sobre canvas, surface y raised | 4.5:1 | 6.20 | 6.62 |
| `--sys-warn` sobre canvas, surface y raised | 4.5:1 | 7.34 | 6.42 |
| `--sys-danger` sobre canvas, surface y raised | 4.5:1 | 7.10 | 6.55 |
| `--sys-info` sobre canvas, surface y raised | 4.5:1 | 9.26 | 5.96 |
| `--sys-ok` sobre su relleno al 12 % | 4.5:1 | 5.77 | 5.92 |
| `--sys-warn` sobre su relleno al 12 % | 4.5:1 | 6.71 | 5.75 |
| `--sys-danger` sobre su relleno al 12 % | 4.5:1 | 6.50 | 5.74 |
| `--sys-info` sobre su relleno al 12 % | 4.5:1 | 7.99 | 5.32 |
| `--sys-on-action` sobre `--sys-action` | 4.5:1 | 5.17 | 5.17 |
| `--sys-on-action` sobre `--sys-action-hover` | 4.5:1 | 6.70 | 6.70 |
| `--sys-on-action` sobre `--sys-action-press` | 4.5:1 | 8.72 | 8.72 |
| `--sys-border-control` contra canvas, surface, raised y well | 3.0:1 | 3.71 | 4.04 |
| `--sys-focus` contra canvas, surface y raised | 3.0:1 | 7.36 | 5.96 |

### 4.3 Reglas
- `--sys-action` es **fondo** de acción. NO DEBE usarse como color de texto (≈3:1 en oscuro). El texto cobalto es `--sys-link`.
- `--sys-line` separa visualmente; NO DEBE ser el único límite de un control. Para eso, `--sys-border-control`.
- `--sys-text-3` solo para metadatos, nunca para instrucciones ni errores.
- Relleno de estado: `color-mix(in srgb, var(--sys-ok) 12%, var(--sys-surface))`.
- Reparto orientativo por pantalla: 90 % neutros, ≤ 8 % cobalto, estados solo donde hay estado.
- Un botón primario por región.

---

## 5. Tipografía

| Familia | Token | Uso permitido |
|---|---|---|
| Geist | `--sys-font-ui` | toda la interfaz |
| JetBrains Mono | `--sys-font-data` | hashes, IDs, código, columnas numéricas |
| Orbitron | `--sys-font-brand` | logotipo y rótulo del Sello; en ningún otro sitio [Defecto D8] |

Fallbacks: `system-ui, sans-serif` y `ui-monospace, monospace`. Fuentes autoalojadas, `font-display: swap`, subconjunto latino (cubre es, ca, en).

| Rol | Token `--sys-type-*` | Tamaño / interlínea | Peso |
|---|---|---|---|
| Cifra principal | `display` | 2.25rem / 1.1 | 600 |
| Título de pantalla | `title` | 1.5rem / 1.25 | 600 |
| Título de panel | `heading` | 1.125rem / 1.35 | 600 |
| Cuerpo | `body` | 0.9375rem / 1.5 | 400 |
| Control y tabla | `ui` | 0.875rem / 1.4 | 500 |
| Metadato | `meta` | 0.75rem / 1.35 | 500 |

```css
/* file: ui/design/tokens.ref.css */
:root {
  --sys-font-ui: "Geist", system-ui, sans-serif;
  --sys-font-data: "JetBrains Mono", ui-monospace, monospace;
  --sys-font-brand: "Orbitron", "Geist", sans-serif;
  --sys-type-display: 600 2.25rem/1.1 var(--sys-font-ui);
  --sys-type-title: 600 1.5rem/1.25 var(--sys-font-ui);
  --sys-type-heading: 600 1.125rem/1.35 var(--sys-font-ui);
  --sys-type-body: 400 0.9375rem/1.5 var(--sys-font-ui);
  --sys-type-ui: 500 0.875rem/1.4 var(--sys-font-ui);
  --sys-type-meta: 500 0.75rem/1.35 var(--sys-font-ui);
  --sys-type-brand: 600 0.875rem/1.4 var(--sys-font-brand);
  --sys-size-input: 1rem;
  --sys-size-data: 0.75rem;
}
```

- Seis tamaños y ninguno más. [Defecto D8: unas veinte medidas distintas hoy]
- Mínimo 12 px. Campos de entrada ≥ 16 px en móvil para evitar el zoom automático.
- Datos con `font-variant-numeric: tabular-nums`.
- Frases en minúscula con mayúscula inicial. Sin rótulos en mayúsculas, salvo el logotipo.
- Prosa ≤ 70ch.

---

## 6. Espacio, forma y profundidad

### 6.1 Espacio (base 4 px)

```css
/* file: ui/design/tokens.ref.css */
:root {
  --sys-space-1: 4px;  --sys-space-2: 8px;  --sys-space-3: 12px; --sys-space-4: 16px;
  --sys-space-5: 24px; --sys-space-6: 32px; --sys-space-7: 48px; --sys-space-8: 64px;
  --sys-radius-control: 8px; --sys-radius-panel: 12px; --sys-radius-shell: 20px; --sys-radius-pill: 999px;
  --sys-z-sticky: 10; --sys-z-dropdown: 20; --sys-z-overlay: 30; --sys-z-dialog: 40; --sys-z-toast: 50;
  --sys-elevation-1: 0 1px 2px rgba(0,0,0,.45);
  --sys-elevation-2: 0 12px 32px rgba(0,0,0,.45);
  --sys-dur-fast: 120ms; --sys-dur-base: 240ms; --sys-dur-seal: 420ms;
  --sys-ease: cubic-bezier(.25,.8,.25,1); --sys-ease-settle: cubic-bezier(.22,1,.36,1);
}
```

### 6.2 Densidad

| Modo | Activación | Alto de control | Fila | Objetivo táctil |
|---|---|---|---|---|
| Consola | por defecto, puntero fino | 36 px | 40 px | ≥ 24 px |
| Táctil | `pointer: coarse` | 44 px | 48 px | ≥ 44 px |
| Campo | `[data-density="field"]` | 56 px | 64 px | ≥ 48 px |

### 6.3 Grid
| Clase | Ancho | Columnas | Margen | Canal |
|---|---|---|---|---|
| móvil | < 768 | 1 | 16 px | 8 px |
| tableta | 768–1199 | 6 | 24 px | 8 px |
| escritorio | ≥ 1200 | 12 | 32 px | 8 px |

Coincide con `ui/grid/breakpoints.js`. Ancho máximo 1600 px. Fila del grid: `--nx-grid-row-height: 22px`. Los widgets se adaptan por *container query*: compacto < 420 px, amplio ≥ 420 px. Sin scroll horizontal a 320 px.

### 6.4 Forma y profundidad
- El radio crece con el tamaño del contenedor: control 8, panel 12, chasis 20.
- Tres niveles: **plano** (línea), **apoyado** (`elevation-1`), **flotante** (`elevation-2`, solo palette, diálogo, toast y arrastre).
- Un panel NO DEBE contener otro panel con sombra: dentro se separa con línea o espacio.

---

## 7. Materiales

| Material | Activo | Permitido en | Fallback |
|---|---|---|---|
| Carbono 3K | `tex-carbon-3k.webp` | barra superior, marco exterior, fondo del acceso | `--ref-carbon-900` |
| Platino | `tex-platinum-135.webp` | aro del Sello, borde del certificado | línea sólida |
| Luz | `sprite-led-glow.webp` | LED del Sello y estado de anclaje | círculo plano |

- Máximo un material con textura grande visible además del Sello.
- NO DEBE haber texto de lectura sobre textura sin una placa sólida debajo.
- Luz desde arriba a la izquierda (135°) en todos los biseles.
- Metal líquido, vidrio, odómetros y efectos de inclinación: prohibidos en superficies de datos.
- En `prefers-contrast: more`, `forced-colors` e impresión, las texturas desaparecen.

---

## 8. Iconografía

Juego propio en SVG: rejilla 24, trazo 1.75, remates redondos, `currentColor`, sin relleno salvo estados. Tamaños 16, 20 y 24. [Objetivo: `ui/design/icons.svg` como sprite de `<symbol>`]

Conjunto mínimo: `today, record, history, verify, export, integrations, admin, search, notify, user, offline, sync, anchor, key, correct, share, print, filter, add, close, chevron, lock, device, file, custody, alert`.

```js
// file: ui/design/icon.js
export function icon(name, label) {
  const NS = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("class", "nx-icon");
  if (label) { svg.setAttribute("role", "img"); svg.setAttribute("aria-label", label); }
  else svg.setAttribute("aria-hidden", "true");
  const use = document.createElementNS(NS, "use");
  use.setAttribute("href", `/ui/design/icons.svg#${name}`);
  svg.append(use);
  return svg;
}
```

- Glifos Unicode (`◫`, `⌘`) y emojis NO DEBEN usarse como iconos. [Defecto D10]
- Un botón solo con icono DEBE tener nombre accesible y tooltip.
- La fuente Material Icons (≈128 KB) no se usa en el marcado revisado: retirarla tras confirmar. [Defecto D11]

---

## 9. Movimiento

El movimiento responde a una acción o anuncia un cambio de estado. Nada se mueve solo.

| Caso | Duración | Curva |
|---|---|---|
| Hover, presión | fast | ease |
| Abrir panel, diálogo, palette | base | ease-settle |
| Sellar | seal | ease-settle |
| Carga | esqueleto estático; indicador solo si > 400 ms | — |

NO DEBE haber entradas en cascada al cargar, "respiración" de LEDs en reposo ni animación de anchura o altura. Con `prefers-reduced-motion: reduce`, los cambios son instantáneos y el texto de estado comunica lo mismo.

---

## 10. El Sello y la Cadena (firma visual)

### 10.1 Anatomía

```
 ┌─◉───────────────────────◉─┐   ◉ tornillo: 4, decorativos (aria-hidden)
 │  (símbolo)   Verificado   │   símbolo: la forma cambia con el estado
 │              hace 2 min   │   veredicto: texto siempre
 │  a3f9 1c2e … 77b0   copiar│   huella: mono, abreviada
 ◉───────────────────────────◉
```

Tamaños: `lg` (resultado de sellado y verificador, ≥ 320 px), `md` (detalle), `sm` (fila: solo símbolo de 16 px y etiqueta, sin tornillos).

### 10.2 Estados [Objetivo: requiere que el backend emita estos veredictos]

| `data-state` | Símbolo (forma) | Color | Texto |
|---|---|---|---|
| `draft` | círculo discontinuo | text-3 | Sin sellar |
| `queued` | reloj | info | En cola en este dispositivo |
| `sealing` | tornillo girando | info | Sellando |
| `sealed` | cabeza sellada | text | Sellado, sin verificar |
| `not_anchored` | cabeza con anillo abierto | warn | Firma correcta, fecha sin respaldo externo |
| `verified` | cabeza con marca | ok | Verificado |
| `invalid` | cabeza partida | danger | No coincide: *motivo* |
| `unknown_issuer` | interrogación | warn | Emisor no confirmado |
| `erased` | cabeza hueca | text-2 | Datos suprimidos; el registro existe |

`verified` es el **único** estado con LED verde. Un resultado de API `200` al sellar es `sealed`, nunca `verified`.

### 10.3 Implementación

CSS y JavaScript completos en §27.4.


**Secuencia al sellar:** el botón pasa a "Sellando" → el símbolo gira en pasos de 60° (una cara del hexalóbulo) → se detiene encajado → aparece la huella → `aria-live` anuncia "Registro sellado". Si falla, no hay giro de cierre: se muestra el error y los datos siguen en el formulario.

### 10.4 La Cadena
En historial y detalle, una línea vertical de 2 px une los registros consecutivos del mismo log, con un nodo por registro. Un hueco, una corrección o un corte se dibujan (nodo discontinuo, rama, línea partida) y se escriben. La cadena solo aparece cuando la vista muestra registros realmente consecutivos; con filtros activos se sustituye por puntos sueltos.

---

## 11. Componentes

Estados comunes obligatorios: reposo, hover, foco visible, activo, deshabilitado (con motivo visible) y ocupado.

### 11.1 Botón
| Variante | Fondo | Borde | Texto | Uso |
|---|---|---|---|---|
| primary | action | — | on-action | la acción de la región |
| secondary | surface | border-control | text | alternativas |
| ghost | transparente | — | link | terciarias |
| danger | transparente | danger | danger | destructivas, con confirmación |

Alto según densidad; relleno horizontal `space-4`; icono 16–20 px a la izquierda; hover `action-hover`; activo `action-press` sin desplazar el layout. Ocupado: conserva el ancho, muestra verbo en curso y `aria-busy`.

CSS de este y los demás componentes en §27.3.


### 11.2 Campos
Orden: etiqueta → ayuda → control → error. Fondo `well`, borde `border-control`, radio control. Error: borde `danger`, icono y frase enlazada con `aria-describedby`; `aria-invalid="true"`. Obligatorio por defecto; se marca "(opcional)" lo que no lo es. El `placeholder` nunca sustituye a la etiqueta.

| Tipo de esquema | Control | Detalle |
|---|---|---|
| `int` con unidad | numérico grande | `inputmode="decimal"`, sufijo de unidad, sin floats en el envío |
| `string` | texto | contador desde el 80 % del máximo |
| `enum` ≤ 4 | botones segmentados | con `role="radiogroup"` |
| `enum` > 4 | `select` | — |
| `bool` | casilla | etiqueta afirmativa |
| fecha y hora | nativo | muestra zona horaria |
| archivo | zona de soltar + botón | muestra nombre, tamaño y huella |

### 11.3 Interruptor, casilla, segmentado
Interruptor solo para efecto inmediato; casilla si se confirma con un botón. Estado con posición y texto.

### 11.4 Insignia y píldora
Alto 24 px, radio pill, `meta`, icono + texto. Variantes: neutral, info, ok, warn, danger. No son botones; un filtro pulsable es un botón segmentado.

### 11.5 Panel
Superficie `surface`, línea `line`, radio panel, relleno `space-5` (`space-4` compacto). Cabecera: título `heading` a la izquierda, acción a la derecha. Sin rótulo encima del título.

### 11.6 Tabla
Cabecera fija; fila según densidad; números a la derecha y tabulares; hashes abreviados `a3f9…77b0` con copiar; fila entera activable por teclado; orden con `aria-sort`; paginación por cursor. Por debajo de 420 px cada fila se convierte en lista etiquetada. Virtualizar a partir de 100 filas.

### 11.7 Navegación
Barra superior de 56 px sobre carbono con placa; lateral de 240 px (72 px colapsado) en escritorio; barra inferior de 4 entradas + "Más" en móvil. Activo: fondo `raised`, barra cobalto de 3 px y `aria-current="page"`.

### 11.8 Palette (Ctrl/Cmd+K)
640 px máx., `elevation-2`, foco atrapado, flechas, Enter, Escape, devuelve el foco. Agrupa acciones y registros; vacío con sugerencia.

### 11.9 Diálogo
`<dialog>` nativo, 480 px, título = la pregunta, botón con el verbo exacto. Destructivo: foco inicial en "Cancelar".

### 11.10 Toast y banner
Toast: confirma, 6 s, pausa con hover o foco, máximo 3. Los errores que requieren acción NO DEBEN ser toast: van en línea o en banner persistente (sin conexión, anclaje atrasado, sesión caducada).

### 11.11 Vacío, carga, error, sin permiso, offline
Cada vista con datos DEBE diseñar los cinco. Vacío: qué verá aquí y una acción. Carga: esqueleto con la forma final. Error: qué pasó, qué hacer, botón reintentar, código copiable. Sin permiso: quién puede concederlo. Offline: qué sigue funcionando y cuántos elementos esperan.

### 11.12 Cifra clave
`display` tabular, etiqueta debajo en `ui`, periodo en `meta`. Sin dato: "—" y motivo; nunca 0 inventado. Máximo cuatro por fila.

### 11.13 Huella y código
`data`, fondo `well`, botón copiar con confirmación; completa en el detalle.

### 11.14 Asistente por pasos
Lista numerada (aquí sí hay secuencia), paso actual con `aria-current="step"`, atrás sin perder datos, una pregunta por pantalla, opciones como tarjetas-radio de ≥ 64 px.

### 11.15 Tarjeta de grid
Cabecera de 40 px con asa, título y menú. En edición: borde discontinuo cobalto, esquina de redimensión, candado si está bloqueada. Siempre hay alternativa de teclado al arrastre.

---

## 12. Widgets

**Contrato visual:** `mount(container, ctx) → { destroy() }`; cuatro estados propios más sin permiso; sin ancho fijo; funciona en su `minSize`; no pide datos por su cuenta fuera de `ctx`; textos por vocabulario. Un widget sin renderer NO DEBE aparecer en la galería.

| Widget | Composición | Compacto |
|---|---|---|
| `seal.form` | campos, resumen, primario "Sellar registro", Sello `md` | una columna, botón fijo abajo |
| `capture.quick` | 2–4 campos del esquema principal | un campo y botón |
| `history.table` | filtros, tabla, Cadena | lista |
| `history.timeline` | Cadena agrupada por día | sin metadatos |
| `verify.upload` | zona de soltar grande, privacidad explicada | botón |
| `verify.result` | Sello `lg`, comprobaciones una a una, detalle desplegable | Sello `md` |
| `anchor.status` | último anclaje, pendientes, LED | una línea |
| `kpi.counter` | cifra clave | cifra |
| `chart.series` | línea o barras, eje con unidad, tabla alternativa | solo tendencia y último valor |
| `export.button` | formato, alcance, vista previa de lo que sale | botón |
| `audit.export` | rango, filtros, resumen, generar paquete | apilado |
| `offline.queue` | lista con estado `queued`, reintentar | contador |
| `sync.status` | icono + "Al día" / "3 pendientes" | icono + número |
| `nav.quick` | 3–6 accesos con icono y verbo | 2 columnas |
| `info.claim` | qué prueba y qué no prueba, dos listas | igual |
| `help.panel` | 3 tareas frecuentes | enlaces |
| `profile.summary` | perfil, versión, capacidades | nombre y versión |
| `admin.profile` | selector con vista previa y diff | selector |
| `admin.users` | tabla, rol, invitar | lista |
| `tenant.keys` | `kid`, huella, estado, vigencia | `kid` y estado |

Gráficas: máximo 4 series, distinguidas por color **y** trazo; sin 3D ni degradados de área.

---

## 13. Shell y pantallas

```
ESCRITORIO                                   MÓVIL
┌ carbono: marca · org ▸ espacio · estado ┐  ┌ marca · espacio · ● ┐
├──────────┬──────────────────────────────┤  ├─────────────────────┤
│ Hoy      │ Título            [Primaria] │  │ Título              │
│ Registrar│ ┌──────── 8 ───────┐┌── 4 ─┐ │  │ contenido           │
│ Historial│ │ trabajo          ││estado│ │  │ (una columna)       │
│ Verificar│ └──────────────────┘└──────┘ │  │ [ Primaria fija ]   │
│ Exportar │                              │  ├ Hoy Reg Hist Ver ⋯ ┤
└──────────┴──────────────────────────────┘  └─────────────────────┘
```

Alineación a la izquierda. Se centra solo el acceso, el asistente y el verificador público.

| ID | Pantalla | Composición | Primaria | Foco visual |
|---|---|---|---|---|
| S0 | Acceso | panel 400 px sobre carbono, símbolo 48 px | Entrar | marca |
| S1 | Alta y asistente | 1 pregunta, progreso, vista previa real | Continuar | opciones |
| S2 | Hoy | pendientes, desviaciones, último sellado, anclaje | Registrar | lo urgente |
| S3 | Registrar | formulario máx. 560 px | Sellar registro | campo principal |
| S4 | Resultado | Sello `lg`, siguiente paso | Registrar otro | Sello |
| S5 | Historial | filtros, tabla, Cadena | Exportar | filas |
| S6 | Detalle | Sello `md`, datos, línea temporal | Compartir | estado |
| S7 | Compartir | qué sale / qué se oculta, caducidad | Crear enlace | vista previa |
| S8 | Verificador público | zona de soltar → Sello `lg` + comprobaciones; sin cuenta | Elegir archivo | Sello |
| S9 | Administración | pestañas: miembros, claves, perfil, retención | según pestaña | tabla |
| S10 | Integraciones | claves, fragmento, evento de prueba | Crear clave | fragmento |
| S11 | Auditor | solo lectura, paquete de evidencia | Generar paquete | rango |

Las pantallas S2–S8, S10 y S11 son [Objetivo] del blueprint. Las vistas de operador actuales (overview, chat, TOON, ACP Hub, red, escritorio) usan los mismos componentes y NO DEBEN mostrarse a sesiones de cliente.

---

## 14. Voz y contenido

Clara, sobria, concreta. Habla de "registro", "sello" y "verificación"; "Merkle", "checkpoint" y "TSA" solo en el detalle técnico desplegable.

| Situación | Sí | No |
|---|---|---|
| Acción | Sellar registro | Enviar |
| Éxito | Registro sellado | ¡Genial! Todo listo |
| Error | No se selló: falta la temperatura | Algo salió mal |
| Red | Sin conexión. Guardado aquí; se enviará al volver | Error de red |
| Límite | Prueba que no se ha modificado, no que el dato sea cierto | 100 % seguro |

- Palabras prohibidas sobre el producto: "certificado oficial", "garantizado", "cumple la ley", "inviolable", "imborrable".
- Un verbo por acción en botón, progreso y confirmación: Sellar → Sellando → Sellado.
- Fechas con `Intl.DateTimeFormat`, hora local con zona en el detalle; relativas solo junto a la absoluta.
- Unidades según idioma (`3,5 °C`).
- Idiomas es, ca, en; reservar 35 % de expansión; sin texto en imágenes.

---

## 15. Accesibilidad

- WCAG 2.2 AA. Texto ≥ 4.5:1; texto grande, iconos con significado y límites de control ≥ 3:1.
- Foco: 2 px `--sys-focus`, separación 2 px, nunca suprimido ni tapado por barras fijas.
- Objetivos según §6.2.
- Todo operable con teclado; "saltar al contenido"; un `h1` por vista; puntos de referencia.
- Estado = forma + texto + color.
- `aria-live="polite"` para resultados; `assertive` solo para fallo que impide continuar.
- Zoom 200 % y reflow a 320 px sin pérdida.
- `forced-colors`: usar `CanvasText`, `LinkText`, `Highlight`; sin texturas; los símbolos del Sello siguen distinguibles.
- `prefers-contrast: more`: líneas pasan a `border-control`.
- Prueba manual por versión: teclado, NVDA o VoiceOver, y móvil con una mano.

---

## 16. Industrias y temas

### 16.1 Qué cambia por industria
| Puede cambiar | No puede cambiar |
|---|---|
| vocabulario, unidades, campos | color, tipografía, radios, marca |
| composición del home | significado de los estados |
| icono de sector en el selector | forma del Sello y la Cadena |
| densidad por defecto (cocina: campo) | textos de límites de la prueba |

La identidad es una sola. Una industria es contenido, no un tema.

### 16.2 Temas
Soportados: **oscuro**, **claro**, **alto contraste** y la opción **sistema**. Los acabados `data-lm-finish` y los selectores de material quedan fuera del producto: varios bajan a 1.48:1 (según la versión 1.x de este contrato; no remedido). Los acentos personalizados por cliente están prohibidos; como mucho, su logotipo en el certificado, separado del de NexusZT. [Defecto D12]

---

## 17. Impresión y certificado de evidencia

A4, márgenes 18 mm, monocromo sobre blanco, sin texturas.

```
[símbolo] NEXUS·ZT                          Registro nº …
Título del registro
Datos (tabla)                Autor · fecha local y UTC
Sello monocromo: estado al imprimir + fecha de la comprobación
Huella completa (mono, en grupos de 4)      QR de verificación
Qué prueba · Qué no prueba
Pie: página n de m · "La fuente de verdad es el paquete verificable, no este papel"
```

`@page`, `break-inside: avoid` en filas y Sello, cabecera repetida, `oldstyle-nums` solo en prosa. El documento NO DEBE imprimir "Verificado" sin fecha ni verificador. [Objetivo]

---

## 18. Deuda medida y plan de migración

| ID | Defecto | Medida | Corrección |
|---|---|---|---|
| D1 | `accent-primary` como texto | 3.63 / 3.41 / 3.05 sobre carbon, graphite, elevated | `--sys-link` |
| D2 | blanco sobre `accent-hover #2f81f7` | 3.75:1 | hover `#1d4ed8` |
| D3 | `danger #ef4444` sobre elevated | 4.19:1 | `--sys-danger` |
| D4 | `border-subtle` como único límite | ≈1.7:1 | `--sys-border-control` |
| D5 | Cifras de contraste de la 1.x | primario sobre graphite es 16.35 (no 14.6); `accent-primary-text` sobre carbon es 8.77 (no 7.42) | usar §4.2 |
| D6 | alias `@theme inline` | no llegan a `:root` | eliminar |
| D7 | colores literales en `styles.css` | 130 | tokens |
| D8 | escala tipográfica y Orbitron | ~20 tamaños | §5 |
| D9 | marca prestada (`NX`, K, KitKraft) | cabecera y CSS | §2 |
| D10 | glifos Unicode como iconos | navegación | §8 |
| D11 | peso innecesario | Material Icons ≈128 KB; imagen principal 2.6 MB | retirar; ≤ 120 KB |
| D12 | acabados decorativos | ajustes | retirar |
| D13 | `manifest.webmanifest` fuera de paleta | `#0b1120` | `#0e1218` |
| D14 | token de sesión en `localStorage` | visible a cualquier script | evaluar cookie `httpOnly` (seguridad, fuera de este contrato) |

**Orden** (cada paso es un PR con snapshot justificado):

1. Tests de §19 en modo informe.
2. `ui/design/` con tokens y capas, registrado en `routes/ui.rs`. Sin cambio visual.
3. D1–D4 (accesibilidad).
4. Botón, campo, insignia, panel, tabla.
5. Marca e iconos.
6. Sello y Cadena.
7. Shell y pantallas.
8. Retirada de `--ds-*` sin consumidores.

---

## 19. Verificación y definición de hecho

### 19.1 Puertas de CI

| Test | Regla | Estado |
|---|---|---|
| sin HTML sinks | existente | vigente |
| registry, snapshots, contrato de rutas | existentes | vigente |
| `design-contrast` | todos los pares de §4.2 ≥ mínimo, en cada tema | §28 |
| `design-literals` | 0 literales fuera de `tokens.ref.css` en `ui/design/` | §28 |
| `design-namespace` | 0 `--ds-*`, `--ref-*`, `--color-*` en componentes nuevos | §28 |
| `design-scale` | tamaños de fuente solo por token | §28 |
| `design-served` | cada archivo de `ui/design/` responde 200 | §28 |
| `design-budget` | CSS ≤ 40 KB gzip; fuentes ≤ 90 KB; imagen ≤ 120 KB | [Objetivo] |

Hoy el CSS completo pesa ≈343 KB (≈65 KB gzip).

La prueba completa y ejecutable está en §27.7. Lee `tokens.ref.css` y `tokens.sys.css` y comprueba oscuro, claro y alto contraste.


### 19.2 Revisión visual
Capturas en 360, 768 y 1440 px, en oscuro y claro, para cada estado. Sin librerías nuevas en el producto; la herramienta de captura en CI requiere aprobación.

### 19.3 Definición de hecho de una pantalla o componente
- [ ] Solo tokens `--sys-*` / `--cmp-*`.
- [ ] Cinco estados diseñados (§11.11).
- [ ] Teclado y lector de pantalla probados.
- [ ] 320 px, 200 % de zoom, `forced-colors`, movimiento reducido.
- [ ] Textos en es, ca, en según §14.
- [ ] Ningún estado verde sin verificación real.
- [ ] Capturas adjuntas al PR.

### 19.4 Gobernanza
Cambiar este contrato exige PR propio con gate completo, motivo y capturas. Una excepción se anota aquí con dueño y fecha de caducidad. Los snapshots no se actualizan para "hacer pasar" un test.

---

## 20. Matriz de estados de interacción

Todo control implementa esta tabla. Ningún estado se distingue solo por color.

| Estado | Fondo | Borde | Señal adicional | Atributo |
|---|---|---|---|---|
| reposo | el de su variante | el de su variante | — | — |
| hover (puntero fino) | `action-hover` o `raised` | sin cambio | cursor | `:hover` |
| foco | sin cambio | sin cambio | anillo 2 px `focus` | `:focus-visible` |
| presionado | `action-press` o `well` | sin cambio | — | `:active` |
| seleccionado | `selection` | `link` | marca o barra de 3 px | `aria-selected`, `aria-pressed`, `aria-current` |
| deshabilitado | `disabled-bg` | `line` | motivo escrito junto al control | `disabled`, `aria-disabled` |
| ocupado | el de su variante | sin cambio | verbo en curso | `aria-busy="true"` |
| inválido | `well` | `danger` 2 px | icono y frase | `aria-invalid="true"` |

Validación de formularios: al salir del campo, nunca mientras se escribe por primera vez; una vez mostrado el error, se revalida al teclear. Al enviar con errores, el foco va al primero y un resumen enlaza cada uno.

---

## 21. Teclado y gestos

| Contexto | Tecla | Efecto |
|---|---|---|
| Global | `Ctrl/Cmd + K` | palette |
| Global | `Esc` | cierra la capa superior y devuelve el foco |
| Lista o tabla | `↑ ↓` · `Enter` | recorrer · abrir |
| Segmentado y pestañas | `← →` | cambiar opción |
| Grid en edición | `Enter` · flechas · `Shift` + flechas · `Esc` | coger · mover · redimensionar · cancelar |

No DEBE haber atajos de una sola letra activos mientras hay un campo enfocado. Toda acción por gesto (arrastrar, deslizar) tiene un botón equivalente. No hay acciones solo por hover.

---

## 22. Formato de datos

| Dato | Formato | Ejemplo | Regla |
|---|---|---|---|
| Huella | 4 primeros `…` 4 últimos | `a3f9…77b0` | completa al copiar y en detalle |
| Huella completa | grupos de 4 | `a3f9 1c2e 90ab …` | mono, con salto entre grupos |
| Número de registro | `#` + índice | `#1284` | tabular |
| Fecha en tabla | fecha y hora cortas | `22 dic, 09:30` | año si no es el actual |
| Fecha en detalle | completa con zona | `22 de diciembre de 2026, 09:30:12 CET` | UTC en el desplegable |
| Relativa | junto a la absoluta | `hace 2 min` | nunca sola en evidencia |
| Temperatura | 1 decimal y unidad | `3,5 °C` | se envía en milésimas enteras |
| Dinero | `Intl.NumberFormat` | `1.284,50 €` | se envía en céntimos |
| Tamaño | unidad binaria | `12,4 KiB` | — |
| Sin dato | raya y motivo | `— sin lecturas hoy` | nunca `0`, `null` ni `undefined` |

Cortar texto con elipsis solo si el valor completo está accesible. Huellas, importes y fechas NO DEBEN cortarse por el final.

---

## 23. Catálogo de microcopy

Claves estables en `ui/design/locales/{es,ca,en}.json`, generados a partir de esta tabla. El catalán requiere revisión por un hablante nativo.

| Clave | es | ca | en |
|---|---|---|---|
| `seal.action` | Sellar registro | Segellar registre | Seal record |
| `seal.busy` | Sellando | Segellant | Sealing |
| `seal.done` | Registro sellado | Registre segellat | Record sealed |
| `state.draft` | Sin sellar | Sense segellar | Not sealed |
| `state.queued` | En cola en este dispositivo | En cua en aquest dispositiu | Queued on this device |
| `state.sealed` | Sellado, sin verificar | Segellat, sense verificar | Sealed, not verified |
| `state.not_anchored` | Firma correcta, fecha sin respaldo externo | Signatura correcta, data sense suport extern | Signature valid, date not externally backed |
| `state.verified` | Verificado | Verificat | Verified |
| `state.invalid` | No coincide | No coincideix | Does not match |
| `state.unknown_issuer` | Emisor no confirmado | Emissor no confirmat | Issuer not confirmed |
| `state.erased` | Datos suprimidos; el registro existe | Dades suprimides; el registre existeix | Data erased; the record exists |
| `net.offline` | Sin conexión. Se guarda aquí y se enviará al volver | Sense connexió. Es desa aquí i s'enviarà en tornar | Offline. Saved here and sent when you reconnect |
| `error.generic` | No se completó. Reintenta o copia el código | No s'ha completat. Torna-ho a provar o copia el codi | Not completed. Retry or copy the code |
| `error.session` | La sesión caducó. Entra de nuevo | La sessió ha caducat. Torna a entrar | Session expired. Sign in again |
| `error.forbidden` | No tienes permiso. Pídelo a la persona propietaria | No tens permís. Demana'l a la persona propietària | No permission. Ask the owner |
| `empty.history` | Aquí verás tus registros sellados | Aquí veuràs els teus registres segellats | Your sealed records appear here |
| `claim.integrity` | Prueba que no se ha modificado, no que el dato sea cierto | Prova que no s'ha modificat, no que la dada sigui certa | Proves it has not changed, not that it is true |

---

## 24. Pantallas clave en detalle

```
S3 REGISTRAR (móvil)                     S4 RESULTADO
┌──────────────────────────────┐         ┌──────────────────────────────┐
│ ← Temperatura de cámara      │         │ ◉                          ◉ │
│                              │         │   ⬤  Sellado, sin verificar  │
│ Temperatura                  │         │      22 dic, 09:30           │
│ ┌──────────────────────┬───┐ │         │      a3f9…77b0    [Copiar]   │
│ │ 3,5                  │°C │ │         │ ◉                          ◉ │
│ └──────────────────────┴───┘ │         │                              │
│ Fase                         │         │ [ Registrar otro ]           │
│ [Almacén][Cocción][Enfriado] │         │   Ver detalle                │
│ Lote (opcional) [__________] │         │                              │
│ ──────────────────────────── │         │ Prueba que no se ha          │
│ [     Sellar registro      ] │         │ modificado, no que sea cierto│
└──────────────────────────────┘         └──────────────────────────────┘

S6 DETALLE (escritorio)                  S8 VERIFICADOR PÚBLICO
┌───────── 8 ─────────┐┌──── 4 ────┐     ┌──────── máx. 640 px ─────────┐
│ Título     [Compartir]│ Cadena    │     │        (símbolo) NEXUS·ZT    │
│ Sello md             ││ ● #1283   │     │ Comprueba un registro        │
│ Datos (lista dt/dd)  ││ ◉ #1284   │     │ ┌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┐ │
│ Autor y tiempos      ││ ● #1285   │     │ ╎ Suelta aquí el paquete   ╎ │
│ ▸ Detalle técnico    ││           │     │ ╎     [Elegir archivo]     ╎ │
└──────────────────────┘└───────────┘     │ └╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┘ │
                                          │ El archivo no sale de tu     │
                                          │ dispositivo [Objetivo]       │
                                          └──────────────────────────────┘
```

| Pantalla | Vacío | Carga | Error | Sin permiso | Offline |
|---|---|---|---|---|---|
| S3 | formulario limpio | esqueleto de campos | en línea, datos conservados | motivo | permite encolar |
| S4 | — | Sello `sealing` | vuelve a S3 con datos | — | Sello `queued` |
| S5 | `empty.history` + Registrar | 6 filas esqueleto | banner + reintentar | motivo | última copia, con fecha |
| S6 | "No existe o no tienes acceso" | Sello esqueleto | código copiable | igual que vacío | última copia |
| S8 | zona de soltar | comprobaciones una a una | motivo concreto | — | funciona [Objetivo] |

La frase "el archivo no sale de tu dispositivo" NO DEBE mostrarse hasta que la verificación ocurra en el navegador.

---

## 25. Tema, icono de aplicación y arranque

**Tema.** `data-theme` admite `dark`, `light` y `high-contrast`; su ausencia significa "seguir al sistema", que es el tercer paso del botón actual. La elección se aplica antes del primer pintado.

**Icono de aplicación.** Símbolo al 62 % sobre `#0e1218`; versión *maskable* con zona segura del 80 %; favicon SVG sin núcleo a 16 px. `theme_color` y `background_color`: `#0e1218`. [Objetivo]

**Arranque.** Primero el chasis y los esqueletos; nunca pantalla en blanco ni *splash* animado. La imagen principal de 2,6 MB no forma parte del arranque. Precargar solo Geist.

---

## 26. Antipatrones

| No | Por qué | En su lugar |
|---|---|---|
| Verde para "guardado" | confunde con verificado | `sealed` neutro |
| LED parpadeando en reposo | no informa | estado estático con texto |
| Tarjeta dentro de tarjeta con sombra | pierde jerarquía | línea o espacio |
| Todo botón con metal | nada destaca | material solo en chasis y Sello |
| Huella como título | ilegible | título humano; huella en metadato |
| Toast para un fallo al sellar | desaparece | error en línea |
| Tema de color por cliente | rompe la marca y el significado | vocabulario y composición |
| Candado como símbolo de "seguro" | promesa genérica | el Sello y su estado |

---

## 27. Implementación de referencia

Estos bloques son **normativos**: cada uno se copia al archivo que nombra su primera línea (los de igual nombre se concatenan en orden de aparición). Se entregan ya extraídos en `ui-design.zip`.

**Convivencia con lo heredado.** Las hojas actuales no están en capas, así que ganan a estas aunque sean menos específicas. Una regla heredada como `button { … }` alterará `.nx-button` hasta que su hoja entre en una capa inferior (§3.2).

**Alcance de la prueba.** Se ha probado en Chromium sobre una página de ensayo, no dentro de tu dashboard. Falta probar en Firefox, Safari, dispositivos reales y lector de pantalla.

### 27.1 Capas y tokens complementarios

```css
/* file: ui/design/layers.css */
@layer reset, tokens, base, layout, components, patterns, themes, utilities, print;
@import url("./tokens.ref.css") layer(tokens);
@import url("./tokens.sys.css") layer(tokens);
@import url("./base.css") layer(base);
@import url("./layout.css") layer(layout);
@import url("./components.css") layer(components);
@import url("./seal.css") layer(patterns);
@import url("./print.css") layer(print);
```

```css
/* file: ui/design/tokens.ref.css */
:root {
  --ref-black: #000000;
  --ref-hc-cyan: #9fe0ff; --ref-hc-green: #7dff9a; --ref-hc-amber: #ffd24a; --ref-hc-red: #ff9d97;
  --ref-violet-800: #5b21b6;
  --ref-scrim: rgba(0, 0, 0, 0.66);
}
```

```css
/* file: ui/design/tokens.sys.css */
:root {
  --sys-scrim: var(--ref-scrim);
  --sys-chassis: var(--ref-carbon-900);
  --sys-selection: color-mix(in srgb, var(--sys-link) 14%, var(--sys-surface));
  --sys-disabled-bg: color-mix(in srgb, var(--sys-text) 8%, var(--sys-surface));
  --sys-disabled-text: var(--sys-text-3);
  --sys-chart-1: var(--ref-cobalt-300); --sys-chart-2: var(--ref-amber-400);
  --sys-chart-3: var(--ref-green-400);  --sys-chart-4: var(--ref-blue-200);
  --cmp-control-height: 36px; --cmp-row-height: 40px;
}
@media (pointer: coarse) { :root { --cmp-control-height: 44px; --cmp-row-height: 48px; } }
:root[data-density="field"] { --cmp-control-height: 56px; --cmp-row-height: 64px; }
```

```css
/* file: ui/design/tokens.sys.css */
/* Sin data-theme: seguir al sistema. Repite los valores de [data-theme="light"]. */
@media (prefers-color-scheme: light) {
  :root:not([data-theme]) {
    color-scheme: light;
    --sys-canvas: var(--ref-paper-200); --sys-surface: var(--ref-paper-100); --sys-raised: var(--ref-paper-0); --sys-well: var(--ref-paper-200);
    --sys-text: var(--ref-ink-900); --sys-text-2: var(--ref-ink-800); --sys-text-3: var(--ref-ink-700);
    --sys-link: var(--ref-cobalt-link); --sys-ok: var(--ref-green-800); --sys-warn: var(--ref-amber-800);
    --sys-danger: var(--ref-red-800); --sys-info: var(--ref-cobalt-link);
    --sys-line: var(--ref-line-on-light); --sys-border-control: var(--ref-steel-600); --sys-focus: var(--ref-cobalt-link);
    --sys-chart-1: var(--ref-cobalt-link); --sys-chart-2: var(--ref-amber-800); --sys-chart-3: var(--ref-green-800); --sys-chart-4: var(--ref-violet-800);
  }
}
:root[data-theme="light"] {
  --sys-chart-1: var(--ref-cobalt-link); --sys-chart-2: var(--ref-amber-800);
  --sys-chart-3: var(--ref-green-800);   --sys-chart-4: var(--ref-violet-800);
}
:root[data-theme="high-contrast"] {
  color-scheme: dark;
  --sys-canvas: var(--ref-black); --sys-surface: var(--ref-black); --sys-raised: var(--ref-black); --sys-well: var(--ref-black);
  --sys-text: var(--ref-paper-0); --sys-text-2: var(--ref-paper-0); --sys-text-3: var(--ref-paper-0);
  --sys-link: var(--ref-hc-cyan); --sys-focus: var(--ref-hc-cyan); --sys-info: var(--ref-hc-cyan);
  --sys-action: var(--ref-hc-cyan); --sys-action-hover: var(--ref-paper-0); --sys-action-press: var(--ref-paper-200); --sys-on-action: var(--ref-black);
  --sys-ok: var(--ref-hc-green); --sys-warn: var(--ref-hc-amber); --sys-danger: var(--ref-hc-red);
  --sys-line: var(--ref-paper-0); --sys-border-control: var(--ref-paper-0);
}
```

### 27.2 Base y shell

```css
/* file: ui/design/base.css */
@font-face { font-family: "Geist"; font-weight: 100 900; font-display: swap; src: url("/fonts/geist-latin.woff2") format("woff2"); }
@font-face { font-family: "JetBrains Mono"; font-weight: 100 800; font-display: swap; src: url("/fonts/jetbrains-mono-latin.woff2") format("woff2"); }
@font-face { font-family: "Orbitron"; font-weight: 400 900; font-display: swap; src: url("/fonts/orbitron-latin.woff2") format("woff2"); }
*, *::before, *::after { box-sizing: border-box; }
body { margin: 0; background: var(--sys-canvas); color: var(--sys-text); font: var(--sys-type-body); }
h1, h2, h3, p, dl, dd, figure { margin: 0; }
h1 { font: var(--sys-type-title); } h2 { font: var(--sys-type-heading); }
button, input, select, textarea { font: inherit; color: inherit; }
:where(input) { accent-color: var(--sys-action); }
a { color: var(--sys-link); }
:where(a, button, input, select, textarea, summary, [tabindex]):focus-visible { outline: 2px solid var(--sys-focus); outline-offset: 2px; }
[hidden] { display: none !important; }
.nx-skip { position: absolute; inset-inline-start: var(--sys-space-2); inset-block-start: -100px; }
.nx-skip:focus { inset-block-start: var(--sys-space-2); z-index: var(--sys-z-toast); background: var(--sys-raised); padding: var(--sys-space-2); }
.nx-icon { width: 20px; height: 20px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.75; stroke-linecap: round; stroke-linejoin: round; }
.nx-data { font-family: var(--sys-font-data); font-variant-numeric: tabular-nums; }
@media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation: none !important; transition: none !important; } }
```

```css
/* file: ui/design/layout.css */
.nx-shell { min-height: 100dvh; display: grid; grid-template: "top" 56px "main" 1fr "nav" auto / minmax(0, 1fr); }
.nx-topbar { grid-area: top; display: flex; align-items: center; gap: var(--sys-space-3); padding-inline: var(--sys-space-4);
  background: linear-gradient(color-mix(in srgb, var(--sys-chassis) 62%, transparent), color-mix(in srgb, var(--sys-chassis) 62%, transparent)), var(--sys-chassis) url("/brand/textures/tex-carbon-3k.webp"); border-block-end: 1px solid var(--sys-line); }
.nx-topbar__plate { display: flex; align-items: center; gap: var(--sys-space-2); padding: var(--sys-space-1) var(--sys-space-3);
  background: var(--sys-surface); border-radius: var(--sys-radius-control); font: var(--sys-type-brand); letter-spacing: 0.08em; }
:root[data-theme="high-contrast"] .nx-topbar { background: var(--sys-canvas); }
@media (prefers-contrast: more), (forced-colors: active) { .nx-topbar { background: var(--sys-canvas); } }
.nx-main { grid-area: main; min-width: 0; padding: var(--sys-space-4); display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--sys-space-5); align-content: start; width: 100%; max-width: 1600px; margin-inline: auto; }
.nx-nav { grid-area: nav; position: sticky; inset-block-end: 0; z-index: var(--sys-z-sticky); display: flex; background: var(--sys-surface); border-block-start: 1px solid var(--sys-line); }
.nx-nav a { flex: 1; min-height: 56px; display: grid; place-items: center; align-content: center; gap: var(--sys-space-1); color: var(--sys-text-2); font: var(--sys-type-meta); text-decoration: none; }
.nx-nav a[aria-current="page"] { color: var(--sys-text); background: var(--sys-raised); box-shadow: inset 0 3px 0 var(--sys-link); }
.nx-cols { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--sys-space-4); }
@media (min-width: 768px) {
  .nx-shell { grid-template: "top top" 56px "nav main" 1fr / 240px minmax(0, 1fr); }
  .nx-nav { flex-direction: column; justify-content: flex-start; position: static; border-block-start: 0; border-inline-end: 1px solid var(--sys-line); }
  .nx-nav a { flex: 0; grid-auto-flow: column; justify-content: start; place-items: center; gap: var(--sys-space-3); padding-inline: var(--sys-space-4); font: var(--sys-type-ui); }
  .nx-nav a[aria-current="page"] { box-shadow: inset 3px 0 0 var(--sys-link); }
  .nx-main { padding: var(--sys-space-5); }
}
@media (max-width: 767px) { .nx-nav [data-priority="secondary"] { display: none; } }
@media (min-width: 768px) {
  .nx-nav__more { display: none !important; }
  .nx-shell[data-rail="collapsed"] { grid-template-columns: 72px minmax(0, 1fr); }
  .nx-shell[data-rail="collapsed"] .nx-nav a { justify-content: center; padding-inline: 0; }
  .nx-shell[data-rail="collapsed"] .nx-nav__label { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
}
@media (min-width: 1200px) { .nx-cols { grid-template-columns: minmax(0, 2fr) minmax(0, 1fr); } .nx-main { padding: var(--sys-space-6); } }
```

### 27.3 Componentes

```css
/* file: ui/design/components.css */
.nx-button { display: inline-flex; align-items: center; justify-content: center; gap: var(--sys-space-2); min-height: var(--cmp-control-height);
  padding-inline: var(--sys-space-4); border: 1px solid transparent; border-radius: var(--sys-radius-control); background: transparent; font: var(--sys-type-ui); cursor: pointer; }
.nx-button[data-variant="primary"] { background: var(--sys-action); color: var(--sys-on-action); }
.nx-button[data-variant="primary"]:hover { background: var(--sys-action-hover); }
.nx-button[data-variant="primary"]:active { background: var(--sys-action-press); }
.nx-button[data-variant="secondary"] { background: var(--sys-surface); border-color: var(--sys-border-control); }
.nx-button[data-variant="secondary"]:hover { background: var(--sys-raised); }
.nx-button[data-variant="ghost"] { color: var(--sys-link); }
.nx-button[data-variant="danger"] { color: var(--sys-danger); border-color: var(--sys-danger); }
.nx-button:is(:disabled, [aria-disabled="true"]) { background: var(--sys-disabled-bg); color: var(--sys-disabled-text); border-color: var(--sys-line); border-style: dashed; cursor: not-allowed; }
.nx-button[aria-busy="true"] { cursor: progress; }

.nx-field { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--sys-space-1); }
.nx-field__label { font: var(--sys-type-ui); }
.nx-field__help { font: var(--sys-type-meta); color: var(--sys-text-2); }
.nx-field__box { display: flex; align-items: center; min-height: var(--cmp-control-height); background: var(--sys-well); border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-control); }
.nx-field__box:focus-within { outline: 2px solid var(--sys-focus); outline-offset: 2px; }
.nx-field__box > :where(input, select) { flex: 1; min-width: 0; border: 0; background: transparent; padding-inline: var(--sys-space-3); font-size: var(--sys-size-input); }
.nx-field__box > :where(input, select):focus-visible { outline: 0; }
.nx-field__unit { padding-inline: var(--sys-space-3); color: var(--sys-text-2); }
.nx-field:has([aria-invalid="true"]) .nx-field__box { border: 2px solid var(--sys-danger); }
.nx-field__error { display: flex; gap: var(--sys-space-1); align-items: center; font: var(--sys-type-meta); color: var(--sys-danger); }

.nx-segmented { min-width: 0; display: flex; flex-wrap: wrap; gap: var(--sys-space-1); border: 0; padding: 0; margin: 0; }
.nx-segmented label { display: flex; align-items: center; gap: var(--sys-space-2); min-height: var(--cmp-control-height); padding-inline: var(--sys-space-3); border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-control); cursor: pointer; }
.nx-segmented label:has(:checked) { background: var(--sys-selection); border-color: var(--sys-link); }

.nx-badge { display: inline-flex; align-items: center; gap: var(--sys-space-1); min-height: 24px; padding-inline: var(--sys-space-2); border-radius: var(--sys-radius-pill); border: 1px solid currentColor; font: var(--sys-type-meta); color: var(--sys-text-2); }
.nx-badge[data-tone="ok"] { color: var(--sys-ok); } .nx-badge[data-tone="warn"] { color: var(--sys-warn); }
.nx-badge[data-tone="danger"] { color: var(--sys-danger); } .nx-badge[data-tone="info"] { color: var(--sys-info); }

.nx-panel { container-type: inline-size; min-width: 0; display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--sys-space-4); align-content: start; padding: var(--sys-space-5); background: var(--sys-surface); border: 1px solid var(--sys-line); border-radius: var(--sys-radius-panel); }
.nx-panel__head { display: flex; justify-content: space-between; align-items: center; gap: var(--sys-space-3); }

.nx-table { width: 100%; border-collapse: collapse; font: var(--sys-type-ui); }
.nx-table th { text-align: start; color: var(--sys-text-2); font: var(--sys-type-meta); }
.nx-table :where(th, td) { height: var(--cmp-row-height); padding-inline: var(--sys-space-2); border-block-end: 1px solid var(--sys-line); }
.nx-table [data-num] { text-align: end; font-variant-numeric: tabular-nums; }
.nx-table tbody tr:hover { background: var(--sys-raised); }
@container (max-width: 419px) {
  .nx-table thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .nx-table, .nx-table tbody, .nx-table tr, .nx-table td { display: block; width: 100%; }
  .nx-table tr { padding-block: var(--sys-space-2); border-block-end: 1px solid var(--sys-line); }
  .nx-table td { display: flex; justify-content: space-between; height: auto; border: 0; }
  .nx-table td::before { content: attr(data-label); color: var(--sys-text-2); }
}

.nx-banner { display: flex; gap: var(--sys-space-3); align-items: center; padding: var(--sys-space-3) var(--sys-space-4); border: 1px solid var(--sys-warn); border-radius: var(--sys-radius-control); background: color-mix(in srgb, var(--sys-warn) 12%, var(--sys-surface)); }
.nx-toast { position: fixed; inset-inline-end: var(--sys-space-4); inset-block-end: 72px; z-index: var(--sys-z-toast); padding: var(--sys-space-3) var(--sys-space-4); background: var(--sys-raised); border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-control); box-shadow: var(--sys-elevation-2); }
.nx-dialog { width: min(480px, calc(100vw - 32px)); padding: var(--sys-space-5); background: var(--sys-raised); color: var(--sys-text); border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-panel); box-shadow: var(--sys-elevation-2); }
.nx-dialog::backdrop { background: var(--sys-scrim); }

.nx-empty { display: grid; justify-items: start; gap: var(--sys-space-3); padding: var(--sys-space-5); border: 1px dashed var(--sys-border-control); border-radius: var(--sys-radius-panel); }
.nx-skeleton { height: 1em; border-radius: var(--sys-radius-control); background: var(--sys-disabled-bg); }
.nx-stat__value { font: var(--sys-type-display); font-variant-numeric: tabular-nums; }
.nx-stat__label { font: var(--sys-type-ui); color: var(--sys-text-2); }
.nx-hash { display: inline-flex; align-items: center; gap: var(--sys-space-2); padding: var(--sys-space-1) var(--sys-space-2); background: var(--sys-well); border-radius: var(--sys-radius-control); font-family: var(--sys-font-data); font-size: var(--sys-size-data); }
.nx-drop { display: grid; justify-items: center; gap: var(--sys-space-3); padding: var(--sys-space-7) var(--sys-space-4); border: 2px dashed var(--sys-border-control); border-radius: var(--sys-radius-panel); text-align: center; }
.nx-drop[data-over] { border-color: var(--sys-link); background: var(--sys-selection); }
.nx-steps { display: flex; flex-wrap: wrap; gap: var(--sys-space-4); padding-inline-start: var(--sys-space-5); margin: 0; color: var(--sys-text-2); }
.nx-steps [aria-current="step"] { color: var(--sys-text); font-weight: 600; }
.nx-gridcard[data-editing] { border: 1px dashed var(--sys-link); }

.nx-check { display: inline-flex; align-items: center; gap: var(--sys-space-2); min-height: var(--cmp-control-height); cursor: pointer; }
.nx-check input:not(.nx-switch) { width: 18px; height: 18px; margin: 0; }
.nx-switch { appearance: none; position: relative; flex: none; width: 44px; height: 24px; margin: 0; border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-pill); background: var(--sys-well); cursor: pointer; }
.nx-switch::after { content: ""; position: absolute; inset-block-start: 3px; inset-inline-start: 3px; width: 16px; height: 16px; border-radius: 50%; background: var(--sys-text-2); transition: translate var(--sys-dur-fast) var(--sys-ease); }
.nx-switch:checked { background: var(--sys-action); border-color: var(--sys-action); }
.nx-switch:checked::after { translate: 20px 0; background: var(--sys-on-action); }
.nx-tooltip { position: absolute; z-index: var(--sys-z-dropdown); max-width: 240px; padding: var(--sys-space-1) var(--sys-space-2); background: var(--sys-raised); border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-control); font: var(--sys-type-meta); }
.nx-palette { width: min(640px, calc(100vw - 32px)); margin-block-start: 12vh; padding: var(--sys-space-2); background: var(--sys-raised); color: var(--sys-text); border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-panel); box-shadow: var(--sys-elevation-2); }
.nx-palette::backdrop { background: var(--sys-scrim); }
.nx-palette__list { list-style: none; margin: var(--sys-space-2) 0 0; padding: 0; max-height: 50vh; overflow: auto; }
.nx-palette__list [role="option"] { display: flex; align-items: center; gap: var(--sys-space-3); min-height: var(--cmp-row-height); padding-inline: var(--sys-space-3); border-radius: var(--sys-radius-control); }
.nx-palette__list [aria-selected="true"] { background: var(--sys-selection); box-shadow: inset 3px 0 0 var(--sys-link); }
.nx-pager { display: flex; justify-content: space-between; align-items: center; gap: var(--sys-space-3); font: var(--sys-type-meta); color: var(--sys-text-2); }
@media (forced-colors: active) { .nx-switch::after { background: CanvasText; } .nx-switch:checked { background: Highlight; } }
```

### 27.4 El Sello y la Cadena

```css
/* file: ui/design/seal.css */
.nx-seal { --cmp-seal-tone: var(--sys-text-2); position: relative; display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: var(--sys-space-4);
  padding: var(--sys-space-5); background: var(--sys-raised); border: 1px solid var(--cmp-seal-tone); border-radius: var(--sys-radius-panel); }
.nx-seal__screw { position: absolute; width: 10px; height: 10px; border-radius: 50%; background: var(--sys-well); border: 1px solid var(--sys-border-control); }
.nx-seal__screw[data-pos="tl"] { inset: 6px auto auto 6px; }
.nx-seal__screw[data-pos="tr"] { inset: 6px 6px auto auto; }
.nx-seal__screw[data-pos="bl"] { inset: auto auto 6px 6px; }
.nx-seal__screw[data-pos="br"] { inset: auto 6px 6px auto; }
.nx-seal[data-state="draft"] { --cmp-seal-tone: var(--sys-text-3); }
.nx-seal[data-state="sealed"] { --cmp-seal-tone: var(--sys-text); }
.nx-seal[data-state="verified"] { --cmp-seal-tone: var(--sys-ok); }
.nx-seal[data-state="invalid"] { --cmp-seal-tone: var(--sys-danger); border-width: 2px; }
.nx-seal:is([data-state="not_anchored"], [data-state="unknown_issuer"]) { --cmp-seal-tone: var(--sys-warn); }
.nx-seal:is([data-state="queued"], [data-state="sealing"]) { --cmp-seal-tone: var(--sys-info); }
.nx-seal__mark { width: 48px; height: 48px; color: var(--cmp-seal-tone); }
.nx-seal__verdict { font: var(--sys-type-heading); }
.nx-seal__meta { font: var(--sys-type-meta); color: var(--sys-text-2); overflow-wrap: anywhere; }
@media (prefers-reduced-motion: no-preference) {
  .nx-seal[data-state="sealing"] .nx-seal__mark { animation: nx-turn var(--sys-dur-seal) var(--sys-ease-settle) infinite; }
}
@keyframes nx-turn { to { rotate: 60deg; } }

.nx-seal[data-size="lg"] { min-width: min(320px, 100%); padding: var(--sys-space-6); }
.nx-seal[data-size="lg"] .nx-seal__mark { width: 72px; height: 72px; }
.nx-seal[data-size="sm"] { display: inline-flex; gap: var(--sys-space-2); padding: 0; background: transparent; border: 0; }
.nx-seal[data-size="sm"] .nx-seal__mark { width: 16px; height: 16px; }
.nx-seal[data-size="sm"] :is(.nx-seal__screw, .nx-seal__meta) { display: none; }
.nx-seal[data-size="sm"] .nx-seal__verdict { font: var(--sys-type-meta); }

.nx-chain { list-style: none; margin: 0; padding: 0; }
.nx-chain li { position: relative; padding: var(--sys-space-2) 0 var(--sys-space-2) var(--sys-space-6); min-height: var(--cmp-row-height); }
.nx-chain li::before { content: ""; position: absolute; inset-block: 0; inset-inline-start: 7px; border-inline-start: 2px solid var(--sys-border-control); }
.nx-chain li:first-child::before { inset-block-start: 50%; } .nx-chain li:last-child::before { inset-block-end: 50%; }
.nx-chain li::after { content: ""; position: absolute; inset-inline-start: 2px; inset-block-start: calc(50% - 6px); width: 12px; height: 12px; border-radius: 50%; background: var(--sys-surface); border: 2px solid var(--sys-text-2); }
.nx-chain li[aria-current="true"]::after { background: var(--sys-link); border-color: var(--sys-link); }
.nx-chain li[data-link="gap"]::before { border-inline-start-style: dashed; }
.nx-chain li[data-link="broken"]::after { border-color: var(--sys-danger); border-radius: 0; rotate: 45deg; }

@media (forced-colors: active) { .nx-seal__screw { background: CanvasText; } .nx-chain li::after { background: Canvas; } .nx-chain li[aria-current="true"]::after { background: Highlight; } }
```

Los nueve símbolos se dibujan con formas distintas, de modo que el estado se reconoce sin color:

```js
// file: ui/design/seal.js
const NS = "http://www.w3.org/2000/svg";

/** Cavidad hexalobular centrada en (12, 12). */
export function hexalobe(radius = 6.1, depth = 1.35) {
  const points = [];
  for (let i = 0; i < 72; i += 1) {
    const t = (2 * Math.PI * i) / 72;
    const r = radius + depth * Math.cos(6 * t);
    points.push(`${(12 + r * Math.cos(t - Math.PI / 2)).toFixed(2)} ${(12 + r * Math.sin(t - Math.PI / 2)).toFixed(2)}`);
  }
  return `M${points.join("L")}Z`;
}

const DISC = "M12 1a11 11 0 1 0 0 22a11 11 0 1 0 0-22Z";
const RING = "M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20Z";
const line = (d, extra = {}) => ({ d, fill: "none", stroke: "currentColor", "stroke-width": "2", "stroke-linecap": "round", ...extra });
const solid = (d) => ({ d, fill: "currentColor", "fill-rule": "evenodd" });

const SYMBOLS = {
  draft: [line(RING, { "stroke-dasharray": "3 4" })],
  queued: [line(RING), line("M12 7v5l3.5 2")],
  sealing: [solid(DISC + hexalobe())],
  sealed: [solid(DISC + hexalobe()), solid("M12 9.8a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 1 0 0-4.4Z")],
  not_anchored: [line("M20.7 7a10 10 0 1 1-4.2-4", {}), solid(hexalobe(4.2, 0.9))],
  verified: [line(RING), line("M7.5 12.5l3 3l6-6.5", { "stroke-width": "2.5", "stroke-linejoin": "round" })],
  invalid: [line("M10 2.2a10 10 0 0 0 0 19.6L12 15l-3-3l3-4Z"), line("M15 3a10 10 0 0 1 0 18l1-6l-3-3l3-4Z")],
  unknown_issuer: [line(RING), line("M9.3 9.3a2.8 2.8 0 1 1 3.9 2.6c-.8.4-1.2 1-1.2 1.9"), line("M12 17.2v.1")],
  erased: [line(hexalobe(8.4, 1.8), { "stroke-dasharray": "2 3" })],
};

export const SEAL_STATES = Object.freeze(Object.keys(SYMBOLS));

function node(tag, className, text) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  if (text !== undefined) element.textContent = text;
  return element;
}

export function sealSymbol(state) {
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("class", "nx-seal__mark");
  svg.setAttribute("aria-hidden", "true");
  for (const attributes of SYMBOLS[state] ?? SYMBOLS.draft) {
    const path = document.createElementNS(NS, "path");
    for (const [name, value] of Object.entries(attributes)) path.setAttribute(name, value);
    svg.append(path);
  }
  return svg;
}

/** Un estado desconocido se muestra como "draft": nunca puede parecer verificado. */
export function createSeal({ state, verdict, meta = "", size = "md" }) {
  const safe = SEAL_STATES.includes(state) ? state : "draft";
  const root = node("div", "nx-seal");
  root.dataset.state = safe;
  root.dataset.size = ["sm", "md", "lg"].includes(size) ? size : "md";
  for (const pos of ["tl", "tr", "bl", "br"]) {
    const screw = node("span", "nx-seal__screw");
    screw.dataset.pos = pos;
    screw.setAttribute("aria-hidden", "true");
    root.append(screw);
  }
  const body = node("div");
  body.append(node("p", "nx-seal__verdict", verdict), node("p", "nx-seal__meta", meta));
  root.append(sealSymbol(safe), body);
  return root;
}
```

`createSeal` no anuncia nada: la vista escribe el resultado en una región `aria-live` que ya existía antes del cambio.

### 27.5 Iconos e impresión

```xml
<!-- file: ui/design/icons.svg -->
<svg xmlns="http://www.w3.org/2000/svg">
  <symbol id="today" viewBox="0 0 24 24"><path d="M5 5h14v15H5zM5 10h14M8 3v4M16 3v4"/></symbol>
  <symbol id="record" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></symbol>
  <symbol id="history" viewBox="0 0 24 24"><path d="M4 12a8 8 0 1 0 2.5-5.8M4 4v4h4M12 8v4l3 2"/></symbol>
  <symbol id="verify" viewBox="0 0 24 24"><path d="M4 12a8 8 0 1 0 16 0a8 8 0 1 0-16 0M8.5 12.5l2.5 2.5l4.5-5"/></symbol>
  <symbol id="export" viewBox="0 0 24 24"><path d="M12 15V4M8 8l4-4l4 4M5 14v6h14v-6"/></symbol>
  <symbol id="integrations" viewBox="0 0 24 24"><path d="M9 8l-5 4l5 4M15 8l5 4l-5 4"/></symbol>
  <symbol id="admin" viewBox="0 0 24 24"><path d="M4 7h10M18 7h2M4 17h4M12 17h8M14 4v6M8 14v6"/></symbol>
  <symbol id="search" viewBox="0 0 24 24"><path d="M4 11a7 7 0 1 0 14 0a7 7 0 1 0-14 0M16 16l4 4"/></symbol>
  <symbol id="notify" viewBox="0 0 24 24"><path d="M6 17V11a6 6 0 0 1 12 0v6M4 17h16M10 20h4"/></symbol>
  <symbol id="user" viewBox="0 0 24 24"><path d="M8 8a4 4 0 1 0 8 0a4 4 0 1 0-8 0M5 20a7 7 0 0 1 14 0"/></symbol>
  <symbol id="offline" viewBox="0 0 24 24"><path d="M4 4l16 16M8 16a6 6 0 0 1 8 0M5 12a10 10 0 0 1 4-2.4M13 9a10 10 0 0 1 6 3M12 20h.01"/></symbol>
  <symbol id="sync" viewBox="0 0 24 24"><path d="M5 9a7 7 0 0 1 12-2l2 2M19 4v5h-5M19 15a7 7 0 0 1-12 2l-2-2M5 20v-5h5"/></symbol>
  <symbol id="anchor" viewBox="0 0 24 24"><path d="M10 5a2 2 0 1 0 4 0a2 2 0 1 0-4 0M12 7v14M5 13a7 8 0 0 0 14 0M8 11h8"/></symbol>
  <symbol id="key" viewBox="0 0 24 24"><path d="M4 15a4 4 0 1 0 8 0a4 4 0 1 0-8 0M11 12l8-8M16 7l3 3"/></symbol>
  <symbol id="correct" viewBox="0 0 24 24"><path d="M5 19l1-4L16 5l3 3L9 18zM14 7l3 3"/></symbol>
  <symbol id="share" viewBox="0 0 24 24"><path d="M10 14l4-4M9 11l-3 3a3 3 0 0 0 4 4l3-3M15 13l3-3a3 3 0 0 0-4-4l-3 3"/></symbol>
  <symbol id="print" viewBox="0 0 24 24"><path d="M7 8V4h10v4M7 17H4V8h16v9h-3M7 14h10v6H7z"/></symbol>
  <symbol id="filter" viewBox="0 0 24 24"><path d="M4 6h16M7 12h10M10 18h4"/></symbol>
  <symbol id="add" viewBox="0 0 24 24"><path d="M12 6v12M6 12h12"/></symbol>
  <symbol id="close" viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18"/></symbol>
  <symbol id="chevron" viewBox="0 0 24 24"><path d="M9 6l6 6l-6 6"/></symbol>
  <symbol id="lock" viewBox="0 0 24 24"><path d="M6 11h12v9H6zM9 11V8a3 3 0 0 1 6 0v3"/></symbol>
  <symbol id="device" viewBox="0 0 24 24"><path d="M7 3h10v18H7zM11 18h2"/></symbol>
  <symbol id="file" viewBox="0 0 24 24"><path d="M6 3h8l4 4v14H6zM14 3v4h4"/></symbol>
  <symbol id="custody" viewBox="0 0 24 24"><path d="M4 9h13l-3-3M20 15H7l3 3"/></symbol>
  <symbol id="alert" viewBox="0 0 24 24"><path d="M12 4l9 16H3zM12 10v4M12 17h.01"/></symbol>
</svg>
```

```css
/* file: ui/design/print.css */
@media print {
  @page { size: A4; margin: 18mm; }
  :root:root {
    color-scheme: light;
    --sys-canvas: var(--ref-paper-0); --sys-surface: var(--ref-paper-0); --sys-raised: var(--ref-paper-0); --sys-well: var(--ref-paper-0);
    --sys-text: var(--ref-black); --sys-text-2: var(--ref-black); --sys-text-3: var(--ref-black); --sys-link: var(--ref-black);
    --sys-line: var(--ref-black); --sys-border-control: var(--ref-black);
    --sys-ok: var(--ref-black); --sys-warn: var(--ref-black); --sys-danger: var(--ref-black); --sys-info: var(--ref-black);
  }
  .nx-topbar, .nx-nav, .nx-button, .nx-toast { display: none !important; }
  .nx-shell { display: block; }
  .nx-seal, .nx-table tr { break-inside: avoid; }
  .nx-table thead { display: table-header-group; }
}
```

### 27.6 Registro en el gateway

Cada archivo DEBE añadirse a `asset_handler` en `routes/ui.rs`; si no, responde 404.

```rust
const DESIGN_SEAL_JS: &str = include_str!("../../../../ui/design/seal.js");
// dentro de `match normalized`:
"design/seal.js" => asset_response("application/javascript; charset=utf-8", DESIGN_SEAL_JS.as_bytes()),
// igual para: layers.css, tokens.ref.css, tokens.sys.css, base.css, layout.css,
// components.css, seal.css, print.css (text/css) e icons.svg (image/svg+xml)
```

### 27.7 Prueba de contraste ejecutable

```js
// file: tests/ui/design-contrast.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const read = (name) => readFileSync(new URL(`../../ui/design/${name}`, import.meta.url), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
const REF = Object.fromEntries([...read("tokens.ref.css").matchAll(/(--ref-[\w-]+):\s*(#[0-9a-f]{6})\b/g)].map((m) => [m[1], m[2]]));
const SYS = read("tokens.sys.css");

function block(selector) {
  const found = {};
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  for (const [, body] of SYS.matchAll(new RegExp(`(?:^|\\n)${escaped} \\{([^}]*)\\}`, "g"))) {
    for (const [, name, ref] of body.matchAll(/(--sys-[\w-]+):\s*var\((--ref-[\w-]+)\)/g)) if (REF[ref]) found[name] = REF[ref];
  }
  return found;
}

const dark = block(":root");
const THEMES = {
  dark,
  light: { ...dark, ...block(':root[data-theme="light"]') },
  "high-contrast": { ...dark, ...block(':root[data-theme="high-contrast"]') },
};
const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
const lum = (hex) => rgb(hex).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
  .reduce((sum, c, i) => sum + c * [0.2126, 0.7152, 0.0722][i], 0);
const ratio = (a, b) => { const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x); return (hi + 0.05) / (lo + 0.05); };

const SURFACES = ["canvas", "surface", "raised"];
const PAIRS = [
  ...["text", "text-2", "text-3", "link", "ok", "warn", "danger", "info"].flatMap((f) => SURFACES.map((b) => [f, b, 4.5])),
  ...["action", "action-hover", "action-press"].map((b) => ["on-action", b, 4.5]),
  ...["canvas", "surface", "raised", "well"].map((b) => ["border-control", b, 3]),
  ...SURFACES.map((b) => ["focus", b, 3]),
];

for (const [theme, tokens] of Object.entries(THEMES)) {
  test(`contraste del tema ${theme}`, () => {
    for (const [fg, bg, min] of PAIRS) {
      const a = tokens[`--sys-${fg}`];
      const b = tokens[`--sys-${bg}`];
      assert.ok(a && b, `falta --sys-${fg} o --sys-${bg}`);
      assert.ok(ratio(a, b) >= min, `${fg} sobre ${bg}: ${ratio(a, b).toFixed(2)} < ${min}`);
    }
  });
  test(`relleno de estado al 12 % en ${theme}`, () => {
    for (const name of ["ok", "warn", "danger", "info"]) {
      const fg = tokens[`--sys-${name}`];
      const under = tokens["--sys-surface"];
      const mix = `#${[1, 3, 5].map((i) => Math.round(parseInt(fg.slice(i, i + 2), 16) * 0.12 + parseInt(under.slice(i, i + 2), 16) * 0.88).toString(16).padStart(2, "0")).join("")}`;
      assert.ok(ratio(fg, mix) >= 4.5, `${name} sobre su relleno: ${ratio(fg, mix).toFixed(2)}`);
    }
  });
}

test("el tema claro del sistema coincide con el tema claro explícito", () => {
  const media = SYS.match(/:root:not\(\[data-theme\]\) \{([^}]*)\}/)[1];
  const system = Object.fromEntries([...media.matchAll(/(--sys-[\w-]+):\s*var\((--ref-[\w-]+)\)/g)].filter((m) => REF[m[2]]).map((m) => [m[1], REF[m[2]]]));
  assert.deepEqual(system, block(':root[data-theme="light"]'));
});
```

---

## 28. Puertas ejecutables

Una regla sin prueba es una recomendación. Estas pruebas cubren `ui/design/`; el CSS heredado queda fuera hasta migrarse (§18).

| Puerta (§19.1) | Cómo se hace cumplir | Estado en 3.1 |
|---|---|---|
| `design-contrast` | §27.7: tres temas, rellenos y paridad sistema/claro | ejecutable |
| `design-literals` | sin colores literales fuera de `tokens.ref.css` | ejecutable |
| `design-namespace` | sin `--ref-*`, `--ds-*`, `--color-*` en componentes | ejecutable |
| `design-scale` | tamaños de letra solo por token | ejecutable |
| textos | es, ca y en con las mismas claves | ejecutable |
| `design-served` | `design-assets.patch` registra los archivos y los prueba en Rust | parche aparte |
| `design-budget` | peso de CSS, fuentes e imagen | [Objetivo] |

Excepciones deliberadas: `print.css` puede leer `--ref-*` porque redefine el tema, y los colores de sistema (`CanvasText`, `Highlight`) no son literales.

```js
// file: tests/ui/design-rules.test.mjs
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const DIR = new URL("../../ui/design/", import.meta.url);
const sheets = readdirSync(DIR)
  .filter((name) => name.endsWith(".css") && !name.startsWith("tokens.") && name !== "layers.css")
  .map((name) => [name, readFileSync(new URL(name, DIR), "utf8").replace(/\/\*[\s\S]*?\*\//g, "")]);

function offenders(pattern, skip = []) {
  return sheets
    .filter(([name]) => !skip.includes(name))
    .flatMap(([name, css]) => css.split("\n").filter((line) => pattern.test(line)).map((line) => `${name}: ${line.trim().slice(0, 90)}`));
}

test("design-literals: sin colores literales en componentes", () => {
  assert.deepEqual(offenders(/#[0-9a-fA-F]{3,8}\b|\b(rgba?|hsla?|oklch)\(/), []);
});

test("design-namespace: los componentes no leen primitivos ni sistemas heredados", () => {
  assert.deepEqual(offenders(/var\(--(ref|ds|color)-/, ["print.css"]), []);
});

test("design-scale: la tipografía sale de un token", () => {
  assert.deepEqual(offenders(/(^|[;{\s])font(-size)?:\s*(?!var\(|inherit)[^;]*\d(px|rem|em)\b/, ["base.css"]), []);
});

test("locales: es, ca y en tienen las mismas claves y ningún texto vacío", () => {
  const load = (lang) => JSON.parse(readFileSync(new URL(`locales/${lang}.json`, DIR), "utf8"));
  const [es, ca, en] = ["es", "ca", "en"].map(load);
  for (const other of [ca, en]) assert.deepEqual(Object.keys(other).sort(), Object.keys(es).sort());
  for (const messages of [es, ca, en]) for (const [key, value] of Object.entries(messages)) assert.ok(value.trim(), key);
});
```

---

## A. Anexos

Texto de la versión 1.x, conservado como inventario y memoria de decisiones. Sus números de sección internos son los antiguos. Si contradice a §0–§28, manda §0–§28. Sus cifras no se han reverificado salvo las de §18 (D1–D5).

**Nota sobre A.3:** declara 7 widgets con renderer; en el commit remoto revisado hay 2 (`seal.form`, `history.table`). Confirmar contra tu copia local.

### A.1 Inventario de tokens heredados (`--ds-*`)


Convención: los valores se citan verbatim de los archivos; `v5/v6/v7` son superconjuntos estrictamente aditivos de `material-tokens.css :root` (no cambian valores base, solo agregan). Los cambios en runtime provienen únicamente de los bloques de tema (`[data-theme='light']`, high-contrast), de `materials-pack` (`[data-material]`) y de `styles.css` (`[data-lm-finish]`, `[data-skin='enterprise']`).

##### 7.1 Superficies
`--ds-surface-carbon #0e1218`, `graphite #141922`, `elevated #1c2330`, `dim #10141a`, `inset #06090e`, `bright #353940`; claros `#e8edf3 / #f2f5f9 / #ffffff`. Instrumentos: `abyss #020914`, `visor #113047`, `visor-deep #0d2438`, `visor-top #15354e`, `visor-bg #121d2c`, `visor-carbon-bg #0b0e14`; decks del shell `#070a0f / #080b10 / #080d14`; pozos de hardware `obsidian-bg #0c0f15`, `lcd-surface #070b10`, `bay-screen-bg #030912`, `slider-track #04070c`. El tema claro re-apunta carbon/graphite/elevated a los fondos claros (`dim #dde3ea`, `inset #e2e8f0`, `abyss #dfe6ef`, `visor #eef3f9`).

##### 7.2 Tinta
`--ds-text-primary #f1f7ff`, `secondary #9ab4d0`, `muted #768da8`, `inverse #0b1220`, `on-accent #ffffff`, `link #38bdf8`; `hw-text-on-obsidian #e9f2ff`, `hw-text-muted-on-obsidian #ffffff`, `titanium-plate-ink #0f1e32`, `doc-sheet-ink #0f172a`. Tema claro: `primary #0b1220`, `secondary #152033`, `muted #1e293b`, `link #0b4fcb`. Pares medidos en el contrato v4: primaria 14.6:1 sobre grafito; secundaria y tenue en escalones AA+.

##### 7.3 Acento
`accent-primary #2563eb`, `hover #2f81f7`, `dim #1652b5`, `glow rgba(31,111,235,0.45)`, `accent-primary-text #38bdf8` (7.42:1 documentado sobre carbon); `hw-accent-on-obsidian #8eb7ff`; `led-cobalt #1f6feb`, `led-core #3fb950`. Cadena en runtime de `accent-primary-text`: base `#38bdf8` → claro `#0b4fcb` → por material (18 valores) → `[data-lm-finish]` (`#fef9c3`, `#ffedd5`, `#e2e8f0`, `#f8fafc`, `#ffe4d6`).

##### 7.4 Estados
`success #3fb950`, `warning #d97706`, `danger #ef4444`, `info #afc6ff` (claro `#146c2e/#8a5300/#b42318/#0b4fcb`); sobre obsidiana `success #5ad46b`, `warning #ffb638`, `danger #ff8e86`; LEDs `emerald #3fb950`, `amber #f59e0b`, `coral #ff7b72`; rellenos suaves al 12%.

##### 7.5 Bordes, foco, radios
Bordes: `subtle rgba(196,214,236,0.22)`, `default rgba(255,255,255,0.18)`, `strong rgba(214,230,248,0.42)`, `inset rgba(255,255,255,0.20)`, `glass-border rgba(255,255,255,0.16)`, `hw-rim rgba(206,218,234,0.56)`; claro `rgba(11,18,32,0.10/0.20/0.55/0.30)`. Foco: `#38bdf8` (claro `#0b4fcb`), ancho 2px, offset 2px. Radios: 8/12/16/22px (1-4), `pill 999px`, shell 20, glass 20, control 10, card 16.

##### 7.6 Tipografía, espaciado
Familias: `font-ui` Geist/system, `headline` Orbitron, `text` Geist, `mono` JetBrains Mono; `font-size-meta 0.75rem`, `letter-spacing-meta 0.06em`. No hay token para ningún otro tamaño/peso/interlineado (literales en componentes). Espaciado: base 4px; `space-sm/md/lg 8/16/24px`; shell max-width 1600px con gutter 1rem → 1.5rem (≥640px) → 2rem (≥1024px); container queries de widget 320px (compact) / 420px (roomy).

##### 7.7 Sombras, movimiento, z-index
Sombras: 5 capas (`0 1px 2px rgba(0,0,0,0.45)` … `0 48px 96px rgba(0,0,0,0.15)`); composites skeuo/bevel/neu/chassis/keycap/glass documentados en los archivos. Movimiento: `fast 120ms`, `base 240`, `slow 420`, `entrance 170`, `dialog 160`, `backdrop 140`, `breathe 2.6s`, `ambient 4s`; easings `standard cubic-bezier(0.25,0.8,0.25,1)`, `spring cubic-bezier(0.22,1,0.36,1)`, `press`, `exit`, y un `spring-linear` con fallback. z-index: dos escalas paralelas (0/100/200 y 0/100/900/950/1000) más valores literales 60/40/5/10 en `styles.css` - a unificar (ver §6).

##### 7.8 Materiales y propiedades tipadas
Familias de material (valores exactos en los archivos): carbono 3K y metales (SVG data URIs + texturas webp en `/brand/textures`), set Torx, 5 paletas conic de metal líquido (cobalt/chrome/gold/mercury/oil), vidrio líquido (tints regular/clear/tinted, blur 18/12px, saturate 1.6, fallback sólido `#081c36`), hardware bicolor, instrumentos LED/LCD, visor, chassis, nav, titanium, premium y derivaciones `color-mix` de v5/v6. Total: ~377 nombres `--ds-*` (~326 base + 30 v5 + 21 v6).

`@property` registrados: `--ds-odometer-value`, `--ds-lcd-sweep-opacity`, `--neo-spec-x/y`, `--neo-spec-opacity`, `--tilt-x/y`, `--ds-metal-angle`, `--ds-pin-glow`, `--ds-reel-y`, `--ds-lift`, `--ds-chamfer-sheen`, `--ds-drawer-progress`, `--kk-light-x/y`, `--kk-light-angle`.

##### 7.9 Uso real y remapeo semántico
`ui/styles.css` consume 76 nombres `--ds-*` distintos (fondos, tinta, acento/estado, LEDs, bordes/foco, radios, tipo, materiales, elevación, movimiento); ~300 restantes están definidos pero hoy sin consumidor. `console-shell.css` declara 18 alias semánticos en `@theme inline` (`--color-canvas/card/hover/inset/ink/ink-2/ink-3/accent/link/ok/warn/danger`, `--font-headline/sans/mono`, `--radius-card/control`, `--ease-spring`) más los `@custom-variant light/motion-ok/hc/fine` - atención: `@theme inline` es sintaxis de Tailwind v4 y en CSS plano los alias nunca llegan a `:root` (§6.11 del inventario).

##### 7.10 Temas
`:root[data-theme='light']` re-tematiza ~150 tokens; existe una matriz paralela de alto contraste (`[data-theme='high-contrast']`, `[data-contrast='more']`, `[data-ds-contrast='more']`) y un `@media (prefers-contrast: more)` que aplana todo material a `#000000/#ffffff/none`. Defectos estáticos detectados (16 en total, listados en el inventario): tokens de sombra usados como color (declaraciones descartadas), `hw-chip-well-active` color vs gradiente, contraste de `[data-lm-finish]` (1.48:1–2.75:1), `border-subtle` ~1.7:1 como único límite, `accent-primary` 3.67:1 como texto, ancho de foco 2px vs comentario de 3px, duplicados de reglas, fallbacks muertos, `@property` que anula un fallback, dos escalas de z-index, alias Tailwind-only, inversión semántica de `hw-text-muted`, `.kk-ctrl-stop-cap` re-definido (3.54:1), literales fuera de tokens, registro doble de `--kk-light-*` y `.widget__led` sin regla base.

### A.2 Decisiones adoptadas y descartadas

#### 2. El corpus editorial (retirado)

El árbol `ui/app/core/design-system/styles/styles/` (234 archivos `.css` + `theme.contract.json`) era un sistema editorial/impresión por capas (`@layer reset, tokens, base, layout, components, patterns, themes, utilities, print`), con 3 niveles de token (`--ref-*` → `--sys-*` → `--cmp-*`), tipografía editorial (serifs, oldstyle numerals, drop caps, medidas 45/66/75ch), vocabulario de documento (factura, firma, sello, TOC, tablas, KPIs), capa de impresión completa y 184 paletas numeradas 001-184. **No lo importaba ninguna hoja de la UI** - era un corpus paralelo sin consumidor. Por decisión de producto se eliminó del repo el 2026-12-22 (copia archivada fuera de él); de él sobreviven solo como principios los contratos adoptados en §3.

#### 3. Contratos nuevos adoptados

1. **Arquitectura por capas**: organizar `ui/styles.css` con `@layer reset, tokens, base, layout, components, patterns, themes, utilities, print` y `:where()` para mantener especificidad 0. Sin cambio visual.
2. **Disciplina de tres niveles de token**: `--ref-*` (primitivos) → `--sys-*` (semántica) → `--cmp-*` (componente); los componentes nunca leen el nivel ref. El `--ds-*` actual cumple el rol sys/cmp; la proliferación `v4/v5/v6/v7` es el síntoma de no tener esta separación.
3. **Capa de impresión y documentos de evidencia**: componentes de documento (toc con puntos guía, invoice-lines, signature-line, stamp/seal, watermark) más `@page`/paginación, activos SOLO bajo `@media print`. Valor alto para bundles y recibos de evidencia imprimibles/archivables (F2/F3, auditores) y riesgo cero para la pantalla.
4. **Contrato de accesibilidad**: focus-visible con fallback, targets mínimos de 24 px, `prefers-reduced-motion`, `prefers-contrast`, `forced-colors`.
5. **Contrato de contraste verificable**: los 13 pares medidos del antiguo contrato editorial se adoptan como test automatizado de contraste (hoy tenemos pares medidos pero ninguna verificación automática).
6. **Tipado de tokens con `@property`**: valores tipados y fallo ruidoso ante valores inválidos.
7. **Regla tipográfica**: `oldstyle-nums` solo en prosa de documentos; `tabular-nums` obligatorio para datos; medidas de 45/66/75ch solo en documentos.

#### 4. Lo que NO se adopta

- Las 184 paletas completas (son identidades completas, no piezas), la estética serif para el shell de la aplicación, los drop caps en la consola, los stacks de escritura no latina y los temas 001 y 162 tal cual: hoy fallan contraste (~1.5:1 blanco sobre cian, y ~1.6:1 en 162) contra el contrato del propio corpus.

#### 5. Principio rector

**Consola técnica editorial**: la aplicación es un instrumento (contraste alto, mono y cifras tabulares para datos, color solo para estados, foco visible) y los artefactos de evidencia son documentos editoriales; ambos se unen con un único contrato semántico de tokens y dos renderers.

#### 6. Defectos conocidos a corregir en el corpus de referencia

- `01-tokens/ref.css` tiene llaves de cierre sobrantes en las líneas 286-299.
- Nombres de tema duplicados entre familias (Talmudic 131/169/179, Tokamak 137/170) - variantes intencionales, pero ambiguas.
- Temas 134-136 reservados y ausentes; referencias a `docs/estilos-visuales.index.json` y `themes.manifest.json` que no existen en el repo.
- Contraste de los temas 001 y 162 (ver §4).

### A.3 Componentes existentes


Inventario verificado de lo que existe hoy (clases de `ui/styles.css` agrupadas por rol + módulos ES):

- **Shell/chassis**: `.kk-outer-canvas`, `.kk-stage--css`, `.kk-css-chassis(-core)`, corner plates, screw sockets, zonas `top-rail/nav/logo/visor/sidebar`, visor, título de marca. Shell JS: `ui/shell/app-shell.js` (topbar con tenant, perfil, email+rol, logout, settings; nav por capacidades), `command-palette.js` (Ctrl/Cmd+K), `notifications.js` (aria-live polite), `error-boundary.js` (wrapper por widget con estado de error y retry).
- **Cards y paneles**: `.kk-card-hardware`, `.kk-carbon-bay`, `.acp-card`, `.kv-list`, `.nx-rack-section`, `.nx-settings-group`, `.nx-shell__topbar`, `.nx-palette__panel`, `.nx-grid-card`, `.nx-toast`, `.nx-widget-error`, `.nx-home__toolbar`, `.nx-chat-thread/msg`, `.nx-kill-rack`.
- **Botones**: `.btn-primary/secondary/ghost`, `.acp-install-btn`, `.nx-mat-btn`, `.nx-shell__nav-btn`, handles de grid/resize, dismiss de toast, `.kk-ctrl-stop-cap`, `.nx-lm-pill`.
- **Pills/badges/LEDs**: `.pill` + variantes, `.factor-chip`, `.acp-badge`, `.nx-led-dot`, `.neo-led--offline`.
- **Inputs/formularios**: label, inputs text/url/password/search, select, textarea, checkbox-label, form-row, actions-row, `.acp-switch/slider/modes/mode-opt`, `.nx-palette__input`.
- **Diálogos y palette**: `.modal(-form/-actions)`, `.nx-palette` + backdrop/panel/option/hint/empty.
- **Telemetría/datos**: `.metric-val`, `.nx-rune-hud/bento/tile` + label/val/note, `.kv-list dt/dd`, `.code-box`, `.nx-sub-desc`, `.muted`, `.metadata-unboxed`.
- **Grid/workbench**: `.grid-cards`, `.split-grid`, `.nx-grid` (`--nx-grid-row-height 22px`, gap 8px), `.nx-grid__live`, `.nx-grid-card--dragging/--locked` + head/title/flags/body, `.nx-home-preview__grid/tile`. Módulos: `ui/grid/{geometry,breakpoints,drag-resize,grid-engine}.js`.
- **Notificaciones**: `.nx-toasts`, `.nx-toast--error/warn/success`.
- **Wizard/identidad/admin**: `.nx-wizard-steps`, `.nx-wizard-step`, `.nx-password-meter`, `.nx-admin-user`, `.nx-question`, `.nx-confirm__section`, `.nx-capability-list`, `.nx-home-preview`, `.nx-auth-banner` (mayormente valores literales, no tokens). Módulos: `ui/wizard/{profile-mapping,home-preview,profile-wizard}.js`.
- **ACP Hub**: `.acp-toolbar/search-input/toolbar-actions/section/section-title/grid/card/card-head/card-title/badge/install-btn/switch/slider/modes/mode-opt/desc/meta-row/link/footer`.
- **Acabados de metal líquido**: `.nx-lm-medallion/pill/chrome/gold/rose/gunmetal/border-chrome/rose`.
- **Kill switch/estado**: `#kill-switch-rack-btn.is-armed`, `.nx-kill-status`, `.nx-kill-hash`, `.nx-link-status`.
- **Scrollbars y foco global**: `:focus-visible` global.
- **Widgets con renderer real** (7): `seal.form`, `history.table`, `kpi.counter`, `anchor.status`, `nav.quick`, `admin.users`, `tenant.keys` - cada uno `mount(container, ctx) -> { destroy() }` en `ui/widgets/<id>/render.js`, registrados en `ui/widgets/renderers.js`. Los 13 widgets restantes del catálogo son manifiestos sin renderer (por diseño del blueprint v3.0: "ningún widget anunciado sin renderer").
- **Pantallas de auth (S1/S2/S7)**: login con token heredado, wizard de registro 1-4 (pasos 3-4 con preguntas de perfil, preview kiosk y confirmación), admin de usuarios/roles/clave del tenant.

### A.4 Contratos verificables heredados


Todo lo siguiente corre en CI y es la definición operativa de "no se rompió":

- **Rust (workspace)**: gate de arquitectura de `xtask` (pureza, `no_std`, crate única de plataforma, elegibilidad BINSEC), `cargo deny check bans sources licenses`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace`, y diff del CBOM contra su baseline (cualquier cambio de dependencia criptográfica exige actualizar el baseline deliberadamente).
- **Contrato de recibos**: los kind codes son permanentes y hay un test que lo fija (`receipt_kind_codes_are_a_permanent_contract`; nunca se renumera), los golden vectors 18/18 (13 v1.1 + 5 v1.2), `verify_acp_vectors.py`, los KAT RFC 8032, los vectores CT del árbol Merkle y el score de mutación 97/97 de `merkle.rs`.
- **FFI**: tabla de códigos de error estable fijada por test, header compilado en CI y drift check de las declaraciones exportadas contra el header.
- **UI**: contrato de rutas (cada ruta del router gateway referenciada por el dashboard, en ambas direcciones, con boundary), contrato de métricas (cada clave de `METRICS` registrada en `cache.rs` y mencionada en el README), prohibición de HTML sinks (`innerHTML`), `scripts/ui/build-registry.mjs --check` (20 manifests ↔ `ui/registry.json`), snapshots de DOM (`legacy-home`, `migrated-sections`) con baselines capturados mecánicamente que no se pueden editar a mano, y determinismo del mapeo del wizard.
- **Docs**: `check-docs-sync.sh` y `render-diagrams.sh --check`.