import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { StudioState } from '../services/studio-state';
import { InfoproductTemplate, ProductNiche, ProductTier } from '../models/studio.models';

@Component({
  selector: 'app-catalog-view',
  imports: [ReactiveFormsModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="max-w-[1440px] mx-auto px-4 sm:px-8 py-8 space-y-8">
      <!-- Encabezado y controles de filtrado -->
      <div class="flex flex-col lg:flex-row lg:items-end justify-between gap-6 pb-6 border-b border-white/8">
        <div>
          <p class="text-xs font-mono-tabular text-[#8D99F3] mb-2">
            CATÁLOGO MAESTRO · 150 PLANTILLAS DIGITALES LISTAS PARA IMPLEMENTAR
          </p>
          <h1 class="text-2xl sm:text-3xl font-bold text-white">
            Biblioteca de Infoproductos y Productos Digitales
          </h1>
          <p class="text-sm text-[#9198A8] mt-1.5 max-w-2xl">
            Filtra por nicho, nivel de inversión o formato. Abre cualquier plantilla en el Estudio vivo para aplicarle cualquiera de los 183 estilos visuales.
          </p>
        </div>

        <div class="flex flex-wrap items-center gap-3 text-xs font-mono-tabular text-[#9198A8]">
          <span>Mostrando {{ filteredProducts().length }} de {{ state.products.length }}</span>
          <span aria-hidden="true">·</span>
          <span>7 nichos</span>
          <span aria-hidden="true">·</span>
          <span>Precio medio €{{ avgPrice() }}</span>
        </div>
      </div>

      <!-- Barra de filtros -->
      <div class="grid grid-cols-1 md:grid-cols-12 gap-3 items-center">
        <div class="md:col-span-5 relative">
          <mat-icon class="!text-base !w-4 !h-4 text-[#9198A8] absolute left-3.5 top-1/2 -translate-y-1/2">
            search
          </mat-icon>
          <input
            type="text"
            [formControl]="searchControl"
            placeholder="Buscar por nombre, ID (001-150), formato o descripción..."
            class="w-full pl-10 pr-4 py-2.5 text-sm bg-[#11141B] border border-white/10 rounded-lg text-white placeholder-[#687082] focus:outline-none focus:border-[#5E6AD2]"
          />
        </div>

        <div class="md:col-span-3">
          <select
            [formControl]="tierControl"
            class="w-full px-3.5 py-2.5 text-sm bg-[#11141B] border border-white/10 rounded-lg text-[#E6E8EE] focus:outline-none focus:border-[#5E6AD2]"
          >
            <option value="all">Todos los tiers</option>
            @for (t of tiers; track t) {
              <option [value]="t">{{ t }}</option>
            }
          </select>
        </div>

        <div class="md:col-span-2">
          <select
            [formControl]="formatControl"
            class="w-full px-3.5 py-2.5 text-sm bg-[#11141B] border border-white/10 rounded-lg text-[#E6E8EE] focus:outline-none focus:border-[#5E6AD2]"
          >
            <option value="all">Todos los formatos</option>
            @for (fmt of availableFormats; track fmt) {
              <option [value]="fmt">{{ fmt }}</option>
            }
          </select>
        </div>

        <div class="md:col-span-2 flex items-center gap-2 justify-end">
          <button
            type="button"
            (click)="viewMode.set('grid')"
            class="px-3 py-2.5 rounded-lg border text-xs flex items-center gap-1.5 transition-colors"
            [class.bg-[#1A1F2B]]="viewMode() === 'grid'"
            [class.border-[#5E6AD2]]="viewMode() === 'grid'"
            [class.text-white]="viewMode() === 'grid'"
            [class.border-white/10]="viewMode() !== 'grid'"
            [class.text-[#9198A8]]="viewMode() !== 'grid'"
          >
            <mat-icon class="!text-base !w-4 !h-4">grid_view</mat-icon>
            <span>Tarjetas</span>
          </button>
          <button
            type="button"
            (click)="viewMode.set('table')"
            class="px-3 py-2.5 rounded-lg border text-xs flex items-center gap-1.5 transition-colors"
            [class.bg-[#1A1F2B]]="viewMode() === 'table'"
            [class.border-[#5E6AD2]]="viewMode() === 'table'"
            [class.text-white]="viewMode() === 'table'"
            [class.border-white/10]="viewMode() !== 'table'"
            [class.text-[#9198A8]]="viewMode() !== 'table'"
          >
            <mat-icon class="!text-base !w-4 !h-4">table_rows</mat-icon>
            <span>Tabla</span>
          </button>
        </div>
      </div>

      <!-- Pestañas de nicho -->
      <div class="flex items-center gap-1.5 overflow-x-auto pb-1">
        <button
          type="button"
          (click)="selectedNiche.set('all')"
          class="px-3.5 py-2 text-xs font-medium rounded-lg whitespace-nowrap shrink-0 transition-colors"
          [class.bg-[#5E6AD2]]="selectedNiche() === 'all'"
          [class.text-white]="selectedNiche() === 'all'"
          [class.bg-[#11141B]]="selectedNiche() !== 'all'"
          [class.text-[#9198A8]]="selectedNiche() !== 'all'"
          [class.border]="selectedNiche() !== 'all'"
          [class.border-white/8]="selectedNiche() !== 'all'"
        >
          Todos (150)
        </button>
        @for (niche of niches; track niche) {
          <button
            type="button"
            (click)="selectedNiche.set(niche)"
            class="px-3.5 py-2 text-xs font-medium rounded-lg whitespace-nowrap shrink-0 transition-colors"
            [class.bg-[#5E6AD2]]="selectedNiche() === niche"
            [class.text-white]="selectedNiche() === niche"
            [class.bg-[#11141B]]="selectedNiche() !== niche"
            [class.text-[#9198A8]]="selectedNiche() !== niche"
            [class.border]="selectedNiche() !== niche"
            [class.border-white/8]="selectedNiche() !== niche"
          >
            {{ niche }}
          </button>
        }
      </div>

      @if (viewMode() === 'grid') {
        <!-- Vista de tarjetas limpias (sin píldoras estáticas) -->
        <div class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          @for (item of filteredProducts(); track item.id) {
            <article
              class="bg-[#11141B] border border-white/8 hover:border-white/20 rounded-xl p-5 flex flex-col justify-between transition-colors"
            >
              <div>
                <div class="flex items-center justify-between gap-2 text-xs text-[#9198A8] mb-2">
                  <div class="flex items-center gap-1.5 min-w-0 truncate">
                    <span class="font-mono-tabular text-[#8D99F3]">{{ item.id }}</span>
                    <span aria-hidden="true">·</span>
                    <span class="truncate">{{ item.niche }}</span>
                    <span aria-hidden="true">·</span>
                    <span>{{ item.tier }}</span>
                  </div>
                  <button
                    type="button"
                    (click)="state.toggleFavoriteProduct(item.id)"
                    class="min-w-[32px] min-h-[32px] flex items-center justify-center rounded-md hover:bg-white/6 transition-colors"
                    [class.text-[#F59E0B]]="state.favoriteProductIds().includes(item.id)"
                    [class.text-[#687082]]="!state.favoriteProductIds().includes(item.id)"
                    aria-label="Marcar favorito"
                  >
                    <mat-icon class="!text-base !w-4 !h-4">
                      {{ state.favoriteProductIds().includes(item.id) ? 'bookmark' : 'bookmark_border' }}
                    </mat-icon>
                  </button>
                </div>

                <h3 class="text-base font-semibold text-white leading-snug mb-2">
                  {{ item.title }}
                </h3>
                <p class="text-xs text-[#9198A8] leading-relaxed line-clamp-3 mb-4">
                  {{ item.description }}
                </p>
              </div>

              <div class="pt-4 border-t border-white/8 space-y-3">
                <div class="flex items-center justify-between text-xs text-[#9198A8]">
                  <span class="truncate">{{ item.formats.join(' / ') }}</span>
                  <span class="font-mono-tabular text-white font-semibold shrink-0">€{{ item.priceEur }}</span>
                </div>

                <div class="flex items-center justify-between gap-2 text-[11px] font-mono-tabular text-[#9198A8]">
                  <span>Complejidad {{ item.complexity }}</span>
                  <span aria-hidden="true">·</span>
                  <span>Interactividad {{ item.interactivity }}</span>
                </div>

                <div class="flex items-center gap-2 pt-1">
                  <button
                    type="button"
                    (click)="state.selectProduct(item.id, true, true)"
                    class="flex-1 py-2 px-3 rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white text-xs font-semibold flex items-center justify-center gap-1.5 whitespace-nowrap transition-colors"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">auto_fix_high</mat-icon>
                    <span>Implementar</span>
                  </button>
                  <button
                    type="button"
                    (click)="inspectedProduct.set(item)"
                    class="py-2 px-3 rounded-lg border border-white/12 hover:bg-white/6 text-[#E6E8EE] text-xs font-medium whitespace-nowrap transition-colors"
                  >
                    Ficha
                  </button>
                </div>
              </div>
            </article>
          } @empty {
            <div class="col-span-full py-16 text-center bg-[#11141B] border border-white/8 rounded-xl">
              <p class="text-sm text-[#9198A8] mb-3">No se encontraron plantillas con esos filtros.</p>
              <button
                type="button"
                (click)="resetFilters()"
                class="px-4 py-2 text-xs font-medium rounded-lg bg-[#5E6AD2] text-white"
              >
                Limpiar filtros
              </button>
            </div>
          }
        </div>
      } @else {
        <!-- Vista de tabla densa tabular -->
        <div class="bg-[#11141B] border border-white/8 rounded-xl overflow-x-auto">
          <table class="w-full text-left border-collapse min-w-[820px]">
            <thead>
              <tr class="border-b border-white/8 text-[11px] text-[#9198A8] bg-[#0E1016]">
                <th class="py-3 px-4 font-medium">ID</th>
                <th class="py-3 px-4 font-medium">Plantilla</th>
                <th class="py-3 px-4 font-medium">Nicho</th>
                <th class="py-3 px-4 font-medium">Tier</th>
                <th class="py-3 px-4 font-medium">Formatos</th>
                <th class="py-3 px-4 font-medium text-right">Compl.</th>
                <th class="py-3 px-4 font-medium text-right">Precio</th>
                <th class="py-3 px-4 font-medium text-right">Acción</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-white/6 text-xs">
              @for (item of filteredProducts(); track item.id) {
                <tr class="hover:bg-white/3 transition-colors">
                  <td class="py-3 px-4 font-mono-tabular text-[#8D99F3]">{{ item.id }}</td>
                  <td class="py-3 px-4 font-medium text-white max-w-[260px] truncate">{{ item.title }}</td>
                  <td class="py-3 px-4 text-[#9198A8]">{{ item.niche }}</td>
                  <td class="py-3 px-4 text-[#CBD5E1]">{{ item.tier }}</td>
                  <td class="py-3 px-4 text-[#9198A8]">{{ item.formats.join(', ') }}</td>
                  <td class="py-3 px-4 text-right font-mono-tabular text-[#CBD5E1]">{{ item.complexity }}</td>
                  <td class="py-3 px-4 text-right font-mono-tabular text-white font-semibold">€{{ item.priceEur }}</td>
                  <td class="py-3 px-4 text-right">
                    <button
                      type="button"
                      (click)="state.selectProduct(item.id, true, true)"
                      class="px-3 py-1.5 rounded-md bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white text-[11px] font-medium whitespace-nowrap"
                    >
                      Abrir en Estudio
                    </button>
                  </td>
                </tr>
              }
            </tbody>
          </table>
        </div>
      }

      <!-- Drawer / Modal de ficha técnica de producto -->
      @if (inspectedProduct(); as prod) {
        <div
          role="dialog"
          aria-modal="true"
          tabindex="-1"
          class="fixed inset-0 z-50 bg-black/75 flex items-center justify-center p-4 overflow-y-auto"
          (click)="onModalBackdrop($event)"
          (keydown.escape)="inspectedProduct.set(null)"
        >
          <div
            class="w-full max-w-3xl bg-[#11141B] border border-white/12 rounded-xl overflow-hidden max-h-[90vh] flex flex-col"
          >
            <div class="px-6 py-4 border-b border-white/8 flex items-center justify-between gap-4 shrink-0">
              <div>
                <div class="text-xs font-mono-tabular text-[#8D99F3]">
                  ID {{ prod.id }} · {{ prod.niche }} · TIER {{ prod.tier }}
                </div>
                <h2 class="text-lg font-bold text-white mt-0.5">{{ prod.title }}</h2>
              </div>
              <button
                type="button"
                (click)="inspectedProduct.set(null)"
                class="min-w-[40px] min-h-[40px] flex items-center justify-center rounded-lg text-[#9198A8] hover:text-white hover:bg-white/6"
              >
                <mat-icon>close</mat-icon>
              </button>
            </div>

            <div class="p-6 overflow-y-auto space-y-6 text-sm">
              <p class="text-[#CBD5E1] leading-relaxed">{{ prod.description }}</p>

              <!-- Métricas clave y ROI -->
              <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                <div class="p-3 rounded-lg bg-[#0B0D11] border border-white/8">
                  <div class="text-[11px] text-[#9198A8]">Inversión</div>
                  <div class="text-base font-bold font-mono-tabular text-white mt-0.5">€{{ prod.priceEur }}</div>
                </div>
                <div class="p-3 rounded-lg bg-[#0B0D11] border border-white/8">
                  <div class="text-[11px] text-[#9198A8]">Valor Comercial</div>
                  <div class="text-base font-bold font-mono-tabular text-[#10B981] mt-0.5">€{{ prod.priceEur * 12 }}</div>
                </div>
                <div class="p-3 rounded-lg bg-[#0B0D11] border border-white/8">
                  <div class="text-[11px] text-[#9198A8]">Multiplicador ROI</div>
                  <div class="text-base font-bold font-mono-tabular text-[#8D99F3] mt-0.5">12x - 45x</div>
                </div>
                <div class="p-3 rounded-lg bg-[#0B0D11] border border-white/8">
                  <div class="text-[11px] text-[#9198A8]">Tiempo Ejecución</div>
                  <div class="text-base font-bold font-mono-tabular text-white mt-0.5">2.5 horas</div>
                </div>
              </div>

              <!-- Value Stack Detallado -->
              <div class="p-4 rounded-xl bg-[#0B0D11] border border-white/8 space-y-3">
                <div class="text-xs font-semibold text-white uppercase tracking-wider flex items-center justify-between">
                  <span>Desglose de Valor (Value Stack)</span>
                  <span class="font-mono-tabular text-[#10B981]">Valor Real: €{{ prod.priceEur * 12 }}</span>
                </div>
                <div class="space-y-2 text-xs">
                  <div class="flex items-center justify-between py-1.5 border-b border-white/6">
                    <span class="text-[#CBD5E1]">Arquitectura Maestra y Metodología (PDF + Canva)</span>
                    <span class="font-mono-tabular text-white">€{{ Math.round(prod.priceEur * 4) }}</span>
                  </div>
                  <div class="flex items-center justify-between py-1.5 border-b border-white/6">
                    <span class="text-[#CBD5E1]">Sistema de Tokens Cromáticos y Retículas</span>
                    <span class="font-mono-tabular text-white">€{{ Math.round(prod.priceEur * 3) }}</span>
                  </div>
                  <div class="flex items-center justify-between py-1.5 border-b border-white/6">
                    <span class="text-[#CBD5E1]">Scripts de Automatización y Embudos Growth</span>
                    <span class="font-mono-tabular text-white">€{{ Math.round(prod.priceEur * 3) }}</span>
                  </div>
                  <div class="flex items-center justify-between py-1.5">
                    <span class="text-[#CBD5E1]">Licencia Comercial Global Multiusuario</span>
                    <span class="font-mono-tabular text-white">€{{ Math.round(prod.priceEur * 2) }}</span>
                  </div>
                </div>
              </div>

              <!-- Módulos incluidos -->
              <div class="space-y-2">
                <div class="text-xs font-semibold text-white uppercase tracking-wider">Módulos del Infoproducto</div>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs">
                  @for (mod of prod.sampleContent.moduleTitles; track mod) {
                    <div class="p-2.5 rounded-lg bg-[#0B0D11] border border-white/6 text-[#CBD5E1] flex items-center gap-2">
                      <mat-icon class="!text-sm !w-4 !h-4 text-[#8D99F3]">check_circle</mat-icon>
                      <span class="truncate">{{ mod }}</span>
                    </div>
                  }
                </div>
              </div>

              <!-- Entregables -->
              <div class="space-y-2">
                <div class="text-xs font-semibold text-white uppercase tracking-wider">Entregables Listos para Implementar</div>
                <ul class="list-disc list-inside text-xs text-[#9198A8] space-y-1">
                  @for (deliv of prod.sampleContent.deliverables; track deliv) {
                    <li>{{ deliv }}</li>
                  }
                </ul>
              </div>

              <div class="pt-4 border-t border-white/8 flex flex-wrap justify-end gap-2 shrink-0">
                <button
                  type="button"
                  (click)="openFromModal(prod, false)"
                  class="px-4 py-2.5 text-xs font-medium rounded-lg border border-white/12 text-white hover:bg-white/6"
                >
                  Cargar manteniendo estilo actual
                </button>
                <button
                  type="button"
                  (click)="openFromModal(prod, true)"
                  class="px-4 py-2.5 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white"
                >
                  Implementar con estilo recomendado
                </button>
              </div>
            </div>
          </div>
        </div>
      }
    </div>
  `,
})
export class CatalogView {
  readonly state = inject(StudioState);
  readonly Math = Math;

  readonly searchControl = new FormControl('', { nonNullable: true });
  readonly tierControl = new FormControl('all', { nonNullable: true });
  readonly formatControl = new FormControl('all', { nonNullable: true });

  readonly searchQuery = signal('');
  readonly selectedTier = signal('all');
  readonly selectedFormat = signal('all');
  readonly selectedNiche = signal<ProductNiche | 'all'>('all');
  readonly viewMode = signal<'grid' | 'table'>('grid');
  readonly inspectedProduct = signal<InfoproductTemplate | null>(null);

  readonly niches: ProductNiche[] = [
    'Consultoría',
    'Branding',
    'Creadores',
    'Educación',
    'Finanzas',
    'Salud y Coaching',
    'Marketing y Growth',
  ];

  readonly tiers: ProductTier[] = ['Low-Mid', 'Mid', 'High', 'Ultra High'];

  readonly availableFormats = ['PDF', 'Canva', 'PPT', 'Figma', 'Excel', 'Notion', 'HTML', 'AI'];

  readonly filteredProducts = computed(() => {
    const q = this.searchQuery().toLowerCase().trim();
    const niche = this.selectedNiche();
    const tier = this.selectedTier();
    const fmt = this.selectedFormat();

    return this.state.products.filter((p) => {
      if (niche !== 'all' && p.niche !== niche) return false;
      if (tier !== 'all' && p.tier !== tier) return false;
      if (fmt !== 'all' && !p.formats.some((f) => f.toLowerCase().includes(fmt.toLowerCase()))) {
        return false;
      }
      if (!q) return true;
      return (
        p.id.includes(q) ||
        p.title.toLowerCase().includes(q) ||
        p.description.toLowerCase().includes(q) ||
        p.niche.toLowerCase().includes(q)
      );
    });
  });

  readonly avgPrice = computed(() => {
    const list = this.filteredProducts();
    if (!list.length) return 0;
    const sum = list.reduce((acc, item) => acc + item.priceEur, 0);
    return Math.round(sum / list.length);
  });

  constructor() {
    this.searchControl.valueChanges.subscribe((v) => this.searchQuery.set(v));
    this.tierControl.valueChanges.subscribe((v) => this.selectedTier.set(v));
    this.formatControl.valueChanges.subscribe((v) => this.selectedFormat.set(v));
  }

  resetFilters(): void {
    this.searchControl.setValue('');
    this.tierControl.setValue('all');
    this.formatControl.setValue('all');
    this.selectedNiche.set('all');
  }

  onModalBackdrop(event: MouseEvent): void {
    if (event.target === event.currentTarget) {
      this.inspectedProduct.set(null);
    }
  }

  openFromModal(prod: InfoproductTemplate, applyRecommended: boolean): void {
    this.inspectedProduct.set(null);
    this.state.selectProduct(prod.id, true, applyRecommended);
  }
}
