import { isPlatformBrowser } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  effect,
  inject,
  PLATFORM_ID,
  signal,
  viewChild,
} from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { DesignSystemResources } from '../services/design-system-resources';
import { StudioState } from '../services/studio-state';

@Component({
  selector: 'app-system-doc-preview',
  imports: [MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="space-y-3">
      <!-- Cabecera de prueba de papel / Paged Media -->
      <div class="flex flex-wrap items-center justify-between gap-2 px-4 py-2.5 rounded-xl bg-[#11141B] border border-white/8 text-xs">
        <div class="flex items-center gap-2.5 min-w-0">
          <mat-icon class="!text-base !w-4 !h-4 text-[#8D99F3] shrink-0">layers</mat-icon>
          <span class="text-white font-medium truncate">
            Motor CSS Vanilla (21 Capas @layer) · Tema {{ state.selectedSystemThemeId() }}
          </span>
          <span class="hidden sm:inline text-[#687082]">·</span>
          <span class="hidden sm:inline font-mono-tabular text-[#9198A8] truncate">
            Patrón: {{ state.selectedPatternId() }} · Papel: {{ state.paperFormat() }}
          </span>
        </div>

        <div class="flex items-center gap-2 shrink-0">
          @if (loading()) {
            <span class="text-[11px] font-mono-tabular text-[#8D99F3]">Compilando hojas...</span>
          }
          <button
            type="button"
            (click)="printDocument()"
            class="px-3 py-1.5 rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white text-xs font-semibold flex items-center gap-1.5 transition-colors"
          >
            <mat-icon class="!text-sm !w-4 !h-4">print</mat-icon>
            <span>Imprimir / PDF</span>
          </button>
        </div>
      </div>

      @if (errorMsg()) {
        <div class="p-4 rounded-xl bg-red-950/40 border border-red-500/30 text-xs text-red-200">
          {{ errorMsg() }}
        </div>
      }

      <!-- Lienzo Iframe aislado para CSS Vanilla + Paged Media + Interactive Snippets -->
      <div
        class="relative rounded-xl overflow-hidden border border-white/10 bg-[#1A1D24]"
        [class.max-w-full]="state.viewportMode() === 'desktop'"
        [class.max-w-[768px]]="state.viewportMode() === 'tablet'"
        [class.max-w-[390px]]="state.viewportMode() === 'mobile'"
        [class.mx-auto]="true"
      >
        <iframe
          #docFrame
          title="Vista previa aislada de documento Paged Media y componentes CSS Vanilla"
          class="w-full h-[680px] border-0 block bg-white"
        ></iframe>
      </div>
    </div>
  `,
})
export class SystemDocPreview {
  readonly state = inject(StudioState);
  private readonly resources = inject(DesignSystemResources);
  private readonly platformId = inject(PLATFORM_ID);
  private readonly isBrowser = isPlatformBrowser(this.platformId);

  readonly docFrame = viewChild<ElementRef<HTMLIFrameElement>>('docFrame');
  readonly loading = signal<boolean>(false);
  readonly errorMsg = signal<string>('');

  private renderVersion = 0;

  constructor() {
    effect(() => {
      if (!this.isBrowser) return;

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
      const frameRef = this.docFrame();

      if (!frameRef) return;

      const currentVersion = ++this.renderVersion;
      this.renderIframeDocument(currentVersion, frameRef.nativeElement, {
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

  private async renderIframeDocument(
    version: number,
    iframe: HTMLIFrameElement,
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
    this.loading.set(true);
    this.errorMsg.set('');

    try {
      const [bundle, snippet] = await Promise.all([
        this.resources.loadBundle(opts.themeId, opts.patternId),
        this.resources.loadSnippet(opts.themeId),
      ]);

      if (version !== this.renderVersion) return;

      const html = this.resources.buildSystemDocHtml({
        ...opts,
        bundle,
        snippet,
      });

      iframe.srcdoc = html;
    } catch (err) {
      if (version !== this.renderVersion) return;
      this.errorMsg.set(
        err instanceof Error ? err.message : 'No se pudo generar la vista previa del sistema.'
      );
    } finally {
      if (version === this.renderVersion) {
        this.loading.set(false);
      }
    }
  }

  printDocument(): void {
    if (!this.isBrowser) return;
    const frame = this.docFrame()?.nativeElement;
    if (!frame || !frame.contentWindow) {
      this.state.notify('Espera a que cargue el documento antes de imprimir');
      return;
    }
    frame.contentWindow.focus();
    frame.contentWindow.print();
  }
}
