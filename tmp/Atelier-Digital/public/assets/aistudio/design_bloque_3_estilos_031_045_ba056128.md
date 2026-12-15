# DESIGN.md — BLOQUE 3: ESTILOS 031 A 045 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 031. CORPORATE MEMPHIS
**Subtítulo:** La Calidez de lo Flat y lo Incluyente: El Lenguaje Visual de la Gran Tecnológica  
**Categoría:** Corporate / Tech / HR / Comms  
**Productos habituales:** Guías de Onboarding, Portales de Cultura de Empresa, Informes de Diversidad y Equidad, SaaS Amigables  
**Combinaciones recomendadas:** Playful Maximalism, Claymorphism  
**Dificultad técnica:** Baja | **Precio de referencia:** $800 – $2,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --memphis-bg: #F8F9FE;
  --memphis-card: #FFFFFF;
  --memphis-purple: #5856D6;
  --memphis-coral: #FF6B6B;
  --memphis-teal: #4ECDC4;
  --memphis-yellow: #FFD93D;
  --memphis-text: #2D3748;
  --memphis-text-muted: #718096;
  --memphis-border: rgba(88, 86, 214, 0.12);

  /* Tipografía */
  --memphis-font-display: "Plus Jakarta Sans", "Poppins", sans-serif;
  --memphis-font-body: "Inter", -apple-system, sans-serif;

  /* Estructura & Elevación */
  --memphis-radius-card: 20px;
  --memphis-radius-pill: 999px;
  --memphis-shadow: 0 10px 30px rgba(88, 86, 214, 0.08);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.memphis-canvas {
  background: var(--memphis-bg);
  color: var(--memphis-text);
  font-family: var(--memphis-font-body);
  padding: 48px;
}

.memphis-team-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
  gap: 28px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="memphis-onboarding-tile">
  <div class="memphis-blob-avatar">
    <div class="memphis-avatar-icon">👋</div>
  </div>
  <span class="memphis-badge-step">Paso 01 de 04</span>
  <h3 class="memphis-tile-title">Bienvenido a la Tribu</h3>
  <p class="memphis-tile-desc">Configura tu perfil colaborativo y conoce a tu mentor en los primeros 10 minutos.</p>
  <button class="memphis-btn-warm" type="button">Comenzar Inducción</button>
</div>
```

```css
.memphis-onboarding-tile {
  background: var(--memphis-card);
  border: 1px solid var(--memphis-border);
  border-radius: var(--memphis-radius-card);
  padding: 36px 28px;
  box-shadow: var(--memphis-shadow);
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  transition: transform 0.25s cubic-bezier(0.34, 1.56, 0.64, 1), box-shadow 0.25s ease;
}

.memphis-onboarding-tile:hover {
  transform: translateY(-4px);
  box-shadow: 0 16px 36px rgba(88, 86, 214, 0.14);
}

.memphis-blob-avatar {
  width: 64px;
  height: 64px;
  background: var(--memphis-yellow);
  border-radius: 40% 60% 70% 30% / 40% 50% 60% 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 28px;
  margin-bottom: 20px;
  transition: transform 0.3s ease;
}

.memphis-onboarding-tile:hover .memphis-blob-avatar {
  transform: rotate(8deg) scale(1.08);
}

.memphis-badge-step {
  font-family: var(--memphis-font-display);
  font-size: 11px;
  font-weight: 700;
  color: var(--memphis-purple);
  background: rgba(88, 86, 214, 0.1);
  padding: 4px 12px;
  border-radius: var(--memphis-radius-pill);
  margin-bottom: 12px;
}

.memphis-tile-title {
  font-family: var(--memphis-font-display);
  font-size: 22px;
  font-weight: 700;
  color: var(--memphis-text);
  margin: 0 0 10px 0;
}

.memphis-tile-desc {
  font-size: 14px;
  line-height: 1.6;
  color: var(--memphis-text-muted);
  margin: 0 0 24px 0;
}

.memphis-btn-warm {
  background: var(--memphis-purple);
  color: #FFFFFF;
  border: none;
  border-radius: var(--memphis-radius-pill);
  padding: 12px 24px;
  font-family: var(--memphis-font-display);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 0 4px 14px rgba(88, 86, 214, 0.3);
  transition: all 0.2s ease;
}

.memphis-btn-warm:hover {
  background: #4745b8;
  box-shadow: 0 6px 18px rgba(88, 86, 214, 0.45);
}
```

---

## 032. RETRO MUSIC
**Subtítulo:** El Calor del Vinilo, el Papel Envejecido y la Tipografía Desgastada  
**Categoría:** Música / Nostalgia / Cultura / Destilados Artesanales  
**Productos habituales:** Carátulas de LPs, Catálogos de Festivales, Menús de Bares Speakeasy, Fichas de Vinilo  
**Combinaciones recomendadas:** Riso Print, Mid-Century Modern  
**Dificultad técnica:** Media | **Precio de referencia:** $900 – $2,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --music-cream: #F4E4BC;
  --music-sand: #E8D4A8;
  --music-rust: #7B2D26;
  --music-olive: #556B2F;
  --music-navy: #2C3E50;
  --music-gold: #C9A84C;
  --music-groove: #1A1A1A;

  /* Tipografía */
  --music-font-display: "Cooper Black", "Grecian", serif;
  --music-font-grotesk: "Bebas Neue", "Impact", sans-serif;
  --music-font-meta: "Courier New", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.music-sleeve {
  background: var(--music-cream);
  color: var(--music-navy);
  padding: 48px;
  border: 4px solid var(--music-rust);
  position: relative;
  background-image: radial-gradient(var(--music-sand) 1px, transparent 0);
  background-size: 12px 12px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="music-track-card">
  <div class="music-vinyl-circle">
    <div class="music-vinyl-core"></div>
  </div>
  <div class="music-track-meta">
    <span class="music-rpm-badge">33 ⅓ RPM • STEREO</span>
    <h4 class="music-track-title">Lado A — Balada del Asfalto</h4>
    <div class="music-track-length">Duración: 06:42 min</div>
  </div>
  <button class="music-btn-needle" type="button">Colocar Aguja</button>
</div>
```

```css
.music-track-card {
  background: var(--music-cream);
  border: 2px solid var(--music-navy);
  border-radius: 4px;
  padding: 24px;
  display: flex;
  align-items: center;
  gap: 20px;
  max-width: 520px;
  box-shadow: 6px 6px 0px var(--music-rust);
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.music-track-card:hover {
  transform: translate(-2px, -2px);
  box-shadow: 8px 8px 0px var(--music-navy);
}

.music-vinyl-circle {
  width: 60px;
  height: 60px;
  background: repeating-radial-gradient(
    circle at center,
    #111 0px,
    #111 2px,
    #222 3px,
    #111 4px
  );
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  border: 1px solid #000;
}

.music-vinyl-core {
  width: 18px;
  height: 18px;
  background: var(--music-gold);
  border-radius: 50%;
  border: 2px solid #111;
}

.music-track-meta {
  flex: 1;
}

.music-rpm-badge {
  font-family: var(--music-font-meta);
  font-size: 10px;
  font-weight: 700;
  color: var(--music-rust);
  letter-spacing: 0.1em;
}

.music-track-title {
  font-family: var(--music-font-display);
  font-size: 19px;
  color: var(--music-navy);
  margin: 4px 0 6px 0;
}

.music-track-length {
  font-family: var(--music-font-meta);
  font-size: 11px;
  color: #666;
}

.music-btn-needle {
  background: var(--music-rust);
  color: var(--music-cream);
  border: 2px solid var(--music-navy);
  padding: 10px 16px;
  font-family: var(--music-font-grotesk);
  font-size: 14px;
  letter-spacing: 0.05em;
  cursor: pointer;
  box-shadow: 3px 3px 0px var(--music-navy);
  transition: all 0.15s ease;
}

.music-btn-needle:hover {
  background: var(--music-gold);
  color: var(--music-navy);
}
```

---

## 033. BARROCO DIGITAL
**Subtítulo:** El Exceso como Virtuosismo: Ornamentación, Profundidad y Dramatismo  
**Categoría:** Lujo Extremo / Hotelería de Palacio / Haute Horlogerie  
**Productos habituales:** Menús de Gala, Cartas de Alta Joyería, Sellos de Bodega Exclusiva  
**Combinaciones recomendadas:** Art Deco, Illuminated Manuscript  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --baroque-obsidian: #0A0A0A;
  --baroque-royal-navy: #0A1A3A;
  --baroque-crimson-velvet: #4A0E0E;
  --baroque-gold: #D4AF37;
  --baroque-bronze: #B87333;
  --baroque-silver: #C0C0C0;
  --baroque-parchment: #FDFBF7;

  /* Tipografía */
  --baroque-font-serif: "Cinzel", "Didot", "Playfair Display", serif;
  --baroque-font-script: "Pinyon Script", "Great Vibes", cursive;

  /* Superficies & Brillos */
  --baroque-border-gold: 1px solid rgba(212, 175, 55, 0.4);
  --baroque-gold-gradient: linear-gradient(135deg, #FFF3B0 0%, #D4AF37 50%, #996515 100%);
  --baroque-shadow-deep: 0 16px 40px rgba(0, 0, 0, 0.8), inset 0 0 20px rgba(212, 175, 55, 0.1);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.baroque-chamber {
  background: radial-gradient(circle at center, #1a1010 0%, var(--baroque-obsidian) 100%);
  color: var(--baroque-parchment);
  font-family: var(--baroque-font-serif);
  padding: 60px 40px;
  position: relative;
  border: 12px double var(--baroque-gold);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="baroque-medal-seal">
  <div class="baroque-filigree-corner">✦</div>
  <span class="baroque-vintage-year">MILLESIME 1928</span>
  <h3 class="baroque-seal-name">Grand Cru Royal Réserve</h3>
  <p class="baroque-seal-desc">Crianza en barrica de roble centenario. Tirada numerada de 300 frascos con lacre borgoña.</p>
  <button class="baroque-btn-crest" type="button">Adquirir Asignación</button>
</div>
```

```css
.baroque-medal-seal {
  background: linear-gradient(180deg, #161616 0%, #0d0d0d 100%);
  border: 1px solid var(--baroque-gold);
  padding: 40px 32px;
  max-width: 440px;
  text-align: center;
  position: relative;
  box-shadow: var(--baroque-shadow-deep);
  transition: transform 0.3s ease, border-color 0.3s ease;
}

.baroque-medal-seal:hover {
  transform: translateY(-4px);
  border-color: #FFF3B0;
}

.baroque-filigree-corner {
  position: absolute;
  top: 10px;
  right: 12px;
  color: var(--baroque-gold);
  font-size: 16px;
  opacity: 0.7;
}

.baroque-vintage-year {
  font-size: 11px;
  letter-spacing: 0.3em;
  color: var(--baroque-gold);
  text-transform: uppercase;
  font-weight: 600;
}

.baroque-seal-name {
  font-size: 26px;
  font-weight: 400;
  letter-spacing: 0.04em;
  background: var(--baroque-gold-gradient);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  margin: 14px 0 18px 0;
}

.baroque-seal-desc {
  font-size: 13px;
  line-height: 1.7;
  color: #A3A3A3;
  margin-bottom: 28px;
}

.baroque-btn-crest {
  background: transparent;
  color: var(--baroque-gold);
  border: 1px solid var(--baroque-gold);
  padding: 12px 28px;
  font-family: var(--baroque-font-serif);
  font-size: 12px;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.25s ease;
}

.baroque-btn-crest:hover {
  background: var(--baroque-gold);
  color: #0A0A0A;
  box-shadow: 0 0 20px rgba(212, 175, 55, 0.4);
}
```

---

## 034. TECH-NOIR
**Subtítulo:** La Estética de la Sala de Máquinas: Acero, Óxido y Control  
**Categoría:** Industrial / B2B / Heavy Tech / Finanzas de Alta Frecuencia  
**Productos habituales:** Dashboards de Planta de Fabricación, Paneles SCADA, Decks Industriales de Minería  
**Combinaciones recomendadas:** Data Noir, Architectural Blueprint  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,100 – $2,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --noir-steel-dark: #111214;
  --noir-steel-panel: #1C1E22;
  --noir-steel-border: #2E3034;
  --noir-rust-orange: #C87030;
  --noir-gauge-red: #E32735;
  --noir-lead: #D8D0C0;
  --noir-text-muted: #8E929B;

  /* Tipografía */
  --noir-font-stencil: "DIN Condensed", "Barlow Condensed", sans-serif;
  --noir-font-mono: "Share Tech Mono", monospace;

  /* Acabados */
  --noir-panel-border: 1px solid var(--noir-steel-border);
  --noir-radius: 2px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.noir-factory-console {
  background: var(--noir-steel-dark);
  color: var(--noir-lead);
  font-family: var(--noir-font-mono);
  padding: 40px;
  border: 2px solid var(--noir-steel-border);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="noir-pressure-module">
  <div class="noir-module-header">
    <span class="noir-gauge-code">TURBINA-08 // PRESIÓN HIDRÁULICA</span>
    <span class="noir-status-tag">NOMINAL</span>
  </div>
  <div class="noir-kpi-block">
    <span class="noir-metric-readout">4,820</span>
    <span class="noir-metric-unit">PSI</span>
  </div>
  <button class="noir-btn-override" type="button">PURGA MANUAL</button>
</div>
```

```css
.noir-pressure-module {
  background: var(--noir-steel-panel);
  border: var(--noir-panel-border);
  border-left: 4px solid var(--noir-rust-orange);
  padding: 24px;
  max-width: 380px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.5);
  transition: border-color 0.2s ease;
}

.noir-pressure-module:hover {
  border-color: var(--noir-rust-orange);
}

.noir-module-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.noir-gauge-code {
  font-family: var(--noir-font-mono);
  font-size: 11px;
  color: var(--noir-text-muted);
  letter-spacing: 0.05em;
}

.noir-status-tag {
  background: rgba(200, 112, 48, 0.15);
  color: var(--noir-rust-orange);
  font-size: 10px;
  font-weight: 700;
  padding: 2px 6px;
  border: 1px solid var(--noir-rust-orange);
}

.noir-kpi-block {
  display: flex;
  align-items: baseline;
  gap: 8px;
  margin-bottom: 20px;
}

.noir-metric-readout {
  font-family: var(--noir-font-stencil);
  font-size: 48px;
  font-weight: 700;
  color: #FFFFFF;
  line-height: 1;
}

.noir-metric-unit {
  font-size: 14px;
  color: var(--noir-text-muted);
}

.noir-btn-override {
  width: 100%;
  background: #24272D;
  color: var(--noir-lead);
  border: 1px solid var(--noir-steel-border);
  border-radius: var(--noir-radius);
  padding: 10px 16px;
  font-family: var(--noir-font-mono);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.noir-btn-override:hover {
  background: var(--noir-gauge-red);
  color: #FFFFFF;
  border-color: var(--noir-gauge-red);
}
```

---

## 035. NEW ECO
**Subtítulo:** El Lujo de lo Natural: Sostenibilidad sin Sacrificar la Sofisticación  
**Categoría:** Sostenibilidad / Lujo Silencioso / Bienestar  
**Productos habituales:** Informes de Impacto B-Corp, Cosmética Botánica de Lujo, Packaging Biodegradable  
**Combinaciones recomendadas:** Biophilic Luxury, Botanical  
**Dificultad técnica:** Media | **Precio de referencia:** $1,200 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --eco-bg: #FAF8F5;
  --eco-forest: #2D5A27;
  --eco-moss: #4A5D4A;
  --eco-olive: #6B8E23;
  --eco-sage: #87A96B;
  --eco-earth: #8B7355;
  --eco-terracotta: #C4956A;
  --eco-gold: #C9A84C;
  --eco-text: #212529;

  /* Tipografía */
  --eco-font-display: "Ogg", "Cormorant Garamond", serif;
  --eco-font-sans: "Plus Jakarta Sans", sans-serif;
  --eco-radius: 12px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.eco-estate-page {
  background: var(--eco-bg);
  color: var(--eco-text);
  font-family: var(--eco-font-sans);
  padding: 60px 48px;
  line-height: 1.7;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="eco-botanical-tile">
  <span class="eco-harvest-badge">COSECHA BIODINÁMICA</span>
  <h3 class="eco-product-heading">Aceite Botánico N° 07</h3>
  <p class="eco-product-copy">100% prensado en frío a partir de semillas de jojoba silvestre certificada por Ecocert.</p>
  <div class="eco-footer-row">
    <span class="eco-metric-water">0L Huella Hídrica</span>
    <button class="eco-btn-pill" type="button">Descubrir Fórmula</button>
  </div>
</div>
```

```css
.eco-botanical-tile {
  background: #FFFFFF;
  border: 1px solid rgba(74, 93, 74, 0.15);
  border-radius: var(--eco-radius);
  padding: 32px;
  max-width: 420px;
  box-shadow: 0 4px 20px rgba(45, 90, 39, 0.04);
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}

.eco-botanical-tile:hover {
  transform: translateY(-3px);
  box-shadow: 0 12px 30px rgba(45, 90, 39, 0.08);
}

.eco-harvest-badge {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  color: var(--eco-forest);
  text-transform: uppercase;
}

.eco-product-heading {
  font-family: var(--eco-font-display);
  font-size: 26px;
  font-weight: 400;
  color: var(--eco-forest);
  margin: 10px 0 12px 0;
}

.eco-product-copy {
  font-size: 14px;
  line-height: 1.6;
  color: #555555;
  margin-bottom: 24px;
}

.eco-footer-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-top: 1px solid #ECE7DE;
  padding-top: 16px;
}

.eco-metric-water {
  font-size: 12px;
  font-weight: 600;
  color: var(--eco-moss);
}

.eco-btn-pill {
  background: var(--eco-forest);
  color: #FFFFFF;
  border: none;
  border-radius: 999px;
  padding: 8px 18px;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s ease;
}

.eco-btn-pill:hover {
  background: var(--eco-olive);
}
```

---

## 036. HOLOGRAPHIC
**Subtítulo:** La Superficie que Cambia de Color: El Lujo del Futuro  
**Categoría:** Tech / Lujo Futurista / Moda Digital / Metaverso  
**Productos habituales:** Lanzamientos de Wearables, Moda Virtual, Acceso VIP a Comunidades Web3  
**Combinaciones recomendadas:** Digital Mesh, Quantum Interface  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --holo-bg: #1A1A2E;
  --holo-pink: #F277DE;
  --holo-purple: #9177F2;
  --holo-blue: #77A0F2;
  --holo-ice: #BDCAF2;
  --holo-base-surface: #F5F5F7;

  /* Gradiente Iridiscente */
  --holo-iridescent: linear-gradient(
    135deg,
    rgba(242, 119, 222, 0.45) 0%,
    rgba(145, 119, 242, 0.35) 25%,
    rgba(119, 160, 242, 0.45) 50%,
    rgba(189, 202, 242, 0.35) 75%,
    rgba(242, 119, 222, 0.45) 100%
  );

  /* Tipografía */
  --holo-font: "Geist", "Inter", sans-serif;
  --holo-radius: 22px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.holo-universe {
  background: var(--holo-bg);
  min-height: 100vh;
  padding: 60px 32px;
  color: #FFFFFF;
  font-family: var(--holo-font);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="holo-pass-card">
  <div class="holo-specular-glare"></div>
  <span class="holo-tag-status">PASE FUNDADOR // GEN-1</span>
  <h3 class="holo-token-title">SYNTH-HORIZON</h3>
  <div class="holo-auth-fingerprint">ID: 0x9F41…B7C2</div>
  <button class="holo-btn-claim" type="button">AUTORIZAR ACCESO</button>
</div>
```

```css
.holo-pass-card {
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.25);
  border-radius: var(--holo-radius);
  padding: 36px 28px;
  position: relative;
  overflow: hidden;
  max-width: 380px;
  backdrop-filter: blur(20px);
  box-shadow: 0 15px 35px rgba(0, 0, 0, 0.5);
  transition: transform 0.3s ease, border-color 0.3s ease;
}

.holo-pass-card::before {
  content: "";
  position: absolute;
  inset: 0;
  background: var(--holo-iridescent);
  opacity: 0.3;
  mix-blend-mode: overlay;
  pointer-events: none;
  transition: opacity 0.3s ease;
}

.holo-pass-card:hover {
  transform: translateY(-5px);
  border-color: rgba(242, 119, 222, 0.6);
}

.holo-pass-card:hover::before {
  opacity: 0.6;
}

.holo-tag-status {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  color: var(--holo-pink);
}

.holo-token-title {
  font-size: 26px;
  font-weight: 800;
  margin: 12px 0 6px 0;
  letter-spacing: -0.01em;
}

.holo-auth-fingerprint {
  font-family: monospace;
  font-size: 12px;
  color: var(--holo-ice);
  margin-bottom: 24px;
}

.holo-btn-claim {
  width: 100%;
  background: linear-gradient(90deg, var(--holo-pink), var(--holo-blue));
  border: none;
  border-radius: 12px;
  color: #FFFFFF;
  padding: 14px;
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: filter 0.2s ease;
}

.holo-btn-claim:hover {
  filter: brightness(1.15);
}
```

---

## 037. ARCHITECTURAL BLUEPRINT
**Subtítulo:** El Plano como Documento de Poder y Rigor Metodológico  
**Categoría:** Ingeniería / Estrategia / Consultoría de Élite  
**Productos habituales:** Presentaciones de Estrategia McKinsey/BCG, Informes de Viabilidad de Infraestructura, Auditorías de Sistemas  
**Combinaciones recomendadas:** Swiss Style, Data Noir  
**Dificultad técnica:** Media | **Precio de referencia:** $1,497 – $4,997  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --blueprint-navy: #003153;
  --blueprint-dark: #0A1628;
  --blueprint-cyan: #00B4D8;
  --blueprint-ice: #CAF0F8;
  --blueprint-grid: rgba(202, 240, 248, 0.15);
  --blueprint-danger: #E53935;
  --blueprint-white: #FFFFFF;

  /* Tipografía */
  --blueprint-font-mono: "IBM Plex Mono", "Courier New", monospace;
  --blueprint-font-sans: "Inter Tight", "Helvetica Neue", sans-serif;

  /* Retícula */
  --blueprint-grid-size: 24px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.blueprint-sheet {
  background-color: var(--blueprint-navy);
  background-image: 
    linear-gradient(var(--blueprint-grid) 1px, transparent 1px),
    linear-gradient(90deg, var(--blueprint-grid) 1px, transparent 1px);
  background-size: var(--blueprint-grid-size) var(--blueprint-grid-size);
  color: var(--blueprint-white);
  font-family: var(--blueprint-font-mono);
  padding: 48px;
  border: 2px solid var(--blueprint-cyan);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="blueprint-spec-box">
  <div class="blueprint-box-header">
    <span class="blueprint-ref-id">[SECCIÓN 4.1] MATRIZ DE RIESGO</span>
    <span class="blueprint-dim-marker">ESC: 1:50</span>
  </div>
  <h4 class="blueprint-h4">Protocolo de Resiliencia Sísmica</h4>
  <p class="blueprint-text">Coeficiente de amortiguamiento dinámico validado para aceleraciones de hasta 0.45g en suelo rocoso.</p>
  <button class="blueprint-btn-vector" type="button">DESPLEGAR VECTOR TÉCNICO</button>
</div>
```

```css
.blueprint-spec-box {
  background: rgba(10, 22, 40, 0.88);
  border: 1px solid var(--blueprint-cyan);
  padding: 24px;
  max-width: 440px;
  position: relative;
  box-shadow: 0 0 15px rgba(0, 180, 216, 0.15);
  transition: all 0.2s ease;
}

.blueprint-spec-box:hover {
  border-color: var(--blueprint-white);
  box-shadow: 0 0 25px rgba(0, 180, 216, 0.3);
}

.blueprint-box-header {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(202, 240, 248, 0.3);
  padding-bottom: 8px;
  margin-bottom: 16px;
  font-size: 11px;
  color: var(--blueprint-cyan);
}

.blueprint-h4 {
  font-family: var(--blueprint-font-sans);
  font-size: 20px;
  font-weight: 700;
  letter-spacing: -0.01em;
  margin: 0 0 10px 0;
}

.blueprint-text {
  font-size: 12px;
  line-height: 1.6;
  color: var(--blueprint-ice);
  margin-bottom: 20px;
}

.blueprint-btn-vector {
  background: transparent;
  color: var(--blueprint-cyan);
  border: 1px solid var(--blueprint-cyan);
  padding: 10px 18px;
  font-family: var(--blueprint-font-mono);
  font-size: 11px;
  font-weight: 700;
  cursor: pointer;
  letter-spacing: 0.08em;
  transition: all 0.15s ease;
}

.blueprint-btn-vector:hover {
  background: var(--blueprint-cyan);
  color: var(--blueprint-dark);
}
```

---

## 038. KINETIC TYPOGRAPHY
**Subtítulo:** La Tipografía en Movimiento como Protagonista Absoluta  
**Categoría:** Creativo / Experimental / Festivales / Revistas de Arte  
**Productos habituales:** Lanzamientos Musicales, Sitios Web de Diseñadores, Campañas de Activismo Visual  
**Combinaciones recomendadas:** Abstract, Glitch Aesthetic  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,500 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --kinetic-bg: #000000;
  --kinetic-white: #FFFFFF;
  --kinetic-cyan: #00FFFF;
  --kinetic-magenta: #FF00FF;

  /* Tipografía */
  --kinetic-font-extreme: "Druk Wide", "Impact", "Anton", sans-serif;
  --kinetic-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.kinetic-board {
  background: var(--kinetic-bg);
  color: var(--kinetic-white);
  padding: 48px 24px;
  min-height: 100vh;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  justify-content: center;
}

.kinetic-marquee-lane {
  display: flex;
  white-space: nowrap;
  gap: 32px;
  animation: kinetic-scroll 16s linear infinite;
}

@keyframes kinetic-scroll {
  from { transform: translateX(0); }
  to { transform: translateX(-50%); }
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="kinetic-action-card">
  <span class="kinetic-hover-word" data-word="DISRUPCIÓN">DISRUPCIÓN</span>
  <p class="kinetic-caption">Tensión constante entre masa tipográfica y velocidad de lectura.</p>
  <button class="kinetic-btn-invert" type="button">ALTERAR RITMO</button>
</div>
```

```css
.kinetic-action-card {
  border: 2px solid var(--kinetic-white);
  padding: 32px;
  max-width: 440px;
  background: #0D0D0D;
  transition: all 0.2s ease;
}

.kinetic-hover-word {
  display: block;
  font-family: var(--kinetic-font-extreme);
  font-size: clamp(2rem, 5vw, 4rem);
  text-transform: uppercase;
  color: transparent;
  -webkit-text-stroke: 1.5px var(--kinetic-white);
  transition: all 0.2s ease;
  line-height: 0.95;
  margin-bottom: 16px;
}

.kinetic-action-card:hover .kinetic-hover-word {
  color: var(--kinetic-cyan);
  -webkit-text-stroke: 1.5px var(--kinetic-cyan);
  transform: skewX(-8deg);
}

.kinetic-caption {
  font-family: var(--kinetic-font-body);
  font-size: 14px;
  color: #A0A0A0;
  line-height: 1.5;
  margin-bottom: 24px;
}

.kinetic-btn-invert {
  background: var(--kinetic-white);
  color: #000000;
  border: none;
  padding: 12px 24px;
  font-family: var(--kinetic-font-extreme);
  font-size: 13px;
  letter-spacing: 0.05em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.kinetic-btn-invert:hover {
  background: var(--kinetic-magenta);
  color: var(--kinetic-white);
}
```

---

## 039. GLITCH AESTHETIC
**Subtítulo:** El Error como Forma de Arte: Corrupción, Ruido y Señal  
**Categoría:** Tech / Underground / Ciberseguridad / Música Experimental  
**Productos habituales:** Portales de Criptografía, CTF Competitions, Portadas de Música Electrónica  
**Combinaciones recomendadas:** Terminal/Glitch, Cyber Neon  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,300 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --glitch-bg: #000000;
  --glitch-green: #00FF00;
  --glitch-cyan: #00FFFF;
  --glitch-magenta: #FF00FF;
  --glitch-amber: #FFB000;

  /* Tipografía */
  --glitch-font-mono: "VT323", "Courier New", monospace;
  --glitch-font-sans: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.glitch-terminal-frame {
  background: var(--glitch-bg);
  color: var(--glitch-cyan);
  font-family: var(--glitch-font-mono);
  padding: 48px;
  position: relative;
  overflow: hidden;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="glitch-data-pod">
  <div class="glitch-text-wrapper" data-text="ERROR_0x892A">
    <span class="glitch-text-base">ERROR_0x892A</span>
  </div>
  <p class="glitch-log-note">Buffer overflow detectado en sector de memoria 14F. Parche de seguridad no aplicado.</p>
  <button class="glitch-btn-trigger" type="button">[DECODIFICAR PAYLOAD]</button>
</div>
```

```css
.glitch-data-pod {
  background: rgba(10, 10, 10, 0.95);
  border: 1px solid var(--glitch-magenta);
  padding: 28px;
  max-width: 400px;
  box-shadow: 4px 4px 0px var(--glitch-cyan);
  position: relative;
}

.glitch-text-wrapper {
  position: relative;
  display: inline-block;
  font-family: var(--glitch-font-mono);
  font-size: 28px;
  font-weight: 700;
  color: var(--glitch-green);
}

.glitch-data-pod:hover .glitch-text-wrapper::before,
.glitch-data-pod:hover .glitch-text-wrapper::after {
  content: attr(data-text);
  position: absolute;
  top: 0; left: 0;
  width: 100%;
}

.glitch-data-pod:hover .glitch-text-wrapper::before {
  color: var(--glitch-magenta);
  clip-path: inset(20% 0 30% 0);
  transform: translate(-3px, 1px);
}

.glitch-data-pod:hover .glitch-text-wrapper::after {
  color: var(--glitch-cyan);
  clip-path: inset(50% 0 10% 0);
  transform: translate(3px, -1px);
}

.glitch-log-note {
  font-size: 13px;
  line-height: 1.5;
  color: #CCCCCC;
  margin: 14px 0 20px 0;
}

.glitch-btn-trigger {
  background: transparent;
  color: var(--glitch-cyan);
  border: 1px solid var(--glitch-cyan);
  padding: 10px 18px;
  font-family: var(--glitch-font-mono);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.1s steps(2);
}

.glitch-btn-trigger:hover {
  background: var(--glitch-cyan);
  color: #000000;
  box-shadow: 0 0 14px var(--glitch-cyan);
}
```

---

## 040. PAPER CUT
**Subtítulo:** La Profundidad Táctil del Papel Recortado y la Superposición de Capas  
**Categoría:** Artesanal / Educación / Infantil / Editorial Indie  
**Productos habituales:** Cuentos Ilustrados, Campañas de Concientización Social, Portadas de Revistas Culturales  
**Combinaciones recomendadas:** Claymorphism, Playful Maximalism  
**Dificultad técnica:** Media | **Precio de referencia:** $1,000 – $2,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --paper-sky: #6C8EBF;
  --paper-leaf: #88B04B;
  --paper-sand: #D4C4AA;
  --paper-peach: #E8D4BE;
  --paper-cream: #F5E6D3;
  --paper-coral: #FF6B6B;
  --paper-text: #3D352E;

  /* Tipografía */
  --paper-font-soft: "Quicksand", "Baloo 2", sans-serif;
  --paper-radius: 16px;

  /* Sombras Multicapa estilo Papel Real */
  --paper-drop-layer-1: 0 4px 6px rgba(0, 0, 0, 0.06);
  --paper-drop-layer-2: 0 12px 24px rgba(61, 53, 46, 0.12);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.paper-cut-canvas {
  background: var(--paper-cream);
  color: var(--paper-text);
  font-family: var(--paper-font-soft);
  padding: 48px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="paper-layer-card">
  <div class="paper-cutout-notch"></div>
  <span class="paper-badge-tag">FAUNA SILVESTRE</span>
  <h3 class="paper-card-headline">El Refugio de la Colina</h3>
  <p class="paper-card-text">Cada capa de papel representa un estrato biológico, generando volumen artesanal puro.</p>
  <button class="paper-btn-fold" type="button">Abrir Pliego</button>
</div>
```

```css
.paper-layer-card {
  background: #FFFFFF;
  border-radius: var(--paper-radius);
  padding: 32px;
  max-width: 380px;
  box-shadow: var(--paper-drop-layer-1), var(--paper-drop-layer-2);
  border: 1px solid rgba(212, 196, 170, 0.4);
  position: relative;
  transition: transform 0.2s cubic-bezier(0.25, 1, 0.5, 1), box-shadow 0.2s ease;
}

.paper-layer-card:hover {
  transform: translateY(-4px) rotate(0.5deg);
  box-shadow: 0 18px 32px rgba(61, 53, 46, 0.18);
}

.paper-badge-tag {
  background: var(--paper-leaf);
  color: #FFFFFF;
  font-size: 11px;
  font-weight: 700;
  padding: 4px 12px;
  border-radius: 999px;
  display: inline-block;
  margin-bottom: 12px;
}

.paper-card-headline {
  font-size: 22px;
  font-weight: 700;
  margin: 0 0 10px 0;
  color: var(--paper-text);
}

.paper-card-text {
  font-size: 14px;
  line-height: 1.6;
  color: #6E6359;
  margin-bottom: 24px;
}

.paper-btn-fold {
  background: var(--paper-coral);
  color: #FFFFFF;
  border: none;
  border-radius: 12px;
  padding: 10px 20px;
  font-family: var(--paper-font-soft);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 0 4px 10px rgba(255, 107, 107, 0.35);
  transition: background 0.15s ease;
}

.paper-btn-fold:hover {
  background: #e85555;
}
```

---

## 041. WABI-SABI
**Subtítulo:** La Belleza de lo Imperfecto, lo Transitorio y lo Incompleto  
**Categoría:** Filosofía / Bienestar / Lujo Consciente / Salud Mental  
**Productos habituales:** Guías de Meditación, Catálogos de Cerámica Japonesa, Clínicas de Retiro Espiritual  
**Combinaciones recomendadas:** Japandi, Zen Koan  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,200 – $3,000  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --wabi-bg: #FAF8F5;
  --wabi-moss: #4A5D4A;
  --wabi-clay: #C4956A;
  --wabi-stone: #8B8B8B;
  --wabi-ink: #222222;

  /* Tipografía */
  --wabi-font-serif: "Crimson Text", "Garamond", "Noto Serif JP", serif;
  --wabi-font-sans: "Inter", sans-serif;
  --wabi-line-height: 1.85;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.wabi-sanctuary {
  background: var(--wabi-bg);
  color: var(--wabi-ink);
  font-family: var(--wabi-font-serif);
  padding: 80px 48px;
  max-width: 760px;
  margin: 0 auto;
  line-height: var(--wabi-line-height);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="wabi-reflection-capsule">
  <div class="wabi-asymmetric-stone"></div>
  <span class="wabi-kanji-sub">間 // MA: EL ESPACIO VACÍO</span>
  <h3 class="wabi-capsule-title">La grieta que deja entrar la luz</h3>
  <p class="wabi-capsule-text">La perfección es una construcción artificial; el valor reside en la erosión que el tiempo deposita sobre la arcilla.</p>
  <button class="wabi-btn-serene" type="button">Pausar lectura</button>
</div>
```

```css
.wabi-reflection-capsule {
  border-left: 2px solid var(--wabi-clay);
  padding: 24px 32px;
  margin: 40px 0;
  background: rgba(196, 149, 106, 0.04);
  transition: border-color 0.3s ease;
}

.wabi-reflection-capsule:hover {
  border-left-color: var(--wabi-moss);
}

.wabi-kanji-sub {
  font-family: var(--wabi-font-sans);
  font-size: 11px;
  letter-spacing: 0.15em;
  color: var(--wabi-stone);
  text-transform: uppercase;
}

.wabi-capsule-title {
  font-size: 24px;
  font-weight: 400;
  font-style: italic;
  margin: 8px 0 12px 0;
  color: var(--wabi-ink);
}

.wabi-capsule-text {
  font-size: 15px;
  color: #555555;
  margin-bottom: 20px;
}

.wabi-btn-serene {
  background: transparent;
  color: var(--wabi-moss);
  border: 1px solid var(--wabi-moss);
  padding: 8px 18px;
  font-family: var(--wabi-font-sans);
  font-size: 12px;
  cursor: pointer;
  transition: all 0.25s ease;
}

.wabi-btn-serene:hover {
  background: var(--wabi-moss);
  color: #FFFFFF;
}
```

---

## 042. BIOPHILIC LUXURY
**Subtítulo:** La Conexión con la Naturaleza como Símbolo de Estatus y Bienestar  
**Categoría:** Lujo / Hospitality / Spas Exclusivos / Bienes Raíces Premium  
**Productos habituales:** Catálogos de Villas Bioclimáticas, Resorts Selváticos, Spas Termales Privados  
**Combinaciones recomendadas:** New Eco, Japandi  
**Dificultad técnica:** Media | **Precio de referencia:** $1,500 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --bio-forest-deep: #2D5A27;
  --bio-earth-warm: #8B7355;
  --bio-sand-light: #D2B48C;
  --bio-gold-sheen: #B5A642;
  --bio-bronze: #B87333;
  --bio-stone-grey: #808080;
  --bio-bg: #F9F8F6;

  /* Tipografía */
  --bio-font-title: "IvyMode", "Playfair Display", serif;
  --bio-font-clean: "Inter", sans-serif;
  --bio-radius: 14px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.biophilic-estate {
  background: var(--bio-bg);
  color: #1F2421;
  font-family: var(--bio-font-clean);
  padding: 64px 48px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bio-villa-card">
  <span class="bio-tag-award">CONEXIÓN BIOCLIMÁTICA 100%</span>
  <h3 class="bio-villa-title">Villa Dosel de Bambú</h3>
  <p class="bio-villa-summary">Ventilación pasiva cruzada e integración con el ecosistema de selva húmeda tropical.</p>
  <div class="bio-card-meta">
    <span class="bio-temp">24.5°C Climatización Pasiva</span>
    <button class="bio-btn-reserve" type="button">Ver Plano Arquitectónico</button>
  </div>
</div>
```

```css
.bio-villa-card {
  background: #FFFFFF;
  border: 1px solid rgba(139, 115, 85, 0.2);
  border-radius: var(--bio-radius);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 0 8px 24px rgba(45, 90, 39, 0.05);
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}

.bio-villa-card:hover {
  transform: translateY(-4px);
  box-shadow: 0 16px 36px rgba(45, 90, 39, 0.1);
}

.bio-tag-award {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  color: var(--bio-gold-sheen);
  text-transform: uppercase;
}

.bio-villa-title {
  font-family: var(--bio-font-title);
  font-size: 26px;
  font-weight: 400;
  color: var(--bio-forest-deep);
  margin: 10px 0 12px 0;
}

.bio-villa-summary {
  font-size: 14px;
  line-height: 1.6;
  color: #555555;
  margin-bottom: 24px;
}

.bio-card-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-top: 1px solid #F0ECE4;
  padding-top: 18px;
}

.bio-temp {
  font-size: 12px;
  font-weight: 600;
  color: var(--bio-earth-warm);
}

.bio-btn-reserve {
  background: var(--bio-forest-deep);
  color: #FFFFFF;
  border: none;
  border-radius: 8px;
  padding: 10px 16px;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s ease;
}

.bio-btn-reserve:hover {
  background: #1e3d1a;
}
```

---

## 043. MINERAL & CRYSTALLINE
**Subtítulo:** La Geometría de la Tierra: Gemas, Cristales y Metales Preciosos  
**Categoría:** Joyería / Precisión / Alta Relojería / Cosmética de Gemas  
**Productos habituales:** Catálogos de Alta Joyería, Certificados Gemológicos GIA, Informes de Metales Preciosos  
**Combinaciones recomendadas:** Art Deco, Haute Watchmaking  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática Mineral */
  --cryst-bg: #0A0A0A;
  --cryst-sapphire: #0F52BA;
  --cryst-emerald: #50C878;
  --cryst-ruby: #9B111E;
  --cryst-amethyst: #9966CC;
  --cryst-slate: #2F4F4F;
  --cryst-silver: #C0C0C0;
  --cryst-gold: #D4AF37;

  /* Tipografía */
  --cryst-font-facets: "Optima", "Didot", serif;
  --cryst-font-data: "Inter", sans-serif;

  /* Resplandores */
  --cryst-facet-border: 1px solid rgba(255, 255, 255, 0.18);
  --cryst-glow-sapphire: 0 0 25px rgba(15, 82, 186, 0.35);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.mineral-vault {
  background: radial-gradient(circle at 50% 30%, #151D2A 0%, var(--cryst-bg) 100%);
  color: #FFFFFF;
  font-family: var(--cryst-font-facets);
  padding: 60px 40px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cryst-gem-facet-card">
  <div class="cryst-gem-header">
    <span class="cryst-carat-badge">4.82 QUILATES</span>
    <span class="cryst-cut-type">TALLA BRILLANTE</span>
  </div>
  <h3 class="cryst-stone-name">Zafiro Real de Ceilán</h3>
  <div class="cryst-purity-matrix">Pureza: IF // Origen: Sri Lanka Certificado</div>
  <button class="cryst-btn-inspect" type="button">INSPECCIONAR REFRACCIÓN</button>
</div>
```

```css
.cryst-gem-facet-card {
  background: rgba(20, 20, 25, 0.85);
  border: var(--cryst-facet-border);
  padding: 32px;
  max-width: 400px;
  backdrop-filter: blur(16px);
  position: relative;
  box-shadow: var(--cryst-glow-sapphire);
  transition: transform 0.3s ease, border-color 0.3s ease;
}

.cryst-gem-facet-card:hover {
  transform: translateY(-4px);
  border-color: var(--cryst-sapphire);
}

.cryst-gem-header {
  display: flex;
  justify-content: space-between;
  font-family: var(--cryst-font-data);
  font-size: 11px;
  letter-spacing: 0.12em;
  color: var(--cryst-silver);
  margin-bottom: 16px;
}

.cryst-carat-badge {
  color: var(--cryst-gold);
  font-weight: 700;
}

.cryst-stone-name {
  font-size: 26px;
  font-weight: 400;
  letter-spacing: 0.02em;
  margin: 0 0 12px 0;
  color: #FFFFFF;
}

.cryst-purity-matrix {
  font-family: var(--cryst-font-data);
  font-size: 12px;
  color: #A0AEC0;
  margin-bottom: 24px;
}

.cryst-btn-inspect {
  width: 100%;
  background: transparent;
  color: #FFFFFF;
  border: 1px solid var(--cryst-silver);
  padding: 12px;
  font-family: var(--cryst-font-data);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.cryst-btn-inspect:hover {
  background: var(--cryst-sapphire);
  border-color: var(--cryst-sapphire);
  box-shadow: 0 0 20px var(--cryst-sapphire);
}
```

---

## 044. DATA NOIR
**Subtítulo:** La Información como Thriller: Oscuridad, Precisión y un Acento de Peligro  
**Categoría:** Finanzas / Market Research / Ciberseguridad / Inteligencia Estratégica  
**Productos habituales:** Terminales Bloomberg-Grade, Reportes Forenses de Cripto, Paneles de Riesgo Geopolítico  
**Combinaciones recomendadas:** Tech-Noir, Swiss Style  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --datanoir-black: #000000;
  --datanoir-slate: #0D0D0D;
  --datanoir-panel: #141416;
  --datanoir-crimson: #8B0000;
  --datanoir-danger-red: #E32735;
  --datanoir-gold: #D4AF37;
  --datanoir-ash: #D8D0C0;
  --datanoir-white: #FFFFFF;

  /* Tipografía */
  --datanoir-font-mono: "JetBrains Mono", "SF Mono", monospace;
  --datanoir-font-sans: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.datanoir-briefing-room {
  background: var(--datanoir-black);
  color: var(--datanoir-ash);
  font-family: var(--datanoir-font-mono);
  padding: 48px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="datanoir-alert-card">
  <div class="datanoir-card-status">
    <span class="datanoir-pulse-red"></span>
    <span class="datanoir-level-text">AMENAZA CRÍTICA // NIVEL 5</span>
  </div>
  <h4 class="datanoir-title">Fuga de Liquidez Transfronteriza</h4>
  <div class="datanoir-metric-row">
    <div class="datanoir-metric-item">
      <div class="datanoir-metric-lbl">VOLUMEN DESVIADO</div>
      <div class="datanoir-metric-num">$842.6M</div>
    </div>
    <div class="datanoir-metric-item">
      <div class="datanoir-metric-lbl">CONFIANZA FORENSE</div>
      <div class="datanoir-metric-num">99.8%</div>
    </div>
  </div>
  <button class="datanoir-btn-lock" type="button">INTERCEPTAR CUENTAS</button>
</div>
```

```css
.datanoir-alert-card {
  background: var(--datanoir-panel);
  border: 1px solid #28282C;
  border-left: 4px solid var(--datanoir-danger-red);
  padding: 28px;
  max-width: 440px;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.9);
  transition: border-color 0.2s ease;
}

.datanoir-alert-card:hover {
  border-color: var(--datanoir-danger-red);
}

.datanoir-card-status {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 12px;
}

.datanoir-pulse-red {
  width: 8px;
  height: 8px;
  background: var(--datanoir-danger-red);
  border-radius: 50%;
  box-shadow: 0 0 10px var(--datanoir-danger-red);
}

.datanoir-level-text {
  font-size: 11px;
  font-weight: 700;
  color: var(--datanoir-danger-red);
  letter-spacing: 0.1em;
}

.datanoir-title {
  font-family: var(--datanoir-font-sans);
  font-size: 20px;
  font-weight: 700;
  color: var(--datanoir-white);
  margin: 0 0 20px 0;
}

.datanoir-metric-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 16px;
  margin-bottom: 24px;
  border-top: 1px solid #222226;
  padding-top: 16px;
}

.datanoir-metric-lbl {
  font-size: 10px;
  color: #7A7A80;
  letter-spacing: 0.05em;
}

.datanoir-metric-num {
  font-size: 24px;
  font-weight: 700;
  color: var(--datanoir-white);
  margin-top: 4px;
}

.datanoir-btn-lock {
  width: 100%;
  background: var(--datanoir-crimson);
  color: var(--datanoir-white);
  border: none;
  padding: 12px;
  font-family: var(--datanoir-font-mono);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: background 0.15s ease;
}

.datanoir-btn-lock:hover {
  background: var(--datanoir-danger-red);
}
```

---

## 045. CARTOGRAPHIC
**Subtítulo:** El Territorio como Lienzo: Precisión Geográfica y Romance de la Exploración  
**Categoría:** Viajes / Datos Geoespaciales / Expedición / Real Estate  
**Productos habituales:** Atlas de Expedición, Cartas Náuticas de Lujo, Portales de Concesiones Mineras  
**Combinaciones recomendadas:** Topographic, Architectural Blueprint  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática Cartográfica */
  --carto-parchment: #F5E6C8;
  --carto-sand: #E8D4A8;
  --carto-coast-blue: #B8D4E8;
  --carto-contour-copper: #CC8844;
  --carto-rust-meridian: #AA5544;
  --carto-gold: #D4AF37;
  --carto-ink: #2B2118;

  /* Tipografía */
  --carto-font-title: "Perpetua", "Garamond", "Baskerville", serif;
  --carto-font-coords: "Courier New", monospace;

  /* Retícula */
  --carto-border: 1.5px solid var(--carto-contour-copper);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.carto-map-board {
  background-color: var(--carto-parchment);
  color: var(--carto-ink);
  font-family: var(--carto-font-title);
  padding: 60px 48px;
  border: 4px solid var(--carto-ink);
  position: relative;
  background-image: 
    linear-gradient(rgba(170, 85, 68, 0.15) 1px, transparent 1px),
    linear-gradient(90deg, rgba(170, 85, 68, 0.15) 1px, transparent 1px);
  background-size: 40px 40px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="carto-nautical-card">
  <div class="carto-card-header">
    <span class="carto-rhumb-line">RUMBO: 248° SW</span>
    <span class="carto-depth-fathom">SONDA: 180 BRAZAS</span>
  </div>
  <h3 class="carto-anchorage-title">Estrecho de Magallanes // Paso Froward</h3>
  <p class="carto-coords">53° 53' 45'' S — 71° 18' 12'' W</p>
  <button class="carto-btn-compass" type="button">Fijar Derrota de Navegación</button>
</div>
```

```css
.carto-nautical-card {
  background: rgba(245, 230, 200, 0.95);
  border: 2px solid var(--carto-ink);
  padding: 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--carto-rust-meridian);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.carto-nautical-card:hover {
  transform: translate(-2px, -2px);
  box-shadow: 10px 10px 0px var(--carto-contour-copper);
}

.carto-card-header {
  display: flex;
  justify-content: space-between;
  font-family: var(--carto-font-coords);
  font-size: 11px;
  font-weight: 700;
  color: var(--carto-rust-meridian);
  border-bottom: 1px solid var(--carto-contour-copper);
  padding-bottom: 8px;
  margin-bottom: 14px;
}

.carto-anchorage-title {
  font-size: 22px;
  font-weight: 700;
  margin: 0 0 6px 0;
  color: var(--carto-ink);
}

.carto-coords {
  font-family: var(--carto-font-coords);
  font-size: 12px;
  color: #554433;
  margin: 0 0 20px 0;
}

.carto-btn-compass {
  background: var(--carto-ink);
  color: var(--carto-parchment);
  border: none;
  padding: 12px 20px;
  font-family: var(--carto-font-title);
  font-size: 14px;
  font-weight: 700;
  letter-spacing: 0.05em;
  cursor: pointer;
  transition: background 0.15s ease;
}

.carto-btn-compass:hover {
  background: var(--carto-rust-meridian);
}
```
