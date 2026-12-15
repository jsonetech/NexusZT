export type ProductNiche =
  | 'Consultoría'
  | 'Branding'
  | 'Creadores'
  | 'Educación'
  | 'Finanzas'
  | 'Salud y Coaching'
  | 'Marketing y Growth';

export type ProductTier =
  | 'Micro'
  | 'Low'
  | 'Low-Mid'
  | 'Mid'
  | 'High'
  | 'Ultra High'
  | 'Enterprise';

export type LiveTemplateArchetype =
  | 'web'
  | 'app'
  | 'editorial'
  | 'brandkit'
  | 'marketing'
  | 'system-doc';

export type PaperFormat = 'A4' | 'Letter' | 'Legal' | 'A5' | 'A3' | 'landscape';
export type ColorSchemeMode = 'light' | 'dark';
export type InkCoverageMode = 'low' | 'medium' | 'high';
export type SystemDocSubMode = 'editorial-doc' | 'interactive-css' | 'pattern-showcase';

export interface ResourceThemeMeta {
  id: string;
  title: string;
  contrastNote: string;
  inkCoverage: InkCoverageMode;
}

export interface ResourcePatternMeta {
  id: string;
  name: string;
  styleHint: string;
  description: string;
}

export interface ResourceCatalogPayload {
  themes: ResourceThemeMeta[];
  patterns: ResourcePatternMeta[];
  coreLayers: string[];
}

export interface ResourceBundlePayload {
  themeId: string;
  themeTitle: string;
  themeCss: string;
  patternId: string;
  patternTitle: string;
  patternCss: string;
  coreCss: string;
}

export interface StyleSnippetResult {
  styleId: string;
  title: string;
  subtitle: string;
  category: string;
  tokensCss: string;
  layoutCss: string;
  componentHtml: string;
  componentCss: string;
  sourceBlock: string;
}

export type MarketingSubFormat =
  | 'poster-bundle'
  | 'etsy-banner'
  | 'brochure'
  | 'skincare-label'
  | 'business-card'
  | 'menu-calendar';

export type TextEffectPreset =
  | 'none'
  | 'shadow-3d'
  | 'outline'
  | 'arch'
  | 'double-layer'
  | 'metallic';

export type StudioCanvasMode = 'focused' | 'multi-artboard' | 'split-compare';

export type VectorCategory =
  | 'Sellos y Emblemas'
  | 'Botánico y Skincare'
  | 'Geométrico y Tech'
  | 'Editorial y Comercio';

export interface VectorPrimitive {
  kind: 'path' | 'circle' | 'rect' | 'polygon';
  d?: string;
  cx?: number;
  cy?: number;
  r?: number;
  x?: number;
  y?: number;
  width?: number;
  height?: number;
  rx?: number;
  points?: string;
  fillMode: 'accent' | 'secondary' | 'text' | 'none';
  strokeMode?: 'accent' | 'secondary' | 'text' | 'none';
  strokeWidth?: number;
  opacity?: number;
}

export interface VectorAssetItem {
  id: string;
  name: string;
  category: VectorCategory;
  tags: string[];
  primitives: VectorPrimitive[];
}

export interface FontFoundryCollection {
  id: string;
  name: string;
  subtitle: string;
  displayFont: string;
  bodyFont: string;
  monoFont: string;
  specimen: string;
}

export interface TextEffectSpec {
  id: TextEffectPreset;
  name: string;
  description: string;
}

export interface MarketingFormatMeta {
  id: MarketingSubFormat;
  name: string;
  ratioLabel: string;
  description: string;
  icon: string;
}

export interface AiFlowPreset {
  id: string;
  name: string;
  subtitle: string;
  icon: string;
  defaultBrief: string;
  targetFormat: LiveTemplateArchetype;
  targetMarketingSubFormat: MarketingSubFormat;
}

export interface BrandKitDna {
  brandName: string;
  tagline: string;
  websiteUrl: string;
  primaryColor: string;
  secondaryColor: string;
  fontCollectionId: string;
  vectorAssetId: string;
  voiceNotes: string;
}

export interface CreativeAgentResult {
  productId: string;
  styleId: string;
  format: LiveTemplateArchetype;
  marketingSubFormat: MarketingSubFormat;
  textEffect: TextEffectPreset;
  vectorAssetId: string;
  brandName: string;
  badge: string;
  headline: string;
  subheadline: string;
  ctaPrimary: string;
  ctaSecondary: string;
  author: string;
  moduleTitles: string[];
  rationale: string;
}

export interface ProductSampleContent {
  brandName: string;
  badge: string;
  headline: string;
  subheadline: string;
  ctaPrimary: string;
  ctaSecondary: string;
  author: string;
  moduleTitles: string[];
  metrics: { label: string; value: string }[];
  deliverables: string[];
}

export interface ProductValueItem {
  item: string;
  valueEur: number;
}

export interface InfoproductTemplate {
  id: string;
  niche: ProductNiche;
  title: string;
  description: string;
  tier: ProductTier;
  complexity: number;
  interactivity: number;
  priceEur: number;
  formats: string[];
  styleVariants: string;
  defaultArchetype: LiveTemplateArchetype;
  sampleContent: ProductSampleContent;
  valueStack?: ProductValueItem[];
  executionDays?: number;
  roiMultiplier?: string;
  expertNotes?: string;
}

export type VisualStyleCollection =
  | 'Base (001-050)'
  | 'Premium (051-086)'
  | 'UHT Entrega 1 (087-111)'
  | 'UHT Entrega 2 (112-136)'
  | 'UHT Entrega 3 (137-161)'
  | 'Serie II Propietaria';

export type StyleEffectKind =
  | 'flat'
  | 'glass'
  | 'brutal'
  | 'blueprint'
  | 'editorial'
  | 'neon'
  | 'organic'
  | 'metallic'
  | 'monastic'
  | 'geometric';

export interface VisualStyleTokens {
  bg: string;
  surface: string;
  card: string;
  text: string;
  mutedText: string;
  accent: string;
  accentSecondary: string;
  borderColor: string;
  displayFont: string;
  bodyFont: string;
  monoFont: string;
  radiusPx: number;
  borderWidthPx: number;
  shadowCss: string;
  gridSpec: string;
  spacingScale: string;
  isDark: boolean;
  effectStyle: StyleEffectKind;
}

export interface VisualStyleMsd {
  paletteNote: string;
  typographyNote: string;
  gridNote: string;
  effectsNote: string;
  coreComponents: string[];
}

export interface VisualStyle {
  id: string;
  code: string;
  name: string;
  collection: VisualStyleCollection;
  category: string;
  commercialRating: number;
  exclusivity: string;
  difficulty: string;
  ticketRange: string;
  minPriceEur: number;
  prompt: string;
  niches: string[];
  idealProducts: string[];
  buyerProfile: string;
  msdSpecs: VisualStyleMsd;
  tokens: VisualStyleTokens;
  cssVariablesMap?: {
    property: string;
    value: string;
    description: string;
  }[];
}

export interface CompatibilityMatch {
  id: string;
  productName: string;
  priceRange: string;
  category: string;
  part: 'Base (001-050)' | 'Premium (051-111)' | 'UHT (112-161)';
  primaryStyleId: string;
  primaryStyleName: string;
  secondaryStyleId: string;
  secondaryStyleName: string;
  alternativeStyleId: string;
  alternativeStyleName: string;
  rationale: string;
  linkedProductId?: string;
}

export interface BundleProductRef {
  id: string;
  name: string;
  priceEur: number;
}

export interface StrategicBundle {
  id: string;
  category: string;
  tier: string;
  name: string;
  subtitle: string;
  includedProducts: BundleProductRef[];
  totalValueEur: number;
  bundlePriceEur: number;
  savingsPercent: number;
  buyerPersona: string;
  painSolved: string;
  recommendedLicense: string;
  packagingTier: 'Archive' | 'Reserve' | 'Vault';
}

export interface IndustryBundleTier {
  name: string;
  priceEur: number;
  styleIds: string[];
  target: string;
  productsCovered: string;
}

export interface IndustryEcosystem {
  id: string;
  industry: string;
  tiers: IndustryBundleTier[];
}

export interface LicenseTier {
  id: string;
  name: string;
  multiplier: number;
  summary: string;
  permissions: string[];
  restrictions: string[];
  buyerPersona: string;
}

export interface QaChecklistItem {
  id: string;
  category: string;
  label: string;
}

export interface PackagingTierSpec {
  id: 'Archive' | 'Reserve' | 'Vault';
  title: string;
  subtitle: string;
  materials: string;
  feeling: string;
  colors: string[];
  mockupDesc: string;
  unboxingSteps: string[];
}

export interface SavedStudioProject {
  id: string;
  name: string;
  updatedAt: string;
  productId: string;
  styleId: string;
  format: LiveTemplateArchetype;
  marketingSubFormat?: MarketingSubFormat;
  textEffect?: TextEffectPreset;
  textTracking?: number;
  vectorAssetId?: string;
  fontCollectionId?: string | null;
  projectNotes?: string;
  brandName: string;
  badge: string;
  headline: string;
  subheadline: string;
  ctaPrimary: string;
  ctaSecondary: string;
  author: string;
  moduleTitles: string[];
  customAccent: string;
  customRadiusPx: number | null;
  checkedQaIds: string[];
}

export type WorkspaceView =
  | 'studio'
  | 'catalog'
  | 'styles'
  | 'matrix'
  | 'growth'
  | 'library'
  | 'crm'
  | 'kanban'
  | 'habits'
  | 'calendar';

export type GrowthSubTab = 'analytics' | 'funnels' | 'utm' | 'campaigns' | 'sdks';

export type GrowthTrafficQuality = 'all' | 'human' | 'bot';

export type GrowthRange = '24h' | '7d' | '30d' | 'all';

export interface GrowthEventRecord {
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

export interface GrowthCountItem {
  name: string;
  count: number;
  sharePct: number;
}

export interface GrowthUtmRow {
  source: string;
  medium: string;
  campaign: string;
  channel: string;
  hits: number;
  conversions: number;
  conversionPct: number;
}

export interface GrowthWebmasterIssue {
  id: string;
  timestamp: string;
  type: 'http_error' | 'js_error';
  statusCode: number;
  path: string;
  message: string;
  device: string;
}

export interface GrowthReportSummary {
  siteId: string;
  range: GrowthRange;
  quality: GrowthTrafficQuality;
  totalEvents: number;
  humanEvents: number;
  botEvents: number;
  uniquePaths: number;
  conversionRatePct: number;
  eventCounts: Record<string, number>;
  channels: GrowthCountItem[];
  devices: GrowthCountItem[];
  browsers: GrowthCountItem[];
  botCategories: GrowthCountItem[];
  utmTable: GrowthUtmRow[];
  webmasterIssues: GrowthWebmasterIssue[];
  recentEvents: GrowthEventRecord[];
}

export interface FunnelStage {
  id: string;
  label: string;
  eventName: string;
  benchmarkPct: number;
}

export interface UtmLinkRecord {
  id: string;
  label: string;
  baseUrl: string;
  utmSource: string;
  utmMedium: string;
  utmCampaign: string;
  utmContent: string;
  utmTerm: string;
  fullUrl: string;
  createdAt: string;
}

export type CampaignZoneType = 'top-bar' | 'inline-card' | 'slide-in';

export interface CampaignTargetingRules {
  device: 'all' | 'desktop' | 'mobile';
  locale: 'all' | 'es' | 'en' | 'pt' | 'fr';
  utmSource: string;
  delaySeconds: number;
  frequency: 'always' | 'once-session';
}

export interface CampaignConfig {
  id: string;
  name: string;
  zoneType: CampaignZoneType;
  badgeText: string;
  headline: string;
  subtext: string;
  ctaLabel: string;
  variantBHeadline: string;
  variantBCta: string;
  splitRatioA: number;
  destinationUrl: string;
  targeting: CampaignTargetingRules;
}

export type SdkPlatformId =
  | 'js-client'
  | 'node-sdk'
  | 'php-sdk'
  | 'asp-net-core'
  | 'asp-net-framework'
  | 'ios-swift'
  | 'android-kotlin'
  | 'cms-plugins';

