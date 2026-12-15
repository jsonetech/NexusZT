# DESIGN.md — BLOQUE 4: ESTILOS 046 A 060 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 046. SCIENTIFIC PRECISION
**Subtítulo:** La Claridad del Laboratorio: Exactitud, Objetividad y Rigor Experimental  
**Categoría:** Ciencia / Salud / Biotech / Publicaciones Académicas  
**Productos habituales:** Dosieres de Ensayos Clínicos, Fichas Farmacológicas, Protocolos de Sala Blanca, Informes de Laboratorio  
**Combinaciones recomendadas:** Bio-Digital, Data Noir  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,100 – $2,700  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --sci-bg: #FFFFFF;
  --sci-bg-subtle: #F6F8FA;
  --sci-clinical-blue: #0066CC;
  --sci-emerald-synth: #00A86B;
  --sci-dark: #0A192F;
  --sci-grid-line: #E1E4E8;
  --sci-danger-sample: #D73A49;
  --sci-text-muted: #586069;

  /* Tipografía */
  --sci-font-mono: "IBM Plex Mono", "SF Mono", monospace;
  --sci-font-sans: "Inter", -apple-system, sans-serif;
  --sci-font-math: "STIX Two Math", serif;

  /* Estructura & Elevación */
  --sci-border: 1px solid #D1D5DA;
  --sci-radius: 4px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.sci-laboratory-sheet {
  background: var(--sci-bg);
  color: var(--sci-dark);
  font-family: var(--sci-font-sans);
  padding: 48px;
  border-top: 4px solid var(--sci-clinical-blue);
  background-image: 
    linear-gradient(var(--sci-grid-line) 1px, transparent 1px),
    linear-gradient(90deg, var(--sci-grid-line) 1px, transparent 1px);
  background-size: 20px 20px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="sci-assay-card">
  <div class="sci-card-header">
    <span class="sci-code-batch">ENSAYO // REF-9942B</span>
    <span class="sci-status-verified">ESTABILIZADO</span>
  </div>
  <h4 class="sci-molecule-name">Polímero Peptídico Recombinante α-3</h4>
  <div class="sci-metrics-grid">
    <div class="sci-metric-cell">
      <span class="sci-metric-tag">PH ÓPTIMO</span>
      <span class="sci-metric-value">7.34 ± 0.02</span>
    </div>
    <div class="sci-metric-cell">
      <span class="sci-metric-tag">PUREZA HPLC</span>
      <span class="sci-metric-value">99.82%</span>
    </div>
  </div>
  <button class="sci-btn-audit" type="button">DESCARGAR AUDITORÍA ESPECTRAL</button>
</div>
```

```css
.sci-assay-card {
  background: #FFFFFF;
  border: var(--sci-border);
  border-radius: var(--sci-radius);
  padding: 24px;
  max-width: 440px;
  box-shadow: 0 2px 8px rgba(10, 25, 47, 0.06);
  position: relative;
  transition: border-color 0.2s ease, box-shadow 0.2s ease;
}

.sci-assay-card:hover {
  border-color: var(--sci-clinical-blue);
  box-shadow: 0 4px 16px rgba(0, 102, 204, 0.12);
}

.sci-card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px solid var(--sci-grid-line);
  padding-bottom: 10px;
  margin-bottom: 14px;
}

.sci-code-batch {
  font-family: var(--sci-font-mono);
  font-size: 11px;
  font-weight: 600;
  color: var(--sci-text-muted);
  letter-spacing: 0.05em;
}

.sci-status-verified {
  background: rgba(0, 168, 107, 0.1);
  color: var(--sci-emerald-synth);
  font-family: var(--sci-font-mono);
  font-size: 10px;
  font-weight: 700;
  padding: 2px 8px;
  border: 1px solid rgba(0, 168, 107, 0.3);
}

.sci-molecule-name {
  font-size: 18px;
  font-weight: 700;
  color: var(--sci-dark);
  margin: 0 0 16px 0;
  letter-spacing: -0.01em;
}

.sci-metrics-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 20px;
}

.sci-metric-cell {
  background: var(--sci-bg-subtle);
  border: 1px solid var(--sci-grid-line);
  padding: 10px 12px;
  border-radius: 2px;
}

.sci-metric-tag {
  display: block;
  font-family: var(--sci-font-mono);
  font-size: 9px;
  font-weight: 700;
  color: var(--sci-text-muted);
  margin-bottom: 4px;
}

.sci-metric-value {
  font-family: var(--sci-font-mono);
  font-size: 15px;
  font-weight: 700;
  color: var(--sci-clinical-blue);
}

.sci-btn-audit {
  width: 100%;
  background: var(--sci-dark);
  color: #FFFFFF;
  border: none;
  border-radius: 2px;
  padding: 11px;
  font-family: var(--sci-font-mono);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: background 0.15s ease;
}

.sci-btn-audit:hover {
  background: var(--sci-clinical-blue);
}
```

---

## 047. DE STIJL
**Subtítulo:** La Abstracción Geométrica Pura: Líneas Negras, Planos Asimétricos y Colores Primarios  
**Categoría:** Arte / Arquitectura Conceptual / Diseño Funcionalista  
**Productos habituales:** Catálogos de Galerías de Arte, Manifiestos de Diseño, Packaging de Vanguardia  
**Combinaciones recomendadas:** Bauhaus Modernism, Swiss Style  
**Dificultad técnica:** Baja | **Precio de referencia:** $900 – $2,300  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Tríada Primaria Neoplástica */
  --destijl-white: #FFFFFF;
  --destijl-black: #000000;
  --destijl-red: #E31C25;
  --destijl-blue: #0033B5;
  --destijl-yellow: #FDDD00;
  --destijl-gray: #EBEBEB;

  /* Tipografía */
  --destijl-font-sans: "Futura", "Helvetica Neue", sans-serif;
  --destijl-font-mono: "Courier New", monospace;

  /* Líneas Estructurales */
  --destijl-border-thick: 6px solid #000000;
  --destijl-border-thin: 3px solid #000000;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.destijl-matrix-board {
  background: var(--destijl-white);
  border: var(--destijl-border-thick);
  display: grid;
  grid-template-columns: 2fr 1fr 1.5fr;
  grid-template-rows: 180px 240px;
  gap: 0;
  max-width: 820px;
  margin: 0 auto;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="destijl-composition-block">
  <div class="destijl-cell-primary destijl-red-box">
    <span class="destijl-tag-plane">PLANO-01 // CARMÍN</span>
  </div>
  <div class="destijl-cell-content">
    <h3 class="destijl-title">Composición Modular No. IV</h3>
    <p class="destijl-text">Equilibrio estricto mediante la tensión matemática de áreas asimétricas.</p>
    <button class="destijl-btn-trigger" type="button">REORGANIZAR EJES</button>
  </div>
</div>
```

```css
.destijl-composition-block {
  border: var(--destijl-border-thick);
  background: var(--destijl-white);
  max-width: 480px;
  display: grid;
  grid-template-columns: 140px 1fr;
  box-shadow: 10px 10px 0px var(--destijl-black);
  transition: transform 0.15s ease, box-shadow 0.15s ease;
}

.destijl-composition-block:hover {
  transform: translate(-3px, -3px);
  box-shadow: 14px 14px 0px var(--destijl-blue);
}

.destijl-cell-primary {
  background: var(--destijl-red);
  border-right: var(--destijl-border-thick);
  padding: 16px;
  display: flex;
  align-items: flex-end;
}

.destijl-tag-plane {
  font-family: var(--destijl-font-sans);
  font-size: 10px;
  font-weight: 900;
  color: #FFFFFF;
  writing-mode: vertical-rl;
  text-orientation: mixed;
  letter-spacing: 0.15em;
}

.destijl-cell-content {
  padding: 24px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}

.destijl-title {
  font-family: var(--destijl-font-sans);
  font-size: 20px;
  font-weight: 900;
  text-transform: uppercase;
  margin: 0 0 10px 0;
  color: var(--destijl-black);
}

.destijl-text {
  font-size: 13px;
  line-height: 1.5;
  color: #333333;
  margin: 0 0 20px 0;
}

.destijl-btn-trigger {
  background: var(--destijl-yellow);
  color: var(--destijl-black);
  border: var(--destijl-border-thin);
  padding: 10px 16px;
  font-family: var(--destijl-font-sans);
  font-size: 12px;
  font-weight: 900;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.destijl-btn-trigger:hover {
  background: var(--destijl-blue);
  color: #FFFFFF;
}
```

---

## 048. ART DECO
**Subtítulo:** El Glamour Geométrico de los Años 20: Trazos Dorados, Simetría Monumental y Solidez Opulenta  
**Categoría:** Lujo / Joyería / Eventos de Gala / Arquitectura Histórica  
**Productos habituales:** Menús de Gala, Cartas de Alta Joyería, Sellos de Hotelería Legendaria, Programas de Ópera  
**Combinaciones recomendadas:** Barroco Digital, Grand Hotel  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --deco-black: #0A0A0A;
  --deco-obsidian: #141414;
  --deco-gold-pure: #D4AF37;
  --deco-gold-light: #F7E7B4;
  --deco-gold-deep: #AA7C11;
  --deco-cream: #FFFDD0;
  --deco-emerald: #046307;
  --deco-crimson: #4A0E0E;

  /* Gradientes Metálicos */
  --deco-gold-linear: linear-gradient(135deg, #F7E7B4 0%, #D4AF37 50%, #996515 100%);
  --deco-border-gold: 2px solid var(--deco-gold-pure);

  /* Tipografía */
  --deco-font-display: "Poiret One", "Marcellus", "Cinzel", serif;
  --deco-font-sans: "Inter", "Futura", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.deco-pavilion {
  background: radial-gradient(circle at center, #1E1A14 0%, var(--deco-black) 100%);
  color: var(--deco-cream);
  font-family: var(--deco-font-display);
  padding: 60px 40px;
  border: 4px solid var(--deco-gold-pure);
  outline: 2px solid var(--deco-gold-light);
  outline-offset: -12px;
  text-align: center;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="deco-tribute-card">
  <div class="deco-geometric-corner deco-tl">◆</div>
  <div class="deco-geometric-corner deco-tr">◆</div>
  <span class="deco-eyebrow">SOCIEDAD FILARMÓNICA • 1925</span>
  <h3 class="deco-heading">La Noche Imperial</h3>
  <div class="deco-chevron-divider">
    <span></span><span></span><span></span>
  </div>
  <p class="deco-synopsis">Recepción privada en el gran salón de mármol negro y latón envejecido.</p>
  <button class="deco-btn-invitation" type="button">RESERVAR PALCO VIP</button>
</div>
```

```css
.deco-tribute-card {
  background: var(--deco-obsidian);
  border: 1px solid var(--deco-gold-pure);
  padding: 40px 32px;
  max-width: 420px;
  position: relative;
  box-shadow: 0 16px 40px rgba(0, 0, 0, 0.8), inset 0 0 24px rgba(212, 175, 55, 0.08);
  transition: transform 0.25s ease, border-color 0.25s ease;
  text-align: center;
}

.deco-tribute-card:hover {
  transform: translateY(-4px);
  border-color: var(--deco-gold-light);
}

.deco-geometric-corner {
  position: absolute;
  color: var(--deco-gold-pure);
  font-size: 12px;
}
.deco-tl { top: 8px; left: 8px; }
.deco-tr { top: 8px; right: 8px; }

.deco-eyebrow {
  font-family: var(--deco-font-sans);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.25em;
  color: var(--deco-gold-pure);
  text-transform: uppercase;
}

.deco-heading {
  font-family: var(--deco-font-display);
  font-size: 30px;
  letter-spacing: 0.06em;
  background: var(--deco-gold-linear);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  margin: 12px 0 14px 0;
}

.deco-chevron-divider {
  display: flex;
  justify-content: center;
  gap: 8px;
  margin-bottom: 16px;
}

.deco-chevron-divider span {
  width: 14px;
  height: 2px;
  background: var(--deco-gold-pure);
  display: inline-block;
}

.deco-synopsis {
  font-size: 13px;
  line-height: 1.7;
  color: #B3A898;
  margin-bottom: 28px;
}

.deco-btn-invitation {
  background: transparent;
  color: var(--deco-gold-pure);
  border: 1px solid var(--deco-gold-pure);
  padding: 12px 28px;
  font-family: var(--deco-font-sans);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.2em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.25s ease;
}

.deco-btn-invitation:hover {
  background: var(--deco-gold-pure);
  color: var(--deco-black);
  box-shadow: 0 0 25px rgba(212, 175, 55, 0.4);
}
```

---

## 049. MID-CENTURY MODERN
**Subtítulo:** El Optimismo de la Posguerra: Siluetas Orgánicas, Tonalidades Mostaza/Teal y Funcionalismo Humanista  
**Categoría:** Retro / Interiorismo / Arquitectura Residencial / Lifestyle  
**Productos habituales:** Catálogos de Mobiliario Palm Springs, Menús de Diners Exclusivos, Revistas de Arquitectura Moderna  
**Combinaciones recomendadas:** Retro Music, Playful Maximalism  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,000 – $2,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --mcm-cream: #F5F0E1;
  --mcm-mustard: #E1AD01;
  --mcm-teal: #008080;
  --mcm-olive: #808000;
  --mcm-coral: #FF7F50;
  --mcm-charcoal: #2B2B2B;
  --mcm-walnut: #5D4037;

  /* Tipografía */
  --mcm-font-display: "Futura", "Josefin Sans", sans-serif;
  --mcm-font-serif: "DM Serif Display", serif;
  --mcm-font-body: "Inter", sans-serif;

  /* Geometría */
  --mcm-radius-curved: 24px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.mcm-bungalow-frame {
  background-color: var(--mcm-cream);
  color: var(--mcm-charcoal);
  font-family: var(--mcm-font-body);
  padding: 56px 40px;
  border-left: 12px solid var(--mcm-teal);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="mcm-furniture-card">
  <div class="mcm-kidney-badge">PALM SPRINGS // 1958</div>
  <h3 class="mcm-piece-title">Sillón Lounge Eames</h3>
  <p class="mcm-piece-desc">Laminado en nogal seleccionado con tapizado de cuero flexible en tono coñac natural.</p>
  <div class="mcm-footer-strip">
    <span class="mcm-edition-no">Tirada Limitada</span>
    <button class="mcm-btn-pill" type="button">Ver Especificación</button>
  </div>
</div>
```

```css
.mcm-furniture-card {
  background: #FFFFFF;
  border: 2px solid var(--mcm-charcoal);
  border-radius: var(--mcm-radius-curved);
  padding: 32px 28px;
  max-width: 400px;
  box-shadow: 6px 6px 0px var(--mcm-mustard);
  transition: transform 0.2s cubic-bezier(0.34, 1.56, 0.64, 1), box-shadow 0.2s ease;
}

.mcm-furniture-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--mcm-teal);
}

.mcm-kidney-badge {
  background: var(--mcm-coral);
  color: #FFFFFF;
  font-family: var(--mcm-font-display);
  font-size: 11px;
  font-weight: 700;
  padding: 5px 14px;
  border-radius: 999px;
  display: inline-block;
  margin-bottom: 14px;
  letter-spacing: 0.08em;
}

.mcm-piece-title {
  font-family: var(--mcm-font-serif);
  font-size: 26px;
  color: var(--mcm-charcoal);
  margin: 0 0 10px 0;
}

.mcm-piece-desc {
  font-size: 14px;
  line-height: 1.6;
  color: #555555;
  margin-bottom: 24px;
}

.mcm-footer-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-top: 2px dashed #E0D8C3;
  padding-top: 18px;
}

.mcm-edition-no {
  font-family: var(--mcm-font-display);
  font-size: 12px;
  font-weight: 700;
  color: var(--mcm-teal);
}

.mcm-btn-pill {
  background: var(--mcm-teal);
  color: #FFFFFF;
  border: none;
  border-radius: 999px;
  padding: 10px 20px;
  font-family: var(--mcm-font-display);
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
  transition: background 0.15s ease;
}

.mcm-btn-pill:hover {
  background: var(--mcm-mustard);
  color: var(--mcm-charcoal);
}
```

---

## 050. GRAND HOTEL
**Subtítulo:** La Inmortal Elegancia de la Belle Époque: Terciopelo, Latón y Tipografía de Conserjería  
**Categoría:** Hospitalidad de Ultra-Lujo / Gastronomía con Estrella / Palacios Históricos  
**Productos habituales:** Cartas de Vinos de Colección, Guías de Mayordomía, Directorios de Suites Presidenciales  
**Combinaciones recomendadas:** Art Deco, Heritage Serif  
**Dificultad técnica:** Media | **Precio de referencia:** $1,600 – $3,900  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --hotel-ivory: #FAF7F0;
  --hotel-cream: #F2ECE1;
  --hotel-burgundy: #4A121A;
  --hotel-gold: #C5A059;
  --hotel-bronze: #8C6D3B;
  --hotel-ink: #1B1815;

  /* Tipografía */
  --hotel-font-serif: "Cormorant Garamond", "Cinzel", serif;
  --hotel-font-script: "Pinyon Script", cursive;
  --hotel-font-sans: "Montserrat", "Inter", sans-serif;

  /* Molduras & Filetes */
  --hotel-border-frame: 1px solid var(--hotel-gold);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.hotel-concierge-board {
  background: var(--hotel-ivory);
  color: var(--hotel-ink);
  font-family: var(--hotel-font-serif);
  padding: 72px 56px;
  max-width: 860px;
  margin: 0 auto;
  border: 8px solid var(--hotel-burgundy);
  position: relative;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="hotel-suite-tile">
  <div class="hotel-key-number">SUITE NO. 402</div>
  <h3 class="hotel-suite-name">Appartement des Ambassadeurs</h3>
  <p class="hotel-suite-features">Vistas panorámicas a los jardines privados, chimenea de mármol de Carrara y servicio de mayordomo las 24 horas.</p>
  <div class="hotel-action-row">
    <span class="hotel-rate">1,850€ / Noche</span>
    <button class="hotel-btn-gold" type="button">Solicitar Disponibilidad</button>
  </div>
</div>
```

```css
.hotel-suite-tile {
  background: #FFFFFF;
  border: 1px solid var(--hotel-gold);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 0 10px 30px rgba(74, 18, 26, 0.05);
  position: relative;
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}

.hotel-suite-tile:hover {
  transform: translateY(-3px);
  box-shadow: 0 18px 40px rgba(74, 18, 26, 0.1);
}

.hotel-key-number {
  font-family: var(--hotel-font-sans);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.2em;
  color: var(--hotel-gold);
  text-transform: uppercase;
  margin-bottom: 12px;
}

.hotel-suite-name {
  font-family: var(--hotel-font-serif);
  font-size: 26px;
  font-weight: 500;
  color: var(--hotel-burgundy);
  margin: 0 0 14px 0;
  letter-spacing: 0.02em;
}

.hotel-suite-features {
  font-family: var(--hotel-font-sans);
  font-size: 13px;
  line-height: 1.7;
  color: #635C54;
  margin-bottom: 24px;
}

.hotel-action-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-top: 1px solid #ECE4D5;
  padding-top: 18px;
}

.hotel-rate {
  font-family: var(--hotel-font-serif);
  font-size: 17px;
  font-weight: 600;
  color: var(--hotel-ink);
}

.hotel-btn-gold {
  background: var(--hotel-burgundy);
  color: var(--hotel-ivory);
  border: 1px solid var(--hotel-gold);
  padding: 10px 20px;
  font-family: var(--hotel-font-sans);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.hotel-btn-gold:hover {
  background: var(--hotel-gold);
  color: var(--hotel-burgundy);
}
```

---

## 051. CYBERPUNK
**Subtítulo:** Alta Tecnología y Baja Calidad de Vida: Neón Cegador, Cables Expuestos y Nihilismo Urbano  
**Categoría:** Sci-Fi / Gaming / Cripto / Underground  
**Productos habituales:** Lanzamientos de Videojuegos AAA, Plataformas Cripto Rebeldes, Portadas de Synthwave  
**Combinaciones recomendadas:** Cyber Neon, Glitch Aesthetic, Terminal/Glitch  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,500 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --cyber-black: #05050A;
  --cyber-yellow: #FCEE0A;
  --cyber-cyan: #00F0FF;
  --cyber-magenta: #FF003C;
  --cyber-purple: #711C91;
  --cyber-grid: rgba(0, 240, 255, 0.15);

  /* Tipografía */
  --cyber-font-title: "Orbitron", "Blender Pro", sans-serif;
  --cyber-font-mono: "Share Tech Mono", monospace;

  /* Resplandores y Cortes */
  --cyber-clip-corner: polygon(0 0, calc(100% - 16px) 0, 100% 16px, 100% 100%, 16px 100%, 0 calc(100% - 16px));
}
```

### 2. Estructura y Reglas de Maquetación
```css
.cyber-sector-frame {
  background: var(--cyber-black);
  color: var(--cyber-cyan);
  font-family: var(--cyber-font-mono);
  padding: 48px;
  border: 2px solid var(--cyber-yellow);
  background-image: 
    radial-gradient(circle at 10% 20%, rgba(255, 0, 60, 0.2) 0%, transparent 40%),
    linear-gradient(var(--cyber-grid) 1px, transparent 1px),
    linear-gradient(90deg, var(--cyber-grid) 1px, transparent 1px);
  background-size: 100% 100%, 30px 30px, 30px 30px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cyber-ware-card">
  <div class="cyber-card-meta">
    <span class="cyber-id-stamp">CYBERWARE // MIL-SPEC</span>
    <span class="cyber-tier-tag">TIER 05</span>
  </div>
  <h3 class="cyber-implant-name">KERENZIKOV DERMIS BOOST</h3>
  <div class="cyber-stats-row">
    <div class="cyber-stat"><span>LATENCIA:</span> <strong>0.04ms</strong></div>
    <div class="cyber-stat"><span>SOBRECALENTAMIENTO:</span> <strong>MODERADO</strong></div>
  </div>
  <button class="cyber-btn-inject" type="button">INSTALAR INTERFAZ NEURAL</button>
</div>
```

```css
.cyber-ware-card {
  background: rgba(10, 10, 18, 0.95);
  border: 1px solid var(--cyber-cyan);
  clip-path: var(--cyber-clip-corner);
  padding: 28px;
  max-width: 400px;
  box-shadow: 0 0 20px rgba(0, 240, 255, 0.2), inset 0 0 15px rgba(255, 0, 60, 0.1);
  position: relative;
  transition: all 0.2s ease;
}

.cyber-ware-card:hover {
  border-color: var(--cyber-yellow);
  box-shadow: 0 0 30px rgba(252, 238, 10, 0.4);
  transform: translateY(-2px);
}

.cyber-card-meta {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed var(--cyber-cyan);
  padding-bottom: 8px;
  margin-bottom: 14px;
}

.cyber-id-stamp {
  font-size: 11px;
  color: var(--cyber-yellow);
  letter-spacing: 0.1em;
}

.cyber-tier-tag {
  background: var(--cyber-magenta);
  color: #FFFFFF;
  font-size: 10px;
  font-weight: 700;
  padding: 2px 6px;
}

.cyber-implant-name {
  font-family: var(--cyber-font-title);
  font-size: 20px;
  font-weight: 900;
  color: #FFFFFF;
  letter-spacing: 0.05em;
  margin: 0 0 16px 0;
}

.cyber-stats-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 12px;
  color: #A0A5B5;
  margin-bottom: 22px;
}

.cyber-stats-row strong {
  color: var(--cyber-cyan);
}

.cyber-btn-inject {
  width: 100%;
  background: var(--cyber-yellow);
  color: #000000;
  border: none;
  clip-path: polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 10px 100%, 0 calc(100% - 10px));
  padding: 12px;
  font-family: var(--cyber-font-title);
  font-size: 12px;
  font-weight: 900;
  letter-spacing: 0.12em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.cyber-btn-inject:hover {
  background: var(--cyber-magenta);
  color: #FFFFFF;
  box-shadow: 0 0 15px var(--cyber-magenta);
}
```

---

## 052. MONASTIC SCRIPTORIUM
**Subtítulo:** El Silencio del Pergamino Iluminado: Caligrafía Monacal, Lacre Rojo y Oro Bruñido  
**Categoría:** Cultura / Sacro / Ediciones Facsímiles de Colección / Destilados Históricos  
**Productos habituales:** Cartas de Vinos de Abadía, Certificados de Autenticidad Notarial, Libros de Liturgia  
**Combinaciones recomendadas:** Heritage Serif, Literary Classic  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --monast-vellum: #F7F1E5;
  --monast-parchment: #EDE1D1;
  --monast-lampblack: #1E1A17;
  --monast-cinabrio: #962D2D;
  --monast-gold-leaf: #C89D3C;
  --monast-lapis: #1A365D;

  /* Tipografía */
  --monast-font-title: "Uncial Antiqua", "MedievalSharp", "Cinzel Decorative", serif;
  --monast-font-script: "IM Fell English", "Garamond", serif;
  --monast-line-height: 1.8;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.monast-scriptorium-folio {
  background-color: var(--monast-vellum);
  color: var(--monast-lampblack);
  font-family: var(--monast-font-script);
  padding: 72px 56px;
  max-width: 800px;
  margin: 0 auto;
  border: 2px solid var(--monast-gold-leaf);
  box-shadow: 0 12px 36px rgba(30, 26, 23, 0.1);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="monast-manuscript-node">
  <div class="monast-dropcap">A</div>
  <div class="monast-node-body">
    <span class="monast-incipit">INCIPIT LIBER PRIMUS</span>
    <h4 class="monast-node-heading">De la Conservación de los Tratados</h4>
    <p class="monast-node-text">En el reposo de las celdas se transcribe la sabiduría antigua sobre pliegos de vitela vegetal humedecida con miel.</p>
    <button class="monast-btn-seal" type="button">Colocar Sello de Cera</button>
  </div>
</div>
```

```css
.monast-manuscript-node {
  background: var(--monast-parchment);
  border-left: 4px solid var(--monast-cinabrio);
  padding: 28px;
  max-width: 480px;
  display: flex;
  gap: 20px;
  box-shadow: 0 4px 14px rgba(30, 26, 23, 0.06);
  position: relative;
}

.monast-dropcap {
  font-family: var(--monast-font-title);
  font-size: 54px;
  line-height: 0.9;
  color: var(--monast-cinabrio);
  text-shadow: 2px 2px 0px var(--monast-gold-leaf);
  flex-shrink: 0;
}

.monast-incipit {
  font-size: 10px;
  letter-spacing: 0.2em;
  color: var(--monast-gold-leaf);
  font-weight: 700;
  text-transform: uppercase;
}

.monast-node-heading {
  font-family: var(--monast-font-title);
  font-size: 19px;
  color: var(--monast-lampblack);
  margin: 6px 0 10px 0;
}

.monast-node-text {
  font-size: 14px;
  line-height: 1.6;
  color: #4A443E;
  margin-bottom: 20px;
}

.monast-btn-seal {
  background: var(--monast-cinabrio);
  color: var(--monast-vellum);
  border: 1px solid var(--monast-gold-leaf);
  padding: 9px 18px;
  font-family: var(--monast-font-script);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 3px 3px 0px rgba(0, 0, 0, 0.2);
  transition: all 0.2s ease;
}

.monast-btn-seal:hover {
  background: #7a2222;
  box-shadow: 4px 4px 0px var(--monast-gold-leaf);
}
```

---

## 053. SOLARPUNK
**Subtítulo:** El Futuro Solar y Ecosistémico: Vidrio, Paneles Traslúcidos, Vegetación Integrada y Humanismo Tecnológico  
**Categoría:** Sostenibilidad / Urbanismo Verde / Tecnología Solar / Climatetech  
**Productos habituales:** Informes de Transición Energética, Comunidades Ecosostenibles, Decks de Hidrógeno Verde  
**Combinaciones recomendadas:** Cleantech, Biophilic Luxury, New Eco  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --solar-sky: #E8F5E9;
  --solar-gold: #FFB300;
  --solar-amber: #FF8F00;
  --solar-leaf: #2E7D32;
  --solar-teal: #00897B;
  --solar-cream: #FFFDE7;
  --solar-dark: #1B381E;

  /* Tipografía */
  --solar-font-clean: "Plus Jakarta Sans", "DM Sans", sans-serif;
  --solar-font-title: "Epilogue", sans-serif;
  --solar-radius: 18px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.solar-canopy-board {
  background: linear-gradient(135deg, var(--solar-cream) 0%, var(--solar-sky) 100%);
  color: var(--solar-dark);
  font-family: var(--solar-font-clean);
  padding: 60px 48px;
  border-radius: var(--solar-radius);
  border: 2px solid rgba(46, 125, 50, 0.2);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="solar-microgrid-card">
  <div class="solar-card-header">
    <span class="solar-sun-badge">CÉLULA FOTOVOLTAICA // BIÓTICA</span>
    <span class="solar-kwh-tag">3.4 MWh</span>
  </div>
  <h3 class="solar-grid-title">Pérgola Comunitaria Los Álamos</h3>
  <p class="solar-grid-copy">Generación descentralizada con captura de microalgas fijadoras de nitrógeno en cubierta translúcida.</p>
  <button class="solar-btn-balance" type="button">VER BALANCE DE RED</button>
</div>
```

```css
.solar-microgrid-card {
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid rgba(46, 125, 50, 0.25);
  border-radius: var(--solar-radius);
  padding: 32px 26px;
  max-width: 420px;
  box-shadow: 0 8px 24px rgba(46, 125, 50, 0.08);
  position: relative;
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}

.solar-microgrid-card:hover {
  transform: translateY(-4px);
  box-shadow: 0 16px 36px rgba(255, 179, 0, 0.2);
}

.solar-card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 14px;
}

.solar-sun-badge {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  color: var(--solar-leaf);
  text-transform: uppercase;
}

.solar-kwh-tag {
  background: var(--solar-gold);
  color: var(--solar-dark);
  font-size: 12px;
  font-weight: 800;
  padding: 3px 10px;
  border-radius: 999px;
}

.solar-grid-title {
  font-family: var(--solar-font-title);
  font-size: 22px;
  font-weight: 800;
  color: var(--solar-dark);
  margin: 0 0 10px 0;
}

.solar-grid-copy {
  font-size: 14px;
  line-height: 1.6;
  color: #4A634E;
  margin-bottom: 24px;
}

.solar-btn-balance {
  width: 100%;
  background: var(--solar-leaf);
  color: #FFFFFF;
  border: none;
  border-radius: 12px;
  padding: 12px;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: background 0.2s ease;
}

.solar-btn-balance:hover {
  background: var(--solar-teal);
}
```

---

## 054. QUANTUM INTERFACE
**Subtítulo:** Superposición, Entrelazamiento y Coherencia Cuántica en Visualizaciones Computacionales  
**Categoría:** Deep Tech / Cómputo Cuántico / Criptografía Post-Cuántica  
**Productos habituales:** Consolas de Qubits, Decks de Inversión en Hardware Cuántico, Paneles de Telemetría Criogénica  
**Combinaciones recomendadas:** Digital Mesh, Holographic, Tech-Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --quantum-void: #030014;
  --quantum-indigo: #0F0C31;
  --quantum-qubit-cyan: #00F0FF;
  --quantum-entangle-magenta: #D946EF;
  --quantum-subzero-ice: #E0E7FF;

  /* Tipografía */
  --quantum-font-display: "Space Grotesk", "Inter", sans-serif;
  --quantum-font-math: "JetBrains Mono", monospace;

  /* Resplandor */
  --quantum-blur-glow: 0 0 25px rgba(217, 70, 239, 0.35);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.quantum-dilution-chamber {
  background: radial-gradient(circle at center, #130B3A 0%, var(--quantum-void) 100%);
  color: var(--quantum-subzero-ice);
  font-family: var(--quantum-font-math);
  padding: 64px 48px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="quantum-qubit-register">
  <div class="quantum-phase-header">
    <span class="quantum-reg-id">REGISTRO Q-128 // 15 mK</span>
    <span class="quantum-coherence-pill">FIDELIDAD 99.94%</span>
  </div>
  <h4 class="quantum-state-formula">|Ψ⟩ = α|0⟩ + β|1⟩</h4>
  <p class="quantum-decoherence-note">Tiempo de coherencia T2 extendido mediante cavidad superconductora de niobio.</p>
  <button class="quantum-btn-gate" type="button">APLICAR PUERTA HADAMARD</button>
</div>
```

```css
.quantum-qubit-register {
  background: rgba(15, 12, 49, 0.85);
  border: 1px solid rgba(0, 240, 255, 0.3);
  border-radius: 16px;
  padding: 30px;
  max-width: 420px;
  box-shadow: var(--quantum-blur-glow);
  backdrop-filter: blur(20px);
  position: relative;
  transition: border-color 0.25s ease, box-shadow 0.25s ease;
}

.quantum-qubit-register:hover {
  border-color: var(--quantum-entangle-magenta);
  box-shadow: 0 0 35px rgba(0, 240, 255, 0.5);
}

.quantum-phase-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 11px;
  margin-bottom: 14px;
}

.quantum-reg-id {
  color: var(--quantum-qubit-cyan);
  letter-spacing: 0.1em;
}

.quantum-coherence-pill {
  background: rgba(0, 240, 255, 0.1);
  color: var(--quantum-qubit-cyan);
  font-size: 10px;
  font-weight: 700;
  padding: 2px 8px;
  border-radius: 4px;
}

.quantum-state-formula {
  font-family: var(--quantum-font-display);
  font-size: 26px;
  font-weight: 700;
  color: #FFFFFF;
  margin: 0 0 10px 0;
  letter-spacing: 0.04em;
}

.quantum-decoherence-note {
  font-size: 12px;
  line-height: 1.6;
  color: #9DA3BF;
  margin-bottom: 22px;
}

.quantum-btn-gate {
  width: 100%;
  background: linear-gradient(90deg, var(--quantum-qubit-cyan), var(--quantum-entangle-magenta));
  color: #030014;
  border: none;
  border-radius: 8px;
  padding: 12px;
  font-family: var(--quantum-font-math);
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
  transition: opacity 0.2s ease;
}

.quantum-btn-gate:hover {
  opacity: 0.9;
}
```

---

## 055. KINTSUGI
**Subtítulo:** Las Heridas Resueltas en Oro: Celebrar la Reparación, la Resiliencia y la Historia Vivida  
**Categoría:** Bienestar / Filosofía / Lujo Humano / Coaching de Élite  
**Productos habituales:** Manifiestos de Transformación Personal, Catálogos de Cerámica Japonesa, Clínicas de Recuperación  
**Combinaciones recomendadas:** Wabi-Sabi, Japandi  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --kint-bg: #FAF6F0;
  --kint-ceramic: #EFE9E0;
  --kint-gold: #D4AF37;
  --kint-gold-bright: #F5D77F;
  --kint-urushi: #6B2D2D;
  --kint-ink: #2A2624;

  /* Tipografía */
  --kint-font-title: "Cinzel", "Noto Serif JP", serif;
  --kint-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.kint-vessel-board {
  background: var(--kint-bg);
  color: var(--kint-ink);
  font-family: var(--kint-font-body);
  padding: 72px 48px;
  max-width: 780px;
  margin: 0 auto;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="kint-scar-capsule">
  <div class="kint-gold-vein"></div>
  <span class="kint-philosophy-tag">FILOSOFÍA KINTSUKUROI</span>
  <h3 class="kint-repair-heading">La Vasija Reconstruida</h3>
  <p class="kint-repair-text">La fractura no es el fin del objeto, sino el instante exacto en que comienza su verdadera nobleza.</p>
  <button class="kint-btn-trace" type="button">Trazar Costura de Oro</button>
</div>
```

```css
.kint-scar-capsule {
  background: var(--kint-ceramic);
  border: 1px solid rgba(212, 175, 55, 0.4);
  padding: 36px 30px;
  position: relative;
  overflow: hidden;
  box-shadow: 0 8px 24px rgba(42, 38, 36, 0.05);
}

.kint-gold-vein {
  position: absolute;
  top: 0; right: 40px;
  width: 2px;
  height: 100%;
  background: linear-gradient(180deg, var(--kint-gold-bright) 0%, var(--kint-gold) 50%, transparent 100%);
  box-shadow: 0 0 10px var(--kint-gold);
}

.kint-philosophy-tag {
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--kint-urushi);
  font-weight: 700;
  text-transform: uppercase;
}

.kint-repair-heading {
  font-family: var(--kint-font-title);
  font-size: 26px;
  font-weight: 500;
  color: var(--kint-ink);
  margin: 10px 0 14px 0;
}

.kint-repair-text {
  font-size: 14px;
  line-height: 1.7;
  color: #5C5550;
  margin-bottom: 24px;
}

.kint-btn-trace {
  background: transparent;
  color: var(--kint-ink);
  border: 1px solid var(--kint-gold);
  padding: 10px 22px;
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
  letter-spacing: 0.05em;
  transition: all 0.25s ease;
}

.kint-btn-trace:hover {
  background: var(--kint-gold);
  color: #FFFFFF;
}
```

---

## 056. NEO-MEMPHIS
**Subtítulo:** La Reinvención Postmoderna de los 80: Patrones Geométricos, Micro-Puntos y Vitalidad Lúdica  
**Categoría:** Moda / Eventos Culturales / Creatividad / Pop  
**Productos habituales:** Lanzamientos de Festivales, Campañas de Verano, Packaging de Bebidas Efervescentes  
**Combinaciones recomendadas:** Corporate Memphis, Playful Maximalism  
**Dificultad técnica:** Media | **Precio de referencia:** $900 – $2,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --neomem-bg: #FFFFFF;
  --neomem-yellow: #FFE600;
  --neomem-pink: #FF3399;
  --neomem-cyan: #00E5FF;
  --neomem-purple: #7000FF;
  --neomem-black: #000000;

  /* Tipografía */
  --neomem-font-bold: "Poppins", "Montserrat", sans-serif;
  --neomem-border: 3px solid #000000;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.neomem-playground {
  background-color: var(--neomem-bg);
  color: var(--neomem-black);
  font-family: var(--neomem-font-bold);
  padding: 56px 40px;
  background-image: radial-gradient(var(--neomem-black) 1.5px, transparent 0);
  background-size: 18px 18px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="neomem-squircle-pod">
  <div class="neomem-badge-zigzag">POP DROP // NO. 03</div>
  <h3 class="neomem-card-title">Sinfonía Cromática</h3>
  <p class="neomem-card-desc">Patrones asimétricos y zigzags geométricos inspirados en el grupo Ettore Sottsass de Milán.</p>
  <button class="neomem-btn-bounce" type="button">¡VIBRAR AHORA!</button>
</div>
```

```css
.neomem-squircle-pod {
  background: var(--neomem-yellow);
  border: var(--neomem-border);
  border-radius: 20px;
  padding: 32px 28px;
  max-width: 380px;
  box-shadow: 8px 8px 0px var(--neomem-pink);
  transition: transform 0.15s ease, box-shadow 0.15s ease;
}

.neomem-squircle-pod:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--neomem-purple);
}

.neomem-badge-zigzag {
  background: var(--neomem-cyan);
  color: var(--neomem-black);
  font-size: 11px;
  font-weight: 900;
  padding: 4px 12px;
  border: 2px solid #000000;
  display: inline-block;
  transform: rotate(-2deg);
  margin-bottom: 14px;
}

.neomem-card-title {
  font-size: 26px;
  font-weight: 900;
  margin: 0 0 10px 0;
  color: var(--neomem-black);
}

.neomem-card-desc {
  font-size: 14px;
  line-height: 1.5;
  color: #111111;
  margin-bottom: 22px;
}

.neomem-btn-bounce {
  background: var(--neomem-black);
  color: #FFFFFF;
  border: none;
  padding: 12px 24px;
  font-family: var(--neomem-font-bold);
  font-size: 13px;
  font-weight: 900;
  cursor: pointer;
  box-shadow: 4px 4px 0px var(--neomem-cyan);
  transition: all 0.15s ease;
}

.neomem-btn-bounce:hover {
  background: var(--neomem-pink);
  box-shadow: 6px 6px 0px var(--neomem-black);
}
```

---

## 057. NORDIC NOIR
**Subtítulo:** El Frío Glacial Escandinavo: Sombras Profundas, Minimalismo Silencioso y Tensión Dramática  
**Categoría:** Series / Ficción / Podcasts de Investigación / Moda Invernal  
**Productos habituales:** Dosieres de Producción Audiovisual, Portadas de Novela Negra, Campañas de Moda Nórdica  
**Combinaciones recomendadas:** Data Noir, Apple Minimal  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,100 – $2,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --nordic-fjord: #0B0E14;
  --nordic-slate: #1A1F2C;
  --nordic-frost: #E2E8F0;
  --nordic-ice-blue: #94A3B8;
  --nordic-blood: #881337;

  /* Tipografía */
  --nordic-font-sans: "Inter", "Geist", sans-serif;
  --nordic-font-display: "Cinzel", "Didot", serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.nordic-chamber {
  background-color: var(--nordic-fjord);
  color: var(--nordic-frost);
  font-family: var(--nordic-font-sans);
  padding: 64px 48px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="nordic-dossier-card">
  <div class="nordic-card-header">
    <span class="nordic-case-num">EXPEDIENTE // TROMSØ-94</span>
    <span class="nordic-frost-dot"></span>
  </div>
  <h4 class="nordic-case-title">El Silencio del Glaciar</h4>
  <p class="nordic-case-summary">Hallazgo forense bajo tres metros de hielo fósil en la península de Svalbard.</p>
  <button class="nordic-btn-open" type="button">DESCLASIFICAR INFORME</button>
</div>
```

```css
.nordic-dossier-card {
  background: var(--nordic-slate);
  border: 1px solid rgba(148, 163, 184, 0.2);
  border-left: 3px solid var(--nordic-blood);
  padding: 28px;
  max-width: 420px;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.7);
  transition: border-color 0.2s ease;
}

.nordic-dossier-card:hover {
  border-color: var(--nordic-frost);
}

.nordic-card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.nordic-case-num {
  font-size: 11px;
  letter-spacing: 0.15em;
  color: var(--nordic-ice-blue);
  font-weight: 600;
}

.nordic-frost-dot {
  width: 6px;
  height: 6px;
  background: var(--nordic-ice-blue);
  border-radius: 50%;
}

.nordic-case-title {
  font-family: var(--nordic-font-display);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 10px 0;
  letter-spacing: 0.02em;
}

.nordic-case-summary {
  font-size: 13px;
  line-height: 1.6;
  color: #94A3B8;
  margin-bottom: 22px;
}

.nordic-btn-open {
  background: transparent;
  color: var(--nordic-frost);
  border: 1px solid var(--nordic-ice-blue);
  padding: 10px 18px;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.nordic-btn-open:hover {
  background: var(--nordic-blood);
  border-color: var(--nordic-blood);
  color: #FFFFFF;
}
```

---

## 058. BOTANICAL
**Subtítulo:** La Ilustración de Historia Natural: Herbarios Clásicos, Taxonomía y Delicadeza Floral  
**Categoría:** Cosmética / Bienestar / Té & Infusiones / Perfumería  
**Productos habituales:** Catálogos de Boticario, Etiquetas de Perfumes de Nicho, Herbarios Ilustrados  
**Combinaciones recomendadas:** New Eco, Grainy Organic  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,100 – $2,700  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --bota-parchment: #F9F6F0;
  --bota-forest: #204028;
  --bota-sage: #7C9885;
  --bota-petal-rose: #C27D7D;
  --bota-earth: #6E5D4F;

  /* Tipografía */
  --bota-font-serif: "Cormorant Garamond", "Garamond", serif;
  --bota-font-sans: "Inter", sans-serif;
  --bota-radius: 8px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.bota-herbarium-sheet {
  background-color: var(--bota-parchment);
  color: var(--bota-forest);
  font-family: var(--bota-font-serif);
  padding: 60px 48px;
  border: 1px solid #E2D9CC;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bota-specimen-tile">
  <span class="bota-family-tag">FAMILIA: ROSACEAE // FLORA IBÉRICA</span>
  <h3 class="bota-specimen-name">Rosa Canina L.</h3>
  <p class="bota-specimen-notes">Recolectada al amanecer en el valle de Ordesa. Secado natural en prensa de abedul durante 28 días.</p>
  <button class="bota-btn-sheet" type="button">Examinar Ficha Taxonómica</button>
</div>
```

```css
.bota-specimen-tile {
  background: #FFFFFF;
  border: 1px solid #E5DDCF;
  border-radius: var(--bota-radius);
  padding: 32px 28px;
  max-width: 400px;
  box-shadow: 0 4px 16px rgba(32, 64, 40, 0.04);
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.bota-specimen-tile:hover {
  transform: translateY(-3px);
  box-shadow: 0 10px 24px rgba(32, 64, 40, 0.08);
}

.bota-family-tag {
  font-family: var(--bota-font-sans);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.15em;
  color: var(--bota-sage);
  text-transform: uppercase;
}

.bota-specimen-name {
  font-family: var(--bota-font-serif);
  font-size: 26px;
  font-style: italic;
  color: var(--bota-forest);
  margin: 8px 0 12px 0;
}

.bota-specimen-notes {
  font-family: var(--bota-font-sans);
  font-size: 13px;
  line-height: 1.6;
  color: #555555;
  margin-bottom: 22px;
}

.bota-btn-sheet {
  background: var(--bota-forest);
  color: #FFFFFF;
  border: none;
  border-radius: 999px;
  padding: 9px 20px;
  font-family: var(--bota-font-sans);
  font-size: 11px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease;
}

.bota-btn-sheet:hover {
  background: var(--bota-sage);
}
```

---

## 059. STEAMPUNK
**Subtítulo:** La Época Victoriana Industrial y Fantástica: Latón, Engranajes, Cobre y Medidores de Vapor  
**Categoría:** Retro-Sci-Fi / Juegos de Mesa / Coctelería de Autor  
**Productos habituales:** Menús de Coctelerías Secretas, Libros de Reglas de Rol, Drops de Moda Victoriana  
**Combinaciones recomendadas:** Cartographic, Retro Music  
**Dificultad técnica:** Media | **Precio de referencia:** $1,200 – $3,000  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --steam-coal: #16120E;
  --steam-brass: #C5A059;
  --steam-copper: #B87333;
  --steam-bronze: #8C6239;
  --steam-parchment: #F0E2C8;

  /* Tipografía */
  --steam-font-display: "Rye", "Grecian", serif;
  --steam-font-body: "Courier New", monospace;
  --steam-border: 2px solid var(--steam-copper);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.steam-boiler-room {
  background-color: var(--steam-coal);
  color: var(--steam-parchment);
  font-family: var(--steam-font-body);
  padding: 56px 40px;
  border: 4px solid var(--steam-brass);
  box-shadow: inset 0 0 30px rgba(184, 115, 51, 0.2);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="steam-gauge-capsule">
  <div class="steam-gauge-header">
    <span class="steam-serial">CALDERA N° 09 // PRESIÓN</span>
    <span class="steam-psi-badge">140 PSI</span>
  </div>
  <h4 class="steam-device-title">Propulsor Aether-Dínamo</h4>
  <p class="steam-device-copy">Engranajes de bronce forjado lubricados con resina de pino y válvulas de escape neumático.</p>
  <button class="steam-btn-lever" type="button">ACCIONAR VÁLVULA</button>
</div>
```

```css
.steam-gauge-capsule {
  background: #1F1914;
  border: var(--steam-border);
  padding: 28px;
  max-width: 400px;
  box-shadow: 6px 6px 0px var(--steam-bronze);
  transition: transform 0.15s ease, box-shadow 0.15s ease;
}

.steam-gauge-capsule:hover {
  transform: translate(-2px, -2px);
  box-shadow: 8px 8px 0px var(--steam-brass);
}

.steam-gauge-header {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed var(--steam-copper);
  padding-bottom: 8px;
  margin-bottom: 12px;
}

.steam-serial {
  font-size: 11px;
  color: var(--steam-brass);
  letter-spacing: 0.05em;
}

.steam-psi-badge {
  background: var(--steam-copper);
  color: var(--steam-coal);
  font-size: 11px;
  font-weight: 700;
  padding: 2px 6px;
}

.steam-device-title {
  font-family: var(--steam-font-display);
  font-size: 20px;
  color: var(--steam-brass);
  margin: 0 0 10px 0;
}

.steam-device-copy {
  font-size: 12px;
  line-height: 1.6;
  color: #C0B4A2;
  margin-bottom: 20px;
}

.steam-btn-lever {
  background: var(--steam-copper);
  color: var(--steam-coal);
  border: 1px solid var(--steam-brass);
  padding: 10px 18px;
  font-family: var(--steam-font-body);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.1em;
  cursor: pointer;
  box-shadow: 3px 3px 0px #000;
  transition: all 0.15s ease;
}

.steam-btn-lever:hover {
  background: var(--steam-brass);
}
```

---

## 060. ACID GRAPHICS
**Subtítulo:** La Psicodelia Rave Post-Internet: Cromados Líquidos, Tipografía Derretida y Saturación Extrema  
**Categoría:** Cultura Rave / Música Electrónica / Streetwear Experimental  
**Productos habituales:** Posters de Festivales de Techno, Drops de Ropa de Vanguardia, Carátulas de SoundCloud  
**Combinaciones recomendadas:** Y2K, Glitch Aesthetic, Cyber Neon  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,200 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cromática */
  --acid-black: #000000;
  --acid-lime: #DFFF00;
  --acid-magenta: #FF007F;
  --acid-cyan: #00FFFF;
  --acid-silver: #E0E0E0;

  /* Tipografía */
  --acid-font-distorted: "Impact", "Druk Wide", sans-serif;
  --acid-font-mono: "VT323", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.acid-warehouse-rave {
  background-color: var(--acid-black);
  color: var(--acid-lime);
  font-family: var(--acid-font-distorted);
  padding: 48px 24px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="acid-toxic-badge">
  <span class="acid-marquee-label">160 BPM // HARD TECHNO</span>
  <h2 class="acid-rave-title">ÉXTASIS LÍQUIDO</h2>
  <button class="acid-btn-warp" type="button">CONSUMIR DROGA SONORA</button>
</div>
```

```css
.acid-toxic-badge {
  border: 3px solid var(--acid-lime);
  padding: 32px 24px;
  max-width: 380px;
  background: #0A0A0A;
  box-shadow: 6px 6px 0px var(--acid-magenta);
  transition: transform 0.1s ease, box-shadow 0.1s ease;
  position: relative;
}

.acid-toxic-badge:hover {
  transform: scale(1.03) rotate(-1deg);
  box-shadow: 10px 10px 0px var(--acid-cyan);
}

.acid-marquee-label {
  display: inline-block;
  background: var(--acid-magenta);
  color: #FFFFFF;
  font-family: var(--acid-font-mono);
  font-size: 13px;
  padding: 2px 8px;
  letter-spacing: 0.1em;
  margin-bottom: 12px;
}

.acid-rave-title {
  font-size: 32px;
  line-height: 0.95;
  color: var(--acid-lime);
  text-transform: uppercase;
  letter-spacing: -0.02em;
  margin: 0 0 20px 0;
  text-shadow: 2px 2px 0px var(--acid-magenta);
}

.acid-btn-warp {
  width: 100%;
  background: var(--acid-lime);
  color: #000000;
  border: none;
  padding: 14px;
  font-family: var(--acid-font-distorted);
  font-size: 15px;
  letter-spacing: 0.05em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.acid-btn-warp:hover {
  background: var(--acid-cyan);
  color: #000000;
  box-shadow: 0 0 20px var(--acid-cyan);
}
```
