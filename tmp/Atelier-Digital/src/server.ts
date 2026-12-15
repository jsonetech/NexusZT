import {
  AngularNodeAppEngine,
  createNodeRequestHandler,
  isMainModule,
  writeResponseToNodeResponse,
} from '@angular/ssr/node';
import { GoogleGenAI, Type } from '@google/genai';
import express from 'express';
import { randomUUID } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve, sep } from 'node:path';

const browserDistFolder = join(import.meta.dirname, '../browser');

const app = express();
app.use(express.json({ limit: '1mb' }));

const angularApp = new AngularNodeAppEngine();

const CORE_LAYER_PREFIXES = [
  'core.entry',
  'reset',
  'properties',
  'ref',
  'sys.base',
  'cmp',
  'a11y',
  'typography',
  'elements',
  'primitives',
  '_tones',
  'data',
  'content',
  'emphasis',
  'document',
  'forms',
  'identity',
  'utilities',
  'page',
  'pagination',
  'fallbacks',
] as const;

interface ThemeIndexEntry {
  id: string;
  file: string;
  title: string;
  contrastNote: string;
  inkCoverage: 'low' | 'medium' | 'high';
}

interface PatternIndexEntry {
  id: string;
  file: string;
  name: string;
  styleHint: string;
  description: string;
}

interface ResourceIndex {
  assetsDir: string;
  themes: Map<string, ThemeIndexEntry>;
  patterns: Map<string, PatternIndexEntry>;
  coreFiles: Map<string, string>;
  blockFiles: Map<number, string>;
}

let cachedIndex: ResourceIndex | null = null;

function resolveAssetsDirectory(): string {
  const candidates = [
    resolve(process.cwd(), 'public', 'assets', 'aistudio'),
    resolve(browserDistFolder, 'assets', 'aistudio'),
    resolve(import.meta.dirname, '../../../public/assets/aistudio'),
  ];
  for (const dir of candidates) {
    if (existsSync(dir)) {
      return dir;
    }
  }
  return candidates[0];
}

function readSafeAsset(assetsDir: string, filename: string): string {
  const safePath = resolve(assetsDir, filename);
  if (!safePath.startsWith(assetsDir + sep)) {
    throw new Error('Acceso fuera del directorio de recursos.');
  }
  return readFileSync(safePath, 'utf8');
}

function getResourceIndex(): ResourceIndex {
  if (cachedIndex) return cachedIndex;

  const assetsDir = resolveAssetsDirectory();
  const themes = new Map<string, ThemeIndexEntry>();
  const patterns = new Map<string, PatternIndexEntry>();
  const coreFiles = new Map<string, string>();
  const blockFiles = new Map<number, string>();

  if (!existsSync(assetsDir)) {
    cachedIndex = { assetsDir, themes, patterns, coreFiles, blockFiles };
    return cachedIndex;
  }

  const allFiles = readdirSync(assetsDir).sort();
  const corePrefixSet = new Set<string>(CORE_LAYER_PREFIXES);

  for (const file of allFiles) {
    if (file.endsWith('.css')) {
      const themeMatch = file.match(/^(\d{3})_[a-f0-9]+\.css$/);
      if (themeMatch) {
        const id = themeMatch[1];
        const raw = readSafeAsset(assetsDir, file);
        const firstLine = raw.split('\n')[0] || '';
        const titleMatch = firstLine.match(/\d{3}\.css\s+—\s+([^.]+)\./);
        const title = titleMatch?.[1]?.trim() || `Estilo ${id}`;
        const contrastMatch = raw.match(/Contraste[^*\n]+/);
        const inkMatch = raw.match(/--sys-ink-coverage:\s*(low|medium|high)/);
        themes.set(id, {
          id,
          file,
          title,
          contrastNote: contrastMatch?.[0]?.trim() || 'WCAG AA Auditado',
          inkCoverage: (inkMatch?.[1] as 'low' | 'medium' | 'high') || 'low',
        });
        continue;
      }

      const prefixMatch = file.match(/^([a-z0-9_.-]+)_[a-f0-9]+\.css$/i);
      if (prefixMatch) {
        const prefix = prefixMatch[1];
        if (corePrefixSet.has(prefix)) {
          coreFiles.set(prefix, file);
        } else {
          const raw = readSafeAsset(assetsDir, file);
          const firstLine = raw.split('\n')[0] || '';
          const hintMatch = firstLine.match(/structural pattern for ([^.]+)\./i);
          const secondLine = (raw.split('\n')[2] || '').replace(/^\s*\*?\s*/, '').trim();
          patterns.set(prefix, {
            id: prefix,
            file,
            name: prefix
              .split('-')
              .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
              .join(' '),
            styleHint: hintMatch?.[1]?.trim() || 'Patrón estructural',
            description: secondLine || 'Patrón estructural nativo con soporte Print/PDF.',
          });
        }
      }
    } else if (file.startsWith('design_bloque_') && file.endsWith('.md')) {
      const blkMatch = file.match(/^design_bloque_(\d+)_/);
      if (blkMatch) {
        blockFiles.set(Number(blkMatch[1]), file);
      }
    }
  }

  cachedIndex = { assetsDir, themes, patterns, coreFiles, blockFiles };
  return cachedIndex;
}

function getBlockNumberForStyle(num: number): number {
  if (num <= 15) return 1;
  if (num <= 180) return Math.ceil(num / 15);
  return 13;
}

function parseStyleSnippetFromMarkdown(md: string, styleNumStr: string, blockNum: number) {
  const headingRegex = new RegExp(`^## ${styleNumStr}\\.\\s+(.+)$`, 'm');
  const match = headingRegex.exec(md);
  if (!match || match.index === undefined) return null;

  const start = match.index;
  const rest = md.slice(start + match[0].length);
  const nextHeading = /\n## \d{3}\.\s+/.exec(rest);
  const section = nextHeading ? rest.slice(0, nextHeading.index) : rest;

  const rawTitle = match[1].replace(/\s*—\s*Componentes Interactivos$/i, '').trim();
  const subtitleMatch = section.match(/\*\*Subtítulo:\*\*\s*(.+)/);
  const categoryMatch = section.match(/\*\*Categoría:\*\*\s*(.+)/);

  const htmlBlocks = Array.from(section.matchAll(/```html\r?\n([\s\S]*?)```/g)).map((m) => m[1].trim());
  const cssBlocks = Array.from(section.matchAll(/```css\r?\n([\s\S]*?)```/g)).map((m) => m[1].trim());

  const tokensCss = blockNum === 1 ? '' : cssBlocks[0] || '';
  const layoutCss = blockNum === 1 ? '' : cssBlocks[1] || '';
  const componentCss = blockNum === 1
    ? cssBlocks.join('\n\n')
    : cssBlocks.slice(2).join('\n\n') || cssBlocks[cssBlocks.length - 1] || '';
  const componentHtml = htmlBlocks.join('\n\n');

  return {
    styleId: styleNumStr,
    title: rawTitle,
    subtitle: subtitleMatch?.[1]?.trim() || 'Sistema de componentes interactivos en CSS Vanilla puro',
    category: categoryMatch?.[1]?.trim() || 'CSS Vanilla · Paged Media',
    tokensCss,
    layoutCss,
    componentHtml,
    componentCss,
    sourceBlock: `Bloque ${blockNum}`,
  };
}

app.get('/api/resources/catalog', (_req, res) => {
  const idx = getResourceIndex();
  const themes = Array.from(idx.themes.values()).map(({ id, title, contrastNote, inkCoverage }) => ({
    id,
    title,
    contrastNote,
    inkCoverage,
  }));
  const patterns = Array.from(idx.patterns.values()).map(({ id, name, styleHint, description }) => ({
    id,
    name,
    styleHint,
    description,
  }));
  const coreLayers = CORE_LAYER_PREFIXES.filter((p) => idx.coreFiles.has(p));
  res.json({ themes, patterns, coreLayers });
});

app.get('/api/resources/bundle', (req, res) => {
  const idx = getResourceIndex();
  const rawTheme = typeof req.query['theme'] === 'string' ? req.query['theme'].trim() : '001';
  const rawPattern = typeof req.query['pattern'] === 'string' ? req.query['pattern'].trim() : 'split';
  const includeCore = req.query['includeCore'] !== '0';

  const safeThemeId = /^\d{3}$/.test(rawTheme) && idx.themes.has(rawTheme) ? rawTheme : '001';
  const safePatternId =
    /^[a-z0-9-]+$/.test(rawPattern) && idx.patterns.has(rawPattern) ? rawPattern : 'split';

  const themeEntry = idx.themes.get(safeThemeId);
  const patternEntry = idx.patterns.get(safePatternId);

  const themeCss = themeEntry ? readSafeAsset(idx.assetsDir, themeEntry.file) : '';
  const patternCss = patternEntry ? readSafeAsset(idx.assetsDir, patternEntry.file) : '';

  let coreCss = '';
  if (includeCore) {
    coreCss = CORE_LAYER_PREFIXES.map((layer) => {
      const file = idx.coreFiles.get(layer);
      return file ? readSafeAsset(idx.assetsDir, file) : '';
    })
      .filter(Boolean)
      .join('\n\n');
  }

  res.json({
    themeId: safeThemeId,
    themeTitle: themeEntry?.title || `Estilo ${safeThemeId}`,
    themeCss,
    patternId: safePatternId,
    patternTitle: patternEntry?.name || safePatternId,
    patternCss,
    coreCss,
  });
});

app.get('/api/resources/snippet', (req, res) => {
  const idx = getResourceIndex();
  const rawStyleId = typeof req.query['styleId'] === 'string' ? req.query['styleId'].trim() : '001';

  const styleIdMatch = rawStyleId.match(/^S2-(\d{2})$/i);
  const numericId = /^\d{3}$/.test(rawStyleId)
    ? Math.min(184, Math.max(1, Number(rawStyleId)))
    : styleIdMatch
      ? Math.min(184, 161 + Number(styleIdMatch[1]))
      : null;

  if (numericId === null) {
    res.status(400).json({ error: 'Identificador de estilo inválido.' });
    return;
  }

  const paddedId = String(numericId).padStart(3, '0');
  const blockNum = getBlockNumberForStyle(numericId);
  const blockFile = idx.blockFiles.get(blockNum);

  if (!blockFile) {
    res.status(404).json({ error: 'Bloque de diseño no encontrado.' });
    return;
  }

  const md = readSafeAsset(idx.assetsDir, blockFile);
  const parsed = parseStyleSnippetFromMarkdown(md, paddedId, blockNum);
  if (!parsed) {
    res.status(404).json({ error: `Especificación no encontrada para el estilo ${paddedId}.` });
    return;
  }

  res.json(parsed);
});

function getGeminiClient(): GoogleGenAI | null {
  const apiKey = process.env['GEMINI_API_KEY'];
  if (!apiKey || apiKey === 'MY_GEMINI_API_KEY') {
    return null;
  }
  return new GoogleGenAI({
    apiKey,
    httpOptions: { headers: { 'User-Agent': 'aistudio-build' } },
  });
}

function getHttpStatusFromError(err: unknown): number {
  const e = err as { status?: number; statusCode?: number; code?: number };
  const status = e?.status || e?.statusCode || e?.code;
  if (typeof status === 'number' && status >= 400 && status <= 599) {
    return status;
  }
  return 500;
}

function stripHtmlToText(html: string): { title: string; metaDescription: string; colors: string[]; excerpt: string } {
  const titleMatch = html.match(/<title[^>]*>([\s\S]*?)<\/title>/i);
  const metaMatch = html.match(/<meta[^>]*name=["']description["'][^>]*content=["']([^"']*)["']/i);
  const hexMatches = Array.from(new Set((html.match(/#[0-9A-Fa-f]{6}\b/g) || []).slice(0, 12)));
  const cleaned = html
    .replace(/<script[\s\S]*?<\/script>/gi, ' ')
    .replace(/<style[\s\S]*?<\/style>/gi, ' ')
    .replace(/<[^>]+>/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
  return {
    title: titleMatch?.[1]?.trim() || '',
    metaDescription: metaMatch?.[1]?.trim() || '',
    colors: hexMatches,
    excerpt: cleaned.slice(0, 2600),
  };
}

app.post('/api/agent/compose', async (req, res) => {
  const ai = getGeminiClient();
  if (!ai) {
    res.status(503).json({
      error: 'GEMINI_API_KEY no configurada en el servidor. Configura la clave en Secrets para activar el Agente Creativo IA.',
    });
    return;
  }

  const { brief, flowId, catalogSummary, styleSummary, vectorIds } = req.body as {
    brief?: string;
    flowId?: string;
    catalogSummary?: { id: string; title: string; niche: string; defaultArchetype: string }[];
    styleSummary?: { id: string; name: string; category: string; ticketRange: string }[];
    vectorIds?: string[];
  };

  if (!brief || typeof brief !== 'string' || !brief.trim()) {
    res.status(400).json({ error: 'Debes describir tu proyecto o campaña en el brief.' });
    return;
  }

  const catalogList = (catalogSummary || [])
    .slice(0, 80)
    .map((p) => `${p.id}: ${p.title} (${p.niche}, ${p.defaultArchetype})`)
    .join('\n');

  const styleList = (styleSummary || [])
    .slice(0, 100)
    .map((s) => `${s.id}: ${s.name} [${s.category}, ${s.ticketRange}]`)
    .join('\n');

  try {
    const response = await ai.models.generateContent({
      model: 'gemini-4-hydrogen',
      contents: `Brief del usuario: "${brief.trim()}"
Flujo solicitado: ${flowId || 'personalizado'}

CATÁLOGO DISPONIBLE (ID: Título):
${catalogList}

ESTILOS VISUALES DISPONIBLES (ID: Nombre):
${styleList}

EMBLEMAS VECTORIALES DISPONIBLES: ${(vectorIds || []).join(', ')}`,
      config: {
        systemInstruction:
          'Eres el Director Creativo Senior de Atelier Digital. Tu tarea es transformar el brief del usuario en una dirección de arte y copywriting completa en ESPAÑOL. Selecciona SIEMPRE un productId real de la lista proporcionada, un styleId real de la lista proporcionada y un vectorAssetId real. Adapta el copy (brandName, badge, headline, subheadline, ctaPrimary, ctaSecondary, author y exactamente 4 moduleTitles) al sector y tono del brief con lenguaje comercial profesional y cero relleno genérico.',
        responseMimeType: 'application/json',
        responseSchema: {
          type: Type.OBJECT,
          properties: {
            productId: { type: Type.STRING },
            styleId: { type: Type.STRING },
            format: {
              type: Type.STRING,
              enum: ['web', 'app', 'editorial', 'brandkit', 'marketing'],
            },
            marketingSubFormat: {
              type: Type.STRING,
              enum: [
                'poster-bundle',
                'etsy-banner',
                'brochure',
                'skincare-label',
                'business-card',
                'menu-calendar',
              ],
            },
            textEffect: {
              type: Type.STRING,
              enum: ['none', 'shadow-3d', 'outline', 'arch', 'double-layer', 'metallic'],
            },
            vectorAssetId: { type: Type.STRING },
            brandName: { type: Type.STRING },
            badge: { type: Type.STRING },
            headline: { type: Type.STRING },
            subheadline: { type: Type.STRING },
            ctaPrimary: { type: Type.STRING },
            ctaSecondary: { type: Type.STRING },
            author: { type: Type.STRING },
            moduleTitles: {
              type: Type.ARRAY,
              items: { type: Type.STRING },
            },
            rationale: { type: Type.STRING },
          },
          required: [
            'productId',
            'styleId',
            'format',
            'marketingSubFormat',
            'textEffect',
            'vectorAssetId',
            'brandName',
            'badge',
            'headline',
            'subheadline',
            'ctaPrimary',
            'ctaSecondary',
            'author',
            'moduleTitles',
            'rationale',
          ],
        },
      },
    });

    const parsed = JSON.parse(response.text || '{}');
    res.json(parsed);
  } catch (err) {
    const status = getHttpStatusFromError(err);
    const message = err instanceof Error ? err.message : 'Error al ejecutar el Agente Creativo.';
    res.status(status).json({ error: message });
  }
});

app.post('/api/brand/extract', async (req, res) => {
  const ai = getGeminiClient();
  if (!ai) {
    res.status(503).json({
      error: 'GEMINI_API_KEY no configurada en el servidor. Configura la clave en Secrets para extraer identidad de marca.',
    });
    return;
  }

  const { input, styleSummary, fontCollections, vectorIds } = req.body as {
    input?: string;
    styleSummary?: { id: string; name: string; category: string }[];
    fontCollections?: { id: string; name: string }[];
    vectorIds?: string[];
  };

  if (!input || typeof input !== 'string' || !input.trim()) {
    res.status(400).json({ error: 'Introduce una URL pública o una descripción de tu marca.' });
    return;
  }

  const trimmed = input.trim();
  let sourceContext = `Descripción directa de marca: ${trimmed}`;

  if (/^https?:\/\//i.test(trimmed)) {
    try {
      const controller = new AbortController();
      const timeout = setTimeout(() => controller.abort(), 6000);
      const pageRes = await fetch(trimmed, {
        signal: controller.signal,
        headers: { 'User-Agent': 'AtelierDigitalBrandBot/1.0' },
      });
      clearTimeout(timeout);
      if (!pageRes.ok) {
        res.status(422).json({
          error: `No se pudo leer la URL (${pageRes.status}). Pega una descripción breve de tu marca si el sitio bloquea bots.`,
        });
        return;
      }
      const html = await pageRes.text();
      const parsedHtml = stripHtmlToText(html);
      sourceContext = `URL analizada: ${trimmed}
Título HTML: ${parsedHtml.title}
Meta descripción: ${parsedHtml.metaDescription}
Colores HEX detectados en HTML/CSS: ${parsedHtml.colors.join(', ') || 'ninguno explícito'}
Extracto de contenido: ${parsedHtml.excerpt}`;
    } catch {
      res.status(422).json({
        error: 'No se pudo conectar con la URL indicada (timeout o bloqueo CORS/firewall). Prueba con otra URL pública o describe la marca en texto.',
      });
      return;
    }
  }

  const styleList = (styleSummary || [])
    .slice(0, 100)
    .map((s) => `${s.id}: ${s.name} [${s.category}]`)
    .join('\n');

  const fontList = (fontCollections || []).map((f) => `${f.id}: ${f.name}`).join(', ');

  try {
    const response = await ai.models.generateContent({
      model: 'gemini-4-hydrogen',
      contents: `${sourceContext}

ESTILOS VISUALES DISPONIBLES:
${styleList}

COLECCIONES TIPOGRÁFICAS: ${fontList}
EMBLEMAS VECTORIALES: ${(vectorIds || []).join(', ')}`,
      config: {
        systemInstruction:
          'Eres un estratega de Brand Studio. Extrae o sintetiza una identidad de marca coherente en ESPAÑOL a partir de la URL o descripción proporcionada. Devuelve colores HEX válidos (#RRGGBB) con alto contraste, un nombre de marca limpio, un tagline breve, la mejor colección tipográfica, el mejor styleId real de la lista y el vectorAssetId más afín.',
        responseMimeType: 'application/json',
        responseSchema: {
          type: Type.OBJECT,
          properties: {
            brandName: { type: Type.STRING },
            tagline: { type: Type.STRING },
            primaryColor: { type: Type.STRING },
            secondaryColor: { type: Type.STRING },
            fontCollectionId: { type: Type.STRING },
            recommendedStyleId: { type: Type.STRING },
            vectorAssetId: { type: Type.STRING },
            voiceNotes: { type: Type.STRING },
          },
          required: [
            'brandName',
            'tagline',
            'primaryColor',
            'secondaryColor',
            'fontCollectionId',
            'recommendedStyleId',
            'vectorAssetId',
            'voiceNotes',
          ],
        },
      },
    });

    const parsed = JSON.parse(response.text || '{}');
    res.json(parsed);
  } catch (err) {
    const status = getHttpStatusFromError(err);
    const message = err instanceof Error ? err.message : 'Error al analizar la marca.';
    res.status(status).json({ error: message });
  }
});

// ════════════════════════════════════════════════════════════════════════════
// FIRST-PARTY GROWTH ANALYTICS, BOT FILTER, UTM & WEBMASTER COLLECTOR
// ════════════════════════════════════════════════════════════════════════════

interface StoredGrowthEvent {
  id: string;
  siteId: string;
  timestamp: string;
  eventName: string;
  path: string;
  referrer: string;
  channel: string;
  utmSource: string;
  utmMedium: string;
  utmCampaign: string;
  utmContent: string;
  utmTerm: string;
  device: 'desktop' | 'tablet' | 'mobile' | 'bot';
  os: string;
  browser: string;
  locale: string;
  trafficQuality: 'human' | 'bot';
  botCategory: string;
  statusCode?: number;
  errorMessage?: string;
}

const MAX_GROWTH_EVENTS = 2500;
let growthEventsMemory: StoredGrowthEvent[] | null = null;

function getGrowthStoragePath(): { dir: string; file: string } {
  const dir = resolve(process.cwd(), '.atelier-data');
  const file = resolve(dir, 'growth-events.json');
  if (!file.startsWith(dir + sep)) {
    throw new Error('Ruta de almacenamiento inválida.');
  }
  return { dir, file };
}

function loadGrowthEvents(): StoredGrowthEvent[] {
  if (growthEventsMemory !== null) return growthEventsMemory;
  try {
    const { file } = getGrowthStoragePath();
    if (existsSync(file)) {
      const raw = readFileSync(file, 'utf8');
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed)) {
        growthEventsMemory = parsed.slice(-MAX_GROWTH_EVENTS);
        return growthEventsMemory;
      }
    }
  } catch {
    // Fallback to in-memory store
  }
  growthEventsMemory = [];
  return growthEventsMemory;
}

function persistGrowthEvents(events: StoredGrowthEvent[]): void {
  const bounded = events.slice(-MAX_GROWTH_EVENTS);
  growthEventsMemory = bounded;
  try {
    const { dir, file } = getGrowthStoragePath();
    if (!existsSync(dir)) {
      mkdirSync(dir, { recursive: true });
    }
    writeFileSync(file, JSON.stringify(bounded), 'utf8');
  } catch {
    // Read-only filesystem safe fallback: keep in memory
  }
}

function cleanGrowthStr(input: unknown, maxLen: number): string {
  if (typeof input !== 'string') return '';
  let out = '';
  for (let i = 0; i < input.length && out.length < maxLen; i++) {
    const code = input.charCodeAt(i);
    if (code >= 32 && code !== 127) {
      out += input[i];
    }
  }
  return out.trim();
}

function sanitizeSiteId(raw: unknown): string {
  const s = cleanGrowthStr(raw, 64);
  if (/^[a-zA-Z0-9_-]{2,64}$/.test(s)) return s;
  return 'atelier-default';
}

function sanitizeEventName(raw: unknown): string {
  const s = cleanGrowthStr(raw, 64);
  if (/^[a-zA-Z0-9_.:-]{1,64}$/.test(s)) return s;
  return 'page_view';
}

function sanitizePathOrUrl(raw: unknown, fallback = '/'): string {
  const s = cleanGrowthStr(raw, 280);
  if (!s) return fallback;
  if (/^(javascript|data|vbscript):/i.test(s)) return fallback;
  return s;
}

function classifyUserAgent(uaRaw: string, simulatedBotHint?: string): {
  trafficQuality: 'human' | 'bot';
  botCategory: string;
  device: 'desktop' | 'tablet' | 'mobile' | 'bot';
  os: string;
  browser: string;
} {
  const hint = cleanGrowthStr(simulatedBotHint, 40).toLowerCase();
  const ua = (uaRaw || '').toLowerCase();

  let botCategory = '';
  if (hint === 'scraper' || /headless|puppeteer|playwright|selenium|scrapy|python-requests|curl|wget/.test(ua)) {
    botCategory = 'Headless / Scraper';
  } else if (hint === 'crawler' || /googlebot|bingbot|yandex|duckduckbot|baiduspider|applebot|crawler|spider/.test(ua)) {
    botCategory = 'Search Crawler';
  } else if (hint === 'social-bot' || /facebookexternalhit|twitterbot|linkedinbot|slackbot|whatsapp|discordbot/.test(ua)) {
    botCategory = 'Social Preview Bot';
  } else if (hint === 'monitor' || /uptimerobot|pingdom|lighthouse|gtmetrix|bot\b/.test(ua)) {
    botCategory = 'Monitor / Audit Bot';
  }

  if (botCategory) {
    return {
      trafficQuality: 'bot',
      botCategory,
      device: 'bot',
      os: 'Automated',
      browser: botCategory,
    };
  }

  let device: 'desktop' | 'tablet' | 'mobile' = 'desktop';
  if (/ipad|tablet|playbook|silk/.test(ua)) device = 'tablet';
  else if (/mobile|iphone|android/.test(ua)) device = 'mobile';

  let os = 'Desktop OS';
  if (/iphone|ipad|ios/.test(ua)) os = 'iOS';
  else if (/android/.test(ua)) os = 'Android';
  else if (/mac os|macintosh/.test(ua)) os = 'macOS';
  else if (/windows/.test(ua)) os = 'Windows';
  else if (/linux/.test(ua)) os = 'Linux';

  let browser = 'Modern Browser';
  if (/edg\//.test(ua)) browser = 'Edge';
  else if (/chrome|crios/.test(ua)) browser = 'Chrome';
  else if (/firefox|fxios/.test(ua)) browser = 'Firefox';
  else if (/safari/.test(ua)) browser = 'Safari';

  return {
    trafficQuality: 'human',
    botCategory: 'Human Verified',
    device,
    os,
    browser,
  };
}

function classifyTrafficChannel(utmSource: string, utmMedium: string, referrer: string): string {
  const src = utmSource.toLowerCase();
  const med = utmMedium.toLowerCase();
  const ref = referrer.toLowerCase();

  if (/(cpc|ppc|paid|ads|display|sponsored)/.test(med) || /(meta_ads|google_ads|tiktok_ads)/.test(src)) {
    return 'Paid Ads';
  }
  if (/(email|newsletter|drip|digest)/.test(med) || /(mailchimp|convertkit|substack|beehiiv)/.test(src)) {
    return 'Email';
  }
  if (
    /(social|organic_social|bio)/.test(med) ||
    /(instagram|youtube|tiktok|linkedin|twitter|x\.com|facebook|pinterest|threads)/.test(src) ||
    /(instagram|youtube|tiktok|linkedin|twitter|t\.co|facebook|pinterest)/.test(ref)
  ) {
    return 'Social';
  }
  if (
    /(organic|seo)/.test(med) ||
    /(google|bing|duckduckgo|yahoo|ecosia)/.test(src) ||
    /(google\.|bing\.|duckduckgo\.|yahoo\.)/.test(ref)
  ) {
    return 'Search (SEO)';
  }
  if (ref && !ref.startsWith('/')) {
    return 'Referral';
  }
  return 'Direct';
}

function toCountList(map: Map<string, number>, total: number) {
  return Array.from(map.entries())
    .sort((a, b) => b[1] - a[1])
    .slice(0, 10)
    .map(([name, count]) => ({
      name,
      count,
      sharePct: total > 0 ? Math.round((count / total) * 1000) / 10 : 0,
    }));
}

app.options('/api/growth/collect', (_req, res) => {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Methods', 'POST, OPTIONS');
  res.setHeader('Access-Control-Allow-Headers', 'Content-Type');
  res.status(204).end();
});

app.post(
  '/api/growth/collect',
  express.text({ type: 'text/plain', limit: '64kb' }),
  (req, res) => {
    res.setHeader('Access-Control-Allow-Origin', '*');
    let bodyObj: Record<string, unknown> = {};
    if (typeof req.body === 'string') {
      try {
        const parsed = JSON.parse(req.body);
        if (parsed && typeof parsed === 'object') {
          bodyObj = parsed as Record<string, unknown>;
        }
      } catch {
        res.status(400).json({ error: 'Payload de evento inválido.' });
        return;
      }
    } else if (req.body && typeof req.body === 'object') {
      bodyObj = req.body as Record<string, unknown>;
    }

    const siteId = sanitizeSiteId(bodyObj['siteId']);
    const eventName = sanitizeEventName(bodyObj['eventName']);
    const pathVal = sanitizePathOrUrl(bodyObj['path'], '/');
    const referrer = sanitizePathOrUrl(bodyObj['referrer'], '');
    const utmSource = cleanGrowthStr(bodyObj['utmSource'], 80);
    const utmMedium = cleanGrowthStr(bodyObj['utmMedium'], 80);
    const utmCampaign = cleanGrowthStr(bodyObj['utmCampaign'], 100);
    const utmContent = cleanGrowthStr(bodyObj['utmContent'], 100);
    const utmTerm = cleanGrowthStr(bodyObj['utmTerm'], 100);
    const locale = cleanGrowthStr(bodyObj['locale'], 16) || 'es';
    const simDevice = cleanGrowthStr(bodyObj['deviceHint'], 16);
    const simBot = cleanGrowthStr(bodyObj['botHint'], 32);
    const uaHeader = cleanGrowthStr(req.headers['user-agent'], 300);

    const parsedUa = classifyUserAgent(uaHeader, simBot);
    const device: StoredGrowthEvent['device'] =
      parsedUa.trafficQuality === 'bot'
        ? 'bot'
        : simDevice === 'mobile' || simDevice === 'tablet' || simDevice === 'desktop'
          ? simDevice
          : parsedUa.device;

    const statusCodeNum = Number(bodyObj['statusCode']);
    const statusCode =
      Number.isFinite(statusCodeNum) && statusCodeNum >= 100 && statusCodeNum <= 599
        ? Math.trunc(statusCodeNum)
        : undefined;
    const errorMessage = cleanGrowthStr(bodyObj['errorMessage'], 240) || undefined;

    const record: StoredGrowthEvent = {
      id: randomUUID().slice(0, 12),
      siteId,
      timestamp: new Date().toISOString(),
      eventName,
      path: pathVal,
      referrer,
      channel: classifyTrafficChannel(utmSource, utmMedium, referrer),
      utmSource,
      utmMedium,
      utmCampaign,
      utmContent,
      utmTerm,
      device,
      os: parsedUa.os,
      browser: parsedUa.browser,
      locale,
      trafficQuality: parsedUa.trafficQuality,
      botCategory: parsedUa.botCategory,
      statusCode,
      errorMessage,
    };

    const events = loadGrowthEvents();
    events.push(record);
    persistGrowthEvents(events);

    res.status(201).json({ ok: true, id: record.id, quality: record.trafficQuality });
  }
);

app.get('/api/growth/report', (req, res) => {
  const siteId = sanitizeSiteId(req.query['siteId']);
  const rangeParam = cleanGrowthStr(req.query['range'], 10);
  const range =
    rangeParam === '24h' || rangeParam === '7d' || rangeParam === '30d' || rangeParam === 'all'
      ? rangeParam
      : '30d';
  const qualityParam = cleanGrowthStr(req.query['quality'], 10);
  const quality =
    qualityParam === 'human' || qualityParam === 'bot' || qualityParam === 'all'
      ? qualityParam
      : 'all';

  const now = Date.now();
  const rangeMs =
    range === '24h'
      ? 24 * 3600 * 1000
      : range === '7d'
        ? 7 * 24 * 3600 * 1000
        : range === '30d'
          ? 30 * 24 * 3600 * 1000
          : Number.POSITIVE_INFINITY;

  const siteEvents = loadGrowthEvents().filter((ev) => {
    if (ev.siteId !== siteId) return false;
    if (Number.isFinite(rangeMs)) {
      const ts = Date.parse(ev.timestamp);
      if (Number.isFinite(ts) && now - ts > rangeMs) return false;
    }
    return true;
  });

  const humanEventsTotal = siteEvents.filter((e) => e.trafficQuality === 'human').length;
  const botEventsTotal = siteEvents.filter((e) => e.trafficQuality === 'bot').length;

  const filtered = siteEvents.filter((ev) =>
    quality === 'all' ? true : ev.trafficQuality === quality
  );

  const eventCounts: Record<string, number> = {};
  const pathSet = new Set<string>();
  const channelMap = new Map<string, number>();
  const deviceMap = new Map<string, number>();
  const browserMap = new Map<string, number>();
  const botMap = new Map<string, number>();
  const utmMap = new Map<
    string,
    { source: string; medium: string; campaign: string; channel: string; hits: number; conversions: number }
  >();
  const webmasterIssues: {
    id: string;
    timestamp: string;
    type: 'http_error' | 'js_error';
    statusCode: number;
    path: string;
    message: string;
    device: string;
  }[] = [];

  for (const ev of filtered) {
    eventCounts[ev.eventName] = (eventCounts[ev.eventName] || 0) + 1;
    pathSet.add(ev.path);
    channelMap.set(ev.channel, (channelMap.get(ev.channel) || 0) + 1);
    deviceMap.set(ev.device, (deviceMap.get(ev.device) || 0) + 1);
    browserMap.set(ev.browser, (browserMap.get(ev.browser) || 0) + 1);

    if (ev.trafficQuality === 'bot') {
      botMap.set(ev.botCategory, (botMap.get(ev.botCategory) || 0) + 1);
    }

    if (ev.utmSource || ev.utmCampaign || ev.utmMedium) {
      const key = `${ev.utmSource || '(direct)'}|${ev.utmMedium || '(none)'}|${ev.utmCampaign || '(sin campaña)'}`;
      const existing = utmMap.get(key) || {
        source: ev.utmSource || '(direct)',
        medium: ev.utmMedium || '(none)',
        campaign: ev.utmCampaign || '(sin campaña)',
        channel: ev.channel,
        hits: 0,
        conversions: 0,
      };
      existing.hits += 1;
      if (ev.eventName === 'purchase' || ev.eventName === 'conversion') {
        existing.conversions += 1;
      }
      utmMap.set(key, existing);
    }

    if (ev.eventName === 'js_error' || (ev.statusCode !== undefined && ev.statusCode >= 400)) {
      webmasterIssues.push({
        id: ev.id,
        timestamp: ev.timestamp,
        type: ev.eventName === 'js_error' ? 'js_error' : 'http_error',
        statusCode: ev.statusCode || 500,
        path: ev.path,
        message: ev.errorMessage || 'Error registrado en runtime del cliente',
        device: ev.device,
      });
    }
  }

  const pageViews = eventCounts['page_view'] || 0;
  const purchases = (eventCounts['purchase'] || 0) + (eventCounts['conversion'] || 0);
  const baseForRate = pageViews > 0 ? pageViews : filtered.length;
  const conversionRatePct =
    baseForRate > 0 ? Math.round((purchases / baseForRate) * 1000) / 10 : 0;

  const utmTable = Array.from(utmMap.values())
    .sort((a, b) => b.hits - a.hits)
    .slice(0, 15)
    .map((row) => ({
      ...row,
      conversionPct: row.hits > 0 ? Math.round((row.conversions / row.hits) * 1000) / 10 : 0,
    }));

  res.json({
    siteId,
    range,
    quality,
    totalEvents: filtered.length,
    humanEvents: humanEventsTotal,
    botEvents: botEventsTotal,
    uniquePaths: pathSet.size,
    conversionRatePct,
    eventCounts,
    channels: toCountList(channelMap, filtered.length),
    devices: toCountList(deviceMap, filtered.length),
    browsers: toCountList(browserMap, filtered.length),
    botCategories: toCountList(botMap, botEventsTotal),
    utmTable,
    webmasterIssues: webmasterIssues.slice(-15).reverse(),
    recentEvents: filtered.slice(-25).reverse(),
  });
});

app.delete('/api/growth/events', (req, res) => {
  const siteId = sanitizeSiteId(req.query['siteId']);
  const remaining = loadGrowthEvents().filter((ev) => ev.siteId !== siteId);
  persistGrowthEvents(remaining);
  res.json({ ok: true, siteId });
});

app.get('/api/growth/tracker.js', (req, res) => {
  const siteId = sanitizeSiteId(req.query['siteId']);
  const proto = cleanGrowthStr(req.headers['x-forwarded-proto'], 10) || req.protocol || 'https';
  const host = cleanGrowthStr(req.headers['x-forwarded-host'] || req.get('host'), 160);
  const collectEndpoint = host ? `${proto}://${host}/api/growth/collect` : '/api/growth/collect';

  const script = `(function(w,d){
  if(w.AtelierGrowth)return;
  var SITE_ID=${JSON.stringify(siteId)};
  var ENDPOINT=${JSON.stringify(collectEndpoint)};
  var params=new URLSearchParams(w.location.search||'');
  function send(eventName,extra){
    try{
      var payload=Object.assign({
        siteId:SITE_ID,
        eventName:String(eventName||'page_view').slice(0,64),
        path:w.location.pathname||'/',
        referrer:d.referrer||'',
        utmSource:params.get('utm_source')||'',
        utmMedium:params.get('utm_medium')||'',
        utmCampaign:params.get('utm_campaign')||'',
        utmContent:params.get('utm_content')||'',
        utmTerm:params.get('utm_term')||'',
        locale:(navigator.language||'es').slice(0,5)
      },extra||{});
      var body=JSON.stringify(payload);
      if(navigator.sendBeacon){
        navigator.sendBeacon(ENDPOINT,new Blob([body],{type:'text/plain'}));
      }else{
        fetch(ENDPOINT,{method:'POST',headers:{'Content-Type':'application/json'},body:body,keepalive:true}).catch(function(){});
      }
    }catch(_e){}
  }
  w.AtelierGrowth={track:send,siteId:SITE_ID};
  if(d.readyState==='complete'||d.readyState==='interactive'){send('page_view');}
  else{d.addEventListener('DOMContentLoaded',function(){send('page_view');});}
  d.addEventListener('click',function(ev){
    var el=ev.target&&ev.target.closest?ev.target.closest('[data-atelier-event]'):null;
    if(el){send(el.getAttribute('data-atelier-event'));}
  });
  w.addEventListener('error',function(ev){
    send('js_error',{statusCode:500,errorMessage:String((ev&&ev.message)||'Script Error').slice(0,200)});
  });
})(window,document);`;

  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Content-Type', 'application/javascript; charset=utf-8');
  res.setHeader('Cache-Control', 'no-store');
  res.send(script);
});

/**
 * Serve static files from /browser
 */
app.use(
  express.static(browserDistFolder, {
    maxAge: '1y',
    index: false,
    redirect: false,
  }),
);

/**
 * Handle all other requests by rendering the Angular application.
 */
app.use((req, res, next) => {
  angularApp
    .handle(req)
    .then((response) =>
      response ? writeResponseToNodeResponse(response, res) : next(),
    )
    .catch(next);
});

/**
 * Start the server if this module is the main entry point, or it is ran via PM2.
 */
if (isMainModule(import.meta.url) || process.env['pm_id']) {
  const port = process.env['PORT'] || 4000;
  app.listen(port, (error) => {
    if (error) {
      throw error;
    }

    console.log(`Node Express server listening on http://localhost:${port}`);
  });
}

export const reqHandler = createNodeRequestHandler(app);
