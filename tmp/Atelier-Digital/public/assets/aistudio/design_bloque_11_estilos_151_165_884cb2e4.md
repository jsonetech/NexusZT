# DESIGN.md — BLOQUE 11: ESTILOS 151 A 165 (SISTEMAS NATIVOS EN CSS VANILLA)
> **Especificación Maestra de Tokens de Diseño, Variables CSS Vanilla Nativas, Reglas de Maquetación y Componentes Interactivos para PDFs y HTML Hiper-Premium.**  
> *100% libre de Tailwind, sin frameworks externos y optimizado tanto para interfaces web interactivas de élite como para motores de renderizado PDF print/screen (Paged Media, `@media print`, CMYK/RGB precision).*

---

## 151. ATMOSPHERIC CIRRUS CLOUD LIDAR (OPTICAL METROLOGY)
**Subtítulo:** El Sondeo Láser de la Alta Troposfera a 12,000 Metros: Retrodispersión Fotónica, Cristales de Hielo Hexagonales y Polarización Óptica  
**Categoría:** Teledetección Atmosférica / Física del Clima / Lidar Polarimétrico / Meteorología Óptica  
**Productos habituales:** Fichas de Retículo de Nubes Cirro, Informes de Coeficiente de Extinción Lidar, Cartografías de Refracción Aerosol  
**Combinaciones recomendadas:** Severe Weather Radar, High-Altitude Glaciology, Quantum Optics Lab  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,600 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Lidar Atmosférico */
  --lidar-meso-black: #040810;
  --lidar-cirrus-ice: #E8F4FA;
  --lidar-laser-green: #00FF66;
  --lidar-backscatter-cyan: #00E5FF;
  --lidar-pulse-violet: #7C4DFF;
  --lidar-tropos-gray: #1E2838;
  --lidar-border-optic: 1px solid rgba(0, 229, 255, 0.35);

  /* Tipografía */
  --lidar-font-signal: "Share Tech Mono", monospace;
  --lidar-font-title: "Barlow Condensed", sans-serif;
  --lidar-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.lidar-sounding-chamber {
  background-color: var(--lidar-meso-black);
  color: var(--lidar-cirrus-ice);
  font-family: var(--lidar-font-body);
  padding: 64px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 8px solid var(--lidar-laser-green);
  border-right: 1px solid rgba(0, 255, 102, 0.25);
  box-shadow: inset 0 0 60px rgba(0, 0, 0, 0.95), 0 16px 45px rgba(4, 8, 16, 0.85);
  background-image: 
    linear-gradient(rgba(0, 229, 255, 0.04) 1px, transparent 1px),
    linear-gradient(90deg, rgba(124, 77, 255, 0.04) 1px, transparent 1px);
  background-size: 24px 24px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="lidar-sounding-card">
  <div class="lidar-telemetry-banner">
    <span class="lidar-channel-id">SONDAJE LÁSER // PULSO ND:YAG 532 NM</span>
    <span class="lidar-altitude-badge">ALTITUD: 11,850 M</span>
  </div>
  <h4 class="lidar-target-title">Perfil Polarimétrico Cirrus Fibratus</h4>
  <p class="lidar-optics-notes">Detección de retrodispersión elástica en cristales columnares con razón de despolarización lineal δ = 0.34.</p>
  <div class="lidar-telemetry-grid">
    <div class="lidar-metric-cell">
      <span class="lidar-metric-lbl">RELACIÓN DE RETRODISPERSIÓN</span>
      <strong class="lidar-metric-val">4.82 SR⁻¹ KM⁻¹</strong>
    </div>
    <div class="lidar-metric-cell">
      <span class="lidar-metric-lbl">ESPESOR ÓPTICO (AOT)</span>
      <strong class="lidar-metric-val">0.18 ±0.02</strong>
    </div>
  </div>
  <button class="lidar-btn-pulse" type="button">[DISPARAR SECUENCIA LÁSER A 20 HZ]</button>
</div>
```

```css
.lidar-sounding-card {
  background: var(--lidar-tropos-gray);
  border: 1px solid rgba(0, 229, 255, 0.3);
  border-left: 4px solid var(--lidar-laser-green);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 255, 102, 0.12);
  position: relative;
  transition: all 0.25s ease;
}

.lidar-sounding-card:hover {
  border-color: var(--lidar-backscatter-cyan);
  box-shadow: 0 0 45px rgba(0, 229, 255, 0.25);
  transform: translateY(-2px);
}

.lidar-telemetry-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(232, 244, 250, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--lidar-font-signal);
  font-size: 11px;
}

.lidar-channel-id {
  color: var(--lidar-laser-green);
  font-weight: 700;
}

.lidar-altitude-badge {
  background: rgba(0, 229, 255, 0.15);
  color: var(--lidar-backscatter-cyan);
  border: 1px solid var(--lidar-backscatter-cyan);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.lidar-target-title {
  font-family: var(--lidar-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.lidar-optics-notes {
  font-size: 13px;
  line-height: 1.6;
  color: #B2C8D8;
  margin-bottom: 22px;
}

.lidar-telemetry-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.lidar-metric-cell {
  background: rgba(4, 8, 16, 0.7);
  border-left: 2px solid var(--lidar-backscatter-cyan);
  padding: 8px 12px;
}

.lidar-metric-lbl {
  display: block;
  font-family: var(--lidar-font-signal);
  font-size: 9px;
  color: #8C9EAE;
  margin-bottom: 4px;
}

.lidar-metric-val {
  font-family: var(--lidar-font-signal);
  font-size: 13px;
  color: #FFFFFF;
}

.lidar-btn-pulse {
  width: 100%;
  background: transparent;
  color: var(--lidar-laser-green);
  border: 1px solid var(--lidar-laser-green);
  padding: 12px;
  font-family: var(--lidar-font-signal);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.lidar-btn-pulse:hover {
  background: var(--lidar-laser-green);
  color: #000000;
  box-shadow: 0 0 25px var(--lidar-laser-green);
}
```

---

## 152. BYZANTINE IMPERIAL GOLD MOSAIC (BASILICA ATELIER)
**Subtítulo:** Las Teselas de Pan de Oro y Esmalte de Rávena: Vidrio Smalti Inclinado a 30 Grados, Lapislázuli Sagrado y Majestad de Justiniano  
**Categoría:** Mosaico Sacro Imperial / Bellas Artes Bizantinas / Patrimonio de Rávena / Cristianismo Primitivo  
**Productos habituales:** Fichas de Restauración de Mosaicos Paleocristianos, Cartas de Teselas Smalti Vítreas, Estudios Iconográficos  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Ancient Marble Inlay Atelier  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Mosaico Bizantino */
  --byz-gold-tessera: #D4AF37;
  --byz-gold-bright: #F5D76E;
  --byz-imperial-purple: #4A154B;
  --byz-lapis-smalti: #162E6B;
  --byz-terracotta-mortar: #2E1F18;
  --byz-limestone-pale: #F3EBD8;
  --byz-border-filigree: 2px solid var(--byz-gold-tessera);

  /* Tipografía */
  --byz-font-basilica: "Cinzel Decorative", "Cinzel", serif;
  --byz-font-script: "EB Garamond", serif;
  --byz-font-catalog: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.byz-basilica-apse {
  background-color: var(--byz-terracotta-mortar);
  color: var(--byz-limestone-pale);
  font-family: var(--byz-font-script);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 12px double var(--byz-gold-tessera);
  outline: 2px solid var(--byz-imperial-purple);
  outline-offset: -8px;
  box-shadow: 0 20px 50px rgba(46, 31, 24, 0.7);
  background-image: 
    radial-gradient(circle at 50% 20%, rgba(212, 175, 55, 0.12) 0%, transparent 60%),
    repeating-linear-gradient(45deg, rgba(212, 175, 55, 0.03) 0, rgba(212, 175, 55, 0.03) 2px, transparent 2px, transparent 14px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="byz-tessera-card">
  <div class="byz-apse-stamp">✦ SAN VITALE // RÁVENA AD 547 ✦</div>
  <h3 class="byz-mosaic-title">Pantocrátor con Orla de Smalti Dorado</h3>
  <p class="byz-mosaic-desc">Ensamblaje manual de teselas de vidrio soplado con lámina de oro de 24 quilates empotrada, orientadas con ángulo irregular para capturar la luz de las velas.</p>
  <div class="byz-mineral-specs">
    <div>CALIBRE DE TESELA: <strong>8 × 8 × 6 mm</strong></div>
    <div>PIGMENTO SMALTI: <strong>Cobalto y Óxido de Cobre</strong></div>
  </div>
  <button class="byz-btn-gild" type="button">INCLINAR PUNTO DE LUZ RASANTE</button>
</div>
```

```css
.byz-tessera-card {
  background: #1B1310;
  border: 1px solid var(--byz-gold-tessera);
  border-top: 5px solid var(--byz-imperial-purple);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px rgba(0, 0, 0, 0.85);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.byz-tessera-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--byz-gold-tessera);
}

.byz-apse-stamp {
  font-family: var(--byz-font-basilica);
  font-size: 11px;
  letter-spacing: 0.2em;
  color: var(--byz-gold-bright);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.byz-mosaic-title {
  font-family: var(--byz-font-basilica);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.byz-mosaic-desc {
  font-size: 14px;
  line-height: 1.7;
  color: #D6CAB8;
  margin-bottom: 24px;
  text-align: justify;
}

.byz-mineral-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--byz-font-catalog);
  font-size: 11px;
  color: #9C8E7E;
  border-top: 1px dashed rgba(212, 175, 55, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.byz-mineral-specs strong {
  color: var(--byz-gold-tessera);
}

.byz-btn-gild {
  width: 100%;
  background: var(--byz-gold-tessera);
  color: #000000;
  border: none;
  padding: 12px;
  font-family: var(--byz-font-basilica);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.byz-btn-gild:hover {
  background: var(--byz-gold-bright);
  box-shadow: 0 0 25px rgba(245, 215, 110, 0.6);
}
```

---

## 153. SUB-TERRA NEUTRINO DETECTOR (ICECUBE CHERENKOV)
**Subtítulo:** Las 5,160 Esferas DOM a 2.5 Kilómetros Bajo el Polo Sur: Radiación Cherenkov, Hielo Ultra-Transparente y Mensajeros Cósmicos  
**Categoría:** Astrofísica de Partículas / Observatorios Antárticos / Neutrinos Cósmicos / Detección Óptica en Profundidad  
**Productos habituales:** Fichas de Eventos de Cascada Neutrino PeV, Reportes de Luz Cherenkov, Fichas de Módulos Ópticos DOM  
**Combinaciones recomendadas:** High-Altitude Astronomical Observatory, Particle Accelerator Vacuum, Cryogenic Quantum Computing Dilution Fridge  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,700  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta IceCube Neutrino */
  --icec-abyss-blue: #020712;
  --icec-cherenkov-cyan: #00F5FF;
  --icec-ice-translucent: #1A3258;
  --icec-photon-gold: #FFD54F;
  --icec-sensor-white: #EAF4FC;
  --icec-dom-border: 1px solid rgba(0, 245, 255, 0.35);

  /* Tipografía */
  --icec-font-telemetry: "Share Tech Mono", monospace;
  --icec-font-heading: "Space Grotesk", sans-serif;
  --icec-font-specs: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.icec-glacier-matrix {
  background-color: var(--icec-abyss-blue);
  color: var(--icec-sensor-white);
  font-family: var(--icec-font-specs);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--icec-cherenkov-cyan);
  box-shadow: inset 0 0 70px rgba(0, 245, 255, 0.1), 0 20px 50px rgba(2, 7, 18, 0.95);
  background-image: 
    radial-gradient(ellipse at 50% 10%, rgba(0, 245, 255, 0.08) 0%, transparent 60%),
    repeating-linear-gradient(180deg, rgba(0, 245, 255, 0.03) 0, rgba(0, 245, 255, 0.03) 2px, transparent 2px, transparent 28px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="icec-event-card">
  <div class="icec-event-header">
    <span class="icec-string-code">STRING // CADENA #84 [COTA -2,450M]</span>
    <span class="icec-energy-badge">ENERGÍA: 2.1 PEV CHERENKOV</span>
  </div>
  <h4 class="icec-event-name">Neutrino Muónico Extragaláctico</h4>
  <div class="icec-telemetry-cluster">
    <div class="icec-readout-unit">
      <span class="icec-readout-lbl">FOTOMULTIPLICADORES ACTIVADOS</span>
      <strong class="icec-readout-val">128 MÓDULOS DOM</strong>
    </div>
    <div class="icec-readout-unit">
      <span class="icec-readout-lbl">RESOLUCIÓN DE LLEGADA</span>
      <strong class="icec-readout-val">&lt; 1.8 NANOSEGUNDOS</strong>
    </div>
  </div>
  <button class="icec-btn-reconstruct" type="button">[RECONSTRUIR TRAYECTORIA CHERENKOV 3D]</button>
</div>
```

```css
.icec-event-card {
  background: var(--icec-ice-translucent);
  border: 1px solid var(--icec-cherenkov-cyan);
  border-left: 4px solid var(--icec-photon-gold);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 245, 255, 0.15);
  position: relative;
  transition: all 0.25s ease;
}

.icec-event-card:hover {
  border-color: var(--icec-photon-gold);
  box-shadow: 0 0 45px rgba(255, 213, 79, 0.3);
  transform: translateY(-2px);
}

.icec-event-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(234, 244, 252, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--icec-font-telemetry);
  font-size: 11px;
}

.icec-string-code {
  color: var(--icec-cherenkov-cyan);
  font-weight: 700;
}

.icec-energy-badge {
  background: rgba(255, 213, 79, 0.15);
  color: var(--icec-photon-gold);
  border: 1px solid var(--icec-photon-gold);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.icec-event-name {
  font-family: var(--icec-font-heading);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.icec-telemetry-cluster {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.icec-readout-unit {
  background: rgba(2, 7, 18, 0.75);
  border-left: 2px solid var(--icec-cherenkov-cyan);
  padding: 8px 12px;
}

.icec-readout-lbl {
  display: block;
  font-family: var(--icec-font-telemetry);
  font-size: 9px;
  color: #8CACC4;
  margin-bottom: 4px;
}

.icec-readout-val {
  font-family: var(--icec-font-telemetry);
  font-size: 13px;
  color: #FFFFFF;
}

.icec-btn-reconstruct {
  width: 100%;
  background: transparent;
  color: var(--icec-cherenkov-cyan);
  border: 1px solid var(--icec-cherenkov-cyan);
  padding: 12px;
  font-family: var(--icec-font-telemetry);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.icec-btn-reconstruct:hover {
  background: var(--icec-cherenkov-cyan);
  color: var(--icec-abyss-blue);
  box-shadow: 0 0 25px var(--icec-cherenkov-cyan);
}
```

---

## 154. LUXURY CHASSIS BESPOKE COACHBUILDER (ALUMINIUM SHAPING)
**Subtítulo:** Las Curvas del Martillo de Madera y la Rueda Inglesa: Chasis de Aluminio Batido a Mano, Calibre Escultural y Remaches Aviación  
**Categoría:** Carrocería Artesanal de Lujo / Automovilismo de Colección / Zagato & Touring Superleggera / One-Off Exotics  
**Productos habituales:** Fichas de Fabricación de Carrocerías Únicas, Certificados de Registro de Líneas de Chasis, Dossiers de Restauración  
**Combinaciones recomendadas:** Retro Automotive Gauges, Artisanal Distillery, Luxury Yacht Naval Architecture  
**Dificultad técnica:** Media | **Precio de referencia:** $1,500 – $3,900  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Carrocero a Medida */
  --coach-bare-aluminium: #D9DFE5;
  --coach-hammered-silver: #A8B2BD;
  --coach-frame-anthracite: #15181C;
  --coach-british-racing-green: #0E3A2F;
  --coach-leather-tan: #B87333;
  --coach-border-crease: 2px solid var(--coach-hammered-silver);

  /* Tipografía */
  --coach-font-badge: "Cinzel", "Baskerville", serif;
  --coach-font-specs: "Space Mono", monospace;
  --coach-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.coach-atelier-deck {
  background-color: var(--coach-frame-anthracite);
  color: var(--coach-bare-aluminium);
  font-family: var(--coach-font-body);
  padding: 68px 48px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 12px solid var(--coach-british-racing-green);
  outline: 1px solid rgba(168, 178, 189, 0.3);
  outline-offset: -8px;
  box-shadow: 0 18px 45px rgba(21, 24, 28, 0.9);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="coach-panel-card">
  <div class="coach-plate-header">
    <span class="coach-chassis-no">SUPERLEGGERA // CHASIS NO. 004/007</span>
    <span class="coach-alloy-pill">ALUMINIO 5052-H32</span>
  </div>
  <h3 class="coach-body-title">Aleta Delantera Batida a Rueda Inglesa</h3>
  <p class="coach-craft-notes">Moldeado manual sobre maniquí de fresno americano con unión de soldadura autógena TIG pulida a ras sin masilla.</p>
  <div class="coach-geometry-specs">
    <div>ESPESOR CHAPA: <strong>1.50 mm (Uniforme)</strong></div>
    <div>DESVIACIÓN SUPERFICIAL: <strong>&lt; 0.25 mm</strong></div>
  </div>
  <button class="coach-btn-gauge" type="button">AUDITAR CONTINUIDAD DE LÍNEA DE CARROCERÍA</button>
</div>
```

```css
.coach-panel-card {
  background: #1C2026;
  border: 1px solid var(--coach-hammered-silver);
  border-top: 4px solid var(--coach-leather-tan);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.8);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.coach-panel-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--coach-british-racing-green);
}

.coach-plate-header {
  display: flex;
  justify-content: space-between;
  border-bottom: 1px dashed rgba(217, 223, 229, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--coach-font-specs);
  font-size: 10px;
}

.coach-chassis-no {
  color: var(--coach-leather-tan);
  font-weight: 700;
}

.coach-alloy-pill {
  background: rgba(168, 178, 189, 0.15);
  color: var(--coach-bare-aluminium);
  padding: 2px 6px;
  font-weight: 700;
}

.coach-body-title {
  font-family: var(--coach-font-badge);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
}

.coach-craft-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #9EA8B3;
  margin-bottom: 24px;
}

.coach-geometry-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--coach-font-specs);
  font-size: 11px;
  color: #7A8490;
  border-top: 1px dashed rgba(168, 178, 189, 0.25);
  padding-top: 12px;
  margin-bottom: 24px;
}

.coach-geometry-specs strong {
  color: var(--coach-bare-aluminium);
}

.coach-btn-gauge {
  width: 100%;
  background: var(--coach-british-racing-green);
  color: #FFFFFF;
  border: 1px solid var(--coach-hammered-silver);
  padding: 12px;
  font-family: var(--coach-font-badge);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.coach-btn-gauge:hover {
  background: var(--coach-leather-tan);
  color: #000000;
}
```

---

## 155. HYPERBARIC SATURATION DIVING SYSTEM (300M DECK)
**Subtítulo:** La Vida a 31 Atmósferas de Helio y Oxígeno: Cámaras de Descompresión Saturada, Campanas Submarinas y Gas Heliox  
**Categoría:** Buceo de Saturación Comercial / Ingeniería Submarina Profunda / Medicina Hiperbárica / Petróleo Offshore  
**Productos habituales:** Fichas de Descompresión de Cámaras de Saturación, Registros de Mezcla Heliox O₂/He, Certificados IMCA  
**Combinaciones recomendadas:** Subsea Trench, Deep-Ocean Trench Geology, Tactical Mil-Spec  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,600 – $4,300  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Buceo de Saturación */
  --sat-chamber-steel: #182026;
  --sat-heliox-yellow: #FFD600;
  --sat-ocean-abyss: #070F17;
  --sat-oxygen-cyan: #00E5FF;
  --sat-warning-orange: #FF6D00;
  --sat-habitat-white: #EFF5F9;
  --sat-border-clamp: 2px solid var(--sat-heliox-yellow);

  /* Tipografía */
  --sat-font-gauge: "Share Tech Mono", monospace;
  --sat-font-header: "Barlow Condensed", sans-serif;
  --sat-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.sat-complex-manifold {
  background-color: var(--sat-ocean-abyss);
  color: var(--sat-habitat-white);
  font-family: var(--sat-font-notes);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 3px solid var(--sat-heliox-yellow);
  box-shadow: inset 0 0 60px rgba(0, 229, 255, 0.08);
  background-image: 
    repeating-linear-gradient(45deg, rgba(255, 214, 0, 0.05) 0, rgba(255, 214, 0, 0.05) 12px, transparent 12px, transparent 24px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="sat-chamber-pod">
  <div class="sat-depth-banner">
    <span class="sat-chamber-id">CÁMARA // SAT-HABITAT 02</span>
    <span class="sat-pressure-badge">PRESIÓN: 30.5 BAR [300M EQUIV]</span>
  </div>
  <h4 class="sat-system-title">Control de Mezcla Respiratoria Heliox</h4>
  <div class="sat-gas-grid">
    <div class="sat-meter-box">
      <span class="sat-meter-lbl">PRESIÓN PARCIAL OXÍGENO ppO₂</span>
      <strong class="sat-meter-val">0.42 BAR FIJO</strong>
    </div>
    <div class="sat-meter-box">
      <span class="sat-meter-lbl">FRACCIÓN HELIO (He)</span>
      <strong class="sat-meter-val">98.6% MATRIZ</strong>
    </div>
  </div>
  <button class="sat-btn-bell" type="button">[AUTORIZAR DESPLIEGUE DE CAMPANA HÚMEDA]</button>
</div>
```

```css
.sat-chamber-pod {
  background: var(--sat-chamber-steel);
  border: 1px solid var(--sat-oxygen-cyan);
  border-left: 5px solid var(--sat-heliox-yellow);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 229, 255, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.sat-chamber-pod:hover {
  border-color: var(--sat-warning-orange);
  box-shadow: 0 0 45px rgba(255, 109, 0, 0.25);
  transform: translateY(-2px);
}

.sat-depth-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(239, 245, 249, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--sat-font-gauge);
  font-size: 11px;
}

.sat-chamber-id {
  color: var(--sat-heliox-yellow);
  font-weight: 700;
}

.sat-pressure-badge {
  background: rgba(0, 229, 255, 0.15);
  color: var(--sat-oxygen-cyan);
  border: 1px solid var(--sat-oxygen-cyan);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.sat-system-title {
  font-family: var(--sat-font-header);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.sat-gas-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.sat-meter-box {
  background: rgba(7, 15, 23, 0.7);
  border-left: 2px solid var(--sat-heliox-yellow);
  padding: 8px 12px;
}

.sat-meter-lbl {
  display: block;
  font-family: var(--sat-font-gauge);
  font-size: 9px;
  color: #8CA0B2;
  margin-bottom: 4px;
}

.sat-meter-val {
  font-family: var(--sat-font-gauge);
  font-size: 13px;
  color: #FFFFFF;
}

.sat-btn-bell {
  width: 100%;
  background: transparent;
  color: var(--sat-heliox-yellow);
  border: 1px solid var(--sat-heliox-yellow);
  padding: 12px;
  font-family: var(--sat-font-gauge);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.2s ease;
}

.sat-btn-bell:hover {
  background: var(--sat-heliox-yellow);
  color: #000000;
  box-shadow: 0 0 25px var(--sat-heliox-yellow);
}
```

---

## 156. ANCIENT LEATHER GUILD BINDERY (MARBLED PAPER ENDSHEETS)
**Subtítulo:** Las Encuadernaciones en Piel de Cordobán y Papel Marmoleado: Gofrado en Seco, Nervios Revestidos, Dorados con Rueda y Tintas Ebru  
**Categoría:** Alta Encuadernación / Archivo de Libros Raros / Conservación de Manuscritos / Marroquinería Fina  
**Productos habituales:** Fichas de Restauración de Incunables, Certificados de Encuadernación en Piel Marroquí, Catálogos de Guardas Marmoleadas  
**Combinaciones recomendadas:** Heritage Serif, Monastic Scriptorium, Literary Classic  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Taller de Encuadernación */
  --bind-leather-cordovan: #4A1A17;
  --bind-marbled-swirl: #C49247;
  --bind-gold-leaf: #D4AF37;
  --bind-parchment-soft: #F6EFE2;
  --bind-book-spine-dark: #240C0B;
  --bind-wax-edge: 2px solid var(--bind-gold-leaf);

  /* Tipografía */
  --bind-font-title: "Cinzel", "Baskerville", serif;
  --bind-font-spine: "Cormorant Garamond", serif;
  --bind-font-specs: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.bind-workshop-bench {
  background-color: var(--bind-parchment-soft);
  color: var(--bind-book-spine-dark);
  font-family: var(--bind-font-spine);
  padding: 72px 52px;
  max-width: 800px;
  margin: 0 auto;
  border: 10px solid var(--bind-leather-cordovan);
  outline: 2px solid var(--bind-gold-leaf);
  outline-offset: -6px;
  box-shadow: 0 16px 45px rgba(36, 12, 11, 0.2);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="bind-tome-card">
  <div class="bind-guild-ribbon">✦ GREMIO DE LIGADORES // SEVILLA AD 1620 ✦</div>
  <h3 class="bind-volume-heading">Encuadernación en Plena Piel de Cabra</h3>
  <p class="bind-craft-description">Cosido sobre cinco nervios dobles de cáñamo con lomo gofrado a rueda de bronce y guardas al baño turco con motivo ojo de pavo real.</p>
  <div class="bind-finishing-specs">
    <div>CORTE SUPERIOR: <strong>Dorado a Pan de Oro Bruñido</strong></div>
    <div>CUERO: <strong>Chagreen Francés Teñido con Zaque</strong></div>
  </div>
  <button class="bind-btn-emboss" type="button">APLICAR HIERRO DE DORAR CALIENTE</button>
</div>
```

```css
.bind-tome-card {
  background: #FFFDF8;
  border: 1px solid rgba(212, 175, 55, 0.4);
  border-top: 5px solid var(--bind-leather-cordovan);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--bind-book-spine-dark);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.bind-tome-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--bind-gold-leaf);
}

.bind-guild-ribbon {
  font-family: var(--bind-font-title);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--bind-leather-cordovan);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.bind-volume-heading {
  font-family: var(--bind-font-title);
  font-size: 24px;
  color: var(--bind-book-spine-dark);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.bind-craft-description {
  font-size: 14px;
  line-height: 1.7;
  color: #4D3836;
  margin-bottom: 24px;
  text-align: justify;
}

.bind-finishing-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--bind-font-specs);
  font-size: 11px;
  color: #7A605E;
  border-top: 1px dashed rgba(74, 26, 23, 0.3);
  padding-top: 12px;
  margin-bottom: 24px;
}

.bind-finishing-specs strong {
  color: var(--bind-leather-cordovan);
}

.bind-btn-emboss {
  width: 100%;
  background: var(--bind-leather-cordovan);
  color: var(--bind-parchment-soft);
  border: 1px solid var(--bind-gold-leaf);
  padding: 12px;
  font-family: var(--bind-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.bind-btn-emboss:hover {
  background: var(--bind-gold-leaf);
  color: #000000;
}
```

---

## 157. SYNCHROTRON X-RAY CRYSTALLOGRAPHY (BEAMLINE SHUTTER)
**Subtítulo:** La Difracción Macromolecular en Haz de Rayos X de 12 keV: Anillos de Almacenamiento, Espejos Toroidales y Patrones de Bragg  
**Categoría:** Biología Estructural / Cristalografía de Proteínas / Instalaciones de Luz Sincrotrón / Farmacología Molecular  
**Productos habituales:** Fichas de Resolución de Estructura Cristalina (1.1 Å), Informes de Difracción de Bragg, Registros de PDB  
**Combinaciones recomendadas:** Particle Accelerator Vacuum, Hyper-Cleanroom Semiconductor, Scientific Precision  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,600  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cristalografía Sincrotrón */
  --sync-ring-black: #06080D;
  --sync-xray-violet: #8A2BE2;
  --sync-bragg-cyan: #00E5FF;
  --sync-detector-gold: #FFD600;
  --sync-lead-shield: #1B222C;
  --sync-photon-beam: #FFFFFF;
  --sync-border-beam: 1px solid rgba(0, 229, 255, 0.3);

  /* Tipografía */
  --sync-font-diffract: "JetBrains Mono", monospace;
  --sync-font-title: "Space Grotesk", sans-serif;
  --sync-font-copy: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.sync-hutch-deck {
  background-color: var(--sync-ring-black);
  color: var(--sync-photon-beam);
  font-family: var(--sync-font-copy);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--sync-bragg-cyan);
  box-shadow: inset 0 0 60px rgba(138, 43, 226, 0.12);
  background-image: 
    repeating-radial-gradient(circle at center, rgba(0, 229, 255, 0.05) 0, rgba(0, 229, 255, 0.05) 2px, transparent 2px, transparent 36px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="sync-diffraction-card">
  <div class="sync-hutch-header">
    <span class="sync-beamline-id">LÍNEA DE HAZ // BL-14S3 MACROMOLECULAR</span>
    <span class="sync-resolution-pill">RESOLUCIÓN: 1.08 Å</span>
  </div>
  <h4 class="sync-sample-name">Cristal de Ribosoma Crioprotegido a 100 K</h4>
  <div class="sync-metrics-quad">
    <div class="sync-quad-cell">
      <span class="sync-quad-lbl">ENERGÍA DEL FOTÓN</span>
      <strong class="sync-quad-val">12.658 KEV [SE-K EDGE]</strong>
    </div>
    <div class="sync-quad-cell">
      <span class="sync-quad-lbl">FLUJO INTEGRADO</span>
      <strong class="sync-quad-val">2.4 × 10¹² PH/S</strong>
    </div>
  </div>
  <button class="sync-btn-expose" type="button">[ABRIR OBTURADOR DE ONDA RÁPIDA 10 MS]</button>
</div>
```

```css
.sync-diffraction-card {
  background: var(--sync-lead-shield);
  border: 1px solid var(--sync-bragg-cyan);
  border-left: 4px solid var(--sync-xray-violet);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(138, 43, 226, 0.18);
  position: relative;
  transition: all 0.2s ease;
}

.sync-diffraction-card:hover {
  border-color: var(--sync-detector-gold);
  box-shadow: 0 0 45px rgba(255, 214, 0, 0.25);
  transform: translateY(-2px);
}

.sync-hutch-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(255, 255, 255, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--sync-font-diffract);
  font-size: 11px;
}

.sync-beamline-id {
  color: var(--sync-bragg-cyan);
  font-weight: 700;
}

.sync-resolution-pill {
  background: rgba(255, 214, 0, 0.15);
  color: var(--sync-detector-gold);
  border: 1px solid var(--sync-detector-gold);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.sync-sample-name {
  font-family: var(--sync-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.sync-metrics-quad {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.sync-quad-cell {
  background: rgba(6, 8, 13, 0.7);
  border-left: 2px solid var(--sync-bragg-cyan);
  padding: 8px 12px;
}

.sync-quad-lbl {
  display: block;
  font-family: var(--sync-font-diffract);
  font-size: 9px;
  color: #8C9CAE;
  margin-bottom: 4px;
}

.sync-quad-val {
  font-family: var(--sync-font-diffract);
  font-size: 13px;
  color: #FFFFFF;
}

.sync-btn-expose {
  width: 100%;
  background: transparent;
  color: var(--sync-bragg-cyan);
  border: 1px solid var(--sync-bragg-cyan);
  padding: 12px;
  font-family: var(--sync-font-diffract);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.sync-btn-expose:hover {
  background: var(--sync-bragg-cyan);
  color: var(--sync-ring-black);
  box-shadow: 0 0 20px var(--sync-bragg-cyan);
}
```

---

## 158. JAPANESE LACQUER RADEN (MOTHER-OF-PEARL INLAY)
**Subtítulo:** Las Incrustaciones Iridiscentes de Concha Awabi en Savia de Urushi: Nácar de 0.1 mm, Oro Pulido y Brillo Opalescente  
**Categoría:** Tesoros Nacionales de Japón / Alta Artesanía Raden / Ebanistería de Élite / Kioto Tradicional  
**Productos habituales:** Fichas de Estuches Raden de Suzuribako, Catálogos de Concha de Abulón Marina, Certificados de Artesano Imperial  
**Combinaciones recomendadas:** Japanese Lacquerware, Mineral & Crystalline, Wabi-Sabi  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Raden Urushi */
  --raden-void-lacquer: #0A0808;
  --raden-nacre-teal: #48CAE4;
  --raden-nacre-violet: #C77DFF;
  --raden-nacre-pink: #FFAFCC;
  --raden-gold-powder: #D4AF37;
  --raden-cedar-base: #2A1F1B;
  --raden-border-joint: 1px solid rgba(212, 175, 55, 0.4);

  /* Tipografía */
  --raden-font-kanji: "Shippori Mincho", "Cinzel", serif;
  --raden-font-notes: "Inter", sans-serif;
  --raden-font-metrics: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.raden-atelier-stage {
  background-color: var(--raden-void-lacquer);
  color: #FFFFFF;
  font-family: var(--raden-font-notes);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 8px solid var(--raden-cedar-base);
  outline: 2px solid var(--raden-gold-powder);
  outline-offset: -8px;
  box-shadow: 0 20px 50px rgba(0, 0, 0, 0.95);
  background-image: 
    radial-gradient(circle at center, rgba(72, 202, 228, 0.08) 0%, transparent 70%);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="raden-inlay-pod">
  <div class="raden-craft-tag">✦ 螺鈿細工 // KYOTO RADEN MEISTER ✦</div>
  <h3 class="raden-artwork-title">Estuche de Escritura Suzuribako Olas y Luna</h3>
  <p class="raden-artwork-desc">Incrustación micrométrica de láminas de concha de abulón (*Haliotis iris*) pulidas a 100 micras sobre 40 capas de laca urushi negra.</p>
  <div class="raden-pearl-stats">
    <div>ESPESOR NÁCAR: <strong>0.12 mm [Grado AAA]</strong></div>
    <div>PULIDO FINAL: <strong>Carbón de Haya Magnolifolia</strong></div>
  </div>
  <button class="raden-btn-opalesce" type="button">REVELAR IRIDISCENCIA BAJO LUZ RASANTE</button>
</div>
```

```css
.raden-inlay-pod {
  background: #141010;
  border: 1px solid var(--raden-gold-powder);
  border-top: 4px solid var(--raden-nacre-teal);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 0 12px 35px rgba(0, 0, 0, 0.9);
  position: relative;
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}

.raden-inlay-pod:hover {
  transform: translate(-3px, -3px);
  box-shadow: 0 16px 45px rgba(72, 202, 228, 0.3);
  border-color: var(--raden-nacre-violet);
}

.raden-craft-tag {
  font-family: var(--raden-font-kanji);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--raden-gold-powder);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.raden-artwork-title {
  font-family: var(--raden-font-kanji);
  font-size: 24px;
  color: #FFFFFF;
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.raden-artwork-desc {
  font-size: 13px;
  line-height: 1.7;
  color: #C0B4B0;
  margin-bottom: 24px;
  text-align: justify;
}

.raden-pearl-stats {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--raden-font-metrics);
  font-size: 11px;
  color: #9C8C88;
  border-top: 1px dashed rgba(212, 175, 55, 0.3);
  padding-top: 12px;
  margin-bottom: 24px;
}

.raden-pearl-stats strong {
  color: var(--raden-nacre-teal);
}

.raden-btn-opalesce {
  width: 100%;
  background: linear-gradient(90deg, var(--raden-nacre-teal), var(--raden-nacre-violet));
  color: #000000;
  border: none;
  padding: 12px;
  font-family: var(--raden-font-kanji);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: opacity 0.2s ease;
}

.raden-btn-opalesce:hover {
  opacity: 0.9;
}
```

---

## 159. ULTRA-CENTRIFUGE ENRICHMENT CASCADE (MAGNETIC BEARING)
**Subtítulo:** Los Rotores de Fibra de Carbono a 90,000 RPM en Alto Vacío: Cojinetes Magnéticos Pasivos, Gas UF₆ y Separación Isocora  
**Categoría:** Ingeniería Nuclear Avanzada / Física Centrifugadora / Separación Isotópica / Alto Vacío Cinético  
**Productos habituales:** Fichas de Cascada de Centrifugadoras Zippe, Informes de Desbalance Dinámico de Rotor, Metrología de Velocidad Periférica  
**Combinaciones recomendadas:** Tactical Mil-Spec, Tech-Noir, Particle Accelerator Vacuum  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,800 – $4,800  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Ultracentrifugadora */
  --cent-rotor-carbon: #101216;
  --cent-velocity-yellow: #FFD600;
  --cent-vacuum-cyan: #00E5FF;
  --cent-casing-titanium: #D8DFE5;
  --cent-alarm-crimson: #D50000;
  --cent-chassis-graphite: #1E232B;
  --cent-border-casing: 2px solid var(--cent-casing-titanium);

  /* Tipografía */
  --cent-font-rpm: "Share Tech Mono", monospace;
  --cent-font-title: "Barlow Condensed", sans-serif;
  --cent-font-copy: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.cent-cascade-gallery {
  background-color: var(--cent-rotor-carbon);
  color: var(--cent-casing-titanium);
  font-family: var(--cent-font-copy);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border-left: 14px solid var(--cent-velocity-yellow);
  box-shadow: 0 20px 50px rgba(16, 18, 22, 0.95);
  background-image: 
    linear-gradient(90deg, rgba(0, 229, 255, 0.04) 1px, transparent 1px);
  background-size: 28px 100%;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="cent-rotor-pod">
  <div class="cent-rpm-header">
    <span class="cent-unit-id">UNIDAD // CENTRIFUGADORA TC-21 #88</span>
    <span class="cent-rpm-pill">92,400 RPM [ESTABLE]</span>
  </div>
  <h4 class="cent-rotor-heading">Rotor de Fibra de Carbono con Cojinete Magnético</h4>
  <div class="cent-telemetry-specs">
    <div class="cent-stat-cell">
      <span class="cent-stat-lbl">VELOCIDAD PERIFÉRICA</span>
      <strong class="cent-stat-val">680 M/S [MACH 2.0]</strong>
    </div>
    <div class="cent-stat-cell">
      <span class="cent-stat-lbl">VACÍO INTERNO ROTOR</span>
      <strong class="cent-stat-val">10⁻⁵ MBAR</strong>
    </div>
  </div>
  <button class="cent-btn-monitor" type="button">[AUDITAR FRECUENCIAS DE RESONANCIA CRÍTICAS]</button>
</div>
```

```css
.cent-rotor-pod {
  background: var(--cent-chassis-graphite);
  border: 1px solid rgba(216, 223, 229, 0.3);
  border-left: 4px solid var(--cent-velocity-yellow);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(0, 0, 0, 0.8);
  position: relative;
  transition: all 0.2s ease;
}

.cent-rotor-pod:hover {
  border-color: var(--cent-vacuum-cyan);
  box-shadow: 0 0 35px rgba(0, 229, 255, 0.25);
  transform: translateY(-2px);
}

.cent-rpm-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(216, 223, 229, 0.25);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--cent-font-rpm);
  font-size: 11px;
}

.cent-unit-id {
  color: var(--cent-velocity-yellow);
  font-weight: 700;
}

.cent-rpm-pill {
  background: rgba(255, 214, 0, 0.15);
  color: var(--cent-velocity-yellow);
  border: 1px solid var(--cent-velocity-yellow);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.cent-rotor-heading {
  font-family: var(--cent-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.cent-telemetry-specs {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.cent-stat-cell {
  background: rgba(16, 18, 22, 0.7);
  border-left: 2px solid var(--cent-vacuum-cyan);
  padding: 8px 12px;
}

.cent-stat-lbl {
  display: block;
  font-family: var(--cent-font-rpm);
  font-size: 9px;
  color: #8C99A8;
  margin-bottom: 4px;
}

.cent-stat-val {
  font-family: var(--cent-font-rpm);
  font-size: 13px;
  color: #FFFFFF;
}

.cent-btn-monitor {
  width: 100%;
  background: transparent;
  color: var(--cent-velocity-yellow);
  border: 1px solid var(--cent-velocity-yellow);
  padding: 12px;
  font-family: var(--cent-font-rpm);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.cent-btn-monitor:hover {
  background: var(--cent-velocity-yellow);
  color: #000000;
  box-shadow: 0 0 20px var(--cent-velocity-yellow);
}
```

---

## 160. ANCIENT ROMAN AQUEDUCT OPUS CAEMENTICIUM (VITRUVIAN HYDRAULICS)
**Subtítulo:** Las Cenizas Volcánicas de Puzolana y el Travertino de Tívoli: Arcos Triples Superpuestos, Pendiente de 1:1000 y Agua de Manantial  
**Categoría:** Ingeniería Romana Antigua / Obra Pública Monumental / Arquitectura Vitruviana / Hidráulica Clásica  
**Productos habituales:** Fichas de Nivelación de Canales de Agua Vitruvianos, Estudios de Hormigón Puzolánico Subacuático, Monografías de Acueductos  
**Combinaciones recomendadas:** Modernist Concrete Water Towers, Heritage Serif, Concrete Silo Brutalism  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Acueducto Romano */
  --aqua-travertine-stone: #E5DAC8;
  --aqua-pozzolana-mortar: #3B2E24;
  --aqua-tiber-water: #2B546A;
  --aqua-imperial-brick: #8E3A24;
  --aqua-spring-clear: #F7F3EB;
  --aqua-border-strata: 3px solid var(--aqua-pozzolana-mortar);

  /* Tipografía */
  --aqua-font-epigraphy: "Cinzel", "Trajan Pro", serif;
  --aqua-font-notes: "EB Garamond", serif;
  --aqua-font-survey: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.aqua-specus-channel {
  background-color: var(--aqua-travertine-stone);
  color: var(--aqua-pozzolana-mortar);
  font-family: var(--aqua-font-notes);
  padding: 72px 52px;
  max-width: 820px;
  margin: 0 auto;
  border: 10px solid var(--aqua-pozzolana-mortar);
  outline: 2px solid var(--aqua-imperial-brick);
  outline-offset: -8px;
  box-shadow: 0 18px 45px rgba(59, 46, 36, 0.25);
  background-image: 
    linear-gradient(rgba(59, 46, 36, 0.05) 1px, transparent 1px),
    linear-gradient(90deg, rgba(59, 46, 36, 0.05) 1px, transparent 1px);
  background-size: 32px 32px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="aqua-arcade-card">
  <div class="aqua-chorobates-header">✦ AQUA CLAUDIA // CURA AQUARUM AD 52 ✦</div>
  <h3 class="aqua-arcade-title">Arcada Doble del Valle de Anio Novus</h3>
  <p class="aqua-survey-notes">Sillería almohadillada de toba volcánica y travertino con canal specus revestido de opus signinum impermeable para resistir las incrustaciones calcáreas.</p>
  <div class="aqua-gradient-specs">
    <div>PENDIENTE DE CANAL: <strong>1:1,000 (1 metro / km)</strong></div>
    <div>CAUDAL ESTIMADO: <strong>190,000 M³ / DÍA</strong></div>
  </div>
  <button class="aqua-btn-level" type="button">VERIFICAR PENDIENTE CON CHOROBATES</button>
</div>
```

```css
.aqua-arcade-card {
  background: var(--aqua-spring-clear);
  border: 2px solid var(--aqua-pozzolana-mortar);
  border-top: 6px solid var(--aqua-imperial-brick);
  padding: 38px 32px;
  max-width: 440px;
  box-shadow: 8px 8px 0px var(--aqua-pozzolana-mortar);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.aqua-arcade-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px var(--aqua-tiber-water);
}

.aqua-chorobates-header {
  font-family: var(--aqua-font-epigraphy);
  font-size: 11px;
  letter-spacing: 0.18em;
  color: var(--aqua-imperial-brick);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.aqua-arcade-title {
  font-family: var(--aqua-font-epigraphy);
  font-size: 24px;
  color: var(--aqua-pozzolana-mortar);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.aqua-survey-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #4C3C32;
  margin-bottom: 24px;
  text-align: justify;
}

.aqua-gradient-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--aqua-font-survey);
  font-size: 11px;
  color: #6C5A4E;
  border-top: 1px dashed rgba(59, 46, 36, 0.35);
  padding-top: 12px;
  margin-bottom: 24px;
}

.aqua-gradient-specs strong {
  color: var(--aqua-tiber-water);
}

.aqua-btn-level {
  width: 100%;
  background: var(--aqua-pozzolana-mortar);
  color: var(--aqua-travertine-stone);
  border: none;
  padding: 12px;
  font-family: var(--aqua-font-epigraphy);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.aqua-btn-level:hover {
  background: var(--aqua-imperial-brick);
  color: #FFFFFF;
}
```

---

## 161. SATELLITE SOLAR ARRAY DEPLOYMENT (ORBITAL PHOTOVOLTAIC)
**Subtítulo:** Las Alas Fotovoltaicas de Arseniuro de Galio de Triple Unión: Mantas Flexibles de Polimida, Bisagras de Resorte y Cero Fricción Espacial  
**Categoría:** Energía Espacial / Satélites Geoestacionarios / Generación Orbital / Paneles Desplegables de Mástil  
**Productos habituales:** Fichas de Despliegue de Paneles Solares GEO, Informes de Degradación por Radiación van Allen, Telemetría de Bus de 100V  
**Combinaciones recomendadas:** Aerospace HUD, Space Exploration Suit, Space Habitation Module Architecture  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,700 – $4,400  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Array Solar Orbital */
  --solar-space-vacuum: #040508;
  --solar-cell-indigo: #162447;
  --solar-bus-gold: #FFB300;
  --solar-active-cyan: #00E5FF;
  --solar-kapton-copper: #D96B27;
  --solar-satellite-chassis: #D2DAE2;
  --solar-border-panel: 1px solid rgba(0, 229, 255, 0.3);

  /* Tipografía */
  --solar-font-telemetry: "Share Tech Mono", monospace;
  --solar-font-header: "Space Grotesk", sans-serif;
  --solar-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.solar-wing-manifold {
  background-color: var(--solar-space-vacuum);
  color: var(--solar-satellite-chassis);
  font-family: var(--solar-font-notes);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--solar-active-cyan);
  box-shadow: inset 0 0 60px rgba(0, 229, 255, 0.08);
  background-image: 
    linear-gradient(45deg, rgba(255, 179, 0, 0.04) 1px, transparent 1px),
    linear-gradient(-45deg, rgba(0, 229, 255, 0.04) 1px, transparent 1px);
  background-size: 20px 20px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="solar-panel-card">
  <div class="solar-deployment-meta">
    <span class="solar-wing-id">ALA SOLAR // BABOR PANEL 04</span>
    <span class="solar-status-pill">DESPLIEGUE: 100% BLOQUEADO</span>
  </div>
  <h4 class="solar-array-title">Manta Fotovoltaica GaAs Triple-Junction</h4>
  <div class="solar-power-metrics">
    <div class="solar-metric-box">
      <span class="solar-metric-lbl">POTENCIA GENERADA</span>
      <strong class="solar-metric-val">18.4 KW EN EL SOLSTICIO</strong>
    </div>
    <div class="solar-metric-box">
      <span class="solar-metric-lbl">EFICIENCIA CELULAR</span>
      <strong class="solar-metric-val">32.2% AM0 ESPACIO</strong>
    </div>
  </div>
  <button class="solar-btn-orient" type="button">[ORIENTAR SEGUIDOR SOLAR BAPTA]</button>
</div>
```

```css
.solar-panel-card {
  background: var(--solar-cell-indigo);
  border: 1px solid var(--solar-active-cyan);
  border-left: 4px solid var(--solar-bus-gold);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 30px rgba(0, 229, 255, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.solar-panel-card:hover {
  border-color: var(--solar-kapton-copper);
  box-shadow: 0 0 40px rgba(217, 107, 39, 0.25);
  transform: translateY(-2px);
}

.solar-deployment-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(210, 218, 226, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--solar-font-telemetry);
  font-size: 11px;
}

.solar-wing-id {
  color: var(--solar-bus-gold);
  font-weight: 700;
}

.solar-status-pill {
  background: rgba(0, 229, 255, 0.15);
  color: var(--solar-active-cyan);
  border: 1px solid var(--solar-active-cyan);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.solar-array-title {
  font-family: var(--solar-font-header);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.solar-power-metrics {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.solar-metric-box {
  background: rgba(4, 5, 8, 0.7);
  border-left: 2px solid var(--solar-active-cyan);
  padding: 8px 12px;
}

.solar-metric-lbl {
  display: block;
  font-family: var(--solar-font-telemetry);
  font-size: 9px;
  color: #8C9CAE;
  margin-bottom: 4px;
}

.solar-metric-val {
  font-family: var(--solar-font-telemetry);
  font-size: 13px;
  color: #FFFFFF;
}

.solar-btn-orient {
  width: 100%;
  background: transparent;
  color: var(--solar-bus-gold);
  border: 1px solid var(--solar-bus-gold);
  padding: 12px;
  font-family: var(--solar-font-telemetry);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.solar-btn-orient:hover {
  background: var(--solar-bus-gold);
  color: var(--solar-space-vacuum);
  box-shadow: 0 0 20px var(--solar-bus-gold);
}
```

---

## 162. TRADITIONAL COPPER CHEESE VAT (ALPINE EMMENTAL)
**Subtítulo:** Las Cubas de Cobre de 1,200 Litros de los Pastos Altos: Lira de Cortar Cuajada, Suero Dulce, Fuego de Leña y Ruedas de 90 Kilos  
**Categoría:** Gastronomía Quesera Tradicional / Patrimonio Alpino Suizo / Alta Fermentación Láctica / Cobre Artesanal  
**Productos habituales:** Fichas de Maduración de Quesos Alpinos AOP, Certificados de Caldera de Cobre Tradicional, Cartas de Cuevas de Afinación  
**Combinaciones recomendadas:** Alpine Ski Resort Heritage, Traditional Copper Boiler Brewhouse, Artisanal Distillery  
**Dificultad técnica:** Media | **Precio de referencia:** $1,300 – $3,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Quesería Alpina Tradicional */
  --vat-copper-bright: #C86D3B;
  --vat-copper-dark: #6E3215;
  --vat-curd-cream: #FAF4E3;
  --vat-pasture-green: #3B5E34;
  --vat-wood-timber: #2D2218;
  --vat-whey-butter: #E8C86A;
  --vat-border-copper: 2px solid var(--vat-copper-bright);

  /* Tipografía */
  --vat-font-title: "Cinzel", "Garamond", serif;
  --vat-font-specs: "Space Mono", monospace;
  --vat-font-notes: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.vat-chalet-dairy {
  background-color: var(--vat-curd-cream);
  color: var(--vat-wood-timber);
  font-family: var(--vat-font-notes);
  padding: 68px 50px;
  max-width: 820px;
  margin: 0 auto;
  border: 10px solid var(--vat-copper-dark);
  outline: 2px solid var(--vat-copper-bright);
  outline-offset: -8px;
  box-shadow: 0 16px 45px rgba(45, 34, 24, 0.2);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="vat-cauldron-card">
  <div class="vat-appellation-tag">✦ EMMENTAL AOP // COCCIÓN ALPINO AD 1890 ✦</div>
  <h3 class="vat-cauldron-heading">Caldera de Cobre de Fuego Directo No. 1</h3>
  <p class="vat-process-notes">Calentamiento progresivo de leche cruda a 53.5 °C en cobre puro con agitación manual por lira de acero y prensado continuo de 24 horas.</p>
  <div class="vat-dairy-metrics">
    <div>PESO POR RUEDA: <strong>92 KG (1,200L Leche)</strong></div>
    <div>MADURACIÓN CUEVA: <strong>18 Meses de Reserva</strong></div>
  </div>
  <button class="vat-btn-slice" type="button">ACCIONAR LIRA CORTADORA DE CUAJADA</button>
</div>
```

```css
.vat-cauldron-card {
  background: #FFFFFF;
  border: 2px solid var(--vat-copper-dark);
  border-top: 5px solid var(--vat-copper-bright);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px var(--vat-copper-dark);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.vat-cauldron-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--vat-copper-bright);
}

.vat-appellation-tag {
  font-family: var(--vat-font-title);
  font-size: 11px;
  letter-spacing: 0.16em;
  color: var(--vat-copper-dark);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.vat-cauldron-heading {
  font-family: var(--vat-font-title);
  font-size: 24px;
  color: var(--vat-wood-timber);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.vat-process-notes {
  font-size: 13px;
  line-height: 1.7;
  color: #4D3F33;
  margin-bottom: 24px;
  text-align: justify;
}

.vat-dairy-metrics {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--vat-font-specs);
  font-size: 11px;
  color: #726252;
  border-top: 1px dashed rgba(200, 109, 59, 0.4);
  padding-top: 12px;
  margin-bottom: 24px;
}

.vat-dairy-metrics strong {
  color: var(--vat-copper-bright);
}

.vat-btn-slice {
  width: 100%;
  background: var(--vat-copper-bright);
  color: #FFFFFF;
  border: none;
  padding: 12px;
  font-family: var(--vat-font-title);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.vat-btn-slice:hover {
  background: var(--vat-copper-dark);
}
```

---

## 163. POLAR STATION GEOMAGNETIC OBSERVATORY (FLUXGATE MAGNETOMETER)
**Subtítulo:** Las Perturbaciones del Campo Geomagnético Terrestre en Nanoteslas: Auroras Boreales, Sensores Fluxgate Criogénicos y Líneas Kp  
**Categoría:** Geofísica Espacial / Observatorios Polares Geomagnéticos / Clima Espacial NOAA / Magnetometría de Precisión  
**Productos habituales:** Fichas de Tormenta Geomagnética Kp-9, Mapas de Declinación Magnética IGRF, Registros de Campo de Inducción Vectorial  
**Combinaciones recomendadas:** Severe Weather Radar, High-Altitude Astronomical Observatory, Tactical Mil-Spec  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,500 – $4,100  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Magnetómetro Polar */
  --geom-tundra-dark: #080C14;
  --geom-aurora-emerald: #00FF9D;
  --geom-flux-cyan: #00E5FF;
  --geom-storm-magenta: #E040FB;
  --geom-permafrost-slate: #1C2432;
  --geom-signal-white: #EBF4F8;
  --geom-border-flux: 1px solid rgba(0, 255, 157, 0.3);

  /* Tipografía */
  --geom-font-readout: "Share Tech Mono", monospace;
  --geom-font-title: "Barlow Condensed", sans-serif;
  --geom-font-copy: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.geom-shelter-deck {
  background-color: var(--geom-tundra-dark);
  color: var(--geom-signal-white);
  font-family: var(--geom-font-copy);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--geom-aurora-emerald);
  box-shadow: inset 0 0 60px rgba(0, 255, 157, 0.08);
  background-image: 
    linear-gradient(rgba(0, 255, 157, 0.05) 1px, transparent 1px);
  background-size: 100% 24px;
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="geom-magneto-card">
  <div class="geom-station-header">
    <span class="geom-station-code">ESTACIÓN // TROMSØ OBSERVATORY</span>
    <span class="geom-kp-badge">ÍNDICE KP: 7.8 [TORMENTA SEVERA]</span>
  </div>
  <h4 class="geom-sensor-heading">Magnetómetro Triaxial Fluxgate #02</h4>
  <div class="geom-vector-grid">
    <div class="geom-data-box">
      <span class="geom-data-lbl">COMPONENTE HORIZONTAL (H)</span>
      <strong class="geom-data-val">11,420 nT (Δ -480 nT)</strong>
    </div>
    <div class="geom-data-box">
      <span class="geom-data-lbl">DERIVA DE LÍNEA BASE</span>
      <strong class="geom-data-val">&lt; 0.05 nT / HORA</strong>
    </div>
  </div>
  <button class="geom-btn-calibrate" type="button">[TRANSMITIR VECTOR MAGNÉTICO AL INTERMAGNET]</button>
</div>
```

```css
.geom-magneto-card {
  background: var(--geom-permafrost-slate);
  border: 1px solid var(--geom-aurora-emerald);
  border-left: 4px solid var(--geom-storm-magenta);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 255, 157, 0.15);
  position: relative;
  transition: all 0.2s ease;
}

.geom-magneto-card:hover {
  border-color: var(--geom-flux-cyan);
  box-shadow: 0 0 45px rgba(0, 229, 255, 0.25);
  transform: translateY(-2px);
}

.geom-station-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(235, 244, 248, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--geom-font-readout);
  font-size: 11px;
}

.geom-station-code {
  color: var(--geom-aurora-emerald);
  font-weight: 700;
}

.geom-kp-badge {
  background: rgba(224, 64, 251, 0.15);
  color: var(--geom-storm-magenta);
  border: 1px solid var(--geom-storm-magenta);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.geom-sensor-heading {
  font-family: var(--geom-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.03em;
  text-transform: uppercase;
}

.geom-vector-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.geom-data-box {
  background: rgba(8, 12, 20, 0.7);
  border-left: 2px solid var(--geom-aurora-emerald);
  padding: 8px 12px;
}

.geom-data-lbl {
  display: block;
  font-family: var(--geom-font-readout);
  font-size: 9px;
  color: #8C9CAE;
  margin-bottom: 4px;
}

.geom-data-val {
  font-family: var(--geom-font-readout);
  font-size: 13px;
  color: #FFFFFF;
}

.geom-btn-calibrate {
  width: 100%;
  background: transparent;
  color: var(--geom-aurora-emerald);
  border: 1px solid var(--geom-aurora-emerald);
  padding: 12px;
  font-family: var(--geom-font-readout);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.geom-btn-calibrate:hover {
  background: var(--geom-aurora-emerald);
  color: var(--geom-tundra-dark);
  box-shadow: 0 0 20px var(--geom-aurora-emerald);
}
```

---

## 164. HIGH-ALTITUDE WINERY AMPELOGRAPHY (EXTREME ANDEAN TERROIR)
**Subtítulo:** Las Cepas Centenarias a 2,800 Metros de Altura: Irradiación Ultravioleta Intensa, Raíces en Grava Calcárea y Malbec Profundo  
**Categoría:** Vitivinicultura Extrema / Alta Enología Andina / Fichas Ampelográficas de Terroir / Vinos de Paraje  
**Productos habituales:** Fichas de Suelos Calcáreos de Paraje, Análisis de Polifenoles y Taninos Andinos, Cartas de Cosechas Históricas  
**Combinaciones recomendadas:** Artisanal Distillery, Heritage Serif, Topographic  
**Dificultad técnica:** Media | **Precio de referencia:** $1,400 – $3,500  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Enología Andina Extrema */
  --wine-malbec-violet: #2D0B18;
  --wine-grape-skin: #5C152E;
  --wine-limestone-pale: #F0ECE1;
  --wine-gravel-grey: #6E6862;
  --wine-uv-gold: #C5A059;
  --wine-tannin-tint: #FAF6EF;
  --wine-border-gravel: 2px solid var(--wine-gravel-grey);

  /* Tipografía */
  --wine-font-brand: "Cinzel", "Baskerville", serif;
  --wine-font-latin: "Cormorant Garamond", serif;
  --wine-font-data: "Space Mono", monospace;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.wine-terroir-portfolio {
  background-color: var(--wine-tannin-tint);
  color: var(--wine-malbec-violet);
  font-family: var(--wine-font-latin);
  padding: 72px 50px;
  max-width: 820px;
  margin: 0 auto;
  border-top: 10px solid var(--wine-grape-skin);
  border-bottom: 2px solid var(--wine-uv-gold);
  box-shadow: 0 16px 45px rgba(45, 11, 24, 0.15);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="wine-parcel-card">
  <div class="wine-elevation-badge">✦ GUALTALLARY // COTA 2,150M CORDILLEIRA ✦</div>
  <h3 class="wine-parcel-title">Parcela Los Espinillos Malbec Pie Franco</h3>
  <p class="wine-terroir-notes">Suelo de aluvión con gravas calizas cubiertas de carbonato de calcio. Amplitud térmica diaria de 22 °C con síntesis extrema de antocianos y acidez natural alta.</p>
  <div class="wine-phenolic-specs">
    <div>ÍNDICE DE POLIFENOLES: <strong>88 IPT (Potencial Élite)</strong></div>
    <div>CRIANZA: <strong>Fudre de Roble Austriaco 2,500L</strong></div>
  </div>
  <button class="wine-btn-sommelier" type="button">DESPLEGAR PERFIL CROMATOGRÁFICO DE TANINOS</button>
</div>
```

```css
.wine-parcel-card {
  background: #FFFFFF;
  border: 1px solid rgba(92, 21, 46, 0.35);
  border-left: 5px solid var(--wine-grape-skin);
  padding: 36px 30px;
  max-width: 440px;
  box-shadow: 6px 6px 0px rgba(45, 11, 24, 0.7);
  position: relative;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.wine-parcel-card:hover {
  transform: translate(-3px, -3px);
  box-shadow: 10px 10px 0px var(--wine-uv-gold);
}

.wine-elevation-badge {
  font-family: var(--wine-font-data);
  font-size: 10px;
  letter-spacing: 0.18em;
  color: var(--wine-uv-gold);
  font-weight: 700;
  text-align: center;
  margin-bottom: 12px;
}

.wine-parcel-title {
  font-family: var(--wine-font-brand);
  font-size: 24px;
  color: var(--wine-malbec-violet);
  margin: 0 0 14px 0;
  line-height: 1.25;
  text-align: center;
}

.wine-terroir-notes {
  font-size: 14px;
  line-height: 1.7;
  color: #4A353E;
  margin-bottom: 24px;
  text-align: justify;
}

.wine-phenolic-specs {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-family: var(--wine-font-data);
  font-size: 11px;
  color: #725862;
  border-top: 1px dashed rgba(92, 21, 46, 0.3);
  padding-top: 12px;
  margin-bottom: 24px;
}

.wine-phenolic-specs strong {
  color: var(--wine-grape-skin);
}

.wine-btn-sommelier {
  width: 100%;
  background: var(--wine-malbec-violet);
  color: #FFFFFF;
  border: 1px solid var(--wine-uv-gold);
  padding: 12px;
  font-family: var(--wine-font-brand);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s ease;
}

.wine-btn-sommelier:hover {
  background: var(--wine-grape-skin);
}
```

---

## 165. ARCHITECTURAL ACOUSTIC PHONON METAMATERIAL (ANECHOIC ABSORBER)
**Subtítulo:** Las Cuñas Piramidales Anecoicas a -20 dB: Resonadores Helmholtz Submilimétricos, Silencio a 0 dB SPL y Trampas de Onda  
**Categoría:** Acústica Arquitectónica Extrema / Salas Anecoicas / Metamateriales Acústicos / Salas de Calibración Audiófila  
**Productos habituales:** Fichas de Homologación de Salas Anecoicas ISO 3745, Curvas de Coeficiente de Absorción α, Informes de Medición SPL  
**Combinaciones recomendadas:** Modernist Concrete Water Towers, Volumetric Acoustic Levitation, Tech-Noir  
**Dificultad técnica:** Alta | **Precio de referencia:** $1,600 – $4,200  

### 1. Variables CSS (Design Tokens)
```css
:root {
  /* Paleta Cámara Anecoica */
  --absorb-void-slate: #0C0E12;
  --absorb-foam-charcoal: #181C24;
  --absorb-sine-cyan: #00E5FF;
  --absorb-null-yellow: #FFEA00;
  --absorb-spec-steel: #D2D8DF;
  --absorb-wedge-edge: 2px solid rgba(0, 229, 255, 0.25);

  /* Tipografía */
  --absorb-font-spl: "Share Tech Mono", monospace;
  --absorb-font-title: "Space Grotesk", sans-serif;
  --absorb-font-body: "Inter", sans-serif;
}
```

### 2. Estructura y Reglas de Maquetación
```css
.absorb-chamber-manifold {
  background-color: var(--absorb-void-slate);
  color: var(--absorb-spec-steel);
  font-family: var(--absorb-font-body);
  padding: 60px 44px;
  max-width: 820px;
  margin: 0 auto;
  border: 1px solid var(--absorb-sine-cyan);
  box-shadow: inset 0 0 70px rgba(0, 0, 0, 0.95);
  background-image: 
    repeating-linear-gradient(45deg, rgba(0, 229, 255, 0.04) 0, rgba(0, 229, 255, 0.04) 10px, transparent 10px, transparent 20px),
    repeating-linear-gradient(-45deg, rgba(0, 229, 255, 0.04) 0, rgba(0, 229, 255, 0.04) 10px, transparent 10px, transparent 20px);
}
```

### 3. Componente Interactivo / Reutilizable
```html
<div class="absorb-wedge-pod">
  <div class="absorb-spl-banner">
    <span class="absorb-chamber-ref">CÁMARA // ANECÓICA PURA SECTOR A-1</span>
    <span class="absorb-spl-pill">-12.4 DB SPL [SILENCIO ABSOLUTO]</span>
  </div>
  <h4 class="absorb-wedge-heading">Matriz de Cuñas Piramidales de Espuma Basotect</h4>
  <div class="absorb-acoustics-grid">
    <div class="absorb-stat-cell">
      <span class="absorb-stat-lbl">FRECUENCIA DE CORTE INFERIOR</span>
      <strong class="absorb-stat-val">63 HZ (COEFICIENTE α = 0.99)</strong>
    </div>
    <div class="absorb-stat-cell">
      <span class="absorb-stat-lbl">TIEMPO DE REVERBERACIÓN RT60</span>
      <strong class="absorb-stat-val">&lt; 0.04 SEGUNDOS</strong>
    </div>
  </div>
  <button class="absorb-btn-sweep" type="button">[TRANSMITIR BARRIDO SENOIDAL 20 HZ - 20 KHZ]</button>
</div>
```

```css
.absorb-wedge-pod {
  background: var(--absorb-foam-charcoal);
  border: 1px solid var(--absorb-sine-cyan);
  border-left: 4px solid var(--absorb-null-yellow);
  padding: 32px 28px;
  max-width: 440px;
  box-shadow: 0 0 35px rgba(0, 229, 255, 0.12);
  position: relative;
  transition: all 0.2s ease;
}

.absorb-wedge-pod:hover {
  border-color: var(--absorb-null-yellow);
  box-shadow: 0 0 45px rgba(255, 234, 0, 0.25);
  transform: translateY(-2px);
}

.absorb-spl-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px dashed rgba(210, 216, 223, 0.2);
  padding-bottom: 10px;
  margin-bottom: 14px;
  font-family: var(--absorb-font-spl);
  font-size: 11px;
}

.absorb-chamber-ref {
  color: var(--absorb-sine-cyan);
  font-weight: 700;
}

.absorb-spl-pill {
  background: rgba(255, 234, 0, 0.15);
  color: var(--absorb-null-yellow);
  border: 1px solid var(--absorb-null-yellow);
  padding: 2px 6px;
  font-size: 10px;
  font-weight: 700;
}

.absorb-wedge-heading {
  font-family: var(--absorb-font-title);
  font-size: 22px;
  color: #FFFFFF;
  margin: 0 0 16px 0;
  letter-spacing: 0.02em;
}

.absorb-acoustics-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 24px;
}

.absorb-stat-cell {
  background: rgba(12, 14, 18, 0.7);
  border-left: 2px solid var(--absorb-sine-cyan);
  padding: 8px 12px;
}

.absorb-stat-lbl {
  display: block;
  font-family: var(--absorb-font-spl);
  font-size: 9px;
  color: #8C9CAE;
  margin-bottom: 4px;
}

.absorb-stat-val {
  font-family: var(--absorb-font-spl);
  font-size: 13px;
  color: #FFFFFF;
}

.absorb-btn-sweep {
  width: 100%;
  background: transparent;
  color: var(--absorb-sine-cyan);
  border: 1px solid var(--absorb-sine-cyan);
  padding: 12px;
  font-family: var(--absorb-font-spl);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  cursor: pointer;
  transition: all 0.15s ease;
}

.absorb-btn-sweep:hover {
  background: var(--absorb-sine-cyan);
  color: var(--absorb-void-slate);
  box-shadow: 0 0 20px var(--absorb-sine-cyan);
}
```
