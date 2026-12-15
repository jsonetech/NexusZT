# DESIGN.md — BLOQUE 13: ESTILOS 181 A 184 [BLOQUE FINAL DE LA SERIE MAESTRA] (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 181. SUB-ORBITAL REUSABLE ROCKET PROPULSION (METHALOX AEROSPACE)
**Subtítulo:** La Combustión Escalonada de Metano Criogénico y Oxígeno Líquido a 300 Bar: Toberas Regenerativas de Cobre Inconel, Empuje Gimbal de 2,200 kN e Ignición por Plasma  
**Categoría:** Propulsión Aeroespacial Avanzada / Cohetería Orbital Reutilizable / Motores Methalox Full-Flow / SpaceX Raptor & Blue Origin BE-4  
**Productos habituales:** Fichas de Telemetría de Bancos de Ensayo Estático de Motores Cohete, Certificados de Regeneración de Aleaciones de Cobre-Cromo-Niobio (GRCop-84), Manuales de Control Vectorial de Empuje (TVC)  
**Combinaciones recomendadas:** Tactical Mil-Spec, Aerospace HUD, Hypersonic Wind Tunnel, Particle Accelerator Vacuum  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,900 – $5,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Propulsión Espacial Methalox */
  --meth-vacuum-dark: #07090D;
  --meth-chassis-graphite: #141820;
  --meth-plume-blue: #00D2FF;
  --meth-methane-ice: #E8F6FA;
  --meth-combustion-amber: #FF9100;
  --meth-copper-chamber: #D96A27;
  --meth-warning-flame: #FF3D00;
  --meth-border-engine: 1px solid rgba(0, 210, 255, 0.35);

  /* Tipografía */
  --meth-font-telemetry: "Share Tech Mono", monospace;
  --meth-font-thrust: "Barlow Condensed", sans-serif;
  --meth-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.meth-engine-bay-deck {
  background-color: var(--meth-vacuum-dark);
  color: var(--meth-methane-ice);
  font-family: var(--meth-font-body);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--meth-plume-blue);
  border-right: 1px solid rgba(0, 210, 255, 0.25);
  box-shadow: inset 0 0 70px rgba(0, 0, 0, 0.95), 0 20px 50px rgba(7, 9, 13, 0.95);
  background-image: 
    linear-gradient(rgba(0, 210, 255, 0.04) 1px, transparent 1px),
    linear-gradient(90deg, rgba(255, 145, 0, 0.03) 1px, transparent 1px);
  background-size: 28px 28px;
}

@media print {
  .meth-engine-bay-deck {
    border-left-width: 8pt;
    box-shadow: none;
    max-width: 100%;
    padding: 32pt 24pt;
    page-break-inside: avoid;
  }
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="meth-propulsion-card">
  <div class="meth-telemetry-banner">
    <span class="meth-engine-id">PROPULSOR // METHALOX FFSC-90 [HOT-FIRE TEST]</span>
    <span class="meth-thrust-badge">EMPUJE: 2,250 KN [100% NIVEL]</span>
  </div>
  <h4 class="meth-chamber-title">Cámara de Combustión Principal GRCop-84 Fresada</h4>
  <p class="meth-flow-notes">Ciclo de combustión escalonada de flujo completo (*Full-Flow Staged Combustion*) con doble turbobomba prequemadora gas-gas y refrigeración por camisa de metano supercrítico.</p>
  <div class="meth-parameters-grid">
    <div class="meth-stat-cell">
      <span class="meth-stat-lbl">PRESIÓN EN CÁMARA (Pc)</span>
      <strong class="meth-stat-val">305.4 BAR CONSTANTE</strong>
    </div>
    <div class="meth-stat-cell">
      <span class="meth-stat-lbl">IMPULSO ESPECÍFICO (Isp)</span>
      <strong class="meth-stat-val">380 S [EN VACÍO]</strong>
    </div>
  </div>
  <button class="meth-btn-ignite" type="button">[INICIAR SECUENCIA DE ARRANQUE POR ANTORCHA DE PLASMA TEA-TEB]</button>
</div>
```

```css
.meth-propulsion-card {
  background: var(--meth-chassis-graphite);
  border: 1px solid rgba(0, 210, 255, 0.35);
  border-left: 4px solid var(--meth-combustion-amber);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 210, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.meth-propulsion-card:hover {
  border-color: var(--meth-plume-blue);
  box-shadow: 0 0 45px rgba(0, 210, 255, 0.3);
  transform: translateY(-2px);
}

.meth-telemetry-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(232, 246, 250, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--meth-font-telemetry);
  font-size: 11px;
}

.meth-engine-id {
  color: var(--meth-plume-blue);
  font-weight: 700;
}

.meth-thrust-badge {
  background: rgba(255, 145, 0, 0.15);
  color: var(--meth-combustion-amber);
  border: 1px solid var(--meth-combustion-amber);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.meth-chamber-title {
  font-family: var(--meth-font-thrust);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.meth-flow-notes {
  font-size: 13px;
  line-height: 1.6;
  color: #A0B2C4;
  margin-bottom: 22px;
}

.meth-parameters-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.meth-stat-cell {
  background: rgba(7, 9, 13, 0.75);
  border-left: 2px solid var(--meth-plume-blue);
  padding: 8px 12px;
}

.meth-stat-lbl {
  display: block;
  font-family: var(--meth-font-telemetry);
  font-size: 9px;
  color: #7A90A2;
  margin-bottom: 4px;
}

.meth-stat-val {
  font-family: var(--meth-font-telemetry);
  font-size: 13px;
  color: #FFFFFF;
}

.meth-btn-ignite {
  width: 100%;
  background: transparent;
  color: var(--meth-plume-blue);
  border: 1px solid var(--meth-plume-blue);
  padding: 12px;
  font-family: var(--meth-font-telemetry);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.meth-btn-ignite:hover {
  background: var(--meth-plume-blue);
  color: var(--meth-vacuum-dark);
  box-shadow: 0 0 25px var(--meth-plume-blue);
}
```

---

## 182. ANCIENT DAMASCUS STEEL FORGE (WOOTZ PATTERN-WELDING)
**Subtítulo:** Las Bandas de Carburo de Hierro y Nanotubos de Carbono del Siglo IX: Crisol de Fusión Wootz, Temple en Aceite de Laurel y Revelado Ácido de Agua Viva  
**Categoría:** Metalurgia Histórica de Élite / Herrería Sacra de Damasco / Nanomateriales Ancestrales / Armería Monumental  
**Productos habituales:** Fichas Metalográficas de Acero Wootz Auténtico, Certificados de Patrón Dendrítico Ondulante, Hojas de Forja de Espadas Históricas  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Japanese Lacquer Raden, Traditional Copper Intaglio  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Acero Damasco Wootz */
  --wootz-charcoal-core: #15161A;
  --wootz-steel-silver: #D0D6DC;
  --wootz-dendrite-vein: #8C96A4;
  --wootz-damascus-gold: #C5A059;
  --wootz-temper-blue: #23344C;
  --wootz-quench-amber: #9E5622;
  --wootz-border-blade: 2px solid var(--wootz-damascus-gold);

  /* Tipografía */
  --wootz-font-epigraphy: "Cinzel", "Cinzel Decorative", serif;
  --wootz-font-blade: "EB Garamond", serif;
  --wootz-font-assay: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.wootz-furnace-deck {
  background-color: var(--wootz-charcoal-core);
  color: var(--wootz-steel-silver);
  font-family: var(--wootz-font-blade);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--wootz-damascus-gold);
  border-right: 2px solid rgba(197, 160, 89, 0.3);
  box-shadow: 0 20px 50px rgba(21, 22, 26, 0.95);
  background-image: 
    repeating-linear-gradient(45deg, rgba(208, 214, 220, 0.03) 0, rgba(208, 214, 220, 0.03) 2px, transparent 2px, transparent 16px),
    repeating-linear-gradient(-45deg, rgba(197, 160, 89, 0.02) 0, rgba(197, 160, 89, 0.02) 1px, transparent 1px, transparent 24px);
}

@media print {
  .wootz-furnace-deck {
    background-color: #FFFFFF;
    color: #111111;
    border-left-width: 8pt;
    box-shadow: none;
    max-width: 100%;
    padding: 32pt 24pt;
    page-break-inside: avoid;
  }
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="wootz-ingot-card">
  <div class="wootz-seal-ribbon">✦ CRISOL DE DAMASCO // METALURGIA WOOTZ AD 850 ✦</div>
  <h3 class="wootz-blade-title">Hoja de Cimitarra con Patrón de Agua Escalonada (Kirk Narduban)</h3>
  <p class="wootz-craft-notes">Forja manual a baja temperatura (750°C) a partir de pan de acero indio con micro-segregación de carburos de cementita globulares revelados mediante inmersión en sulfato férrico.</p>
  <div class="wootz-metallurgy-specs">
    <div>CONTENIDO EN CARBONO (C): <strong>1.65% HIPER-EUTECTOIDE</strong></div>
    <div>DUREZA EN FILO: <strong>62 HRC TEMPLADO EN AIRE FRÍO</strong></div>
  </div>
  <button class="wootz-btn-reveal" type="button">SUMERGIR EN BAÑO DE ÁCIDO PARA REVELAR DAMASQUINADO</button>
</div>
```

```css
.wootz-ingot-card {
  background: #1C1E24;
  border: 1px solid var(--wootz-damascus-gold);
  border-top: 5px solid var(--wootz-quench-amber);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px rgba(0, 0, 0, 0.85);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.wootz-ingot-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--wootz-damascus-gold);
}

.wootz-seal-ribbon {
  font-family: var(--wootz-font-epigraphy);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--wootz-damascus-gold);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.wootz-blade-title {
  font-family: var(--wootz-font-epigraphy);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.wootz-craft-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #ACB4C0;
  margin-bottom: 24px;
  text-align: justify;
}

.wootz-metallurgy-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--wootz-font-assay);
  font-size: 11px;
  color: #7E8896;
  border-top: 1px dashed rgba(197, 160, 89, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.wootz-metallurgy-specs strong {
  color: var(--wootz-damascus-gold);
}

.wootz-btn-reveal {
  width: 100%;
  background: var(--wootz-damascus-gold);
  color: #000000;
  border: none;
  padding: 12px;
  font-family: var(--wootz-font-epigraphy);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.wootz-btn-reveal:hover {
  background: #E5C378;
  box-shadow: 0 0 25px rgba(229, 195, 120, 0.5);
}
```

---

## 183. EXOPLANET DIRECT IMAGING CORONAGRAPH (STELLAPOLARIMETRY)
**Subtítulo:** La Supresión de la Luz Estelar a Razón de 10⁻¹⁰: Máscaras de Fase de Vórtice Óptico, Espejos Deformables de 4,000 Actuadores y Búsqueda de Biofirmas Atmosféricas  
**Categoría:** Astrofísica Exoplanetaria / Óptica Adaptativa Extrema (ExAO) / Telescopios Espaciales de Próxima Generación / Coronagrafía Estelar  
**Productos habituales:** Fichas de Espectrometría de Exoplanetas Terrestres, Cartografías de Dispersión Coronagráfica de Alto Contraste, Catálogos de Biofirmas (O₂ / O₃ / CH₄)  
**Combinaciones recomendadas:** High-Altitude Astronomical Observatory, Quantum Optics Lab, Nebula Deep Space, Space Exploration Suit  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,900 – $5,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Coronagrafía Exoplanetaria */
  --coron-void-abyss: #030408;
  --coron-halo-violet: #6A1B9A;
  --coron-starlight-cyan: #00F0FF;
  --coron-exoplanet-emerald: #00E676;
  --coron-mask-amber: #FFB300;
  --coron-detector-silver: #E1E8F0;
  --coron-border-pupil: 1px solid rgba(0, 240, 255, 0.35);

  /* Tipografía */
  --coron-font-angstrom: "JetBrains Mono", monospace;
  --coron-font-title: "Space Grotesk", sans-serif;
  --coron-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.coron-focal-bench {
  background-color: var(--coron-void-abyss);
  color: var(--coron-detector-silver);
  font-family: var(--coron-font-body);
  padding: 64px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--coron-starlight-cyan);
  box-shadow: inset 0 0 70px rgba(106, 27, 154, 0.2), 0 20px 50px rgba(3, 4, 8, 0.95);
  background-image: 
    radial-gradient(circle at center, rgba(0, 240, 255, 0.08) 0%, transparent 60%),
    repeating-radial-gradient(circle at center, rgba(106, 27, 154, 0.04) 0, rgba(106, 27, 154, 0.04) 2px, transparent 2px, transparent 36px);
}

@media print {
  .coron-focal-bench {
    background-color: #FFFFFF;
    color: #000000;
    box-shadow: none;
    max-width: 100%;
    padding: 32pt 24pt;
    page-break-inside: avoid;
  }
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="coron-contrast-card">
  <div class="coron-instrument-header">
    <span class="coron-bench-id">CORONÓGRAFO // MÁSCARA VÓRTICE CARGADO L=4</span>
    <span class="coron-contrast-pill">CONTRASTE RAW: 1.4 × 10⁻¹⁰</span>
  </div>
  <h4 class="coron-target-planet">Exoplaneta Telúrico en Zona Habitable // Proxima b</h4>
  <p class="coron-optics-summary">Alineación de frente de onda con corrección speckle en bucle cerrado a 3 kHz mediante interferómetro de sensor piramidal.</p>
  <div class="coron-detection-cluster">
    <div class="coron-stat-box">
      <span class="coron-stat-lbl">SEPARACIÓN ANGULAR (IWA)</span>
      <strong class="coron-stat-val">37 MILLIARCOSEGUNDOS</strong>
    </div>
    <div class="coron-stat-box">
      <span class="coron-stat-lbl">SEÑAL DE VAPOR DE AGUA</span>
      <strong class="coron-stat-val">BANDA 0.94 µM DETECTADA</strong>
    </div>
  </div>
  <button class="coron-btn-nulling" type="button">[ACCIONAR FILTRO DE ANULACIÓN DESTELLO ESTELAR]</button>
</div>
```

```css
.coron-contrast-card {
  background: rgba(14, 18, 28, 0.94);
  border: 1px solid var(--coron-starlight-cyan);
  border-left: 4px solid var(--coron-exoplanet-emerald);
  padding: 34px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 240, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.coron-contrast-card:hover {
  border-color: var(--coron-exoplanet-emerald);
  box-shadow: 0 0 45px rgba(0, 230, 118, 0.3);
  transform: translateY(-2px);
}

.coron-instrument-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(225, 232, 240, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--coron-font-angstrom);
  font-size: 11px;
}

.coron-bench-id {
  color: var(--coron-starlight-cyan);
  font-weight: 700;
}

.coron-contrast-pill {
  background: rgba(0, 230, 118, 0.15);
  color: var(--coron-exoplanet-emerald);
  border: 1px solid var(--coron-exoplanet-emerald);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.coron-target-planet {
  font-family: var(--coron-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 12px 0;
  letter-spacing: 0.02em;
}

.coron-optics-summary {
  font-size: 13px;
  line-height: 1.6;
  color: #9AA8BC;
  margin-bottom: 22px;
}

.coron-detection-cluster {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.coron-stat-box {
  background: rgba(3, 4, 8, 0.75);
  border-left: 2px solid var(--coron-starlight-cyan);
  padding: 8px 12px;
}

.coron-stat-lbl {
  display: block;
  font-family: var(--coron-font-angstrom);
  font-size: 9px;
  color: #7A8C9E;
  margin-bottom: 4px;
}

.coron-stat-val {
  font-family: var(--coron-font-angstrom);
  font-size: 13px;
  color: #FFFFFF;
}

.coron-btn-nulling {
  width: 100%;
  background: transparent;
  color: var(--coron-starlight-cyan);
  border: 1px solid var(--coron-starlight-cyan);
  padding: 12px;
  font-family: var(--coron-font-angstrom);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.coron-btn-nulling:hover {
  background: var(--coron-starlight-cyan);
  color: var(--coron-void-abyss);
  box-shadow: 0 0 25px var(--coron-starlight-cyan);
}
```

---

## 184. TRADITIONAL KYOTO KIYOMIZU CERAMIC KILN (NOBORIGAMA WOOD-FIRE)
**Subtítulo:** Las 72 Horas de Cocción con Leña de Pino Rojo a 1,320°C: Hornos Escalonados Noborigama, Esmalte Tenmoku Ojo de Perdiz y Ceniza Volante Natural  
**Categoría:** Alta Cerámica Tradicional Japonesa / Patrimonio Inmaterial de Kioto / Cerámica Kiyomizu-yaki / Alquimia del Fuego  
**Productos habituales:** Fichas de Maestros Alfareros Tradicionales, Certificados de Horno Tradicional de Kioto, Cuadernos de Catálogo de Cuencos de Té Chawan  
**Combinaciones recomendadas:** Wabi-Sabi, Japandi, Japanese Lacquer Raden, Japanese Woodblock Printing  
**Dificultad técnica:** Media | **Precio de referencia:** $1,500 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Horno Cerámico Kiyomizu Noborigama */
  --klyo-kiln-clay: #2A1F1B;
  --klyo-tenmoku-black: #141110;
  --klyo-pine-ash-green: #5E6953;
  --klyo-flame-ochre: #C87A3E;
  --klyo-iron-rust: #8C3224;
  --klyo-shino-white: #F4EFE6;
  --klyo-border-firebrick: 2px solid var(--klyo-flame-ochre);

  /* Tipografía */
  --klyo-font-kanji: "Shippori Mincho", "Cinzel", serif;
  --klyo-font-poetry: "Cormorant Garamond", serif;
  --klyo-font-record: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.klyo-kiln-chamber {
  background-color: var(--klyo-shino-white);
  color: var(--klyo-kiln-clay);
  font-family: var(--klyo-font-poetry);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 10px solid var(--klyo-kiln-clay);
  outline: 2px solid var(--klyo-flame-ochre);
  outline-offset: -8px;
  box-shadow: 0 18px 45px rgba(42, 31, 27, 0.25);
  background-image: 
    radial-gradient(circle at 50% 25%, rgba(200, 122, 62, 0.08) 0%, transparent 60%),
    linear-gradient(rgba(94, 105, 83, 0.04) 1px, transparent 1px);
  background-size: 100% 100%, 100% 28px;
}

@media print {
  .klyo-kiln-chamber {
    border-width: 6pt;
    outline-width: 1pt;
    outline-offset: -4pt;
    box-shadow: none;
    max-width: 100%;
    padding: 32pt 24pt;
    page-break-inside: avoid;
  }
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="klyo-chawan-card">
  <div class="klyo-seal-badge">✦ 清水焼 // NOBORIGAMA KYOTO AD 1640 ✦</div>
  <h3 class="klyo-piece-title">Cuenco de Té Chawan con Esmalte Tenmoku (Yuteki)</h3>
  <p class="klyo-firing-notes">Pieza modelada a mano en arcilla rica en óxido de hierro con vitrificación de ceniza de leña natural acumulada durante tres días continuos de fuego en atmósfera reductora.</p>
  <div class="klyo-kiln-specs">
    <div>TEMPERATURA DE CÚSPIDE: <strong>1,320 °C [CONO ORTON 11]</strong></div>
    <div>COMBUSTIBLE EXCLUSIVO: <strong>Pino Rojo Japonés (Akamatsu)</strong></div>
  </div>
  <button class="klyo-btn-inspect" type="button">CONTEMPLAR GOTAS DE ACEITE IRIDISCENTES</button>
</div>
```

```css
.klyo-chawan-card {
  background: #FFFDF9;
  border: 1px solid var(--klyo-flame-ochre);
  border-top: 6px solid var(--klyo-iron-rust);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px var(--klyo-kiln-clay);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.klyo-chawan-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--klyo-flame-ochre);
}

.klyo-seal-badge {
  font-family: var(--klyo-font-kanji);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--klyo-iron-rust);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.klyo-piece-title {
  font-family: var(--klyo-font-kanji);
  font-size: 24px;
  color: var(--klyo-kiln-clay);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.klyo-firing-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #4E403A;
  margin-bottom: 24px;
  text-align: justify;
}

.klyo-kiln-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--klyo-font-record);
  font-size: 11px;
  color: #72625A;
  border-top: 1px dashed rgba(200, 122, 62, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.klyo-kiln-specs strong {
  color: var(--klyo-iron-rust);
}

.klyo-btn-inspect {
  width: 100%;
  background: var(--klyo-kiln-clay);
  color: var(--klyo-shino-white);
  border: none;
  padding: 12px;
  font-family: var(--klyo-font-kanji);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.klyo-btn-inspect:hover {
  background: var(--klyo-flame-ochre);
  color: #000000;
}
```

---

## 🏆 ÍNDICE CONSOLIDADOR DE LOS 184 ESTILOS DEL SISTEMA DE DISEÑO
Con la adición del **Bloque 13 (Estilos 181 a 184)**, la enciclopedia maestra queda completada en su totalidad a lo largo de 13 volúmenes con **cero dependencias de Tailwind** y **100% CSS Vanilla Puro**:

* **Bloque 1 (`001–015`)**: Bento Grid, Swiss Style, Split-Screen, Abstract, Glassmorphism, Claymorphism, Heritage Serif, Grainy Organic, Terminal/Glitch, Dark Mode OLED, Retro Futurism, Editorial Fashion, Y2K, Duotone Impact, Monochromatic.
* **Bloque 2 (`016–030`)**: Urban Street, Cleantech, Riso Print, Apple Minimal, Playful Maximal, 3D Isometric, Bio-Digital, Digital Mesh, Literary Classic, Topographic, Tech Keynote, Neubrutalism, Bauhaus Modernism, Japandi, Cyber Neon.
* **Bloque 3 (`031–045`)**: Corporate Memphis, Retro Music, Barroco Digital, Tech-Noir, New Eco, Holographic, Architectural Blueprint, Kinetic Typography, Glitch Aesthetic, Paper Cut, Wabi-Sabi, Biophilic Luxury, Mineral & Crystalline, Data Noir, Cartographic.
* **Bloque 4 (`046–060`)**: Scientific Precision, De Stijl, Art Deco, Mid-Century Modern, Pop Art, Cyberpunk, Steampunk, Vaporwave, Memphis Milano, Brutalism, Neumorphism, Psychedelic, Gothic Dark Fantasy, Solar Punk, Grunge.
* **Bloque 5 (`061–075`)**: Constructivism, Art Nouveau, Space Age, Swiss Typographic Poster, Acid Graphics, Pixel Art, Low Poly 3D, Collage Art, Line Art Minimal, Vintage Travel Poster, Dark Academia, Light Academia, Cottagecore, Frutiger Aero, Synthwave 80s.
* **Bloque 6 (`076–090`)**: Skeuomorphism Classic, Flat Design 2.0, Glass-Card Modern, Corporate Clean, Luxury Minimal, Brutalist Web, Kawaii Pastel, Comic Book Pop, Vintage Botanical, Technical Schematic, Monochrome High Contrast, Neon Cyberpunk Noir, Risograph Dual Tone, Retro Arcade 8-Bit, Editorial Magazine Modern.
* **Bloque 7 (`091–105`)**: Scandinavian Hygge, Victorian Gothic, Industrial Loft, Afrofuturism, Tropicalia Brasil, Medieval Illuminated Manuscript, Film Noir Detective, Cybernetic Bio-Mesh, Mediterranean Terracotta, Nordic Frost Minimal, Desert Adobe Rustic, Zen Garden Monochrome, Retro Soviet Space Race, Renaissance Sfumato, Subsea Trench Oceanographic.
* **Bloque 8 (`106–120`)**: Vintage Celluloid Film, Hyper-Cleanroom Semiconductor, Traditional Copper Intaglio, Bio-Synthetic Mycelium, High-Altitude Astronomical Observatory, Medieval Guildhall, Modernist Concrete Water Towers, Deep-Ocean Trench Geology, Swiss Watch Caliber Anodization, Ancient Papyrology Archive, Severe Weather Radar, Classic Pianoforte Atelier, Particle Accelerator Vacuum, Raw Silk Textile Archive, Critical Care Intensive Medicine.
* **Bloque 9 (`121–135`)**: Tectonic Subduction Volcanology, Rare Earth Mining Metallurgy, Medieval Monastic Pharmacy, Hypersonic Wind Tunnel, Concrete Silo Brutalism, Cartographic Hydrology, Space Exploration Suit, Japanese Woodblock Printing, Cryogenic Quantum Computing Dilution Fridge, Vintage Watchmakers Bench, Ancient Cuneiform Clay Tablet, Nuclear Fusion Tokamak, Alpine Ski Resort Heritage, High-Frequency Trading Low-Latency, Ancient Maritime Lighthouse Optics.
* **Bloque 10 (`136–150`)**: Bio-Luminescent Deep Ocean Flora, Vintage Telegraph & Morse Wire Service, High-Altitude Glaciology & Ice Core Drilling, Traditional Copper Boiler Brewhouse, Archaeological Conservation Lab, High-Speed Railway Pantograph, Deep-Cave Speleology, Vintage Offset Printing Press, Space Habitation Module Architecture, Ancient Marble Inlay Atelier, Volumetric Acoustic Levitation, Century-Old Perfumery Steam Distillation, Sub-Orbital Spaceplane Telemetry, Medieval Alchemy Transmutation, High-Security Bank Vault Locking Mechanism.
* **Bloque 11 (`151–165`)**: Atmospheric Cirrus Cloud Lidar, Byzantine Imperial Gold Mosaic, Sub-Terra Neutrino Detector, Luxury Chassis Bespoke Coachbuilder, Hyperbaric Saturation Diving System, Ancient Leather Guild Bindery, Synchrotron X-Ray Crystallography, Japanese Lacquer Raden, Ultra-Centrifuge Enrichment Cascade, Ancient Roman Aqueduct Opus Caementicium, Satellite Solar Array Deployment, Traditional Copper Cheese Vat, Polar Station Geomagnetic Observatory, High-Altitude Winery Ampelography, Architectural Acoustic Phonon Metamaterial.
* **Bloque 12 (`166–180`)**: Deep-Bore Magma Caldera Sampling, High-Fidelity Vacuum Tube Amplifier, Ancient Silk Road Nomadic Yurt Textiles, Cryo-Electron Microscopy, Bespoke Sartorial Savile Row, Kinetic Sculptural Horology, Geothermal Power Turbine, Medieval Glass Stained Atelier, Hyper-Pressure Waterjet Cutting, High-Altitude Botanical Seed Vault, Ancient Bronze Bell Foundry, Supersonic Ramjet Air Intake, Traditional Wooden Clog Maker, Gravitational Wave Interferometer, High-End Cello Luthier Workshop.
* **Bloque 13 (`181–184`)**: Sub-Orbital Reusable Rocket Propulsion, Ancient Damascus Steel Forge, Exoplanet Direct Imaging Coronagraph, Traditional Kyoto Kiyomizu Ceramic Kiln.
