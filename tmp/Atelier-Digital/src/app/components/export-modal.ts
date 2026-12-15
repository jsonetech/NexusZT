import { ChangeDetectionStrategy, Component, computed, effect, inject, PLATFORM_ID, signal } from '@angular/core';
import { isPlatformBrowser } from '@angular/common';
import { MatIconModule } from '@angular/material/icon';
import { StudioState } from '../services/studio-state';
import { CodeExporter } from '../services/code-exporter';
import { DesignSystemResources } from '../services/design-system-resources';
import { GrowthService } from '../services/growth-service';

type ExportTab = 'html' | 'paged' | 'svg' | 'css' | 'json' | 'prompt';

@Component({
  selector: 'app-export-modal',
  imports: [MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (state.exportDrawerOpen()) {
      <div
        role="dialog"
        aria-modal="true"
        tabindex="-1"
        class="fixed inset-0 z-50 bg-black/75 backdrop-blur-xs flex items-center justify-center p-4"
        (click)="onBackdropClick($event)"
        (keydown.escape)="state.exportDrawerOpen.set(false)"
      >
        <div
          class="w-full max-w-4xl bg-[#11141B] border border-white/12 rounded-xl overflow-hidden flex flex-col max-h-[88vh]"
        >
          <div class="flex items-center justify-between gap-4 px-6 py-4 border-b border-white/8">
            <div>
              <h2 class="text-base font-semibold text-white">Exportar Implementación y Activos HD</h2>
              <p class="text-xs text-[#9198A8] mt-0.5">
                {{ state.activeProduct().title }} · {{ state.activeStyle().name }} ({{ state.previewFormat().toUpperCase() }})
              </p>
            </div>
            <button
              type="button"
              (click)="state.exportDrawerOpen.set(false)"
              class="min-w-[40px] min-h-[40px] flex items-center justify-center rounded-lg text-[#9198A8] hover:text-white hover:bg-white/6 transition-colors"
              aria-label="Cerrar exportador"
            >
              <mat-icon>close</mat-icon>
            </button>
          </div>

          <div class="flex flex-wrap items-center justify-between gap-3 px-6 py-3 border-b border-white/8 bg-[#0E1016]">
            <div class="flex items-center gap-1 p-1 bg-[#161A23] rounded-lg border border-white/8 overflow-x-auto max-w-full">
              <button
                type="button"
                (click)="activeTab.set('html')"
                class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
                [class.bg-[#5E6AD2]]="activeTab() === 'html'"
                [class.text-white]="activeTab() === 'html'"
                [class.text-[#9198A8]]="activeTab() !== 'html'"
              >
                HTML + CSS
              </button>
              <button
                type="button"
                (click)="activeTab.set('paged')"
                class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors flex items-center gap-1"
                [class.bg-[#5E6AD2]]="activeTab() === 'paged'"
                [class.text-white]="activeTab() === 'paged'"
                [class.text-[#9198A8]]="activeTab() !== 'paged'"
              >
                <mat-icon class="!text-xs !w-3.5 !h-3.5">layers</mat-icon>
                <span>Sistema PDF / &#64;layer</span>
              </button>
              <button
                type="button"
                (click)="activeTab.set('svg')"
                class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
                [class.bg-[#5E6AD2]]="activeTab() === 'svg'"
                [class.text-white]="activeTab() === 'svg'"
                [class.text-[#9198A8]]="activeTab() !== 'svg'"
              >
                SVG Vectorial
              </button>
              <button
                type="button"
                (click)="activeTab.set('css')"
                class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
                [class.bg-[#5E6AD2]]="activeTab() === 'css'"
                [class.text-white]="activeTab() === 'css'"
                [class.text-[#9198A8]]="activeTab() !== 'css'"
              >
                Variables CSS
              </button>
              <button
                type="button"
                (click)="activeTab.set('json')"
                class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
                [class.bg-[#5E6AD2]]="activeTab() === 'json'"
                [class.text-white]="activeTab() === 'json'"
                [class.text-[#9198A8]]="activeTab() !== 'json'"
              >
                Tokens JSON
              </button>
              <button
                type="button"
                (click)="activeTab.set('prompt')"
                class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
                [class.bg-[#5E6AD2]]="activeTab() === 'prompt'"
                [class.text-white]="activeTab() === 'prompt'"
                [class.text-[#9198A8]]="activeTab() !== 'prompt'"
              >
                Prompt y MSD
              </button>
            </div>

            <div class="flex flex-wrap items-center gap-2">
              @if (activeTab() === 'paged') {
                <button
                  type="button"
                  (click)="printPagedDocument()"
                  [disabled]="pagedLoading() || !pagedHtml()"
                  class="px-3 py-2 text-xs font-semibold rounded-lg bg-[#10B981]/20 border border-[#10B981]/40 text-[#6EE7B7] hover:bg-[#10B981]/30 disabled:opacity-50 flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
                  title="Imprimir o guardar en PDF con reglas Paged Media (@page)"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">print</mat-icon>
                  <span>Imprimir / PDF</span>
                </button>
              }
              <button
                type="button"
                (click)="downloadPng4x()"
                class="px-3 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
                title="Renderiza y descarga el emblema vectorial a 1024px (4x Hi-DPI)"
              >
                <mat-icon class="!text-sm !w-4 !h-4">hd</mat-icon>
                <span>PNG 4x</span>
              </button>
              <button
                type="button"
                (click)="copyCode()"
                class="px-3 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
              >
                <mat-icon class="!text-sm !w-4 !h-4">content_copy</mat-icon>
                <span>Copiar</span>
              </button>
              <button
                type="button"
                (click)="downloadFile()"
                class="px-3.5 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
              >
                <mat-icon class="!text-sm !w-4 !h-4">download</mat-icon>
                <span>Descargar</span>
              </button>
            </div>
          </div>

          @if (activeTab() === 'html' || activeTab() === 'paged') {
            <div class="px-6 py-2.5 border-b border-white/8 bg-[#0B0D11] flex flex-wrap items-center justify-between gap-3 text-xs">
              <div class="flex flex-wrap items-center gap-4">
                <label class="flex items-center gap-2 text-[#CBD5E1] cursor-pointer">
                  <input
                    type="checkbox"
                    [checked]="state.includeGrowthTracking()"
                    (change)="onToggleTracking($event)"
                    class="accent-[#5E6AD2]"
                  />
                  <span>Incluir script de seguimiento first-party ({{ state.activeSiteId() }})</span>
                </label>
                @if (activeTab() === 'html') {
                  <label class="flex items-center gap-2 text-[#CBD5E1] cursor-pointer">
                    <input
                      type="checkbox"
                      [checked]="state.includeCampaignBlock()"
                      (change)="onToggleCampaign($event)"
                      class="accent-[#5E6AD2]"
                    />
                    <span>Incrustar campaña segmentada ({{ growth.campaign().name }})</span>
                  </label>
                }
              </div>
              <button
                type="button"
                (click)="openGrowthStudio()"
                class="text-[#8D99F3] hover:text-white whitespace-nowrap shrink-0 transition-colors"
              >
                Abrir Estudio Growth
              </button>
            </div>
          }

          <div class="flex-1 overflow-auto p-6 bg-[#0B0D11]">
            <pre class="text-xs leading-relaxed text-[#CBD5E1] font-mono-tabular whitespace-pre-wrap break-words">{{ activeCode() }}</pre>
          </div>
        </div>
      </div>
    }
  `,
})
export class ExportModal {
  readonly state = inject(StudioState);
  private readonly exporter = inject(CodeExporter);
  private readonly resources = inject(DesignSystemResources);
  readonly growth = inject(GrowthService);
  private readonly platformId = inject(PLATFORM_ID);
  private readonly isBrowser = isPlatformBrowser(this.platformId);

  readonly activeTab = signal<ExportTab>('html');
  readonly pagedHtml = signal<string>('');
  readonly pagedLoading = signal<boolean>(false);
  readonly pagedError = signal<string>('');

  private pagedReqId = 0;

  constructor() {
    effect(() => {
      if (!this.isBrowser) return;
      const open = this.state.exportDrawerOpen();
      const tab = this.activeTab();
      if (!open || tab !== 'paged') return;

      const themeId = this.state.selectedSystemThemeId();
      const patternId = this.state.selectedPatternId();
      const subMode = this.state.systemDocSubMode();
      const paper = this.state.paperFormat();
      const scheme = this.state.colorSchemeMode();
      const inkCoverage = this.state.inkCoverageMode();
      const brandName = this.state.brandName();
      const badge = this.state.badge();
      const headline = this.state.headline();
      const subheadline = this.state.subheadline();
      const ctaPrimary = this.state.ctaPrimary();
      const author = this.state.author();
      const moduleTitles = this.state.moduleTitles();
      const product = this.state.activeProduct();

      const reqId = ++this.pagedReqId;
      void this.buildPagedExport(reqId, {
        themeId,
        patternId,
        subMode,
        paper,
        scheme,
        inkCoverage,
        brandName,
        badge,
        headline,
        subheadline,
        ctaPrimary,
        author,
        moduleTitles,
        product,
      });
    });
  }

  private async buildPagedExport(
    reqId: number,
    opts: {
      themeId: string;
      patternId: string;
      subMode: ReturnType<StudioState['systemDocSubMode']>;
      paper: ReturnType<StudioState['paperFormat']>;
      scheme: ReturnType<StudioState['colorSchemeMode']>;
      inkCoverage: ReturnType<StudioState['inkCoverageMode']>;
      brandName: string;
      badge: string;
      headline: string;
      subheadline: string;
      ctaPrimary: string;
      author: string;
      moduleTitles: string[];
      product: ReturnType<StudioState['activeProduct']>;
    }
  ): Promise<void> {
    this.pagedLoading.set(true);
    this.pagedError.set('');
    try {
      const [bundle, snippet] = await Promise.all([
        this.resources.loadBundle(opts.themeId, opts.patternId),
        this.resources.loadSnippet(opts.themeId),
      ]);
      if (reqId !== this.pagedReqId) return;
      const html = this.resources.buildSystemDocHtml({
        ...opts,
        bundle,
        snippet,
      });
      this.pagedHtml.set(html);
    } catch (err) {
      if (reqId !== this.pagedReqId) return;
      this.pagedError.set(
        err instanceof Error
          ? `/* Error compilando Paged Media: ${err.message} */`
          : '/* No se pudo compilar el documento Paged Media. */'
      );
    } finally {
      if (reqId === this.pagedReqId) {
        this.pagedLoading.set(false);
      }
    }
  }

  readonly activeCode = computed<string>(() => {
    const trackerTag = this.state.includeGrowthTracking()
      ? this.growth.buildTrackerScriptTag(this.state.activeSiteId())
      : '';

    if (this.activeTab() === 'paged') {
      if (this.pagedLoading()) {
        return '/* Compilando documento Paged Media (21 capas @layer + tema WCAG + patrón estructural + componente CSS)... */';
      }
      if (this.pagedError()) {
        return this.pagedError();
      }
      const basePaged = this.pagedHtml();
      if (!basePaged) return '/* Preparando documento Paged Media... */';
      return trackerTag ? basePaged.replace('</head>', `  ${trackerTag}\n</head>`) : basePaged;
    }

    const tokens = this.state.resolvedTokens();
    const campaignEmbed =
      this.activeTab() === 'html' && this.state.includeCampaignBlock()
        ? this.growth.buildCampaignEmbedBlock(
            this.growth.campaign(),
            tokens,
            this.state.activeSiteId()
          )
        : '';

    const payload = {
      brandName: this.state.brandName(),
      badge: this.state.badge(),
      headline: this.state.headline(),
      subheadline: this.state.subheadline(),
      ctaPrimary: this.state.ctaPrimary(),
      ctaSecondary: this.state.ctaSecondary(),
      author: this.state.author(),
      moduleTitles: this.state.moduleTitles(),
      format: this.state.previewFormat(),
      marketingSubFormat: this.state.marketingSubFormat(),
      textEffect: this.state.textEffect(),
      textTracking: this.state.textTracking(),
      vectorAssetId: this.state.selectedVectorId(),
      product: this.state.activeProduct(),
      style: this.state.activeStyle(),
      tokens,
      growthTrackingTag: trackerTag,
      campaignEmbedHtml: campaignEmbed,
    };
    switch (this.activeTab()) {
      case 'svg':
        return this.exporter.buildVectorSvg(payload.vectorAssetId, payload.tokens, 512);
      case 'css':
        return this.exporter.buildCssVariables(
          payload.style,
          payload.tokens,
          payload.textEffect,
          payload.textTracking
        );
      case 'json':
        return this.exporter.buildDesignTokensJson(payload);
      case 'prompt':
        return this.exporter.buildArchitecturalPrompt(payload);
      default:
        return this.exporter.buildStandaloneHtml(payload);
    }
  });

  onToggleTracking(event: Event): void {
    this.state.includeGrowthTracking.set((event.target as HTMLInputElement).checked);
  }

  onToggleCampaign(event: Event): void {
    this.state.includeCampaignBlock.set((event.target as HTMLInputElement).checked);
  }

  openGrowthStudio(): void {
    this.state.exportDrawerOpen.set(false);
    this.state.setView('growth');
  }

  onBackdropClick(event: MouseEvent): void {
    if (event.target === event.currentTarget) {
      this.state.exportDrawerOpen.set(false);
    }
  }

  copyCode(): void {
    if (!this.isBrowser) return;
    navigator.clipboard?.writeText(this.activeCode());
    this.state.notify('Código copiado al portapapeles');
  }

  downloadFile(): void {
    if (!this.isBrowser) return;
    const tab = this.activeTab();
    const extMap: Record<ExportTab, string> = {
      html: 'html',
      paged: 'html',
      svg: 'svg',
      css: 'css',
      json: 'json',
      prompt: 'txt',
    };
    const ext = extMap[tab];
    const fileName =
      tab === 'paged'
        ? `atelier-paged-${this.state.selectedSystemThemeId()}-${this.state.selectedPatternId()}.html`
        : `atelier-${this.state.activeProduct().id}-${this.state.activeStyle().id}.${ext}`;
    const mime =
      ext === 'svg'
        ? 'image/svg+xml;charset=utf-8'
        : ext === 'html'
          ? 'text/html;charset=utf-8'
          : 'text/plain;charset=utf-8';
    const blob = new Blob([this.activeCode()], { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = fileName;
    a.click();
    URL.revokeObjectURL(url);
    this.state.notify(`Archivo ${fileName} descargado`);
  }

  printPagedDocument(): void {
    if (!this.isBrowser) return;
    const html = this.pagedHtml();
    if (!html) return;
    const frame = document.createElement('iframe');
    frame.setAttribute('aria-hidden', 'true');
    frame.style.position = 'fixed';
    frame.style.right = '0';
    frame.style.bottom = '0';
    frame.style.width = '0';
    frame.style.height = '0';
    frame.style.border = '0';
    frame.onload = () => {
      try {
        frame.contentWindow?.focus();
        frame.contentWindow?.print();
      } finally {
        setTimeout(() => frame.remove(), 1500);
      }
    };
    frame.srcdoc = html;
    document.body.appendChild(frame);
  }

  downloadPng4x(): void {
    if (!this.isBrowser) return;
    const size = 1024;
    const tokens = this.state.resolvedTokens();
    const svg = this.exporter.buildVectorSvg(this.state.selectedVectorId(), tokens, size);
    const img = new Image();
    const svgBlob = new Blob([svg], { type: 'image/svg+xml;charset=utf-8' });
    const svgUrl = URL.createObjectURL(svgBlob);

    img.onload = () => {
      const canvas = document.createElement('canvas');
      canvas.width = size;
      canvas.height = size;
      const ctx = canvas.getContext('2d');
      if (ctx) {
        ctx.fillStyle = tokens.bg;
        ctx.fillRect(0, 0, size, size);
        ctx.drawImage(img, 128, 128, size - 256, size - 256);
        const pngUrl = canvas.toDataURL('image/png');
        const a = document.createElement('a');
        a.href = pngUrl;
        a.download = `atelier-emblema-4x-${this.state.activeStyle().id}.png`;
        a.click();
        this.state.notify('Emblema PNG 4x (1024px) descargado');
      }
      URL.revokeObjectURL(svgUrl);
    };
    img.src = svgUrl;
  }
}
