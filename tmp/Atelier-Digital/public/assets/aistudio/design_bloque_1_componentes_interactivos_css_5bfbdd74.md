# DESIGN-Bloque-1-Componentes-Interactivos-CSS.md
> **Librería de Componentes Interactivos Nativos en CSS Vanilla Puro para los Estilos 001 a 015.**  
> *Sin JavaScript obligatorio para estados básicos, sin librerías de terceros y sin utilidades Tailwind. Interactividad lograda mediante pseudo-clases (`:hover`, `:active`, `:focus-visible`, `:has()`, `:checked`), CSS transitions y `@keyframes` nativas.*

---

## 001. BENTO GRID — Componentes Interactivos

### 1. Bento Interactive Action Card & Metric Pill
```html
<div class="bento-interactive-card">
  <div class="bento-badge">
    <span class="bento-dot"></span> Métrica Activa
  </div>
  <h3 class="bento-card-title">Rendimiento Operativo</h3>
  <div class="bento-metric-val">+28.4%</div>
  <button class="bento-btn-action" type="button">
    <span>Explorar desglose</span>
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12h14M12 5l7 7-7 7"/></svg>
  </button>
</div>
```

```css
.bento-interactive-card {
  background: #FFFFFF;
  border: 1px solid rgba(0, 0, 0, 0.08);
  border-radius: 20px;
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  box-shadow: 0 4px 20px -2px rgba(0, 0, 0, 0.05);
  transition: transform 0.3s cubic-bezier(0.16, 1, 0.3, 1), 
              box-shadow 0.3s cubic-bezier(0.16, 1, 0.3, 1), 
              border-color 0.3s ease;
  position: relative;
  overflow: hidden;
}

.bento-interactive-card:hover {
  transform: translateY(-4px);
  border-color: rgba(0, 113, 227, 0.3);
  box-shadow: 0 16px 36px -6px rgba(0, 113, 227, 0.12);
}

.bento-badge {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: #F0F4FF;
  color: #0071E3;
  font-size: 12px;
  font-weight: 600;
  padding: 4px 10px;
  border-radius: 999px;
  width: fit-content;
}

.bento-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background-color: #0071E3;
  box-shadow: 0 0 6px rgba(0, 113, 227, 0.6);
}

.bento-card-title {
  font-size: 16px;
  font-weight: 600;
  color: #1D1D1F;
  margin: 0;
}

.bento-metric-val {
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.03em;
  color: #1D1D1F;
}

.bento-btn-action {
  margin-top: auto;
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: #F5F5F7;
  border: 1px solid transparent;
  color: #1D1D1F;
  font-size: 13px;
  font-weight: 600;
  padding: 10px 14px;
  border-radius: 12px;
  cursor: pointer;
  transition: background 0.2s ease, color 0.2s ease, border-color 0.2s ease;
}

.bento-btn-action svg {
  transition: transform 0.2s ease;
}

.bento-btn-action:hover {
  background: #0071E3;
  color: #FFFFFF;
}

.bento-btn-action:hover svg {
  transform: translateX(3px);
}
```

---

## 002. SWISS STYLE — Componentes Interactivos

### 1. Swiss Monolith Toggle & Strict Action
```html
<div class="swiss-control-group">
  <label class="swiss-toggle-container">
    <input type="checkbox" class="swiss-checkbox-native">
    <span class="swiss-toggle-facade">
      <span class="swiss-state-off">01 / DISPERSO</span>
      <span class="swiss-state-on">02 / SISTÉMICO</span>
    </span>
  </label>
  <button class="swiss-btn-solid" type="button">EJECUTAR ORDEN</button>
</div>
```

```css
.swiss-control-group {
  display: flex;
  gap: 16px;
  align-items: stretch;
  font-family: "Helvetica Neue", "Neue Haas Grotesk", sans-serif;
}

.swiss-toggle-container {
  position: relative;
  display: inline-block;
  cursor: pointer;
}

.swiss-checkbox-native {
  position: absolute;
  opacity: 0;
  width: 0;
  height: 0;
}

.swiss-toggle-facade {
  display: flex;
  border: 2px solid #000000;
  background: #FFFFFF;
  font-weight: 800;
  font-size: 12px;
  letter-spacing: -0.02em;
  text-transform: uppercase;
}

.swiss-state-off, .swiss-state-on {
  padding: 12px 20px;
  transition: background 0.15s ease, color 0.15s ease;
}

.swiss-state-off {
  background: #000000;
  color: #FFFFFF;
}

.swiss-state-on {
  background: #FFFFFF;
  color: #000000;
}

.swiss-checkbox-native:checked + .swiss-toggle-facade .swiss-state-off {
  background: #FFFFFF;
  color: #000000;
}

.swiss-checkbox-native:checked + .swiss-toggle-facade .swiss-state-on {
  background: #E30613;
  color: #FFFFFF;
}

.swiss-btn-solid {
  background: #000000;
  color: #FFFFFF;
  border: 2px solid #000000;
  padding: 12px 28px;
  font-size: 13px;
  font-weight: 800;
  letter-spacing: -0.02em;
  text-transform: uppercase;
  cursor: pointer;
  border-radius: 0;
  transition: background 0.15s ease, color 0.15s ease, border-color 0.15s ease;
}

.swiss-btn-solid:hover {
  background: #E30613;
  border-color: #E30613;
  color: #FFFFFF;
}

.swiss-btn-solid:active {
  background: #0033CC;
  border-color: #0033CC;
}
```

---

## 003. SPLIT-SCREEN — Componentes Interactivos

### 1. Dual-Axis Interactive Comparison Tabs
```html
<div class="split-interactive-box">
  <input type="radio" id="split-mode-a" name="split-pivot" class="split-pivot-radio" checked>
  <input type="radio" id="split-mode-b" name="split-pivot" class="split-pivot-radio">
  
  <div class="split-controls">
    <label for="split-mode-a" class="split-tab split-tab-dark">VISIÓN OSCURA</label>
    <label for="split-mode-b" class="split-tab split-tab-light">VISIÓN CLARA</label>
  </div>
  
  <div class="split-body-viewport">
    <div class="split-view split-view-a">
      <h4>ARQUITECTURA DE FONDO</h4>
      <p>Modo de máxima retención, contraste absoluto y aislamiento visual.</p>
    </div>
    <div class="split-view split-view-b">
      <h4>EXPOSICIÓN TOTAL</h4>
      <p>Claridad editorial, lectura de alta velocidad y respiración de márgenes.</p>
    </div>
  </div>
</div>
```

```css
.split-interactive-box {
  border: 2px solid #0A0A0A;
  background: #FFF;
  max-width: 540px;
}

.split-pivot-radio {
  display: none;
}

.split-controls {
  display: flex;
  border-bottom: 2px solid #0A0A0A;
}

.split-tab {
  flex: 1;
  text-align: center;
  padding: 16px;
  font-size: 13px;
  font-weight: 900;
  cursor: pointer;
  letter-spacing: 0.05em;
  transition: all 0.2s ease;
}

.split-tab-dark {
  background: #0A0A0A;
  color: #FFF;
}

.split-tab-light {
  background: #FFF;
  color: #0A0A0A;
  border-left: 2px solid #0A0A0A;
}

.split-body-viewport {
  position: relative;
  min-height: 160px;
  overflow: hidden;
}

.split-view {
  position: absolute;
  inset: 0;
  padding: 24px;
  opacity: 0;
  transform: translateY(10px);
  pointer-events: none;
  transition: opacity 0.3s ease, transform 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

#split-mode-a:checked ~ .split-body-viewport .split-view-a {
  opacity: 1;
  transform: translateY(0);
  pointer-events: auto;
  background: #0A0A0A;
  color: #FFFFFF;
}

#split-mode-b:checked ~ .split-body-viewport .split-view-b {
  opacity: 1;
  transform: translateY(0);
  pointer-events: auto;
  background: #FFFFFF;
  color: #0A0A0A;
}
```

---

## 004. ABSTRACT — Componentes Interactivos

### 1. Abstract Kinetic Hover Block with Hard Offset
```html
<div class="abstract-card-kinetic">
  <span class="abstract-tag-tilt">RAW INTERACTION</span>
  <h4 class="abstract-card-headline">DISRUPTIVA PURA</h4>
  <p class="abstract-card-desc">Cajas superpuestas con desfase angular que reaccionan con tensión mecánica.</p>
  <button class="abstract-btn-offset" type="button">DESPLEGAR MATRIZ</button>
</div>
```

```css
.abstract-card-kinetic {
  background: #E6E6E6;
  border: 2px solid #111111;
  padding: 32px 24px;
  position: relative;
  box-shadow: 8px 8px 0px #111111;
  transition: transform 0.2s ease, box-shadow 0.2s ease;
  max-width: 380px;
}

.abstract-card-kinetic:hover {
  transform: translate(-3px, -3px);
  box-shadow: 12px 12px 0px #00FF88;
}

.abstract-tag-tilt {
  position: absolute;
  top: -14px;
  left: 20px;
  background: #FF4D4D;
  color: #FFFFFF;
  font-size: 11px;
  font-weight: 900;
  padding: 4px 12px;
  transform: rotate(-4deg);
  border: 1px solid #111111;
}

.abstract-card-headline {
  font-size: 24px;
  font-weight: 900;
  letter-spacing: -0.02em;
  margin: 8px 0 12px 0;
}

.abstract-btn-offset {
  display: block;
  width: 100%;
  margin-top: 20px;
  background: #4D4DFF;
  color: #FFFFFF;
  border: 2px solid #111111;
  padding: 12px 16px;
  font-weight: 800;
  font-size: 12px;
  letter-spacing: 0.08em;
  cursor: pointer;
  box-shadow: 4px 4px 0px #111111;
  transition: transform 0.1s ease, box-shadow 0.1s ease;
}

.abstract-btn-offset:hover {
  background: #FFD633;
  color: #111111;
  transform: translate(-2px, -2px);
  box-shadow: 6px 6px 0px #111111;
}

.abstract-btn-offset:active {
  transform: translate(2px, 2px);
  box-shadow: 2px 2px 0px #111111;
}
```

---

## 005. GLASSMORPHISM — Componentes Interactivos

### 1. Refractive Glass Input & Hover Action
```html
<div class="glass-interactive-panel">
  <div class="glass-input-wrapper">
    <input type="text" class="glass-input" placeholder=" " id="glass-field">
    <label for="glass-field" class="glass-floating-label">Clave de Conexión</label>
    <span class="glass-input-highlight"></span>
  </div>
  <button class="glass-btn-refract" type="button">
    <span>Autenticar Nodo</span>
  </button>
</div>
```

```css
.glass-interactive-panel {
  background: rgba(255, 255, 255, 0.08);
  backdrop-filter: blur(16px);
  -webkit-backdrop-filter: blur(16px);
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-top: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 20px;
  padding: 32px;
  box-shadow: 0 10px 40px rgba(0, 0, 0, 0.4), inset 0 1px 1px rgba(255, 255, 255, 0.2);
  display: flex;
  flex-direction: column;
  gap: 20px;
  max-width: 360px;
}

.glass-input-wrapper {
  position: relative;
}

.glass-input {
  width: 100%;
  box-sizing: border-box;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.18);
  border-radius: 12px;
  padding: 16px 14px 10px 14px;
  color: #FFFFFF;
  font-size: 14px;
  outline: none;
  transition: all 0.3s ease;
}

.glass-input:focus {
  background: rgba(255, 255, 255, 0.12);
  border-color: #4ECDC4;
  box-shadow: 0 0 15px rgba(78, 205, 196, 0.25);
}

.glass-floating-label {
  position: absolute;
  left: 14px;
  top: 14px;
  color: rgba(255, 255, 255, 0.6);
  font-size: 13px;
  pointer-events: none;
  transition: all 0.2s ease;
}

.glass-input:focus ~ .glass-floating-label,
.glass-input:not(:placeholder-shown) ~ .glass-floating-label {
  top: 4px;
  font-size: 10px;
  color: #4ECDC4;
  font-weight: 600;
}

.glass-btn-refract {
  background: linear-gradient(135deg, rgba(78, 205, 196, 0.3), rgba(255, 107, 107, 0.3));
  border: 1px solid rgba(255, 255, 255, 0.3);
  backdrop-filter: blur(8px);
  color: #FFFFFF;
  font-weight: 600;
  font-size: 14px;
  padding: 14px;
  border-radius: 12px;
  cursor: pointer;
  position: relative;
  overflow: hidden;
  transition: all 0.3s ease;
}

.glass-btn-refract:hover {
  background: linear-gradient(135deg, rgba(78, 205, 196, 0.6), rgba(255, 107, 107, 0.6));
  box-shadow: 0 8px 24px rgba(78, 205, 196, 0.3);
  transform: translateY(-2px);
}
```

---

## 006. CLAYMORPHISM — Componentes Interactivos

### 1. Inflatable 3D Button & Clay Switch
```html
<div class="clay-interactive-group">
  <button class="clay-button-squish" type="button">PULSAR CLAY</button>
  
  <label class="clay-switch">
    <input type="checkbox" class="clay-switch-check">
    <span class="clay-switch-track">
      <span class="clay-switch-knob"></span>
    </span>
  </label>
</div>
```

```css
.clay-interactive-group {
  display: flex;
  align-items: center;
  gap: 24px;
}

.clay-button-squish {
  background: #FFB5A7;
  color: #374151;
  font-weight: 700;
  font-size: 14px;
  padding: 16px 32px;
  border-radius: 24px;
  border: none;
  cursor: pointer;
  box-shadow: 8px 8px 16px rgba(166, 180, 200, 0.5), 
              inset -4px -4px 8px rgba(0, 0, 0, 0.08), 
              inset 4px 4px 8px rgba(255, 255, 255, 0.9);
  transition: transform 0.15s cubic-bezier(0.34, 1.56, 0.64, 1), box-shadow 0.15s ease;
}

.clay-button-squish:hover {
  transform: scale(1.03);
}

.clay-button-squish:active {
  transform: scale(0.96);
  box-shadow: 4px 4px 8px rgba(166, 180, 200, 0.4), 
              inset -2px -2px 4px rgba(0, 0, 0, 0.08), 
              inset 2px 2px 4px rgba(255, 255, 255, 0.9);
}

.clay-switch {
  position: relative;
  display: inline-block;
  width: 64px;
  height: 36px;
  cursor: pointer;
}

.clay-switch-check {
  opacity: 0;
  width: 0;
  height: 0;
}

.clay-switch-track {
  position: absolute;
  inset: 0;
  background-color: #E2E8F0;
  border-radius: 36px;
  box-shadow: inset 3px 3px 6px rgba(0, 0, 0, 0.1), inset -3px -3px 6px rgba(255, 255, 255, 0.8);
  transition: background-color 0.25s ease;
}

.clay-switch-knob {
  position: absolute;
  height: 26px;
  width: 26px;
  left: 5px;
  bottom: 5px;
  background-color: #FFFFFF;
  border-radius: 50%;
  box-shadow: 4px 4px 8px rgba(166, 180, 200, 0.5), inset -2px -2px 4px rgba(0,0,0,0.05), inset 2px 2px 4px rgba(255,255,255,0.8);
  transition: transform 0.25s cubic-bezier(0.34, 1.56, 0.64, 1);
}

.clay-switch-check:checked + .clay-switch-track {
  background-color: #B5EAD7;
}

.clay-switch-check:checked + .clay-switch-track .clay-switch-knob {
  transform: translateX(28px);
}
```

---

## 007. HERITAGE SERIF — Componentes Interactivos

### 1. Classical Accordion with Gold Leaf Indicator
```html
<div class="heritage-accordion">
  <details class="heritage-detail">
    <summary class="heritage-summary">
      <span>Capítulo I — De la Firma y sus Estatutos</span>
      <span class="heritage-marker">§</span>
    </summary>
    <div class="heritage-content">
      <p>Los principios rectores permanecen inmutables ante la transitoriedad de los mercados. La solidez institucional prevalece sobre cualquier artificio digital.</p>
    </div>
  </details>
</div>
```

```css
.heritage-accordion {
  border: 1px solid #D8CFBE;
  background: #FAF8F5;
  font-family: "Playfair Display", Georgia, serif;
  color: #1A1A1A;
}

.heritage-detail {
  border-bottom: 1px solid #D8CFBE;
}

.heritage-detail:last-child {
  border-bottom: none;
}

.heritage-summary {
  padding: 20px 24px;
  font-size: 18px;
  cursor: pointer;
  display: flex;
  justify-content: space-between;
  align-items: center;
  list-style: none;
  user-select: none;
  transition: background-color 0.2s ease, color 0.2s ease;
}

.heritage-summary::-webkit-details-marker {
  display: none;
}

.heritage-summary:hover {
  background-color: #F5F0E8;
  color: #6B2C2C;
}

.heritage-marker {
  color: #C9A84C;
  font-size: 20px;
  font-style: italic;
  transition: transform 0.3s ease;
}

.heritage-detail[open] .heritage-marker {
  transform: rotate(90deg);
}

.heritage-content {
  padding: 0 24px 20px 24px;
  font-family: "Inter", sans-serif;
  font-size: 14px;
  line-height: 1.6;
  color: #4A4A4A;
}
```

---

## 008. GRAINY ORGANIC — Componentes Interactivos

### 1. Organic Terracotta Filter Pill with Natural Border
```html
<div class="grainy-pill-group">
  <input type="checkbox" id="grain-pill-1" class="grainy-pill-input" checked>
  <label for="grain-pill-1" class="grainy-pill-label">EXTRACTO BOTÁNICO</label>
  
  <input type="checkbox" id="grain-pill-2" class="grainy-pill-input">
  <label for="grain-pill-2" class="grainy-pill-label">CERA NATURAL</label>
</div>
```

```css
.grainy-pill-group {
  display: flex;
  gap: 12px;
  font-family: "Epilogue", sans-serif;
}

.grainy-pill-input {
  display: none;
}

.grainy-pill-label {
  background: #F5F0E1;
  border: 1.5px solid #8B7355;
  color: #2C2825;
  padding: 8px 20px;
  border-radius: 999px;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  letter-spacing: 0.04em;
  transition: all 0.2s cubic-bezier(0.25, 1, 0.5, 1);
  position: relative;
}

.grainy-pill-label:hover {
  border-color: #A0522D;
  background: #EDE6D3;
}

.grainy-pill-input:checked + .grainy-pill-label {
  background: #556B2F;
  border-color: #556B2F;
  color: #FAF8F5;
  box-shadow: 0 4px 12px rgba(85, 107, 47, 0.25);
}
```

---

## 009. TERMINAL / GLITCH — Componentes Interactivos

### 1. CRT Command Line Input with Animated Scanline Reaction
```html
<div class="term-command-line">
  <span class="term-prompt">root@system:~$</span>
  <input type="text" class="term-input-text" placeholder="RUN DIAGNOSTIC" spellcheck="false">
  <button class="term-btn-exec" type="button">[EXEC]</button>
</div>
```

```css
.term-command-line {
  background: #000000;
  border: 1px solid #00FF00;
  padding: 12px 16px;
  display: flex;
  align-items: center;
  gap: 10px;
  font-family: "Share Tech Mono", monospace;
  box-shadow: 0 0 10px rgba(0, 255, 0, 0.15);
}

.term-prompt {
  color: #00FF00;
  font-size: 14px;
}

.term-input-text {
  flex: 1;
  background: transparent;
  border: none;
  outline: none;
  color: #00FFFF;
  font-family: "Share Tech Mono", monospace;
  font-size: 14px;
  letter-spacing: 0.05em;
}

.term-input-text::placeholder {
  color: rgba(0, 255, 255, 0.3);
}

.term-btn-exec {
  background: transparent;
  border: 1px solid #00FF00;
  color: #00FF00;
  font-family: inherit;
  font-size: 13px;
  padding: 4px 12px;
  cursor: pointer;
  transition: all 0.1s steps(2);
}

.term-btn-exec:hover {
  background: #00FF00;
  color: #000000;
  box-shadow: 0 0 12px #00FF00;
}

.term-btn-exec:active {
  background: #FF00FF;
  border-color: #FF00FF;
  color: #000000;
}
```

---

## 010. DARK MODE OLED — Componentes Interactivos

### 1. OLED Pure Black Data Toggle with True Black Offset
```html
<div class="oled-switch-group">
  <div class="oled-toggle-label">
    <span class="oled-label-title">Aceleración Cuántica</span>
    <span class="oled-label-sub">Consumo cero en reposo</span>
  </div>
  <label class="oled-toggle">
    <input type="checkbox" class="oled-checkbox" checked>
    <span class="oled-slider"></span>
  </label>
</div>
```

```css
.oled-switch-group {
  background: #000000;
  border: 1px solid #2C2C2E;
  border-radius: 14px;
  padding: 16px 20px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  max-width: 380px;
}

.oled-label-title {
  display: block;
  font-size: 14px;
  font-weight: 600;
  color: #FFFFFF;
}

.oled-label-sub {
  display: block;
  font-size: 12px;
  color: #A0A0A0;
}

.oled-toggle {
  position: relative;
  width: 48px;
  height: 28px;
  display: inline-block;
  cursor: pointer;
}

.oled-checkbox {
  opacity: 0;
  width: 0;
  height: 0;
}

.oled-slider {
  position: absolute;
  inset: 0;
  background-color: #1C1C1E;
  border-radius: 28px;
  border: 1px solid #2C2C2E;
  transition: background-color 0.25s ease, border-color 0.25s ease;
}

.oled-slider::before {
  content: "";
  position: absolute;
  height: 20px;
  width: 20px;
  left: 3px;
  bottom: 3px;
  background-color: #FFFFFF;
  border-radius: 50%;
  transition: transform 0.25s cubic-bezier(0.16, 1, 0.3, 1);
}

.oled-checkbox:checked + .oled-slider {
  background-color: #30D158;
  border-color: #30D158;
}

.oled-checkbox:checked + .oled-slider::before {
  transform: translateX(20px);
}
```

---

## 011. RETRO FUTURISM — Componentes Interactivos

### 1. Retro Chrome Glow Button with Sweep Angle
```html
<button class="retrofutur-btn" type="button">
  <span class="retrofutur-btn-content">IGNICIÓN HIPERESPACIAL</span>
</button>
```

```css
.retrofutur-btn {
  background: #0D0D0D;
  border: 2px solid #00B4D8;
  padding: 16px 36px;
  font-family: "Orbitron", sans-serif;
  color: #FFFFFF;
  font-size: 13px;
  letter-spacing: 0.15em;
  text-transform: uppercase;
  cursor: pointer;
  position: relative;
  box-shadow: 0 0 15px rgba(0, 180, 216, 0.4), inset 0 0 10px rgba(0, 180, 216, 0.2);
  transition: all 0.3s cubic-bezier(0.16, 1, 0.3, 1);
  overflow: hidden;
}

.retrofutur-btn:hover {
  border-color: #FF6B35;
  box-shadow: 0 0 25px rgba(255, 107, 53, 0.6), inset 0 0 15px rgba(255, 107, 53, 0.4);
  transform: translateY(-2px);
}

.retrofutur-btn::after {
  content: "";
  position: absolute;
  top: 0; left: -100%;
  width: 50%;
  height: 100%;
  background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.4), transparent);
  transform: skewX(-25deg);
  transition: left 0.5s ease;
}

.retrofutur-btn:hover::after {
  left: 150%;
}
```

---

## 012. EDITORIAL FASHION — Componentes Interactivos

### 1. Minimal Underline Action with Expanding Kinetic Axis
```html
<a href="#" class="fashion-link-kinetic">
  <span class="fashion-link-index">COLLECCIÓN NO. 04</span>
  <span class="fashion-link-title">VER CATÁLOGO ATELIER</span>
  <span class="fashion-link-rule"></span>
</a>
```

```css
.fashion-link-kinetic {
  display: inline-flex;
  flex-direction: column;
  text-decoration: none;
  color: #000000;
  font-family: "Inter", sans-serif;
  padding-bottom: 8px;
  position: relative;
  width: fit-content;
}

.fashion-link-index {
  font-size: 10px;
  letter-spacing: 0.25em;
  color: #767676;
  text-transform: uppercase;
}

.fashion-link-title {
  font-family: "Bodoni MT", "Didot", serif;
  font-size: 28px;
  font-weight: 300;
  letter-spacing: -0.01em;
  margin-top: 4px;
}

.fashion-link-rule {
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  height: 1px;
  background-color: #000000;
  transform: scaleX(0.2);
  transform-origin: left;
  transition: transform 0.4s cubic-bezier(0.16, 1, 0.3, 1);
}

.fashion-link-kinetic:hover .fashion-link-rule {
  transform: scaleX(1);
}
```

---

## 013. Y2K — Componentes Interactivos

### 1. Y2K Beveled Gel Button with Cyber Drop Shadow
```html
<button class="y2k-btn-gel" type="button">
  <span>DESCARGAR MP3</span>
</button>
```

```css
.y2k-btn-gel {
  background: linear-gradient(180deg, #FF71CE 0%, #01CDFE 100%);
  border: 2px outset #FFFFFF;
  border-radius: 999px;
  padding: 12px 28px;
  font-family: "Space Grotesk", sans-serif;
  font-weight: 800;
  color: #000000;
  font-size: 13px;
  cursor: pointer;
  box-shadow: 4px 4px 0px #05FFA1;
  transition: transform 0.1s ease, box-shadow 0.1s ease;
}

.y2k-btn-gel:hover {
  transform: translate(-2px, -2px);
  box-shadow: 6px 6px 0px #05FFA1;
}

.y2k-btn-gel:active {
  border-style: inset;
  transform: translate(2px, 2px);
  box-shadow: 1px 1px 0px #05FFA1;
}
```

---

## 014. DUOTONE IMPACT — Componentes Interactivos

### 1. High-Contrast Duotone Action Block
```html
<button class="duotone-btn-block" type="button">
  <span class="duotone-btn-text">DESCARGAR INFORME CRÍTICO</span>
</button>
```

```css
.duotone-btn-block {
  background: #00F5D4;
  color: #001F54;
  border: 4px solid #00F5D4;
  padding: 18px 36px;
  font-family: "Impact", "Anton", sans-serif;
  font-size: 20px;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  cursor: pointer;
  transition: all 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}

.duotone-btn-block:hover {
  background: #001F54;
  color: #00F5D4;
  border-color: #00F5D4;
  box-shadow: 8px 8px 0px #00F5D4;
  transform: translate(-3px, -3px);
}

.duotone-btn-block:active {
  transform: translate(0, 0);
  box-shadow: none;
}
```

---

## 015. MONOCHROMATIC — Componentes Interactivos

### 1. Monochromatic Stepper / Segmented Controller
```html
<div class="mono-segmented-control">
  <input type="radio" id="mono-opt-1" name="mono-segment" class="mono-seg-radio" checked>
  <label for="mono-opt-1" class="mono-seg-label">Diario</label>
  
  <input type="radio" id="mono-opt-2" name="mono-segment" class="mono-seg-radio">
  <label for="mono-opt-2" class="mono-seg-label">Semanal</label>
  
  <input type="radio" id="mono-opt-3" name="mono-segment" class="mono-seg-radio">
  <label for="mono-opt-3" class="mono-seg-label">Mensual</label>
</div>
```

```css
.mono-segmented-control {
  background: #E0E1DD;
  border: 1px solid #778DA9;
  border-radius: 8px;
  padding: 4px;
  display: inline-flex;
  gap: 4px;
  font-family: "Inter", sans-serif;
}

.mono-seg-radio {
  display: none;
}

.mono-seg-label {
  padding: 8px 16px;
  font-size: 13px;
  font-weight: 600;
  color: #415A77;
  border-radius: 6px;
  cursor: pointer;
  transition: background-color 0.2s ease, color 0.2s ease;
}

.mono-seg-label:hover {
  color: #0D1B2A;
}

.mono-seg-radio:checked + .mono-seg-label {
  background-color: #0D1B2A;
  color: #E0E1DD;
  box-shadow: 0 2px 4px rgba(13, 27, 42, 0.15);
}
```
