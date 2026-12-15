# DESIGN.md — BLOQUE 12: ESTILOS 166 A 180 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 166. DEEP-BORE MAGMA CALDERA SAMPLING (VOLCANIC CORING)
**Subtítulo:** Las Brocas de Diamante y Carburo de Tungsteno en Roca Ígnea a 900°C: Presurización Lítica, Muestreo de Cristales de Olivino y Gases Volátiles  
**Categoría:** Geotermia Ígnea Extrema / Muestreo Magmático Profundo / Vulcanología de Borde de Placa / Sondas de Lava  
**Productos habituales:** Fichas de Testigos de Lava Solidificada, Informes de Litología de Caldera Activa, Registros de Temperatura In Situ  
**Combinaciones recomendadas:** Tectonic Subduction Volcanology, Deep-Ocean Trench Geology, Tactical Mil-Spec  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Muestreo de Caldera Magmática */
  --caldera-basalt-core: #0C0A09;
  --caldera-magma-orange: #FF5722;
  --caldera-fumarole-yellow: #FFD600;
  --caldera-crust-charcoal: #1C1917;
  --caldera-olivine-green: #689F38;
  --caldera-steam-white: #F5F5F4;
  --caldera-border-drill: 2px solid var(--caldera-magma-orange);

  /* Tipografía */
  --caldera-font-telemetry: "Share Tech Mono", monospace;
  --caldera-font-heading: "Barlow Condensed", sans-serif;
  --caldera-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.caldera-coring-deck {
  background-color: var(--caldera-basalt-core);
  color: var(--caldera-steam-white);
  font-family: var(--caldera-font-body);
  padding: 64px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 14px solid var(--caldera-magma-orange);
  border-right: 1px solid rgba(255, 87, 34, 0.3);
  box-shadow: 0 20px 50px rgba(12, 10, 9, 0.95);
  background-image: 
    linear-gradient(rgba(255, 87, 34, 0.05) 1px, transparent 1px),
    linear-gradient(90deg, rgba(255, 214, 0, 0.03) 1px, transparent 1px);
  background-size: 28px 28px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="caldera-sample-card">
  <div class="caldera-header-strip">
    <span class="caldera-drill-id">PERFORACIÓN // SONDAJE IDDP-3 KRAFLA</span>
    <span class="caldera-temp-badge">875 °C EN PUNTA</span>
  </div>
  <h4 class="caldera-sample-title">Testigo Ígneo #MG-08 // Riolita Vidriosa</h4>
  <p class="caldera-sample-desc">Extracción a 2,140 metros de profundidad en contacto directo con magma silíceo fundido. Fenocristales de plagioclasa y piroxeno intactos.</p>
  <div class="caldera-telemetry-grid">
    <div class="caldera-metric-box">
      <span class="caldera-metric-lbl">PRESIÓN DE FONDO</span>
      <strong class="caldera-metric-val">142.8 BAR</strong>
    </div>
    <div class="caldera-metric-box">
      <span class="caldera-metric-lbl">CONTENIDO EN H₂O DISUELTA</span>
      <strong class="caldera-metric-val">5.4% PESO</strong>
    </div>
  </div>
  <button class="caldera-btn-extract" type="button">[RECUPERAR BROCA DE REFRIGERACIÓN NITROGENADA]</button>
</div>
```

```css
.caldera-sample-card {
  background: var(--caldera-crust-charcoal);
  border: 1px solid rgba(255, 87, 34, 0.35);
  border-left: 4px solid var(--caldera-fumarole-yellow);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(255, 87, 34, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.caldera-sample-card:hover {
  border-color: var(--caldera-magma-orange);
  box-shadow: 0 0 45px rgba(255, 87, 34, 0.3);
  transform: translateY(-2px);
}

.caldera-header-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(245, 245, 244, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--caldera-font-telemetry);
  font-size: 11px;
}

.caldera-drill-id {
  color: var(--caldera-fumarole-yellow);
  font-weight: 700;
}

.caldera-temp-badge {
  background: rgba(255, 87, 34, 0.15);
  color: var(--caldera-magma-orange);
  border: 1px solid var(--caldera-magma-orange);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.caldera-sample-title {
  font-family: var(--caldera-font-heading);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.caldera-sample-desc {
  font-size: 13px;
  line-height: 1.6;
  color: #A8A29E;
  margin-bottom: 22px;
}

.caldera-telemetry-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.caldera-metric-box {
  background: rgba(12, 10, 9, 0.7);
  border-left: 2px solid var(--caldera-magma-orange);
  padding: 8px 12px;
}

.caldera-metric-lbl {
  display: block;
  font-family: var(--caldera-font-telemetry);
  font-size: 9px;
  color: #78716C;
  margin-bottom: 4px;
}

.caldera-metric-val {
  font-family: var(--caldera-font-telemetry);
  font-size: 13px;
  color: #FFFFFF;
}

.caldera-btn-extract {
  width: 100%;
  background: transparent;
  color: var(--caldera-fumarole-yellow);
  border: 1px solid var(--caldera-fumarole-yellow);
  padding: 12px;
  font-family: var(--caldera-font-telemetry);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.caldera-btn-extract:hover {
  background: var(--caldera-fumarole-yellow);
  color: #000000;
  box-shadow: 0 0 25px var(--caldera-fumarole-yellow);
}
```

---

## 167. HIGH-FIDELITY VACUUM TUBE AMPLIFIER (OTL AUDIO DESIGN)
**Subtítulo:** Las Válvulas Triodo 300B y 845 a Caldeo Directo: Salida Sin Transformador (OTL), Filamento Incandescente y Calidez Harmónica de Clase A  
**Categoría:** Audiofilia Extrema Hi-Fi / Lutería Electrónica / Preamplificadores a Válvulas / Acústica Analógica  
**Productos habituales:** Fichas de Curvas de Transferencia Anódica, Certificados de Válvulas Emparejadas NOS, Manuales de Amplificadores OTL  
**Combinaciones recomendadas:** Vintage Automotive Gauges, Artisanal Distillery, Retro Music  
**Dificultad técnica:** Media | **Precio de referencia:** $1,500 – $3,900  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Amplificador Valvular OTL */
  --tube-chassis-anthracite: #121316;
  --tube-filament-amber: #FF9E1B;
  --tube-glow-orange: #FF5400;
  --tube-plate-graphite: #22252B;
  --tube-bias-cream: #F8F5EE;
  --tube-brass-socket: #C5A059;
  --tube-border-grid: 1px solid rgba(255, 158, 27, 0.35);

  /* Tipografía */
  --tube-font-plate: "Space Mono", monospace;
  --tube-font-badge: "Cinzel", "Baskerville", serif;
  --tube-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.tube-stage-deck {
  background-color: var(--tube-chassis-anthracite);
  color: var(--tube-bias-cream);
  font-family: var(--tube-font-body);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border-top: 8px solid var(--tube-brass-socket);
  border-bottom: 2px solid var(--tube-filament-amber);
  box-shadow: inset 0 0 60px rgba(0, 0, 0, 0.95), 0 20px 50px rgba(18, 19, 22, 0.9);
  background-image: 
    radial-gradient(circle at 50% 25%, rgba(255, 158, 27, 0.08) 0%, transparent 60%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="tube-module-card">
  <div class="tube-plate-banner">
    <span class="tube-valve-id">TRIODO // 300B DIRECT HEATED TRIODE</span>
    <span class="tube-class-pill">CLASE A PURA • SINGLE-ENDED</span>
  </div>
  <h3 class="tube-stage-title">Etapa de Potencia Monofónica 8W OTL</h3>
  <p class="tube-circuit-notes">Cero realimentación negativa global con polarización por batería de cátodo fijo y zócalos cerámicos con contactos de oro macizo.</p>
  <div class="tube-bias-specs">
    <div>TENSIÓN DE PLACA (Vp): <strong>425 V DC ESTABILIZADA</strong></div>
    <div>CORRIENTE DE REPOSO (Ip): <strong>72 mA CALIBRADA</strong></div>
  </div>
  <button class="tube-btn-bias" type="button">AUDITAR CORRIENTE DE POLARIZACIÓN (BIAS)</button>
</div>
```

```css
.tube-module-card {
  background: var(--tube-plate-graphite);
  border: 1px solid var(--tube-brass-socket);
  border-top: 4px solid var(--tube-filament-amber);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(255, 158, 27, 0.12);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.tube-module-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 0 0 45px rgba(255, 158, 27, 0.28);
  border-color: var(--tube-filament-amber);
}

.tube-plate-banner {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(248, 245, 238, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--tube-font-plate);
  font-size: 10px;
}

.tube-valve-id {
  color: var(--tube-filament-amber);
  font-weight: 700;
}

.tube-class-pill {
  background: rgba(197, 160, 89, 0.15);
  color: var(--tube-brass-socket);
  padding: 2px 6px;
  font-weight: 700;
}

.tube-stage-title {
  font-family: var(--tube-font-badge);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
}

.tube-circuit-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #A3A8B2;
  margin-bottom: 24px;
}

.tube-bias-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--tube-font-plate);
  font-size: 11px;
  color: #8C929E;
  border-top: 1px dashed rgba(197, 160, 89, 0.25);
  padding-top: 12px;
  margin-bottom: 24px;
}

.tube-bias-specs strong {
  color: var(--tube-filament-amber);
}

.tube-btn-bias {
  width: 100%;
  background: var(--tube-filament-amber);
  color: #000000;
  border: none;
  padding: 12px;
  font-family: var(--tube-font-badge);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.tube-btn-bias:hover {
  background: #FFAE42;
  box-shadow: 0 0 25px rgba(255, 174, 66, 0.6);
}
```

---

## 168. ANCIENT SILK ROAD NOMADIC YURT TEXTILES (FELT APPLIQUÉ)
**Subtítulo:** Las Alfombras de Fieltro Shyrdak de las Estepas de Tian Shan: Lana Prensada al Vapor, Motivos Zoomorfos y Tintes de Cochinilla y Nogal  
**Categoría:** Etnografía Textil / Alta Artesanía Nómada de Asia Central / Patrimonio Inmaterial UNESCO / Fieltro Tradicional  
**Productos habituales:** Fichas de Restauración de Tapices Nómadas, Catálogos de Motivos Shyrdak Kazajos, Certificados de Lana Virgen de Estepa  
**Combinaciones recomendadas:** Raw Silk Textile Archive, Medieval Guildhall, Heritage Serif  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Fieltro Nómada Shyrdak */
  --yurt-felt-cream: #F4EEDF;
  --yurt-cochineal-madder: #9E1F27;
  --yurt-steppe-indigo: #1C3F6E;
  --yurt-walnut-ochre: #B87333;
  --yurt-ash-charcoal: #2A2421;
  --yurt-cord-braid: 3px solid var(--yurt-cochineal-madder);

  /* Tipografía */
  --yurt-font-motif: "Cinzel", "Cinzel Decorative", serif;
  --yurt-font-narrative: "Cormorant Garamond", serif;
  --yurt-font-craft: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.yurt-steppe-tent {
  background-color: var(--yurt-felt-cream);
  color: var(--yurt-ash-charcoal);
  font-family: var(--yurt-font-narrative);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 10px double var(--yurt-cochineal-madder);
  outline: 2px solid var(--yurt-steppe-indigo);
  outline-offset: -8px;
  box-shadow: 0 18px 45px rgba(42, 36, 33, 0.2);
  background-image: 
    radial-gradient(circle at 50% 50%, rgba(184, 115, 51, 0.08) 0%, transparent 60%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="yurt-carpet-card">
  <div class="yurt-tribal-seal">✦ SHYRDAK // KYRGYZSTÁN TIAN SHAN ✦</div>
  <h3 class="yurt-carpet-title">Tapiz de Cuernos de Carnero (Muyuz)</h3>
  <p class="yurt-carpet-notes">Doble recorte simétrico en positivo y negativo de fieltro denso de lana de oveja de cola gorda, unido mediante cordoncillo trenzado a mano de pelo de camello.</p>
  <div class="yurt-material-specs">
    <div>DENSIDAD DEL FIELTRO: <strong>950 g/m² (Impermeable)</strong></div>
    <div>PIGMENTO ROJO: <strong>Raíz de Rubia Tintórea (Qizil)</strong></div>
  </div>
  <button class="yurt-btn-inspect" type="button">AUDITAR PUNTADA DE UNIÓN JEKE</button>
</div>
```

```css
.yurt-carpet-card {
  background: #FFFDF8;
  border: 2px solid var(--yurt-cochineal-madder);
  border-top: 6px solid var(--yurt-steppe-indigo);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px var(--yurt-ash-charcoal);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.yurt-carpet-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--yurt-cochineal-madder);
}

.yurt-tribal-seal {
  font-family: var(--yurt-font-motif);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--yurt-steppe-indigo);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.yurt-carpet-title {
  font-family: var(--yurt-font-motif);
  font-size: 24px;
  color: var(--yurt-ash-charcoal);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.yurt-carpet-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #4A403B;
  margin-bottom: 24px;
  text-align: justify;
}

.yurt-material-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--yurt-font-craft);
  font-size: 11px;
  color: #7A6D65;
  border-top: 1px dashed rgba(158, 31, 39, 0.3);
  padding-top: 12px;
  margin-bottom: 24px;
}

.yurt-material-specs strong {
  color: var(--yurt-cochineal-madder);
}

.yurt-btn-inspect {
  width: 100%;
  background: var(--yurt-cochineal-madder);
  color: var(--yurt-felt-cream);
  border: none;
  padding: 12px;
  font-family: var(--yurt-font-motif);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.yurt-btn-inspect:hover {
  background: var(--yurt-steppe-indigo);
  color: #FFFFFF;
}
```

---

## 169. CRYO-ELECTRON MICROSCOPY (SINGLE-PARTICLE TOMOGRAPHY)
**Subtítulo:** La Reconstrucción Tridimensional de Proteínas a Resolución de 1.5 Ångströms: Hielo Vítreo a -180°C, Haz de Electrones a 300 keV y Detectores K3  
**Categoría:** Biología Estructural / Nanobiología Molecular / Microscopía de Transmisión / Farmacología Avanzada  
**Productos habituales:** Fichas de Densidad Electrónica Cryo-EM, Registros de PDB de Complejos Macromoleculares, Mapas de Micrografías de Partícula Única  
**Combinaciones recomendadas:** Synchrotron X-Ray Crystallography, Bio-Digital, Scientific Precision  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,700  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Crio-Microscopía Electrónica */
  --cryoem-void-black: #04070D;
  --cryoem-beam-cyan: #00F0FF;
  --cryoem-grid-gold: #FFD54F;
  --cryoem-nitrogen-blue: #142238;
  --cryoem-density-white: #EBF4FC;
  --cryoem-contrast-violet: #8C52FF;
  --cryoem-border-column: 1px solid rgba(0, 240, 255, 0.35);

  /* Tipografía */
  --cryoem-font-angstrom: "JetBrains Mono", monospace;
  --cryoem-font-title: "Space Grotesk", sans-serif;
  --cryoem-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.cryoem-chamber-stage {
  background-color: var(--cryoem-void-black);
  color: var(--cryoem-density-white);
  font-family: var(--cryoem-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--cryoem-beam-cyan);
  box-shadow: inset 0 0 60px rgba(0, 240, 255, 0.08), 0 20px 50px rgba(4, 7, 13, 0.95);
  background-image: 
    radial-gradient(ellipse at 50% 15%, rgba(140, 82, 255, 0.1) 0%, transparent 60%),
    repeating-linear-gradient(0deg, rgba(0, 240, 255, 0.02) 0, rgba(0, 240, 255, 0.02) 2px, transparent 2px, transparent 32px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cryoem-density-card">
  <div class="cryoem-microscope-header">
    <span class="cryoem-titan-id">COLUMNA // TITAN KRIOS G4 [300 KEV]</span>
    <span class="cryoem-res-badge">RESOLUCIÓN: 1.48 Å FSC 0.143</span>
  </div>
  <h4 class="cryoem-target-protein">Receptor Ionotrópico de Glutamato Humano</h4>
  <div class="cryoem-stats-grid">
    <div class="cryoem-stat-cell">
      <span class="cryoem-stat-lbl">PARTÍCULAS ALINEADAS 3D</span>
      <strong class="cryoem-stat-val">342,180 CLASES</strong>
    </div>
    <div class="cryoem-stat-cell">
      <span class="cryoem-stat-lbl">DOSIS TOTAL ELECTRONES</span>
      <strong class="cryoem-stat-val">45 E⁻ / Å²</strong>
    </div>
  </div>
  <button class="cryoem-btn-reconstruct" type="button">[RECONSTRUIR MAPA DE DENSIDAD DE POTENCIAL COULOMBIANO]</button>
</div>
```

```css
.cryoem-density-card {
  background: var(--cryoem-nitrogen-blue);
  border: 1px solid var(--cryoem-beam-cyan);
  border-left: 4px solid var(--cryoem-grid-gold);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 240, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.cryoem-density-card:hover {
  border-color: var(--cryoem-grid-gold);
  box-shadow: 0 0 45px rgba(255, 213, 79, 0.3);
  transform: translateY(-2px);
}

.cryoem-microscope-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(235, 244, 252, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--cryoem-font-angstrom);
  font-size: 11px;
}

.cryoem-titan-id {
  color: var(--cryoem-beam-cyan);
  font-weight: 700;
}

.cryoem-res-badge {
  background: rgba(255, 213, 79, 0.15);
  color: var(--cryoem-grid-gold);
  border: 1px solid var(--cryoem-grid-gold);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.cryoem-target-protein {
  font-family: var(--cryoem-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.cryoem-stats-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.cryoem-stat-cell {
  background: rgba(4, 7, 13, 0.75);
  border-left: 2px solid var(--cryoem-beam-cyan);
  padding: 8px 12px;
}

.cryoem-stat-lbl {
  display: block;
  font-family: var(--cryoem-font-angstrom);
  font-size: 9px;
  color: #8CACC4;
  margin-bottom: 4px;
}

.cryoem-stat-val {
  font-family: var(--cryoem-font-angstrom);
  font-size: 13px;
  color: #FFFFFF;
}

.cryoem-btn-reconstruct {
  width: 100%;
  background: transparent;
  color: var(--cryoem-beam-cyan);
  border: 1px solid var(--cryoem-beam-cyan);
  padding: 12px;
  font-family: var(--cryoem-font-angstrom);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.cryoem-btn-reconstruct:hover {
  background: var(--cryoem-beam-cyan);
  color: var(--cryoem-void-black);
  box-shadow: 0 0 25px var(--cryoem-beam-cyan);
}
```

---

## 170. BESPOKE SARTORIAL SAVILE ROW (CHALK STRIPE FLANNEL)
**Subtítulo:** Las 60 Horas de Confección Artesanal en Tijera de Sastre: Franela de Lana Fox Brothers 400g, Hombrera Natural y Ojales de Manija Milanesa  
**Categoría:** Alta Sastrería a Medida / Elegancia Británica Mayfair / Tejidos Nobles / Pañería Histórica  
**Productos habituales:** Fichas de Medidas Anatómicas de Clientes de Sastrería, Registros de Pruebas de Frac y Traje de Raya Diplomática, Catálogos de Paños  
**Combinaciones recomendadas:** Heritage Serif, Luxury Horology, Artisanal Distillery  
**Dificultad técnica:** Media | **Precio de referencia:** $1,500 – $4,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Sastrería Savile Row */
  --sarto-flannel-navy: #131A24;
  --sarto-chalk-stripe: #D4DAE2;
  --sarto-bemberg-lining: #841B2D;
  --sarto-shear-brass: #C5A059;
  --sarto-tailor-charcoal: #1C222B;
  --sarto-border-basting: 1px dashed var(--sarto-chalk-stripe);

  /* Tipografía */
  --sarto-font-shears: "Cinzel", "Baskerville", serif;
  --sarto-font-order: "Space Mono", monospace;
  --sarto-font-narrative: "EB Garamond", serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.sarto-cutting-table {
  background-color: var(--sarto-flannel-navy);
  color: var(--sarto-chalk-stripe);
  font-family: var(--sarto-font-narrative);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--sarto-bemberg-lining);
  outline: 2px solid var(--sarto-shear-brass);
  outline-offset: -8px;
  box-shadow: 0 20px 50px rgba(19, 26, 36, 0.85);
  background-image: 
    repeating-linear-gradient(90deg, transparent 0, transparent 28px, rgba(212, 218, 226, 0.08) 28px, rgba(212, 218, 226, 0.08) 29px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="sarto-order-card">
  <div class="sarto-house-badge">✦ SAVILE ROW // LONDRES EST. 1806 ✦</div>
  <h3 class="sarto-garment-title">Traje Cruzado de Franela en Raya Diplomática</h3>
  <p class="sarto-bespoke-notes">Corte manual sobre patrón individual con entretela de crin de caballo flotante picada a mano y forro de seda cupro Bemberg teñido en burdeos.</p>
  <div class="sarto-measure-grid">
    <div>PAÑO: <strong>Fox Brothers West of England 380g</strong></div>
    <div>PRUEBAS TÉCNICAS: <strong>Baste Fitting + Forward Fitting</strong></div>
  </div>
  <button class="sarto-btn-measure" type="button">AUDITAR ARQUEO DE HOMBRO Y CAÍDA DE MANGA</button>
</div>
```

```css
.sarto-order-card {
  background: var(--sarto-tailor-charcoal);
  border: 1px solid var(--sarto-shear-brass);
  border-top: 5px solid var(--sarto-bemberg-lining);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px rgba(0, 0, 0, 0.85);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.sarto-order-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--sarto-shear-brass);
}

.sarto-house-badge {
  font-family: var(--sarto-font-shears);
  font-size: 11px;
  letter-spacing: 0.2em;
  color: var(--sarto-shear-brass);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.sarto-garment-title {
  font-family: var(--sarto-font-shears);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.sarto-bespoke-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #B0B8C4;
  margin-bottom: 24px;
  text-align: justify;
}

.sarto-measure-grid {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--sarto-font-order);
  font-size: 11px;
  color: #7E8896;
  border-top: 1px dashed rgba(212, 218, 226, 0.25);
  padding-top: 12px;
  margin-bottom: 24px;
}

.sarto-measure-grid strong {
  color: var(--sarto-chalk-stripe);
}

.sarto-btn-measure {
  width: 100%;
  background: var(--sarto-bemberg-lining);
  color: #FFFFFF;
  border: 1px solid var(--sarto-shear-brass);
  padding: 12px;
  font-family: var(--sarto-font-shears);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.sarto-btn-measure:hover {
  background: var(--sarto-shear-brass);
  color: #000000;
}
```

---

## 171. KINETIC SCULPTURAL HOROLOGY (SUSPENDED TOURBILLON)
**Subtítulo:** Las Esculturas Mecánicas Triaxiales Suspendidas en Esfera de Zafiro: Escape de Detente, Espiral Cilíndrica y Rodajes Volantes a 3 Hz  
**Categoría:** Alta Horología Escultórica / Piezas Únicas Independientes / Cinemática de Precisión / Jacob & Co & Greubel Forsey  
**Productos habituales:** Fichas de Calibres Cinemáticos 3D, Manuales de Ensamblaje de Jaulas Triaxiales de Titanio, Certificados de Escape Libre  
**Combinaciones recomendadas:** Grand Horology Grand Complications, Luxury Horology, Tech-Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,900 – $5,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Horología Cinemática */
  --sculpt-void-black: #08090C;
  --sculpt-sapphire-cyan: #00D2FF;
  --sculpt-cage-gold: #FFC107;
  --sculpt-bridges-rhodium: #D0D6DC;
  --sculpt-chassis-graphite: #15181E;
  --sculpt-balance-ruby: #D81B60;
  --sculpt-border-cage: 1px solid rgba(0, 210, 255, 0.35);

  /* Tipografía */
  --sculpt-font-tech: "Space Mono", monospace;
  --sculpt-font-title: "Cinzel", "Space Grotesk", sans-serif;
  --sculpt-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.sculpt-sapphire-dome {
  background-color: var(--sculpt-void-black);
  color: var(--sculpt-bridges-rhodium);
  font-family: var(--sculpt-font-body);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--sculpt-sapphire-cyan);
  box-shadow: inset 0 0 70px rgba(0, 210, 255, 0.08), 0 20px 50px rgba(8, 9, 12, 0.95);
  background-image: 
    radial-gradient(circle at center, rgba(255, 193, 7, 0.06) 0%, transparent 65%),
    repeating-radial-gradient(circle at center, rgba(0, 210, 255, 0.03) 0, rgba(0, 210, 255, 0.03) 2px, transparent 2px, transparent 40px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="sculpt-tourbillon-card">
  <div class="sculpt-axis-header">
    <span class="sculpt-cage-id">CALIBRE // CINETIQ-TRIAXIAL NO. 01/03</span>
    <span class="sculpt-speed-pill">ROTACIÓN: 24S / 48S / 180S</span>
  </div>
  <h3 class="sculpt-movement-title">Tourbillon Triaxial Suspendido en Vacío</h3>
  <p class="sculpt-escapement-notes">Jaula externa en titanio grado 5 biselada a mano con volante de inercia variable compensado por seis tornillos de oro macizo y espiral esférica.</p>
  <div class="sculpt-metrics-grid">
    <div>PESO JAULA TRIPLE: <strong>0.46 GRAMOS</strong></div>
    <div>RESERVA DE MARCHA: <strong>72 HORAS DOBLE BARRILETE</strong></div>
  </div>
  <button class="sculpt-btn-animate" type="button">CONTEMPLAR ROTACIÓN DEL EJE PRIMARIO</button>
</div>
```

```css
.sculpt-tourbillon-card {
  background: var(--sculpt-chassis-graphite);
  border: 1px solid var(--sculpt-sapphire-cyan);
  border-left: 4px solid var(--sculpt-cage-gold);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 210, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.sculpt-tourbillon-card:hover {
  border-color: var(--sculpt-cage-gold);
  box-shadow: 0 0 45px rgba(255, 193, 7, 0.3);
  transform: translateY(-2px);
}

.sculpt-axis-header {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(208, 214, 220, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--sculpt-font-tech);
  font-size: 10px;
}

.sculpt-cage-id {
  color: var(--sculpt-cage-gold);
  font-weight: 700;
}

.sculpt-speed-pill {
  background: rgba(0, 210, 255, 0.15);
  color: var(--sculpt-sapphire-cyan);
  padding: 2px 6px;
  font-weight: 700;
}

.sculpt-movement-title {
  font-family: var(--sculpt-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
}

.sculpt-escapement-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #9AA4B2;
  margin-bottom: 24px;
}

.sculpt-metrics-grid {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--sculpt-font-tech);
  font-size: 11px;
  color: #7A8492;
  border-top: 1px dashed rgba(0, 210, 255, 0.25);
  padding-top: 12px;
  margin-bottom: 24px;
}

.sculpt-metrics-grid strong {
  color: var(--sculpt-sapphire-cyan);
}

.sculpt-btn-animate {
  width: 100%;
  background: transparent;
  color: var(--sculpt-cage-gold);
  border: 1px solid var(--sculpt-cage-gold);
  padding: 12px;
  font-family: var(--sculpt-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.sculpt-btn-animate:hover {
  background: var(--sculpt-cage-gold);
  color: #000000;
  box-shadow: 0 0 25px var(--sculpt-cage-gold);
}
```

---

## 172. GEOTHERMAL POWER TURBINE (SUPERCRITICAL STEAM 500°C)
**Subtítulo:** La Expansión del Vapor Volcánico a 250 Bar: Álabes de Titanio Inconel 718, Separadores Ciclónicos de Humedad y Generación de Carga Base  
**Categoría:** Ingeniería Geotérmica Pesada / Turbomaquinaria de Vapor / Energías Renovables de Gran Escala / Krafla & Hellisheiði  
**Productos habituales:** Fichas de Balance Térmico de Turbinas de Vapor, Informes de Incrustaciones de Sílice en Álabes, Manuales de Condensadores Barométricos  
**Combinaciones recomendadas:** Deep-Well Geothermal, Nuclear Fusion Tokamak, Tactical Mil-Spec  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,600 – $4,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Turbina Geotérmica Supercrítica */
  --turb-casing-steel: #13171C;
  --turb-steam-cyan: #00E5FF;
  --turb-inconel-amber: #FF9800;
  --turb-volcanic-ash: #202630;
  --turb-pressure-gold: #FFD600;
  --turb-chassis-silver: #DDE4EB;
  --turb-border-flange: 2px solid var(--turb-inconel-amber);

  /* Tipografía */
  --turb-font-bar: "Share Tech Mono", monospace;
  --turb-font-title: "Barlow Condensed", sans-serif;
  --turb-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.turb-hall-deck {
  background-color: var(--turb-casing-steel);
  color: var(--turb-chassis-silver);
  font-family: var(--turb-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--turb-steam-cyan);
  box-shadow: 0 20px 50px rgba(19, 23, 28, 0.95);
  background-image: 
    linear-gradient(90deg, rgba(0, 229, 255, 0.04) 1px, transparent 1px);
  background-size: 32px 100%;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="turb-blade-card">
  <div class="turb-telemetry-banner">
    <span class="turb-unit-id">TURBINA // GEO-SUPERCRITICAL TG-02</span>
    <span class="turb-power-badge">POTENCIA: 65 MW ELÉCTRICOS</span>
  </div>
  <h4 class="turb-casing-heading">Rotor de Alta Presión de Aleación Inconel 718</h4>
  <div class="turb-steam-specs">
    <div class="turb-stat-box">
      <span class="turb-stat-lbl">ENTALPÍA ESPECÍFICA</span>
      <strong class="turb-stat-val">3,120 kJ/kg</strong>
    </div>
    <div class="turb-stat-box">
      <span class="turb-stat-lbl">FRACCIÓN DE GASES NO CONDENSABLES</span>
      <strong class="turb-stat-val">0.35% CO₂/H₂S</strong>
    </div>
  </div>
  <button class="turb-btn-monitor" type="button">[AUDITAR VIBRACIÓN RADIAL DE COJINETES A 3,000 RPM]</button>
</div>
```

```css
.turb-blade-card {
  background: var(--turb-volcanic-ash);
  border: 1px solid rgba(0, 229, 255, 0.3);
  border-left: 4px solid var(--turb-inconel-amber);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.8);
  position: relative;
  transition: all 0.2s ease;
}

.turb-blade-card:hover {
  border-color: var(--turb-steam-cyan);
  box-shadow: 0 0 35px rgba(0, 229, 255, 0.25);
  transform: translateY(-2px);
}

.turb-telemetry-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(221, 228, 235, 0.25);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--turb-font-bar);
  font-size: 11px;
}

.turb-unit-id {
  color: var(--turb-inconel-amber);
  font-weight: 700;
}

.turb-power-badge {
  background: rgba(0, 229, 255, 0.15);
  color: var(--turb-steam-cyan);
  border: 1px solid var(--turb-steam-cyan);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.turb-casing-heading {
  font-family: var(--turb-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.turb-steam-specs {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.turb-stat-box {
  background: rgba(19, 23, 28, 0.7);
  border-left: 2px solid var(--turb-steam-cyan);
  padding: 8px 12px;
}

.turb-stat-lbl {
  display: block;
  font-family: var(--turb-font-bar);
  font-size: 9px;
  color: #8C99A8;
  margin-bottom: 4px;
}

.turb-stat-val {
  font-family: var(--turb-font-bar);
  font-size: 13px;
  color: #FFFFFF;
}

.turb-btn-monitor {
  width: 100%;
  background: transparent;
  color: var(--turb-inconel-amber);
  border: 1px solid var(--turb-inconel-amber);
  padding: 12px;
  font-family: var(--turb-font-bar);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.turb-btn-monitor:hover {
  background: var(--turb-inconel-amber);
  color: #000000;
  box-shadow: 0 0 20px var(--turb-inconel-amber);
}
```

---

## 173. MEDIEVAL GLASS STAINED ATELIER (CHARTRES COBALT)
**Subtítulo:** Las Vidrieras Góticas de Grisalla y Plomo de 1220: Azul Cobalto de Chartres, Vidrio Soplado en Cilindro y Fuego de Mufla  
**Categoría:** Vidrieras Sacras / Patrimonio Catedralicio Gótico / Alquimia del Vidrio / Bellas Artes Monumentales  
**Productos habituales:** Fichas de Restauración de Vidrieras Góticas, Estudios de Colorimetría Óptica de Cobalto Medieval, Cartografías de Paneles de Plomo  
**Combinaciones recomendadas:** Byzantine Imperial Gold Mosaic, Monastic Scriptorium, Heritage Serif  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Vidrieras de Chartres */
  --chartres-lead-casing: #151619;
  --chartres-cobalt-blue: #0E3A94;
  --chartres-ruby-flashed: #9B111E;
  --chartres-amber-silver: #E6A119;
  --chartres-limestone-pale: #F2EBD9;
  --chartres-grisaille-iron: #3D2D24;
  --chartres-border-lead: 3px solid var(--chartres-lead-casing);

  /* Tipografía */
  --chartres-font-basilica: "Cinzel", "Cinzel Decorative", serif;
  --chartres-font-script: "EB Garamond", serif;
  --chartres-font-catalog: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.chartres-cathedral-clerestory {
  background-color: var(--chartres-lead-casing);
  color: var(--chartres-limestone-pale);
  font-family: var(--chartres-font-script);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 12px solid var(--chartres-lead-casing);
  outline: 3px solid var(--chartres-cobalt-blue);
  outline-offset: -8px;
  box-shadow: 0 20px 50px rgba(21, 22, 25, 0.9);
  background-image: 
    radial-gradient(circle at 50% 25%, rgba(14, 58, 148, 0.18) 0%, transparent 60%),
    repeating-linear-gradient(45deg, rgba(155, 17, 30, 0.04) 0, rgba(155, 17, 30, 0.04) 2px, transparent 2px, transparent 18px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="chartres-lancet-card">
  <div class="chartres-rose-stamp">✦ CATEDRAL DE CHARTRES // AD 1220 ✦</div>
  <h3 class="chartres-panel-title">Lanceta de Notre-Dame de la Belle-Verrière</h3>
  <p class="chartres-panel-desc">Ensamblaje manual sobre red de verguetas de hierro con vidrio teñido en masa mediante sales de cobalto puro y pintura de grisalla al óxido de hierro cocida a 650°C.</p>
  <div class="chartres-optical-specs">
    <div>ESPESOR DEL VIDRIO: <strong>4.5 mm (Irregular Soplado)</strong></div>
    <div>LONGITUD DE ONDA PICO: <strong>450 nm [Azul Profundo]</strong></div>
  </div>
  <button class="chartres-btn-illuminate" type="button">PROYECTAR LUZ SOLAR DE MEDIODÍA A TRAVÉS DEL VIDRIO</button>
</div>
```

```css
.chartres-lancet-card {
  background: #1B1D22;
  border: 1px solid var(--chartres-cobalt-blue);
  border-top: 5px solid var(--chartres-ruby-flashed);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px rgba(0, 0, 0, 0.85);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.chartres-lancet-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--chartres-cobalt-blue);
  border-color: var(--chartres-amber-silver);
}

.chartres-rose-stamp {
  font-family: var(--chartres-font-basilica);
  font-size: 11px;
  letter-spacing: 0.2em;
  color: var(--chartres-amber-silver);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.chartres-panel-title {
  font-family: var(--chartres-font-basilica);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.chartres-panel-desc {
  font-size: 14px;
  line-height: 1.7;
  color: #CBD2DE;
  margin-bottom: 24px;
  text-align: justify;
}

.chartres-optical-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--chartres-font-catalog);
  font-size: 11px;
  color: #8C96A8;
  border-top: 1px dashed rgba(14, 58, 148, 0.4);
  padding-top: 12px;
  margin-bottom: 24px;
}

.chartres-optical-specs strong {
  color: var(--chartres-amber-silver);
}

.chartres-btn-illuminate {
  width: 100%;
  background: var(--chartres-cobalt-blue);
  color: #FFFFFF;
  border: none;
  padding: 12px;
  font-family: var(--chartres-font-basilica);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.chartres-btn-illuminate:hover {
  background: var(--chartres-ruby-flashed);
  box-shadow: 0 0 25px rgba(155, 17, 30, 0.6);
}
```

---

## 174. HYPER-PRESSURE WATERJET CUTTING (6000 BAR ABRASIVE)
**Subtítulo:** El Chorro Supersónico de Agua y Granate a Mach 3: Bombas de Émbolo Cerámico, Orificio de Diamante de 0.28 mm y Corte en Acero de 150 mm  
**Categoría:** Fabricación Hidroabrasiva / Mecanizado de Extrema Precisión / Máquinas-Herramienta Industriales / Robótica de Corte Frío  
**Productos habituales:** Fichas de Calibración de Boquillas de Zafiro/Diamante, Certificados de Rugosidad Superficial Ra 1.6, Informes de Corte Hidroabrasivo  
**Combinaciones recomendadas:** Tactical Mil-Spec, Tech-Noir, Particle Accelerator Vacuum  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,500 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Corte por Agua a Hiperpresión */
  --waterjet-tank-dark: #0D1117;
  --waterjet-stream-cyan: #00F5FF;
  --waterjet-garnet-ruby: #C62828;
  --waterjet-steel-slat: #21262D;
  --waterjet-spray-mist: #E6EDF3;
  --waterjet-warning-amber: #FFB300;
  --waterjet-border-nozzle: 2px solid var(--waterjet-stream-cyan);

  /* Tipografía */
  --waterjet-font-psi: "Share Tech Mono", monospace;
  --waterjet-font-header: "Barlow Condensed", sans-serif;
  --waterjet-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.waterjet-basin-deck {
  background-color: var(--waterjet-tank-dark);
  color: var(--waterjet-spray-mist);
  font-family: var(--waterjet-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--waterjet-stream-cyan);
  box-shadow: 0 16px 45px rgba(13, 17, 23, 0.95);
  background-image: 
    linear-gradient(90deg, rgba(0, 245, 255, 0.04) 1px, transparent 1px);
  background-size: 24px 100%;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="waterjet-nozzle-card">
  <div class="waterjet-pressure-strip">
    <span class="waterjet-station-code">CABEZAL CNC // KMT PRO-III 6000 BAR</span>
    <span class="waterjet-speed-pill">MACH 3.2 [1,020 M/S]</span>
  </div>
  <h4 class="waterjet-cutting-title">Corte Frío de Placa de Titanio Ti-6Al-4V</h4>
  <div class="waterjet-parameters-grid">
    <div class="waterjet-param-cell">
      <span class="waterjet-param-lbl">PRESIÓN DE AGUA PURA</span>
      <strong class="waterjet-param-val">6,200 BAR [90,000 PSI]</strong>
    </div>
    <div class="waterjet-param-cell">
      <span class="waterjet-param-lbl">CAUDAL ABRASIVO GRANATE</span>
      <strong class="waterjet-param-val">450 G/MIN [MESH 80]</strong>
    </div>
  </div>
  <button class="waterjet-btn-pierce" type="button">[INICIAR PERFORACIÓN POR CHORRO ULTRARRÁPIDO]</button>
</div>
```

```css
.waterjet-nozzle-card {
  background: var(--waterjet-steel-slat);
  border: 1px solid rgba(0, 245, 255, 0.35);
  border-left: 4px solid var(--waterjet-garnet-ruby);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.85);
  position: relative;
  transition: all 0.2s ease;
}

.waterjet-nozzle-card:hover {
  border-color: var(--waterjet-stream-cyan);
  box-shadow: 0 0 35px rgba(0, 245, 255, 0.25);
  transform: translateY(-2px);
}

.waterjet-pressure-strip {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(230, 237, 243, 0.25);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--waterjet-font-psi);
  font-size: 11px;
}

.waterjet-station-code {
  color: var(--waterjet-stream-cyan);
  font-weight: 700;
}

.waterjet-speed-pill {
  background: rgba(198, 40, 40, 0.2);
  color: #FF5252;
  border: 1px solid var(--waterjet-garnet-ruby);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.waterjet-cutting-title {
  font-family: var(--waterjet-font-header);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.waterjet-parameters-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.waterjet-param-cell {
  background: rgba(13, 17, 23, 0.7);
  border-left: 2px solid var(--waterjet-stream-cyan);
  padding: 8px 12px;
}

.waterjet-param-lbl {
  display: block;
  font-family: var(--waterjet-font-psi);
  font-size: 9px;
  color: #8B949E;
  margin-bottom: 4px;
}

.waterjet-param-val {
  font-family: var(--waterjet-font-psi);
  font-size: 13px;
  color: #FFFFFF;
}

.waterjet-btn-pierce {
  width: 100%;
  background: transparent;
  color: var(--waterjet-stream-cyan);
  border: 1px solid var(--waterjet-stream-cyan);
  padding: 12px;
  font-family: var(--waterjet-font-psi);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.waterjet-btn-pierce:hover {
  background: var(--waterjet-stream-cyan);
  color: #000000;
  box-shadow: 0 0 20px var(--waterjet-stream-cyan);
}
```

---

## 175. HIGH-ALTITUDE BOTANICAL SEED VAULT (SVALBARD PERMAFROST)
**Subtítulo:** El Arca Genética Global a -18°C en el Archipiélago de Spitsbergen: Bolsas de Papel Aluminio Herméticas, 130 Metros Bajo la Montaña y Cero Humedad  
**Categoría:** Conservación Genética Global / Bancos de Germoplasma / Seguridad Alimentaria Planetaria / Arquitectura Polar Ártica  
**Productos habituales:** Fichas de Accesión de Variedades de Semillas Silvestres, Informes de Viabilidad de Germinación a 100 Años, Certificados de Depósito Svalbard  
**Combinaciones recomendadas:** Polar Icebreaker, High-Altitude Glaciology, Botanical  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Bóveda de Semillas Svalbard */
  --sval-permafrost-dark: #0B1118;
  --sval-ice-crystal: #EAF4FA;
  --sval-mylar-silver: #CCD6E0;
  --sval-seed-wheat: #C9A86A;
  --sval-arctic-cyan: #00E5FF;
  --sval-mountain-rock: #1D2530;
  --sval-border-frost: 1px solid rgba(0, 229, 255, 0.35);

  /* Tipografía */
  --sval-font-specimen: "Share Tech Mono", monospace;
  --sval-font-taxon: "Space Grotesk", sans-serif;
  --sval-font-latin: "Cormorant Garamond", serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.sval-vault-portal {
  background-color: var(--sval-permafrost-dark);
  color: var(--sval-ice-crystal);
  font-family: var(--sval-font-taxon);
  padding: 64px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--sval-arctic-cyan);
  box-shadow: inset 0 0 60px rgba(0, 229, 255, 0.08), 0 20px 50px rgba(11, 17, 24, 0.95);
  background-image: 
    linear-gradient(180deg, rgba(0, 229, 255, 0.03) 1px, transparent 1px);
  background-size: 100% 28px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="sval-accession-card">
  <div class="sval-meta-header">
    <span class="sval-vault-code">DEPÓSITO // SVALBARD CÁMARA 02 [FILA 14]</span>
    <span class="sval-temp-pill">-18.0 °C CONSTANTE</span>
  </div>
  <h4 class="sval-specimen-name">Triticum Dicoccum // Trigo Escanda Silvestre</h4>
  <p class="sval-taxon-latin">*Varietas antiqua montium Caucasiorum ad siccitatem et algorem extrema resistens.*</p>
  <div class="sval-storage-cluster">
    <div class="sval-cluster-unit">
      <span class="sval-cluster-lbl">CONTENIDO EN SEMILLAS</span>
      <strong class="sval-cluster-val">500 GRANOS [SOBRE MYLAR]</strong>
    </div>
    <div class="sval-cluster-unit">
      <span class="sval-cluster-lbl">HUMEDAD RELATIVA ENVASE</span>
      <strong class="sval-cluster-val">&lt; 4.0% EQUILIBRADA</strong>
    </div>
  </div>
  <button class="sval-btn-audit" type="button">[AUDITAR INTEGRIDAD DE SELLADO TÉRMICO AL VACÍO]</button>
</div>
```

```css
.sval-accession-card {
  background: var(--sval-mountain-rock);
  border: 1px solid var(--sval-arctic-cyan);
  border-left: 4px solid var(--sval-seed-wheat);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 229, 255, 0.12);
  position: relative;
  transition: all 0.25s ease;
}

.sval-accession-card:hover {
  border-color: var(--sval-seed-wheat);
  box-shadow: 0 0 45px rgba(201, 168, 106, 0.25);
  transform: translateY(-2px);
}

.sval-meta-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(234, 244, 250, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--sval-font-specimen);
  font-size: 11px;
}

.sval-vault-code {
  color: var(--sval-arctic-cyan);
  font-weight: 700;
}

.sval-temp-pill {
  background: rgba(0, 229, 255, 0.15);
  color: var(--sval-arctic-cyan);
  border: 1px solid var(--sval-arctic-cyan);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.sval-specimen-name {
  font-family: var(--sval-font-taxon);
  font-size: 20px;
  color: #FFFFFF;
  margin: 0 0 6px 0;
  letter-spacing: 0.02em;
}

.sval-taxon-latin {
  font-family: var(--sval-font-latin);
  font-size: 14px;
  color: #A6BAC8;
  font-style: italic;
  margin: 0 0 20px 0;
}

.sval-storage-cluster {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.sval-cluster-unit {
  background: rgba(11, 17, 24, 0.7);
  border-left: 2px solid var(--sval-seed-wheat);
  padding: 8px 12px;
}

.sval-cluster-lbl {
  display: block;
  font-family: var(--sval-font-specimen);
  font-size: 9px;
  color: #7A90A2;
  margin-bottom: 4px;
}

.sval-cluster-val {
  font-family: var(--sval-font-specimen);
  font-size: 13px;
  color: #FFFFFF;
}

.sval-btn-audit {
  width: 100%;
  background: transparent;
  color: var(--sval-arctic-cyan);
  border: 1px solid var(--sval-arctic-cyan);
  padding: 12px;
  font-family: var(--sval-font-specimen);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.sval-btn-audit:hover {
  background: var(--sval-arctic-cyan);
  color: var(--sval-permafrost-dark);
  box-shadow: 0 0 20px var(--sval-arctic-cyan);
}
```

---

## 176. ANCIENT BRONZE BELL FOUNDRY (CAMPANOLOGY HARMONICS)
**Subtítulo:** Las 15 Toneladas de Bronce de Campana al 78/22 de Cobre y Estaño: Vaciado en Fosa de Arena, Temple Acústico y Tono Nominal Ecléctico  
**Categoría:** Campanología Sacra / Metalurgia de Bronce Tradicional / Acústica Monumental / Fundición Centenaria  
**Productos habituales:** Fichas de Afinación de Campanas de Catedral, Estudios de Armónicos Menores y Mayores (Hum / Prime / Tierce), Certificados de Fundición  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Classic Pianoforte Atelier  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Fundición de Campanas de Bronce */
  --bell-foundry-char: #191410;
  --bell-bronze-warm: #C8823B;
  --bell-copper-raw: #8A4822;
  --bell-sand-mould: #EFE4D2;
  --bell-resonance-gold: #FFC107;
  --bell-soot-dark: #2B2119;
  --bell-border-casting: 2px solid var(--bell-bronze-warm);

  /* Tipografía */
  --bell-font-inscription: "Cinzel", "Cinzel Decorative", serif;
  --bell-font-hz: "Space Mono", monospace;
  --bell-font-history: "Cormorant Garamond", serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.bell-foundry-pit {
  background-color: var(--bell-sand-mould);
  color: var(--bell-soot-dark);
  font-family: var(--bell-font-history);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 10px solid var(--bell-soot-dark);
  outline: 2px solid var(--bell-bronze-warm);
  outline-offset: -8px;
  box-shadow: 0 18px 45px rgba(43, 33, 25, 0.25);
  background-image: 
    radial-gradient(circle at 50% 20%, rgba(200, 130, 59, 0.12) 0%, transparent 60%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bell-casting-card">
  <div class="bell-dedication-ribbon">✦ FUNDICIÓN SACRA // TALLER DE NOTRE-DAME ✦</div>
  <h3 class="bell-name-title">Gran Campana Bourdon en Fa Sostenido</h3>
  <p class="bell-casting-notes">Colada en bronce sonoro (*campana metal*) con aleación pura 78% cobre electrolítico y 22% estaño de Malasia, desmoldada tras 14 días de enfriamiento bajo tierra.</p>
  <div class="bell-acoustics-specs">
    <div>TONO FUNDAMENTAL (PRIME): <strong>185.0 HZ (Fa#2)</strong></div>
    <div>HUM TONE SUBARMÓNICO: <strong>92.5 HZ [Octava Baja Pura]</strong></div>
  </div>
  <button class="bell-btn-strike" type="button">PERCUTIR CON BADANA DE HIERRO FORJADO</button>
</div>
```

```css
.bell-casting-card {
  background: #FFFDF9;
  border: 1px solid var(--bell-bronze-warm);
  border-top: 6px solid var(--bell-copper-raw);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px var(--bell-soot-dark);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.bell-casting-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--bell-bronze-warm);
}

.bell-dedication-ribbon {
  font-family: var(--bell-font-inscription);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--bell-copper-raw);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.bell-name-title {
  font-family: var(--bell-font-inscription);
  font-size: 24px;
  color: var(--bell-soot-dark);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.bell-casting-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #4A3E34;
  margin-bottom: 24px;
  text-align: justify;
}

.bell-acoustics-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--bell-font-hz);
  font-size: 11px;
  color: #7A695C;
  border-top: 1px dashed rgba(200, 130, 59, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.bell-acoustics-specs strong {
  color: var(--bell-copper-raw);
}

.bell-btn-strike {
  width: 100%;
  background: var(--bell-bronze-warm);
  color: #FFFFFF;
  border: none;
  padding: 12px;
  font-family: var(--bell-font-inscription);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.bell-btn-strike:hover {
  background: var(--bell-copper-raw);
}
```

---

## 177. SUPERSONIC RAMJET AIR INTAKE (CONICAL SHOCKWAVE)
**Subtítulo:** La Compresión de Aire Sin Piezas Móviles a Mach 4: Cono Central de Choque Cónico, Difusores Supersónicos y Aisladores de Aumento de Presión  
**Categoría:** Propulsión Aerospacial Avanzada / Motores Ramjet / Dinámica de Choque de Gases / Aeronáutica Militar  
**Productos habituales:** Fichas de Eficiencia de Recuperación de Presión de Entrada, Mapas de Oscilaciones de Choque (*Buzzing*), Informes CFD Aerotérmicos  
**Combinaciones recomendadas:** Hypersonic Wind Tunnel, Aerospace HUD, Tactical Mil-Spec  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Toma de Aire Ramjet */
  --ramjet-chassis-dark: #080A0E;
  --ramjet-shock-orange: #FF3D00;
  --ramjet-mach-cyan: #00E5FF;
  --ramjet-pressure-amber: #FFD600;
  --ramjet-diffuser-slate: #161C26;
  --ramjet-titanium-bright: #E2E8F0;
  --ramjet-border-lip: 1px solid rgba(255, 61, 0, 0.4);

  /* Tipografía */
  --ramjet-font-mach: "Share Tech Mono", monospace;
  --ramjet-font-title: "Barlow Condensed", sans-serif;
  --ramjet-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.ramjet-inlet-deck {
  background-color: var(--ramjet-chassis-dark);
  color: var(--ramjet-titanium-bright);
  font-family: var(--ramjet-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--ramjet-shock-orange);
  box-shadow: 0 20px 50px rgba(8, 10, 14, 0.95);
  background-image: 
    linear-gradient(45deg, rgba(255, 61, 0, 0.05) 1px, transparent 1px),
    linear-gradient(-45deg, rgba(0, 229, 255, 0.05) 1px, transparent 1px);
  background-size: 24px 24px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="ramjet-shock-card">
  <div class="ramjet-intake-meta">
    <span class="ramjet-cone-id">DIFUSOR // ENTRADA MACH 3.8</span>
    <span class="ramjet-status-pill">CHOQUE: FIJADO EN LABIO</span>
  </div>
  <h4 class="ramjet-inlet-title">Cono Central Traslacional Axisimétrico</h4>
  <div class="ramjet-pressure-quad">
    <div class="ramjet-quad-cell">
      <span class="ramjet-quad-lbl">RECUPERACIÓN DE PRESIÓN TOTAL</span>
      <strong class="ramjet-quad-val">88.4% MIL-E-5007D</strong>
    </div>
    <div class="ramjet-quad-cell">
      <span class="ramjet-quad-lbl">TEMPERATURA COMBUSTIÓN</span>
      <strong class="ramjet-quad-val">2,150 K (+1,877 °C)</strong>
    </div>
  </div>
  <button class="ramjet-btn-adjust" type="button">[AJUSTAR POSICIÓN AXIAL DEL CONO 12 MM]</button>
</div>
```

```css
.ramjet-shock-card {
  background: var(--ramjet-diffuser-slate);
  border: 1px solid var(--ramjet-mach-cyan);
  border-left: 4px solid var(--ramjet-shock-orange);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(255, 61, 0, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.ramjet-shock-card:hover {
  border-color: var(--ramjet-pressure-amber);
  box-shadow: 0 0 45px rgba(255, 214, 0, 0.25);
  transform: translateY(-2px);
}

.ramjet-intake-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(226, 232, 240, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--ramjet-font-mach);
  font-size: 11px;
}

.ramjet-cone-id {
  color: var(--ramjet-pressure-amber);
  font-weight: 700;
}

.ramjet-status-pill {
  background: rgba(255, 61, 0, 0.15);
  color: var(--ramjet-shock-orange);
  border: 1px solid var(--ramjet-shock-orange);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.ramjet-inlet-title {
  font-family: var(--ramjet-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.ramjet-pressure-quad {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.ramjet-quad-cell {
  background: rgba(8, 10, 14, 0.7);
  border-left: 2px solid var(--ramjet-mach-cyan);
  padding: 8px 12px;
}

.ramjet-quad-lbl {
  display: block;
  font-family: var(--ramjet-font-mach);
  font-size: 9px;
  color: #8C9CAE;
  margin-bottom: 4px;
}

.ramjet-quad-val {
  font-family: var(--ramjet-font-mach);
  font-size: 13px;
  color: #FFFFFF;
}

.ramjet-btn-adjust {
  width: 100%;
  background: transparent;
  color: var(--ramjet-shock-orange);
  border: 1px solid var(--ramjet-shock-orange);
  padding: 12px;
  font-family: var(--ramjet-font-mach);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.ramjet-btn-adjust:hover {
  background: var(--ramjet-shock-orange);
  color: #000000;
  box-shadow: 0 0 20px var(--ramjet-shock-orange);
}
```

---

## 178. TRADITIONAL WOODEN CLOG MAKER (KLOMPEN MAKERIJ)
**Subtítulo:** Las Gubias Curvas y el Álamo Húmedo de los Países Bajos: Zuecos Tallados a Mano, Secado en Cordel y Acabado con Aceite de Linaza  
**Categoría:** Etnografía Rural Europea / Artesanía en Madera / Calzado Tradicional / Cultura Fluvial Holandesa  
**Productos habituales:** Fichas de Fabricación de Zuecos Tradicionales, Catálogos de Herramientas de Tallador (Lepelmes), Certificados de Artesano de Pólder  
**Combinaciones recomendadas:** Traditional Copper Cheese Vat, Grainy Organic, Wabi-Sabi  
**Dificultad técnica:** Baja | **Precio de referencia:** $1,100 – $2,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Taller de Zuecos Klompen */
  --clog-poplar-pale: #F4EAD4;
  --clog-wood-grain: #D8BF96;
  --clog-gouged-oak: #3D291A;
  --clog-linseed-amber: #C8822A;
  --clog-dike-clay: #211913;
  --clog-border-chisel: 2px solid var(--clog-gouged-oak);

  /* Tipografía */
  --clog-font-stamp: "Cinzel", "Baskerville", serif;
  --clog-font-craft: "Space Mono", monospace;
  --clog-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.clog-workshop-bench {
  background-color: var(--clog-poplar-pale);
  color: var(--clog-gouged-oak);
  font-family: var(--clog-font-body);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 14px solid var(--clog-linseed-amber);
  outline: 1px solid rgba(61, 41, 26, 0.3);
  outline-offset: -8px;
  box-shadow: 0 16px 45px rgba(33, 25, 19, 0.15);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="clog-shaping-card">
  <div class="clog-artisan-header">
    <span class="clog-guild-mark">AMSTERDAM // PÓLDER WORKSHOP AD 1890</span>
    <span class="clog-wood-type">ÁLAMO BLANCO HOLANDÉS</span>
  </div>
  <h3 class="clog-model-title">Zueco Clásico de Granja Talla 43</h3>
  <p class="clog-notes">Vaciado interior mediante cuchillo de cuchara (paaldolk) sobre bloque verde sin nudos con suela arqueada para aislamiento térmico del suelo helado.</p>
  <div class="clog-drying-specs">
    <div>PESO TRAS SECADO: <strong>480 g (Por Pieza)</strong></div>
    <div>TIEMPO DE CURADO EN HANGAR: <strong>4 SEMANAS AL AIRE</strong></div>
  </div>
  <button class="clog-btn-oil" type="button">APLICAR CAPA FINAL DE ACEITE DE LINAZA CALIENTE</button>
</div>
```

```css
.clog-shaping-card {
  background: #FFFDF8;
  border: 1px solid var(--clog-wood-grain);
  border-top: 5px solid var(--clog-linseed-amber);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--clog-gouged-oak);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.clog-shaping-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--clog-linseed-amber);
}

.clog-artisan-header {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(61, 41, 26, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--clog-font-craft);
  font-size: 10px;
}

.clog-guild-mark {
  color: var(--clog-linseed-amber);
  font-weight: 700;
}

.clog-wood-type {
  background: rgba(200, 130, 42, 0.15);
  color: var(--clog-gouged-oak);
  padding: 2px 6px;
  font-weight: 700;
}

.clog-model-title {
  font-family: var(--clog-font-stamp);
  font-size: 22px;
  color: var(--clog-dike-clay);
  margin: 0 0 14px 0;
  line-height: 1.25;
}

.clog-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #5A483B;
  margin-bottom: 24px;
}

.clog-drying-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--clog-font-craft);
  font-size: 11px;
  color: #7A695C;
  border-top: 1px dashed rgba(61, 41, 26, 0.25);
  padding-top: 12px;
  margin-bottom: 24px;
}

.clog-drying-specs strong {
  color: var(--clog-linseed-amber);
}

.clog-btn-oil {
  width: 100%;
  background: var(--clog-gouged-oak);
  color: var(--clog-poplar-pale);
  border: none;
  padding: 12px;
  font-family: var(--clog-font-stamp);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.clog-btn-oil:hover {
  background: var(--clog-linseed-amber);
  color: #000000;
}
```

---

## 179. GRAVITATIONAL WAVE INTERFEROMETER (SUSPENDED SILICA OPTICS)
**Subtítulo:** La Medición de Deformaciones de 10⁻²¹ Metros: Espejos Monolíticos de Sílice Fundida de 40 kg, Fibra de 0.4 mm y Láser Nd:YAG de 200W  
**Categoría:** Astrofísica Relativista / Metrología Subatómica / Ondas Gravitacionales / Observatorios LIGO & Virgo  
**Productos habituales:** Fichas de Eventos de Fusión de Agujeros Negros (GW150914), Informes de Ruido Sísmico y Cuántico, Registros de Espejos Suspendidos  
**Combinaciones recomendadas:** Quantum Optics Lab, High-Altitude Astronomical Observatory, Particle Accelerator Vacuum  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,900 – $4,900  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Interferómetro de Ondas Gravitacionales */
  --gw-tunnel-void: #030508;
  --gw-laser-infra: #00F5FF;
  --gw-chirp-purple: #D500F9;
  --gw-mirror-silica: #E8F4FC;
  --gw-pendulum-gray: #161D27;
  --gw-strain-gold: #FFD54F;
  --gw-border-arm: 1px solid rgba(0, 245, 255, 0.35);

  /* Tipografía */
  --gw-font-strain: "JetBrains Mono", monospace;
  --gw-font-title: "Space Grotesk", sans-serif;
  --gw-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.gw-isolation-tunnel {
  background-color: var(--gw-tunnel-void);
  color: var(--gw-mirror-silica);
  font-family: var(--gw-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--gw-laser-infra);
  box-shadow: inset 0 0 60px rgba(0, 245, 255, 0.08), 0 20px 50px rgba(3, 5, 8, 0.95);
  background-image: 
    radial-gradient(circle at center, rgba(213, 0, 249, 0.08) 0%, transparent 60%),
    repeating-linear-gradient(180deg, rgba(0, 245, 255, 0.03) 0, rgba(0, 245, 255, 0.03) 2px, transparent 2px, transparent 36px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="gw-detection-card">
  <div class="gw-detector-banner">
    <span class="gw-site-id">LIGO // BRAZO X 4.0 KM [HANFORD]</span>
    <span class="gw-strain-badge">SENSIBILIDAD: h ~ 10⁻²³ / √HZ</span>
  </div>
  <h4 class="gw-event-name">Coalescencia de Agujeros Negros Binarios</h4>
  <div class="gw-optics-cluster">
    <div class="gw-unit-box">
      <span class="gw-unit-lbl">DESPLAZAMIENTO DETECTADO</span>
      <strong class="gw-unit-val">&lt; 10⁻¹⁸ METROS</strong>
    </div>
    <div class="gw-unit-box">
      <span class="gw-unit-lbl">POTENCIA EN CAVIDAD ARM</span>
      <strong class="gw-unit-val">750 KILOVATIOS</strong>
    </div>
  </div>
  <button class="gw-btn-chirp" type="button">[RECONSTRUIR SEÑAL DE CHIRP GRAVITACIONAL]</button>
</div>
```

```css
.gw-detection-card {
  background: var(--gw-pendulum-gray);
  border: 1px solid var(--gw-laser-infra);
  border-left: 4px solid var(--gw-chirp-purple);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 245, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.gw-detection-card:hover {
  border-color: var(--gw-strain-gold);
  box-shadow: 0 0 45px rgba(255, 213, 79, 0.3);
  transform: translateY(-2px);
}

.gw-detector-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(232, 244, 252, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--gw-font-strain);
  font-size: 11px;
}

.gw-site-id {
  color: var(--gw-laser-infra);
  font-weight: 700;
}

.gw-strain-badge {
  background: rgba(213, 0, 249, 0.15);
  color: var(--gw-chirp-purple);
  border: 1px solid var(--gw-chirp-purple);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.gw-event-name {
  font-family: var(--gw-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.gw-optics-cluster {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.gw-unit-box {
  background: rgba(3, 5, 8, 0.75);
  border-left: 2px solid var(--gw-laser-infra);
  padding: 8px 12px;
}

.gw-unit-lbl {
  display: block;
  font-family: var(--gw-font-strain);
  font-size: 9px;
  color: #8CACC4;
  margin-bottom: 4px;
}

.gw-unit-val {
  font-family: var(--gw-font-strain);
  font-size: 13px;
  color: #FFFFFF;
}

.gw-btn-chirp {
  width: 100%;
  background: transparent;
  color: var(--gw-laser-infra);
  border: 1px solid var(--gw-laser-infra);
  padding: 12px;
  font-family: var(--gw-font-strain);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.gw-btn-chirp:hover {
  background: var(--gw-laser-infra);
  color: var(--gw-tunnel-void);
  box-shadow: 0 0 25px var(--gw-laser-infra);
}
```

---

## 180. HIGH-END CELLO LUTHIER WORKSHOP (STRADIVARI CREMONA)
**Subtítulo:** Las 72 Piezas de Abeto Rojo del Bosque de Paneveggio y Arce Rizado de Bosnia: Barniz de Ámbar, Cola de Conejo y Espuela de Ébano  
**Categoría:** Lutería Clásica Cremonese / Instrumentos de Concierto de Cuerda Frotada / Acústica de Resonancia de Violonchelo / Amati & Stradivari  
**Productos habituales:** Fichas de Restauración de Violonchelos Históricos, Dendrocronología de Tapas Armónicas de Abeto, Certificados de Lutería Italiana  
**Combinaciones recomendadas:** Classic Pianoforte Atelier, Heritage Serif, Ancient Leather Guild Bindery  
**Dificultad técnica:** Media | **Precio de referencia:** $1,600 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Taller de Violonchelo de Cremona */
  --cello-varnish-amber: #B25329;
  --cello-spruce-pale: #F7EEDB;
  --cello-maple-curled: #5C2A18;
  --cello-ebony-fingerboard: #110F0E;
  --cello-glue-warm: #8C441E;
  --cello-parchment-soft: #FFFDF8;
  --cello-border-purfling: 2px solid var(--cello-ebony-fingerboard);

  /* Tipografía */
  --cello-font-scroll: "Cinzel", "Baskerville", serif;
  --cello-font-notes: "Cormorant Garamond", serif;
  --cello-font-specs: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.cello-workbench-atelier {
  background-color: var(--cello-spruce-pale);
  color: var(--cello-ebony-fingerboard);
  font-family: var(--cello-font-notes);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 10px solid var(--cello-maple-curled);
  outline: 2px solid var(--cello-varnish-amber);
  outline-offset: -6px;
  box-shadow: 0 18px 45px rgba(92, 42, 24, 0.22);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cello-instrument-card">
  <div class="cello-cremona-ribbon">✦ ANTONIUS STRADIVARIUS // CREMONA 1711 ✦</div>
  <h3 class="cello-model-title">Violonchelo Forma B "Il Duport"</h3>
  <p class="cello-craft-desc">Tapa armónica de abeto rojo de resonancia de Paneveggio con fileteado triple de arce y peral ennegrecido, barnizado con 15 capas de laca al aceite de nuez y resina de benjuí.</p>
  <div class="cello-tuning-specs">
    <div>TIRO DE CUERDA: <strong>690 mm (Estándar 4/4)</strong></div>
    <div>ALMA DE ABETO: <strong>Posición +1.5 mm tras pie de puente</strong></div>
  </div>
  <button class="cello-btn-tune" type="button">AUDITAR ARMONÍA DE CUARTA CUERDA DO (65.4 HZ)</button>
</div>
```

```css
.cello-instrument-card {
  background: var(--cello-parchment-soft);
  border: 1px solid rgba(178, 83, 41, 0.4);
  border-top: 5px solid var(--cello-varnish-amber);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--cello-ebony-fingerboard);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.cello-instrument-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--cello-varnish-amber);
}

.cello-cremona-ribbon {
  font-family: var(--cello-font-scroll);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--cello-maple-curled);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.cello-model-title {
  font-family: var(--cello-font-scroll);
  font-size: 24px;
  color: var(--cello-ebony-fingerboard);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.cello-craft-desc {
  font-size: 14px;
  line-height: 1.7;
  color: #4A3528;
  margin-bottom: 24px;
  text-align: justify;
}

.cello-tuning-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--cello-font-specs);
  font-size: 11px;
  color: #7A5B48;
  border-top: 1px dashed rgba(178, 83, 41, 0.3);
  padding-top: 12px;
  margin-bottom: 24px;
}

.cello-tuning-specs strong {
  color: var(--cello-varnish-amber);
}

.cello-btn-tune {
  width: 100%;
  background: var(--cello-varnish-amber);
  color: #FFFFFF;
  border: none;
  padding: 12px;
  font-family: var(--cello-font-scroll);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.cello-btn-tune:hover {
  background: var(--cello-maple-curled);
}
```
