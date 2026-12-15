import { computed, inject, Injectable, PLATFORM_ID, signal } from '@angular/core';
import { isPlatformBrowser } from '@angular/common';
import { INFOPRODUCT_CATALOG, LICENSE_TIERS, QA_CHECKLIST } from '../data/products.data';
import { VISUAL_STYLES } from '../data/styles.data';
import { COMPATIBILITY_MATRIX } from '../data/compatibility.data';
import { INDUSTRY_ECOSYSTEMS, PACKAGING_TIERS, STRATEGIC_BUNDLES } from '../data/bundles.data';
import {
  AI_FLOW_PRESETS,
  FONT_FOUNDRY_COLLECTIONS,
  VECTOR_ASSETS,
} from '../data/vector-library.data';
import {
  BrandKitDna,
  ColorSchemeMode,
  CompatibilityMatch,
  CreativeAgentResult,
  InfoproductTemplate,
  InkCoverageMode,
  LiveTemplateArchetype,
  MarketingSubFormat,
  PaperFormat,
  SavedStudioProject,
  StudioCanvasMode,
  SystemDocSubMode,
  TextEffectPreset,
  VisualStyle,
  VisualStyleTokens,
  WorkspaceView,
} from '../models/studio.models';
import { DesignSystemResources } from './design-system-resources';

const STORAGE_KEYS = {
  projects: 'atelier_digital_projects_v1',
  favProducts: 'atelier_digital_fav_products_v1',
  favStyles: 'atelier_digital_fav_styles_v1',
  brandDna: 'atelier_digital_brand_dna_v1',
};

export interface StudioRecommendation {
  primary: VisualStyle;
  secondary: VisualStyle;
  alternative: VisualStyle;
  rationale: string;
  sourceLabel: string;
}

const DEFAULT_BRAND_DNA: BrandKitDna = {
  brandName: 'Atelier Kinetix',
  tagline: 'Sistemas visuales de alto impacto para creadores y consultores',
  websiteUrl: '',
  primaryColor: '#5E6AD2',
  secondaryColor: '#22D3EE',
  fontCollectionId: 'swiss-grotesk',
  vectorAssetId: 'vec-atelier-crest',
  voiceNotes: 'Autoridad sobria, arquitectónica y orientada a resultados medibles.',
};

@Injectable({ providedIn: 'root' })
export class StudioState {
  private readonly platformId = inject(PLATFORM_ID);
  private readonly isBrowser = isPlatformBrowser(this.platformId);
  private readonly resources = inject(DesignSystemResources);

  readonly products = INFOPRODUCT_CATALOG;
  readonly styles = VISUAL_STYLES;
  readonly compatibilityMatrix = COMPATIBILITY_MATRIX;
  readonly bundles = STRATEGIC_BUNDLES;
  readonly ecosystems = INDUSTRY_ECOSYSTEMS;
  readonly licenses = LICENSE_TIERS;
  readonly qaItems = QA_CHECKLIST;
  readonly packagingTiers = PACKAGING_TIERS;
  readonly vectorAssets = VECTOR_ASSETS;
  readonly fontCollections = FONT_FOUNDRY_COLLECTIONS;
  readonly aiFlows = AI_FLOW_PRESETS;

  readonly activeView = signal<WorkspaceView>('studio');
  readonly selectedProductId = signal<string>('021');
  readonly selectedStyleId = signal<string>('001');
  readonly compareStyleId = signal<string>('087');
  readonly previewFormat = signal<LiveTemplateArchetype>('brandkit');
  readonly marketingSubFormat = signal<MarketingSubFormat>('poster-bundle');
  readonly viewportMode = signal<'desktop' | 'tablet' | 'mobile'>('desktop');
  readonly canvasMode = signal<StudioCanvasMode>('focused');
  readonly canvasZoom = signal<number>(1);

  // Paged Media, 181 WCAG Themes & 32 Structural Patterns state
  readonly systemDocSubMode = signal<SystemDocSubMode>('editorial-doc');
  readonly selectedSystemThemeId = signal<string>('001');
  readonly selectedPatternId = signal<string>('split');
  readonly paperFormat = signal<PaperFormat>('A4');
  readonly colorSchemeMode = signal<ColorSchemeMode>('light');
  readonly inkCoverageMode = signal<InkCoverageMode>('low');

  // Growth & First-Party Tracking Export Toggles
  readonly includeGrowthTracking = signal<boolean>(true);
  readonly includeCampaignBlock = signal<boolean>(false);

  // Typography, Text Effects & Vector Suite controls
  readonly textEffect = signal<TextEffectPreset>('none');
  readonly textTracking = signal<number>(-0.02);
  readonly selectedVectorId = signal<string>('vec-atelier-crest');
  readonly vectorStrokeScale = signal<number>(1);
  readonly fontCollectionId = signal<string | null>(null);

  // Editable live copy & token overrides
  readonly brandName = signal<string>('Atelier Kinetix');
  readonly badge = signal<string>('Branding · Edición 021');
  readonly headline = signal<string>('Brand Kit Completo — Estilo Minimalista');
  readonly subheadline = signal<string>(
    'Sistema de identidad visual completo: logo variations, paleta, tipografía, iconografía, papelería, social media y mockups.'
  );
  readonly ctaPrimary = signal<string>('Explorar Sistema Visual');
  readonly ctaSecondary = signal<string>('Ver Especificaciones');
  readonly author = signal<string>('Atelier Kinetix · Sistema Certificado');
  readonly moduleTitles = signal<string[]>([
    '01. Sistema de Logotipo y Retícula',
    '02. Cromática y Tokens Tipográficos',
    '03. Papelería y Aplicaciones Digitales',
    '04. Guía de Estilo y Tono de Marca',
  ]);
  readonly customAccent = signal<string>('');
  readonly customSecondaryAccent = signal<string>('');
  readonly customRadiusPx = signal<number | null>(null);
  readonly checkedQaIds = signal<string[]>(['A1', 'A2', 'A3', 'A4', 'C1', 'C3']);
  readonly projectNotes = signal<string>('');

  // Brand Studio DNA
  readonly brandKitDna = signal<BrandKitDna>(DEFAULT_BRAND_DNA);

  // AI Creative Agent & Brand Extractor state
  readonly agentLoading = signal<boolean>(false);
  readonly agentError = signal<string>('');
  readonly agentRationale = signal<string>('');
  readonly brandExtracting = signal<boolean>(false);
  readonly brandExtractError = signal<string>('');

  // Local persistence collections
  readonly savedProjects = signal<SavedStudioProject[]>([]);
  readonly favoriteProductIds = signal<string[]>(['001', '021', '049']);
  readonly favoriteStyleIds = signal<string[]>(['001', '002', '087', 'S2-01']);

  readonly exportDrawerOpen = signal<boolean>(false);
  readonly toastMessage = signal<string>('');

  private toastTimer: ReturnType<typeof setTimeout> | null = null;

  readonly activeProduct = computed<InfoproductTemplate>(() => {
    const id = this.selectedProductId();
    return this.products.find((p) => p.id === id) ?? this.products[0];
  });

  readonly activeStyle = computed<VisualStyle>(() => {
    const id = this.selectedStyleId();
    return this.styles.find((s) => s.id === id) ?? this.styles[0];
  });

  readonly activeSiteId = computed<string>(() => {
    const p = this.activeProduct().id;
    const s = this.activeStyle().id.toLowerCase().replace(/[^a-z0-9]/g, '');
    return `atelier-${p}-${s}`;
  });

  readonly compareStyle = computed<VisualStyle>(() => {
    const id = this.compareStyleId();
    return this.styles.find((s) => s.id === id) ?? this.styles[1];
  });

  readonly resolvedTokens = computed<VisualStyleTokens>(() => {
    const base = this.activeStyle().tokens;
    const accentOverride = this.customAccent().trim();
    const secondaryOverride = this.customSecondaryAccent().trim();
    const radiusOverride = this.customRadiusPx();
    const fontId = this.fontCollectionId();
    const fontCol = fontId ? this.fontCollections.find((f) => f.id === fontId) : undefined;

    return {
      ...base,
      accent: /^#[0-9A-Fa-f]{6}$/.test(accentOverride) ? accentOverride : base.accent,
      accentSecondary: /^#[0-9A-Fa-f]{6}$/.test(secondaryOverride)
        ? secondaryOverride
        : base.accentSecondary,
      radiusPx: radiusOverride !== null ? radiusOverride : base.radiusPx,
      displayFont: fontCol ? fontCol.displayFont : base.displayFont,
      bodyFont: fontCol ? fontCol.bodyFont : base.bodyFont,
      monoFont: fontCol ? fontCol.monoFont : base.monoFont,
    };
  });

  readonly recommendation = computed<StudioRecommendation>(() => {
    const prod = this.activeProduct();
    const direct = this.compatibilityMatrix.find((c) => c.linkedProductId === prod.id);
    const match: CompatibilityMatch | undefined =
      direct ?? this.findBestCompatibilityForProduct(prod);

    const findStyle = (sid: string, fallbackIdx: number) =>
      this.styles.find((s) => s.id === sid) ?? this.styles[fallbackIdx % this.styles.length];

    if (match) {
      return {
        primary: findStyle(match.primaryStyleId, 0),
        secondary: findStyle(match.secondaryStyleId, 1),
        alternative: findStyle(match.alternativeStyleId, 2),
        rationale: match.rationale,
        sourceLabel: `${match.productName} · ${match.category}`,
      };
    }

    return {
      primary: findStyle('001', 0),
      secondary: findStyle('002', 1),
      alternative: findStyle('019', 2),
      rationale: 'Equilibrio óptimo entre jerarquía modular, legibilidad y conversión comercial.',
      sourceLabel: prod.niche,
    };
  });

  readonly qaScore = computed<number>(() => this.checkedQaIds().length * 5);

  constructor() {
    this.loadFromStorage();
    this.syncCopyFromProduct(this.activeProduct(), false);
  }

  private findBestCompatibilityForProduct(prod: InfoproductTemplate): CompatibilityMatch | undefined {
    const nicheKeyword: Record<string, string[]> = {
      Consultoría: ['CONSULTORÍA', 'METODOLOGÍAS', 'REPORTES'],
      Branding: ['BRANDING'],
      Creadores: ['MEDIA KITS', 'TEMPLATES DE CONTENIDO'],
      Educación: ['PRODUCTOS EDUCATIVOS', 'EDUCACIÓN'],
      Finanzas: ['FINANCIEROS', 'PITCH DECKS'],
      'Salud y Coaching': ['SALUD'],
      'Marketing y Growth': ['PITCH DECKS', 'MEDIA KITS', 'TEMPLATES'],
    };
    const keys = nicheKeyword[prod.niche] ?? ['BRANDING'];
    return this.compatibilityMatrix.find((m) =>
      keys.some((k) => m.category.toUpperCase().includes(k))
    );
  }

  setView(view: WorkspaceView): void {
    this.activeView.set(view);
  }

  selectProduct(productId: string, openInStudio = false, applyRecommendedStyle = false): void {
    const found = this.products.find((p) => p.id === productId);
    if (!found) return;
    this.selectedProductId.set(found.id);
    this.previewFormat.set(found.defaultArchetype);
    this.syncCopyFromProduct(found, true);

    if (applyRecommendedStyle) {
      const rec = this.recommendation();
      this.selectedStyleId.set(rec.primary.id);
      this.resetOverridesOnly();
    }

    if (openInStudio) {
      this.activeView.set('studio');
      this.notify(`Plantilla "${found.title}" cargada en el Estudio`);
    }
  }

  selectStyle(styleId: string, openInStudio = false): void {
    const found = this.styles.find((s) => s.id === styleId);
    if (!found) return;
    this.selectedStyleId.set(found.id);
    this.selectedSystemThemeId.set(this.resources.resolveThemeIdForStyle(found.id));
    this.selectedPatternId.set(this.resources.resolvePatternForStyle(found.id));
    this.resetOverridesOnly();
    if (openInStudio) {
      this.activeView.set('studio');
      this.notify(`Estilo "${found.name}" aplicado al diseño actual`);
    }
  }

  resetOverridesOnly(): void {
    this.customAccent.set('');
    this.customSecondaryAccent.set('');
    this.customRadiusPx.set(null);
    this.fontCollectionId.set(null);
  }

  syncCopyFromProduct(prod: InfoproductTemplate, resetOverrides = true): void {
    this.brandName.set(prod.sampleContent.brandName);
    this.badge.set(prod.sampleContent.badge);
    this.headline.set(prod.sampleContent.headline);
    this.subheadline.set(prod.sampleContent.subheadline);
    this.ctaPrimary.set(prod.sampleContent.ctaPrimary);
    this.ctaSecondary.set(prod.sampleContent.ctaSecondary);
    this.author.set(prod.sampleContent.author);
    this.moduleTitles.set([...prod.sampleContent.moduleTitles]);
    if (resetOverrides) {
      this.resetOverridesOnly();
    }
  }

  saveBrandKitFromCurrent(): void {
    const tokens = this.resolvedTokens();
    const dna: BrandKitDna = {
      brandName: this.brandName(),
      tagline: this.subheadline().slice(0, 120),
      websiteUrl: this.brandKitDna().websiteUrl,
      primaryColor: tokens.accent,
      secondaryColor: tokens.accentSecondary,
      fontCollectionId: this.fontCollectionId() || 'swiss-grotesk',
      vectorAssetId: this.selectedVectorId(),
      voiceNotes: this.badge(),
    };
    this.brandKitDna.set(dna);
    this.saveKey(STORAGE_KEYS.brandDna, dna);
    this.notify(`Brand DNA "${dna.brandName}" guardado para reutilización global`);
  }

  updateBrandKitDna(partial: Partial<BrandKitDna>): void {
    this.brandKitDna.update((curr) => {
      const next = { ...curr, ...partial };
      this.saveKey(STORAGE_KEYS.brandDna, next);
      return next;
    });
  }

  applyBrandKitDnaToCanvas(): void {
    const dna = this.brandKitDna();
    this.brandName.set(dna.brandName);
    if (dna.tagline) {
      this.subheadline.set(dna.tagline);
    }
    if (/^#[0-9A-Fa-f]{6}$/.test(dna.primaryColor)) {
      this.customAccent.set(dna.primaryColor);
    }
    if (/^#[0-9A-Fa-f]{6}$/.test(dna.secondaryColor)) {
      this.customSecondaryAccent.set(dna.secondaryColor);
    }
    if (dna.fontCollectionId) {
      this.fontCollectionId.set(dna.fontCollectionId);
    }
    if (dna.vectorAssetId) {
      this.selectedVectorId.set(dna.vectorAssetId);
    }
    this.notify(`Brand DNA "${dna.brandName}" aplicado a la plantilla actual`);
  }

  async runCreativeAgent(brief: string, flowId?: string): Promise<void> {
    if (!this.isBrowser) return;
    this.agentLoading.set(true);
    this.agentError.set('');

    try {
      const catalogSummary = this.products.map((p) => ({
        id: p.id,
        title: p.title,
        niche: p.niche,
        defaultArchetype: p.defaultArchetype,
      }));
      const styleSummary = this.styles.map((s) => ({
        id: s.id,
        name: s.name,
        category: s.category,
        ticketRange: s.ticketRange,
      }));
      const vectorIds = this.vectorAssets.map((v) => v.id);

      const response = await fetch('/api/agent/compose', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ brief, flowId, catalogSummary, styleSummary, vectorIds }),
      });

      const data = (await response.json()) as CreativeAgentResult & { error?: string };
      if (!response.ok) {
        this.agentError.set(data.error || 'No se pudo completar la composición con el Agente IA.');
        return;
      }

      if (data.productId && this.products.some((p) => p.id === data.productId)) {
        this.selectedProductId.set(data.productId);
      }
      if (data.styleId && this.styles.some((s) => s.id === data.styleId)) {
        this.selectedStyleId.set(data.styleId);
      }
      this.resetOverridesOnly();

      if (data.format) this.previewFormat.set(data.format);
      if (data.marketingSubFormat) this.marketingSubFormat.set(data.marketingSubFormat);
      if (data.textEffect) this.textEffect.set(data.textEffect);
      if (data.vectorAssetId && this.vectorAssets.some((v) => v.id === data.vectorAssetId)) {
        this.selectedVectorId.set(data.vectorAssetId);
      }
      if (data.brandName) this.brandName.set(data.brandName);
      if (data.badge) this.badge.set(data.badge);
      if (data.headline) this.headline.set(data.headline);
      if (data.subheadline) this.subheadline.set(data.subheadline);
      if (data.ctaPrimary) this.ctaPrimary.set(data.ctaPrimary);
      if (data.ctaSecondary) this.ctaSecondary.set(data.ctaSecondary);
      if (data.author) this.author.set(data.author);
      if (Array.isArray(data.moduleTitles) && data.moduleTitles.length >= 4) {
        this.moduleTitles.set(data.moduleTitles.slice(0, 4));
      }
      this.agentRationale.set(data.rationale || '');
      this.notify('Agente Creativo aplicado al lienzo vivo');
    } catch {
      this.agentError.set('Error de red al conectar con el servidor de IA.');
    } finally {
      this.agentLoading.set(false);
    }
  }

  async extractBrandFromInput(input: string): Promise<void> {
    if (!this.isBrowser) return;
    this.brandExtracting.set(true);
    this.brandExtractError.set('');

    try {
      const styleSummary = this.styles.map((s) => ({
        id: s.id,
        name: s.name,
        category: s.category,
      }));
      const fontCollections = this.fontCollections.map((f) => ({ id: f.id, name: f.name }));
      const vectorIds = this.vectorAssets.map((v) => v.id);

      const response = await fetch('/api/brand/extract', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ input, styleSummary, fontCollections, vectorIds }),
      });

      const data = (await response.json()) as {
        brandName?: string;
        tagline?: string;
        primaryColor?: string;
        secondaryColor?: string;
        fontCollectionId?: string;
        recommendedStyleId?: string;
        vectorAssetId?: string;
        voiceNotes?: string;
        error?: string;
      };

      if (!response.ok) {
        this.brandExtractError.set(data.error || 'No se pudo extraer la identidad de marca.');
        return;
      }

      const nextDna: BrandKitDna = {
        brandName: data.brandName || this.brandName(),
        tagline: data.tagline || this.subheadline(),
        websiteUrl: /^https?:\/\//i.test(input.trim()) ? input.trim() : this.brandKitDna().websiteUrl,
        primaryColor: /^#[0-9A-Fa-f]{6}$/.test(data.primaryColor || '')
          ? (data.primaryColor as string)
          : this.resolvedTokens().accent,
        secondaryColor: /^#[0-9A-Fa-f]{6}$/.test(data.secondaryColor || '')
          ? (data.secondaryColor as string)
          : this.resolvedTokens().accentSecondary,
        fontCollectionId:
          this.fontCollections.find((f) => f.id === data.fontCollectionId)?.id || 'swiss-grotesk',
        vectorAssetId:
          this.vectorAssets.find((v) => v.id === data.vectorAssetId)?.id || 'vec-atelier-crest',
        voiceNotes: data.voiceNotes || '',
      };

      this.brandKitDna.set(nextDna);
      this.saveKey(STORAGE_KEYS.brandDna, nextDna);

      if (data.recommendedStyleId && this.styles.some((s) => s.id === data.recommendedStyleId)) {
        this.selectedStyleId.set(data.recommendedStyleId);
      }
      this.applyBrandKitDnaToCanvas();
    } catch {
      this.brandExtractError.set('Error de red al analizar la marca.');
    } finally {
      this.brandExtracting.set(false);
    }
  }

  toggleQaItem(id: string): void {
    this.checkedQaIds.update((list) =>
      list.includes(id) ? list.filter((item) => item !== id) : [...list, id]
    );
  }

  toggleFavoriteProduct(productId: string): void {
    this.favoriteProductIds.update((list) => {
      const next = list.includes(productId)
        ? list.filter((id) => id !== productId)
        : [...list, productId];
      this.saveKey(STORAGE_KEYS.favProducts, next);
      return next;
    });
  }

  toggleFavoriteStyle(styleId: string): void {
    this.favoriteStyleIds.update((list) => {
      const next = list.includes(styleId)
        ? list.filter((id) => id !== styleId)
        : [...list, styleId];
      this.saveKey(STORAGE_KEYS.favStyles, next);
      return next;
    });
  }

  saveCurrentProject(customTitle?: string): SavedStudioProject {
    const prod = this.activeProduct();
    const style = this.activeStyle();
    const projectName = (customTitle || `${prod.title} · ${style.name}`).trim();
    const project: SavedStudioProject = {
      id: `PRJ-${Date.now()}`,
      name: projectName,
      updatedAt: new Date().toISOString(),
      productId: prod.id,
      styleId: style.id,
      format: this.previewFormat(),
      marketingSubFormat: this.marketingSubFormat(),
      textEffect: this.textEffect(),
      textTracking: this.textTracking(),
      vectorAssetId: this.selectedVectorId(),
      fontCollectionId: this.fontCollectionId(),
      projectNotes: this.projectNotes(),
      brandName: this.brandName(),
      badge: this.badge(),
      headline: this.headline(),
      subheadline: this.subheadline(),
      ctaPrimary: this.ctaPrimary(),
      ctaSecondary: this.ctaSecondary(),
      author: this.author(),
      moduleTitles: [...this.moduleTitles()],
      customAccent: this.customAccent(),
      customRadiusPx: this.customRadiusPx(),
      checkedQaIds: [...this.checkedQaIds()],
    };
    this.savedProjects.update((list) => {
      const next = [project, ...list];
      this.saveKey(STORAGE_KEYS.projects, next);
      return next;
    });
    this.notify('Proyecto guardado en tu biblioteca local');
    return project;
  }

  loadSavedProject(project: SavedStudioProject): void {
    this.selectedProductId.set(project.productId);
    this.selectedStyleId.set(project.styleId);
    this.previewFormat.set(project.format);
    if (project.marketingSubFormat) this.marketingSubFormat.set(project.marketingSubFormat);
    this.textEffect.set(project.textEffect || 'none');
    this.textTracking.set(project.textTracking ?? -0.02);
    this.selectedVectorId.set(project.vectorAssetId || 'vec-atelier-crest');
    this.fontCollectionId.set(project.fontCollectionId ?? null);
    this.projectNotes.set(project.projectNotes || '');
    this.brandName.set(project.brandName);
    this.badge.set(project.badge);
    this.headline.set(project.headline);
    this.subheadline.set(project.subheadline);
    this.ctaPrimary.set(project.ctaPrimary);
    this.ctaSecondary.set(project.ctaSecondary);
    this.author.set(project.author);
    this.moduleTitles.set([...project.moduleTitles]);
    this.customAccent.set(project.customAccent || '');
    this.customRadiusPx.set(project.customRadiusPx ?? null);
    this.checkedQaIds.set([...(project.checkedQaIds || [])]);
    this.activeView.set('studio');
    this.notify(`Proyecto "${project.name}" abierto en el Estudio`);
  }

  deleteSavedProject(projectId: string): void {
    this.savedProjects.update((list) => {
      const next = list.filter((p) => p.id !== projectId);
      this.saveKey(STORAGE_KEYS.projects, next);
      return next;
    });
    this.notify('Proyecto eliminado de la biblioteca local');
  }

  exportLibraryBackupJson(): string {
    return JSON.stringify(
      {
        exportedAt: new Date().toISOString(),
        brandKitDna: this.brandKitDna(),
        projects: this.savedProjects(),
        favoriteProductIds: this.favoriteProductIds(),
        favoriteStyleIds: this.favoriteStyleIds(),
      },
      null,
      2
    );
  }

  importLibraryBackupJson(rawJson: string): boolean {
    try {
      const parsed = JSON.parse(rawJson) as {
        brandKitDna?: BrandKitDna;
        projects?: SavedStudioProject[];
        favoriteProductIds?: string[];
        favoriteStyleIds?: string[];
      };
      if (parsed.brandKitDna) {
        this.brandKitDna.set(parsed.brandKitDna);
        this.saveKey(STORAGE_KEYS.brandDna, parsed.brandKitDna);
      }
      if (Array.isArray(parsed.projects)) {
        this.savedProjects.set(parsed.projects);
        this.saveKey(STORAGE_KEYS.projects, parsed.projects);
      }
      if (Array.isArray(parsed.favoriteProductIds)) {
        this.favoriteProductIds.set(parsed.favoriteProductIds);
        this.saveKey(STORAGE_KEYS.favProducts, parsed.favoriteProductIds);
      }
      if (Array.isArray(parsed.favoriteStyleIds)) {
        this.favoriteStyleIds.set(parsed.favoriteStyleIds);
        this.saveKey(STORAGE_KEYS.favStyles, parsed.favoriteStyleIds);
      }
      this.notify('Biblioteca restaurada correctamente');
      return true;
    } catch {
      this.notify('El archivo JSON no tiene un formato válido');
      return false;
    }
  }

  notify(msg: string): void {
    this.toastMessage.set(msg);
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => {
      this.toastMessage.set('');
    }, 3200);
  }

  private loadFromStorage(): void {
    if (!this.isBrowser) return;
    try {
      const rawProjects = localStorage.getItem(STORAGE_KEYS.projects);
      if (rawProjects) this.savedProjects.set(JSON.parse(rawProjects));
      const rawFavProds = localStorage.getItem(STORAGE_KEYS.favProducts);
      if (rawFavProds) this.favoriteProductIds.set(JSON.parse(rawFavProds));
      const rawFavStyles = localStorage.getItem(STORAGE_KEYS.favStyles);
      if (rawFavStyles) this.favoriteStyleIds.set(JSON.parse(rawFavStyles));
      const rawBrand = localStorage.getItem(STORAGE_KEYS.brandDna);
      if (rawBrand) this.brandKitDna.set(JSON.parse(rawBrand));
    } catch {
      // Ignore malformed storage
    }
  }

  private saveKey(key: string, value: unknown): void {
    if (!this.isBrowser) return;
    try {
      localStorage.setItem(key, JSON.stringify(value));
    } catch {
      // Storage quota safeguard
    }
  }
}
