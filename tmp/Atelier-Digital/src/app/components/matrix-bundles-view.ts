import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { StudioState } from '../services/studio-state';
import { CompatibilityMatch } from '../models/studio.models';

type MatrixSubTab = 'compatibility' | 'bundles' | 'ecosystems' | 'licensing';

@Component({
  selector: 'app-matrix-bundles-view',
  imports: [ReactiveFormsModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="max-w-[1440px] mx-auto px-4 sm:px-8 py-8 space-y-8">
      <!-- Encabezado y pestañas -->
      <div class="flex flex-col lg:flex-row lg:items-end justify-between gap-6 pb-6 border-b border-white/8">
        <div>
          <p class="text-xs font-mono-tabular text-[#8D99F3] mb-2">
            ARQUITECTURA COMERCIAL · MATRIZ × BUNDLES × THE VAULT × LICENCIAS
          </p>
          <h1 class="text-2xl sm:text-3xl font-bold text-white">
            Compatibilidad Estratégica, Packs y Licenciamiento
          </h1>
          <p class="text-sm text-[#9198A8] mt-1.5 max-w-2xl">
            Cruza productos y estilos según su conversión probada, explora los 26 bundles estratégicos y 10 ecosistemas por industria, o calcula licencias comerciales.
          </p>
        </div>

        <div class="flex items-center gap-1 p-1 bg-[#11141B] border border-white/8 rounded-lg overflow-x-auto">
          <button
            type="button"
            (click)="activeTab.set('compatibility')"
            class="px-3.5 py-2 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
            [class.bg-[#5E6AD2]]="activeTab() === 'compatibility'"
            [class.text-white]="activeTab() === 'compatibility'"
            [class.text-[#9198A8]]="activeTab() !== 'compatibility'"
          >
            Matriz Estilo × Producto
          </button>
          <button
            type="button"
            (click)="activeTab.set('bundles')"
            class="px-3.5 py-2 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
            [class.bg-[#5E6AD2]]="activeTab() === 'bundles'"
            [class.text-white]="activeTab() === 'bundles'"
            [class.text-[#9198A8]]="activeTab() !== 'bundles'"
          >
            Bundles (26) y Packaging
          </button>
          <button
            type="button"
            (click)="activeTab.set('ecosystems')"
            class="px-3.5 py-2 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
            [class.bg-[#5E6AD2]]="activeTab() === 'ecosystems'"
            [class.text-white]="activeTab() === 'ecosystems'"
            [class.text-[#9198A8]]="activeTab() !== 'ecosystems'"
          >
            10 Ecosistemas Industria
          </button>
          <button
            type="button"
            (click)="activeTab.set('licensing')"
            class="px-3.5 py-2 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors"
            [class.bg-[#5E6AD2]]="activeTab() === 'licensing'"
            [class.text-white]="activeTab() === 'licensing'"
            [class.text-[#9198A8]]="activeTab() !== 'licensing'"
          >
            Calculadora de Licencias
          </button>
        </div>
      </div>

      @switch (activeTab()) {
        @case ('compatibility') {
          <div class="space-y-5">
            <div class="flex flex-col sm:flex-row gap-3 items-stretch sm:items-center justify-between">
              <div class="relative flex-1 max-w-md">
                <mat-icon class="!text-base !w-4 !h-4 text-[#9198A8] absolute left-3.5 top-1/2 -translate-y-1/2">
                  search
                </mat-icon>
                <input
                  type="text"
                  [formControl]="compatSearchControl"
                  placeholder="Filtrar por producto, categoría o estilo..."
                  class="w-full pl-10 pr-4 py-2.5 text-sm bg-[#11141B] border border-white/10 rounded-lg text-white placeholder-[#687082] focus:outline-none focus:border-[#5E6AD2]"
                />
              </div>

              <div class="flex items-center gap-1.5 overflow-x-auto">
                @for (part of ['all', 'Base (001-050)', 'Premium (051-111)', 'UHT (112-161)']; track part) {
                  <button
                    type="button"
                    (click)="selectedPart.set(part)"
                    class="px-3 py-2 text-xs font-medium rounded-lg whitespace-nowrap shrink-0 transition-colors"
                    [class.bg-[#5E6AD2]]="selectedPart() === part"
                    [class.text-white]="selectedPart() === part"
                    [class.bg-[#11141B]]="selectedPart() !== part"
                    [class.text-[#9198A8]]="selectedPart() !== part"
                    [class.border]="selectedPart() !== part"
                    [class.border-white/8]="selectedPart() !== part"
                  >
                    {{ part === 'all' ? 'Toda la matriz (' + state.compatibilityMatrix.length + ')' : part }}
                  </button>
                }
              </div>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
              @for (row of filteredMatrix(); track row.id) {
                <article class="bg-[#11141B] border border-white/8 rounded-xl p-5 flex flex-col justify-between gap-4">
                  <div>
                    <div class="flex items-center justify-between gap-2 text-[11px] text-[#9198A8] mb-1.5">
                      <span class="truncate">{{ row.category }} · {{ row.part }}</span>
                      <span class="font-mono-tabular text-white shrink-0">{{ row.priceRange }}</span>
                    </div>
                    <h3 class="text-base font-semibold text-white">{{ row.productName }}</h3>
                    <p class="text-xs text-[#9198A8] mt-2 leading-relaxed">{{ row.rationale }}</p>
                  </div>

                  <div class="pt-3 border-t border-white/8 grid grid-cols-1 sm:grid-cols-3 gap-2">
                    <button
                      type="button"
                      (click)="applyMatrixCombo(row, row.primaryStyleId)"
                      class="p-2.5 rounded-lg bg-[#0B0D11] border border-[#5E6AD2]/50 hover:border-[#5E6AD2] text-left transition-colors"
                    >
                      <div class="text-[10px] font-mono-tabular text-[#8D99F3]">PRIMARIO · {{ row.primaryStyleId }}</div>
                      <div class="text-xs font-medium text-white truncate mt-0.5">{{ row.primaryStyleName }}</div>
                    </button>
                    <button
                      type="button"
                      (click)="applyMatrixCombo(row, row.secondaryStyleId)"
                      class="p-2.5 rounded-lg bg-[#0B0D11] border border-white/8 hover:border-white/25 text-left transition-colors"
                    >
                      <div class="text-[10px] font-mono-tabular text-[#9198A8]">SECUNDARIO · {{ row.secondaryStyleId }}</div>
                      <div class="text-xs font-medium text-[#CBD5E1] truncate mt-0.5">{{ row.secondaryStyleName }}</div>
                    </button>
                    <button
                      type="button"
                      (click)="applyMatrixCombo(row, row.alternativeStyleId)"
                      class="p-2.5 rounded-lg bg-[#0B0D11] border border-white/8 hover:border-white/25 text-left transition-colors"
                    >
                      <div class="text-[10px] font-mono-tabular text-[#9198A8]">ALTERNATIVO · {{ row.alternativeStyleId }}</div>
                      <div class="text-xs font-medium text-[#CBD5E1] truncate mt-0.5">{{ row.alternativeStyleName }}</div>
                    </button>
                  </div>
                </article>
              }
            </div>
          </div>
        }

        @case ('bundles') {
          <div class="space-y-8">
            <!-- Sistema de Packaging Visual The Vault -->
            <section class="space-y-4">
              <div>
                <h2 class="text-lg font-semibold text-white">Sistema de Packaging Visual ("The Vault")</h2>
                <p class="text-xs text-[#9198A8] mt-0.5">
                  Presentación material y ritual de entrega digital escalonada por nivel de colección.
                </p>
              </div>
              <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                @for (pack of state.packagingTiers; track pack.id) {
                  <div class="bg-[#11141B] border border-white/8 rounded-xl p-5 space-y-3">
                    <div class="flex items-center justify-between">
                      <span class="text-sm font-bold text-white">{{ pack.title }}</span>
                      <div class="flex items-center gap-1">
                        @for (hex of pack.colors; track hex) {
                          <span class="w-3.5 h-3.5 rounded-xs border border-white/20" [style.background-color]="hex"></span>
                        }
                      </div>
                    </div>
                    <div class="text-xs font-mono-tabular text-[#8D99F3]">{{ pack.subtitle }}</div>
                    <p class="text-xs text-[#CBD5E1] leading-relaxed">{{ pack.mockupDesc }}</p>
                    <div class="text-[11px] text-[#9198A8]">Materiales: {{ pack.materials }}</div>
                    <div class="pt-3 border-t border-white/8 space-y-1 text-[11px] text-[#9198A8]">
                      @for (step of pack.unboxingSteps; track step) {
                        <div>{{ step }}</div>
                      }
                    </div>
                  </div>
                }
              </div>
            </section>

            <!-- Los 26 Bundles Estratégicos -->
            <section class="space-y-4">
              <h2 class="text-lg font-semibold text-white">Bundles Estratégicos Multiproducto (26)</h2>
              <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
                @for (b of state.bundles; track b.id) {
                  <article class="bg-[#11141B] border border-white/8 rounded-xl p-5 flex flex-col justify-between gap-4">
                    <div>
                      <div class="flex items-center justify-between gap-2 text-xs text-[#9198A8] mb-1.5">
                        <span class="font-mono-tabular text-[#8D99F3]">{{ b.id }} · {{ b.category }}</span>
                        <span class="font-mono-tabular">Packaging {{ b.packagingTier }}</span>
                      </div>
                      <h3 class="text-base font-bold text-white">{{ b.name }}</h3>
                      <p class="text-xs text-[#9198A8] mt-1">{{ b.subtitle }}</p>

                      @if (b.includedProducts.length) {
                        <div class="mt-4 space-y-1.5 bg-[#0B0D11] p-3.5 rounded-lg border border-white/6">
                          @for (inc of b.includedProducts; track inc.id) {
                            <div class="flex items-center justify-between gap-2 text-xs">
                              <button
                                type="button"
                                (click)="state.selectProduct(inc.id, true, true)"
                                class="text-left text-[#CBD5E1] hover:text-white truncate transition-colors"
                              >
                                <span class="font-mono-tabular text-[#8D99F3] mr-1.5">{{ inc.id }}</span>
                                <span>{{ inc.name }}</span>
                              </button>
                              <span class="font-mono-tabular text-[#9198A8] shrink-0">€{{ inc.priceEur }}</span>
                            </div>
                          }
                        </div>
                      }
                    </div>

                    <div class="pt-3 border-t border-white/8 flex flex-wrap items-center justify-between gap-3">
                      <div class="text-xs text-[#9198A8]">
                        <div>Comprador: <span class="text-[#CBD5E1]">{{ b.buyerPersona }}</span></div>
                        <div class="mt-0.5">Ahorro: <span class="text-white font-mono-tabular">{{ b.savingsPercent }}%</span> (Valor €{{ b.totalValueEur }})</div>
                      </div>
                      <div class="text-right">
                        <div class="text-[11px] text-[#9198A8]">Precio Bundle</div>
                        <div class="text-lg font-bold font-mono-tabular text-white">€{{ b.bundlePriceEur }}</div>
                      </div>
                    </div>
                  </article>
                }
              </div>
            </section>
          </div>
        }

        @case ('ecosystems') {
          <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
            @for (eco of state.ecosystems; track eco.id) {
              <article class="bg-[#11141B] border border-white/8 rounded-xl p-6 space-y-4">
                <div class="flex items-center justify-between border-b border-white/8 pb-3">
                  <div>
                    <div class="text-[11px] font-mono-tabular text-[#8D99F3]">{{ eco.id }}</div>
                    <h3 class="text-base font-bold text-white mt-0.5">{{ eco.industry }}</h3>
                  </div>
                  <span class="text-xs text-[#9198A8] font-mono-tabular">{{ eco.tiers.length }} Tiers</span>
                </div>

                <div class="space-y-3">
                  @for (tier of eco.tiers; track tier.name) {
                    <div class="p-4 rounded-lg bg-[#0B0D11] border border-white/6 space-y-2">
                      <div class="flex items-center justify-between gap-2">
                        <span class="text-xs font-semibold text-white">{{ tier.name }}</span>
                        <span class="text-sm font-bold font-mono-tabular text-[#8D99F3]">€{{ tier.priceEur }}</span>
                      </div>
                      <div class="text-[11px] text-[#9198A8]">
                        {{ tier.target }} · {{ tier.productsCovered }}
                      </div>
                      @if (tier.styleIds.length) {
                        <div class="flex flex-wrap gap-1.5 pt-1">
                          @for (sid of tier.styleIds; track sid) {
                            <button
                              type="button"
                              (click)="state.selectStyle(sid, true)"
                              class="px-2 py-1 text-[11px] font-mono-tabular rounded border border-white/10 bg-[#161A23] text-[#CBD5E1] hover:border-[#5E6AD2] hover:text-white transition-colors"
                            >
                              Estilo {{ sid }}
                            </button>
                          }
                        </div>
                      }
                    </div>
                  }
                </div>
              </article>
            }
          </div>
        }

        @case ('licensing') {
          <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
            <!-- Selector interactivo de producto y licencia -->
            <div class="lg:col-span-5 bg-[#11141B] border border-white/8 rounded-xl p-6 space-y-5">
              <div>
                <h2 class="text-base font-bold text-white">Simulador de Precio y Licencia</h2>
                <p class="text-xs text-[#9198A8] mt-1">
                  Selecciona cualquier infoproducto del catálogo y elige el nivel de licencia comercial para calcular el precio final y alcance legal.
                </p>
              </div>

              <div>
                <label for="calc-product-select" class="block text-xs text-[#9198A8] mb-1.5">Infoproducto base</label>
                <select
                  id="calc-product-select"
                  [formControl]="calcProductControl"
                  class="w-full px-3 py-2.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                >
                  @for (p of state.products; track p.id) {
                    <option [value]="p.id">[{{ p.id }}] {{ p.title }} (€{{ p.priceEur }})</option>
                  }
                </select>
              </div>

              <div class="space-y-2">
                <div class="text-xs text-[#9198A8]">Nivel de Licencia</div>
                @for (lic of state.licenses; track lic.id) {
                  <button
                    type="button"
                    (click)="selectedLicenseId.set(lic.id)"
                    class="w-full text-left p-3.5 rounded-lg border transition-colors flex items-center justify-between gap-3"
                    [class.bg-[#1A1F2B]]="selectedLicenseId() === lic.id"
                    [class.border-[#5E6AD2]]="selectedLicenseId() === lic.id"
                    [class.bg-[#0B0D11]]="selectedLicenseId() !== lic.id"
                    [class.border-white/8]="selectedLicenseId() !== lic.id"
                  >
                    <div class="min-w-0">
                      <div class="text-xs font-semibold text-white truncate">{{ lic.name }}</div>
                      <div class="text-[11px] text-[#9198A8] truncate mt-0.5">{{ lic.buyerPersona }}</div>
                    </div>
                    <span class="font-mono-tabular text-xs font-semibold text-[#8D99F3] shrink-0">
                      {{ lic.multiplier }}x
                    </span>
                  </button>
                }
              </div>
            </div>

            <!-- Resultado y permisos legales -->
            <div class="lg:col-span-7 bg-[#11141B] border border-white/8 rounded-xl p-6 space-y-6">
              <div class="flex flex-wrap items-end justify-between gap-4 pb-5 border-b border-white/8">
                <div>
                  <div class="text-xs font-mono-tabular text-[#8D99F3]">
                    {{ activeLicense().name }} · MULTIPLICADOR {{ activeLicense().multiplier }}x
                  </div>
                  <h3 class="text-xl font-bold text-white mt-1">{{ calcProduct().title }}</h3>
                  <p class="text-xs text-[#9198A8] mt-1">{{ activeLicense().summary }}</p>
                </div>
                <div class="text-right">
                  <div class="text-xs text-[#9198A8]">Precio Final Sugerido</div>
                  <div class="text-3xl font-bold font-mono-tabular text-white">€{{ calculatedLicensePrice() }}</div>
                </div>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-2 gap-6">
                <div class="space-y-2.5">
                  <div class="text-xs font-semibold text-white">Permisos incluidos</div>
                  @for (perm of activeLicense().permissions; track perm) {
                    <div class="flex items-start gap-2 text-xs text-[#CBD5E1]">
                      <mat-icon class="!text-sm !w-4 !h-4 text-[#16A34A] shrink-0 mt-0.5">check_circle</mat-icon>
                      <span>{{ perm }}</span>
                    </div>
                  }
                </div>

                <div class="space-y-2.5">
                  <div class="text-xs font-semibold text-white">Restricciones</div>
                  @for (rest of activeLicense().restrictions; track rest) {
                    <div class="flex items-start gap-2 text-xs text-[#9198A8]">
                      <mat-icon class="!text-sm !w-4 !h-4 text-[#D97706] shrink-0 mt-0.5">block</mat-icon>
                      <span>{{ rest }}</span>
                    </div>
                  } @empty {
                    <div class="text-xs text-[#CBD5E1]">
                      Cobertura corporativa total sin restricciones de proyectos ni usuarios internos.
                    </div>
                  }
                </div>
              </div>

              <div class="pt-4 border-t border-white/8 flex justify-end">
                <button
                  type="button"
                  (click)="state.selectProduct(calcProduct().id, true, true)"
                  class="px-4 py-2.5 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white"
                >
                  Implementar este producto en el Estudio
                </button>
              </div>
            </div>
          </div>
        }
      }
    </div>
  `,
})
export class MatrixBundlesView {
  readonly state = inject(StudioState);

  readonly activeTab = signal<MatrixSubTab>('compatibility');
  readonly compatSearchControl = new FormControl('', { nonNullable: true });
  readonly compatQuery = signal('');
  readonly selectedPart = signal<string>('all');

  readonly calcProductControl = new FormControl(this.state.selectedProductId(), { nonNullable: true });
  readonly calcProductId = signal<string>(this.state.selectedProductId());
  readonly selectedLicenseId = signal<string>('L3');

  readonly filteredMatrix = computed(() => {
    const q = this.compatQuery().toLowerCase().trim();
    const part = this.selectedPart();
    return this.state.compatibilityMatrix.filter((row) => {
      if (part !== 'all' && row.part !== part) return false;
      if (!q) return true;
      return (
        row.productName.toLowerCase().includes(q) ||
        row.category.toLowerCase().includes(q) ||
        row.primaryStyleName.toLowerCase().includes(q) ||
        row.secondaryStyleName.toLowerCase().includes(q) ||
        row.alternativeStyleName.toLowerCase().includes(q)
      );
    });
  });

  readonly calcProduct = computed(() => {
    const id = this.calcProductId();
    return this.state.products.find((p) => p.id === id) ?? this.state.products[0];
  });

  readonly activeLicense = computed(() => {
    const id = this.selectedLicenseId();
    return this.state.licenses.find((l) => l.id === id) ?? this.state.licenses[0];
  });

  readonly calculatedLicensePrice = computed(() =>
    Math.round(this.calcProduct().priceEur * this.activeLicense().multiplier)
  );

  constructor() {
    this.compatSearchControl.valueChanges.subscribe((v) => this.compatQuery.set(v));
    this.calcProductControl.valueChanges.subscribe((id) => this.calcProductId.set(id));
  }

  applyMatrixCombo(row: CompatibilityMatch, styleId: string): void {
    if (row.linkedProductId) {
      this.state.selectProduct(row.linkedProductId, false, false);
    }
    this.state.selectStyle(styleId, true);
  }
}
