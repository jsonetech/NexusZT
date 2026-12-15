import { isPlatformBrowser } from '@angular/common';
import { inject, Injectable, PLATFORM_ID, signal } from '@angular/core';
import {
  CampaignConfig,
  FunnelStage,
  GrowthRange,
  GrowthReportSummary,
  GrowthTrafficQuality,
  SdkPlatformId,
  UtmLinkRecord,
  VisualStyleTokens,
} from '../models/studio.models';

const GROWTH_STORAGE_KEY = 'atelier_digital_growth_v1';

const DEFAULT_FUNNEL_STAGES: FunnelStage[] = [
  { id: 'st-view', label: 'Visita a Landing Page', eventName: 'page_view', benchmarkPct: 100 },
  { id: 'st-lead', label: 'Descarga de Lead Magnet', eventName: 'lead_download', benchmarkPct: 34 },
  { id: 'st-check', label: 'Inicio de Checkout', eventName: 'checkout_start', benchmarkPct: 14 },
  { id: 'st-buy', label: 'Compra Completada', eventName: 'purchase', benchmarkPct: 6 },
];

const DEFAULT_CAMPAIGN: CampaignConfig = {
  id: 'cmp-launch-01',
  name: 'Oferta de Lanzamiento Activa',
  zoneType: 'top-bar',
  badgeText: 'Lanzamiento',
  headline: 'Acceso inmediato con licencia comercial extendida',
  subtext: 'Incluye sistema de plantillas editables, guía de implementación y actualizaciones.',
  ctaLabel: 'Obtener Acceso',
  variantBHeadline: 'Lanza tu infoproducto profesional hoy mismo',
  variantBCta: 'Activar Kit',
  splitRatioA: 50,
  destinationUrl: 'https://tusitio.com/checkout',
  targeting: {
    device: 'all',
    locale: 'all',
    utmSource: '',
    delaySeconds: 0,
    frequency: 'always',
  },
};

const DEFAULT_UTM_LINKS: UtmLinkRecord[] = [
  {
    id: 'utm-1',
    label: 'Bio de Instagram',
    baseUrl: 'https://tusitio.com/kit-digital',
    utmSource: 'instagram',
    utmMedium: 'organic_social',
    utmCampaign: 'lanzamiento_q4',
    utmContent: 'bio_link',
    utmTerm: '',
    fullUrl:
      'https://tusitio.com/kit-digital?utm_source=instagram&utm_medium=organic_social&utm_campaign=lanzamiento_q4&utm_content=bio_link',
    createdAt: '2026-12-01T10:00:00.000Z',
  },
  {
    id: 'utm-2',
    label: 'Newsletter Suscriptores',
    baseUrl: 'https://tusitio.com/kit-digital',
    utmSource: 'newsletter',
    utmMedium: 'email',
    utmCampaign: 'secuencia_bienvenida',
    utmContent: 'cta_principal',
    utmTerm: '',
    fullUrl:
      'https://tusitio.com/kit-digital?utm_source=newsletter&utm_medium=email&utm_campaign=secuencia_bienvenida&utm_content=cta_principal',
    createdAt: '2026-12-05T14:30:00.000Z',
  },
];

@Injectable({ providedIn: 'root' })
export class GrowthService {
  private readonly platformId = inject(PLATFORM_ID);
  private readonly isBrowser = isPlatformBrowser(this.platformId);

  readonly report = signal<GrowthReportSummary | null>(null);
  readonly reportLoading = signal<boolean>(false);
  readonly reportError = signal<string>('');
  readonly simulatingJourney = signal<boolean>(false);

  readonly rangeFilter = signal<GrowthRange>('30d');
  readonly qualityFilter = signal<GrowthTrafficQuality>('all');

  readonly funnelStages = signal<FunnelStage[]>(DEFAULT_FUNNEL_STAGES);
  readonly utmLinks = signal<UtmLinkRecord[]>(DEFAULT_UTM_LINKS);
  readonly campaign = signal<CampaignConfig>(DEFAULT_CAMPAIGN);

  constructor() {
    this.loadLocalConfig();
  }

  getOriginUrl(): string {
    if (this.isBrowser && typeof window !== 'undefined' && window.location?.origin) {
      return window.location.origin;
    }
    return 'https://tu-servidor-atelier.app';
  }

  sanitizeExternalUrl(raw: string, fallback = 'https://tusitio.com'): string {
    const trimmed = (raw || '').trim();
    if (!trimmed) return fallback;
    if (/^https?:\/\//i.test(trimmed)) return trimmed;
    if (/^(javascript|data|vbscript):/i.test(trimmed)) return fallback;
    return `https://${trimmed.replace(/^\/+/, '')}`;
  }

  async loadReport(siteId: string): Promise<void> {
    if (!this.isBrowser) return;
    this.reportLoading.set(true);
    this.reportError.set('');
    try {
      const params = new URLSearchParams({
        siteId,
        range: this.rangeFilter(),
        quality: this.qualityFilter(),
      });
      const res = await fetch(`/api/growth/report?${params.toString()}`);
      if (!res.ok) {
        throw new Error('No se pudo cargar el reporte analítico.');
      }
      const data = (await res.json()) as GrowthReportSummary;
      this.report.set(data);
    } catch (err) {
      this.reportError.set(
        err instanceof Error ? err.message : 'Error consultando el colector backend.'
      );
    } finally {
      this.reportLoading.set(false);
    }
  }

  async trackRealEvent(
    siteId: string,
    eventName: string,
    opts?: {
      path?: string;
      utmSource?: string;
      utmMedium?: string;
      utmCampaign?: string;
      deviceHint?: 'desktop' | 'tablet' | 'mobile';
      botHint?: string;
      statusCode?: number;
      errorMessage?: string;
    }
  ): Promise<boolean> {
    if (!this.isBrowser) return false;
    try {
      const res = await fetch('/api/growth/collect', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          siteId,
          eventName,
          path: opts?.path || '/',
          utmSource: opts?.utmSource || '',
          utmMedium: opts?.utmMedium || '',
          utmCampaign: opts?.utmCampaign || '',
          locale: 'es',
          deviceHint: opts?.deviceHint,
          botHint: opts?.botHint,
          statusCode: opts?.statusCode,
          errorMessage: opts?.errorMessage,
        }),
      });
      if (!res.ok) return false;
      await this.loadReport(siteId);
      return true;
    } catch {
      return false;
    }
  }

  async simulateCustomerJourney(siteId: string): Promise<void> {
    if (!this.isBrowser || this.simulatingJourney()) return;
    this.simulatingJourney.set(true);
    try {
      const batch: Record<string, unknown>[] = [
        { siteId, eventName: 'page_view', path: '/', utmSource: 'instagram', utmMedium: 'organic_social', utmCampaign: 'lanzamiento_q4', deviceHint: 'mobile' },
        { siteId, eventName: 'page_view', path: '/', utmSource: 'instagram', utmMedium: 'organic_social', utmCampaign: 'lanzamiento_q4', deviceHint: 'mobile' },
        { siteId, eventName: 'lead_download', path: '/recurso', utmSource: 'instagram', utmMedium: 'organic_social', utmCampaign: 'lanzamiento_q4', deviceHint: 'mobile' },
        { siteId, eventName: 'page_view', path: '/', utmSource: 'youtube', utmMedium: 'video', utmCampaign: 'tutorial_sistema', deviceHint: 'desktop' },
        { siteId, eventName: 'lead_download', path: '/recurso', utmSource: 'youtube', utmMedium: 'video', utmCampaign: 'tutorial_sistema', deviceHint: 'desktop' },
        { siteId, eventName: 'checkout_start', path: '/checkout', utmSource: 'youtube', utmMedium: 'video', utmCampaign: 'tutorial_sistema', deviceHint: 'desktop' },
        { siteId, eventName: 'purchase', path: '/gracias', utmSource: 'youtube', utmMedium: 'video', utmCampaign: 'tutorial_sistema', deviceHint: 'desktop' },
        { siteId, eventName: 'page_view', path: '/', utmSource: 'newsletter', utmMedium: 'email', utmCampaign: 'secuencia_bienvenida', deviceHint: 'desktop' },
        { siteId, eventName: 'checkout_start', path: '/checkout', utmSource: 'newsletter', utmMedium: 'email', utmCampaign: 'secuencia_bienvenida', deviceHint: 'desktop' },
        { siteId, eventName: 'purchase', path: '/gracias', utmSource: 'newsletter', utmMedium: 'email', utmCampaign: 'secuencia_bienvenida', deviceHint: 'desktop' },
        { siteId, eventName: 'page_view', path: '/', utmSource: 'google', utmMedium: 'organic', utmCampaign: '', deviceHint: 'tablet' },
        { siteId, eventName: 'campaign_impression', path: '/', utmSource: 'meta_ads', utmMedium: 'cpc', utmCampaign: 'retargeting_pro', deviceHint: 'mobile' },
        { siteId, eventName: 'campaign_click', path: '/checkout', utmSource: 'meta_ads', utmMedium: 'cpc', utmCampaign: 'retargeting_pro', deviceHint: 'mobile' },
        { siteId, eventName: 'page_view', path: '/precios', botHint: 'crawler' },
        { siteId, eventName: 'page_view', path: '/api/probe', botHint: 'scraper' },
        {
          siteId,
          eventName: 'http_error',
          path: '/descarga-antigua',
          statusCode: 404,
          errorMessage: 'Recurso no encontrado (404) desde enlace externo',
          deviceHint: 'desktop',
        },
      ];

      await Promise.all(
        batch.map((payload) =>
          fetch('/api/growth/collect', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(payload),
          })
        )
      );
      await this.loadReport(siteId);
    } finally {
      this.simulatingJourney.set(false);
    }
  }

  async resetEvents(siteId: string): Promise<void> {
    if (!this.isBrowser) return;
    await fetch(`/api/growth/events?siteId=${encodeURIComponent(siteId)}`, {
      method: 'DELETE',
    });
    await this.loadReport(siteId);
  }

  addFunnelStage(label: string, eventName: string, benchmarkPct: number): void {
    const cleanLabel = label.trim();
    const cleanEvent = eventName.trim().replace(/[^a-zA-Z0-9_.:-]/g, '_');
    if (!cleanLabel || !cleanEvent) return;
    this.funnelStages.update((list) => {
      const next = [
        ...list,
        {
          id: `st-${Date.now()}`,
          label: cleanLabel,
          eventName: cleanEvent,
          benchmarkPct: Math.max(1, Math.min(100, Math.round(benchmarkPct))),
        },
      ];
      this.saveLocalConfig();
      return next;
    });
  }

  removeFunnelStage(stageId: string): void {
    this.funnelStages.update((list) => {
      if (list.length <= 2) return list;
      const next = list.filter((s) => s.id !== stageId);
      this.saveLocalConfig();
      return next;
    });
  }

  moveFunnelStage(index: number, direction: -1 | 1): void {
    this.funnelStages.update((list) => {
      const target = index + direction;
      if (target < 0 || target >= list.length) return list;
      const copy = [...list];
      const temp = copy[index];
      copy[index] = copy[target];
      copy[target] = temp;
      this.saveLocalConfig();
      return copy;
    });
  }

  addUtmLink(input: {
    label: string;
    baseUrl: string;
    utmSource: string;
    utmMedium: string;
    utmCampaign: string;
    utmContent: string;
    utmTerm: string;
  }): UtmLinkRecord {
    const cleanBase = this.sanitizeExternalUrl(input.baseUrl);
    const urlObj = new URL(cleanBase);
    if (input.utmSource.trim()) urlObj.searchParams.set('utm_source', input.utmSource.trim());
    if (input.utmMedium.trim()) urlObj.searchParams.set('utm_medium', input.utmMedium.trim());
    if (input.utmCampaign.trim()) urlObj.searchParams.set('utm_campaign', input.utmCampaign.trim());
    if (input.utmContent.trim()) urlObj.searchParams.set('utm_content', input.utmContent.trim());
    if (input.utmTerm.trim()) urlObj.searchParams.set('utm_term', input.utmTerm.trim());

    const record: UtmLinkRecord = {
      id: `utm-${Date.now()}`,
      label: input.label.trim() || input.utmCampaign.trim() || 'Campaña UTM',
      baseUrl: cleanBase,
      utmSource: input.utmSource.trim(),
      utmMedium: input.utmMedium.trim(),
      utmCampaign: input.utmCampaign.trim(),
      utmContent: input.utmContent.trim(),
      utmTerm: input.utmTerm.trim(),
      fullUrl: urlObj.toString(),
      createdAt: new Date().toISOString(),
    };

    this.utmLinks.update((list) => {
      const next = [record, ...list];
      this.saveLocalConfig();
      return next;
    });
    return record;
  }

  deleteUtmLink(id: string): void {
    this.utmLinks.update((list) => {
      const next = list.filter((item) => item.id !== id);
      this.saveLocalConfig();
      return next;
    });
  }

  buildUtmCsv(): string {
    const header = ['Nombre', 'Source', 'Medium', 'Campaign', 'Content', 'Term', 'URL Completa'];
    const rows = this.utmLinks().map((l) =>
      [l.label, l.utmSource, l.utmMedium, l.utmCampaign, l.utmContent, l.utmTerm, l.fullUrl]
        .map((cell) => `"${(cell || '').replaceAll('"', '""')}"`)
        .join(',')
    );
    return [header.join(','), ...rows].join('\n');
  }

  updateCampaign(next: CampaignConfig): void {
    this.campaign.set({
      ...next,
      destinationUrl: this.sanitizeExternalUrl(next.destinationUrl),
    });
    this.saveLocalConfig();
  }

  buildTrackerScriptTag(siteId: string): string {
    const origin = this.getOriginUrl();
    return `<script async src="${origin}/api/growth/tracker.js?siteId=${encodeURIComponent(siteId)}"></script>`;
  }

  buildCampaignEmbedBlock(
    campaign: CampaignConfig,
    tokens: VisualStyleTokens,
    siteId: string
  ): string {
    const origin = this.getOriginUrl();
    const safeUrl = this.sanitizeExternalUrl(campaign.destinationUrl);
    const configPayload = JSON.stringify({
      id: campaign.id,
      siteId,
      endpoint: `${origin}/api/growth/collect`,
      zoneType: campaign.zoneType,
      badge: campaign.badgeText,
      headlineA: campaign.headline,
      ctaA: campaign.ctaLabel,
      headlineB: campaign.variantBHeadline || campaign.headline,
      ctaB: campaign.variantBCta || campaign.ctaLabel,
      subtext: campaign.subtext,
      splitA: campaign.splitRatioA,
      url: safeUrl,
      targeting: campaign.targeting,
      theme: {
        bg: tokens.card,
        text: tokens.text,
        muted: tokens.mutedText,
        accent: tokens.accent,
        accentText: tokens.isDark ? '#0B0D11' : '#FFFFFF',
        border: tokens.borderColor,
        radius: tokens.radiusPx,
        fontDisplay: tokens.displayFont,
        fontBody: tokens.bodyFont,
      },
    });

    return `<!-- Bloque de Campaña Segmentada Atelier Growth (${campaign.name}) -->
<div id="atelier-campaign-slot"></div>
<script>
(function(){
  var cfg = ${configPayload};
  var slot = document.getElementById('atelier-campaign-slot');
  if (!slot) return;
  var t = cfg.targeting;
  var isMobile = window.innerWidth < 768;
  if (t.device === 'mobile' && !isMobile) return;
  if (t.device === 'desktop' && isMobile) return;
  var lang = (navigator.language || 'es').slice(0, 2).toLowerCase();
  if (t.locale !== 'all' && lang !== t.locale) return;
  var qs = new URLSearchParams(window.location.search || '');
  if (t.utmSource && (qs.get('utm_source') || '').toLowerCase() !== t.utmSource.toLowerCase()) return;
  if (t.frequency === 'once-session' && sessionStorage.getItem('atelier_cmp_' + cfg.id)) return;

  function renderZone() {
    if (t.frequency === 'once-session') sessionStorage.setItem('atelier_cmp_' + cfg.id, '1');
    var useA = (Math.random() * 100) < cfg.splitA;
    var title = useA ? cfg.headlineA : cfg.headlineB;
    var cta = useA ? cfg.ctaA : cfg.ctaB;
    var wrap = document.createElement('aside');
    var fixedStyle = cfg.zoneType === 'slide-in'
      ? 'position:fixed;bottom:20px;right:20px;max-width:360px;z-index:9999;box-shadow:0 16px 40px rgba(0,0,0,0.35);'
      : 'width:100%;box-sizing:border-box;';
    wrap.setAttribute('style', fixedStyle + 'background:' + cfg.theme.bg + ';color:' + cfg.theme.text + ';border:1px solid ' + cfg.theme.border + ';border-radius:' + cfg.theme.radius + 'px;padding:16px 20px;font-family:' + cfg.theme.fontBody + ',sans-serif;display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:14px;');

    var copy = document.createElement('div');
    copy.style.flex = '1 1 240px';
    var kicker = document.createElement('div');
    kicker.textContent = cfg.badge + (useA ? ' · Variante A' : ' · Variante B');
    kicker.setAttribute('style', 'font-size:11px;font-weight:700;color:' + cfg.theme.accent + ';margin-bottom:4px;');
    var h = document.createElement('div');
    h.textContent = title;
    h.setAttribute('style', 'font-family:' + cfg.theme.fontDisplay + ',sans-serif;font-weight:700;font-size:16px;line-height:1.25;');
    var p = document.createElement('div');
    p.textContent = cfg.subtext;
    p.setAttribute('style', 'font-size:13px;color:' + cfg.theme.muted + ';margin-top:4px;');
    copy.appendChild(kicker);
    copy.appendChild(h);
    if (cfg.zoneType !== 'top-bar') copy.appendChild(p);

    var btn = document.createElement('a');
    btn.href = cfg.url;
    btn.textContent = cta;
    btn.setAttribute('style', 'background:' + cfg.theme.accent + ';color:' + cfg.theme.accentText + ';padding:10px 18px;border-radius:' + Math.min(10, cfg.theme.radius) + 'px;font-size:13px;font-weight:600;text-decoration:none;white-space:nowrap;');
    btn.addEventListener('click', function () {
      if (window.AtelierGrowth) window.AtelierGrowth.track('campaign_click', { utmCampaign: cfg.id });
    });

    wrap.appendChild(copy);
    wrap.appendChild(btn);
    slot.appendChild(wrap);
    if (window.AtelierGrowth) window.AtelierGrowth.track('campaign_impression', { utmCampaign: cfg.id });
  }

  setTimeout(renderZone, Math.max(0, Number(t.delaySeconds || 0)) * 1000);
})();
</script>`;
  }

  buildSdkSnippet(
    platform: SdkPlatformId,
    siteId: string,
    productTitle: string
  ): { title: string; filename: string; language: string; summary: string; code: string } {
    const origin = this.getOriginUrl();
    const collectUrl = `${origin}/api/growth/collect`;
    const trackerUrl = `${origin}/api/growth/tracker.js?siteId=${encodeURIComponent(siteId)}`;

    switch (platform) {
      case 'js-client':
        return {
          title: 'Cliente JavaScript Ligero + Eventos Declarativos',
          filename: `atelier-growth-${siteId}.html`,
          language: 'html',
          summary:
            'Pega este script antes de </head>. Registra vistas, parámetros UTM, errores JS y botones con atributo data-atelier-event.',
          code: `<!-- 1. Inserción asíncrona sin dependencias (${productTitle}) -->
<script async src="${trackerUrl}"></script>

<!-- 2. Marcado declarativo en botones CTA (cero código extra) -->
<a href="/checkout" data-atelier-event="checkout_start">Comprar ahora</a>
<button type="button" data-atelier-event="lead_download">Descargar guía</button>

<!-- 3. Eventos programáticos opcionales -->
<script>
  window.AtelierGrowth?.track('purchase', {
    path: '/gracias',
    utmCampaign: 'lanzamiento_principal'
  });
</script>`,
        };

      case 'node-sdk':
        return {
          title: 'Node.js / Express Server-Side SDK',
          filename: `atelier-growth-node.mjs`,
          language: 'javascript',
          summary:
            'Envía hitos de pago, suscripción o webhooks desde tu backend Node sin verse afectado por bloqueadores de anuncios.',
          code: `// Mínimo Node 18+ (fetch nativo, sin dependencias)
const ATELIER_ENDPOINT = '${collectUrl}';
const SITE_ID = '${siteId}';

export async function trackServerEvent(eventName, meta = {}) {
  const res = await fetch(ATELIER_ENDPOINT, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      siteId: SITE_ID,
      eventName,
      path: meta.path || '/api/webhook',
      utmSource: meta.utmSource || '',
      utmMedium: meta.utmMedium || '',
      utmCampaign: meta.utmCampaign || '',
      statusCode: meta.statusCode,
      errorMessage: meta.errorMessage,
    }),
  });
  return res.ok;
}

// Ejemplo al confirmar un pago Stripe / LemonSqueezy:
await trackServerEvent('purchase', {
  path: '/checkout/webhook',
  utmSource: 'newsletter',
  utmMedium: 'email',
  utmCampaign: 'lanzamiento_pro',
});`,
        };

      case 'php-sdk':
        return {
          title: 'PHP 8+ Server-Side SDK (WordPress / Laravel)',
          filename: `AtelierGrowthClient.php`,
          language: 'php',
          summary:
            'Clase PHP lista para registrar eventos de servidor, webhooks de WooCommerce o errores HTTP desde backend.',
          code: `<?php
final class AtelierGrowthClient {
  private string $endpoint = '${collectUrl}';
  private string $siteId = '${siteId}';

  public function sendEvent(string $eventName, array $meta = []): bool {
    $payload = json_encode(array_merge([
      'siteId' => $this->siteId,
      'eventName' => $eventName,
      'path' => $_SERVER['REQUEST_URI'] ?? '/',
      'locale' => 'es',
    ], $meta));

    $ch = curl_init($this->endpoint);
    curl_setopt_array($ch, [
      CURLOPT_POST => true,
      CURLOPT_RETURNTRANSFER => true,
      CURLOPT_TIMEOUT => 3,
      CURLOPT_HTTPHEADER => ['Content-Type: application/json'],
      CURLOPT_POSTFIELDS => $payload,
    ]);
    curl_exec($ch);
    $status = curl_getinfo($ch, CURLINFO_HTTP_CODE);
    curl_close($ch);
    return $status >= 200 && $status < 300;
  }
}

// Uso:
$growth = new AtelierGrowthClient();
$growth->sendEvent('purchase', ['utmSource' => 'instagram', 'utmCampaign' => 'lanzamiento']);`,
        };

      case 'asp-net-core':
        return {
          title: 'ASP.NET Core SDK (C# / IHttpClientFactory)',
          filename: `AtelierGrowthService.cs`,
          language: 'csharp',
          summary:
            'Servicio tipado para ASP.NET Core 8+ compatible con inyección de dependencias y registro automático de errores.',
          code: `using System.Net.Http.Json;

public sealed class AtelierGrowthService(HttpClient http)
{
    private const string Endpoint = "${collectUrl}";
    private const string SiteId = "${siteId}";

    public async Task TrackAsync(string eventName, string path = "/", string? utmCampaign = null, int? statusCode = null)
    {
        var payload = new
        {
            siteId = SiteId,
            eventName,
            path,
            utmCampaign = utmCampaign ?? string.Empty,
            statusCode
        };
        using var _ = await http.PostAsJsonAsync(Endpoint, payload);
    }
}

// Registro en Program.cs:
// builder.Services.AddHttpClient<AtelierGrowthService>();`,
        };

      case 'asp-net-framework':
        return {
          title: 'ASP.NET Framework (.NET 4.x / C#)',
          filename: `AtelierGrowthLegacy.cs`,
          language: 'csharp',
          summary:
            'Helper estático compatible con aplicaciones ASP.NET MVC y WebForms existentes.',
          code: `using System.Net.Http;
using System.Text;
using System.Threading.Tasks;

public static class AtelierGrowthTracker
{
    private static readonly HttpClient Client = new HttpClient();
    private const string Endpoint = "${collectUrl}";
    private const string SiteId = "${siteId}";

    public static async Task TrackEventAsync(string eventName, string path = "/")
    {
        var json = $"{{\\"siteId\\":\\"{SiteId}\\",\\"eventName\\":\\"{eventName}\\",\\"path\\":\\"{path}\\"}}";
        var content = new StringContent(json, Encoding.UTF8, "application/json");
        await Client.PostAsync(Endpoint, content).ConfigureAwait(false);
    }
}`,
        };

      case 'ios-swift':
        return {
          title: 'iOS SDK Nativo (Swift / SwiftUI)',
          filename: `AtelierGrowth.swift`,
          language: 'swift',
          summary:
            'Cliente async/await en Swift puro para apps iOS que registra pantallas vistas, compras In-App y acciones clave.',
          code: `import Foundation

final class AtelierGrowth {
    static let shared = AtelierGrowth()
    private let endpoint = URL(string: "${collectUrl}")!
    private let siteId = "${siteId}"

    func track(eventName: String, screen: String = "/", campaign: String = "") {
        var request = URLRequest(url: endpoint)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")

        let body: [String: Any] = [
            "siteId": siteId,
            "eventName": eventName,
            "path": screen,
            "utmCampaign": campaign,
            "deviceHint": "mobile",
            "locale": Locale.current.language.languageCode?.identifier ?? "es"
        ]
        request.httpBody = try? JSONSerialization.data(withJSONObject: body)
        URLSession.shared.dataTask(with: request).resume()
    }
}

// Uso en SwiftUI:
// .onAppear { AtelierGrowth.shared.track(eventName: "page_view", screen: "/curso-modulo-1") }`,
        };

      case 'android-kotlin':
        return {
          title: 'Android SDK Nativo (Kotlin / Coroutines)',
          filename: `AtelierGrowth.kt`,
          language: 'kotlin',
          summary:
            'Objeto Kotlin ligero sin librerías pesadas para registrar descargas, pantallas y conversiones móviles.',
          code: `import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

object AtelierGrowth {
    private const val ENDPOINT = "${collectUrl}"
    private const val SITE_ID = "${siteId}"

    suspend fun track(eventName: String, screen: String = "/", campaign: String = "") = withContext(Dispatchers.IO) {
        val url = URL(ENDPOINT)
        val conn = (url.openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            setRequestProperty("Content-Type", "application/json")
            doOutput = true
        }
        val payload = JSONObject().apply {
            put("siteId", SITE_ID)
            put("eventName", eventName)
            put("path", screen)
            put("utmCampaign", campaign)
            put("deviceHint", "mobile")
        }
        conn.outputStream.use { it.write(payload.toString().toByteArray()) }
        conn.responseCode
        conn.disconnect()
    }
}`,
        };

      case 'cms-plugins':
        return {
          title: 'Guías Sin Código para WordPress, Shopify, Webflow y Plataformas de Cursos',
          filename: `guias-cms-${siteId}.txt`,
          language: 'text',
          summary:
            'Instrucciones directas para instalar el script de Atelier Growth sin editar código fuente en los CMS más usados por creadores.',
          code: `SNIPPET ÚNICO PARA TODOS LOS CMS:
${this.buildTrackerScriptTag(siteId)}

1. WORDPRESS (WPCode / Insert Headers and Footers):
   - Instala "WPCode" -> Code Snippets -> Header & Footer.
   - Pega el snippet en "Header" y guarda.
   - En botones Gutenberg añade el atributo data-atelier-event="checkout_start".

2. SHOPIFY:
   - Ve a Tienda Online -> Temas -> Editar código -> layout/theme.liquid.
   - Pega el snippet justo antes de </head> y guarda.

3. WEBFLOW / FRAMER:
   - Project Settings -> Custom Code -> Head Code.
   - Pega el snippet y publica tu dominio.

4. TEACHABLE / KAJABI / HOTMART LANDINGS:
   - Site -> Code Snippets -> Head Code Snippets.
   - Pega el snippet y asigna data-atelier-event="purchase" en tu página de gracias.`,
        };
    }
  }

  getQrMatrix(text: string): {
    total: number;
    cells: { x: number; y: number; key: string }[];
  } {
    const matrix = this.encodeQrMatrix(text || 'https://tusitio.com');
    const n = matrix.length;
    const quiet = 2;
    const total = n + quiet * 2;
    const cells: { x: number; y: number; key: string }[] = [];
    for (let r = 0; r < n; r++) {
      for (let c = 0; c < n; c++) {
        if (matrix[r][c]) {
          cells.push({ x: c + quiet, y: r + quiet, key: `${r}-${c}` });
        }
      }
    }
    return { total, cells };
  }

  /**
   * Generates a real, compact QR SVG (Version 4-L up to 78 bytes or Version 6-L up to 134 bytes).
   * Zero external packages required; scannable by standard mobile cameras.
   */
  generateQrSvg(text: string, sizePx = 164): string {
    const { total, cells } = this.getQrMatrix(text);
    const rects = cells
      .map((c) => `<rect x="${c.x}" y="${c.y}" width="1" height="1"/>`)
      .join('');

    return `<svg xmlns="http://www.w3.org/2000/svg" width="${sizePx}" height="${sizePx}" viewBox="0 0 ${total} ${total}" shape-rendering="crispEdges">
  <rect width="${total}" height="${total}" fill="#FFFFFF"/>
  <g fill="#0B0D11">${rects}</g>
</svg>`;
  }

  private encodeQrMatrix(input: string): boolean[][] {
    const encoder = new TextEncoder();
    let bytes = Array.from(encoder.encode(input));
    const useV6 = bytes.length > 76;
    const version = useV6 ? 6 : 4;
    const size = version * 4 + 17; // 33 or 41
    const totalDataBytes = useV6 ? 136 : 80;
    if (bytes.length > totalDataBytes - 2) {
      bytes = bytes.slice(0, totalDataBytes - 2);
    }

    // Build bit stream: Mode 0100 (Byte) + 8-bit length + bytes + terminator
    const bits: number[] = [];
    const pushBits = (val: number, len: number) => {
      for (let i = len - 1; i >= 0; i--) bits.push((val >> i) & 1);
    };
    pushBits(0b0100, 4);
    pushBits(bytes.length, 8);
    for (const b of bytes) pushBits(b, 8);
    const capacityBits = totalDataBytes * 8;
    for (let i = 0; i < 4 && bits.length < capacityBits; i++) bits.push(0);
    while (bits.length % 8 !== 0) bits.push(0);
    const padBytes = [0xec, 0x11];
    let padIdx = 0;
    while (bits.length < capacityBits) {
      pushBits(padBytes[padIdx % 2], 8);
      padIdx++;
    }

    const dataCodewords: number[] = [];
    for (let i = 0; i < bits.length; i += 8) {
      let byte = 0;
      for (let j = 0; j < 8; j++) byte = (byte << 1) | bits[i + j];
      dataCodewords.push(byte);
    }

    let finalCodewords: number[] = [];
    if (!useV6) {
      const ec = this.rsComputeEc(dataCodewords, 20);
      finalCodewords = [...dataCodewords, ...ec];
    } else {
      const b1 = dataCodewords.slice(0, 68);
      const b2 = dataCodewords.slice(68, 136);
      const ec1 = this.rsComputeEc(b1, 18);
      const ec2 = this.rsComputeEc(b2, 18);
      for (let i = 0; i < 68; i++) {
        finalCodewords.push(b1[i], b2[i]);
      }
      for (let i = 0; i < 18; i++) {
        finalCodewords.push(ec1[i], ec2[i]);
      }
    }

    const allBits: number[] = [];
    for (const cw of finalCodewords) {
      for (let i = 7; i >= 0; i--) allBits.push((cw >> i) & 1);
    }
    for (let i = 0; i < 7; i++) allBits.push(0);

    const grid: (boolean | null)[][] = Array.from({ length: size }, () =>
      Array<boolean | null>(size).fill(null)
    );
    const reserved: boolean[][] = Array.from({ length: size }, () =>
      Array<boolean>(size).fill(false)
    );

    const setModule = (r: number, c: number, val: boolean, lock = true) => {
      if (r < 0 || c < 0 || r >= size || c >= size) return;
      grid[r][c] = val;
      if (lock) reserved[r][c] = true;
    };

    const drawFinder = (r0: number, c0: number) => {
      for (let r = -1; r <= 7; r++) {
        for (let c = -1; c <= 7; c++) {
          const rr = r0 + r;
          const cc = c0 + c;
          if (rr < 0 || cc < 0 || rr >= size || cc >= size) continue;
          const inOuter = r >= 0 && r <= 6 && c >= 0 && c <= 6;
          const isDark =
            inOuter &&
            (r === 0 ||
              r === 6 ||
              c === 0 ||
              c === 6 ||
              (r >= 2 && r <= 4 && c >= 2 && c <= 4));
          setModule(rr, cc, isDark, true);
        }
      }
    };

    drawFinder(0, 0);
    drawFinder(0, size - 7);
    drawFinder(size - 7, 0);

    // Alignment pattern
    const alignCenter = useV6 ? 34 : 26;
    for (let r = -2; r <= 2; r++) {
      for (let c = -2; c <= 2; c++) {
        const isDark =
          Math.abs(r) === 2 || Math.abs(c) === 2 || (r === 0 && c === 0);
        setModule(alignCenter + r, alignCenter + c, isDark, true);
      }
    }

    // Timing patterns
    for (let i = 8; i < size - 8; i++) {
      const dark = i % 2 === 0;
      if (!reserved[6][i]) setModule(6, i, dark, true);
      if (!reserved[i][6]) setModule(i, 6, dark, true);
    }

    // Dark module + reserve format areas
    setModule(size - 8, 8, true, true);
    for (let i = 0; i < 9; i++) {
      if (!reserved[8][i]) reserved[8][i] = true;
      if (!reserved[i][8]) reserved[i][8] = true;
    }
    for (let i = size - 8; i < size; i++) {
      reserved[8][i] = true;
      reserved[i][8] = true;
    }

    // Zig-zag bit placement
    let bitIdx = 0;
    let upward = true;
    for (let col = size - 1; col >= 1; col -= 2) {
      if (col === 6) col--;
      for (let step = 0; step < size; step++) {
        const row = upward ? size - 1 - step : step;
        for (const offset of [0, -1]) {
          const c = col + offset;
          if (!reserved[row][c]) {
            const rawBit = bitIdx < allBits.length ? allBits[bitIdx++] === 1 : false;
            const masked = (row + c) % 2 === 0 ? !rawBit : rawBit;
            grid[row][c] = masked;
          }
        }
      }
      upward = !upward;
    }

    // Format info for ECC-L (01) + Mask 0 (000): 15-bit pre-computed BCH string = 111011111000100
    const formatBits = [1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 0, 0];
    const fmtCoordsA: [number, number][] = [
      [8, 0], [8, 1], [8, 2], [8, 3], [8, 4], [8, 5], [8, 7], [8, 8],
      [7, 8], [5, 8], [4, 8], [3, 8], [2, 8], [1, 8], [0, 8],
    ];
    const fmtCoordsB: [number, number][] = [
      [size - 1, 8], [size - 2, 8], [size - 3, 8], [size - 4, 8],
      [size - 5, 8], [size - 6, 8], [size - 7, 8],
      [8, size - 8], [8, size - 7], [8, size - 6], [8, size - 5],
      [8, size - 4], [8, size - 3], [8, size - 2], [8, size - 1],
    ];
    for (let i = 0; i < 15; i++) {
      const bit = formatBits[i] === 1;
      grid[fmtCoordsA[i][0]][fmtCoordsA[i][1]] = bit;
      grid[fmtCoordsB[i][0]][fmtCoordsB[i][1]] = bit;
    }

    return grid.map((row) => row.map((cell) => Boolean(cell)));
  }

  private rsComputeEc(data: number[], ecLen: number): number[] {
    const exp = new Array<number>(512);
    const log = new Array<number>(256).fill(0);
    let x = 1;
    for (let i = 0; i < 255; i++) {
      exp[i] = x;
      log[x] = i;
      x <<= 1;
      if (x & 0x100) x ^= 0x11d;
    }
    for (let i = 255; i < 512; i++) exp[i] = exp[i - 255];

    const mul = (a: number, b: number) => (a === 0 || b === 0 ? 0 : exp[log[a] + log[b]]);
    let gen = [1];
    for (let i = 0; i < ecLen; i++) {
      const next = new Array<number>(gen.length + 1).fill(0);
      const factor = exp[i];
      for (let j = 0; j < gen.length; j++) {
        next[j] ^= gen[j];
        next[j + 1] ^= mul(gen[j], factor);
      }
      gen = next;
    }

    const res = new Array<number>(data.length + ecLen).fill(0);
    for (let i = 0; i < data.length; i++) res[i] = data[i];
    for (let i = 0; i < data.length; i++) {
      const coef = res[i];
      if (coef !== 0) {
        for (let j = 0; j < gen.length; j++) {
          res[i + j] ^= mul(gen[j], coef);
        }
      }
    }
    return res.slice(data.length);
  }

  private loadLocalConfig(): void {
    if (!this.isBrowser) return;
    try {
      const raw = localStorage.getItem(GROWTH_STORAGE_KEY);
      if (!raw) return;
      const parsed = JSON.parse(raw) as {
        funnelStages?: FunnelStage[];
        utmLinks?: UtmLinkRecord[];
        campaign?: CampaignConfig;
      };
      if (Array.isArray(parsed.funnelStages) && parsed.funnelStages.length >= 2) {
        this.funnelStages.set(parsed.funnelStages);
      }
      if (Array.isArray(parsed.utmLinks)) {
        this.utmLinks.set(parsed.utmLinks);
      }
      if (parsed.campaign && typeof parsed.campaign === 'object') {
        this.campaign.set({ ...DEFAULT_CAMPAIGN, ...parsed.campaign });
      }
    } catch {
      // Ignore invalid local state
    }
  }

  private saveLocalConfig(): void {
    if (!this.isBrowser) return;
    try {
      localStorage.setItem(
        GROWTH_STORAGE_KEY,
        JSON.stringify({
          funnelStages: this.funnelStages(),
          utmLinks: this.utmLinks(),
          campaign: this.campaign(),
        })
      );
    } catch {
      // Ignore quota issues
    }
  }
}
