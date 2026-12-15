# DESIGN.md — BLOQUE 7: ESTILOS 091 A 105 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 091. RECORD LABEL DISCOGRAPHY (VINYL SLEEVE ARCHIVE)
**Subtítulo:** La Memoria Sonora en Fundas de Cartón Grueso: Matriz de Troquel, Espinas Tipográficas, Sellos de Masterización y Galletas Centrales  
**Categoría:** Archivo Musical / Discográficas de Autor / Coleccionismo Hi-Fi / Ediciones Audiófilas  
**Productos habituales:** Fichas de Catálogo Discográfico, Fajas OBI de Reedición, Certificados de Masterización a Medio Tiempo (Half-Speed)  
**Combinaciones recomendadas:** Retro Music, Riso Print, Data Noir  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Archivo Discográfico */
  --rec-cardboard-raw: #E6DCB8;
  --rec-groove-black: #11100E;
  --rec-wax-amber: #D88924;
  --rec-spine-red: #B52219;
  --rec-label-bone: #F7F4EA;
  --rec-matrix-silver: #8D9398;
  --rec-border-heavy: 2px solid var(--rec-groove-black);

  /* Tipografía */
  --rec-font-spine: "Bebas Neue", "Oswald", sans-serif;
  --rec-font-data: "Space Mono", monospace;
  --rec-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.rec-archive-folio {
  background-color: var(--rec-cardboard-raw);
  color: var(--rec-groove-black);
  font-family: var(--rec-font-notes);
  padding: 64px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 24px solid var(--rec-spine-red);
  box-shadow: 0 16px 40px rgba(17, 16, 14, 0.15);
  background-image: radial-gradient(rgba(17, 16, 14, 0.08) 1px, transparent 1px);
  background-size: 14px 14px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="rec-release-card">
  <div class="rec-matrix-strip">
    <span class="rec-cat-no">CAT // BLUE-NOTE-BN4003</span>
    <span class="rec-rpm-badge">33 ⅓ RPM • MONO</span>
  </div>
  <div class="rec-album-spine-title">MOANIN' — ART BLAKEY & THE JAZZ MESSENGERS</div>
  <div class="rec-lacquer-specs">
    <div>MASTER: <strong>Rudy Van Gelder (Hackensack)</strong></div>
    <div>PRENSAJE: <strong>Vinilo Virgen 180g / Sello Plastylite</strong></div>
  </div>
  <button class="rec-btn-inspect-groove" type="button">AUDITAR SURCO DE LACRE</button>
</div>
```

```css
.rec-release-card {
  background: var(--rec-label-bone);
  border: var(--rec-border-heavy);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 7px 7px 0px var(--rec-groove-black);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.rec-release-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--rec-wax-amber);
}

.rec-matrix-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 2px solid var(--rec-groove-black);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--rec-font-data);
  font-size: 11px;
}

.rec-cat-no {
  font-weight: 700;
  color: var(--rec-spine-red);
}

.rec-rpm-badge {
  background: var(--rec-groove-black);
  color: var(--rec-label-bone);
  padding: 2px 8px;
  font-weight: 700;
  font-size: 10px;
}

.rec-album-spine-title {
  font-family: var(--rec-font-spine);
  font-size: 26px;
  color: var(--rec-groove-black);
  margin: 0 0 16px 0;
  line-height: 1.1;
  letter-spacing: 0.04em;
}

.rec-lacquer-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--rec-font-data);
  font-size: 11px;
  color: #4C463E;
  margin-bottom: 24px;
  background: rgba(230, 220, 184, 0.4);
  padding: 10px 12px;
  border-left: 3px solid var(--rec-wax-amber);
}

.rec-lacquer-specs strong {
  color: var(--rec-groove-black);
}

.rec-btn-inspect-groove {
  width: 100%;
  background: var(--rec-groove-black);
  color: var(--rec-label-bone);
  border: none;
  padding: 12px;
  font-family: var(--rec-font-spine);
  font-size: 14px;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: background 0.15s ease;
}

.rec-btn-inspect-groove:hover {
  background: var(--rec-spine-red);
}
```

---

## 092. QUANTUM OPTICS LAB (INTERFEROMETRY)
**Subtítulo:** La Trampa de Fotones Coherentes: Divisores de Haz, Láseres de Titanio-Zafiro y Detección Homodina  
**Categoría:** Física Fundamental / Óptica Cuántica / Metrología Láser / Computación Fotónica  
**Productos habituales:** Fichas de Bancos Ópticos Criogénicos, Protocolos de Teleportación de Estados Cuánticos, Reportes LIGO  
**Combinaciones recomendadas:** Quantum Interface, Scientific Precision, Tech-Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Banco Óptico */
  --optics-void: #06080E;
  --optics-bench-slate: #121722;
  --optics-laser-crimson: #FF1744;
  --optics-cavity-teal: #00E5FF;
  --optics-photon-amber: #FFD600;
  --optics-collimator-gray: #798696;
  --optics-grid: rgba(0, 229, 255, 0.15);

  /* Tipografía */
  --optics-font-readout: "Share Tech Mono", monospace;
  --optics-font-math: "Space Grotesk", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.optics-isolation-table {
  background-color: var(--optics-void);
  color: #FFFFFF;
  font-family: var(--optics-font-readout);
  padding: 56px 40px;
  border: 1px solid var(--optics-cavity-teal);
  box-shadow: inset 0 0 50px rgba(0, 229, 255, 0.08);
  background-image: 
    radial-gradient(circle at center, rgba(255, 23, 68, 0.06) 0%, transparent 60%),
    linear-gradient(var(--optics-grid) 1px, transparent 1px),
    linear-gradient(90deg, var(--optics-grid) 1px, transparent 1px);
  background-size: 100% 100%, 28px 28px, 28px 28px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="optics-interferometer-card">
  <div class="optics-telemetry-head">
    <span>INTERFERÓMETRO // MACH-ZEHNDER</span>
    <span class="optics-coherence-pill">COHERENCIA: 99.98%</span>
  </div>
  <h4 class="optics-cavity-title">Cavidad de Fabry-Pérot No. 4</h4>
  <div class="optics-metrics-row">
    <div class="optics-metric-cell">
      <span class="optics-lbl">LONGITUD DE ONDA</span>
      <strong class="optics-val">780.24 nm [Rb-87]</strong>
    </div>
    <div class="optics-metric-cell">
      <span class="optics-lbl">FINESSE DE CAVIDAD</span>
      <strong class="optics-val">120,000 F</strong>
    </div>
  </div>
  <button class="optics-btn-align" type="button">[SINCRONIZAR FASE PIEZOELÉCTRICA]</button>
</div>
```

```css
.optics-interferometer-card {
  background: rgba(18, 23, 34, 0.94);
  border: 1px solid var(--optics-cavity-teal);
  border-left: 4px solid var(--optics-laser-crimson);
  padding: 30px 26px;
  max-width: 440px;
  box-shadow: 0 0 25px rgba(0, 229, 255, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.optics-interferometer-card:hover {
  border-color: var(--optics-photon-amber);
  box-shadow: 0 0 35px rgba(255, 214, 0, 0.25);
  transform: translateY(-2px);
}

.optics-telemetry-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(121, 134, 150, 0.35);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-size: 11px;
  color: var(--optics-collimator-gray);
}

.optics-coherence-pill {
  background: rgba(0, 229, 255, 0.12);
  color: var(--optics-cavity-teal);
  border: 1px solid var(--optics-cavity-teal);
  padding: 2px 6px;
  font-weight: 700;
  font-size: 10px;
}

.optics-cavity-title {
  font-family: var(--optics-font-math);
  font-size: 22px;
  font-weight: 700;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.optics-metrics-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 22px;
}

.optics-metric-cell {
  background: rgba(6, 8, 14, 0.7);
  padding: 8px 12px;
  border-left: 2px solid var(--optics-cavity-teal);
}

.optics-lbl {
  display: block;
  font-size: 9px;
  color: var(--optics-collimator-gray);
  margin-bottom: 4px;
}

.optics-val {
  font-size: 13px;
  color: var(--optics-photon-amber);
}

.optics-btn-align {
  width: 100%;
  background: transparent;
  color: var(--optics-cavity-teal);
  border: 1px solid var(--optics-cavity-teal);
  padding: 12px;
  font-family: var(--optics-font-readout);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.optics-btn-align:hover {
  background: var(--optics-laser-crimson);
  color: #FFFFFF;
  border-color: var(--optics-laser-crimson);
  box-shadow: 0 0 20px var(--optics-laser-crimson);
}
```

---

## 093. MEDICI FLORENTINE RENAISSANCE
**Subtítulo:** La Proporción Áurea de los Uffizi: Témpera al Huevo, Mármol de Carrara, Flor de Lis y Pergamino Encolado  
**Categoría:** Cultura Clásica / Bellas Artes / Banca Privada Dinástica / Alta Encuadernación  
**Productos habituales:** Manifiestos de Family Office, Diplomas de Academias de Arte, Catálogos de Antigüedades Renacentistas  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Grand Hotel  
**Dificultad técnica:** Media | **Precio de referencia:** $1,500 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Florencia Renacentista */
  --medici-vellum: #FAF3E3;
  --medici-umber-deep: #2A1E17;
  --medici-gilding-leaf: #C89F48;
  --medici-terra-siena: #A34828;
  --medici-lapis-ultramarine: #1B3563;
  --medici-carrara-stone: #EFEBE4;

  /* Tipografía */
  --medici-font-title: "Cinzel", "Trajan Pro", serif;
  --medici-font-script: "Cormorant Garamond", "EB Garamond", serif;
  --medici-border-filigree: 1px solid var(--medici-gilding-leaf);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.medici-palazzo-folio {
  background-color: var(--medici-vellum);
  color: var(--medici-umber-deep);
  font-family: var(--medici-font-script);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 12px double var(--medici-umber-deep);
  outline: 2px solid var(--medici-gilding-leaf);
  outline-offset: -8px;
  box-shadow: 0 16px 45px rgba(42, 30, 23, 0.15);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="medici-codex-card">
  <div class="medici-fleur-de-lis">✦ MAGNIFICO // AD 1469 ✦</div>
  <h3 class="medici-tractate-heading">De Proportionibus Corporis Humani</h3>
  <p class="medici-tractate-copy">Escripto segundo la regla áurea en la academia neoplatónica florentina bajo el mecenazgo de Lorenzo de' Medici.</p>
  <div class="medici-seal-footer">
    <span class="medici-seal-stamp">SELLO DUCAL DE LA SEÑORÍA</span>
    <button class="medici-btn-decree" type="button">RUBRICAR TRATADO</button>
  </div>
</div>
```

```css
.medici-codex-card {
  background: var(--medici-carrara-stone);
  border: 1px solid rgba(200, 159, 72, 0.6);
  border-top: 4px solid var(--medici-terra-siena);
  padding: 38px 32px;
  max-width: 440px;
  position: relative;
  box-shadow: 6px 6px 0px rgba(42, 30, 23, 0.85);
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}

.medici-codex-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--medici-gilding-leaf);
}

.medici-fleur-de-lis {
  font-family: var(--medici-font-title);
  font-size: 11px;
  letter-spacing: 0.2em;
  color: var(--medici-terra-siena);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.medici-tractate-heading {
  font-family: var(--medici-font-title);
  font-size: 24px;
  color: var(--medici-umber-deep);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
  letter-spacing: 0.03em;
}

.medici-tractate-copy {
  font-size: 14px;
  line-height: 1.8;
  color: #4A3A30;
  margin-bottom: 24px;
  text-align: justify;
}

.medici-seal-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-top: 1px solid rgba(200, 159, 72, 0.4);
  padding-top: 16px;
}

.medici-seal-stamp {
  font-size: 9px;
  letter-spacing: 0.15em;
  color: var(--medici-gilding-leaf);
  font-weight: 700;
  font-family: var(--medici-font-title);
}

.medici-btn-decree {
  background: var(--medici-umber-deep);
  color: var(--medici-vellum);
  border: 1px solid var(--medici-gilding-leaf);
  padding: 10px 18px;
  font-family: var(--medici-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.medici-btn-decree:hover {
  background: var(--medici-terra-siena);
  color: #FFFFFF;
}
```

---

## 094. TAIWANESE TEA CEREMONY (CHAYI)
**Subtítulo:** El Vapor Silencioso de Alishan: Arcilla Yixing, Bambú Ahumado, Porcelana Celadón y Notas de Oolong Tostado  
**Categoría:** Gastronomía de Culto / Hospitalidad Oriental / Bienestar Meditativo / Alta Tradición del Té  
**Productos habituales:** Menús de Casas de Té de Montaña, Fichas de Cosechas Oolong Gaba, Certificados de Arcilla Zisha  
**Combinaciones recomendadas:** Japandi, Wabi-Sabi, Botanical  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,200 – $2,900  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Ceremonia de Té */
  --tea-mist-paper: #F8F5EE;
  --tea-yixing-clay: #8C4736;
  --tea-celadon-green: #97B3A2;
  --tea-oolong-amber: #C67E36;
  --tea-bamboo-charcoal: #252320;
  --tea-linen-cloth: #ECE7DC;

  /* Tipografía */
  --tea-font-chinese: "Noto Serif TC", "Shippori Mincho", serif;
  --tea-font-clean: "Inter", sans-serif;
  --tea-tracking-calm: 0.2em;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.tea-ceremony-canvas {
  background-color: var(--tea-mist-paper);
  color: var(--tea-bamboo-charcoal);
  font-family: var(--tea-font-clean);
  padding: 72px 48px;
  max-width: 760px;
  margin: 0 auto;
  border-top: 1px solid var(--tea-celadon-green);
  border-bottom: 1px solid var(--tea-celadon-green);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="tea-harvest-card">
  <div class="tea-elevation-badge">✦ 高山烏龍 // 2,200M COTA</div>
  <span class="tea-season-lbl">COSECHA DE PRIMAVERA • ALISHAN</span>
  <h3 class="tea-leaf-title">Oolong de Gran Reserva Ahumado en Carbón de Longan</h3>
  <p class="tea-notes-copy">Fermentación al 35% con enrollado tradicional en paño de lino y secado lento sobre brasas aromáticas.</p>
  <div class="tea-infusion-row">
    <div>TEMPERATURA: <strong>96 °C</strong></div>
    <div>INFUSIÓN: <strong>45 SEGUNDOS</strong></div>
  </div>
  <button class="tea-btn-serve" type="button">INICIAR PRIMERA INFUSIÓN</button>
</div>
```

```css
.tea-harvest-card {
  background: #FFFFFF;
  border: 1px solid var(--tea-linen-cloth);
  border-left: 4px solid var(--tea-yixing-clay);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 0 8px 24px rgba(37, 35, 32, 0.05);
  transition: transform 0.25s ease, border-color 0.25s ease;
}

.tea-harvest-card:hover {
  transform: translateY(-3px);
  border-color: var(--tea-celadon-green);
}

.tea-elevation-badge {
  font-family: var(--tea-font-chinese);
  font-size: 11px;
  color: var(--tea-yixing-clay);
  font-weight: 700;
  margin-bottom: 8px;
}

.tea-season-lbl {
  font-size: 10px;
  letter-spacing: var(--tea-tracking-calm);
  color: var(--tea-oolong-amber);
  font-weight: 700;
  text-transform: uppercase;
  display: block;
  margin-bottom: 10px;
}

.tea-leaf-title {
  font-family: var(--tea-font-chinese);
  font-size: 22px;
  font-weight: 500;
  color: var(--tea-bamboo-charcoal);
  margin: 0 0 14px 0;
  line-height: 1.35;
}

.tea-notes-copy {
  font-size: 13px;
  line-height: 1.7;
  color: #5C5850;
  margin-bottom: 22px;
}

.tea-infusion-row {
  display: flex;
  justify-content: space-between;
  border-top: 1px solid var(--tea-linen-cloth);
  border-bottom: 1px solid var(--tea-linen-cloth);
  padding: 10px 0;
  margin-bottom: 24px;
  font-size: 11px;
  color: #7A7468;
}

.tea-infusion-row strong {
  color: var(--tea-yixing-clay);
}

.tea-btn-serve {
  width: 100%;
  background: var(--tea-bamboo-charcoal);
  color: var(--tea-mist-paper);
  border: none;
  padding: 12px;
  font-family: var(--tea-font-clean);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.15em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.2s ease;
}

.tea-btn-serve:hover {
  background: var(--tea-yixing-clay);
}
```

---

## 095. AERONAUTICAL BLACK BOX (FLIGHT RECORDER)
**Subtítulo:** La Inquebrantable Resistencia Térmica: Acero Blindado Naranja Fluorescente, Cinta Magnética Titánica y 3,400g de Impacto  
**Categoría:** Seguridad Aérea / Investigación de Accidentes / Telemetría Extrema / Sistemas Ultra-Rugerizados  
**Productos habituales:** Fichas de Registradores FDR/CVR, Informes de Aviación Civil OACI, Auditorías de Vuelo  
**Combinaciones recomendadas:** Tactical Mil-Spec, Tech-Noir, Aerospace HUD  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Registrador de Vuelo */
  --fbox-crash-orange: #FF5500;
  --fbox-chassis-steel: #1A1A1E;
  --fbox-reflective-stripe: #FFFFFF;
  --fbox-sensor-cyan: #00F0FF;
  --fbox-beacon-amber: #FFB300;
  --fbox-rivet-gray: #4A4D54;

  /* Tipografía */
  --fbox-font-stamp: "Impact", "Barlow Condensed", sans-serif;
  --fbox-font-data: "Share Tech Mono", monospace;
  --fbox-border-heavy: 3px solid var(--fbox-crash-orange);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.fbox-inspection-deck {
  background-color: var(--fbox-chassis-steel);
  color: var(--fbox-reflective-stripe);
  font-family: var(--fbox-font-data);
  padding: 60px 44px;
  border: 6px solid var(--fbox-crash-orange);
  background-image: 
    repeating-linear-gradient(45deg, rgba(255, 85, 0, 0.08) 0, rgba(255, 85, 0, 0.08) 16px, transparent 16px, transparent 32px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="fbox-capsule-card">
  <div class="fbox-warning-strip">
    <span>FLIGHT RECORDER // DO NOT OPEN</span>
    <span class="fbox-beacon-status">BALIZA ULTRASONIDO ACTIVA</span>
  </div>
  <h3 class="fbox-recorder-name">FDR MODELO TITAN-44</h3>
  <div class="fbox-telemetry-grid">
    <div class="fbox-grid-cell">
      <span>RESISTENCIA IMPACTO</span>
      <strong>3,400 g / 6.5 ms</strong>
    </div>
    <div class="fbox-grid-cell">
      <span>FUEGO CONTINUO</span>
      <strong>1,100 °C / 60 MIN</strong>
    </div>
  </div>
  <button class="fbox-btn-dump" type="button">[DESCARGAR MEMORIA DE ESTADO SÓLIDO]</button>
</div>
```

```css
.fbox-capsule-card {
  background: #121215;
  border: var(--fbox-border-heavy);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 8px 8px 0px rgba(255, 85, 0, 0.4);
  position: relative;
  transition: transform 0.15s ease, box-shadow 0.15s ease;
}

.fbox-capsule-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--fbox-crash-orange);
}

.fbox-warning-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  background: var(--fbox-crash-orange);
  color: #000000;
  padding: 4px 10px;
  font-family: var(--fbox-font-stamp);
  font-size: 11px;
  letter-spacing: 0.08em;
  margin-bottom: 16px;
}

.fbox-beacon-status {
  font-family: var(--fbox-font-data);
  font-size: 9px;
  font-weight: 700;
}

.fbox-recorder-name {
  font-family: var(--fbox-font-stamp);
  font-size: 26px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.05em;
}

.fbox-telemetry-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.fbox-grid-cell {
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.15);
  padding: 10px 12px;
}

.fbox-grid-cell span {
  display: block;
  font-size: 9px;
  color: #8C939E;
  margin-bottom: 4px;
}

.fbox-grid-cell strong {
  font-size: 13px;
  color: var(--fbox-sensor-cyan);
}

.fbox-btn-dump {
  width: 100%;
  background: transparent;
  color: var(--fbox-crash-orange);
  border: 2px solid var(--fbox-crash-orange);
  padding: 12px;
  font-family: var(--fbox-font-data);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.fbox-btn-dump:hover {
  background: var(--fbox-crash-orange);
  color: #000000;
}
```

---

## 096. SWISS TYPOGRAPHIC POSTER (MAX BILL CONSTRUCTIVE)
**Subtítulo:** El Rigor Matemático de Zúrich: Proporciones Concretas, Retícula de 12 Columnas y Tipografía Sin Adornos  
**Categoría:** Diseño Gráfico Suizo / Vanguardia Racional / Arte Concreto / Cartelería de Museo  
**Productos habituales:** Carteles de Exposiciones de Arte Concreto, Libros de Tipografía Funcionalista, Catálogos de Arquitectura Cívica  
**Combinaciones recomendadas:** Swiss Style, Bauhaus Modernism, Minimal Monochrome  
**Dificultad técnica:** Baja | **Precio de referencia:** $950 – $2,300  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Concreta Suiza */
  --bill-pure-white: #FFFFFF;
  --bill-pitch-black: #050505;
  --bill-helvetica-red: #E01A22;
  --bill-cobalt-blue: #0038A8;
  --bill-concrete-gray: #EAEAE8;
  --bill-grid-border: 1px solid #050505;

  /* Tipografía */
  --bill-font-grotesk: "Helvetica Neue", "Arial", "Inter", sans-serif;
  --bill-tight-tracking: -0.04em;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.bill-poster-folio {
  background-color: var(--bill-pure-white);
  color: var(--bill-pitch-black);
  font-family: var(--bill-font-grotesk);
  padding: 64px 48px;
  max-width: 820px;
  margin: 0 auto;
  border: 4px solid var(--bill-pitch-black);
  display: grid;
  grid-template-columns: repeat(12, 1fr);
  gap: 16px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bill-concrete-module">
  <div class="bill-index-ribbon">1968 // KUNSTGEWERBEMUSEUM ZÜRICH</div>
  <h2 class="bill-monumental-text">KONKRETE KUNST</h2>
  <p class="bill-statement-copy">La pintura no es la reproducción de la realidad, sino la construcción autónoma de relaciones visuales de medida y color.</p>
  <button class="bill-btn-grid" type="button">DESPLEGAR RETÍCULA DE ZÚRICH</button>
</div>
```

```css
.bill-concrete-module {
  background: var(--bill-pure-white);
  border: var(--bill-grid-border);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--bill-pitch-black);
  position: relative;
  transition: all 0.15s ease;
}

.bill-concrete-module:hover {
  transform: translate(-3px, -3px);
  box-shadow: 9px 9px 0px var(--bill-helvetica-red);
}

.bill-index-ribbon {
  font-size: 10px;
  font-weight: 800;
  letter-spacing: 0.12em;
  color: var(--bill-helvetica-red);
  margin-bottom: 14px;
}

.bill-monumental-text {
  font-size: 32px;
  font-weight: 900;
  letter-spacing: var(--bill-tight-tracking);
  color: var(--bill-pitch-black);
  margin: 0 0 16px 0;
  line-height: 0.95;
  text-transform: uppercase;
}

.bill-statement-copy {
  font-size: 13px;
  line-height: 1.6;
  color: #333333;
  margin-bottom: 24px;
}

.bill-btn-grid {
  width: 100%;
  background: var(--bill-pitch-black);
  color: var(--bill-pure-white);
  border: none;
  padding: 12px;
  font-size: 11px;
  font-weight: 800;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.15s ease;
}

.bill-btn-grid:hover {
  background: var(--bill-cobalt-blue);
}
```

---

## 097. HIGH-SECURITY DIPLOMATIC PASSPORT (SECPAPER)
**Subtítulo:** Las Marcas de Agua de la Inmunidad Soberana: Guilloché Antifalsificación, Fibras UV y Tinta OVI Cambiante  
**Categoría:** Soberanía Estatal / Protocolo Diplomático / Seguridad Documental / Pasaportes Biométricos  
**Productos habituales:** Pasaportes Diplomáticos de Emergencia, Visados Consulares de Élite, Credenciales de Enviados Especiales  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Data Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Pasaporte Diplomático */
  --pass-leather-burgundy: #3D0C15;
  --pass-watermark-paper: #F5EFE3;
  --pass-gold-emboss: #D4AF37;
  --pass-intaglio-blue: #162B4D;
  --pass-uv-phosphor: #39FF14;
  --pass-microprint-gray: #7D7569;

  /* Tipografía */
  --pass-font-crest: "Cinzel", "Times New Roman", serif;
  --pass-font-mrz: "OCRB", "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.pass-visa-page {
  background-color: var(--pass-watermark-paper);
  color: var(--pass-intaglio-blue);
  font-family: var(--pass-font-crest);
  padding: 64px 44px;
  max-width: 780px;
  margin: 0 auto;
  border: 4px solid var(--pass-leather-burgundy);
  background-image: repeating-radial-gradient(circle at center, rgba(22, 43, 77, 0.05) 0, rgba(22, 43, 77, 0.05) 4px, transparent 4px, transparent 12px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="pass-credential-card">
  <div class="pass-coat-of-arms">✦ REPVBLICA // IMMVNITAS DIPLOMATICA ✦</div>
  <span class="pass-doc-number">PASAPORTE NO. D-0049281-A</span>
  <h3 class="pass-bearer-name">EMBAJADOR EXTRAORDINARIO Y PLENIPOTENCIARIO</h3>
  <div class="pass-mrz-block">
    P&lt;UTOVALENCIA&lt;&lt;ALEJANDRO&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;<br>
    D0049281A8UTO8503124M3201019&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;&lt;06
  </div>
  <button class="pass-btn-uv" type="button">ACTIVAR ILUMINACIÓN UV (365 NM)</button>
</div>
```

```css
.pass-credential-card {
  background: #FFFFFF;
  border: 1px solid rgba(212, 175, 55, 0.5);
  border-top: 4px solid var(--pass-leather-burgundy);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 0 12px 36px rgba(61, 12, 21, 0.12);
  position: relative;
  transition: all 0.25s ease;
}

.pass-credential-card:hover {
  border-color: var(--pass-gold-emboss);
  transform: translateY(-3px);
}

.pass-coat-of-arms {
  font-family: var(--pass-font-crest);
  font-size: 10px;
  letter-spacing: 0.22em;
  color: var(--pass-leather-burgundy);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.pass-doc-number {
  font-family: var(--pass-font-mrz);
  font-size: 10px;
  color: var(--pass-gold-emboss);
  letter-spacing: 0.15em;
  display: block;
  text-align: center;
  margin-bottom: 12px;
}

.pass-bearer-name {
  font-family: var(--pass-font-crest);
  font-size: 18px;
  color: var(--pass-intaglio-blue);
  text-align: center;
  margin: 0 0 18px 0;
  line-height: 1.3;
}

.pass-mrz-block {
  background: var(--pass-watermark-paper);
  border: 1px dashed rgba(22, 43, 77, 0.3);
  padding: 10px;
  font-family: var(--pass-font-mrz);
  font-size: 11px;
  line-height: 1.5;
  color: var(--pass-intaglio-blue);
  letter-spacing: 0.1em;
  margin-bottom: 22px;
  word-break: break-all;
}

.pass-btn-uv {
  width: 100%;
  background: var(--pass-leather-burgundy);
  color: #FFFFFF;
  border: 1px solid var(--pass-gold-emboss);
  padding: 12px;
  font-family: var(--pass-font-crest);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.pass-btn-uv:hover {
  background: #111;
  color: var(--pass-uv-phosphor);
  border-color: var(--pass-uv-phosphor);
  box-shadow: 0 0 15px rgba(57, 255, 20, 0.4);
}
```

---

## 098. DEEP-WELL GEOTHERMAL (CORE DRILLING)
**Subtítulo:** Las Profundidades Magmáticas de 5,000 Metros: Brocas de Diamante Policristalino, Salmuera Supercrítica y Vapor a 400°C  
**Categoría:** Geotermia Profunda / Energía Renovable de Carga Base / Perforación Volcánica  
**Productos habituales:** Fichas de Pozo Supercrítico, Informes de Litología Térmica, Cartas de Presión de Fractura  
**Combinaciones recomendadas:** Seismic Geology, Cleantech, Tech-Noir  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Pozo Geotérmico */
  --geo-magma-char: #141210;
  --geo-steam-sulfur: #FFC400;
  --geo-basalt-crust: #2E2824;
  --geo-thermal-red: #E63900;
  --geo-steam-white: #F5F7F8;
  --geo-pressure-copper: #D47B36;

  /* Tipografía */
  --geo-font-well: "Barlow Semi Condensed", sans-serif;
  --geo-font-telemetry: "Space Mono", monospace;
  --geo-border-well: 2px solid var(--geo-thermal-red);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.geo-wellhead-manifold {
  background-color: var(--geo-magma-char);
  color: var(--geo-steam-white);
  font-family: var(--geo-font-telemetry);
  padding: 56px 40px;
  border-left: 10px solid var(--geo-thermal-red);
  background-image: repeating-linear-gradient(180deg, rgba(230, 57, 0, 0.05) 0, rgba(230, 57, 0, 0.05) 20px, transparent 20px, transparent 40px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="geo-borehole-card">
  <div class="geo-well-header">
    <span class="geo-well-id">SONDEO // IDDP-2 [REYKJ красив]</span>
    <span class="geo-enthalpy-tag">FLUIDO SUPERCRÍTICO</span>
  </div>
  <h3 class="geo-well-title">Pozo Volcánico Krafla Core-03</h3>
  <div class="geo-drill-metrics">
    <div>COTA PERFORADA: <strong>4,650 m</strong></div>
    <div>TEMPERATURA FONDO: <strong>+427 °C</strong></div>
    <div>PRESIÓN CABEZA: <strong>220 BAR</strong></div>
  </div>
  <button class="geo-btn-valve" type="button">ABRIR VÁLVULA DE VAPOR DE ALTA PRESIÓN</button>
</div>
```

```css
.geo-borehole-card {
  background: var(--geo-basalt-crust);
  border: 1px solid rgba(212, 123, 54, 0.4);
  border-left: 5px solid var(--geo-steam-sulfur);
  padding: 30px 26px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.8);
  position: relative;
  transition: all 0.2s ease;
}

.geo-borehole-card:hover {
  border-color: var(--geo-steam-sulfur);
  transform: translateY(-2px);
}

.geo-well-header {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(255, 196, 0, 0.3);
  padding-bottom: 8px;
  margin-bottom: 12px;
  font-size: 11px;
}

.geo-well-id {
  color: var(--geo-pressure-copper);
  font-weight: 700;
}

.geo-enthalpy-tag {
  color: var(--geo-steam-sulfur);
  font-weight: 700;
}

.geo-well-title {
  font-family: var(--geo-font-well);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.geo-drill-metrics {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 11px;
  color: #A69D97;
  margin-bottom: 22px;
  background: rgba(20, 18, 16, 0.6);
  padding: 10px 12px;
}

.geo-drill-metrics strong {
  color: var(--geo-steam-sulfur);
}

.geo-btn-valve {
  width: 100%;
  background: var(--geo-thermal-red);
  color: #FFFFFF;
  border: none;
  padding: 12px;
  font-family: var(--geo-font-well);
  font-size: 12px;
  font-weight: 800;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.15s ease;
}

.geo-btn-valve:hover {
  background: #bf2f00;
}
```

---

## 099. SCANDINAVIAN GLASSWORKS (IITTALA BLOWN GLASS)
**Subtítulo:** La Pureza del Vidrio Soplado de los Bosques del Norte: Transparencias Glaciares, Burbujas de Recocido y Fluidez Nórdica  
**Categoría:** Diseño de Vidrio / Alta Artesanía Nórdica / Iluminación Escultórica / Objetos de Colección  
**Productos habituales:** Catálogos de Piezas Únicas de Vidrio, Fichas de Soplado en Molde de Madera, Certificados de Horno Centenario  
**Combinaciones recomendadas:** Nordic Noir, Japandi, Apple Minimal  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Vidrio Nórdico */
  --glass-fjord-ice: #E6EFF2;
  --glass-water-teal: #789B9E;
  --glass-smoke-grey: #4A565C;
  --glass-forest-birch: #1E2B2E;
  --glass-pure-crystal: rgba(255, 255, 255, 0.75);
  --glass-specular-edge: 1px solid rgba(255, 255, 255, 0.9);

  /* Tipografía */
  --glass-font-title: "Tenor Sans", "Inter", sans-serif;
  --glass-font-data: "Space Mono", monospace;
  --glass-radius: 18px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.glass-blow-studio-stage {
  background: radial-gradient(circle at 60% 30%, #D8E5EA 0%, var(--glass-fjord-ice) 100%);
  color: var(--glass-forest-birch);
  font-family: var(--glass-font-title);
  padding: 68px 48px;
  min-height: 100vh;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="glass-vessel-specimen">
  <div class="glass-specular-rim"></div>
  <span class="glass-artisan-stamp">SOPLADO A BOCA // MOLDE DE ABEDUL HÚMEDO</span>
  <h3 class="glass-piece-heading">Jarrón Fjord Wave en Tono Musgo Glaciar</h3>
  <p class="glass-curator-note">Gradiente de masa espesada en base de 3.2 kg con curva asimétrica inspirada en el derretimiento de primavera en Savonia.</p>
  <button class="glass-btn-refraction" type="button">OBSERVAR REFRACCIÓN DE LUZ NATURAL</button>
</div>
```

```css
.glass-vessel-specimen {
  background: var(--glass-pure-crystal);
  border: var(--glass-specular-edge);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border-radius: var(--glass-radius);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 0 16px 40px rgba(74, 86, 92, 0.1), inset 0 1px 0 rgba(255, 255, 255, 0.95);
  position: relative;
  transition: all 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

.glass-vessel-specimen:hover {
  transform: translateY(-4px);
  box-shadow: 0 24px 50px rgba(120, 155, 158, 0.22);
}

.glass-specular-rim {
  position: absolute;
  top: 14px;
  right: 20px;
  width: 32px;
  height: 6px;
  background: linear-gradient(90deg, transparent, #FFFFFF, transparent);
  border-radius: 999px;
}

.glass-artisan-stamp {
  font-size: 10px;
  letter-spacing: 0.2em;
  color: var(--glass-water-teal);
  font-weight: 700;
  text-transform: uppercase;
}

.glass-piece-heading {
  font-size: 24px;
  font-weight: 400;
  color: var(--glass-forest-birch);
  margin: 12px 0 14px 0;
  letter-spacing: -0.01em;
  line-height: 1.25;
}

.glass-curator-note {
  font-size: 13px;
  line-height: 1.7;
  color: var(--glass-smoke-grey);
  margin-bottom: 26px;
}

.glass-btn-refraction {
  width: 100%;
  background: var(--glass-forest-birch);
  color: #FFFFFF;
  border: none;
  border-radius: 999px;
  padding: 12px;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.2s ease;
}

.glass-btn-refraction:hover {
  background: var(--glass-water-teal);
}
```

---

## 100. GRAND HOROLOGY GRAND COMPLICATIONS (A. LANGE CELESTIAL)
**Subtítulo:** Las Grandes Complicaciones del Tiempo Sideral: Fases Lunares Esféricas, Ecuación del Tiempo y Trenes de Engranaje Glashütte  
**Categoría:** Máxima Relojería Mecánica / Metrología Astronómica / Lingotes de Platino / Patek & Lange Masterpieces  
**Productos habituales:** Dosieres de Presentación para Coleccionistas Privados, Certificados de Marcha Astronómica, Libros de Taller  
**Combinaciones recomendadas:** Luxury Horology, Art Deco, Heritage Serif  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,900 – $5,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Relojería Sajona */
  --lange-german-silver: #D1D5DB;
  --lange-glashuette-blue: #0E1A2C;
  --lange-pink-gold: #C68B75;
  --lange-blued-screw: #1C3B68;
  --lange-argentium: #F6F8F9;
  --lange-anthracite-bridge: #181B20;

  /* Tipografía */
  --lange-font-brand: "Cinzel", "Baskerville", serif;
  --lange-font-digits: "Space Mono", monospace;
  --lange-border-chassis: 1px solid rgba(198, 139, 117, 0.4);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.lange-saxon-chamber {
  background: radial-gradient(circle at center, #162438 0%, var(--lange-glashuette-blue) 100%);
  color: var(--lange-german-silver);
  font-family: var(--lange-font-brand);
  padding: 72px 48px;
  min-height: 100vh;
  border: 1px solid var(--lange-pink-gold);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="lange-celestial-pod">
  <div class="lange-perpetual-seal">GLASHÜTTE I/SA // CALIBRE L095.3</div>
  <h3 class="lange-complication-title">Calendario Perpetuo & Tiempo Sideral</h3>
  <div class="lange-gear-train-stats">
    <div>DESVIACIÓN LUNAR: <strong>1 DÍA CADA 122.6 AÑOS</strong></div>
    <div>FRECUENCIA VOLANTE: <strong>21,600 SEMIOSCILACIONES/H</strong></div>
  </div>
  <button class="lange-btn-wind" type="button">REMONTOIR DE CONSTANT-FORCE</button>
</div>
```

```css
.lange-celestial-pod {
  background: rgba(24, 27, 32, 0.95);
  border: var(--lange-border-chassis);
  padding: 38px 32px;
  max-width: 440px;
  position: relative;
  box-shadow: 0 20px 50px rgba(0, 0, 0, 0.9), inset 0 0 25px rgba(198, 139, 117, 0.08);
  transition: transform 0.3s ease, border-color 0.3s ease;
}

.lange-celestial-pod:hover {
  transform: translateY(-4px);
  border-color: var(--lange-pink-gold);
}

.lange-perpetual-seal {
  font-family: var(--lange-font-digits);
  font-size: 10px;
  letter-spacing: 0.2em;
  color: var(--lange-pink-gold);
  font-weight: 700;
  margin-bottom: 14px;
}

.lange-complication-title {
  font-size: 24px;
  font-weight: 400;
  color: #FFFFFF;
  margin: 0 0 18px 0;
  line-height: 1.3;
  letter-spacing: 0.03em;
}

.lange-gear-train-stats {
  display: flex;
  flex-direction: column;
  gap: 8px;
  font-family: var(--lange-font-digits);
  font-size: 11px;
  color: #8E9BA8;
  border-top: 1px dashed rgba(209, 213, 219, 0.2);
  padding-top: 14px;
  margin-bottom: 24px;
}

.lange-gear-train-stats strong {
  color: var(--lange-pink-gold);
}

.lange-btn-wind {
  width: 100%;
  background: transparent;
  color: var(--lange-german-silver);
  border: 1px solid var(--lange-pink-gold);
  padding: 12px;
  font-family: var(--lange-font-brand);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.25s ease;
}

.lange-btn-wind:hover {
  background: var(--lange-pink-gold);
  color: var(--lange-anthracite-bridge);
  box-shadow: 0 0 25px rgba(198, 139, 117, 0.4);
}
```

---

## 101. INDUSTRIAL COLD STORAGE (CRYOGENIC DEPOT)
**Subtítulo:** Las Bóvedas de Congelación a -80°C: Frío Ultrabajado, Vapor de Nitrógeno, Paneles de Poliuretano y Sellos Herméticos  
**Categoría:** Logística Farmacéutica / Cadena de Frío Extremo / Bancos Biológicos / Almacenamiento de ARNm  
**Productos habituales:** Fichas de Validación de Ultracongeladores, Protocolos de Cadena de Frío OMS, Auditorías de Ensayos Clínicos  
**Combinaciones recomendadas:** Pharmaceutical Cleanroom, Seed Bank Botanical, Scientific Precision  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,200 – $2,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Ultracongelación */
  --cryo-ice-white: #FFFFFF;
  --cryo-frost-subtle: #F0F6FA;
  --cryo-nitrogen-blue: #0288D1;
  --cryo-alert-cyan: #00E5FF;
  --cryo-chassis-slate: #1F2937;
  --cryo-condensate-gray: #9CA3AF;
  --cryo-border: 1px solid #D1D5DB;

  /* Tipografía */
  --cryo-font-sans: "Inter", -apple-system, sans-serif;
  --cryo-font-data: "JetBrains Mono", monospace;
  --cryo-radius: 4px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.cryo-chamber-board {
  background-color: var(--cryo-frost-subtle);
  color: var(--cryo-chassis-slate);
  font-family: var(--cryo-font-sans);
  padding: 56px 44px;
  border-top: 6px solid var(--cryo-nitrogen-blue);
  box-shadow: inset 0 0 30px rgba(2, 136, 209, 0.05);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cryo-freezer-card">
  <div class="cryo-header-strip">
    <span class="cryo-vault-tag">BÓVEDA CRIOGÉNICA // SECTOR B-08</span>
    <span class="cryo-temp-pill">-86.4 °C REGULADO</span>
  </div>
  <h4 class="cryo-payload-title">Lote Vacunas ARNm // Crio-Preservado</h4>
  <div class="cryo-metrics-table">
    <div class="cryo-row"><span>PRESIÓN NITRÓGENO LN2:</span> <strong>3.2 BAR</strong></div>
    <div class="cryo-row"><span>AUTONOMÍA BATERÍA RESIDUAL:</span> <strong>72 HORAS</strong></div>
  </div>
  <button class="cryo-btn-seal" type="button">DESBLOQUEAR ESCLUSA DE SELLADO</button>
</div>
```

```css
.cryo-freezer-card {
  background: var(--cryo-ice-white);
  border: var(--cryo-border);
  border-left: 4px solid var(--cryo-nitrogen-blue);
  border-radius: var(--cryo-radius);
  padding: 28px;
  max-width: 440px;
  box-shadow: 0 4px 18px rgba(31, 41, 55, 0.06);
  transition: all 0.2s ease;
}

.cryo-freezer-card:hover {
  border-color: var(--cryo-nitrogen-blue);
  box-shadow: 0 8px 25px rgba(2, 136, 209, 0.12);
}

.cryo-header-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-family: var(--cryo-font-data);
  font-size: 11px;
  margin-bottom: 12px;
}

.cryo-vault-tag {
  color: #6B7280;
  font-weight: 600;
}

.cryo-temp-pill {
  background: rgba(2, 136, 209, 0.12);
  color: var(--cryo-nitrogen-blue);
  border: 1px solid var(--cryo-nitrogen-blue);
  padding: 2px 8px;
  font-weight: 700;
  border-radius: 4px;
}

.cryo-payload-title {
  font-size: 18px;
  font-weight: 700;
  color: var(--cryo-chassis-slate);
  margin: 0 0 16px 0;
  letter-spacing: -0.01em;
}

.cryo-metrics-table {
  display: flex;
  flex-direction: column;
  gap: 8px;
  background: var(--cryo-frost-subtle);
  padding: 12px;
  margin-bottom: 22px;
  border-radius: 4px;
}

.cryo-row {
  display: flex;
  justify-content: space-between;
  font-family: var(--cryo-font-data);
  font-size: 11px;
}

.cryo-row span {
  color: #6B7280;
}

.cryo-row strong {
  color: var(--cryo-nitrogen-blue);
}

.cryo-btn-seal {
  width: 100%;
  background: var(--cryo-nitrogen-blue);
  color: #FFFFFF;
  border: none;
  border-radius: 4px;
  padding: 12px;
  font-family: var(--cryo-font-sans);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.15s ease;
}

.cryo-btn-seal:hover {
  background: #0277bd;
}
```

---

## 102. NEO-VICTORIAN STEAM ENCLAVE (AETHER LABS)
**Subtítulo:** La Electricidad Galvánica Victoriana: Tubos Geissler, Bobinas de Cobre Hilado, Latón Pulido y Cristal de Relojería  
**Categoría:** Retro-Futurismo Industrial / Bares Clandestinos de Lujo / Marcas de Ginebra de Autor / Juegos de Mesa  
**Productos habituales:** Menús de Destilados Botánicos, Ediciones Limitadas de Relojería Esquelética, Manifiestos de Invención  
**Combinaciones recomendadas:** Steampunk, Retro Automotive Gauges, Artisanal Distillery  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Laboratorio de Éter */
  --aether-coal: #120F0D;
  --aether-brass-bright: #D8B257;
  --aether-copper-burnished: #B25A2B;
  --aether-galvanic-cyan: #4EFFF3;
  --aether-aged-parchment: #F3EBD9;
  --aether-varnish: #2C1B14;

  /* Tipografía */
  --aether-font-ornate: "Rye", "Grecian", serif;
  --aether-font-notes: "Courier New", monospace;
  --aether-border: 2px solid var(--aether-brass-bright);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.aether-enclave-chamber {
  background-color: var(--aether-coal);
  color: var(--aether-aged-parchment);
  font-family: var(--aether-font-notes);
  padding: 64px 44px;
  border: 4px solid var(--aether-copper-burnished);
  box-shadow: inset 0 0 60px rgba(0, 0, 0, 0.95), inset 0 0 20px rgba(178, 90, 43, 0.2);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="aether-battery-pod">
  <div class="aether-rivet-head">✦ PATENTE REAL // NO. 1884-X ✦</div>
  <h3 class="aether-engine-title">Condensador Galvánico Voltaico</h3>
  <p class="aether-engine-desc">Placas alternadas de zinc y plata sumergidas en ácido sulfúrico diluido con regulación por cuadrante de aguja de rubí.</p>
  <div class="aether-gauge-line">
    <span>POTENCIAL GALVÁNICO:</span> <strong>240 VOLTIOS DE ÉTER</strong>
  </div>
  <button class="aether-btn-spark" type="button">ACCIONAR DISIPADOR DE CHISPA</button>
</div>
```

```css
.aether-battery-pod {
  background: var(--aether-varnish);
  border: var(--aether-border);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--aether-copper-burnished);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.aether-battery-pod:hover {
  transform: translateY(-3px);
  box-shadow: 10px 10px 0px var(--aether-brass-bright);
}

.aether-rivet-head {
  font-size: 10px;
  letter-spacing: 0.15em;
  color: var(--aether-brass-bright);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.aether-engine-title {
  font-family: var(--aether-font-ornate);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  text-align: center;
  letter-spacing: 0.03em;
}

.aether-engine-desc {
  font-size: 13px;
  line-height: 1.6;
  color: #C2B6A6;
  margin-bottom: 22px;
  text-align: justify;
}

.aether-gauge-line {
  background: rgba(18, 15, 13, 0.8);
  border: 1px dashed var(--aether-brass-bright);
  padding: 8px 12px;
  font-size: 11px;
  display: flex;
  justify-content: space-between;
  margin-bottom: 22px;
}

.aether-gauge-line strong {
  color: var(--aether-galvanic-cyan);
}

.aether-btn-spark {
  width: 100%;
  background: var(--aether-copper-burnished);
  color: #FFFFFF;
  border: 1px solid var(--aether-brass-bright);
  padding: 12px;
  font-family: var(--aether-font-notes);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.aether-btn-spark:hover {
  background: var(--aether-brass-bright);
  color: var(--aether-coal);
}
```

---

## 103. DESERT OASIS RETREAT (PALM SPRINGS MODERNIST)
**Subtítulo:** Las Sombras Alargadas de Palm Springs: Arenisca Cálida, Paredes Encaladas, Piscinas Turquesa y Bloques de Brisa  
**Categoría:** Arquitectura Vacacional / Real Estate del Desierto / Hotelería Mid-Century / Retiros Privados  
**Productos habituales:** Portafolios de Arquitectura de Richard Neutra / Frey, Dossiers de Villas en el Desierto, Menús de Bar de Piscina  
**Combinaciones recomendadas:** Mid-Century Modern, Tropical Modernism, Biophilic Luxury  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,200 – $3,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Oasis Desértico */
  --oasis-stucco-white: #FFFFFF;
  --oasis-sand-dune: #EADBC8;
  --oasis-pool-turquoise: #1ABBB4;
  --oasis-palm-shadow: #283618;
  --oasis-terracotta-tile: #BC6C25;
  --oasis-sunburst-yellow: #DDA15E;

  /* Tipografía */
  --oasis-font-display: "Josefin Sans", "Futura", sans-serif;
  --oasis-font-body: "Inter", sans-serif;
  --oasis-radius: 12px;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.oasis-pavilion-stage {
  background-color: var(--oasis-sand-dune);
  color: var(--oasis-palm-shadow);
  font-family: var(--oasis-font-body);
  padding: 64px 44px;
  border-top: 8px solid var(--oasis-pool-turquoise);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="oasis-residence-card">
  <div class="oasis-breeze-badge">KAUFMANN HOUSE // ARCHIVE</div>
  <h3 class="oasis-villa-name">Pabellón de Cristal & Palmeras</h3>
  <p class="oasis-villa-desc">Grandes paños de vidrio corredizos que disuelven la frontera entre el salón climatizado y el jardín de cactus iluminado al atardecer.</p>
  <div class="oasis-meta-strip">
    <span class="oasis-temp-metric">34°C DESIERTO • PISCINA 26°C</span>
    <button class="oasis-btn-book" type="button">RESERVAR ESTANCIA</button>
  </div>
</div>
```

```css
.oasis-residence-card {
  background: var(--oasis-stucco-white);
  border: 1px solid rgba(188, 108, 37, 0.2);
  border-radius: var(--oasis-radius);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 0 10px 30px rgba(40, 54, 24, 0.08);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.oasis-residence-card:hover {
  transform: translateY(-3px);
  box-shadow: 0 16px 40px rgba(26, 187, 180, 0.16);
}

.oasis-breeze-badge {
  font-family: var(--oasis-font-display);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.15em;
  color: var(--oasis-terracotta-tile);
  text-transform: uppercase;
  margin-bottom: 12px;
}

.oasis-villa-name {
  font-family: var(--oasis-font-display);
  font-size: 26px;
  font-weight: 700;
  color: var(--oasis-palm-shadow);
  margin: 0 0 14px 0;
  letter-spacing: -0.01em;
}

.oasis-villa-desc {
  font-size: 14px;
  line-height: 1.7;
  color: #555555;
  margin-bottom: 24px;
}

.oasis-meta-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-top: 1px solid #ECE3D5;
  padding-top: 16px;
}

.oasis-temp-metric {
  font-size: 11px;
  font-weight: 700;
  color: var(--oasis-pool-turquoise);
}

.oasis-btn-book {
  background: var(--oasis-pool-turquoise);
  color: #FFFFFF;
  border: none;
  border-radius: 999px;
  padding: 10px 20px;
  font-family: var(--oasis-font-display);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.06em;
  cursor: pointer;
  transition: background 0.15s ease;
}

.oasis-btn-book:hover {
  background: var(--oasis-terracotta-tile);
}
```

---

## 104. ARCTIC EXPEDITION VESSEL (POLAR ICEBREAKER)
**Subtítulo:** Las Masas de Hielo del Océano Ártico: Quillas Reforzadas Polar Class 1, Revestimiento Marítimo Amarillo Rescate y Radar de Escarcha  
**Categoría:** Exploración Científica Extrema / Buques Rompehielos / Oceanografía Glacial / Cartografía Polar  
**Productos habituales:** Fichas de Navegación del Paso del Noroeste, Manuales de Emergencia en Bloque de Hielo, Cuadernos de Bitácora  
**Combinaciones recomendadas:** Alpinist Expedition, Subsea Trench, Aerospace HUD  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Buque Rompehielos Polar */
  --polar-ice-pack: #F2F7FA;
  --polar-hull-navy: #0C1929;
  --polar-signal-yellow: #FFD200;
  --polar-rescue-red: #D92222;
  --polar-radar-green: #10E868;
  --polar-frost-edge: 2px solid #D2DFE8;

  /* Tipografía */
  --polar-font-hull: "Barlow Condensed", "Impact", sans-serif;
  --polar-font-data: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.polar-bridge-log {
  background-color: var(--polar-hull-navy);
  color: var(--polar-ice-pack);
  font-family: var(--polar-font-data);
  padding: 60px 44px;
  border-left: 8px solid var(--polar-signal-yellow);
  background-image: 
    linear-gradient(rgba(16, 232, 104, 0.04) 1px, transparent 1px),
    linear-gradient(90deg, rgba(16, 232, 104, 0.04) 1px, transparent 1px);
  background-size: 32px 32px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="polar-ship-card">
  <div class="polar-heading-strip">
    <span class="polar-imo-tag">BUQUE // POLARSTERN II [PC-1]</span>
    <span class="polar-ice-thickness">HIELO 2.8M // VELOCIDAD 6 KN</span>
  </div>
  <h3 class="polar-mission-title">Travesía Transpolar del Ártico Central</h3>
  <div class="polar-readouts-grid">
    <div>POSICIÓN: <strong>88° 22' N, 14° 10' E</strong></div>
    <div>VIENTO CONTINUO: <strong>52 NUDOS [TEMPESTAD]</strong></div>
    <div>TEMPERATURA EXTERIOR: <strong>-38.4 °C</strong></div>
  </div>
  <button class="polar-btn-sonar" type="button">SONDEAR ESPESOR DE PLACA SÍSMICA</button>
</div>
```

```css
.polar-ship-card {
  background: #112033;
  border: 1px solid rgba(255, 210, 0, 0.4);
  border-top: 4px solid var(--polar-rescue-red);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.8);
  position: relative;
  transition: all 0.2s ease;
}

.polar-ship-card:hover {
  border-color: var(--polar-signal-yellow);
  transform: translateY(-2px);
}

.polar-heading-strip {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(242, 247, 250, 0.25);
  padding-bottom: 8px;
  margin-bottom: 14px;
  font-size: 11px;
}

.polar-imo-tag {
  color: var(--polar-signal-yellow);
  font-weight: 700;
}

.polar-ice-thickness {
  color: var(--polar-radar-green);
  font-weight: 700;
}

.polar-mission-title {
  font-family: var(--polar-font-hull);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.polar-readouts-grid {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 11px;
  color: #9AAEC2;
  margin-bottom: 22px;
  background: rgba(12, 25, 41, 0.7);
  padding: 10px 12px;
}

.polar-readouts-grid strong {
  color: var(--polar-ice-pack);
}

.polar-btn-sonar {
  width: 100%;
  background: var(--polar-signal-yellow);
  color: #000000;
  border: none;
  padding: 12px;
  font-family: var(--polar-font-hull);
  font-size: 13px;
  font-weight: 900;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  cursor: pointer;
  transition: background 0.15s ease;
}

.polar-btn-sonar:hover {
  background: var(--polar-radar-green);
}
```

---

## 105. LUXURY YACHT NAVAL ARCHITECTURE (SUPERYACHT SHIPYARD)
**Subtítulo:** Las Líneas de Agua del Superyate de 100 Metros: Cubiertas de Teca Calafateada, Cascos de Aluminio Pulido y Ventanales Continuos  
**Categoría:** Arquitectura Naval de Élite / Construcción Naval de Lujo / Lürssen & Feadship Decks / Marina de Alto Estatus  
**Productos habituales:** Fichas de Especificación de Megayates, Planos de Cubierta General (General Arrangement), Dossiers de Astillero  
**Combinaciones recomendadas:** Luxury Horology, Apple Minimal, Cartier Panthère  
**Dificultad técnica:** Media | **Precio de referencia:** $1,600 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Astillero Naval de Superyates */
  --yacht-hull-navy: #09131F;
  --yacht-deck-teak: #946948;
  --yacht-caulking-black: #1B1816;
  --yacht-chrome-mirror: #E2E8F0;
  --yacht-ultrawhite: #FFFFFF;
  --yacht-seafoam-accent: #38BDF8;

  /* Tipografía */
  --yacht-font-title: "Cinzel", "Tenor Sans", serif;
  --yacht-font-data: "Space Mono", monospace;
  --yacht-border-lux: 1px solid rgba(226, 232, 240, 0.25);
}
```

### 2. Estructura y Reglas de Maquetación
```css
.yacht-shipyard-board {
  background: radial-gradient(circle at center, #132236 0%, var(--yacht-hull-navy) 100%);
  color: var(--yacht-chrome-mirror);
  font-family: var(--yacht-font-title);
  padding: 72px 48px;
  min-height: 100vh;
  border-bottom: 6px solid var(--yacht-deck-teak);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="yacht-project-card">
  <div class="yacht-hull-number">HULL NO. 794 // ASTILLERO FEADSHIP</div>
  <h3 class="yacht-spec-title">Proyecto Superyate 108m — Tri-Deck Híbrido</h3>
  <div class="yacht-naval-specs">
    <div>ESLORA TOTAL: <strong>108.5 METROS</strong></div>
    <div>MANGA MÁXIMA: <strong>16.2 METROS</strong></div>
    <div>AUTONOMÍA TRANSOCEÁNICA: <strong>6,500 MN @ 12 KN</strong></div>
  </div>
  <button class="yacht-btn-inspect-deck" type="button">DESPLEGAR PLANO GENERAL DE CUBIERTAS</button>
</div>
```

```css
.yacht-project-card {
  background: rgba(9, 19, 31, 0.88);
  border: var(--yacht-border-lux);
  border-top: 3px solid var(--yacht-deck-teak);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 0 16px 45px rgba(0, 0, 0, 0.8), inset 0 0 20px rgba(56, 189, 248, 0.05);
  position: relative;
  transition: transform 0.25s ease, border-color 0.25s ease;
}

.yacht-project-card:hover {
  transform: translateY(-4px);
  border-color: var(--yacht-seafoam-accent);
}

.yacht-hull-number {
  font-family: var(--yacht-font-data);
  font-size: 10px;
  letter-spacing: 0.2em;
  color: var(--yacht-deck-teak);
  font-weight: 700;
  margin-bottom: 12px;
}

.yacht-spec-title {
  font-size: 22px;
  font-weight: 500;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
  line-height: 1.3;
}

.yacht-naval-specs {
  display: flex;
  flex-direction: column;
  gap: 8px;
  font-family: var(--yacht-font-data);
  font-size: 11px;
  color: #94A3B8;
  border-top: 1px solid rgba(226, 232, 240, 0.15);
  padding-top: 14px;
  margin-bottom: 24px;
}

.yacht-naval-specs strong {
  color: #FFFFFF;
}

.yacht-btn-inspect-deck {
  width: 100%;
  background: transparent;
  color: var(--yacht-chrome-mirror);
  border: 1px solid var(--yacht-deck-teak);
  padding: 12px;
  font-family: var(--yacht-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.yacht-btn-inspect-deck:hover {
  background: var(--yacht-deck-teak);
  color: #FFFFFF;
  box-shadow: 0 0 20px rgba(148, 105, 72, 0.4);
}
```
