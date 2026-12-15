# DESIGN.md — BLOQUE 8: ESTILOS 106 A 120 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 106. VINTAGE CELLULOID FILM (35MM CINEMATOGRAPHY)
**Subtítulo:** La Grana Fotosensible de la Emulsión de Plata: Perforaciones Kodak, Haluros Gelatinosos, Fotogramas Bicolor y Pistas Ópticas  
**Categoría:** Cine Analógico / Archivo Fílmico / Fotografía Clásica / Laboratorios Químicos de Revelado  
**Productos habituales:** Hojas de Contacto 35mm, Certificados de Preservación Fílmica, Catálogos de Festivales de Cine Analógico  
**Combinaciones recomendadas:** Nouvelle Vague, Retro Music, Data Noir  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Celuloide Químico */
  --film-base-amber: #1C1712;
  --film-sprocket-black: #0A0806;
  --film-emulsion-cream: #F5EADB;
  --film-kodak-yellow: #FFB800;
  --film-magenta-fade: #A83250;
  --film-silver-grain: #7E7870;
  --film-border-sprocket: 2px solid var(--film-sprocket-black);

  /* Tipografía */
  --film-font-stamp: "Space Mono", "Courier New", monospace;
  --film-font-title: "Bebas Neue", "Oswald", sans-serif;
  --film-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.film-lightbox-stage {
  background-color: var(--film-base-amber);
  color: var(--film-emulsion-cream);
  font-family: var(--film-font-notes);
  padding: 64px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 28px solid var(--film-sprocket-black);
  border-right: 28px solid var(--film-sprocket-black);
  box-shadow: 0 16px 45px rgba(10, 8, 6, 0.85);
  background-image: 
    radial-gradient(rgba(245, 234, 219, 0.04) 1px, transparent 1px),
    linear-gradient(rgba(255, 184, 0, 0.05) 1px, transparent 1px);
  background-size: 8px 8px, 100% 32px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="film-negative-card">
  <div class="film-edge-perforation">
    <span class="film-sprocket-hole"></span>
    <span class="film-sprocket-hole"></span>
    <span class="film-sprocket-hole"></span>
    <span class="film-sprocket-hole"></span>
  </div>
  <div class="film-data-strip">
    <span class="film-edge-code">EASTMAN 5247 // EXPOSURE 18A</span>
    <span class="film-iso-badge">ISO 250D • 35MM</span>
  </div>
  <h3 class="film-scene-title">Secuencia 04 // Almuerzo en el Sena</h3>
  <p class="film-emulsion-specs">Revelado en proceso ECN-2 con retirada manual de capa Remjet. Grana fina con balance espectral cálido.</p>
  <button class="film-btn-inspect" type="button">INSPECCIONAR DENSITOMETRÍA ÓPTICA</button>
</div>
```

```css
.film-negative-card {
  background: #14100D;
  border: 1px solid rgba(255, 184, 0, 0.35);
  border-left: 4px solid var(--film-kodak-yellow);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.9);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.film-negative-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--film-kodak-yellow);
}

.film-edge-perforation {
  display: flex;
  gap: 12px;
  margin-bottom: 14px;
}

.film-sprocket-hole {
  width: 14px;
  height: 9px;
  background: var(--film-sprocket-black);
  border: 1px solid rgba(255, 184, 0, 0.25);
  border-radius: 2px;
}

.film-data-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(126, 120, 112, 0.4);
  padding-bottom: 8px;
  margin-bottom: 14px;
  font-family: var(--film-font-stamp);
  font-size: 11px;
}

.film-edge-code {
  color: var(--film-kodak-yellow);
  font-weight: 700;
}

.film-iso-badge {
  background: rgba(255, 184, 0, 0.12);
  color: var(--film-emulsion-cream);
  padding: 2px 6px;
  font-size: 10px;
}

.film-scene-title {
  font-family: var(--film-font-title);
  font-size: 26px;
  color: #FFFFFF;
  letter-spacing: 0.04em;
  margin: 0 0 12px 0;
  line-height: 1.15;
}

.film-emulsion-specs {
  font-size: 13px;
  line-height: 1.6;
  color: #A39C91;
  margin-bottom: 22px;
}

.film-btn-inspect {
  width: 100%;
  background: var(--film-kodak-yellow);
  color: #000000;
  border: none;
  padding: 12px;
  font-family: var(--film-font-stamp);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: background 0.15s ease;
}

.film-btn-inspect:hover {
  background: #E5A400;
}
```

---

## 107. HYPER-CLEANROOM SEMICONDUCTOR (SILICON FAB)
**Subtítulo:** La Litografía Ultravioleta Extrema de 2 Nanómetros: Células Fotomáscara, Obleas de Silicio y Nitrógeno Líquido  
**Categoría:** Nanotecnología / Fabricación de Semiconductores / Deep Tech / Computación Exaescala  
**Productos habituales:** Fichas de Rendimiento de Oblea (Yield Maps), Informes de Litografía EUV ASML, Certificados ISO Clase 1  
**Combinaciones recomendadas:** Pharmaceutical Cleanroom, Quantum Interface, Tech-Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Sala Limpia de Semiconductores */
  --semi-void-black: #06090E;
  --semi-euv-amber: #FFA000;
  --semi-silicon-teal: #00E5FF;
  --semi-laser-purple: #B388FF;
  --semi-wafer-silver: #E2E8F0;
  --semi-chamber-dark: #0F1722;
  --semi-grid-border: 1px solid rgba(0, 229, 255, 0.2);

  /* Tipografía */
  --semi-font-fab: "JetBrains Mono", monospace;
  --semi-font-title: "Space Grotesk", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.semi-fab-station {
  background-color: var(--semi-void-black);
  color: var(--semi-wafer-silver);
  font-family: var(--semi-font-fab);
  padding: 60px 44px;
  border: 1px solid var(--semi-silicon-teal);
  box-shadow: inset 0 0 60px rgba(0, 229, 255, 0.06);
  background-image: 
    linear-gradient(rgba(0, 229, 255, 0.08) 1px, transparent 1px),
    linear-gradient(90deg, rgba(0, 229, 255, 0.08) 1px, transparent 1px);
  background-size: 24px 24px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="semi-reticle-pod">
  <div class="semi-telemetry-header">
    <span class="semi-lot-id">OBLEA 300MM // LOTE #EUV-9082</span>
    <span class="semi-yield-badge">YIELD: 98.4%</span>
  </div>
  <h4 class="semi-wafer-name">Fotomáscara Nodo 2nm GAAFET</h4>
  <div class="semi-metric-columns">
    <div class="semi-stat-cell">
      <span class="semi-metric-lbl">LONGITUD DE ONDA EUV</span>
      <strong class="semi-metric-val">13.5 nm</strong>
    </div>
    <div class="semi-stat-cell">
      <span class="semi-metric-lbl">DEFECTIVIDAD SUPERFICIAL</span>
      <strong class="semi-metric-val">0.001 / cm²</strong>
    </div>
  </div>
  <button class="semi-btn-expose" type="button">[INICIAR EXPOSICIÓN DE HAZ DE ELECTRONES]</button>
</div>
```

```css
.semi-reticle-pod {
  background: var(--semi-chamber-dark);
  border: 1px solid var(--semi-silicon-teal);
  border-left: 4px solid var(--semi-euv-amber);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 30px rgba(0, 229, 255, 0.12);
  position: relative;
  transition: all 0.2s ease;
}

.semi-reticle-pod:hover {
  border-color: var(--semi-laser-purple);
  box-shadow: 0 0 40px rgba(179, 136, 255, 0.25);
  transform: translateY(-2px);
}

.semi-telemetry-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(226, 232, 240, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-size: 11px;
}

.semi-lot-id {
  color: var(--semi-euv-amber);
  font-weight: 700;
}

.semi-yield-badge {
  background: rgba(0, 229, 255, 0.12);
  color: var(--semi-silicon-teal);
  border: 1px solid var(--semi-silicon-teal);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.semi-wafer-name {
  font-family: var(--semi-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.semi-metric-columns {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.semi-stat-cell {
  background: rgba(6, 9, 14, 0.6);
  border-left: 2px solid var(--semi-silicon-teal);
  padding: 8px 12px;
}

.semi-metric-lbl {
  display: block;
  font-size: 9px;
  color: #94A3B8;
  margin-bottom: 4px;
}

.semi-metric-val {
  font-size: 14px;
  color: #FFFFFF;
}

.semi-btn-expose {
  width: 100%;
  background: transparent;
  color: var(--semi-silicon-teal);
  border: 1px solid var(--semi-silicon-teal);
  padding: 12px;
  font-family: var(--semi-font-fab);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.semi-btn-expose:hover {
  background: var(--semi-silicon-teal);
  color: var(--semi-void-black);
  box-shadow: 0 0 20px var(--semi-silicon-teal);
}
```

---

## 108. TRADITIONAL COPPER INTAGLIO (ETCHING PRINTMAKING)
**Subtítulo:** Las Mordeduras de Ácido sobre Planchas de Cobre: Aguatinta, Punta Seca, Papel BFK Rives y Tinta Espesa  
**Categoría:** Grabado Artístico / Bellas Artes Clásicas / Ediciones Limitadas de Litografía / Talleres de Calcografía  
**Productos habituales:** Fichas de Estampación Calcográfica, Certificados de Tirada de Grabado, Catálogos Razonados de Obra Gráfica  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Vintage Typographic Poster  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Calcografía y Grabado al Ácido */
  --etch-paper-cotton: #F6F1E5;
  --etch-intaglio-charcoal: #181513;
  --etch-copper-patina: #B46238;
  --etch-acid-burn: #6B4C38;
  --etch-ink-plate: #2D2723;
  --etch-border-press: 2px solid var(--etch-intaglio-charcoal);

  /* Tipografía */
  --etch-font-title: "Cinzel", "Baskerville", serif;
  --etch-font-body: "EB Garamond", "Cormorant", serif;
  --etch-font-proof: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.etch-print-studio-deck {
  background-color: var(--etch-paper-cotton);
  color: var(--etch-intaglio-charcoal);
  font-family: var(--etch-font-body);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 10px solid #EDE4D0;
  outline: 2px solid var(--etch-copper-patina);
  outline-offset: -6px;
  box-shadow: 0 16px 40px rgba(24, 21, 19, 0.12);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="etch-plate-specimen">
  <div class="etch-edition-badge">TIRADA 12/50 // P.A. (PRUEBA DE ARTISTA)</div>
  <h3 class="etch-artwork-title">Aguafuerte de la Catedral Sumergida</h3>
  <p class="etch-technique-notes">Mordida profunda al ácido nítrico sobre plancha de cobre pulida con resina de colofonia y entintado manual a muñequilla.</p>
  <div class="etch-press-specs">
    <div>PRESIÓN TÓRCULO: <strong>1,800 KG</strong></div>
    <div>PAPEL: <strong>BFK Rives 300g Barbas Naturales</strong></div>
  </div>
  <button class="etch-btn-stamp" type="button">ESTAMPAR FIRMA A LÁPIZ DE GRAFITO</button>
</div>
```

```css
.etch-plate-specimen {
  background: #FFFFFF;
  border: 1px solid rgba(180, 98, 56, 0.4);
  border-top: 4px solid var(--etch-copper-patina);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(24, 21, 19, 0.7);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.etch-plate-specimen:hover {
  transform: translate(-3px, -3px);
  box-shadow: 9px 9px 0px var(--etch-copper-patina);
}

.etch-edition-badge {
  font-family: var(--etch-font-proof);
  font-size: 10px;
  letter-spacing: 0.18em;
  color: var(--etch-copper-patina);
  font-weight: 700;
  margin-bottom: 12px;
}

.etch-artwork-title {
  font-family: var(--etch-font-title);
  font-size: 24px;
  color: var(--etch-intaglio-charcoal);
  margin: 0 0 14px 0;
  line-height: 1.25;
}

.etch-technique-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #4C443D;
  margin-bottom: 24px;
}

.etch-press-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--etch-font-proof);
  font-size: 11px;
  color: #6E6359;
  border-top: 1px dashed rgba(180, 98, 56, 0.3);
  padding-top: 12px;
  margin-bottom: 24px;
}

.etch-press-specs strong {
  color: var(--etch-intaglio-charcoal);
}

.etch-btn-stamp {
  width: 100%;
  background: var(--etch-intaglio-charcoal);
  color: var(--etch-paper-cotton);
  border: none;
  padding: 12px;
  font-family: var(--etch-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.2s ease;
}

.etch-btn-stamp:hover {
  background: var(--etch-copper-patina);
}
```

---

## 109. BIO-SYNTHETIC MYCELIUM (MYCO-MATERIALS)
**Subtítulo:** Las Redes Vivas Subterráneas: Crecimiento Fúngico Estructurado, Hifas Blancas, Cáñamo Aglutinado y Biofabricación  
**Categoría:** Biomateriales / Diseño Regenerativo / Arquitectura Orgánica / Sostenibilidad Profunda  
**Productos habituales:** Fichas de Embalaje Micelial Biodegradable, Certificados de Captura de Carbono, Dossiers de Aislamiento Acústico Fúngico  
**Combinaciones recomendadas:** New Eco, Biophilic Luxury, Grainy Organic  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,200 – $2,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Micelio y Biofabricación */
  --myco-hyphae-white: #FAF8F2;
  --myco-substrate-oat: #EAE1D0;
  --myco-spore-brown: #3F3227;
  --myco-lichen-green: #586B4D;
  --myco-stem-cream: #D6C8B2;
  --myco-radius: 14px;

  /* Tipografía */
  --myco-font-bio: "Plus Jakarta Sans", -apple-system, sans-serif;
  --myco-font-species: "Fraunces", serif;
  --myco-font-metric: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.myco-growth-chamber {
  background-color: var(--myco-substrate-oat);
  color: var(--myco-spore-brown);
  font-family: var(--myco-font-bio);
  padding: 68px 48px;
  max-width: 780px;
  margin: 0 auto;
  border-top: 8px solid var(--myco-lichen-green);
  border-radius: var(--myco-radius);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="myco-composite-card">
  <div class="myco-species-tag">ESPECIE // GANODERMA LUCIDUM</div>
  <h3 class="myco-material-name">Panel Acústico Autoensamblado</h3>
  <p class="myco-growth-desc">Colonización biológica durante 7 días sobre subproducto agrícola de cáñamo, deshidratado por calor para detener la actividad celular.</p>
  <div class="myco-carbon-stats">
    <span>HUELLA DE CARBONO:</span> <strong>-1.24 KG CO₂e / KG</strong>
  </div>
  <button class="myco-btn-harvest" type="button">INICIAR CICLO DE HORNEADO TÉRMICO</button>
</div>
```

```css
.myco-composite-card {
  background: var(--myco-hyphae-white);
  border: 1px solid var(--myco-stem-cream);
  border-radius: var(--myco-radius);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 0 10px 28px rgba(63, 50, 39, 0.06);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.myco-composite-card:hover {
  transform: translateY(-3px);
  box-shadow: 0 16px 36px rgba(88, 107, 77, 0.14);
}

.myco-species-tag {
  font-family: var(--myco-font-metric);
  font-size: 10px;
  letter-spacing: 0.16em;
  color: var(--myco-lichen-green);
  font-weight: 700;
  text-transform: uppercase;
  margin-bottom: 12px;
}

.myco-material-name {
  font-family: var(--myco-font-species);
  font-size: 24px;
  font-weight: 500;
  color: var(--myco-spore-brown);
  margin: 0 0 14px 0;
  line-height: 1.3;
}

.myco-growth-desc {
  font-size: 13px;
  line-height: 1.7;
  color: #5C4F44;
  margin-bottom: 22px;
}

.myco-carbon-stats {
  display: flex;
  justify-content: space-between;
  border-top: 1px solid var(--myco-stem-cream);
  padding: 10px 0;
  margin-bottom: 22px;
  font-size: 11px;
}

.myco-carbon-stats strong {
  color: var(--myco-lichen-green);
  font-family: var(--myco-font-metric);
}

.myco-btn-harvest {
  width: 100%;
  background: var(--myco-lichen-green);
  color: #FFFFFF;
  border: none;
  border-radius: 999px;
  padding: 12px;
  font-family: var(--myco-font-bio);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.15s ease;
}

.myco-btn-harvest:hover {
  background: var(--myco-spore-brown);
}
```

---

## 110. HIGH-ALTITUDE ASTRONOMICAL OBSERVATORY (ATACAMA ALMA)
**Subtítulo:** Las 66 Antenas a 5,000 Metros de Altura: Ondas Milimétricas, Radiación Cósmica de Fondo y Cero Vapor de Agua  
**Categoría:** Radioastronomía / Exploración Espacial / Observatorios de Élite / Cosmología  
**Productos habituales:** Fichas de Intermediación Interferométrica ALMA, Catálogos de Discos Protoplanetarios, Informes de Misión Llano de Chajnantor  
**Combinaciones recomendadas:** Aerospace HUD, Nebula Deep Space, Quantum Interface  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,600 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Observatorio Radioastronómico */
  --alma-desert-sky: #080D1A;
  --alma-plateau-salt: #121929;
  --alma-antenna-silver: #E2E8F0;
  --alma-microwave-cyan: #00F0FF;
  --alma-chajnantor-red: #E65100;
  --alma-spectral-gold: #FFD54F;

  /* Tipografía */
  --alma-font-radio: "Space Mono", monospace;
  --alma-font-coords: "Share Tech Mono", monospace;
  --alma-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.alma-plateau-viewport {
  background: radial-gradient(circle at 70% 20%, #1A2744 0%, var(--alma-desert-sky) 90%);
  color: var(--alma-antenna-silver);
  font-family: var(--alma-font-radio);
  padding: 64px 44px;
  min-height: 100vh;
  border: 1px solid rgba(0, 240, 255, 0.25);
  box-shadow: inset 0 0 50px rgba(0, 0, 0, 0.9);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="alma-interferometer-pod">
  <div class="alma-telemetry-strip">
    <span class="alma-elevation-readout">COTA // 5,050M LLANO DE CHAJNANTOR</span>
    <span class="alma-pwv-badge">PWV: 0.42 MM (SUBMILIMÉTRICO)</span>
  </div>
  <h4 class="alma-target-source">Fuente de Emisión // HL Tau Protoplaneta</h4>
  <div class="alma-array-metrics">
    <div class="alma-metric-cell">
      <span>LÍNEA BASE MÁXIMA</span>
      <strong>16.2 KILÓMETROS</strong>
    </div>
    <div class="alma-metric-cell">
      <span>FRECUENCIA DE BANDA</span>
      <strong>BANDA 9 (602–720 GHZ)</strong>
    </div>
  </div>
  <button class="alma-btn-correlate" type="button">[CORRELACIONAR SÍNTESIS DE APERTURA]</button>
</div>
```

```css
.alma-interferometer-pod {
  background: rgba(18, 25, 41, 0.92);
  border: 1px solid rgba(0, 240, 255, 0.35);
  border-left: 4px solid var(--alma-microwave-cyan);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 30px rgba(0, 240, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.alma-interferometer-pod:hover {
  border-color: var(--alma-spectral-gold);
  box-shadow: 0 0 40px rgba(255, 213, 79, 0.3);
  transform: translateY(-2px);
}

.alma-telemetry-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(226, 232, 240, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-size: 11px;
}

.alma-elevation-readout {
  color: var(--alma-chajnantor-red);
  font-weight: 700;
}

.alma-pwv-badge {
  background: rgba(0, 240, 255, 0.12);
  color: var(--alma-microwave-cyan);
  border: 1px solid var(--alma-microwave-cyan);
  padding: 2px 6px;
  font-size: 10px;
}

.alma-target-source {
  font-family: var(--alma-font-body);
  font-size: 20px;
  font-weight: 700;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.alma-array-metrics {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.alma-metric-cell {
  background: rgba(8, 13, 26, 0.7);
  padding: 10px 12px;
  border-left: 2px solid var(--alma-microwave-cyan);
}

.alma-metric-cell span {
  display: block;
  font-size: 9px;
  color: #94A3B8;
  margin-bottom: 4px;
}

.alma-metric-cell strong {
  font-size: 13px;
  color: var(--alma-spectral-gold);
}

.alma-btn-correlate {
  width: 100%;
  background: transparent;
  color: var(--alma-microwave-cyan);
  border: 1px solid var(--alma-microwave-cyan);
  padding: 12px;
  font-family: var(--alma-font-radio);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.alma-btn-correlate:hover {
  background: var(--alma-microwave-cyan);
  color: var(--alma-desert-sky);
  box-shadow: 0 0 20px var(--alma-microwave-cyan);
}
```

---

## 111. MEDIEVAL GUILDHALL (APOTHECARY & SPICE TRADE)
**Subtítulo:** Las Balanzas de la Hansa Teutónica: Azafrán Persa, Clavo de Zanzíbar, Roble Ennegrecido y Sellos de Cera Escarlata  
**Categoría:** Comercio Histórico / Boticarios Antiguos / Gastronomía de Especias Raras / Gremios Medievales  
**Productos habituales:** Cartas de Especias de Ultramar, Fichas de Botica Mayor, Recetarios Galénicos Tradicionales  
**Combinaciones recomendadas:** Monastic Scriptorium, Heritage Serif, Artisanal Distillery  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Gremio de Especias y Boticario */
  --guild-parchment: #F3EBD4;
  --guild-cinnamon: #7A3E26;
  --guild-saffron-gold: #C9882B;
  --guild-oak-timber: #231B15;
  --guild-clove-dark: #120C09;
  --guild-wax-carmine: #8D1818;

  /* Tipografía */
  --guild-font-gothic: "Uncial Antiqua", "Cinzel", serif;
  --guild-font-ledger: "Cormorant Garamond", serif;
  --guild-font-weights: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.guild-hall-ledger {
  background-color: var(--guild-parchment);
  color: var(--guild-oak-timber);
  font-family: var(--guild-font-ledger);
  padding: 64px 48px;
  max-width: 800px;
  margin: 0 auto;
  border: 8px solid var(--guild-oak-timber);
  outline: 2px solid var(--guild-saffron-gold);
  outline-offset: -12px;
  box-shadow: 0 16px 40px rgba(35, 27, 21, 0.2);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="guild-specimen-chest">
  <div class="guild-spice-ribbon">✦ GREMIO MAYOR // FLANDES AD 1492 ✦</div>
  <h3 class="guild-spice-title">Azafrán Rojo de Cachemira</h3>
  <p class="guild-spice-desc">Estigmas puros desecados a fuego lento sobre tamiz de crin de caballo. Conservación en frasco sellado al vacío con pez de Borgoña.</p>
  <div class="guild-troy-weights">
    <div>PESO TROY: <strong>12 DRAMAS [46.8 G]</strong></div>
    <div>VALORACIÓN: <strong>14 FLORINES DE ORO</strong></div>
  </div>
  <button class="guild-btn-seal" type="button">SELLAR REGISTRO DE ARANCEL ADUANERO</button>
</div>
```

```css
.guild-specimen-chest {
  background: #FFFDF9;
  border: 2px solid var(--guild-cinnamon);
  padding: 34px 28px;
  max-width: 440px;
  position: relative;
  box-shadow: 6px 6px 0px var(--guild-oak-timber);
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.guild-specimen-chest:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--guild-saffron-gold);
}

.guild-spice-ribbon {
  font-family: var(--guild-font-gothic);
  font-size: 11px;
  letter-spacing: 0.16em;
  color: var(--guild-wax-carmine);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.guild-spice-title {
  font-family: var(--guild-font-gothic);
  font-size: 24px;
  color: var(--guild-oak-timber);
  margin: 0 0 14px 0;
  text-align: center;
  line-height: 1.25;
}

.guild-spice-desc {
  font-size: 14px;
  line-height: 1.7;
  color: #4A3E36;
  margin-bottom: 22px;
  text-align: justify;
}

.guild-troy-weights {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--guild-font-weights);
  font-size: 11px;
  color: #7D6B5E;
  border-top: 1px dashed rgba(122, 62, 38, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.guild-troy-weights strong {
  color: var(--guild-cinnamon);
}

.guild-btn-seal {
  width: 100%;
  background: var(--guild-wax-carmine);
  color: #FFFFFF;
  border: 1px solid var(--guild-saffron-gold);
  padding: 12px;
  font-family: var(--guild-font-gothic);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.guild-btn-seal:hover {
  background: var(--guild-oak-timber);
}
```

---

## 112. MODERNIST CONCRETE WATER TOWERS (BRUTALIST HYDRAULICS)
**Subtítulo:** Las Torres de Agua Esculturales de Europa Central: Hormigón Estruturado, Gravitación Natural y Geometría en Altura  
**Categoría:** Arquitectura de Infraestructura / Obra Civil Monumental / Brutalismo Estructural  
**Productos habituales:** Monografías de Ingeniería Hidráulica, Fichas de Estructuras Hipsométricas, Guías de Arquitectura Civil  
**Combinaciones recomendadas:** Monochrome Brutalist Architecture, Swiss Style, Bauhaus Modernism  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,100 – $2,700  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Infraestructura Hidráulica de Hormigón */
  --tower-concrete-raw: #D6D6D4;
  --tower-concrete-wet: #858582;
  --tower-hydra-blue: #1C3B5E;
  --tower-basalt-core: #1A1A18;
  --tower-lime-white: #FFFFFF;
  --tower-joint-heavy: 4px solid var(--tower-basalt-core);

  /* Tipografía */
  --tower-font-sans: "Inter", "Helvetica Neue", Arial, sans-serif;
  --tower-font-meta: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.tower-reservoir-deck {
  background-color: var(--tower-concrete-raw);
  color: var(--tower-basalt-core);
  font-family: var(--tower-font-sans);
  padding: 68px 52px;
  border-left: 24px solid var(--tower-hydra-blue);
  box-shadow: 0 16px 40px rgba(26, 26, 24, 0.15);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="tower-stratum-card">
  <div class="tower-elev-badge">COTA PIEZOMÉTRICA // +68.5M</div>
  <h3 class="tower-vessel-title">Torre Chisináu Depósito No. 3</h3>
  <p class="tower-vessel-copy">Cáliz hiperboloide de hormigón pretensado con capacidad de 2,400 m³ mediante flujo de gradiente por gravedad.</p>
  <div class="tower-flow-rates">
    <div>CAUDAL MÁXIMO: <strong>1,200 L/SEG</strong></div>
    <div>PRESIÓN RED: <strong>5.4 BAR CONSTANTE</strong></div>
  </div>
  <button class="tower-btn-section" type="button">DESPLEGAR CORTE ESTRUCTURAL DE PILARES</button>
</div>
```

```css
.tower-stratum-card {
  background: var(--tower-lime-white);
  border: var(--tower-joint-heavy);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 8px 8px 0px var(--tower-basalt-core);
  position: relative;
  transition: transform 0.15s ease, box-shadow 0.15s ease;
}

.tower-stratum-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--tower-hydra-blue);
}

.tower-elev-badge {
  font-family: var(--tower-font-meta);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.15em;
  color: var(--tower-hydra-blue);
  margin-bottom: 12px;
}

.tower-vessel-title {
  font-size: 24px;
  font-weight: 900;
  text-transform: uppercase;
  color: var(--tower-basalt-core);
  margin: 0 0 14px 0;
  letter-spacing: -0.01em;
  line-height: 1.15;
}

.tower-vessel-copy {
  font-size: 14px;
  line-height: 1.6;
  color: #4A4A48;
  margin-bottom: 22px;
}

.tower-flow-rates {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--tower-font-meta);
  font-size: 11px;
  color: #6E6E6B;
  border-top: 1px solid var(--tower-concrete-raw);
  padding-top: 12px;
  margin-bottom: 24px;
}

.tower-flow-rates strong {
  color: var(--tower-hydra-blue);
}

.tower-btn-section {
  width: 100%;
  background: var(--tower-basalt-core);
  color: #FFFFFF;
  border: none;
  padding: 13px;
  font-size: 11px;
  font-weight: 900;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.15s ease;
}

.tower-btn-section:hover {
  background: var(--tower-hydra-blue);
}
```

---

## 113. DEEP-OCEAN TRENCH GEOLOGY (HYDROTHERMAL VENTS)
**Subtítulo:** Las Chimeneas Negras de 3,000 Metros: Sulfuros Polimetálicos, Fluidos a 380°C y Colonias Quimiosintéticas  
**Categoría:** Geología Submarina / Oceanografía Abisal / Minerales de Fondo Marino / Astrobiología  
**Productos habituales:** Fichas de Yacimientos de Sulfuros Masivos, Informes de Muestreo de Batiscafos, Estudios de Ecosistemas Hidrotermales  
**Combinaciones recomendadas:** Subsea Trench, Seismic Geology, Deep-Well Geothermal  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,600 – $4,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Chimeneas Hidrotermales */
  --vent-abyss-void: #03060A;
  --vent-sulfide-black: #11141A;
  --vent-smoker-gold: #FFB300;
  --vent-copper-orange: #FF5722;
  --vent-chemo-cyan: #00F5FF;
  --vent-basalt-crust: #242A36;

  /* Tipografía */
  --vent-font-data: "Space Mono", monospace;
  --vent-font-title: "Barlow Condensed", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.vent-abyssal-floor {
  background: radial-gradient(circle at 50% 10%, #162033 0%, var(--vent-abyss-void) 90%);
  color: #FFFFFF;
  font-family: var(--vent-font-data);
  padding: 60px 44px;
  min-height: 100vh;
  border: 1px solid rgba(255, 87, 34, 0.3);
  box-shadow: inset 0 0 60px rgba(0, 0, 0, 0.95);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="vent-smoker-card">
  <div class="vent-telemetry-head">
    <span class="vent-coordinate">DORSAL MEDIOATLÁNTICA // COTA -3,480M</span>
    <span class="vent-temp-pill">+378.4 °C REGULADO</span>
  </div>
  <h3 class="vent-feature-name">Chimenea Hidrotermal Black Smoker No. 7</h3>
  <div class="vent-chemistry-grid">
    <div class="vent-chem-cell">
      <span>CONCENTRACIÓN H₂S</span>
      <strong>42.8 mmol/kg</strong>
    </div>
    <div class="vent-chem-cell">
      <span>PH FLUIDO EXPELIDO</span>
      <strong>2.8 ÁCIDO PURO</strong>
    </div>
  </div>
  <button class="vent-btn-sample" type="button">[ACCIONAR BRAZO TITANIO ROV // MUESTREO]</button>
</div>
```

```css
.vent-smoker-card {
  background: var(--vent-sulfide-black);
  border: 1px solid rgba(255, 87, 34, 0.4);
  border-left: 4px solid var(--vent-copper-orange);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(255, 87, 34, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.vent-smoker-card:hover {
  border-color: var(--vent-smoker-gold);
  box-shadow: 0 0 45px rgba(255, 179, 0, 0.25);
  transform: translateY(-2px);
}

.vent-telemetry-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(255, 255, 255, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-size: 11px;
}

.vent-coordinate {
  color: var(--vent-chemo-cyan);
  letter-spacing: 0.08em;
}

.vent-temp-pill {
  background: rgba(255, 87, 34, 0.15);
  color: var(--vent-copper-orange);
  border: 1px solid var(--vent-copper-orange);
  padding: 2px 8px;
  font-weight: 700;
  font-size: 10px;
}

.vent-feature-name {
  font-family: var(--vent-font-title);
  font-size: 24px;
  font-weight: 700;
  text-transform: uppercase;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
}

.vent-chemistry-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.vent-chem-cell {
  background: rgba(3, 6, 10, 0.7);
  padding: 8px 12px;
  border-left: 2px solid var(--vent-smoker-gold);
}

.vent-chem-cell span {
  display: block;
  font-size: 9px;
  color: #8E9BA8;
  margin-bottom: 4px;
}

.vent-chem-cell strong {
  font-size: 13px;
  color: var(--vent-smoker-gold);
}

.vent-btn-sample {
  width: 100%;
  background: transparent;
  color: var(--vent-copper-orange);
  border: 1px solid var(--vent-copper-orange);
  padding: 12px;
  font-family: var(--vent-font-data);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.vent-btn-sample:hover {
  background: var(--vent-copper-orange);
  color: #000000;
  box-shadow: 0 0 20px var(--vent-copper-orange);
}
```

---

## 114. SWISS WATCH CALIBER ANODIZATION (TITANIUM COMPLICATIONS)
**Subtítulo:** La Oxidación Electrolítica del Titanio Grado 5: Puentes Púrpura, Platina Azul Royal y Acabado Anglage  
**Categoría:** Relojería Técnica Ultra-Ligera / Mecánica Avanzada / Alta Ingeniería Horológica / Titanio Grado 5  
**Productos habituales:** Fichas de Calibres Esqueletizados de Titanio, Certificados de Marcha Cronográfica de Competición, Libros de Taller Técnico  
**Combinaciones recomendadas:** Luxury Horology, Tech-Noir, Digital Mesh  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Anodizado de Titanio */
  --ano-chassis-graphite: #0F1115;
  --ano-royal-purple: #7C4DFF;
  --ano-electric-blue: #00B0FF;
  --ano-specular-gold: #FFD700;
  --ano-brushed-ti: #C2C8D0;
  --ano-anglage-edge: 1px solid rgba(124, 77, 255, 0.4);

  /* Tipografía */
  --ano-font-caliber: "Space Mono", monospace;
  --ano-font-brand: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.ano-caliber-stage {
  background: radial-gradient(circle at center, #1B1E26 0%, var(--ano-chassis-graphite) 100%);
  color: var(--ano-brushed-ti);
  font-family: var(--ano-font-brand);
  padding: 68px 48px;
  min-height: 100vh;
  border: 1px solid var(--ano-royal-purple);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="ano-skeleton-pod">
  <div class="ano-voltage-readout">ELECTRÓLISIS // 28.5 VOLTIOS [AZUL ROYAL]</div>
  <h3 class="ano-movement-title">Calibre Esqueletado Ti-5 Tourbillon</h3>
  <div class="ano-bridge-stats">
    <div>PESO DEL CALIBRE: <strong>3.82 GRAMOS</strong></div>
    <div>TRATAMIENTO PUENTES: <strong>Anodizado Púrpura + Biselado a Mano</strong></div>
  </div>
  <button class="ano-btn-inspect" type="button">CONTEMPLAR ANGLAGE A 20× DE AUMENTO</button>
</div>
```

```css
.ano-skeleton-pod {
  background: rgba(15, 17, 21, 0.94);
  border: var(--ano-anglage-edge);
  border-left: 4px solid var(--ano-royal-purple);
  padding: 36px 30px;
  max-width: 440px;
  position: relative;
  box-shadow: 0 16px 45px rgba(0, 0, 0, 0.8), inset 0 0 20px rgba(124, 77, 255, 0.08);
  transition: all 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

.ano-skeleton-pod:hover {
  border-color: var(--ano-electric-blue);
  transform: translateY(-4px);
  box-shadow: 0 20px 50px rgba(0, 176, 255, 0.25);
}

.ano-voltage-readout {
  font-family: var(--ano-font-caliber);
  font-size: 10px;
  letter-spacing: 0.2em;
  color: var(--ano-electric-blue);
  font-weight: 700;
  margin-bottom: 12px;
}

.ano-movement-title {
  font-size: 22px;
  font-weight: 700;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.ano-bridge-stats {
  display: flex;
  flex-direction: column;
  gap: 8px;
  font-family: var(--ano-font-caliber);
  font-size: 11px;
  color: #8C96A6;
  border-top: 1px dashed rgba(194, 200, 208, 0.2);
  padding-top: 14px;
  margin-bottom: 24px;
}

.ano-bridge-stats strong {
  color: var(--ano-specular-gold);
}

.ano-btn-inspect {
  width: 100%;
  background: transparent;
  color: var(--ano-brushed-ti);
  border: 1px solid var(--ano-royal-purple);
  padding: 12px;
  font-family: var(--ano-font-brand);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.25s ease;
}

.ano-btn-inspect:hover {
  background: var(--ano-royal-purple);
  color: #FFFFFF;
  box-shadow: 0 0 25px rgba(124, 77, 255, 0.5);
}
```

---

## 115. ANCIENT PAPYROLOGY ARCHIVE (OXYRHYNCHUS SCROLLS)
**Subtítulo:** Las Fibras Entrelazadas del Nilo: Papiro Secado al Sol, Tintas de Carbón y Hollín, y Sellos de Arcilla Ptolemaica  
**Categoría:** Papirología Clásica / Arqueología Egipcia / Filología Griega / Archivo Histórico  
**Productos habituales:** Fichas de Transcripción de Papiros, Catálogos de Textos Griegos Antiguos, Diplomas de Facultades de Arqueología  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Literary Classic  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Papiro y Fibras del Nilo */
  --papyrus-reed: #EFE4C8;
  --papyrus-cross-fiber: #DFCBA4;
  --papyrus-soot-ink: #1B1813;
  --papyrus-ptolemaic-gold: #C29B38;
  --papyrus-nile-silt: #3B2E24;
  --papyrus-border-fray: 1px solid var(--papyrus-ptolemaic-gold);

  /* Tipografía */
  --papyrus-font-uncial: "Cinzel", "Times New Roman", serif;
  --papyrus-font-body: "EB Garamond", serif;
  --papyrus-font-catalog: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.papyrus-scroll-stage {
  background-color: var(--papyrus-reed);
  color: var(--papyrus-soot-ink);
  font-family: var(--papyrus-font-body);
  padding: 72px 52px;
  max-width: 800px;
  margin: 0 auto;
  border-left: 12px double var(--papyrus-nile-silt);
  border-right: 12px double var(--papyrus-nile-silt);
  box-shadow: 0 16px 40px rgba(59, 46, 36, 0.15);
  background-image: 
    linear-gradient(90deg, rgba(223, 203, 164, 0.25) 1px, transparent 1px),
    linear-gradient(0deg, rgba(223, 203, 164, 0.25) 1px, transparent 1px);
  background-size: 14px 14px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="papyrus-fragment-card">
  <div class="papyrus-inventory-code">P.OXY. // FRAGMENTUM 3524</div>
  <h3 class="papyrus-text-title">Fragmento del Poema Perdido de Safo</h3>
  <p class="papyrus-greek-quote">Scriptum in dialecto Aeolica super chartam papyraceam Aegyptiam, saeculo secundo ante Christum natum.</p>
  <div class="papyrus-fiber-condition">
    <span>CONSERVACIÓN FIBRA:</span> <strong>78% MATRIZ ÍNTEGRA</strong>
  </div>
  <button class="papyrus-btn-transcribe" type="button">DESPLEGAR TRANSCRIPCIÓN PALEOGRÁFICA</button>
</div>
```

```css
.papyrus-fragment-card {
  background: #FAF5E8;
  border: 1px solid rgba(194, 155, 56, 0.5);
  border-top: 4px solid var(--papyrus-nile-silt);
  padding: 36px 30px;
  max-width: 440px;
  position: relative;
  box-shadow: 6px 6px 0px rgba(59, 46, 36, 0.5);
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.papyrus-fragment-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 9px 9px 0px var(--papyrus-ptolemaic-gold);
}

.papyrus-inventory-code {
  font-family: var(--papyrus-font-catalog);
  font-size: 10px;
  letter-spacing: 0.2em;
  color: var(--papyrus-ptolemaic-gold);
  font-weight: 700;
  margin-bottom: 12px;
}

.papyrus-text-title {
  font-family: var(--papyrus-font-uncial);
  font-size: 22px;
  color: var(--papyrus-soot-ink);
  margin: 0 0 14px 0;
  line-height: 1.3;
}

.papyrus-greek-quote {
  font-size: 14px;
  line-height: 1.7;
  color: #4A3E34;
  margin-bottom: 22px;
  font-style: italic;
}

.papyrus-fiber-condition {
  display: flex;
  justify-content: space-between;
  border-top: 1px solid rgba(194, 155, 56, 0.3);
  padding-top: 12px;
  margin-bottom: 22px;
  font-size: 11px;
}

.papyrus-fiber-condition strong {
  color: var(--papyrus-nile-silt);
}

.papyrus-btn-transcribe {
  width: 100%;
  background: var(--papyrus-nile-silt);
  color: var(--papyrus-reed);
  border: 1px solid var(--papyrus-ptolemaic-gold);
  padding: 12px;
  font-family: var(--papyrus-font-uncial);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.2s ease;
}

.papyrus-btn-transcribe:hover {
  background: var(--papyrus-ptolemaic-gold);
  color: var(--papyrus-soot-ink);
}
```

---

## 116. SEVERE WEATHER RADAR (METEOROLOGICAL DOPPLER)
**Subtítulo:** Las Supercélulas Tornádicas en Banda S: Reflectividad en dBZ, Ecos en Gancho y Velocidad Doppler Radial  
**Categoría:** Meteorología Extrema / Radares Doppler / Alertas Tempranas / Gestión de Desastres  
**Productos habituales:** Fichas de Alerta de Huracanes / Tornados, Informes de Turbulencia Severa FAA, Dashboards de Radares Meteorológicos  
**Combinaciones recomendadas:** Aerospace HUD, Tactical Mil-Spec, Data Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,500 – $4,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Radar Doppler */
  --rad-storm-void: #05070A;
  --rad-radar-slate: #0F141E;
  --rad-dbz-purple: #D500F9;
  --rad-dbz-red: #FF1744;
  --rad-dbz-yellow: #FFEA00;
  --rad-dbz-green: #00E676;
  --rad-beam-cyan: #00E5FF;

  /* Tipografía */
  --rad-font-sweep: "Share Tech Mono", monospace;
  --rad-font-callout: "Barlow Condensed", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.rad-doppler-scope {
  background-color: var(--rad-storm-void);
  color: #FFFFFF;
  font-family: var(--rad-font-sweep);
  padding: 56px 40px;
  border: 1px solid var(--rad-beam-cyan);
  background-image: 
    repeating-radial-gradient(circle at center, rgba(0, 229, 255, 0.08) 0, rgba(0, 229, 255, 0.08) 2px, transparent 2px, transparent 40px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="rad-storm-cell-card">
  <div class="rad-scan-meta">
    <span>NEXRAD // ESTACIÓN KTLX (OKLAHOMA)</span>
    <span class="rad-echo-warning">ECO EN GANCHO DETECTADO</span>
  </div>
  <h3 class="rad-meso-heading">Supercélula Ciclónica Moore-04</h3>
  <div class="rad-radar-metrics">
    <div class="rad-metric-tile">
      <span class="rad-metric-tag">REFLECTIVIDAD PICO</span>
      <strong class="rad-metric-value" style="color: var(--rad-dbz-purple);">72 dBZ [GRANIZO GIGANTE]</strong>
    </div>
    <div class="rad-metric-tile">
      <span class="rad-metric-tag">CIZALLADURA RADIAL</span>
      <strong class="rad-metric-value" style="color: var(--rad-dbz-red);">84 NUDOS G-G</strong>
    </div>
  </div>
  <button class="rad-btn-warn" type="button">[TRANSMITIR ALERTA DE EMERGENCIA EAS]</button>
</div>
```

```css
.rad-storm-cell-card {
  background: var(--rad-radar-slate);
  border: 1px solid rgba(0, 229, 255, 0.35);
  border-left: 5px solid var(--rad-dbz-red);
  padding: 30px 26px;
  max-width: 440px;
  box-shadow: 0 0 30px rgba(255, 23, 68, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.rad-storm-cell-card:hover {
  border-color: var(--rad-dbz-purple);
  box-shadow: 0 0 40px rgba(213, 0, 249, 0.25);
  transform: translateY(-2px);
}

.rad-scan-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(255, 255, 255, 0.2);
  padding-bottom: 8px;
  margin-bottom: 14px;
  font-size: 11px;
}

.rad-echo-warning {
  background: rgba(255, 23, 68, 0.15);
  color: var(--rad-dbz-red);
  border: 1px solid var(--rad-dbz-red);
  padding: 2px 6px;
  font-size: 9px;
  font-weight: 700;
}

.rad-meso-heading {
  font-family: var(--rad-font-callout);
  font-size: 24px;
  font-weight: 700;
  text-transform: uppercase;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.04em;
}

.rad-radar-metrics {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.rad-metric-tile {
  background: rgba(5, 7, 10, 0.7);
  padding: 10px 12px;
  border-left: 2px solid var(--rad-beam-cyan);
}

.rad-metric-tag {
  display: block;
  font-size: 9px;
  color: #8C99A8;
  margin-bottom: 4px;
}

.rad-metric-value {
  font-size: 12px;
}

.rad-btn-warn {
  width: 100%;
  background: var(--rad-dbz-red);
  color: #FFFFFF;
  border: none;
  padding: 12px;
  font-family: var(--rad-font-sweep);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: background 0.15s ease;
}

.rad-btn-warn:hover {
  background: #C40028;
  box-shadow: 0 0 20px var(--rad-dbz-red);
}
```

---

## 117. CLASSIC PIANOFORTE ATELIER (STEINWAY HAMMERS)
**Subtítulo:** Las 88 Teclas de Ébano y Abeto de Val di Fiemme: Pianos de Cola de Concierto, Fieltro Prensado y Clavijeros de Fundición  
**Categoría:** Instrumentos de Alta Concierto / Acústica de Gran Sala / Artesanía Musical de Élite  
**Productos habituales:** Fichas de Pianos Históricos de Concierto, Certificados de Afinación de Sala Filarmónica, Libros de Taller de Lutería  
**Combinaciones recomendadas:** Grand Hotel, Heritage Serif, Luxury Horology  
**Dificultad técnica:** Media | **Precio de referencia:** $1,500 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Atelier de Pianos */
  --piano-ebony-black: #0B0B0C;
  --piano-cast-iron-gold: #C5A059;
  --piano-spruce-soundboard: #F7F3E9;
  --piano-felt-crimson: #8C1D24;
  --piano-brass-hinge: #D4B26F;
  --piano-border: 1px solid var(--piano-cast-iron-gold);

  /* Tipografía */
  --piano-font-serif: "Cinzel", "Baskerville", serif;
  --piano-font-notes: "Cormorant Garamond", serif;
  --piano-font-serial: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.piano-atelier-stage {
  background: radial-gradient(circle at center, #1E1E22 0%, var(--piano-ebony-black) 100%);
  color: var(--piano-spruce-soundboard);
  font-family: var(--piano-font-notes);
  padding: 72px 48px;
  min-height: 100vh;
  border: 1px solid var(--piano-cast-iron-gold);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="piano-specimen-card">
  <div class="piano-hammer-felt"></div>
  <div class="piano-meta-line">
    <span class="piano-serial-no">STEINWAY & SONS // NO. 592,481</span>
    <span class="piano-length-tag">MODELO D-274</span>
  </div>
  <h3 class="piano-instrument-title">Gran Cola de Concierto Filarmónico</h3>
  <p class="piano-craft-specs">Tabla armónica en abeto macizo de crecimiento lento de Val di Fiemme con bastidor de fundición gris colada en arena húmeda.</p>
  <button class="piano-btn-tune" type="button">AUDITAR AFINACIÓN EN 442 HZ</button>
</div>
```

```css
.piano-specimen-card {
  background: rgba(11, 11, 12, 0.95);
  border: 1px solid rgba(197, 160, 89, 0.4);
  border-top: 4px solid var(--piano-felt-crimson);
  padding: 38px 32px;
  max-width: 440px;
  position: relative;
  box-shadow: 0 16px 45px rgba(0, 0, 0, 0.9), inset 0 0 20px rgba(197, 160, 89, 0.05);
  transition: transform 0.25s ease, border-color 0.25s ease;
}

.piano-specimen-card:hover {
  transform: translateY(-3px);
  border-color: var(--piano-cast-iron-gold);
}

.piano-meta-line {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px solid rgba(197, 160, 89, 0.25);
  padding-bottom: 10px;
  margin-bottom: 16px;
  font-family: var(--piano-font-serial);
  font-size: 11px;
}

.piano-serial-no {
  color: var(--piano-cast-iron-gold);
  letter-spacing: 0.1em;
}

.piano-length-tag {
  color: var(--piano-spruce-soundboard);
}

.piano-instrument-title {
  font-family: var(--piano-font-serif);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  line-height: 1.25;
}

.piano-craft-specs {
  font-size: 14px;
  line-height: 1.7;
  color: #A6A092;
  margin-bottom: 24px;
}

.piano-btn-tune {
  width: 100%;
  background: transparent;
  color: var(--piano-spruce-soundboard);
  border: 1px solid var(--piano-cast-iron-gold);
  padding: 12px;
  font-family: var(--piano-font-serif);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.15em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.piano-btn-tune:hover {
  background: var(--piano-cast-iron-gold);
  color: var(--piano-ebony-black);
  box-shadow: 0 0 20px rgba(197, 160, 89, 0.35);
}
```

---

## 118. PARTICLE ACCELERATOR VACUUM (CERN BEAMLINE)
**Subtítulo:** El Ultra-Alto Vacío del LHC a 10⁻¹⁰ Milibares: Imanes Superconductores de Niobio-Titanio y Haz de Protones a 7 TeV  
**Categoría:** Física de Altas Energías / Colisionadores de Hadrones / Vacío Cuántico / Criogenia de Helio Superfluido  
**Productos habituales:** Fichas de Eventos de Dispersión LHCb, Informes de Pérdida de Haz (Beam Dump), Manuales de Cavidades RF  
**Combinaciones recomendadas:** Quantum Interface, Subsea Trench, Tech-Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Acelerador de Partículas */
  --cern-tunnel-slate: #0A0D12;
  --cern-vacuum-void: #030508;
  --cern-proton-cyan: #00F5FF;
  --cern-cryo-blue: #2979FF;
  --cern-magnet-amber: #FFAB00;
  --cern-beam-white: #FFFFFF;

  /* Tipografía */
  --cern-font-beam: "JetBrains Mono", monospace;
  --cern-font-title: "Space Grotesk", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.cern-beamline-chamber {
  background-color: var(--cern-vacuum-void);
  color: #FFFFFF;
  font-family: var(--cern-font-beam);
  padding: 56px 40px;
  border: 1px solid var(--cern-proton-cyan);
  box-shadow: inset 0 0 50px rgba(0, 245, 255, 0.08);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cern-collision-pod">
  <div class="cern-beam-header">
    <span class="cern-ring-id">LHC SECTOR 4 // HAZ 1</span>
    <span class="cern-luminosity-badge">LUMINOSIDAD ESTABLE</span>
  </div>
  <h4 class="cern-energy-title">Energía de Colisión 13.6 TeV</h4>
  <div class="cern-vacuum-specs">
    <div>PRESIÓN DE TUBO: <strong>1.0 × 10⁻¹⁰ mbar</strong></div>
    <div>TEMPERATURA DIPOLO: <strong>1.9 K (-271.3 °C)</strong></div>
  </div>
  <button class="cern-btn-inject" type="button">[INICIAR INYECCIÓN DE PAQUETE DE PROTONES]</button>
</div>
```

```css
.cern-collision-pod {
  background: var(--cern-tunnel-slate);
  border: 1px solid rgba(0, 245, 255, 0.3);
  border-left: 4px solid var(--cern-proton-cyan);
  padding: 30px 26px;
  max-width: 440px;
  box-shadow: 0 0 25px rgba(0, 245, 255, 0.12);
  position: relative;
  transition: all 0.2s ease;
}

.cern-collision-pod:hover {
  border-color: var(--cern-magnet-amber);
  box-shadow: 0 0 35px rgba(255, 171, 0, 0.25);
  transform: translateY(-2px);
}

.cern-beam-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(255, 255, 255, 0.2);
  padding-bottom: 8px;
  margin-bottom: 14px;
  font-size: 11px;
}

.cern-ring-id {
  color: var(--cern-proton-cyan);
  font-weight: 700;
}

.cern-luminosity-badge {
  background: rgba(41, 121, 255, 0.15);
  color: var(--cern-cryo-blue);
  border: 1px solid var(--cern-cryo-blue);
  padding: 2px 6px;
  font-size: 10px;
}

.cern-energy-title {
  font-family: var(--cern-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.cern-vacuum-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 11px;
  color: #90A4AE;
  background: rgba(3, 5, 8, 0.7);
  padding: 10px 12px;
  margin-bottom: 22px;
}

.cern-vacuum-specs strong {
  color: var(--cern-magnet-amber);
}

.cern-btn-inject {
  width: 100%;
  background: transparent;
  color: var(--cern-proton-cyan);
  border: 1px solid var(--cern-proton-cyan);
  padding: 12px;
  font-family: var(--cern-font-beam);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.cern-btn-inject:hover {
  background: var(--cern-proton-cyan);
  color: #000000;
  box-shadow: 0 0 20px var(--cern-proton-cyan);
}
```

---

## 119. RAW SILK TEXTILE ARCHIVE (LYON JACQUARD WEAVE)
**Subtítulo:** Las Tarjetas Perforadas de Joseph Marie Jacquard: Seda Cruda de Morera, Hilos de Damasco y Traspunte Manual  
**Categoría:** Alta Tapicería / Historia Textil Francesa / Patrimonio de Lyon / Seda Salvaje  
**Productos habituales:** Fichas de Ligamento Textil, Catálogos de Brocados de Museo, Certificados de Telar Manual Centenario  
**Combinaciones recomendadas:** Bauhaus Weaving Workshop, Heritage Serif, Grand Hotel  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,300  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Seda de Lyon y Damasco */
  --silk-mulberry-cream: #FAF6ED;
  --silk-warp-charcoal: #262321;
  --silk-raw-gold: #C49838;
  --silk-dyed-plum: #5C1D38;
  --silk-weft-silver: #E1DDD3;
  --silk-border-frame: 1px solid var(--silk-raw-gold);

  /* Tipografía */
  --silk-font-title: "Cinzel", "Didot", serif;
  --silk-font-notes: "Inter", sans-serif;
  --silk-font-punch: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.silk-jacquard-loom-sheet {
  background-color: var(--silk-mulberry-cream);
  color: var(--silk-warp-charcoal);
  font-family: var(--silk-font-notes);
  padding: 68px 48px;
  max-width: 800px;
  margin: 0 auto;
  border-top: 10px solid var(--silk-dyed-plum);
  background-image: 
    linear-gradient(rgba(196, 152, 56, 0.06) 1px, transparent 1px),
    linear-gradient(90deg, rgba(196, 152, 56, 0.06) 1px, transparent 1px);
  background-size: 12px 12px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="silk-swatch-pod">
  <div class="silk-punch-code">PUNZÓN JACQUARD // NO. 1804-LYON</div>
  <h3 class="silk-pattern-heading">Brocado Imperial Flor de Granada</h3>
  <p class="silk-technical-desc">Urdumbre en seda pura de 20/22 deniers con trama suplementaria de filamentos de oro fino bruñido sobre fondo carmesí.</p>
  <div class="silk-density-stats">
    <span>DENSIDAD DE PEINE:</span> <strong>120 HILOS / CM</strong>
  </div>
  <button class="silk-btn-inspect" type="button">INSPECCIONAR PASADA DE LANZADERA</button>
</div>
```

```css
.silk-swatch-pod {
  background: #FFFFFF;
  border: var(--silk-border-frame);
  border-left: 4px solid var(--silk-dyed-plum);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(38, 35, 33, 0.7);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.silk-swatch-pod:hover {
  transform: translate(-3px, -3px);
  box-shadow: 9px 9px 0px var(--silk-raw-gold);
}

.silk-punch-code {
  font-family: var(--silk-font-punch);
  font-size: 10px;
  letter-spacing: 0.18em;
  color: var(--silk-dyed-plum);
  font-weight: 700;
  margin-bottom: 12px;
}

.silk-pattern-heading {
  font-family: var(--silk-font-title);
  font-size: 22px;
  color: var(--silk-warp-charcoal);
  margin: 0 0 14px 0;
  line-height: 1.3;
}

.silk-technical-desc {
  font-size: 13px;
  line-height: 1.7;
  color: #59534E;
  margin-bottom: 22px;
}

.silk-density-stats {
  display: flex;
  justify-content: space-between;
  border-top: 1px dashed rgba(196, 152, 56, 0.4);
  padding-top: 12px;
  margin-bottom: 24px;
  font-size: 11px;
}

.silk-density-stats strong {
  color: var(--silk-dyed-plum);
  font-family: var(--silk-font-punch);
}

.silk-btn-inspect {
  width: 100%;
  background: var(--silk-warp-charcoal);
  color: var(--silk-mulberry-cream);
  border: 1px solid var(--silk-raw-gold);
  padding: 12px;
  font-family: var(--silk-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.2s ease;
}

.silk-btn-inspect:hover {
  background: var(--silk-dyed-plum);
}
```

---

## 120. CRITICAL CARE INTENSIVE MEDICINE (ICU TELEMETRY)
**Subtítulo:** Las Monitorizaciones Cardíacas Ininterrumpidas: Presión Arterial Invasiva, Capnografía y Saturación Arterial SpO₂  
**Categoría:** Medicina Intensiva / UCI / Monitorización Crítica / Equipamiento Hospitalario de Élite  
**Productos habituales:** Fichas de Parámetros Hemodinámicos, Protocolos de Reanimación Avanzada, Interfaces de Ventilador Pulmonar  
**Combinaciones recomendadas:** Pharmaceutical Cleanroom, Scientific Precision, Tech-Noir  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Monitorización UCI */
  --icu-void-black: #080B0F;
  --icu-chassis-dark: #121720;
  --icu-ecg-green: #00E676;
  --icu-spo2-cyan: #00E5FF;
  --icu-art-red: #FF1744;
  --icu-resp-yellow: #FFD600;
  --icu-grid-line: rgba(0, 230, 118, 0.06);

  /* Tipografía */
  --icu-font-telemetry: "Share Tech Mono", monospace;
  --icu-font-digits: "Oswald", sans-serif;
  --icu-font-sans: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.icu-bedside-monitor {
  background-color: var(--icu-void-black);
  color: #FFFFFF;
  font-family: var(--icu-font-telemetry);
  padding: 56px 40px;
  border: 2px solid #1E293B;
  box-shadow: inset 0 0 40px rgba(0, 0, 0, 0.9);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="icu-patient-telemetry-pod">
  <div class="icu-bed-strip">
    <span class="icu-bed-id">BOX 04 // UCI TRAUMATOLOGÍA</span>
    <span class="icu-rhythm-badge">RITMO SINUSAL ESTABLE</span>
  </div>
  <div class="icu-vitals-grid">
    <div class="icu-vital-block" style="border-left-color: var(--icu-ecg-green);">
      <span class="icu-vital-tag" style="color: var(--icu-ecg-green);">FC (ECG)</span>
      <div class="icu-big-readout" style="color: var(--icu-ecg-green);">74</div>
      <span class="icu-vital-unit">LPM</span>
    </div>
    <div class="icu-vital-block" style="border-left-color: var(--icu-spo2-cyan);">
      <span class="icu-vital-tag" style="color: var(--icu-spo2-cyan);">SPO₂</span>
      <div class="icu-big-readout" style="color: var(--icu-spo2-cyan);">99</div>
      <span class="icu-vital-unit">% PLETH</span>
    </div>
    <div class="icu-vital-block" style="border-left-color: var(--icu-art-red);">
      <span class="icu-vital-tag" style="color: var(--icu-art-red);">PA INVASIVA</span>
      <div class="icu-big-readout" style="color: var(--icu-art-red);">122/78</div>
      <span class="icu-vital-unit">(92) MMHG</span>
    </div>
  </div>
  <button class="icu-btn-trend" type="button">[DESPLEGAR CURVA DE TENDENCIA 24 HORAS]</button>
</div>
```

```css
.icu-patient-telemetry-pod {
  background: var(--icu-chassis-dark);
  border: 1px solid rgba(255, 255, 255, 0.1);
  padding: 30px 26px;
  max-width: 440px;
  box-shadow: 0 8px 30px rgba(0, 0, 0, 0.8);
  position: relative;
  transition: border-color 0.2s ease;
}

.icu-patient-telemetry-pod:hover {
  border-color: var(--icu-ecg-green);
}

.icu-bed-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  padding-bottom: 10px;
  margin-bottom: 18px;
  font-size: 11px;
}

.icu-bed-id {
  color: #94A3B8;
  font-weight: 700;
}

.icu-rhythm-badge {
  background: rgba(0, 230, 118, 0.12);
  color: var(--icu-ecg-green);
  border: 1px solid var(--icu-ecg-green);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.icu-vitals-grid {
  display: grid;
  grid-template-columns: 1fr 1fr 1.3fr;
  gap: 12px;
  margin-bottom: 22px;
}

.icu-vital-block {
  background: rgba(8, 11, 15, 0.7);
  border-left: 3px solid;
  padding: 8px 12px;
}

.icu-vital-tag {
  display: block;
  font-size: 10px;
  font-weight: 700;
  margin-bottom: 4px;
}

.icu-big-readout {
  font-family: var(--icu-font-digits);
  font-size: 32px;
  font-weight: 700;
  line-height: 1;
}

.icu-vital-unit {
  font-size: 9px;
  color: #64748B;
  display: block;
  margin-top: 4px;
}

.icu-btn-trend {
  width: 100%;
  background: transparent;
  color: #FFFFFF;
  border: 1px solid rgba(255, 255, 255, 0.2);
  padding: 12px;
  font-family: var(--icu-font-telemetry);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.icu-btn-trend:hover {
  background: var(--icu-ecg-green);
  color: #000000;
  border-color: var(--icu-ecg-green);
  box-shadow: 0 0 15px var(--icu-ecg-green);
}
```
