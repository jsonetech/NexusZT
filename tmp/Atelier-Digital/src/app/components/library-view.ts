import { ChangeDetectionStrategy, Component, computed, inject, PLATFORM_ID } from '@angular/core';
import { isPlatformBrowser } from '@angular/common';
import { MatIconModule } from '@angular/material/icon';
import { StudioState } from '../services/studio-state';
import { InfoproductTemplate, VisualStyle } from '../models/studio.models';

@Component({
  selector: 'app-library-view',
  imports: [MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="max-w-[1440px] mx-auto px-4 sm:px-8 py-8 space-y-10">
      <!-- Encabezado y respaldo portátil JSON -->
      <div class="flex flex-col lg:flex-row lg:items-end justify-between gap-6 pb-6 border-b border-white/8">
        <div>
          <p class="text-xs font-mono-tabular text-[#8D99F3] mb-2">
            ESPACIO DE TRABAJO LOCAL · PERSISTENCIA EN NAVEGADOR
          </p>
          <h1 class="text-2xl sm:text-3xl font-bold text-white">
            Mi Biblioteca de Proyectos y Favoritos
          </h1>
          <p class="text-sm text-[#9198A8] mt-1.5 max-w-2xl">
            Tus composiciones personalizadas, plantillas marcadas y estilos favoritos se guardan localmente en tu navegador. Puedes exportar o restaurar un respaldo JSON en cualquier momento.
          </p>
        </div>

        <div class="flex flex-wrap items-center gap-2.5">
          <button
            type="button"
            (click)="downloadBackup()"
            class="px-3.5 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 whitespace-nowrap"
          >
            <mat-icon class="!text-sm !w-4 !h-4">download</mat-icon>
            <span>Respaldar JSON</span>
          </button>

          <label class="px-3.5 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 whitespace-nowrap cursor-pointer">
            <mat-icon class="!text-sm !w-4 !h-4">upload</mat-icon>
            <span>Restaurar JSON</span>
            <input type="file" accept=".json" class="hidden" (change)="onImportBackup($event)" />
          </label>

          <button
            type="button"
            (click)="state.saveCurrentProject()"
            class="px-4 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white flex items-center gap-1.5 whitespace-nowrap"
          >
            <mat-icon class="!text-sm !w-4 !h-4">add</mat-icon>
            <span>Guardar composición actual</span>
          </button>
        </div>
      </div>

      <!-- Brand Kit DNA Global Activo -->
      <section class="bg-[#11141B] border border-white/8 rounded-xl p-5 flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div class="space-y-1">
          <div class="text-[11px] font-mono-tabular text-[#8D99F3]">BRAND STUDIO DNA GUARDADO</div>
          <div class="flex items-center gap-3 flex-wrap">
            <span class="text-base font-semibold text-white">{{ state.brandKitDna().brandName }}</span>
            <span class="w-4 h-4 rounded-sm border border-white/20" [style.background-color]="state.brandKitDna().primaryColor"></span>
            <span class="w-4 h-4 rounded-sm border border-white/20" [style.background-color]="state.brandKitDna().secondaryColor"></span>
            <span class="text-xs font-mono-tabular text-[#9198A8]">{{ state.brandKitDna().fontCollectionId }}</span>
          </div>
          <p class="text-xs text-[#9198A8] max-w-2xl">{{ state.brandKitDna().tagline }}</p>
        </div>
        <button
          type="button"
          (click)="applyBrandInStudio()"
          class="px-4 py-2 text-xs font-semibold rounded-lg border border-white/12 text-white hover:bg-white/6 whitespace-nowrap shrink-0"
        >
          Aplicar en el Estudio
        </button>
      </section>

      <!-- Proyectos Guardados -->
      <section class="space-y-4">
        <div class="flex items-center justify-between">
          <h2 class="text-lg font-semibold text-white">
            Proyectos Personalizados ({{ state.savedProjects().length }})
          </h2>
        </div>

        @if (state.savedProjects().length) {
          <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            @for (prj of state.savedProjects(); track prj.id) {
              <article class="bg-[#11141B] border border-white/8 rounded-xl p-5 flex flex-col justify-between gap-4">
                <div>
                  <div class="flex items-center justify-between gap-2 text-[11px] font-mono-tabular text-[#9198A8] mb-2">
                    <span>{{ prj.format.toUpperCase() }} · Prod {{ prj.productId }}</span>
                    <span>Estilo {{ prj.styleId }}</span>
                  </div>
                  <h3 class="text-base font-semibold text-white leading-snug">{{ prj.name }}</h3>
                  <p class="text-xs text-[#9198A8] mt-1 line-clamp-2">{{ prj.headline }}</p>
                  <div class="text-[11px] text-[#9198A8] mt-2">
                    Marca: <span class="text-[#CBD5E1]">{{ prj.brandName }}</span> · QA {{ prj.checkedQaIds.length * 5 }}/100
                  </div>
                  @if (prj.projectNotes) {
                    <p class="text-[11px] text-[#8D99F3] mt-2 border-t border-white/6 pt-2">
                      Nota: {{ prj.projectNotes }}
                    </p>
                  }
                </div>

                <div class="pt-3 border-t border-white/8 flex items-center justify-between gap-2">
                  <button
                    type="button"
                    (click)="state.loadSavedProject(prj)"
                    class="flex-1 py-2 px-3 rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white text-xs font-semibold transition-colors"
                  >
                    Abrir en Estudio
                  </button>
                  <button
                    type="button"
                    (click)="state.deleteSavedProject(prj.id)"
                    class="py-2 px-3 rounded-lg border border-white/10 text-[#9198A8] hover:text-white hover:bg-white/6 text-xs"
                    aria-label="Eliminar proyecto"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">delete</mat-icon>
                  </button>
                </div>
              </article>
            }
          </div>
        } @else {
          <div class="bg-[#11141B] border border-white/8 rounded-xl p-10 text-center space-y-3">
            <p class="text-sm text-[#9198A8]">
              Aún no has guardado ninguna composición personalizada. Edita un infoproducto con cualquier estilo en el Estudio y pulsa "Guardar".
            </p>
            <button
              type="button"
              (click)="state.setView('studio')"
              class="px-4 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] text-white"
            >
              Ir al Estudio
            </button>
          </div>
        }
      </section>

      <!-- Favoritos: Plantillas y Estilos -->
      <div class="grid grid-cols-1 lg:grid-cols-2 gap-8">
        <section class="space-y-4">
          <h2 class="text-base font-semibold text-white">
            Plantillas Favoritas ({{ favoriteProducts().length }})
          </h2>
          <div class="space-y-2.5">
            @for (prod of favoriteProducts(); track prod.id) {
              <div class="bg-[#11141B] border border-white/8 rounded-xl p-4 flex items-center justify-between gap-3">
                <div class="min-w-0">
                  <div class="text-[11px] font-mono-tabular text-[#8D99F3]">{{ prod.id }} · {{ prod.niche }}</div>
                  <div class="text-sm font-medium text-white truncate">{{ prod.title }}</div>
                </div>
                <div class="flex items-center gap-2 shrink-0">
                  <button
                    type="button"
                    (click)="state.selectProduct(prod.id, true, true)"
                    class="px-3 py-1.5 rounded-lg bg-[#5E6AD2] text-white text-xs font-medium"
                  >
                    Abrir
                  </button>
                  <button
                    type="button"
                    (click)="state.toggleFavoriteProduct(prod.id)"
                    class="p-1.5 rounded-lg text-[#9198A8] hover:text-white hover:bg-white/6"
                    aria-label="Quitar de favoritos"
                  >
                    <mat-icon class="!text-base !w-4 !h-4">close</mat-icon>
                  </button>
                </div>
              </div>
            } @empty {
              <div class="text-xs text-[#9198A8] p-6 bg-[#11141B] border border-white/8 rounded-xl">
                No tienes plantillas guardadas en favoritos.
              </div>
            }
          </div>
        </section>

        <section class="space-y-4">
          <h2 class="text-base font-semibold text-white">
            Estilos Visuales Favoritos ({{ favoriteStyles().length }})
          </h2>
          <div class="space-y-2.5">
            @for (st of favoriteStyles(); track st.id) {
              <div class="bg-[#11141B] border border-white/8 rounded-xl p-4 flex items-center justify-between gap-3">
                <div class="flex items-center gap-3 min-w-0">
                  <span
                    class="w-7 h-7 rounded-md shrink-0 border border-white/20"
                    [style.background-color]="st.tokens.bg"
                    [style.box-shadow]="'inset 0 0 0 3px ' + st.tokens.accent"
                  ></span>
                  <div class="min-w-0">
                    <div class="text-[11px] font-mono-tabular text-[#8D99F3]">{{ st.code }} · {{ st.collection }}</div>
                    <div class="text-sm font-medium text-white truncate">{{ st.name }}</div>
                  </div>
                </div>
                <div class="flex items-center gap-2 shrink-0">
                  <button
                    type="button"
                    (click)="state.selectStyle(st.id, true)"
                    class="px-3 py-1.5 rounded-lg bg-[#5E6AD2] text-white text-xs font-medium"
                  >
                    Aplicar
                  </button>
                  <button
                    type="button"
                    (click)="state.toggleFavoriteStyle(st.id)"
                    class="p-1.5 rounded-lg text-[#9198A8] hover:text-white hover:bg-white/6"
                    aria-label="Quitar estilo de favoritos"
                  >
                    <mat-icon class="!text-base !w-4 !h-4">close</mat-icon>
                  </button>
                </div>
              </div>
            } @empty {
              <div class="text-xs text-[#9198A8] p-6 bg-[#11141B] border border-white/8 rounded-xl">
                No tienes estilos visuales guardados en favoritos.
              </div>
            }
          </div>
        </section>
      </div>
    </div>
  `,
})
export class LibraryView {
  readonly state = inject(StudioState);
  private readonly platformId = inject(PLATFORM_ID);

  readonly favoriteProducts = computed<InfoproductTemplate[]>(() => {
    const ids = this.state.favoriteProductIds();
    return this.state.products.filter((p) => ids.includes(p.id));
  });

  readonly favoriteStyles = computed<VisualStyle[]>(() => {
    const ids = this.state.favoriteStyleIds();
    return this.state.styles.filter((s) => ids.includes(s.id));
  });

  downloadBackup(): void {
    if (!isPlatformBrowser(this.platformId)) return;
    const json = this.state.exportLibraryBackupJson();
    const blob = new Blob([json], { type: 'application/json;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `atelier-digital-biblioteca.json`;
    a.click();
    URL.revokeObjectURL(url);
    this.state.notify('Respaldo JSON descargado');
  }

  onImportBackup(event: Event): void {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') {
        this.state.importLibraryBackupJson(reader.result);
      }
      input.value = '';
    };
    reader.readAsText(file);
  }

  applyBrandInStudio(): void {
    this.state.applyBrandKitDnaToCanvas();
    this.state.setView('studio');
  }
}
