import { isPlatformBrowser } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  effect,
  ElementRef,
  inject,
  PLATFORM_ID,
  signal,
  viewChild,
} from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { DesignSystemResources } from '../services/design-system-resources';
import { StudioState } from '../services/studio-state';
import {
  ResourceBundlePayload,
  StyleSnippetResult,
  VisualStyle,
  VisualStyleCollection,
} from '../models/studio.models';

type AtlasModalTab = 'msd' | 'component' | 'theme';

@Component({
  selector: 'app-styles-atlas-view',
  imports: [ReactiveFormsModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="max-w-[1440px] mx-auto px-4 sm:px-8 py-8 space-y-8">
      <!-- Encabezado -->
      <div class="flex flex-col lg:flex-row lg:items-end justify-between gap-6 pb-6 border-b border-white/8">
        <div>
          <p class="text-xs font-mono-tabular text-[#8D99F3] mb-2">
            ATLAS MAESTRO DE ESTILOS · BASE (001–050) · PREMIUM (051–086) · UHT (087–161) · SERIE II™ (162–184)
          </p>
          <h1 class="text-2xl sm:text-3xl font-bold text-white">
            {{ state.styles.length }} Sistemas Visuales con CSS Vanilla y Especificación MSD
          </h1>
          <p class="text-sm text-[#9198A8] mt-1.5 max-w-2xl">
            Cada espécimen renderiza en vivo su paleta hexadecimal, tipografía y geometría real, e integra su componente CSS interactivo y hoja &#64;layer themes. Haz clic para inspeccionar o aplicarlo al infoproducto activo ({{ state.activeProduct().title }}).
          </p>
        </div>

        <div class="text-xs font-mono-tabular text-[#9198A8]">
          Mostrando {{ filteredStyles().length }} estilos
        </div>
      </div>

      <!-- Filtros -->
      <div class="flex flex-col md:flex-row gap-3 items-stretch md:items-center justify-between">
        <div class="relative flex-1 max-w-md">
          <mat-icon class="!text-base !w-4 !h-4 text-[#9198A8] absolute left-3.5 top-1/2 -translate-y-1/2">
            search
          </mat-icon>
          <input
            type="text"
            [formControl]="searchControl"
            placeholder="Buscar estilo, concepto, nicho o código..."
            class="w-full pl-10 pr-4 py-2.5 text-sm bg-[#11141B] border border-white/10 rounded-lg text-white placeholder-[#687082] focus:outline-none focus:border-[#5E6AD2]"
          />
        </div>

        <div class="flex items-center gap-1.5 overflow-x-auto pb-1">
          <button
            type="button"
            (click)="selectedCollection.set('all')"
            class="px-3 py-2 text-xs font-medium rounded-lg whitespace-nowrap shrink-0 transition-colors"
            [class.bg-[#5E6AD2]]="selectedCollection() === 'all'"
            [class.text-white]="selectedCollection() === 'all'"
            [class.bg-[#11141B]]="selectedCollection() !== 'all'"
            [class.text-[#9198A8]]="selectedCollection() !== 'all'"
            [class.border]="selectedCollection() !== 'all'"
            [class.border-white/8]="selectedCollection() !== 'all'"
          >
            Todos ({{ state.styles.length }})
          </button>
          @for (col of collections; track col) {
            <button
              type="button"
              (click)="selectedCollection.set(col)"
              class="px-3 py-2 text-xs font-medium rounded-lg whitespace-nowrap shrink-0 transition-colors"
              [class.bg-[#5E6AD2]]="selectedCollection() === col"
              [class.text-white]="selectedCollection() === col"
              [class.bg-[#11141B]]="selectedCollection() !== col"
              [class.text-[#9198A8]]="selectedCollection() !== col"
              [class.border]="selectedCollection() !== col"
              [class.border-white/8]="selectedCollection() !== col"
            >
              {{ col }}
            </button>
          }
        </div>
      </div>

      <!-- Galería de especímenes -->
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
        @for (st of filteredStyles(); track st.id) {
          <article
            class="bg-[#11141B] border rounded-xl overflow-hidden flex flex-col transition-colors"
            [class.border-[#5E6AD2]]="state.selectedStyleId() === st.id"
            [class.border-white/8]="state.selectedStyleId() !== st.id"
            [class.hover:border-white/25]="state.selectedStyleId() !== st.id"
          >
            <!-- Mini lienzo espécimen vivo del estilo -->
            <button
              type="button"
              class="w-full text-left p-5 min-h-[146px] flex flex-col justify-between relative cursor-pointer"
              (click)="openInspectModal(st)"
              [class.effect-blueprint]="st.tokens.effectStyle === 'blueprint'"
              [style.background-color]="st.tokens.bg"
              [style.color]="st.tokens.text"
              [style.border-bottom]="'1px solid ' + st.tokens.borderColor"
            >
              <div class="flex items-center justify-between text-[10px] font-mono-tabular">
                <span [style.color]="st.tokens.accent">{{ st.code }}</span>
                <span [style.color]="st.tokens.mutedText">{{ st.tokens.displayFont }}</span>
              </div>

              <div class="my-3">
                <div
                  class="text-lg font-bold leading-tight line-clamp-2"
                  [style.font-family]="st.tokens.displayFont + ', sans-serif'"
                >
                  {{ st.name }}
                </div>
              </div>

              <div class="flex items-center justify-between gap-2">
                <div class="flex items-center gap-1.5">
                  <span class="w-3.5 h-3.5 rounded-xs border border-white/20" [style.background-color]="st.tokens.bg"></span>
                  <span class="w-3.5 h-3.5 rounded-xs border border-white/20" [style.background-color]="st.tokens.card"></span>
                  <span class="w-3.5 h-3.5 rounded-xs border border-white/20" [style.background-color]="st.tokens.accent"></span>
                  <span class="w-3.5 h-3.5 rounded-xs border border-white/20" [style.background-color]="st.tokens.accentSecondary"></span>
                </div>
                <span
                  class="px-2 py-0.5 text-[10px] font-medium"
                  [style.background-color]="st.tokens.accent"
                  [style.color]="st.tokens.isDark ? '#0B0D11' : '#FFFFFF'"
                  [style.border-radius.px]="st.tokens.radiusPx > 8 ? 6 : st.tokens.radiusPx"
                >
                  Muestra
                </span>
              </div>
            </button>

            <!-- Metadatos limpios del estudio -->
            <div class="p-4 flex-1 flex flex-col justify-between gap-3">
              <div>
                <div class="flex items-center justify-between gap-2 text-[11px] text-[#9198A8] mb-1">
                  <span class="truncate">{{ st.collection }}</span>
                  <button
                    type="button"
                    (click)="state.toggleFavoriteStyle(st.id)"
                    class="min-w-[28px] min-h-[28px] flex items-center justify-center rounded hover:bg-white/6"
                    [class.text-[#F59E0B]]="state.favoriteStyleIds().includes(st.id)"
                    [class.text-[#687082]]="!state.favoriteStyleIds().includes(st.id)"
                    aria-label="Guardar estilo favorito"
                  >
                    <mat-icon class="!text-base !w-4 !h-4">
                      {{ state.favoriteStyleIds().includes(st.id) ? 'star' : 'star_border' }}
                    </mat-icon>
                  </button>
                </div>
                <p class="text-xs text-[#9198A8] line-clamp-2 leading-relaxed">
                  {{ st.prompt }}
                </p>
              </div>

              <div class="space-y-2.5 pt-2 border-t border-white/6">
                <div class="flex items-center justify-between text-[11px] font-mono-tabular">
                  <span class="text-[#9198A8] truncate">{{ st.exclusivity }}</span>
                  <span class="text-white font-semibold shrink-0">{{ st.ticketRange }}</span>
                </div>
                <div class="flex items-center gap-2">
                  <button
                    type="button"
                    (click)="state.selectStyle(st.id, true)"
                    class="flex-1 py-2 px-3 rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white text-xs font-semibold flex items-center justify-center gap-1 whitespace-nowrap transition-colors"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">brush</mat-icon>
                    <span>Aplicar</span>
                  </button>
                  <button
                    type="button"
                    (click)="openInspectModal(st)"
                    class="py-2 px-3 rounded-lg border border-white/12 hover:bg-white/6 text-[#E6E8EE] text-xs font-medium whitespace-nowrap transition-colors"
                  >
                    MSD / CSS
                  </button>
                </div>
              </div>
            </div>
          </article>
        }
      </div>

      <!-- Modal MSD + Componente CSS Interactivo + @layer themes -->
      @if (inspectedStyle(); as st) {
        <div
          role="dialog"
          aria-modal="true"
          tabindex="-1"
          class="fixed inset-0 z-50 bg-black/75 flex items-center justify-center p-4"
          (click)="onModalBackdrop($event)"
          (keydown.escape)="inspectedStyle.set(null)"
        >
          <div
            class="w-full max-w-4xl bg-[#11141B] border border-white/12 rounded-xl overflow-hidden max-h-[92vh] flex flex-col"
          >
            <div class="px-6 py-4 border-b border-white/8 flex items-center justify-between gap-4">
              <div>
                <div class="text-xs font-mono-tabular text-[#8D99F3]">
                  {{ st.code }} · {{ st.collection }} · {{ st.ticketRange }}
                </div>
                <h2 class="text-lg font-bold text-white mt-0.5">{{ st.name }}</h2>
              </div>
              <button
                type="button"
                (click)="inspectedStyle.set(null)"
                class="min-w-[40px] min-h-[40px] flex items-center justify-center rounded-lg text-[#9198A8] hover:text-white hover:bg-white/6"
                aria-label="Cerrar inspección de estilo"
              >
                <mat-icon>close</mat-icon>
              </button>
            </div>

            <!-- Pestañas de Inspección -->
            <div class="px-6 py-2.5 border-b border-white/8 bg-[#0E1016] flex flex-wrap items-center justify-between gap-2">
              <div class="flex items-center gap-1 p-1 bg-[#161A23] rounded-lg border border-white/8">
                <button
                  type="button"
                  (click)="modalTab.set('msd')"
                  class="px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap"
                  [class.bg-[#5E6AD2]]="modalTab() === 'msd'"
                  [class.text-white]="modalTab() === 'msd'"
                  [class.text-[#9198A8]]="modalTab() !== 'msd'"
                >
                  Especificación MSD
                </button>
                <button
                  type="button"
                  (click)="modalTab.set('component')"
                  class="px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap flex items-center gap-1.5"
                  [class.bg-[#5E6AD2]]="modalTab() === 'component'"
                  [class.text-white]="modalTab() === 'component'"
                  [class.text-[#9198A8]]="modalTab() !== 'component'"
                >
                  <mat-icon class="!text-xs !w-3.5 !h-3.5">widgets</mat-icon>
                  <span>Componente CSS Interactivo</span>
                </button>
                <button
                  type="button"
                  (click)="modalTab.set('theme')"
                  class="px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap flex items-center gap-1.5"
                  [class.bg-[#5E6AD2]]="modalTab() === 'theme'"
                  [class.text-white]="modalTab() === 'theme'"
                  [class.text-[#9198A8]]="modalTab() !== 'theme'"
                >
                  <mat-icon class="!text-xs !w-3.5 !h-3.5">layers</mat-icon>
                  <span>Hoja CSS &#64;layer themes</span>
                </button>
              </div>

              <span class="text-[11px] font-mono-tabular text-[#9198A8]">
                Tema {{ resources.resolveThemeIdForStyle(st.id) }} · Patrón {{ resources.resolvePatternForStyle(st.id) }}
              </span>
            </div>

            <div class="p-6 overflow-y-auto space-y-5 text-xs">
              @if (modalTab() === 'msd') {
                <div>
                  <div class="text-[#9198A8] font-semibold mb-1.5">Prompting Arquitectónico</div>
                  <p class="text-sm text-[#E6E8EE] leading-relaxed bg-[#0B0D11] p-4 rounded-lg border border-white/8">
                    {{ st.prompt }}
                  </p>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div class="p-4 rounded-lg bg-[#0B0D11] border border-white/8 space-y-2">
                    <div class="font-semibold text-white">Especificación Cromática (MSD)</div>
                    <div class="text-[#9198A8]">{{ st.msdSpecs.paletteNote }}</div>
                    <div class="grid grid-cols-4 gap-2 pt-2">
                      <div>
                        <div class="h-6 rounded border border-white/15" [style.background-color]="st.tokens.bg"></div>
                        <div class="font-mono-tabular text-[10px] text-[#9198A8] mt-1">{{ st.tokens.bg }}</div>
                      </div>
                      <div>
                        <div class="h-6 rounded border border-white/15" [style.background-color]="st.tokens.card"></div>
                        <div class="font-mono-tabular text-[10px] text-[#9198A8] mt-1">{{ st.tokens.card }}</div>
                      </div>
                      <div>
                        <div class="h-6 rounded border border-white/15" [style.background-color]="st.tokens.accent"></div>
                        <div class="font-mono-tabular text-[10px] text-[#9198A8] mt-1">{{ st.tokens.accent }}</div>
                      </div>
                      <div>
                        <div class="h-6 rounded border border-white/15" [style.background-color]="st.tokens.text"></div>
                        <div class="font-mono-tabular text-[10px] text-[#9198A8] mt-1">{{ st.tokens.text }}</div>
                      </div>
                    </div>
                  </div>

                  <div class="p-4 rounded-lg bg-[#0B0D11] border border-white/8 space-y-2">
                    <div class="font-semibold text-white">Tipografía, Retícula y Efectos</div>
                    <div class="text-[#CBD5E1]">Tipografía: {{ st.msdSpecs.typographyNote }}</div>
                    <div class="text-[#9198A8]">Grid: {{ st.msdSpecs.gridNote }}</div>
                    <div class="text-[#9198A8]">Efectos: {{ st.msdSpecs.effectsNote }}</div>
                  </div>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div class="p-4 rounded-lg bg-[#0B0D11] border border-white/8">
                    <div class="font-semibold text-white mb-1.5">Nichos y Comprador Ideal</div>
                    <div class="text-[#CBD5E1] leading-relaxed">{{ st.buyerProfile }}</div>
                  </div>
                  <div class="p-4 rounded-lg bg-[#0B0D11] border border-white/8">
                    <div class="font-semibold text-white mb-1.5">Productos Recomendados</div>
                    <div class="text-[#CBD5E1] leading-relaxed">{{ st.idealProducts.join(' · ') }}</div>
                  </div>
                </div>
              } @else if (modalTab() === 'component') {
                @if (modalLoading()) {
                  <div class="p-6 rounded-lg bg-[#0B0D11] border border-white/8 text-center text-[#8D99F3] font-mono-tabular">
                    Cargando componente CSS Vanilla y tokens del sistema...
                  </div>
                } @else {
                  <div class="space-y-4">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div class="font-semibold text-white">Vista Previa Interactiva Aislada (CSS Puro sin JS)</div>
                        <div class="text-[11px] text-[#9198A8]">
                          {{ modalSnippet()?.title || st.name }} — 21 capas &#64;layer + tema WCAG + patrón estructural
                        </div>
                      </div>
                      <button
                        type="button"
                        (click)="copySnippetCode()"
                        class="px-3 py-1.5 rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 text-xs"
                      >
                        <mat-icon class="!text-sm !w-4 !h-4">content_copy</mat-icon>
                        <span>Copiar HTML + CSS</span>
                      </button>
                    </div>

                    <div class="rounded-xl overflow-hidden border border-white/10 bg-[#1A1D24]">
                      <iframe
                        #atlasSnippetFrame
                        title="Vista previa del componente CSS interactivo"
                        class="w-full h-[300px] border-0 block bg-white"
                      ></iframe>
                    </div>

                    @if (modalSnippet(); as snip) {
                      <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                        <div class="rounded-lg bg-[#0B0D11] border border-white/8 p-3.5 space-y-2">
                          <div class="font-semibold text-[#8D99F3] font-mono-tabular">HTML Semántico</div>
                          <pre class="text-[11px] text-[#CBD5E1] font-mono-tabular max-h-48 overflow-auto whitespace-pre-wrap break-words">{{ snip.componentHtml || 'Generado dinámicamente por el motor Paged Media' }}</pre>
                        </div>
                        <div class="rounded-lg bg-[#0B0D11] border border-white/8 p-3.5 space-y-2">
                          <div class="font-semibold text-[#8D99F3] font-mono-tabular">CSS Tokens + Reglas</div>
                          <pre class="text-[11px] text-[#CBD5E1] font-mono-tabular max-h-48 overflow-auto whitespace-pre-wrap break-words">{{ snip.tokensCss }}
{{ snip.componentCss }}</pre>
                        </div>
                      </div>
                    }
                  </div>
                }
              } @else {
                @if (modalLoading()) {
                  <div class="p-6 rounded-lg bg-[#0B0D11] border border-white/8 text-center text-[#8D99F3] font-mono-tabular">
                    Cargando hoja &#64;layer themes auditada WCAG...
                  </div>
                } @else {
                  <div class="space-y-3">
                    <div class="flex items-center justify-between gap-2">
                      <div>
                        <div class="font-semibold text-white">Hoja CSS Auditada WCAG (light-dark() y --sys-*)</div>
                        <div class="text-[11px] text-[#9198A8]">
                          Tema {{ modalBundle()?.themeId }} — {{ modalBundle()?.themeTitle }}
                        </div>
                      </div>
                      <button
                        type="button"
                        (click)="copyThemeCss()"
                        class="px-3 py-1.5 rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 text-xs"
                      >
                        <mat-icon class="!text-sm !w-4 !h-4">content_copy</mat-icon>
                        <span>Copiar CSS Tema</span>
                      </button>
                    </div>
                    <pre class="p-4 rounded-lg bg-[#0B0D11] border border-white/8 text-[11px] text-[#CBD5E1] font-mono-tabular max-h-[380px] overflow-auto whitespace-pre-wrap break-words">{{ modalBundle()?.themeCss || 'No disponible' }}</pre>
                  </div>
                }
              }
            </div>

            <div class="px-6 py-4 border-t border-white/8 flex flex-wrap items-center justify-between gap-2 bg-[#0E1016]">
              <button
                type="button"
                (click)="openInSystemPdf(st)"
                class="px-3.5 py-2 text-xs font-medium rounded-lg border border-[#5E6AD2]/40 bg-[#5E6AD2]/10 hover:bg-[#5E6AD2]/20 text-[#C7D2FE] flex items-center gap-1.5"
              >
                <mat-icon class="!text-sm !w-4 !h-4">layers</mat-icon>
                <span>Abrir en Sistema PDF</span>
              </button>
              <div class="flex items-center gap-2">
                <button
                  type="button"
                  (click)="inspectedStyle.set(null)"
                  class="px-4 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#CBD5E1] hover:bg-white/6"
                >
                  Cerrar
                </button>
                <button
                  type="button"
                  (click)="applyAndClose(st)"
                  class="px-4 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white"
                >
                  Aplicar a "{{ state.activeProduct().title }}"
                </button>
              </div>
            </div>
          </div>
        </div>
      }
    </div>
  `,
})
export class StylesAtlasView {
  readonly state = inject(StudioState);
  readonly resources = inject(DesignSystemResources);
  private readonly platformId = inject(PLATFORM_ID);
  private readonly isBrowser = isPlatformBrowser(this.platformId);

  readonly atlasSnippetFrame = viewChild<ElementRef<HTMLIFrameElement>>('atlasSnippetFrame');

  readonly searchControl = new FormControl('', { nonNullable: true });
  readonly searchQuery = signal('');
  readonly selectedCollection = signal<VisualStyleCollection | 'all'>('all');
  readonly inspectedStyle = signal<VisualStyle | null>(null);

  readonly modalTab = signal<AtlasModalTab>('msd');
  readonly modalLoading = signal<boolean>(false);
  readonly modalSnippet = signal<StyleSnippetResult | null>(null);
  readonly modalBundle = signal<ResourceBundlePayload | null>(null);

  private modalReqId = 0;

  readonly collections: VisualStyleCollection[] = [
    'Base (001-050)',
    'Premium (051-086)',
    'UHT Entrega 1 (087-111)',
    'UHT Entrega 2 (112-136)',
    'UHT Entrega 3 (137-161)',
    'Serie II Propietaria',
  ];

  readonly filteredStyles = computed(() => {
    const q = this.searchQuery().toLowerCase().trim();
    const col = this.selectedCollection();
    return this.state.styles.filter((st) => {
      if (col !== 'all' && st.collection !== col) return false;
      if (!q) return true;
      return (
        st.id.toLowerCase().includes(q) ||
        st.name.toLowerCase().includes(q) ||
        st.prompt.toLowerCase().includes(q) ||
        st.niches.some((n) => n.toLowerCase().includes(q))
      );
    });
  });

  constructor() {
    this.searchControl.valueChanges.subscribe((v) => this.searchQuery.set(v));

    effect(() => {
      if (!this.isBrowser) return;
      const st = this.inspectedStyle();
      const tab = this.modalTab();
      const frame = this.atlasSnippetFrame()?.nativeElement;
      const bundle = this.modalBundle();
      const snippet = this.modalSnippet();

      if (!st || tab !== 'component' || !frame || !bundle) return;

      frame.srcdoc = this.resources.buildSystemDocHtml({
        themeId: bundle.themeId,
        patternId: bundle.patternId,
        subMode: 'interactive-css',
        paper: this.state.paperFormat(),
        scheme: st.tokens.isDark ? 'dark' : 'light',
        inkCoverage: this.state.inkCoverageMode(),
        brandName: this.state.brandName(),
        badge: st.code,
        headline: st.name,
        subheadline: st.prompt,
        ctaPrimary: this.state.ctaPrimary(),
        author: this.state.author(),
        moduleTitles: this.state.moduleTitles(),
        product: this.state.activeProduct(),
        bundle,
        snippet,
      });
    });
  }

  openInspectModal(st: VisualStyle): void {
    this.inspectedStyle.set(st);
    this.modalTab.set('msd');
    void this.loadStyleResources(st);
  }

  private async loadStyleResources(st: VisualStyle): Promise<void> {
    if (!this.isBrowser) return;
    const reqId = ++this.modalReqId;
    this.modalLoading.set(true);
    try {
      const themeId = this.resources.resolveThemeIdForStyle(st.id);
      const patternId = this.resources.resolvePatternForStyle(st.id);
      const [bundle, snippet] = await Promise.all([
        this.resources.loadBundle(themeId, patternId),
        this.resources.loadSnippet(st.id),
      ]);
      if (reqId !== this.modalReqId) return;
      this.modalBundle.set(bundle);
      this.modalSnippet.set(snippet);
    } finally {
      if (reqId === this.modalReqId) {
        this.modalLoading.set(false);
      }
    }
  }

  copySnippetCode(): void {
    if (!this.isBrowser) return;
    const snip = this.modalSnippet();
    if (!snip) return;
    const combined = `<!-- ${snip.title} -->\n${snip.componentHtml}\n\n<style>\n${snip.tokensCss}\n${snip.layoutCss}\n${snip.componentCss}\n</style>`;
    navigator.clipboard?.writeText(combined);
    this.state.notify('HTML y CSS del componente copiados');
  }

  copyThemeCss(): void {
    if (!this.isBrowser) return;
    const css = this.modalBundle()?.themeCss;
    if (!css) return;
    navigator.clipboard?.writeText(css);
    this.state.notify('Hoja CSS @layer themes copiada');
  }

  onModalBackdrop(event: MouseEvent): void {
    if (event.target === event.currentTarget) {
      this.inspectedStyle.set(null);
    }
  }

  applyAndClose(st: VisualStyle): void {
    this.inspectedStyle.set(null);
    this.state.selectStyle(st.id, true);
  }

  openInSystemPdf(st: VisualStyle): void {
    this.inspectedStyle.set(null);
    this.state.previewFormat.set('system-doc');
    this.state.canvasMode.set('focused');
    this.state.systemDocSubMode.set('interactive-css');
    this.state.selectStyle(st.id, true);
  }
}
