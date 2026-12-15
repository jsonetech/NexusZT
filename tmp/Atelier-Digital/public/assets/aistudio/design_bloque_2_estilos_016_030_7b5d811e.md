# DESIGN.md — BLOQUE 2: ESTILOS 016 A 030 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web de alta fidelidad como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 016. URBAN STREET
**Subtítulo:** La Energía Cruda del Asfalto, el Stencil y la Rebeldía Tipográfica  
**Categoría:** Cultura / Rebeldía / Moda Urbana / Música  
**Productos habituales:** Lookbooks Streetwear, Eventos Underground, Portadas de Álbum, Drops Exclusivos  
**Combinaciones recomendadas:** Graffiti, Y2K, Abstract  
**Dificultad técnica:** Media | **Precio de referencia:** $850 – $2,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --street-black: #111111;
  --street-dark: #1A1A1A;
  --street-concrete: #2E2E2E;
  --street-gray-mid: #7A7A7A;
  --street-white: #F4F4F4;
  --street-orange: #FF3F00;
  --street-pink: #FF1493;
  --street-yellow: #FFD700;
  --street-cyan: #00BFFF;

  /* Tipografía */
  --street-font-display: "Impact", "Druk Wide", "Arial Black", sans-serif;
  --street-font-stencil: "Bebas Neue", "Oswald", sans-serif;
  --street-font-mono: "Courier New", monospace;

  /* Superficie y Acabado */
  --street-border: 3px solid #111111;
  --street-shadow-hard: 6px 6px 0px #FF3F00;
  --street-radius: 0px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.street-container {
  background-color: var(--street-white);
  color: var(--street-black);
  padding: 48px;
  position: relative;
  font-family: var(--street-font-stencil);
}

.street-header-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  background: var(--street-black);
  color: var(--street-yellow);
  padding: 12px 24px;
  transform: rotate(-1deg);
  box-shadow: 4px 4px 0px var(--street-orange);
}

.street-display-title {
  font-family: var(--street-font-display);
  font-size: clamp(3rem, 9vw, 8rem);
  line-height: 0.85;
  text-transform: uppercase;
  letter-spacing: -0.03em;
  margin: 32px 0;
  color: var(--street-black);
  text-shadow: 4px 4px 0px var(--street-yellow), 8px 8px 0px var(--street-pink);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="street-card-drop">
  <span class="street-badge-stencil">LIMITED DROP / 50 PCS</span>
  <h3 class="street-card-title">HOODIE OVERSIZED ROUGH</h3>
  <div class="street-price-tag">$180.00 <span class="street-strike">SOLD OUT</span></div>
  <button class="street-btn-cta" type="button">RESERVAR EN LISTA NEGRA</button>
</div>
```

```css
.street-card-drop {
  background: var(--street-white);
  border: 3px solid var(--street-black);
  padding: 28px;
  position: relative;
  box-shadow: 8px 8px 0px var(--street-black);
  transition: transform 0.15s ease, box-shadow 0.15s ease;
}

.street-card-drop:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--street-orange);
}

.street-badge-stencil {
  display: inline-block;
  background: var(--street-yellow);
  color: var(--street-black);
  font-family: var(--street-font-display);
  font-size: 11px;
  padding: 4px 10px;
  border: 2px solid var(--street-black);
  letter-spacing: 0.08em;
}

.street-card-title {
  font-family: var(--street-font-display);
  font-size: 26px;
  margin: 16px 0 8px 0;
  letter-spacing: -0.02em;
}

.street-btn-cta {
  width: 100%;
  margin-top: 18px;
  background: var(--street-black);
  color: var(--street-white);
  border: 3px solid var(--street-black);
  padding: 14px 20px;
  font-family: var(--street-font-display);
  font-size: 15px;
  letter-spacing: 0.06em;
  cursor: pointer;
  transition: background 0.15s ease, color 0.15s ease;
}

.street-btn-cta:hover {
  background: var(--street-orange);
  color: var(--street-white);
}

.street-btn-cta:active {
  transform: translate(2px, 2px);
  box-shadow: none;
}
```

---

## 017. CLEANTECH
**Subtítulo:** Luminosidad, Rigor Científico y Esperanza Ecológica  
**Categoría:** Sostenibilidad / ESG / Tecnología Verde  
**Productos habituales:** Informes ESG, Decks para Inversores en Energías Renovables, Portales de Huella de Carbono  
**Combinaciones recomendadas:** Biophilic Luxury, Solarpunk, Apple Minimal  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,200 – $3,000  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --clean-bg: #FFFFFF;
  --clean-bg-subtle: #F2FAF7;
  --clean-surface: #E0F7FA;
  --clean-green-dark: #1E4620;
  --clean-green-primary: #2E7D32;
  --clean-green-light: #81C784;
  --clean-emerald: #00A86B;
  --clean-solar-gold: #FFB300;
  --clean-text: #1B2E1D;
  --clean-text-muted: #5F7A62;
  --clean-border: rgba(46, 125, 50, 0.16);

  --clean-font-sans: "DM Sans", "Inter", -apple-system, sans-serif;
  --clean-radius: 14px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.clean-container {
  background: var(--clean-bg);
  color: var(--clean-text);
  font-family: var(--clean-font-sans);
  padding: 48px;
}

.clean-metric-row {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 24px;
  margin: 32px 0;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="clean-kpi-card">
  <div class="clean-kpi-header">
    <span class="clean-pill">Reducción CO₂e</span>
    <span class="clean-dot-live"></span>
  </div>
  <div class="clean-kpi-number">-42.8%</div>
  <p class="clean-kpi-label">Compensación neta certificada bajo norma ISO 14064-1.</p>
  <div class="clean-progress-track">
    <div class="clean-progress-bar" style="width: 78%;"></div>
  </div>
</div>
```

```css
.clean-kpi-card {
  background: var(--clean-bg-subtle);
  border: 1px solid var(--clean-border);
  border-radius: var(--clean-radius);
  padding: 24px;
  transition: border-color 0.25s ease, box-shadow 0.25s ease;
}

.clean-kpi-card:hover {
  border-color: var(--clean-green-primary);
  box-shadow: 0 10px 28px rgba(46, 125, 50, 0.08);
}

.clean-kpi-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.clean-pill {
  font-size: 11px;
  font-weight: 700;
  color: var(--clean-green-dark);
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.clean-dot-live {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--clean-emerald);
  box-shadow: 0 0 8px var(--clean-emerald);
}

.clean-kpi-number {
  font-size: 40px;
  font-weight: 800;
  color: var(--clean-green-dark);
  letter-spacing: -0.03em;
  margin: 12px 0 4px 0;
}

.clean-kpi-label {
  font-size: 13px;
  line-height: 1.5;
  color: var(--clean-text-muted);
  margin: 0 0 16px 0;
}

.clean-progress-track {
  height: 6px;
  background: rgba(46, 125, 50, 0.12);
  border-radius: 999px;
  overflow: hidden;
}

.clean-progress-bar {
  height: 100%;
  background: linear-gradient(90deg, var(--clean-emerald), var(--clean-green-light));
  border-radius: 999px;
}
```

---

## 018. RISO PRINT
**Subtítulo:** La Glorificación del Desfase, la Tinta Flúor y la Textura de Duplicador  
**Categoría:** Artesanal / Editorial Indie / Fanzine  
**Productos habituales:** Fanzines de Arte, Posters de Festivales, Catálogos de Ilustración  
**Combinaciones recomendadas:** Grainy Organic, Wabi-Sabi, Retro Music  
**Dificultad técnica:** Media | **Precio de referencia:** $700 – $1,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --riso-paper: #FDF9EE;
  --riso-blue: #0078BF;
  --riso-pink: #FF48B0;
  --riso-yellow: #FFE800;
  --riso-black: #1A1A1A;

  --riso-font-title: "Archivo Black", sans-serif;
  --riso-font-body: "Space Mono", monospace;
  --riso-mix-blend: multiply;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.riso-sheet {
  background-color: var(--riso-paper);
  color: var(--riso-black);
  padding: 48px;
  font-family: var(--riso-font-body);
  position: relative;
}

.riso-misprint-title {
  font-family: var(--riso-font-title);
  font-size: clamp(2.5rem, 7vw, 6rem);
  text-transform: uppercase;
  position: relative;
  color: var(--riso-blue);
  mix-blend-mode: var(--riso-mix-blend);
}

.riso-misprint-title::after {
  content: attr(data-text);
  position: absolute;
  left: 3px;
  top: 2px;
  color: var(--riso-pink);
  mix-blend-mode: var(--riso-mix-blend);
  pointer-events: none;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="riso-ticket">
  <div class="riso-ticket-edge"></div>
  <span class="riso-tag">EDICIÓN NO. 08</span>
  <h4 class="riso-heading">CONVENCIÓN DE MICRO-EDICIÓN</h4>
  <button class="riso-btn-stamp" type="button">ESTAMPAR ENTRADA</button>
</div>
```

```css
.riso-ticket {
  background: var(--riso-paper);
  border: 2px dashed var(--riso-blue);
  padding: 24px;
  position: relative;
  max-width: 380px;
  transition: transform 0.2s cubic-bezier(0.175, 0.885, 0.32, 1.275);
}

.riso-ticket:hover {
  transform: rotate(-1.5deg) scale(1.02);
  border-color: var(--riso-pink);
}

.riso-tag {
  background: var(--riso-yellow);
  color: var(--riso-black);
  font-weight: 700;
  font-size: 11px;
  padding: 4px 8px;
  display: inline-block;
  mix-blend-mode: multiply;
}

.riso-heading {
  font-family: var(--riso-font-title);
  font-size: 20px;
  color: var(--riso-blue);
  margin: 12px 0;
  line-height: 1.1;
}

.riso-btn-stamp {
  background: var(--riso-pink);
  color: #FFFFFF;
  border: 2px solid var(--riso-black);
  padding: 10px 18px;
  font-family: var(--riso-font-body);
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 4px 4px 0px var(--riso-blue);
  transition: all 0.15s ease;
}

.riso-btn-stamp:hover {
  background: var(--riso-blue);
  box-shadow: 4px 4px 0px var(--riso-pink);
}
```

---

## 019. APPLE MINIMAL
**Subtítulo:** La Soberbia de la Ausencia y el Refinamiento de la Tonalidad Neutra  
**Categoría:** Premium Tech / Hiper-Luxury SaaS  
**Productos habituales:** Hardware Decks, Presentaciones Ejecutivas Apple-grade, Portales de Dispositivos  
**Combinaciones recomendadas:** Bento Grid, Glassmorphism, OLED  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,500 – $4,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --apple-bg: #F5F5F7;
  --apple-card-bg: #FFFFFF;
  --apple-text-primary: #1D1D1F;
  --apple-text-secondary: #86868B;
  --apple-accent-blue: #0071E3;
  --apple-border: rgba(0, 0, 0, 0.06);

  --apple-font: -apple-system, BlinkMacSystemFont, "SF Pro Display", "Inter", sans-serif;
  --apple-radius-card: 24px;
  --apple-radius-btn: 999px;
  --apple-shadow-subtle: 0 4px 20px rgba(0, 0, 0, 0.04);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.apple-canvas {
  background-color: var(--apple-bg);
  color: var(--apple-text-primary);
  font-family: var(--apple-font);
  padding: 64px 32px;
  text-align: center;
}

.apple-headline {
  font-size: clamp(2.5rem, 6vw, 4.5rem);
  font-weight: 600;
  letter-spacing: -0.025em;
  line-height: 1.05;
  margin: 0 auto 16px auto;
  max-width: 820px;
}

.apple-subhead {
  font-size: 21px;
  color: var(--apple-text-secondary);
  font-weight: 400;
  line-height: 1.4;
  max-width: 600px;
  margin: 0 auto 36px auto;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="apple-feature-tile">
  <span class="apple-eyebrow">Arquitectura M3 Max</span>
  <h3 class="apple-tile-title">Rendimiento sin concesiones.</h3>
  <div class="apple-cta-group">
    <button class="apple-btn-pill" type="button">Comprar ahora</button>
    <a href="#" class="apple-link-arrow">Más información <span>›</span></a>
  </div>
</div>
```

```css
.apple-feature-tile {
  background: var(--apple-card-bg);
  border: 1px solid var(--apple-border);
  border-radius: var(--apple-radius-card);
  padding: 40px;
  max-width: 440px;
  margin: 0 auto;
  box-shadow: var(--apple-shadow-subtle);
  transition: transform 0.3s cubic-bezier(0.16, 1, 0.3, 1), box-shadow 0.3s ease;
  text-align: left;
}

.apple-feature-tile:hover {
  transform: translateY(-4px);
  box-shadow: 0 20px 40px rgba(0, 0, 0, 0.08);
}

.apple-eyebrow {
  font-size: 12px;
  font-weight: 600;
  color: var(--apple-accent-blue);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.apple-tile-title {
  font-size: 28px;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--apple-text-primary);
  margin: 8px 0 24px 0;
}

.apple-cta-group {
  display: flex;
  align-items: center;
  gap: 18px;
}

.apple-btn-pill {
  background: var(--apple-accent-blue);
  color: #FFFFFF;
  border: none;
  border-radius: var(--apple-radius-btn);
  padding: 10px 22px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: background-color 0.2s ease;
}

.apple-btn-pill:hover {
  background: #0077ED;
}

.apple-link-arrow {
  color: var(--apple-accent-blue);
  text-decoration: none;
  font-size: 14px;
  font-weight: 500;
}

.apple-link-arrow span {
  font-size: 18px;
  vertical-align: -1px;
}
```

---

## 020. PLAYFUL MAXIMAL
**Subtítulo:** La Fiesta Visual: Formas Burbujeantes, Saturación Positiva y Dosis de Dopamina  
**Categoría:** Juventud / Educación Infantil / Creadores  
**Productos habituales:** Apps de Gamificación, Marcas de Snacks Creativos, Campañas de Verano  
**Combinaciones recomendadas:** Claymorphism, Y2K, Memphis  
**Dificultad técnica:** Media | **Precio de referencia:** $800 – $2,000  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --playful-yellow: #FFE66D;
  --playful-coral: #FF6B6B;
  --playful-teal: #4ECDC4;
  --playful-purple: #A855F7;
  --playful-orange: #F97316;
  --playful-dark: #1E1B4B;

  --playful-font-fun: "Poppins", "Baloo 2", sans-serif;
  --playful-radius: 28px;
  --playful-border: 3px solid #1E1B4B;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.playful-board {
  background-color: var(--playful-yellow);
  color: var(--playful-dark);
  font-family: var(--playful-font-fun);
  padding: 48px;
  border: 4px solid var(--playful-dark);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="playful-snack-card">
  <span class="playful-bubble-badge">NUEVO SABOR</span>
  <h3 class="playful-title">Doble Choco Twist</h3>
  <button class="playful-btn-bounce" type="button">¡ME ENCANTA! ⚡</button>
</div>
```

```css
.playful-snack-card {
  background: #FFFFFF;
  border: var(--playful-border);
  border-radius: var(--playful-radius);
  padding: 32px;
  box-shadow: 6px 6px 0px var(--playful-dark);
  max-width: 320px;
  text-align: center;
  transition: transform 0.15s cubic-bezier(0.34, 1.56, 0.64, 1);
}

.playful-snack-card:hover {
  transform: scale(1.04) rotate(1deg);
  box-shadow: 10px 10px 0px var(--playful-coral);
}

.playful-bubble-badge {
  background: var(--playful-teal);
  color: var(--playful-dark);
  font-weight: 800;
  font-size: 12px;
  padding: 6px 16px;
  border-radius: 999px;
  border: 2px solid var(--playful-dark);
  display: inline-block;
}

.playful-title {
  font-size: 24px;
  font-weight: 800;
  margin: 16px 0 20px 0;
}

.playful-btn-bounce {
  background: var(--playful-coral);
  color: #FFFFFF;
  border: 2px solid var(--playful-dark);
  border-radius: 999px;
  padding: 12px 24px;
  font-family: var(--playful-font-fun);
  font-size: 14px;
  font-weight: 800;
  cursor: pointer;
  box-shadow: 4px 4px 0px var(--playful-dark);
  transition: transform 0.1s ease;
}

.playful-btn-bounce:active {
  transform: translate(3px, 3px);
  box-shadow: 1px 1px 0px var(--playful-dark);
}
```

---

## 021. 3D ISOMETRIC
**Subtítulo:** La Maqueta Técnica Perfecta: Perspectiva Axonométrica y Precisión Vectorial  
**Categoría:** Técnico / Arquitectura / SaaS Cloud  
**Productos habituales:** Diagramas de Infraestructura, Portafolios Inmobiliarios, Mapas de Data Centers  
**Combinaciones recomendadas:** Architectural Blueprint, Data Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --iso-bg: #0F172A;
  --iso-grid-line: rgba(56, 189, 248, 0.12);
  --iso-plane-top: #38BDF8;
  --iso-plane-left: #0284C7;
  --iso-plane-right: #0369A1;
  --iso-text: #F8FAFC;
  --iso-font: "DIN Alternate", "Gilroy", "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.iso-viewport {
  background: var(--iso-bg);
  background-image: 
    linear-gradient(30deg, var(--iso-grid-line) 1px, transparent 1px),
    linear-gradient(150deg, var(--iso-grid-line) 1px, transparent 1px);
  background-size: 60px 35px;
  min-height: 100vh;
  padding: 60px;
  color: var(--iso-text);
  font-family: var(--iso-font);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="iso-server-node">
  <div class="iso-cube-facade">
    <span class="iso-cube-face iso-top"></span>
    <span class="iso-cube-face iso-left"></span>
    <span class="iso-cube-face iso-right"></span>
  </div>
  <div class="iso-node-details">
    <div class="iso-node-title">Cluster Kubernetes #04</div>
    <div class="iso-node-status">99.998% UPTIME</div>
  </div>
</div>
```

```css
.iso-server-node {
  background: rgba(15, 23, 42, 0.8);
  border: 1px solid rgba(56, 189, 248, 0.3);
  padding: 20px;
  border-radius: 8px;
  display: flex;
  align-items: center;
  gap: 20px;
  max-width: 360px;
  backdrop-filter: blur(8px);
  transition: all 0.25s ease;
}

.iso-server-node:hover {
  border-color: var(--iso-plane-top);
  transform: translateY(-2px);
  box-shadow: 0 10px 25px rgba(56, 189, 248, 0.15);
}

.iso-node-title {
  font-size: 15px;
  font-weight: 700;
  color: #FFFFFF;
}

.iso-node-status {
  font-size: 11px;
  color: #38BDF8;
  font-weight: 600;
  letter-spacing: 0.05em;
  margin-top: 4px;
}
```

---

## 022. BIO-DIGITAL
**Subtítulo:** Precisión Clínica y Microscopía Avanzada en Interfaces Médicas  
**Categoría:** Ciencia / Salud / Biotech  
**Productos habituales:** Portales de Secuenciación Genómica, Decks de Farma, Ensayos Clínicos  
**Combinaciones recomendadas:** Scientific Precision, Bio-Organic  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,500 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --bio-bg: #F8FAFC;
  --bio-card: #FFFFFF;
  --bio-blue-lab: #0066CC;
  --bio-green-synth: #00A86B;
  --bio-dark: #0A192F;
  --bio-border-lab: #E2E8F0;
  --bio-font-sans: "Inter", -apple-system, sans-serif;
  --bio-font-mono: "IBM Plex Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.bio-lab-panel {
  background: var(--bio-bg);
  color: var(--bio-dark);
  font-family: var(--bio-font-sans);
  padding: 40px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bio-specimen-pill">
  <div class="bio-specimen-id">SEQ-CRISPR-904</div>
  <div class="bio-specimen-purity">Pureza: <strong>99.4%</strong></div>
  <button class="bio-btn-sequence" type="button">Analizar Mutación</button>
</div>
```

```css
.bio-specimen-pill {
  background: var(--bio-card);
  border: 1px solid var(--bio-border-lab);
  border-left: 4px solid var(--bio-green-synth);
  border-radius: 8px;
  padding: 20px 24px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  max-width: 600px;
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.03);
}

.bio-specimen-id {
  font-family: var(--bio-font-mono);
  font-size: 13px;
  font-weight: 700;
  color: var(--bio-blue-lab);
}

.bio-specimen-purity {
  font-size: 14px;
}

.bio-btn-sequence {
  background: var(--bio-dark);
  color: #FFFFFF;
  border: none;
  border-radius: 6px;
  padding: 8px 16px;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s ease;
}

.bio-btn-sequence:hover {
  background: var(--bio-green-synth);
}
```

---

## 023. DIGITAL MESH
**Subtítulo:** El Color Líquido: Mallas Cromáticas Fluidas y Gradientes Multidimensionales  
**Categoría:** Tech / Futurista / Cripto Fintech  
**Productos habituales:** Lanzamientos Web3, Finanzas Descentralizadas, Neo-Bancos  
**Combinaciones recomendadas:** Glassmorphism, Quantum Interface  
**Dificultad técnica:** Media | **Precio de referencia:** $1,200 – $2,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --mesh-bg-dark: #0A051B;
  --mesh-cyan: #00D4FF;
  --mesh-magenta: #FF0080;
  --mesh-violet: #8000FF;
  --mesh-mint: #00FF80;

  --mesh-gradient: radial-gradient(circle at 20% 30%, rgba(255, 0, 128, 0.4) 0%, transparent 50%),
                   radial-gradient(circle at 80% 20%, rgba(0, 212, 255, 0.45) 0%, transparent 50%),
                   radial-gradient(circle at 50% 80%, rgba(128, 0, 255, 0.5) 0%, transparent 50%),
                   #0A051B;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.mesh-canvas {
  background: var(--mesh-gradient);
  color: #FFFFFF;
  min-height: 100vh;
  padding: 64px 32px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="mesh-glass-token">
  <span class="mesh-token-badge">LIQUIDEZ TOTAL</span>
  <div class="mesh-token-val">$142,900,200</div>
  <button class="mesh-btn-action" type="button">Conectar Billetera</button>
</div>
```

```css
.mesh-glass-token {
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.15);
  backdrop-filter: blur(24px);
  border-radius: 20px;
  padding: 32px;
  max-width: 380px;
  box-shadow: 0 20px 50px rgba(0, 0, 0, 0.4);
  transition: transform 0.25s ease, border-color 0.25s ease;
}

.mesh-glass-token:hover {
  transform: translateY(-4px);
  border-color: rgba(0, 212, 255, 0.6);
}

.mesh-token-badge {
  font-size: 11px;
  letter-spacing: 0.1em;
  color: #00D4FF;
  font-weight: 700;
}

.mesh-token-val {
  font-size: 32px;
  font-weight: 800;
  margin: 12px 0 24px 0;
  letter-spacing: -0.02em;
}

.mesh-btn-action {
  width: 100%;
  background: linear-gradient(90deg, #00D4FF, #8000FF);
  color: #FFFFFF;
  border: none;
  border-radius: 12px;
  padding: 14px;
  font-weight: 700;
  font-size: 14px;
  cursor: pointer;
  transition: opacity 0.2s ease;
}

.mesh-btn-action:hover {
  opacity: 0.9;
}
```

---

## 024. LITERARY CLASSIC
**Subtítulo:** La Solemne Autoridad del Libro Encuadernado y la Tradición Editorial  
**Categoría:** Cultural / Editorial / Academia de Élite  
**Productos habituales:** Monografías Académicas, Informes de Fundaciones, Bibliotecas Digitales  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,000 – $2,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --lit-paper: #FAF8F5;
  --lit-ink: #2C2C2C;
  --lit-crimson: #8B0000;
  --lit-gold: #C9A84C;
  --lit-rule: #E5DEC9;

  --lit-font-serif: "Garamond", "Caslon", "Mercury", serif;
  --lit-line-height: 1.75;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.lit-page {
  background: var(--lit-paper);
  color: var(--lit-ink);
  font-family: var(--lit-font-serif);
  padding: 80px 60px;
  max-width: 800px;
  margin: 0 auto;
  border-left: 1px solid var(--lit-rule);
  border-right: 1px solid var(--lit-rule);
}

.lit-chapter-num {
  text-align: center;
  font-size: 13px;
  letter-spacing: 0.2em;
  color: var(--lit-crimson);
  text-transform: uppercase;
  margin-bottom: 8px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<blockquote class="lit-quote-block">
  <p class="lit-quote-text">«No hay lectura profunda que no requiera el silencio de las distracciones efímeras.»</p>
  <cite class="lit-author">— Tratado de Humanidades Digitales, Vol. II</cite>
</blockquote>
```

```css
.lit-quote-block {
  border-top: 1px solid var(--lit-gold);
  border-bottom: 1px solid var(--lit-gold);
  padding: 32px 24px;
  margin: 40px 0;
  text-align: center;
}

.lit-quote-text {
  font-style: italic;
  font-size: 20px;
  line-height: 1.6;
  margin: 0 0 12px 0;
}

.lit-author {
  font-size: 13px;
  letter-spacing: 0.08em;
  color: var(--lit-crimson);
  text-transform: uppercase;
  font-style: normal;
}
```

---

## 025. TOPOGRAPHIC
**Subtítulo:** Cartografía de Altura, Curvas de Nivel y Exploración de Terrenos  
**Categoría:** Outdoor / Datos Geoespaciales / Expediciones  
**Productos habituales:** Mapas de Expedición, Informes Mineros/Geológicos, Guías Alpinas  
**Combinaciones recomendadas:** Cartographic, Architectural Blueprint  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --topo-sand: #E8D4A8;
  --topo-paper: #F5EFE0;
  --topo-brown: #886644;
  --topo-rust: #AA5544;
  --topo-lake: #B8D4E8;
  --topo-contour: rgba(136, 102, 68, 0.25);
  --topo-font: "TT Commons", "Garamond", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.topo-sheet {
  background-color: var(--topo-paper);
  color: var(--topo-brown);
  font-family: var(--topo-font);
  padding: 48px;
  background-image: repeating-radial-gradient(ellipse at 50% 50%, transparent 0, transparent 18px, var(--topo-contour) 19px, var(--topo-contour) 20px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="topo-waypoint-card">
  <div class="topo-elev-badge">ELEV. +3,480m</div>
  <div class="topo-point-title">Refugio Cresta Norte</div>
  <div class="topo-coord">42° 41' 18'' N — 0° 38' 22'' E</div>
</div>
```

```css
.topo-waypoint-card {
  background: rgba(245, 239, 224, 0.95);
  border: 1.5px solid var(--topo-brown);
  border-radius: 4px;
  padding: 20px;
  max-width: 320px;
  box-shadow: 4px 4px 0px var(--topo-rust);
}

.topo-elev-badge {
  font-size: 11px;
  font-weight: 800;
  color: var(--topo-rust);
  letter-spacing: 0.05em;
}

.topo-point-title {
  font-size: 18px;
  font-weight: 700;
  margin: 6px 0;
}

.topo-coord {
  font-family: monospace;
  font-size: 11px;
  opacity: 0.8;
}
```

---

## 026. TECH KEYNOTE
**Subtítulo:** La Escena Oscura y el Foco Protagónico de los Grandes Lanzamientos  
**Categoría:** Producto / Corporativo Élite / Presentaciones  
**Productos habituales:** Pitch Decks para Fondos de Capital Riesgo, Keynotes Corporativos  
**Combinaciones recomendadas:** Apple Minimal, Dark Mode OLED  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,200 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --keynote-black: #000000;
  --keynote-zinc: #121214;
  --keynote-text-dim: #86868B;
  --keynote-text-light: #A1A1A6;
  --keynote-white: #FFFFFF;
  --keynote-glow: radial-gradient(circle at 50% 0%, rgba(255, 255, 255, 0.12) 0%, transparent 70%);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.keynote-slide {
  background-color: var(--keynote-black);
  background-image: var(--keynote-glow);
  color: var(--keynote-white);
  padding: 80px 48px;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  text-align: center;
}

.keynote-monumental-stat {
  font-size: clamp(4rem, 12vw, 10rem);
  font-weight: 800;
  letter-spacing: -0.05em;
  line-height: 0.9;
  margin: 20px 0;
  background: linear-gradient(180deg, #FFFFFF 30%, #86868B 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="keynote-reveal-box">
  <span class="keynote-badge">UN MILLÓN DE VECES MÁS RÁPIDO</span>
  <h2 class="keynote-statement">El nuevo estándar computacional.</h2>
</div>
```

```css
.keynote-reveal-box {
  background: var(--keynote-zinc);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 18px;
  padding: 32px 48px;
  max-width: 680px;
}

.keynote-badge {
  font-size: 12px;
  letter-spacing: 0.15em;
  text-transform: uppercase;
  color: var(--keynote-text-light);
  font-weight: 600;
}

.keynote-statement {
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.02em;
  margin-top: 12px;
}
```

---

## 027. NEUBRUTALISM
**Subtítulo:** Honestidad Estructural, Trazos Hiper-Gruesos y Contraste Despiadado  
**Categoría:** Actitud / Startups / Software Indie  
**Productos habituales:** Herramientas para Desarrolladores, Landing Pages con Alta Tasa de Conversión  
**Combinaciones recomendadas:** Corporate Memphis, Y2K  
**Dificultad técnica:** Baja | **Precio de referencia:** $600 – $1,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --neubrutal-bg: #CCFF00;
  --neubrutal-card: #FFFFFF;
  --neubrutal-black: #000000;
  --neubrutal-pink: #FF69B4;
  --neubrutal-cyan: #00FFFF;
  --neubrutal-yellow: #FDC800;

  --neubrutal-border: 4px solid #000000;
  --neubrutal-shadow: 8px 8px 0px #000000;
  --neubrutal-radius: 0px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.neubrutal-canvas {
  background: var(--neubrutal-bg);
  color: var(--neubrutal-black);
  padding: 48px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="neubrutal-box">
  <div class="neubrutal-header-pill">VERSIÓN 2.0 LISTA</div>
  <h3 class="neubrutal-h3">SIN VUELTAS. SIN FUGAS.</h3>
  <button class="neubrutal-btn" type="button">DESCARGAR AHORA</button>
</div>
```

```css
.neubrutal-box {
  background: var(--neubrutal-card);
  border: var(--neubrutal-border);
  box-shadow: var(--neubrutal-shadow);
  padding: 32px;
  max-width: 400px;
  transition: transform 0.1s ease, box-shadow 0.1s ease;
}

.neubrutal-box:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--neubrutal-black);
}

.neubrutal-header-pill {
  background: var(--neubrutal-pink);
  border: 2px solid var(--neubrutal-black);
  display: inline-block;
  padding: 4px 12px;
  font-weight: 900;
  font-size: 12px;
}

.neubrutal-h3 {
  font-size: 28px;
  font-weight: 900;
  margin: 16px 0 24px 0;
}

.neubrutal-btn {
  background: var(--neubrutal-cyan);
  border: var(--neubrutal-border);
  padding: 14px 28px;
  font-weight: 900;
  font-size: 14px;
  cursor: pointer;
  box-shadow: 4px 4px 0px var(--neubrutal-black);
  transition: transform 0.1s ease, box-shadow 0.1s ease;
}

.neubrutal-btn:active {
  transform: translate(4px, 4px);
  box-shadow: 0px 0px 0px var(--neubrutal-black);
}
```

---

## 028. BAUHAUS MODERNISM
**Subtítulo:** Forma, Función y la Tríada Primaria (Rojo, Azul, Amarillo)  
**Categoría:** Diseño / Arquitectura / Educación  
**Productos habituales:** Libros de Diseño, Manifiestos, Estudios de Interiorismo  
**Combinaciones recomendadas:** De Stijl, Swiss Style  
**Dificultad técnica:** Baja | **Precio de referencia:** $900 – $2,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --bauhaus-white: #FFFFFF;
  --bauhaus-black: #000000;
  --bauhaus-red: #E31C25;
  --bauhaus-blue: #0033B5;
  --bauhaus-yellow: #FDDD00;

  --bauhaus-font: "Futura", "Avenir", -apple-system, sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.bauhaus-frame {
  background: var(--bauhaus-white);
  color: var(--bauhaus-black);
  font-family: var(--bauhaus-font);
  padding: 48px;
  display: grid;
  grid-template-columns: repeat(12, 1fr);
  gap: 16px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bauhaus-card-geo">
  <div class="bauhaus-circle"></div>
  <div class="bauhaus-desc">
    <h4>FORMA Y FUNCIÓN</h4>
    <p>El diseño no es una profesión, sino una actitud de rigor geométrico.</p>
  </div>
</div>
```

```css
.bauhaus-card-geo {
  border: 3px solid var(--bauhaus-black);
  padding: 24px;
  display: flex;
  align-items: center;
  gap: 24px;
  max-width: 480px;
  background: var(--bauhaus-white);
  transition: border-color 0.2s ease;
}

.bauhaus-circle {
  width: 56px;
  height: 56px;
  background: var(--bauhaus-red);
  border-radius: 50%;
  border: 2px solid var(--bauhaus-black);
  flex-shrink: 0;
  transition: background 0.2s ease;
}

.bauhaus-card-geo:hover .bauhaus-circle {
  background: var(--bauhaus-blue);
}
```

---

## 029. JAPANDI
**Subtítulo:** La Calma Táctica: Fusión Escandinava y Wabi-Sabi Oriental  
**Categoría:** Bienestar / Lujo Silencioso / Hotelería  
**Productos habituales:** Catálogos de Mobiliario Artesanal, Guías de Meditación, Resorts Exclusivos  
**Combinaciones recomendadas:** Wabi-Sabi, Biophilic Luxury  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,500 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --japandi-bg: #FAF8F5;
  --japandi-sand: #E8E4DE;
  --japandi-wood: #C4956A;
  --japandi-moss: #4A5D4A;
  --japandi-charcoal: #1A1A1A;

  --japandi-font-serif: "Noto Serif JP", "Lora", serif;
  --japandi-font-sans: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.japandi-serene-canvas {
  background: var(--japandi-bg);
  color: var(--japandi-charcoal);
  font-family: var(--japandi-font-sans);
  padding: 80px 48px;
  line-height: 1.8;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="japandi-item-preview">
  <span class="japandi-wood-tag">ROBLE NATURAL MACIZO</span>
  <h3 class="japandi-piece-title">Mesa de Té Asahi</h3>
  <p class="japandi-craft-note">Tratada con ceras botánicas libres de solventes sintéticos.</p>
</div>
```

```css
.japandi-item-preview {
  background: #FFFFFF;
  border: 1px solid var(--japandi-sand);
  padding: 32px;
  border-radius: 4px;
  max-width: 360px;
  transition: border-color 0.3s ease;
}

.japandi-item-preview:hover {
  border-color: var(--japandi-wood);
}

.japandi-wood-tag {
  font-size: 11px;
  letter-spacing: 0.15em;
  color: var(--japandi-moss);
  font-weight: 600;
}

.japandi-piece-title {
  font-family: var(--japandi-font-serif);
  font-size: 22px;
  font-weight: 400;
  margin: 10px 0;
}

.japandi-craft-note {
  font-size: 13px;
  color: #666666;
  margin: 0;
}
```

---

## 030. CYBER NEON
**Subtítulo:** Resplandor de Neón, Cables Expuestos y Tensión Eléctrica Nocturna  
**Categoría:** Gaming / Cripto / Música Electrónica  
**Productos habituales:** Lanzamientos de Videojuegos, Decks para Festivales de Música Electrónica, Clubes Exclusivos  
**Combinaciones recomendadas:** Terminal/Glitch, Y2K  
**Dificultad técnica:** Media | **Precio de referencia:** $1,100 – $2,700  

### 1. Variables CSS (Design Tokens)
```css
:root {
  --neon-bg: #0D0D0D;
  --neon-surface: #141414;
  --neon-cyan: #00FFFF;
  --neon-green: #39FF14;
  --neon-magenta: #FF00FF;
  --neon-yellow: #FFFF00;

  --neon-border: 1px solid var(--neon-cyan);
  --neon-glow-cyan: 0 0 16px rgba(0, 255, 255, 0.4);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.neon-chamber {
  background: var(--neon-bg);
  color: #FFFFFF;
  padding: 48px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<button class="neon-btn-pulse" type="button">
  <span>INICIAR TRANSMISIÓN</span>
</button>
```

```css
.neon-btn-pulse {
  background: transparent;
  color: var(--neon-cyan);
  border: 2px solid var(--neon-cyan);
  padding: 16px 36px;
  font-family: monospace;
  font-size: 14px;
  font-weight: 700;
  letter-spacing: 0.15em;
  cursor: pointer;
  box-shadow: var(--neon-glow-cyan), inset 0 0 10px rgba(0, 255, 255, 0.2);
  transition: all 0.25s ease;
}

.neon-btn-pulse:hover {
  background: var(--neon-cyan);
  color: var(--neon-bg);
  box-shadow: 0 0 30px var(--neon-cyan);
}
```
