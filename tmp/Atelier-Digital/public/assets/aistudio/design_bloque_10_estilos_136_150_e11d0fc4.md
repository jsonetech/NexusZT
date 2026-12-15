# DESIGN.md — BLOQUE 10: ESTILOS 136 A 150 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 136. BIO-LUMINESCENT DEEP OCEAN FLORA (ABYSSAL BOTANY)
**Subtítulo:** Las Especies Abisales del Fondo Marino: Luciferina Enzimática, Escafandras de Presión y Luz Espectral Azul-Verdosa  
**Categoría:** Biología Marina Profunda / Ecosistemas Hadales / Oceanografía Científica / Astrobiología  
**Productos habituales:** Fichas Taxonómicas de Microorganismos Abisales, Atlas de Bioluminiscencia Bentónica, Informes de Misiones Oceanográficas  
**Combinaciones recomendadas:** Subsea Trench, Deep-Ocean Trench Geology, Dark Mode OLED  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Flora Abisal Bioluminiscente */
  --bio-abyss-black: #02050A;
  --bio-trench-navy: #071224;
  --bio-luciferin-cyan: #00F5D4;
  --bio-spectral-emerald: #00E676;
  --bio-bathypelagic-violet: #7928CA;
  --bio-spore-cream: #E0FBFC;
  --bio-glow-primary: 0 0 25px rgba(0, 245, 212, 0.35);

  /* Tipografía */
  --bio-font-marine: "Space Grotesk", sans-serif;
  --bio-font-specimen: "JetBrains Mono", monospace;
  --bio-font-latin: "Cormorant Garamond", serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.bio-abyssal-chamber {
  background-color: var(--bio-abyss-black);
  color: var(--bio-spore-cream);
  font-family: var(--bio-font-marine);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 8px solid var(--bio-luciferin-cyan);
  border-right: 1px solid rgba(0, 245, 212, 0.2);
  box-shadow: inset 0 0 70px rgba(0, 0, 0, 0.95), 0 20px 50px rgba(2, 5, 10, 0.9);
  background-image: 
    radial-gradient(circle at 80% 20%, rgba(0, 245, 212, 0.08) 0%, transparent 50%),
    radial-gradient(circle at 20% 80%, rgba(121, 40, 202, 0.08) 0%, transparent 60%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bio-specimen-pod">
  <div class="bio-depth-badge">
    <span class="bio-zone-tag">ZONA HADAL // -7,400 METROS</span>
    <span class="bio-wavelength-tag">EMISIÓN: 470 NM [AZUL-VERDE]</span>
  </div>
  <h3 class="bio-organism-name">Pyrocystis Bathyphila var. Profunda</h3>
  <p class="bio-latin-epithet">*Bioluminescentia enzymatica per reactionem luciferini et luciferasis sub pressione 740 barorum excitata.*</p>
  <div class="bio-metrics-grid">
    <div class="bio-metric-box">
      <span class="bio-metric-lbl">INTENSIDAD EMISIÓN</span>
      <strong class="bio-metric-val">1.2 × 10⁹ FOTONES/S</strong>
    </div>
    <div class="bio-metric-box">
      <span class="bio-metric-lbl">ESTÍMULO TÉRMICO</span>
      <strong class="bio-metric-val">+1.8 °C CONSTANTE</strong>
    </div>
  </div>
  <button class="bio-btn-luminesce" type="button">[INDUCIR REACCIÓN ENZIMÁTICA POR FLUJO]</button>
</div>
```

```css
.bio-specimen-pod {
  background: rgba(7, 18, 36, 0.88);
  border: 1px solid rgba(0, 245, 212, 0.3);
  border-left: 4px solid var(--bio-spectral-emerald);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: var(--bio-glow-primary);
  position: relative;
  transition: all 0.25s ease;
}

.bio-specimen-pod:hover {
  border-color: var(--bio-luciferin-cyan);
  box-shadow: 0 0 40px rgba(0, 245, 212, 0.5);
  transform: translateY(-2px);
}

.bio-depth-badge {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(224, 251, 252, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--bio-font-specimen);
  font-size: 11px;
}

.bio-zone-tag {
  color: var(--bio-luciferin-cyan);
  font-weight: 700;
  letter-spacing: 0.05em;
}

.bio-wavelength-tag {
  background: rgba(0, 230, 118, 0.15);
  color: var(--bio-spectral-emerald);
  border: 1px solid var(--bio-spectral-emerald);
  padding: 2px 6px;
  font-size: 10px;
}

.bio-organism-name {
  font-family: var(--bio-font-marine);
  font-size: 22px;
  font-weight: 700;
  color: #FFFFFF;
  margin: 0 0 8px 0;
  letter-spacing: 0.02em;
}

.bio-latin-epithet {
  font-family: var(--bio-font-latin);
  font-size: 14px;
  color: #A0C4D6;
  font-style: italic;
  margin: 0 0 20px 0;
  line-height: 1.4;
}

.bio-metrics-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.bio-metric-box {
  background: rgba(2, 5, 10, 0.7);
  border-left: 2px solid var(--bio-luciferin-cyan);
  padding: 10px 12px;
}

.bio-metric-lbl {
  display: block;
  font-family: var(--bio-font-specimen);
  font-size: 9px;
  color: #7A9CAE;
  margin-bottom: 4px;
}

.bio-metric-val {
  font-family: var(--bio-font-specimen);
  font-size: 13px;
  color: #FFFFFF;
  font-weight: 700;
}

.bio-btn-luminesce {
  width: 100%;
  background: transparent;
  color: var(--bio-luciferin-cyan);
  border: 1px solid var(--bio-luciferin-cyan);
  padding: 12px;
  font-family: var(--bio-font-specimen);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.bio-btn-luminesce:hover {
  background: var(--bio-luciferin-cyan);
  color: var(--bio-abyss-black);
  box-shadow: 0 0 25px var(--bio-luciferin-cyan);
}
```

---

## 137. VINTAGE TELEGRAPH & MORSE WIRE SERVICE (TELETYPE 1910)
**Subtítulo:** Las Redes Transatlánticas de Cobre y Gutapercha: Bobinas de Relé, Perforación en Cinta de Papel y Sonido Galvánico  
**Categoría:** Historia de las Telecomunicaciones / Archivo Telegrafista / Western Union 1910 / Prensa de Alambre  
**Productos habituales:** Fichas de Telegramas de Despacho Diplomático, Catálogos de Aparatos Morse de Latón, Hojas de Télex Histórico  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Data Noir  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Telégrafo Clásico */
  --teleg-tape-yellow: #EBDCB9;
  --teleg-ink-violet: #2D1A38;
  --teleg-brass-lever: #B8860B;
  --teleg-oak-bench: #3A2518;
  --teleg-paper-creased: #F7F1DF;
  --teleg-wire-patina: #4A5D4E;
  --teleg-border-spool: 2px solid var(--teleg-oak-bench);

  /* Tipografía */
  --teleg-font-tape: "Space Mono", "Courier New", monospace;
  --teleg-font-header: "Special Elite", "Courier Prime", monospace;
  --teleg-font-label: "Cinzel", serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.teleg-terminal-folio {
  background-color: var(--teleg-tape-yellow);
  color: var(--teleg-ink-violet);
  font-family: var(--teleg-font-tape);
  padding: 68px 50px;
  max-width: 800px;
  margin: 0 auto;
  border: 10px solid var(--teleg-oak-bench);
  outline: 2px dashed var(--teleg-brass-lever);
  outline-offset: -8px;
  box-shadow: 0 18px 45px rgba(58, 37, 24, 0.2);
  background-image: 
    linear-gradient(rgba(184, 134, 11, 0.05) 1px, transparent 1px),
    linear-gradient(90deg, rgba(184, 134, 11, 0.05) 1px, transparent 1px);
  background-size: 20px 20px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="teleg-dispatch-strip">
  <div class="teleg-cable-header">
    <span class="teleg-cable-id">CABLE ATLÁNTICO NO. 4 // VALENTIA — HEART'S CONTENT</span>
    <span class="teleg-wpm-pill">28 PALABRAS/MIN</span>
  </div>
  <div class="teleg-morse-code">--- .--. . .-. .- - .. --- -. / ... - --- .--.</div>
  <h3 class="teleg-headline">DESPACHO URGENTE: TRATADO DE PAZ FIRMADO</h3>
  <p class="teleg-message-body">TRANSMISIÓN POR CABLE SUBMARINO COMPLETADA SIN PÉRDIDA DE SEÑAL GALVÁNICA. RELEVO CONDENSADOR VERIFICADO STOP.</p>
  <button class="teleg-btn-sounder" type="button">ACCIONAR MANIPULADOR MORSE DE LATÓN</button>
</div>
```

```css
.teleg-dispatch-strip {
  background: var(--teleg-paper-creased);
  border: 2px solid var(--teleg-oak-bench);
  border-top: 6px solid var(--teleg-brass-lever);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--teleg-oak-bench);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.teleg-dispatch-strip:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--teleg-brass-lever);
}

.teleg-cable-header {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(45, 26, 56, 0.3);
  padding-bottom: 10px;
  margin-bottom: 12px;
  font-size: 10px;
}

.teleg-cable-id {
  color: var(--teleg-brass-lever);
  font-weight: 700;
}

.teleg-wpm-pill {
  background: rgba(184, 134, 11, 0.15);
  color: var(--teleg-oak-bench);
  padding: 2px 6px;
  font-weight: 700;
}

.teleg-morse-code {
  font-family: var(--teleg-font-tape);
  font-size: 12px;
  letter-spacing: 0.16em;
  color: var(--teleg-brass-lever);
  margin-bottom: 12px;
}

.teleg-headline {
  font-family: var(--teleg-font-header);
  font-size: 20px;
  color: var(--teleg-ink-violet);
  margin: 0 0 14px 0;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.teleg-message-body {
  font-size: 13px;
  line-height: 1.6;
  color: #4A3525;
  margin-bottom: 24px;
}

.teleg-btn-sounder {
  width: 100%;
  background: var(--teleg-oak-bench);
  color: var(--teleg-tape-yellow);
  border: 1px solid var(--teleg-brass-lever);
  padding: 12px;
  font-family: var(--teleg-font-header);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.teleg-btn-sounder:hover {
  background: var(--teleg-brass-lever);
  color: #000000;
}
```

---

## 138. HIGH-ALTITUDE GLACIOLOGY & ICE CORE DRILLING (VOSTOK DRILL)
**Subtítulo:** Las Burbujas de Atmósfera Fósil de 800,000 Años: Testigos de Hielo Polar, Isótopos de Oxígeno Delta-18 y Taladros Térmicos  
**Categoría:** Paleoclimatología / Glaciología Antártica / Misiones Polares Científicas / Hielo Fósil  
**Productos habituales:** Fichas de Testigos de Hielo Domo C / Vostok, Gráficos de Concentración Preindustrial de CO₂, Mapas Estratigráficos Glaciares  
**Combinaciones recomendadas:** Polar Icebreaker, Seed Bank Botanical, Scientific Precision  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,600 – $4,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Glaciología Polar */
  --ice-abyss-blue: #08111E;
  --ice-core-crystal: #E8F4F8;
  --ice-bubble-cyan: #00E5FF;
  --ice-thermal-red: #FF3D00;
  --ice-permafrost-slate: #1F2E40;
  --ice-subglacial-water: #0D47A1;
  --ice-border-frost: 1px solid rgba(0, 229, 255, 0.3);

  /* Tipografía */
  --ice-font-metric: "Share Tech Mono", monospace;
  --ice-font-title: "Barlow Condensed", sans-serif;
  --ice-font-copy: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.ice-core-logging-deck {
  background-color: var(--ice-abyss-blue);
  color: var(--ice-core-crystal);
  font-family: var(--ice-font-copy);
  padding: 64px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--ice-bubble-cyan);
  box-shadow: inset 0 0 60px rgba(0, 229, 255, 0.08);
  background-image: 
    linear-gradient(180deg, rgba(0, 229, 255, 0.04) 1px, transparent 1px);
  background-size: 100% 24px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="ice-specimen-pod">
  <div class="ice-horizon-meta">
    <span class="ice-core-id">TESTIGO // DOMO C #DC-3204</span>
    <span class="ice-age-badge">EDAD: 420,000 BP [INTERGLACIAR]</span>
  </div>
  <h4 class="ice-depth-title">Profundidad de Perforación: 3,204.6 Metros</h4>
  <p class="ice-archive-notes">Células de gas encapsulado que conservan la composición atmosférica del Periodo Cuaternario con relación isotópica δ¹⁸O de -54.2‰.</p>
  <div class="ice-readouts-cluster">
    <div class="ice-stat-unit">
      <span class="ice-stat-lbl">CONCENTRACIÓN CO₂ FÓSIL</span>
      <strong class="ice-stat-val">182 PPM</strong>
    </div>
    <div class="ice-stat-unit">
      <span class="ice-stat-lbl">TEMPERATURA TESTIGO</span>
      <strong class="ice-stat-val">-52.8 °C</strong>
    </div>
  </div>
  <button class="ice-btn-spectrometry" type="button">[ANALIZAR BURBUJAS MEDIANTE ESPECTROMETRÍA LÁSER]</button>
</div>
```

```css
.ice-specimen-pod {
  background: var(--ice-permafrost-slate);
  border: 1px solid var(--ice-bubble-cyan);
  border-left: 4px solid var(--ice-bubble-cyan);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 229, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.ice-specimen-pod:hover {
  border-color: #FFFFFF;
  box-shadow: 0 0 45px rgba(0, 229, 255, 0.3);
  transform: translateY(-2px);
}

.ice-horizon-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(232, 244, 248, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--ice-font-metric);
  font-size: 11px;
}

.ice-core-id {
  color: var(--ice-bubble-cyan);
  font-weight: 700;
}

.ice-age-badge {
  background: rgba(0, 229, 255, 0.12);
  color: #FFFFFF;
  border: 1px solid var(--ice-bubble-cyan);
  padding: 2px 6px;
  font-size: 10px;
}

.ice-depth-title {
  font-family: var(--ice-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.ice-archive-notes {
  font-size: 13px;
  line-height: 1.6;
  color: #B0C8D8;
  margin-bottom: 22px;
}

.ice-readouts-cluster {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.ice-stat-unit {
  background: rgba(8, 17, 30, 0.7);
  border-left: 2px solid var(--ice-bubble-cyan);
  padding: 8px 12px;
}

.ice-stat-lbl {
  display: block;
  font-family: var(--ice-font-metric);
  font-size: 9px;
  color: #7A96A8;
  margin-bottom: 4px;
}

.ice-stat-val {
  font-family: var(--ice-font-metric);
  font-size: 14px;
  color: #FFFFFF;
}

.ice-btn-spectrometry {
  width: 100%;
  background: transparent;
  color: var(--ice-bubble-cyan);
  border: 1px solid var(--ice-bubble-cyan);
  padding: 12px;
  font-family: var(--ice-font-metric);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.ice-btn-spectrometry:hover {
  background: var(--ice-bubble-cyan);
  color: var(--ice-abyss-blue);
  box-shadow: 0 0 20px var(--ice-bubble-cyan);
}
```

---

## 139. TRADITIONAL COPPER BOILER BREWHOUSE (PILSNER CELLAR)
**Subtítulo:** Las Cubas de Decocción Triple de 1842: Cobre Martillado a Mano, Malta de Cebada Morava, Lúpulo Saaz y Fermentación Lenta  
**Categoría:** Cervecería Tradicional / Patrimonio Cervecero de Bohemia / Alta Fermentación / Cobre Pulido  
**Productos habituales:** Fichas de Elaboración de Lotes Vintage, Certificados de Decocción Tradicional, Cartas de Bodegas de Lagering  
**Combinaciones recomendadas:** Artisanal Distillery, Vintage Automotive Gauges, Heritage Serif  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Sala de Cocción de Cobre */
  --brew-copper-polished: #C36A36;
  --brew-copper-dark: #6E3516;
  --brew-malt-gold: #E5A823;
  --brew-wort-amber: #A85A14;
  --brew-cellar-stone: #242220;
  --brew-foam-cream: #FAF5E8;
  --brew-border-rivet: 2px solid var(--brew-copper-polished);

  /* Tipografía */
  --brew-font-title: "Cinzel", "Baskerville", serif;
  --brew-font-data: "Space Mono", monospace;
  --brew-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.brew-mash-tun-deck {
  background-color: var(--brew-cellar-stone);
  color: var(--brew-foam-cream);
  font-family: var(--brew-font-body);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border: 4px solid var(--brew-copper-polished);
  outline: 2px solid var(--brew-malt-gold);
  outline-offset: -10px;
  box-shadow: 0 16px 45px rgba(36, 34, 32, 0.8);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="brew-copper-kettle-card">
  <div class="brew-decoction-badge">✦ PLZEŇ // COCCIÓN TRIPLE AD 1842 ✦</div>
  <h3 class="brew-kettle-heading">Paila de Hervor en Cobre Nativos No. 2</h3>
  <p class="brew-kettle-notes">Decocción triple sobre fuego directo con adición escalonada de flor entera de lúpulo Saaz (Žatec) y maceración en agua blanda artesiana.</p>
  <div class="brew-gravity-stats">
    <div>DENSIDAD ORIGINAL: <strong>12.0° PLATÓN [1.048]</strong></div>
    <div>AMARGOR ESTIMADO: <strong>38 IBU SAZIANOS</strong></div>
  </div>
  <button class="brew-btn-valve" type="button">ABRIR VÁLVULA DE CLARIFICACIÓN DE MOSTO</button>
</div>
```

```css
.brew-copper-kettle-card {
  background: #1B1816;
  border: 1px solid var(--brew-copper-polished);
  border-top: 5px solid var(--brew-malt-gold);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--brew-copper-dark);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.brew-copper-kettle-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--brew-copper-polished);
}

.brew-decoction-badge {
  font-family: var(--brew-font-data);
  font-size: 11px;
  letter-spacing: 0.16em;
  color: var(--brew-malt-gold);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.brew-kettle-heading {
  font-family: var(--brew-font-title);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.brew-kettle-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #D2C4B8;
  margin-bottom: 24px;
  text-align: justify;
}

.brew-gravity-stats {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--brew-font-data);
  font-size: 11px;
  color: #A69282;
  border-top: 1px dashed rgba(195, 106, 54, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.brew-gravity-stats strong {
  color: var(--brew-malt-gold);
}

.brew-btn-valve {
  width: 100%;
  background: var(--brew-copper-polished);
  color: #FFFFFF;
  border: none;
  padding: 12px;
  font-family: var(--brew-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.brew-btn-valve:hover {
  background: var(--brew-malt-gold);
  color: #000000;
}
```

---

## 140. ARCHAEOLOGICAL CONSERVATION LAB (XRF PIGMENT SCAN)
**Subtítulo:** El Diagnóstico No Destructivo del Patrimonio: Fluorescencia de Rayos X, Fotografía Multiespectral y Micro-Estratigrafía  
**Categoría:** Conservación de Museos / Diagnóstico del Arte / Arqueometría / Restauración Patrimonial  
**Productos habituales:** Informes Técnicos de Autenticación de Cuadros, Fichas de Pigmentos Históricos (Lapislázuli / Malaquita), Dossiers de Estado  
**Combinaciones recomendadas:** Heritage Serif, Traditional Copper Intaglio, Scientific Precision  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,500 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Laboratorio de Restauración */
  --xrf-easel-dark: #121417;
  --xrf-detector-slate: #1C2228;
  --xrf-beam-violet: #8A2BE2;
  --xrf-signal-cyan: #00E5FF;
  --xrf-gold-leaf: #D4AF37;
  --xrf-canvas-linen: #EFE8DA;
  --xrf-border-rig: 1px solid rgba(0, 229, 255, 0.25);

  /* Tipografía */
  --xrf-font-spectro: "JetBrains Mono", monospace;
  --xrf-font-master: "Cinzel", serif;
  --xrf-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.xrf-scanning-chamber {
  background-color: var(--xrf-easel-dark);
  color: var(--xrf-canvas-linen);
  font-family: var(--xrf-font-notes);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--xrf-signal-cyan);
  box-shadow: inset 0 0 60px rgba(0, 0, 0, 0.9);
  background-image: 
    linear-gradient(90deg, rgba(0, 229, 255, 0.04) 1px, transparent 1px),
    linear-gradient(rgba(138, 43, 226, 0.04) 1px, transparent 1px);
  background-size: 28px 28px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="xrf-elemental-card">
  <div class="xrf-analysis-header">
    <span class="xrf-sample-id">MUESTRA // RETABLO FLAMENCO P-44</span>
    <span class="xrf-technique-pill">MÉTODO: ED-XRF 40 KV</span>
  </div>
  <h4 class="xrf-pigment-title">Detección de Azul Ultramar Natural</h4>
  <div class="xrf-peaks-grid">
    <div class="xrf-peak-unit">
      <span class="xrf-peak-tag">ELEMENTO GUÍA DETECTADO</span>
      <strong class="xrf-peak-val">Azufre (S) + Silicio (Si)</strong>
    </div>
    <div class="xrf-peak-unit">
      <span class="xrf-peak-tag">DIAGNÓSTICO MATERIAL</span>
      <strong class="xrf-peak-val">Lapis Lazuli Afgano</strong>
    </div>
  </div>
  <button class="xrf-btn-scan" type="button">[DESPLEGAR ESPECTROGRAFÍA MULTICANAL Kα]</button>
</div>
```

```css
.xrf-elemental-card {
  background: var(--xrf-detector-slate);
  border: 1px solid var(--xrf-signal-cyan);
  border-left: 4px solid var(--xrf-beam-violet);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 30px rgba(138, 43, 226, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.xrf-elemental-card:hover {
  border-color: var(--xrf-signal-cyan);
  box-shadow: 0 0 40px rgba(0, 229, 255, 0.25);
  transform: translateY(-2px);
}

.xrf-analysis-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(239, 232, 218, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--xrf-font-spectro);
  font-size: 11px;
}

.xrf-sample-id {
  color: var(--xrf-gold-leaf);
  font-weight: 700;
}

.xrf-technique-pill {
  background: rgba(0, 229, 255, 0.12);
  color: var(--xrf-signal-cyan);
  border: 1px solid var(--xrf-signal-cyan);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.xrf-pigment-title {
  font-family: var(--xrf-font-master);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.xrf-peaks-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.xrf-peak-unit {
  background: rgba(18, 20, 23, 0.7);
  border-left: 2px solid var(--xrf-signal-cyan);
  padding: 8px 12px;
}

.xrf-peak-tag {
  display: block;
  font-family: var(--xrf-font-spectro);
  font-size: 9px;
  color: #8C99A8;
  margin-bottom: 4px;
}

.xrf-peak-val {
  font-family: var(--xrf-font-spectro);
  font-size: 13px;
  color: #FFFFFF;
}

.xrf-btn-scan {
  width: 100%;
  background: transparent;
  color: var(--xrf-signal-cyan);
  border: 1px solid var(--xrf-signal-cyan);
  padding: 12px;
  font-family: var(--xrf-font-spectro);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.xrf-btn-scan:hover {
  background: var(--xrf-signal-cyan);
  color: var(--xrf-easel-dark);
  box-shadow: 0 0 20px var(--xrf-signal-cyan);
}
```

---

## 141. HIGH-SPEED RAILWAY PANTOGRAPH (350 KM/H CATENARY)
**Subtítulo:** La Captación de Corriente a Alta Velocidad: Frotadores de Grafito Puro, Tensión de Catenaria a 25 kV y Arco Eléctrico  
**Categoría:** Ingeniería Ferroviaria / Alta Velocidad Shinkansen & TGV / Infraestructura Electrificada / Metrología Dinámica  
**Productos habituales:** Fichas de Interacción Pantógrafo-Catenaria, Informes de Desgaste de Hilo de Contacto, Manuales de Subestaciones 25kV  
**Combinaciones recomendadas:** Tactical Mil-Spec, Aerospace HUD, Tech-Noir  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Pantógrafo de Alta Velocidad */
  --rail-carbon-strip: #15181C;
  --rail-copper-dropper: #C86432;
  --rail-spark-electric: #00E5FF;
  --rail-velocity-yellow: #FFD600;
  --rail-steel-chassis: #DCE2E6;
  --rail-warning-red: #D50000;
  --rail-border-gauge: 2px solid var(--rail-carbon-strip);

  /* Tipografía */
  --rail-font-speed: "Share Tech Mono", monospace;
  --rail-font-header: "Barlow Condensed", sans-serif;
  --rail-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.rail-catenary-deck {
  background-color: var(--rail-carbon-strip);
  color: var(--rail-steel-chassis);
  font-family: var(--rail-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--rail-velocity-yellow);
  box-shadow: 0 16px 45px rgba(21, 24, 28, 0.85);
  background-image: 
    linear-gradient(90deg, rgba(0, 229, 255, 0.05) 1px, transparent 1px);
  background-size: 32px 100%;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="rail-pantograph-card">
  <div class="rail-velocity-banner">
    <span class="rail-trainset-id">TREN SERIE // SHINKANSEN N700S</span>
    <span class="rail-speed-badge">320 KM/H CRUCERO</span>
  </div>
  <h4 class="rail-collector-title">Frotador de Grafito Metalizado #01</h4>
  <div class="rail-dynamics-grid">
    <div class="rail-stat-tile">
      <span class="rail-stat-lbl">FUERZA DE CONTACTO MEDIA</span>
      <strong class="rail-stat-num">120 N (±15 N)</strong>
    </div>
    <div class="rail-stat-tile">
      <span class="rail-stat-lbl">TENSIÓN DE LÍNEA</span>
      <strong class="rail-stat-num">25,000 V AC 50 HZ</strong>
    </div>
  </div>
  <button class="rail-btn-inspect" type="button">[AUDITAR DESGASTE DINÁMICO POR LÁSER ÓPTICO]</button>
</div>
```

```css
.rail-pantograph-card {
  background: #1C2026;
  border: 1px solid rgba(200, 100, 50, 0.4);
  border-left: 4px solid var(--rail-velocity-yellow);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.7);
  position: relative;
  transition: all 0.2s ease;
}

.rail-pantograph-card:hover {
  border-color: var(--rail-spark-electric);
  box-shadow: 0 0 35px rgba(0, 229, 255, 0.25);
  transform: translateY(-2px);
}

.rail-velocity-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(220, 226, 230, 0.25);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--rail-font-speed);
  font-size: 11px;
}

.rail-trainset-id {
  color: var(--rail-velocity-yellow);
  font-weight: 700;
}

.rail-speed-badge {
  background: rgba(255, 214, 0, 0.15);
  color: var(--rail-velocity-yellow);
  border: 1px solid var(--rail-velocity-yellow);
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
}

.rail-collector-title {
  font-family: var(--rail-font-header);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.rail-dynamics-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.rail-stat-tile {
  background: rgba(21, 24, 28, 0.7);
  border-left: 2px solid var(--rail-copper-dropper);
  padding: 8px 12px;
}

.rail-stat-lbl {
  display: block;
  font-family: var(--rail-font-speed);
  font-size: 9px;
  color: #8C99A8;
  margin-bottom: 4px;
}

.rail-stat-num {
  font-family: var(--rail-font-speed);
  font-size: 13px;
  color: #FFFFFF;
}

.rail-btn-inspect {
  width: 100%;
  background: transparent;
  color: var(--rail-spark-electric);
  border: 1px solid var(--rail-spark-electric);
  padding: 12px;
  font-family: var(--rail-font-speed);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.rail-btn-inspect:hover {
  background: var(--rail-spark-electric);
  color: #000000;
  box-shadow: 0 0 20px var(--rail-spark-electric);
}
```

---

## 142. DEEP-CAVE SPELEOLOGY (UNDERGROUND CHASM)
**Subtítulo:** Las Grandes Galerías Kársticas a Cero Luz Natural: Espeleotemas de Calcita, Lámparas de Carburo y Pozos Abismales  
**Categoría:** Espeleología Científica / Geología Kárstica / Exploración Subterránea Extrema / Topografía de Cavidades  
**Productos habituales:** Fichas de Cavidades Verticales (>1,000m), Perfiles Topográficos Speleo de Cavernas, Informes de Mapeo LiDAR Subterráneo  
**Combinaciones recomendadas:** Topographic, Deep-Ocean Trench Geology, Tactical Mil-Spec  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Espeleología Kárstica */
  --cave-void-black: #080706;
  --cave-calcite-ochre: #C4A265;
  --cave-carbide-flame: #FFA000;
  --cave-dripstone-white: #EDE5D8;
  --cave-limestone-dusk: #2B2620;
  --cave-border-strata: 2px solid var(--cave-calcite-ochre);

  /* Tipografía */
  --cave-font-topo: "Space Mono", monospace;
  --cave-font-heading: "Barlow Condensed", sans-serif;
  --cave-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.cave-expedition-log {
  background-color: var(--cave-void-black);
  color: var(--cave-dripstone-white);
  font-family: var(--cave-font-notes);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 14px solid var(--cave-calcite-ochre);
  box-shadow: 0 20px 50px rgba(8, 7, 6, 0.95);
  background-image: 
    radial-gradient(circle at 75% 25%, rgba(255, 160, 0, 0.05) 0%, transparent 60%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cave-descent-card">
  <div class="cave-survey-meta">
    <span class="cave-chasm-id">SIMA // VÉRTIGO -1,180M</span>
    <span class="cave-air-purity">CO₂ AMBIENTE: 0.08% [SEGURO]</span>
  </div>
  <h3 class="cave-chasm-title">Pozo de los Ecos // Cota Vertical P-240</h3>
  <p class="cave-descent-notes">Tirada directa en cuerda simple de 240 metros con desviador natural sobre cornisa de calcita pura y anclajes químicos dobles.</p>
  <div class="cave-rigging-specs">
    <div>CUERDA: <strong>Semiestática Tipo A 10.5mm</strong></div>
    <div>TEMPERATURA POZO: <strong>+4.5 °C CONSTANTE</strong></div>
  </div>
  <button class="cave-btn-rig" type="button">DESPLEGAR POLIGONAL DE TOPOGRAFÍA 3D</button>
</div>
```

```css
.cave-descent-card {
  background: var(--cave-limestone-dusk);
  border: 1px solid var(--cave-calcite-ochre);
  border-left: 4px solid var(--cave-carbide-flame);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.8);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.cave-descent-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--cave-carbide-flame);
}

.cave-survey-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(196, 162, 101, 0.3);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--cave-font-topo);
  font-size: 11px;
}

.cave-chasm-id {
  color: var(--cave-carbide-flame);
  font-weight: 700;
}

.cave-air-purity {
  background: rgba(255, 160, 0, 0.15);
  color: var(--cave-calcite-ochre);
  padding: 2px 6px;
  font-size: 10px;
}

.cave-chasm-title {
  font-family: var(--cave-font-heading);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.cave-descent-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #C0B4A4;
  margin-bottom: 24px;
}

.cave-rigging-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--cave-font-topo);
  font-size: 11px;
  color: #8C8074;
  border-top: 1px dashed rgba(196, 162, 101, 0.25);
  padding-top: 12px;
  margin-bottom: 24px;
}

.cave-rigging-specs strong {
  color: var(--cave-calcite-ochre);
}

.cave-btn-rig {
  width: 100%;
  background: var(--cave-calcite-ochre);
  color: var(--cave-void-black);
  border: none;
  padding: 12px;
  font-family: var(--cave-font-heading);
  font-size: 12px;
  font-weight: 900;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.cave-btn-rig:hover {
  background: var(--cave-carbide-flame);
  color: #000000;
}
```

---

## 143. VINTAGE OFFSET PRINTING PRESS (HEIDELBERG CYLINDER)
**Subtítulo:** Las Asperezas del Plomo y la Tinta Grasa en Cilindro Rápido: Prensa Heidelberg KSB, Registro Cruzado y Polvo Antimaculador  
**Categoría:** Imprenta Tradicional / Tipografía Industrial / Talleres Gráficos / Ediciones de Lujo  
**Productos habituales:** Fichas de Calibración de Tiradas Offset, Certificados de Registro Cuatricromía, Cuadernos de Taller Gráfico  
**Combinaciones recomendadas:** Vintage Typographic Poster, Riso Print, Swiss Style  
**Dificultad técnica:** Media | **Precio de referencia:** $1,200 – $3,000  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Taller Offset Heidelberg */
  --press-cast-iron: #181A1D;
  --press-cyan-ink: #00A3E0;
  --press-magenta-ink: #E4007C;
  --press-yellow-ink: #FFDD00;
  --press-key-black: #0A0B0D;
  --press-paper-cotton: #F9F7F2;
  --press-border-line: 2px solid var(--press-cast-iron);

  /* Tipografía */
  --press-font-cmyk: "Space Mono", monospace;
  --press-font-title: "Barlow Condensed", sans-serif;
  --press-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.press-workshop-stage {
  background-color: var(--press-paper-cotton);
  color: var(--press-cast-iron);
  font-family: var(--press-font-body);
  padding: 68px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 12px solid var(--press-cast-iron);
  outline: 2px solid var(--press-cyan-ink);
  outline-offset: -8px;
  box-shadow: 0 16px 40px rgba(24, 26, 29, 0.18);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="press-cylinder-card">
  <div class="press-cmyk-strip">
    <span class="press-registration-target">✦ REGISTRO CRUCIFORME 0.05 MM ✦</span>
    <div class="press-dots">
      <span style="background: var(--press-cyan-ink)"></span>
      <span style="background: var(--press-magenta-ink)"></span>
      <span style="background: var(--press-yellow-ink)"></span>
      <span style="background: var(--press-key-black)"></span>
    </div>
  </div>
  <h3 class="press-machine-title">Prensa Cilíndrica Heidelberg KSB (52×72)</h3>
  <p class="press-machine-notes">Alimentador automático de pliegos con entintado piramidal de cuatro rodillos distribuidores y secado con talco de almidón micronizado.</p>
  <div class="press-speed-metrics">
    <div>VELOCIDAD DE TIRADA: <strong>4,200 PLIEGOS/HORA</strong></div>
    <div>GRAMAJE SOPORTE: <strong>Fedrigoni Materica 360g</strong></div>
  </div>
  <button class="press-btn-pull" type="button">EXTRAER PLIEGO DE CONTROL DENSITOMÉTRICO</button>
</div>
```

```css
.press-cylinder-card {
  background: #FFFFFF;
  border: 2px solid var(--press-cast-iron);
  border-top: 6px solid var(--press-magenta-ink);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--press-cast-iron);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.press-cylinder-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--press-cyan-ink);
}

.press-cmyk-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(24, 26, 29, 0.25);
  padding-bottom: 10px;
  margin-bottom: 14px;
}

.press-registration-target {
  font-family: var(--press-font-cmyk);
  font-size: 10px;
  color: var(--press-cast-iron);
  font-weight: 700;
  letter-spacing: 0.1em;
}

.press-dots {
  display: flex;
  gap: 4px;
}

.press-dots span {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  display: inline-block;
}

.press-machine-title {
  font-family: var(--press-font-title);
  font-size: 24px;
  color: var(--press-cast-iron);
  margin: 0 0 14px 0;
  text-transform: uppercase;
  letter-spacing: 0.02em;
}

.press-machine-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #4C4E52;
  margin-bottom: 24px;
}

.press-speed-metrics {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--press-font-cmyk);
  font-size: 11px;
  color: #6C7075;
  border-top: 1px dashed rgba(24, 26, 29, 0.2);
  padding-top: 12px;
  margin-bottom: 24px;
}

.press-speed-metrics strong {
  color: var(--press-cast-iron);
}

.press-btn-pull {
  width: 100%;
  background: var(--press-cast-iron);
  color: var(--press-paper-cotton);
  border: none;
  padding: 12px;
  font-family: var(--press-font-title);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.press-btn-pull:hover {
  background: var(--press-magenta-ink);
  color: #FFFFFF;
}
```

---

## 144. SPACE HABITATION MODULE ARCHITECTURE (LUNAR GATEWAY)
**Subtítulo:** Las Células Rígidas Inflables de Espacio Profundo: Blindaje de Kevlar Multicapa, Escotillas CBM y Radiadores de Amoníaco  
**Categoría:** Arquitectura Espacial / Misiones Lunares / Estaciones Orbitales / Ingeniería de Habitabilidad  
**Productos habituales:** Fichas de Módulos Habitacionales LOP-G, Planos de Bahías de Esclusa Espacial, Manuales de Soporte Ambiental ECLSS  
**Combinaciones recomendadas:** Space Exploration Suit, Aerospace HUD, Quantum Interface  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Módulo Habitacional Espacial */
  --hab-outer-void: #05070A;
  --hab-mylar-gold: #FFD54F;
  --hab-hull-titanium: #E1E7EC;
  --hab-docking-cyan: #00F0FF;
  --hab-press-green: #00E676;
  --hab-bulkhead-gray: #202731;
  --hab-border-seal: 1px solid rgba(0, 240, 255, 0.3);

  /* Tipografía */
  --hab-font-telemetry: "Share Tech Mono", monospace;
  --hab-font-title: "Space Grotesk", sans-serif;
  --hab-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.hab-module-deck {
  background-color: var(--hab-outer-void);
  color: var(--hab-hull-titanium);
  font-family: var(--hab-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--hab-docking-cyan);
  box-shadow: inset 0 0 60px rgba(0, 240, 255, 0.08);
  background-image: 
    radial-gradient(circle at 50% 15%, rgba(0, 240, 255, 0.08) 0%, transparent 60%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="hab-airlock-card">
  <div class="hab-telemetry-banner">
    <span class="hab-module-code">MÓDULO // HALO-HABITAT SECTOR 02</span>
    <span class="hab-status-pill">PRESIÓN: 101.3 KPA [1.0 ATM]</span>
  </div>
  <h4 class="hab-bay-title">Bahía de Acoplamiento Pasivo CBM-04</h4>
  <div class="hab-life-support-grid">
    <div class="hab-stat-cell">
      <span class="hab-stat-lbl">VOLUMEN HABITABLE</span>
      <strong class="hab-stat-val">125 M³ ÚTILES</strong>
    </div>
    <div class="hab-stat-cell">
      <span class="hab-stat-lbl">BLINDAJE RADIACIÓN GCR</span>
      <strong class="hab-stat-val">Kevlar + Nextel 80mm</strong>
    </div>
  </div>
  <button class="hab-btn-depress" type="button">[INICIAR CICLO DE IGUALACIÓN DE ESCLUSA]</button>
</div>
```

```css
.hab-airlock-card {
  background: var(--hab-bulkhead-gray);
  border: 1px solid var(--hab-docking-cyan);
  border-left: 4px solid var(--hab-mylar-gold);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 240, 255, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.hab-airlock-card:hover {
  border-color: var(--hab-mylar-gold);
  box-shadow: 0 0 45px rgba(255, 213, 79, 0.25);
  transform: translateY(-2px);
}

.hab-telemetry-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(225, 231, 236, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--hab-font-telemetry);
  font-size: 11px;
}

.hab-module-code {
  color: var(--hab-mylar-gold);
  font-weight: 700;
}

.hab-status-pill {
  background: rgba(0, 230, 118, 0.15);
  color: var(--hab-press-green);
  border: 1px solid var(--hab-press-green);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.hab-bay-title {
  font-family: var(--hab-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.hab-life-support-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.hab-stat-cell {
  background: rgba(5, 7, 10, 0.7);
  border-left: 2px solid var(--hab-docking-cyan);
  padding: 8px 12px;
}

.hab-stat-lbl {
  display: block;
  font-family: var(--hab-font-telemetry);
  font-size: 9px;
  color: #8C9CAE;
  margin-bottom: 4px;
}

.hab-stat-val {
  font-family: var(--hab-font-telemetry);
  font-size: 13px;
  color: #FFFFFF;
}

.hab-btn-depress {
  width: 100%;
  background: transparent;
  color: var(--hab-docking-cyan);
  border: 1px solid var(--hab-docking-cyan);
  padding: 12px;
  font-family: var(--hab-font-telemetry);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.hab-btn-depress:hover {
  background: var(--hab-docking-cyan);
  color: var(--hab-outer-void);
  box-shadow: 0 0 20px var(--hab-docking-cyan);
}
```

---

## 145. ANCIENT MARBLE INLAY ATELIER (PIETRA DURA COMMESSO)
**Subtítulo:** Las Taraceas Florentinas de Piedras Semipreciosas: Jaspe Rojo, Lapislázuli, Porfirio Verde y Corte con Hilo de Cobre  
**Categoría:** Bellas Artes Monumentales / Alta Artesanía de la Toscana / Opificio delle Pietre Dure / Renacimiento Tardío  
**Productos habituales:** Fichas de Mesas Florentinas de Commesso, Catálogos de Yacimientos de Mármoles Históricos, Libros de Restauración Ducal  
**Combinaciones recomendadas:** Medici Florentine Renaissance, Mineral & Crystalline, Heritage Serif  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Commesso Fiorentino */
  --pietra-black-belgian: #0D0E10;
  --pietra-lapis-deep: #16325C;
  --pietra-jasper-red: #8B2518;
  --pietra-gilding-brass: #C5A059;
  --pietra-porphyry-green: #2D4A3E;
  --pietra-marble-carrara: #F4EFEB;
  --pietra-border-joint: 2px solid var(--pietra-gilding-brass);

  /* Tipografía */
  --pietra-font-title: "Cinzel", "Trajan Pro", serif;
  --pietra-font-latin: "Cormorant Garamond", serif;
  --pietra-font-notes: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.pietra-workshop-stage {
  background-color: var(--pietra-black-belgian);
  color: var(--pietra-marble-carrara);
  font-family: var(--pietra-font-latin);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 12px solid var(--pietra-gilding-brass);
  box-shadow: 0 20px 50px rgba(13, 14, 16, 0.95);
  background-image: 
    radial-gradient(circle at center, rgba(197, 160, 89, 0.08) 0%, transparent 70%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="pietra-inlay-card">
  <div class="pietra-opificio-header">✦ OPIFICIO DELLE PIETRE DURE // FIRENZE ✦</div>
  <h3 class="pietra-artwork-title">Panel de Flores y Pájaros en Lapislázuli</h3>
  <p class="pietra-technique-notes">Ensamblaje manual de 420 piezas de jaspe de Sicilia, ágata de Bohemia y lapislázuli talladas con arco de castaño e hilo de alambre dulce sin juntas visibles.</p>
  <div class="pietra-materials-grid">
    <div>BASE MONOLÍTICA: <strong>Mármol Negro de Bélgica</strong></div>
    <div>AJUSTE MECÁNICO: <strong>Precisión de 0.02 mm</strong></div>
  </div>
  <button class="pietra-btn-inspect" type="button">CONTEMPLAR EMPALMES AL MICROSCOPIO</button>
</div>
```

```css
.pietra-inlay-card {
  background: #15171B;
  border: 1px solid var(--pietra-gilding-brass);
  border-top: 5px solid var(--pietra-jasper-red);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px rgba(0, 0, 0, 0.9);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.pietra-inlay-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--pietra-gilding-brass);
}

.pietra-opificio-header {
  font-family: var(--pietra-font-title);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--pietra-gilding-brass);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.pietra-artwork-title {
  font-family: var(--pietra-font-title);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.pietra-technique-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #D2C8BC;
  margin-bottom: 24px;
  text-align: justify;
}

.pietra-materials-grid {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--pietra-font-notes);
  font-size: 11px;
  color: #A0988E;
  border-top: 1px dashed rgba(197, 160, 89, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.pietra-materials-grid strong {
  color: var(--pietra-gilding-brass);
}

.pietra-btn-inspect {
  width: 100%;
  background: var(--pietra-gilding-brass);
  color: #000000;
  border: none;
  padding: 12px;
  font-family: var(--pietra-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.pietra-btn-inspect:hover {
  background: #FFFFFF;
  color: var(--pietra-black-belgian);
}
```

---

## 146. VOLUMETRIC ACOUSTIC LEVITATION (ULTRASONIC TRAP)
**Subtítulo:** Las Ondas Estacionarias a 40 kHz: Nodos de Presión Acústica, Transductores Piezocerámicos y Suspensión de Micro-Materia  
**Categoría:** Física Acústica / Manipulación Sin Contacto / Nanotecnología / Laboratorios de Microgravedad  
**Productos habituales:** Fichas de Trampas Acústicas por Ultrasonidos, Protocolos de Síntesis Farmacéutica Levitable, Manuales de Transductores  
**Combinaciones recomendadas:** Quantum Optics Lab, Scientific Precision, Particle Accelerator Vacuum  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Levitación Acústica */
  --lev-void-slate: #080A0E;
  --lev-ultrasound-cyan: #00E5FF;
  --lev-acoustic-amber: #FFB300;
  --lev-node-violet: #B388FF;
  --lev-particle-white: #FFFFFF;
  --lev-transducer-grid: rgba(0, 229, 255, 0.15);

  /* Tipografía */
  --lev-font-freq: "Share Tech Mono", monospace;
  --lev-font-title: "Space Grotesk", sans-serif;
  --lev-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.lev-acoustic-chamber {
  background-color: var(--lev-void-slate);
  color: var(--lev-particle-white);
  font-family: var(--lev-font-freq);
  padding: 60px 44px;
  border: 1px solid var(--lev-ultrasound-cyan);
  box-shadow: inset 0 0 60px rgba(0, 229, 255, 0.08);
  background-image: 
    repeating-linear-gradient(180deg, rgba(0, 229, 255, 0.05) 0, rgba(0, 229, 255, 0.05) 2px, transparent 2px, transparent 24px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="lev-trapping-card">
  <div class="lev-array-header">
    <span class="lev-channel-code">MATRIZ // 64 TRANSDUCTORES FASE</span>
    <span class="lev-freq-badge">40.05 KHZ • 140 DB</span>
  </div>
  <h4 class="lev-target-title">Suspensión de Micro-Gota de Líquido Iónico</h4>
  <div class="lev-physics-readouts">
    <div class="lev-stat-box">
      <span class="lev-stat-lbl">POSICIÓN NODO Z</span>
      <strong class="lev-stat-val">+12.42 MM FIJO</strong>
    </div>
    <div class="lev-stat-box">
      <span class="lev-stat-lbl">ESTABILIDAD TRAMPA</span>
      <strong class="lev-stat-val">99.94% COHERENTE</strong>
    </div>
  </div>
  <button class="lev-btn-modulate" type="button">[MODULAR FASE DINÁMICA // TRASLACIÓN]</button>
</div>
```

```css
.lev-trapping-card {
  background: rgba(14, 18, 26, 0.94);
  border: 1px solid var(--lev-ultrasound-cyan);
  border-left: 4px solid var(--lev-acoustic-amber);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 30px rgba(0, 229, 255, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.lev-trapping-card:hover {
  border-color: var(--lev-node-violet);
  box-shadow: 0 0 40px rgba(179, 136, 255, 0.25);
  transform: translateY(-2px);
}

.lev-array-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(255, 255, 255, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-size: 11px;
}

.lev-channel-code {
  color: var(--lev-acoustic-amber);
  font-weight: 700;
}

.lev-freq-badge {
  background: rgba(0, 229, 255, 0.12);
  color: var(--lev-ultrasound-cyan);
  border: 1px solid var(--lev-ultrasound-cyan);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.lev-target-title {
  font-family: var(--lev-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.lev-physics-readouts {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.lev-stat-box {
  background: rgba(8, 10, 14, 0.7);
  border-left: 2px solid var(--lev-ultrasound-cyan);
  padding: 8px 12px;
}

.lev-stat-lbl {
  display: block;
  font-size: 9px;
  color: #8C99A8;
  margin-bottom: 4px;
}

.lev-stat-val {
  font-size: 13px;
  color: #FFFFFF;
}

.lev-btn-modulate {
  width: 100%;
  background: transparent;
  color: var(--lev-ultrasound-cyan);
  border: 1px solid var(--lev-ultrasound-cyan);
  padding: 12px;
  font-family: var(--lev-font-freq);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.lev-btn-modulate:hover {
  background: var(--lev-ultrasound-cyan);
  color: var(--lev-void-slate);
  box-shadow: 0 0 20px var(--lev-ultrasound-cyan);
}
```

---

## 147. CENTURY-OLD PERFUMERY STEAM DISTILLATION (GRASSE STILL)
**Subtítulo:** Las Fracciones Aromáticas de las Rosas de Mayo: Alambiques de Baño María, Enfleurage Tradicional y Absoluto de Jazmín  
**Categoría:** Alta Perfumería / Destilación Botánica de Lujo / Grasse Francia / Narices Creadoras  
**Productos habituales:** Fichas de Recolección de Rosa Centifolia, Pirámides Olfativas de Extracto Puro, Certificados de Cosecha Grasse  
**Combinaciones recomendadas:** Artisanal Distillery, Botanical, Heritage Serif  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Perfumería Histórica de Grasse */
  --rose-essence-pink: #E89FA8;
  --rose-petal-crimson: #9E2A3B;
  --rose-alembic-copper: #C27448;
  --rose-parchment-pale: #F8F4EB;
  --rose-steam-amber: #D9A05B;
  --rose-flacon-glass: #2A1F24;
  --rose-border-filigree: 1px solid var(--rose-alembic-copper);

  /* Tipografía */
  --rose-font-title: "Cinzel", "Playfair Display", serif;
  --rose-font-notes: "Cormorant Garamond", serif;
  --rose-font-batch: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.rose-atelier-canvas {
  background-color: var(--rose-parchment-pale);
  color: var(--rose-flacon-glass);
  font-family: var(--rose-font-notes);
  padding: 72px 50px;
  max-width: 800px;
  margin: 0 auto;
  border: 8px solid var(--rose-flacon-glass);
  outline: 2px solid var(--rose-alembic-copper);
  outline-offset: -12px;
  box-shadow: 0 16px 45px rgba(42, 31, 36, 0.15);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="rose-essence-card">
  <div class="rose-terroir-tag">✦ GRASSE // COSECHA DE MAYO 06:00 AM ✦</div>
  <h3 class="rose-perfume-title">Absoluto de Rosa Centifolia No. 8</h3>
  <p class="rose-distillation-desc">Cosecha manual flor a flor antes de la evaporación del rocío matutino con extracción lenta al vapor en alambique de cobre martillado.</p>
  <div class="rose-yield-specs">
    <div>RENDIMIENTO: <strong>4,000 KG DE FLORES = 1 KG ESENCIA</strong></div>
    <div>PUREZA: <strong>100% Extracto Natural Puro</strong></div>
  </div>
  <button class="rose-btn-sample" type="button">CONTEMPLAR NOTA DE CORAZÓN EN TIRA OLFATIVA</button>
</div>
```

```css
.rose-essence-card {
  background: #FFFDF9;
  border: 1px solid rgba(194, 116, 72, 0.4);
  border-top: 4px solid var(--rose-petal-crimson);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--rose-flacon-glass);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.rose-essence-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--rose-alembic-copper);
}

.rose-terroir-tag {
  font-family: var(--rose-font-batch);
  font-size: 10px;
  letter-spacing: 0.18em;
  color: var(--rose-petal-crimson);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.rose-perfume-title {
  font-family: var(--rose-font-title);
  font-size: 24px;
  color: var(--rose-flacon-glass);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.rose-distillation-desc {
  font-size: 14px;
  line-height: 1.7;
  color: #4D3B42;
  margin-bottom: 24px;
  text-align: justify;
}

.rose-yield-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--rose-font-batch);
  font-size: 11px;
  color: #725862;
  border-top: 1px dashed rgba(194, 116, 72, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.rose-yield-specs strong {
  color: var(--rose-petal-crimson);
}

.rose-btn-sample {
  width: 100%;
  background: var(--rose-flacon-glass);
  color: var(--rose-parchment-pale);
  border: 1px solid var(--rose-alembic-copper);
  padding: 12px;
  font-family: var(--rose-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.rose-btn-sample:hover {
  background: var(--rose-alembic-copper);
  color: #FFFFFF;
}
```

---

## 148. SUB-ORBITAL SPACEPLANE TELEMETRY (HYPERSONIC GLIDER)
**Subtítulo:** El Salto Exoatmosférico a Mach 12: Ángulos de Reentrada Inercial, Protección Térmica de Carbono-Carbono Reforzado y RCS  
**Categoría:** Vuelo Suborbital / Aviones Espaciales / Telemetría Hipersónica / Aviación Militar Experimental  
**Productos habituales:** Fichas de Trayectoria Suborbital, Informes de Reentrada Reusable, Manuales de Propulsión Híbrida  
**Combinaciones recomendadas:** Hypersonic Wind Tunnel, Aerospace HUD, Tactical Mil-Spec  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,700  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Planeador Suborbital */
  --glide-void-black: #040609;
  --glide-reentry-crimson: #FF1744;
  --glide-plasma-cyan: #00E5FF;
  --glide-hull-heat: #FF9100;
  --glide-composite-gray: #CFD8DC;
  --glide-horizon-dark: #0E1622;
  --glide-border-telemetry: 1px solid rgba(0, 229, 255, 0.25);

  /* Tipografía */
  --glide-font-mach: "Share Tech Mono", monospace;
  --glide-font-header: "Barlow Condensed", sans-serif;
  --glide-font-specs: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.glide-cockpit-stage {
  background-color: var(--glide-void-black);
  color: var(--glide-composite-gray);
  font-family: var(--glide-font-mach);
  padding: 56px 40px;
  border: 1px solid var(--glide-plasma-cyan);
  box-shadow: inset 0 0 60px rgba(0, 229, 255, 0.08);
  background-image: 
    linear-gradient(rgba(255, 23, 68, 0.06) 1px, transparent 1px),
    linear-gradient(90deg, rgba(0, 229, 255, 0.06) 1px, transparent 1px);
  background-size: 24px 24px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="glide-trajectory-card">
  <div class="glide-status-header">
    <span class="glide-run-id">MISIÓN // EXOS-X9 VELOCIDAD PICO</span>
    <span class="glide-mach-badge">MACH 12.2 • APOGEO 108 KM</span>
  </div>
  <h4 class="glide-vehicle-title">Borde de Ataque C/C Nariz 3D</h4>
  <div class="glide-thermal-metrics">
    <div class="glide-stat-unit">
      <span class="glide-stat-tag">CALOR DE FLUJO RADIATIVO</span>
      <strong class="glide-stat-num">3,140 kW/m²</strong>
    </div>
    <div class="glide-stat-unit">
      <span class="glide-stat-tag">ÁNGULO DE ATAQUE (AoA)</span>
      <strong class="glide-stat-num">+40.5° BLOQUEADO</strong>
    </div>
  </div>
  <button class="glide-btn-rcs" type="button">[ACCIONAR PROPULSORES DE CONTROL RCS]</button>
</div>
```

```css
.glide-trajectory-card {
  background: var(--glide-horizon-dark);
  border: 1px solid var(--glide-plasma-cyan);
  border-left: 4px solid var(--glide-reentry-crimson);
  padding: 30px 26px;
  max-width: 440px;
  box-shadow: 0 0 30px rgba(0, 229, 255, 0.12);
  position: relative;
  transition: all 0.2s ease;
}

.glide-trajectory-card:hover {
  border-color: var(--glide-hull-heat);
  box-shadow: 0 0 40px rgba(255, 145, 0, 0.25);
  transform: translateY(-2px);
}

.glide-status-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(207, 216, 220, 0.25);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-size: 11px;
}

.glide-run-id {
  color: var(--glide-hull-heat);
  font-weight: 700;
}

.glide-mach-badge {
  background: rgba(255, 23, 68, 0.15);
  color: var(--glide-reentry-crimson);
  border: 1px solid var(--glide-reentry-crimson);
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
}

.glide-vehicle-title {
  font-family: var(--glide-font-header);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.glide-thermal-metrics {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.glide-stat-unit {
  background: rgba(4, 6, 9, 0.7);
  border-left: 2px solid var(--glide-plasma-cyan);
  padding: 8px 12px;
}

.glide-stat-tag {
  display: block;
  font-size: 9px;
  color: #90A4AE;
  margin-bottom: 4px;
}

.glide-stat-num {
  font-size: 13px;
  color: #FFFFFF;
}

.glide-btn-rcs {
  width: 100%;
  background: transparent;
  color: var(--glide-plasma-cyan);
  border: 1px solid var(--glide-plasma-cyan);
  padding: 12px;
  font-family: var(--glide-font-mach);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.glide-btn-rcs:hover {
  background: var(--glide-plasma-cyan);
  color: var(--glide-void-black);
  box-shadow: 0 0 20px var(--glide-plasma-cyan);
}
```

---

## 149. MEDIEVAL ALCHEMY TRANSMUTATION (HERMETIC CRUCIBLE)
**Subtítulo:** Las Siete Etapas de la Gran Obra: Nigredo, Albedo, Citrinitas, Rubedo, Crisoles Refractarios y Mercurio Filosófico  
**Categoría:** Esoterismo Histórico / Historia de la Química Primitiva / Manuscritos Herméticos / Alquimia Clásica  
**Productos habituales:** Tratados Facsímiles de la Piedra Filosofal, Catálogos de Vasos de Destilación Pelícano, Diplomas Rosacruces  
**Combinaciones recomendadas:** Gothic Scriptorium, Ancient Cuneiform, Heritage Serif  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,300  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Alquimia Hermética */
  --alch-nigredo-dark: #12100E;
  --alch-albedo-bone: #E8E2D2;
  --alch-rubedo-red: #8B1C1C;
  --alch-aurum-gold: #C59B27;
  --alch-crucible-clay: #2C2018;
  --alch-border-athanor: 2px solid var(--alch-aurum-gold);

  /* Tipografía */
  --alch-font-hermetic: "Cinzel Decorative", "Uncial Antiqua", serif;
  --alch-font-latin: "Cormorant Garamond", serif;
  --alch-font-sigil: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.alch-athanor-chamber {
  background-color: var(--alch-crucible-clay);
  color: var(--alch-albedo-bone);
  font-family: var(--alch-font-latin);
  padding: 72px 52px;
  max-width: 800px;
  margin: 0 auto;
  border: 8px solid var(--alch-nigredo-dark);
  outline: 2px solid var(--alch-aurum-gold);
  outline-offset: -10px;
  box-shadow: 0 16px 45px rgba(18, 16, 14, 0.4);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="alch-vessel-card">
  <div class="alch-stage-header">✦ OPUS MAGNUM // GRADUS RUBEDO ✦</div>
  <h3 class="alch-formula-title">Circulación en Vaso Pelícano Cerrado</h3>
  <p class="alch-manuscript-quote">Ignis calidus et humidus in athanore sustentatus per quadraginta dies usque dum materia in verum aurum philosophicum transmutetur.</p>
  <div class="alch-furnace-specs">
    <div>REGIMIENTO DE FUEGO: <strong>Cuarto Grado (Fusión Contemplada)</strong></div>
    <div>MATERIA PRIMA: <strong>Mercurio Vivificado & Azufre Rojo</strong></div>
  </div>
  <button class="alch-btn-transmute" type="button">SELLAR MATRAZ CON EL SELLO DE HERMES</button>
</div>
```

```css
.alch-vessel-card {
  background: #1A130F;
  border: 1px solid rgba(197, 155, 39, 0.4);
  border-top: 5px solid var(--alch-rubedo-red);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.9);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.alch-vessel-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--alch-aurum-gold);
}

.alch-stage-header {
  font-family: var(--alch-font-hermetic);
  font-size: 11px;
  letter-spacing: 0.16em;
  color: var(--alch-aurum-gold);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.alch-formula-title {
  font-family: var(--alch-font-hermetic);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  text-align: center;
  line-height: 1.25;
}

.alch-manuscript-quote {
  font-size: 14px;
  line-height: 1.7;
  color: #D2C4B2;
  margin-bottom: 24px;
  text-align: justify;
  font-style: italic;
}

.alch-furnace-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--alch-font-sigil);
  font-size: 11px;
  color: #8C7868;
  border-top: 1px dashed rgba(197, 155, 39, 0.3);
  padding-top: 12px;
  margin-bottom: 24px;
}

.alch-furnace-specs strong {
  color: var(--alch-aurum-gold);
}

.alch-btn-transmute {
  width: 100%;
  background: var(--alch-rubedo-red);
  color: var(--alch-albedo-bone);
  border: 1px solid var(--alch-aurum-gold);
  padding: 12px;
  font-family: var(--alch-font-hermetic);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.alch-btn-transmute:hover {
  background: var(--alch-aurum-gold);
  color: #000000;
}
```

---

## 150. HIGH-SECURITY BANK VAULT LOCKING MECHANISM (TIME LOCK)
**Subtítulo:** Las Cerraduras Cronométricas de Cuatro Movimientos Suizos: Volantes de Compensación Bimetálica, Cerrojaduras de Acero Forjado y 120 Horas de Bloqueo  
**Categoría:** Seguridad Física de Alta Gama / Bóvedas de Oro Soberano / Cerraduras Sargent & Greenleaf / Metrología Mecánica  
**Productos habituales:** Fichas de Certificación de Bóvedas Clase 3, Manuales de Apertura Cronométrica de Puertas Acorazadas, Reportes de Ensayos Balísticos  
**Combinaciones recomendadas:** High-Security Diplomatic Passport, Luxury Horology, Vintage Watchmakers Bench  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cerradura Cronométrica de Bóveda */
  --vault-steel-hardened: #121417;
  --vault-brass-escapement: #C5A059;
  --vault-satin-dial: #E5E9EE;
  --vault-jewel-ruby: #A81B2B;
  --vault-chassis-anthracite: #1F242C;
  --vault-joint-rebar: 3px solid var(--vault-brass-escapement);

  /* Tipografía */
  --vault-font-chrono: "Space Mono", monospace;
  --vault-font-title: "Cinzel", serif;
  --vault-font-specs: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.vault-locking-mechanism-deck {
  background-color: var(--vault-steel-hardened);
  color: var(--vault-satin-dial);
  font-family: var(--vault-font-specs);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border: 14px solid var(--vault-chassis-anthracite);
  outline: 2px solid var(--vault-brass-escapement);
  outline-offset: -8px;
  box-shadow: 0 20px 55px rgba(0, 0, 0, 0.95);
  background-image: 
    radial-gradient(circle at center, rgba(197, 160, 89, 0.06) 0%, transparent 60%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="vault-movement-card">
  <div class="vault-caliber-status">
    <span class="vault-bank-tag">RESERVA FEDERAL // PUERTA ACORAZADA NO. 1</span>
    <span class="vault-countdown-badge">TIEMPO RESTANTE: 72H 00M</span>
  </div>
  <h3 class="vault-lock-title">Cerradura Cronométrica Triple Movimiento</h3>
  <p class="vault-lock-notes">Mecanismo con tres escapes independientes de volante bimetálico protegido por placa de carburo de tungsteno resistente a lanza térmica.</p>
  <div class="vault-tolerance-specs">
    <div>CERROJOS PASANTES: <strong>16 de Acero Forjado Ø 100mm</strong></div>
    <div>DESVIACIÓN MÁXIMA: <strong>±0.5 Segundos / 72 Horas</strong></div>
  </div>
  <button class="vault-btn-arm" type="button">[ARMAR TEMPORIZADOR DE CIERRE DE FIN DE SEMANA]</button>
</div>
```

```css
.vault-movement-card {
  background: var(--vault-chassis-anthracite);
  border: 1px solid rgba(197, 160, 89, 0.4);
  border-left: 4px solid var(--vault-brass-escapement);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 8px 8px 0px rgba(0, 0, 0, 0.85);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.vault-movement-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--vault-brass-escapement);
}

.vault-caliber-status {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(197, 160, 89, 0.3);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--vault-font-chrono);
  font-size: 11px;
}

.vault-bank-tag {
  color: var(--vault-brass-escapement);
  font-weight: 700;
}

.vault-countdown-badge {
  background: rgba(168, 27, 43, 0.2);
  color: #FF5252;
  border: 1px solid var(--vault-jewel-ruby);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.vault-lock-title {
  font-family: var(--vault-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
}

.vault-lock-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #A4B0BE;
  margin-bottom: 24px;
}

.vault-tolerance-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--vault-font-chrono);
  font-size: 11px;
  color: #7A8696;
  border-top: 1px dashed rgba(197, 160, 89, 0.25);
  padding-top: 12px;
  margin-bottom: 24px;
}

.vault-tolerance-specs strong {
  color: var(--vault-brass-escapement);
}

.vault-btn-arm {
  width: 100%;
  background: var(--vault-brass-escapement);
  color: var(--vault-steel-hardened);
  border: none;
  padding: 12px;
  font-family: var(--vault-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.vault-btn-arm:hover {
  background: #FFFFFF;
  color: var(--vault-steel-hardened);
}
```
