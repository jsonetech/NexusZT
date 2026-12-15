import { Injectable } from '@angular/core';
import { VECTOR_ASSETS } from '../data/vector-library.data';
import {
  InfoproductTemplate,
  LiveTemplateArchetype,
  MarketingSubFormat,
  TextEffectPreset,
  VectorPrimitive,
  VisualStyle,
  VisualStyleTokens,
} from '../models/studio.models';

export interface ExportPayload {
  brandName: string;
  badge: string;
  headline: string;
  subheadline: string;
  ctaPrimary: string;
  ctaSecondary: string;
  author: string;
  moduleTitles: string[];
  format: LiveTemplateArchetype;
  marketingSubFormat: MarketingSubFormat;
  textEffect: TextEffectPreset;
  textTracking: number;
  vectorAssetId: string;
  product: InfoproductTemplate;
  style: VisualStyle;
  tokens: VisualStyleTokens;
  growthTrackingTag?: string;
  campaignEmbedHtml?: string;
}

@Injectable({ providedIn: 'root' })
export class CodeExporter {
  buildCssVariables(
    style: VisualStyle,
    tokens: VisualStyleTokens,
    textEffect: TextEffectPreset = 'none',
    textTracking = -0.02
  ): string {
    return `:root {
  /* Estilo ${style.code}: ${style.name} */
  --color-bg: ${tokens.bg};
  --color-surface: ${tokens.surface};
  --color-card: ${tokens.card};
  --color-text: ${tokens.text};
  --color-muted: ${tokens.mutedText};
  --color-accent: ${tokens.accent};
  --color-accent-secondary: ${tokens.accentSecondary};
  --border-color: ${tokens.borderColor};
  --border-width: ${tokens.borderWidthPx}px;
  --radius-base: ${tokens.radiusPx}px;
  --shadow-elevation: ${tokens.shadowCss};
  --font-display: '${tokens.displayFont}', sans-serif;
  --font-body: '${tokens.bodyFont}', sans-serif;
  --font-mono: '${tokens.monoFont}', monospace;
  --display-tracking: ${textTracking}em;
}

${this.buildTextEffectCss(tokens, textEffect)}`;
  }

  buildTextEffectCss(tokens: VisualStyleTokens, effect: TextEffectPreset): string {
    switch (effect) {
      case 'shadow-3d':
        return `.atelier-display-effect {
  text-shadow: 2px 2px 0 ${tokens.accent}, 4px 4px 0 ${tokens.accentSecondary}, 6px 6px 14px rgba(0, 0, 0, 0.35);
}`;
      case 'outline':
        return `.atelier-display-effect {
  color: transparent;
  -webkit-text-stroke: 1.5px ${tokens.text};
  text-shadow: 3px 3px 0 ${tokens.accent};
}`;
      case 'double-layer':
        return `.atelier-display-effect {
  text-shadow: -2px -2px 0 ${tokens.accent}, 3px 3px 0 ${tokens.accentSecondary};
}`;
      case 'metallic':
        return `.atelier-display-effect {
  background: linear-gradient(135deg, ${tokens.text} 0%, ${tokens.accent} 45%, #ffffff 55%, ${tokens.accentSecondary} 100%);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}`;
      default:
        return `.atelier-display-effect {
  color: var(--color-text);
}`;
    }
  }

  buildVectorSvg(vectorAssetId: string, tokens: VisualStyleTokens, size = 256): string {
    const asset = VECTOR_ASSETS.find((v) => v.id === vectorAssetId) ?? VECTOR_ASSETS[0];
    const resolve = (mode?: VectorPrimitive['fillMode']): string => {
      if (mode === 'accent') return tokens.accent;
      if (mode === 'secondary') return tokens.accentSecondary;
      if (mode === 'text') return tokens.text;
      return 'none';
    };

    const shapes = asset.primitives
      .map((p) => {
        const fill = resolve(p.fillMode);
        const stroke = p.strokeMode ? resolve(p.strokeMode) : 'none';
        const sw = p.strokeWidth ? ` stroke-width="${p.strokeWidth}"` : '';
        const op = p.opacity !== undefined && p.opacity !== 1 ? ` opacity="${p.opacity}"` : '';
        if (p.kind === 'path') {
          return `  <path d="${p.d}" fill="${fill}" stroke="${stroke}"${sw}${op} stroke-linecap="round" stroke-linejoin="round" />`;
        }
        if (p.kind === 'circle') {
          return `  <circle cx="${p.cx}" cy="${p.cy}" r="${p.r}" fill="${fill}" stroke="${stroke}"${sw}${op} />`;
        }
        if (p.kind === 'rect') {
          return `  <rect x="${p.x}" y="${p.y}" width="${p.width}" height="${p.height}" rx="${p.rx ?? 0}" fill="${fill}" stroke="${stroke}"${sw}${op} />`;
        }
        return `  <polygon points="${p.points}" fill="${fill}" stroke="${stroke}"${sw}${op} stroke-linejoin="round" />`;
      })
      .join('\n');

    return `<svg width="${size}" height="${size}" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <!-- ${asset.name} (${asset.category}) -->
${shapes}
</svg>`;
  }

  buildDesignTokensJson(payload: ExportPayload): string {
    return JSON.stringify(
      {
        meta: {
          generator: 'Atelier Digital Studio',
          productId: payload.product.id,
          productTitle: payload.product.title,
          styleId: payload.style.id,
          styleName: payload.style.name,
          format: payload.format,
          marketingSubFormat: payload.marketingSubFormat,
          textEffect: payload.textEffect,
          textTrackingEm: payload.textTracking,
          vectorAssetId: payload.vectorAssetId,
        },
        tokens: payload.tokens,
        msd: payload.style.msdSpecs,
        content: {
          brandName: payload.brandName,
          badge: payload.badge,
          headline: payload.headline,
          subheadline: payload.subheadline,
          ctaPrimary: payload.ctaPrimary,
          ctaSecondary: payload.ctaSecondary,
          author: payload.author,
          moduleTitles: payload.moduleTitles,
        },
      },
      null,
      2
    );
  }

  buildArchitecturalPrompt(payload: ExportPayload): string {
    const t = payload.tokens;
    const asset = VECTOR_ASSETS.find((v) => v.id === payload.vectorAssetId) ?? VECTOR_ASSETS[0];
    return `SISTEMA DE DISEÑO E IMPLEMENTACIÓN
Producto: [${payload.product.id}] ${payload.product.title} (${payload.product.niche})
Formato destino: ${payload.format.toUpperCase()} (${payload.marketingSubFormat})
Estilo aplicado: [${payload.style.code}] ${payload.style.name} (${payload.style.collection})
Efecto Tipográfico: ${payload.textEffect} | Tracking: ${payload.textTracking}em
Emblema Vectorial: ${asset.name} (${asset.id})

PALETA HEXADECIMAL:
- Fondo: ${t.bg}
- Superficie: ${t.surface}
- Tarjetas: ${t.card}
- Texto principal: ${t.text}
- Acento primario: ${t.accent}
- Acento secundario: ${t.accentSecondary}

TIPOGRAFÍA Y GEOMETRÍA:
- Display: ${t.displayFont}
- Cuerpo: ${t.bodyFont}
- Tabular: ${t.monoFont}
- Radio: ${t.radiusPx}px | Borde: ${t.borderWidthPx}px | Grid: ${t.gridSpec}

DIRECCIÓN ARTÍSTICA:
${payload.style.prompt}

CONTENIDO DEL PROYECTO:
- Marca: ${payload.brandName}
- Titular: ${payload.headline}
- Subtítulo: ${payload.subheadline}
- CTA Principal: ${payload.ctaPrimary}`;
  }

  buildStandaloneHtml(payload: ExportPayload): string {
    const t = payload.tokens;
    const cssVars = this.buildCssVariables(
      payload.style,
      t,
      payload.textEffect,
      payload.textTracking
    );
    const svgIcon = this.buildVectorSvg(payload.vectorAssetId, t, 36);
    const modulesHtml = payload.moduleTitles
      .map(
        (m, idx) => `
      <article class="card">
        <span class="mono-kicker">MÓDULO 0${idx + 1}</span>
        <h3>${this.esc(m)}</h3>
        <p>${this.esc(payload.product.sampleContent.deliverables?.[idx % (payload.product.sampleContent.deliverables?.length || 1)] || 'Sistema estructurado listo para personalizar e implementar.')}</p>
      </article>`
      )
      .join('');

    const metricsHtml = payload.product.sampleContent.metrics
      .map(
        (m) => `
      <div class="metric">
        <div class="metric-value">${this.esc(m.value)}</div>
        <div class="metric-label">${this.esc(m.label)}</div>
      </div>`
      )
      .join('');

    const fontImport =
      encodeURIComponent(t.displayFont) +
      ':wght@500;600;700;800&family=' +
      encodeURIComponent(t.bodyFont) +
      ':wght@400;500;700';

    return `<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>${this.esc(payload.brandName)} — ${this.esc(payload.headline)}</title>
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=${fontImport}&family=JetBrains+Mono:wght@400;600&display=swap" rel="stylesheet" />
  ${payload.growthTrackingTag ? payload.growthTrackingTag : ''}
  <style>
${cssVars}
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      background: var(--color-bg);
      color: var(--color-text);
      font-family: var(--font-body);
      line-height: 1.6;
      padding: 24px;
    }
    .shell {
      max-width: 1120px;
      margin: 0 auto;
      background: var(--color-surface);
      border: var(--border-width) solid var(--border-color);
      border-radius: var(--radius-base);
      box-shadow: var(--shadow-elevation);
      overflow: hidden;
    }
    header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 20px 32px;
      border-bottom: var(--border-width) solid var(--border-color);
    }
    .brand-lockup {
      display: flex;
      align-items: center;
      gap: 12px;
    }
    .brand {
      font-family: var(--font-display);
      font-weight: 700;
      font-size: 18px;
      letter-spacing: -0.02em;
    }
    .nav-meta {
      font-family: var(--font-mono);
      font-size: 12px;
      color: var(--color-muted);
    }
    .hero {
      padding: 64px 32px;
      border-bottom: var(--border-width) solid var(--border-color);
    }
    .kicker {
      font-family: var(--font-mono);
      font-size: 12px;
      color: var(--color-accent);
      margin-bottom: 14px;
      display: block;
    }
    h1 {
      font-family: var(--font-display);
      font-size: clamp(32px, 5vw, 56px);
      line-height: 1.08;
      letter-spacing: var(--display-tracking);
      margin-bottom: 20px;
      max-width: 18ch;
    }
    .lead {
      color: var(--color-muted);
      font-size: 18px;
      max-width: 60ch;
      margin-bottom: 32px;
    }
    .actions { display: flex; gap: 12px; flex-wrap: wrap; }
    .btn-primary {
      background: var(--color-accent);
      color: ${t.isDark ? '#0B0D11' : '#FFFFFF'};
      font-weight: 600;
      padding: 12px 24px;
      border-radius: var(--radius-base);
      text-decoration: none;
      border: none;
    }
    .btn-secondary {
      background: transparent;
      color: var(--color-text);
      padding: 12px 24px;
      border-radius: var(--radius-base);
      border: var(--border-width) solid var(--border-color);
      text-decoration: none;
    }
    .metrics {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
      border-bottom: var(--border-width) solid var(--border-color);
    }
    .metric {
      padding: 24px 32px;
      border-right: var(--border-width) solid var(--border-color);
    }
    .metric-value {
      font-family: var(--font-display);
      font-size: 28px;
      font-weight: 700;
    }
    .metric-label {
      font-size: 13px;
      color: var(--color-muted);
    }
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
      gap: 20px;
      padding: 32px;
    }
    .card {
      background: var(--color-card);
      border: var(--border-width) solid var(--border-color);
      border-radius: var(--radius-base);
      padding: 24px;
    }
    .mono-kicker {
      font-family: var(--font-mono);
      font-size: 11px;
      color: var(--color-accent);
      display: block;
      margin-bottom: 8px;
    }
    .card h3 {
      font-family: var(--font-display);
      font-size: 18px;
      margin-bottom: 8px;
    }
    .card p { font-size: 14px; color: var(--color-muted); }
    footer {
      padding: 20px 32px;
      border-top: var(--border-width) solid var(--border-color);
      font-size: 13px;
      color: var(--color-muted);
      display: flex;
      justify-content: space-between;
      flex-wrap: wrap;
      gap: 12px;
    }
  </style>
</head>
<body>
  <main class="shell">
    <header>
      <div class="brand-lockup">
        ${svgIcon}
        <div class="brand">${this.esc(payload.brandName)}</div>
      </div>
      <div class="nav-meta">${this.esc(payload.badge)} · ${this.esc(payload.style.name)}</div>
    </header>
    ${payload.campaignEmbedHtml ? `<div style="padding:16px 32px 0;">${payload.campaignEmbedHtml}</div>` : ''}
    <section class="hero">
      <span class="kicker">${this.esc(payload.badge)}</span>
      <h1 class="atelier-display-effect">${this.esc(payload.headline)}</h1>
      <p class="lead">${this.esc(payload.subheadline)}</p>
      <div class="actions">
        <a href="#modulos" data-atelier-event="checkout_start" class="btn-primary">${this.esc(payload.ctaPrimary)}</a>
        <a href="#modulos" data-atelier-event="lead_download" class="btn-secondary">${this.esc(payload.ctaSecondary)}</a>
      </div>
    </section>
    <section class="metrics">${metricsHtml}</section>
    <section id="modulos" class="grid">${modulesHtml}</section>
    <footer>
      <span>${this.esc(payload.author)}</span>
      <span>Estilo ${this.esc(payload.style.code)} · ${this.esc(payload.style.name)}</span>
    </footer>
  </main>
</body>
</html>`;
  }

  private esc(str: string): string {
    return str
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;');
  }
}
