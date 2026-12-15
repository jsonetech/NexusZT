import { isPlatformBrowser } from '@angular/common';
import { inject, Injectable, PLATFORM_ID, signal } from '@angular/core';
import {
  ColorSchemeMode,
  InkCoverageMode,
  InfoproductTemplate,
  PaperFormat,
  ResourceBundlePayload,
  ResourceCatalogPayload,
  ResourcePatternMeta,
  ResourceThemeMeta,
  StyleSnippetResult,
  SystemDocSubMode,
} from '../models/studio.models';

export interface SystemDocRenderInput {
  themeId: string;
  patternId: string;
  subMode: SystemDocSubMode;
  paper: PaperFormat;
  scheme: ColorSchemeMode;
  inkCoverage: InkCoverageMode;
  brandName: string;
  badge: string;
  headline: string;
  subheadline: string;
  ctaPrimary: string;
  author: string;
  moduleTitles: string[];
  product: InfoproductTemplate;
  bundle: ResourceBundlePayload;
  snippet: StyleSnippetResult | null;
}

@Injectable({ providedIn: 'root' })
export class DesignSystemResources {
  private readonly platformId = inject(PLATFORM_ID);
  private readonly isBrowser = isPlatformBrowser(this.platformId);

  readonly catalogLoaded = signal<boolean>(false);
  readonly themes = signal<ResourceThemeMeta[]>([]);
  readonly patterns = signal<ResourcePatternMeta[]>([]);
  readonly coreLayers = signal<string[]>([]);

  private coreCssCache = '';
  private readonly themeCssCache = new Map<string, string>();
  private readonly themeTitleCache = new Map<string, string>();
  private readonly patternCssCache = new Map<string, string>();
  private readonly patternTitleCache = new Map<string, string>();
  private readonly snippetCache = new Map<string, StyleSnippetResult>();
  private catalogPromise: Promise<void> | null = null;

  async ensureCatalog(): Promise<void> {
    if (!this.isBrowser) return;
    if (this.catalogLoaded()) return;
    if (this.catalogPromise) return this.catalogPromise;

    this.catalogPromise = (async () => {
      try {
        const res = await fetch('/api/resources/catalog');
        if (!res.ok) return;
        const data = (await res.json()) as ResourceCatalogPayload;
        this.themes.set(data.themes || []);
        this.patterns.set(data.patterns || []);
        this.coreLayers.set(data.coreLayers || []);
        for (const t of data.themes || []) {
          this.themeTitleCache.set(t.id, t.title);
        }
        for (const p of data.patterns || []) {
          this.patternTitleCache.set(p.id, p.name);
        }
        this.catalogLoaded.set(true);
      } catch {
        // Non-blocking fallback
      }
    })();

    return this.catalogPromise;
  }

  resolveThemeIdForStyle(styleId: string): string {
    if (/^\d{3}$/.test(styleId)) {
      const n = Number(styleId);
      if (n === 134 || n === 135 || n === 136) return '133';
      return styleId;
    }
    const s2 = styleId.match(/^S2-(\d{2})$/i);
    if (s2) {
      const mapped = Math.min(184, 161 + Number(s2[1]));
      return String(mapped).padStart(3, '0');
    }
    return '001';
  }

  resolvePatternForStyle(styleId: string): string {
    const map: Record<string, string> = {
      '003': 'split',
      '021': 'isometric',
      '047': 'mondrian',
      '056': 'print-marks',
      '057': 'comic-panels',
      '066': 'golden-grid',
      '067': 'isometric',
      '085': 'spectrum-band',
      '086': 'metaballs',
      '090': 'celestial-chart',
      '096': 'detector-radial',
      '102': 'gear-train',
      '109': 'chessboard',
      '119': 'synchrotron-ring',
      '120': 'circos',
      '121': 'cosmic-web',
      '123': 'mycelial',
      '127': 'gear-train',
      '131': 'talmudic',
      '132': 'vertical-cjk',
      '133': 'radial-yantra',
      '137': 'tokamak',
      '138': 'seismic',
      '141': 'supernova',
      '144': 'nurbs',
      '148': 'ops-map',
      '149': 'celestial-chart',
      '150': 'syntax-tree',
      '151': 'peirce',
      '153': 'ticker-tape',
      '154': 'diamond-facets',
      '156': 'couture-pattern',
      '160': 'telemetry',
      '161': 'memory-theatre',
      '169': 'talmudic',
      '170': 'tokamak',
      '171': 'seismic',
      '172': 'supernova',
      '173': 'genome-tracks',
      '175': 'nurbs',
      '179': 'talmudic',
      '184': 'radial-yantra',
      'S2-08': 'talmudic',
      'S2-09': 'tokamak',
      'S2-10': 'seismic',
      'S2-11': 'supernova',
      'S2-14': 'nurbs',
      'S2-18': 'talmudic',
      'S2-19': 'vertical-cjk',
      'S2-23': 'radial-yantra',
    };
    return map[styleId] || 'split';
  }

  async loadBundle(themeId: string, patternId: string): Promise<ResourceBundlePayload> {
    await this.ensureCatalog();
    const safeTheme = this.resolveThemeIdForStyle(themeId);
    const hasCore = this.coreCssCache.length > 0;
    const hasTheme = this.themeCssCache.has(safeTheme);
    const hasPattern = this.patternCssCache.has(patternId);

    if (hasCore && hasTheme && hasPattern) {
      return {
        themeId: safeTheme,
        themeTitle: this.themeTitleCache.get(safeTheme) || `Estilo ${safeTheme}`,
        themeCss: this.themeCssCache.get(safeTheme) || '',
        patternId,
        patternTitle: this.patternTitleCache.get(patternId) || patternId,
        patternCss: this.patternCssCache.get(patternId) || '',
        coreCss: this.coreCssCache,
      };
    }

    const params = new URLSearchParams({
      theme: safeTheme,
      pattern: patternId,
      includeCore: hasCore ? '0' : '1',
    });

    const res = await fetch(`/api/resources/bundle?${params.toString()}`);
    if (!res.ok) {
      throw new Error('No se pudo cargar el paquete CSS del sistema.');
    }

    const data = (await res.json()) as ResourceBundlePayload;
    if (data.coreCss) this.coreCssCache = data.coreCss;
    if (data.themeCss) {
      this.themeCssCache.set(data.themeId, data.themeCss);
      this.themeTitleCache.set(data.themeId, data.themeTitle);
    }
    if (data.patternCss) {
      this.patternCssCache.set(data.patternId, data.patternCss);
      this.patternTitleCache.set(data.patternId, data.patternTitle);
    }

    return {
      themeId: data.themeId,
      themeTitle: data.themeTitle,
      themeCss: this.themeCssCache.get(data.themeId) || data.themeCss,
      patternId: data.patternId,
      patternTitle: this.patternTitleCache.get(data.patternId) || data.patternId,
      patternCss: this.patternCssCache.get(data.patternId) || data.patternCss,
      coreCss: this.coreCssCache,
    };
  }

  async loadSnippet(styleId: string): Promise<StyleSnippetResult | null> {
    if (!this.isBrowser) return null;
    if (this.snippetCache.has(styleId)) {
      return this.snippetCache.get(styleId) || null;
    }
    try {
      const res = await fetch(`/api/resources/snippet?styleId=${encodeURIComponent(styleId)}`);
      if (!res.ok) return null;
      const data = (await res.json()) as StyleSnippetResult;
      this.snippetCache.set(styleId, data);
      return data;
    } catch {
      return null;
    }
  }

  buildSystemDocHtml(input: SystemDocRenderInput): string {
    const paperAttr =
      input.paper === 'landscape'
        ? `data-paper="A4" data-orientation="landscape"`
        : `data-paper="${this.esc(input.paper)}"`;

    const safeComponentCss = input.snippet
      ? `${input.snippet.tokensCss}\n${input.snippet.layoutCss}\n${input.snippet.componentCss}`
      : '';
    const safeComponentHtml = input.snippet
      ? this.sanitizeSnippetHtml(input.snippet.componentHtml)
      : '';

    const patternMarkup = this.buildPatternMarkup(input.patternId, input);
    const bodyMarkup =
      input.subMode === 'interactive-css'
        ? this.buildInteractiveModeBody(input, safeComponentHtml, patternMarkup)
        : input.subMode === 'pattern-showcase'
          ? this.buildPatternModeBody(input, patternMarkup)
          : this.buildEditorialDocBody(input, patternMarkup, safeComponentHtml);

    return `<!DOCTYPE html>
<html lang="es" data-theme="${this.esc(input.themeId)}" data-scheme="${this.esc(input.scheme)}" data-ink-coverage="${this.esc(input.inkCoverage)}">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>${this.esc(input.brandName)} — ${this.esc(input.headline)}</title>
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&family=Space+Grotesk:wght@500;700&family=Playfair+Display:ital,wght@0,600;0,700;1,600&family=Source+Serif+4:ital,wght@0,400;0,600;1,400&family=EB+Garamond:ital,wght@0,500;0,700;1,500&family=Cinzel:wght@600;700&family=JetBrains+Mono:wght@400;600&family=Barlow+Condensed:wght@600;700&family=Cormorant+Garamond:ital,wght@0,500;0,700;1,500&display=swap" rel="stylesheet" />
  <style>
${input.bundle.coreCss}

${input.bundle.themeCss}

${input.bundle.patternCss}

/* Sandbox shell & interactive snippet overrides */
body {
  padding: 20px;
  background-color: var(--sys-surface-sunken);
}
@media print {
  body { padding: 0; background: none; }
}
.atelier-snippet-stage {
  display: grid;
  place-items: center;
  padding: 28px;
  border: 1px dashed var(--sys-border-strong);
  border-radius: var(--sys-radius-base);
  background: var(--sys-surface-sunken);
  margin-block: 16px;
}
${safeComponentCss}
  </style>
</head>
<body>
  <article data-component="doc" ${paperAttr} data-running-title="${this.esc(input.brandName)} · ${this.esc(input.bundle.themeTitle)}" data-footer-note="Atelier Digital · Tema ${this.esc(input.themeId)} · Formato ${this.esc(input.paper)}">
    ${bodyMarkup}
  </article>
</body>
</html>`;
  }

  private buildEditorialDocBody(
    input: SystemDocRenderInput,
    patternMarkup: string,
    snippetHtml: string
  ): string {
    const kpis = input.product.sampleContent.metrics
      .map(
        (m, idx) => `
      <div data-component="kpi">
        <span data-part="label">${this.esc(m.label)}</span>
        <strong data-part="value">${this.esc(m.value)}</strong>
        <span data-part="delta" data-direction="up">+${14 + idx * 9}% verificado</span>
      </div>`
      )
      .join('');

    const tocEntries = input.moduleTitles
      .map(
        (mod, idx) => `
      <a href="#sec-0${idx + 1}" data-part="entry" data-level="1">
        <span data-part="title">${this.esc(mod)}</span>
        <span data-part="leader"></span>
        <span data-part="page">0${idx + 2}</span>
      </a>`
      )
      .join('');

    const invoiceRows = input.moduleTitles
      .map((mod, idx) => {
        const unit = Math.round(input.product.priceEur / Math.max(1, input.moduleTitles.length));
        const deliverable =
          input.product.sampleContent.deliverables[
            idx % Math.max(1, input.product.sampleContent.deliverables.length)
          ] || 'Implementación completa';
        return `
      <tr>
        <td data-part="description">
          <strong>${this.esc(mod)}</strong>
          <span data-part="note">${this.esc(deliverable)}</span>
        </td>
        <td data-part="qty">01</td>
        <td data-part="unit">€${unit}</td>
        <td data-part="amount">€${unit}</td>
      </tr>`;
      })
      .join('');

    return `
    <header data-component="doc-header">
      <span>${this.esc(input.brandName)} · ${this.esc(input.badge)}</span>
      <span data-part="folio">TEMA ${this.esc(input.themeId)} · ${this.esc(input.paper.toUpperCase())}</span>
    </header>

    <section data-component="doc-cover">
      <div style="display:flex;justify-content:space-between;align-items:center;gap:16px;">
        <span data-component="badge" data-variant="outline">${this.esc(input.bundle.themeTitle)}</span>
        <div data-component="stamp">
          <span>CERTIFICADO</span>
          <span data-part="sub">PAGED MEDIA · ${this.esc(input.themeId)}</span>
        </div>
      </div>
      <div data-part="principal">
        <h1 data-part="title">${this.esc(input.headline)}</h1>
        <p data-part="subtitle">${this.esc(input.subheadline)}</p>
      </div>
      <div data-part="meta">
        <span>Producto #${this.esc(input.product.id)} (${this.esc(input.product.niche)})</span>
        <span>·</span>
        <span>${this.esc(input.author)}</span>
        <span>·</span>
        <span>Patrón: ${this.esc(input.bundle.patternTitle)}</span>
      </div>
    </section>

    <section data-component="doc-section" data-numbered id="sec-01">
      <span data-part="eyebrow">Índice y Estructura del Entregable</span>
      <h2>Tabla de Contenidos</h2>
      <nav data-component="doc-toc" aria-label="Tabla de contenidos">
        ${tocEntries}
      </nav>
    </section>

    <section data-component="doc-section" data-numbered id="sec-02">
      <span data-part="eyebrow">Métricas Clave y Diagnóstico</span>
      <h2>Indicadores de Rendimiento</h2>
      <div data-primitive="grid-auto" style="--grid-min: 180px;">
        ${kpis}
      </div>
      <div data-component="callout">
        <div data-part="icon">✦</div>
        <div data-part="body">
          <div data-part="title">Sistema Auditado WCAG AA y Paged Media</div>
          <p>Este documento utiliza tokens semánticos <code>--sys-*</code> con inversión automática <code>light-dark()</code>, líderes tipográficos reales en tabla de contenidos y reglas <code>@page</code> calibradas para impresión profesional.</p>
        </div>
      </div>
    </section>

    <section data-component="doc-section" data-numbered id="sec-03">
      <span data-part="eyebrow">Patrón Estructural Integrado</span>
      <h2>Arquitectura Visual: ${this.esc(input.bundle.patternTitle)}</h2>
      ${patternMarkup}
    </section>

    ${
      snippetHtml
        ? `<section data-component="doc-section" data-numbered id="sec-04">
      <span data-part="eyebrow">Componente Interactivo Nativo (${this.esc(input.snippet?.sourceBlock || 'CSS Vanilla')})</span>
      <h2>${this.esc(input.snippet?.title || 'Componente del Estilo')}</h2>
      <div class="atelier-snippet-stage">
        ${snippetHtml}
      </div>
    </section>`
        : ''
    }

    <section data-component="doc-section" data-numbered id="sec-05">
      <span data-part="eyebrow">Desglose Comercial y Formalización</span>
      <h2>Hoja de Valoración y Aceptación</h2>
      <div data-component="invoice-lines" data-component-table>
        <div data-component="table" data-variant="zebra">
          <table>
            <thead>
              <tr>
                <th>Módulo / Entregable</th>
                <th data-numeric>Cant.</th>
                <th data-numeric>Unitario</th>
                <th data-numeric>Total</th>
              </tr>
            </thead>
            <tbody>
              ${invoiceRows}
            </tbody>
          </table>
        </div>
      </div>

      <dl data-component="totals">
        <dt>Subtotal del Sistema</dt>
        <dd>€${input.product.priceEur}.00</dd>
        <dt>Licencia Comercial Incluida</dt>
        <dd>Incluida</dd>
        <dt data-part="grand">Valor Total Pack</dt>
        <dd data-part="grand">€${input.product.priceEur}.00</dd>
      </dl>

      <div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:flex-end;gap:24px;margin-top:24px;">
        <label data-component="checkbox-print">
          <input type="checkbox" checked />
          <span>Aprobación de diseño, tipografía y exportación Print/PDF verificada</span>
        </label>
        <div data-component="signature-line">
          <div data-part="space"></div>
          <div data-part="rule"></div>
          <div data-part="label">Firma Autorizada · ${this.esc(input.brandName)}</div>
        </div>
      </div>
    </section>

    <footer data-component="doc-footer">
      <span>${this.esc(input.author)}</span>
      <span data-part="folio">ATELIER DIGITAL · PÁG. 01</span>
    </footer>`;
  }

  private buildInteractiveModeBody(
    input: SystemDocRenderInput,
    snippetHtml: string,
    patternMarkup: string
  ): string {
    return `
    <header data-component="doc-header">
      <span>COMPONENTE CSS VANILLA PURO · ESTILO ${this.esc(input.snippet?.styleId || input.themeId)}</span>
      <span data-part="folio">${this.esc(input.snippet?.sourceBlock || 'CSS Nativo')}</span>
    </header>

    <section data-component="doc-section">
      <span data-part="eyebrow">${this.esc(input.snippet?.category || 'Micro-Interacción Nativa')}</span>
      <h1>${this.esc(input.snippet?.title || input.bundle.themeTitle)}</h1>
      <p class="u-lead">${this.esc(input.snippet?.subtitle || input.subheadline)}</p>

      <div class="atelier-snippet-stage" style="min-height:260px;">
        ${
          snippetHtml ||
          `<div data-component="callout"><div data-part="icon">!</div><div data-part="body"><div data-part="title">Vista previa del tema ${this.esc(input.themeId)}</div><p>Este tema usa los tokens semánticos del sistema.</p></div></div>`
        }
      </div>

      <div data-component="callout" data-variant="outline">
        <div data-part="icon">⚡</div>
        <div data-part="body">
          <div data-part="title">Interactúa directamente arriba</div>
          <p>Pasa el cursor, haz clic en los interruptores, pestañas o acordeones: toda la micro-interacción funciona con CSS nativo puro (<code>:hover</code>, <code>:checked</code>, <code>:focus-visible</code>, <code>@keyframes</code>).</p>
        </div>
      </div>
    </section>

    <section data-component="doc-section">
      <span data-part="eyebrow">Compatibilidad con Patrón Estructural</span>
      <h3>Patrón Activo: ${this.esc(input.bundle.patternTitle)}</h3>
      ${patternMarkup}
    </section>

    <footer data-component="doc-footer">
      <span>${this.esc(input.brandName)} · ${this.esc(input.ctaPrimary)}</span>
      <span data-part="folio">0% TAILWIND · 100% CSS</span>
    </footer>`;
  }

  private buildPatternModeBody(input: SystemDocRenderInput, patternMarkup: string): string {
    return `
    <header data-component="doc-header">
      <span>PATRÓN ESTRUCTURAL · ${this.esc(input.bundle.patternTitle.toUpperCase())}</span>
      <span data-part="folio">TEMA ${this.esc(input.themeId)} · ${this.esc(input.paper.toUpperCase())}</span>
    </header>

    <section data-component="doc-section">
      <span data-part="eyebrow">Arquitectura de Composición (${this.esc(input.patternId)})</span>
      <h1>${this.esc(input.headline)}</h1>
      <p class="u-lead">${this.esc(input.subheadline)}</p>
      <div style="margin-block: 24px;">
        ${patternMarkup}
      </div>
    </section>

    <footer data-component="doc-footer">
      <span>${this.esc(input.brandName)} · ${this.esc(input.author)}</span>
      <span data-part="folio">${this.esc(input.patternId.toUpperCase())}</span>
    </footer>`;
  }

  buildPatternMarkup(patternId: string, input: SystemDocRenderInput): string {
    const b = this.esc(input.brandName);
    const h = this.esc(input.headline);
    const sub = this.esc(input.subheadline);
    const m0 = this.esc(input.moduleTitles[0] || 'Sistema Base');
    const m1 = this.esc(input.moduleTitles[1] || 'Arquitectura');
    const m2 = this.esc(input.moduleTitles[2] || 'Implementación');
    const m3 = this.esc(input.moduleTitles[3] || 'Entrega Final');
    const v0 = this.esc(input.product.sampleContent.metrics[0]?.value || '98%');
    const l0 = this.esc(input.product.sampleContent.metrics[0]?.label || 'Eficiencia');
    const v1 = this.esc(input.product.sampleContent.metrics[1]?.value || '€' + input.product.priceEur);
    const l1 = this.esc(input.product.sampleContent.metrics[1]?.label || 'Valor');

    switch (patternId) {
      case 'split':
        return `<div data-pattern="split" data-ratio="golden">
          <div data-part="panel" data-field="dark">
            <span data-component="badge" data-variant="outline">${b}</span>
            <h3 data-part="title">${h}</h3>
            <p>${sub}</p>
          </div>
          <div data-part="hinge"></div>
          <div data-part="panel" data-field="light">
            <h4>${m0}</h4>
            <p>${m1} · ${m2} · ${m3}</p>
            <div data-component="stat"><span data-part="label">${l0}</span><strong data-part="value">${v0}</strong></div>
            <div data-component="stat"><span data-part="label">${l1}</span><strong data-part="value">${v1}</strong></div>
          </div>
        </div>`;

      case 'mondrian':
        return `<div data-pattern="mondrian">
          <div data-part="cell" data-span="4" data-rows="2" data-plane="red">
            <span data-part="meta">01 · ${b}</span>
            <h3 data-part="title">${h}</h3>
          </div>
          <div data-part="cell" data-span="2">
            <span data-part="meta">${l0}</span>
            <strong>${v0}</strong>
          </div>
          <div data-part="cell" data-span="2" data-plane="yellow">
            <span data-part="meta">FASE 02</span>
            <strong>${m0}</strong>
          </div>
          <div data-part="cell" data-span="2" data-plane="blue">
            <span data-part="meta">FASE 03</span>
            <strong>${m1}</strong>
          </div>
          <div data-part="cell" data-span="2" data-plane="black">
            <span data-part="meta">VALOR</span>
            <strong>${v1}</strong>
          </div>
          <div data-part="cell" data-span="2">
            <span data-part="meta">ENTREGABLE</span>
            <strong>${m2}</strong>
          </div>
        </div>`;

      case 'golden-grid':
        return `<div data-pattern="golden-grid" data-construction>
          <div data-part="major">
            <span data-part="label">PROPORCIÓN ÁUREA · φ = 1.618</span>
            <h3>${h}</h3>
            <p>${sub}</p>
            <div data-part="figure">
              <svg viewBox="0 0 162 100" aria-hidden="true">
                <rect x="1" y="1" width="160" height="98" data-construction />
                <line x1="100" y1="1" x2="100" y2="99" data-construction />
                <line x1="100" y1="62" x2="161" y2="62" data-construction />
                <path d="M 100 99 A 99 99 0 0 1 1 1 M 100 1 A 61 61 0 0 1 161 62" data-construction />
              </svg>
            </div>
          </div>
          <div data-part="minor">
            <div data-part="ratio">1 : 1.618</div>
            <div data-part="label">${b}</div>
            <div data-part="subdivide">
              <div><strong>${m0}</strong><br/><small>${v0}</small></div>
              <div><strong>${m1}</strong><br/><small>${v1}</small></div>
            </div>
            <p>${m2} · ${m3}</p>
          </div>
        </div>`;

      case 'isometric':
        return `<div data-pattern="isometric" data-guides style="--iso-columns: 3;">
          <div data-part="scene">
            <div data-part="cube"></div>
          </div>
          <div data-part="label">01 · ${m0}</div>
          <div data-part="label">02 · ${m1}</div>
          <div data-part="label">03 · ${m2}</div>
        </div>`;

      case 'comic-panels':
        return `<div data-pattern="comic-panels">
          <div data-part="panel" data-span="4" data-rows="2" data-tone="action">
            <div data-part="halftone"></div>
            <span data-part="caption">${b}</span>
            <div data-part="bubble" data-variant="shout">${h}</div>
          </div>
          <div data-part="panel" data-span="2">
            <span data-part="sfx">${v0}!</span>
            <p>${m0}</p>
          </div>
          <div data-part="panel" data-span="2" data-tone="night">
            <div data-part="speedlines"></div>
            <div data-part="bubble">${m1}</div>
          </div>
          <div data-part="panel" data-span="6">
            <span data-part="caption">RESUMEN · ${m2} · ${m3}</span>
          </div>
        </div>`;

      case 'print-marks':
        return `<div data-pattern="print-marks">
          <div data-part="registration" data-corner="tl"></div>
          <div data-part="registration" data-corner="tr"></div>
          <div data-part="registration" data-corner="bl"></div>
          <div data-part="registration" data-corner="br"></div>
          <div data-part="crop"></div>
          <div data-part="sheet">
            <h3>${b} — Prueba de Preimpresión CMYK</h3>
            <p>${sub}</p>
            <div data-part="halftone">
              <strong>${m0}</strong> · ${m1} · ${m2}
            </div>
            <div data-part="color-bar">
              <div data-ink="c"></div>
              <div data-ink="m"></div>
              <div data-ink="y"></div>
              <div data-ink="k"></div>
              <div data-ink="overprint"></div>
            </div>
            <div data-part="slug">REGISTRO ${input.themeId} · ${b} · ${v0}</div>
          </div>
        </div>`;

      case 'talmudic':
        return `<div data-pattern="talmudic" data-variant="131">
          <div data-part="rashi">
            <span data-part="voice">Glosa Crítica · ${m1}</span>
            <p data-part="gloss"><strong>[a]</strong> ${m2}: Estructura modular pensada para lectura analítica en paralelo.</p>
          </div>
          <div data-part="central">
            <span data-part="voice">Texto Principal · ${b}</span>
            <p data-part="passage">${h}<span data-part="anchor">[a]</span>. ${sub}</p>
          </div>
          <div data-part="tosafot">
            <span data-part="voice">Notas Ejecutivas · ${m3}</span>
            <p data-part="gloss">${l0}: <strong>${v0}</strong> · ${l1}: <strong>${v1}</strong></p>
          </div>
          <div data-part="marginalia">Edición Crítica · ${input.author}</div>
        </div>`;

      case 'telemetry':
        return `<div data-pattern="telemetry">
          <div data-part="circuit">
            <svg viewBox="0 0 220 140" aria-hidden="true">
              <path data-part="track-outline" d="M 30 105 C 20 35, 95 20, 145 35 C 195 50, 200 105, 140 115 C 90 120, 65 95, 30 105 Z" />
              <path data-sector="1" d="M 30 105 C 20 35, 95 20, 145 35" />
              <path data-sector="2" d="M 145 35 C 195 50, 200 105, 140 115" />
              <path data-sector="3" d="M 140 115 C 90 120, 65 95, 30 105" />
              <circle data-part="speed-trap" cx="145" cy="35" r="4" />
              <text data-part="corner-label" x="24" y="128">S1 / ${m0}</text>
            </svg>
          </div>
          <div data-part="channels">
            <div data-part="channel">
              <span data-part="channel-name">THROTTLE</span>
              <svg viewBox="0 0 180 28"><path data-trace="throttle" d="M0,22 L40,6 L90,6 L130,18 L180,4" /></svg>
              <span data-part="channel-value">99%</span>
            </div>
            <div data-part="channel">
              <span data-part="channel-name">BRAKE</span>
              <svg viewBox="0 0 180 28"><path data-trace="brake" d="M0,24 L90,24 L110,6 L140,24 L180,24" /></svg>
              <span data-part="channel-value">4.2 G</span>
            </div>
            <div data-part="channel">
              <span data-part="channel-name">DELTA</span>
              <svg viewBox="0 0 180 28"><path data-trace="delta" d="M0,14 L60,10 L120,16 L180,7" /></svg>
              <span data-part="channel-value">-0.34s</span>
            </div>
          </div>
          <div data-part="lap">
            <div data-part="split" data-state="best"><span data-part="split-term">S1 · ${m0}</span><span data-part="split-time">${v0}</span></div>
            <div data-part="split" data-state="personal"><span data-part="split-term">S2 · ${m1}</span><span data-part="split-time">${v1}</span></div>
            <div data-part="split"><span data-part="split-term">S3 · ${m2}</span><span data-part="split-time">1:18.402</span></div>
          </div>
        </div>`;

      case 'tokamak':
        return `<div data-pattern="tokamak">
          <div data-part="vessel"></div>
          <div data-part="plasma"></div>
          <div data-part="canvas">
            <svg viewBox="0 0 200 200" aria-hidden="true">
              <circle cx="100" cy="100" r="72" data-field="toroidal" data-running />
              <ellipse cx="100" cy="100" rx="58" ry="38" data-field="poloidal" data-running />
              <ellipse cx="100" cy="100" rx="38" ry="58" data-field="poloidal" />
              <text x="100" y="103" text-anchor="middle" data-part="energy">${b}</text>
            </svg>
          </div>
          <dl data-part="readout">
            <dt>${l0}</dt><dd data-critical>${v0}</dd>
            <dt>${l1}</dt><dd>${v1}</dd>
          </dl>
        </div>`;

      case 'chessboard':
        return `<div data-pattern="chessboard">
          <div data-part="board">
            ${Array.from({ length: 16 })
              .map((_, i) => {
                const dark = (Math.floor(i / 4) + (i % 4)) % 2 === 1;
                const piece = i === 5 ? 'data-piece="gold"' : i === 10 ? 'data-piece="ink"' : '';
                const sym = i === 5 ? '♔' : i === 10 ? '♛' : '';
                return `<div data-part="square" ${dark ? 'data-shade="dark"' : ''} ${piece}>${sym}</div>`;
              })
              .join('')}
          </div>
          <div data-part="notation">
            <div data-part="move"><span data-part="move-no">01.</span> <strong data-critical>${m0}</strong></div>
            <div data-part="move"><span data-part="move-no">02.</span> <span>${m1}</span></div>
            <div data-part="move"><span data-part="move-no">03.</span> <span>${m2}</span></div>
            <div data-part="eval">${b} · ${v0}</div>
          </div>
        </div>`;

      case 'ticker-tape':
        return `<div data-pattern="ticker-tape">
          <div data-part="roll" data-running>
            <div data-part="quote"><span data-part="symbol">${b}</span><span data-part="price">${v1}</span><span data-part="change" data-direction="up">+${v0}</span></div>
            <div data-part="quote"><span data-part="symbol">${m0}</span><span data-part="price">100.4</span><span data-part="change" data-direction="up">+4.2%</span></div>
            <div data-part="quote"><span data-part="symbol">${m1}</span><span data-part="price">84.1</span><span data-part="change" data-direction="down">-0.8%</span></div>
          </div>
          <div data-part="stamp">${h}</div>
        </div>`;

      case 'vertical-cjk':
        return `<div data-pattern="vertical-cjk">
          <div data-part="scroll">
            <div data-part="analect">
              <span data-part="number">01</span>
              <p>${h}</p>
              <span data-part="seal">${b.slice(0, 2).toUpperCase()}</span>
            </div>
            <div data-part="translation">
              <p>${sub}</p>
              <span data-part="ref">${m0} · ${m1}</span>
            </div>
          </div>
        </div>`;

      case 'spectrum-band':
        return `<div data-pattern="spectrum-band">
          <div data-part="prism"><strong>${b}</strong> · ${h}</div>
          <div data-part="dispersion">
            <div data-part="band" data-variant="continuous"></div>
          </div>
          <div data-part="scale">
            <span data-band="1">380 nm · ${m0}</span>
            <span data-band="2">520 nm · ${m1}</span>
            <span data-band="3">680 nm · ${m2}</span>
          </div>
          <div data-part="caption">${sub}</div>
        </div>`;

      case 'metaballs':
        return `<div data-pattern="metaballs" data-viscosity="high">
          <div data-part="goo">
            <div data-part="blob" data-size="lg" data-at="tl"></div>
            <div data-part="blob" data-tone="secondary" data-size="sm" data-at="br"></div>
            <div data-part="blob" data-tone="tertiary" data-at="c"></div>
          </div>
          <div data-part="content">
            <span data-part="meta">${b} · ${v0}</span>
            <h3 data-part="title">${h}</h3>
            <p>${sub}</p>
          </div>
        </div>`;

      case 'peirce':
        return `<div data-pattern="peirce">
          <div data-part="figure">
            <svg viewBox="0 0 260 150" aria-hidden="true">
              <line x1="130" y1="24" x2="40" y2="126" data-edge="implication" />
              <line x1="130" y1="24" x2="220" y2="126" data-edge="contrariety" />
              <line x1="40" y1="126" x2="220" y2="126" data-edge="contradiction" />
              <circle cx="130" cy="24" r="10" data-vertex="representamen" />
              <circle cx="40" cy="126" r="10" data-vertex="object" />
              <circle cx="220" cy="126" r="10" data-vertex="interpretant" />
              <text x="130" y="10" text-anchor="middle" data-part="term">${m0}</text>
              <text x="40" y="146" text-anchor="middle" data-part="term">${m1}</text>
              <text x="220" y="146" text-anchor="middle" data-part="term">${m2}</text>
            </svg>
          </div>
          <div data-part="caption">
            <div data-part="title">${b} — Triada Semiótica</div>
            <p>${sub}</p>
          </div>
        </div>`;

      case 'radial-yantra':
        return `<div data-pattern="radial-yantra">
          <div data-part="bhupura">
            <div data-part="ring">
              <div data-part="ring" data-depth="2">
                <div data-part="canvas">
                  <svg viewBox="0 0 200 200" aria-hidden="true">
                    <polygon points="100,25 165,145 35,145" data-triangle="shiva" />
                    <polygon points="100,175 165,55 35,55" data-triangle="shakti" />
                    <circle cx="100" cy="100" r="8" data-bindu />
                    <text x="100" y="192" text-anchor="middle" data-part="bindu-label">${b}</text>
                  </svg>
                </div>
              </div>
            </div>
          </div>
          <div data-part="register">
            <div data-part="level"><span>NÚCLEO</span><strong>${h}</strong></div>
            <div data-part="level"><span>ORDEN</span><strong>${m0} · ${m1}</strong></div>
          </div>
        </div>`;

      default:
        return this.buildGenericDiagramPattern(patternId, input);
    }
  }

  private buildGenericDiagramPattern(patternId: string, input: SystemDocRenderInput): string {
    const b = this.esc(input.brandName);
    const h = this.esc(input.headline);
    const m0 = this.esc(input.moduleTitles[0] || 'Módulo 01');
    const m1 = this.esc(input.moduleTitles[1] || 'Módulo 02');
    const m2 = this.esc(input.moduleTitles[2] || 'Módulo 03');
    const v0 = this.esc(input.product.sampleContent.metrics[0]?.value || '96%');
    const v1 = this.esc(input.product.sampleContent.metrics[1]?.value || '€' + input.product.priceEur);

    return `<div data-pattern="${this.esc(patternId)}">
      <div data-part="canvas" data-part-root="true">
        <svg viewBox="0 0 320 170" aria-hidden="true" style="width:100%;height:auto;max-height:220px;">
          <rect x="8" y="8" width="304" height="154" fill="none" stroke="var(--sys-border-strong)" stroke-width="1" />
          <circle cx="160" cy="85" r="56" fill="none" stroke="var(--sys-accent)" stroke-width="1.5" stroke-dasharray="6 4" />
          <circle cx="160" cy="85" r="32" fill="none" stroke="var(--sys-border-strong)" stroke-width="1" />
          <line x1="24" y1="85" x2="296" y2="85" stroke="var(--sys-border-subtle)" stroke-width="1" />
          <line x1="160" y1="16" x2="160" y2="154" stroke="var(--sys-border-subtle)" stroke-width="1" />
          <circle cx="160" cy="85" r="5" fill="var(--sys-accent)" />
          <text x="160" y="42" text-anchor="middle" fill="var(--sys-on-surface)" font-family="var(--sys-font-mono)" font-size="10">${this.esc(patternId.toUpperCase())} · ${b}</text>
          <text x="160" y="138" text-anchor="middle" fill="var(--sys-on-surface-muted)" font-family="var(--sys-font-mono)" font-size="9">${m0} · ${v0} · ${v1}</text>
        </svg>
      </div>
      <div data-part="readout" data-part-meta="true" style="margin-top:12px;">
        <div data-component="stat"><span data-part="label">Arquitectura Activa</span><strong data-part="value">${this.esc(patternId)}</strong></div>
        <div data-component="stat"><span data-part="label">${m0}</span><strong data-part="value">${v0}</strong></div>
        <div data-component="stat"><span data-part="label">${m1} / ${m2}</span><strong data-part="value">${h.slice(0, 32)}</strong></div>
      </div>
    </div>`;
  }

  private sanitizeSnippetHtml(html: string): string {
    return html
      .replace(/<script[\s\S]*?<\/script>/gi, '')
      .replace(/\son[a-z]+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/gi, '');
  }

  private esc(str: string): string {
    return String(str)
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;');
  }
}
