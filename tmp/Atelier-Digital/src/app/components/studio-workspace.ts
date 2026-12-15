import {
  ChangeDetectionStrategy,
  Component,
  computed,
  effect,
  inject,
  PLATFORM_ID,
  signal,
} from '@angular/core';
import { isPlatformBrowser } from '@angular/common';
import { FormControl, FormGroup, ReactiveFormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { StudioState } from '../services/studio-state';
import { CodeExporter } from '../services/code-exporter';
import { DesignSystemResources } from '../services/design-system-resources';
import { LivePreview } from './live-preview';
import { SystemDocPreview } from './system-doc-preview';
import { VectorEmblem } from './vector-emblem';
import {
  MARKETING_SUBFORMATS,
  TEXT_EFFECT_PRESETS,
} from '../data/vector-library.data';
import {
  ColorSchemeMode,
  InkCoverageMode,
  LiveTemplateArchetype,
  PaperFormat,
  ProductNiche,
  StudioCanvasMode,
  SystemDocSubMode,
  VectorCategory,
} from '../models/studio.models';

type InspectorTab = 'style' | 'vector' | 'agent' | 'content';
type MobilePane = 'canvas' | 'products' | 'inspector';

@Component({
  selector: 'app-studio-workspace',
  imports: [ReactiveFormsModule, MatIconModule, LivePreview, SystemDocPreview, VectorEmblem],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="flex flex-col min-h-[calc(100vh-65px)]">
      <!-- Barra móvil para alternar entre Lienzo / Plantillas / Inspector -->
      <div class="lg:hidden flex items-center gap-1 p-2 border-b border-white/8 bg-[#11141B]">
        <button
          type="button"
          (click)="mobilePane.set('canvas')"
          class="flex-1 py-2 text-xs font-medium rounded-md flex items-center justify-center gap-1.5 whitespace-nowrap"
          [class.bg-[#5E6AD2]]="mobilePane() === 'canvas'"
          [class.text-white]="mobilePane() === 'canvas'"
          [class.text-[#9198A8]]="mobilePane() !== 'canvas'"
        >
          <mat-icon class="!text-sm !w-4 !h-4">preview</mat-icon>
          <span>Lienzo vivo</span>
        </button>
        <button
          type="button"
          (click)="mobilePane.set('products')"
          class="flex-1 py-2 text-xs font-medium rounded-md flex items-center justify-center gap-1.5 whitespace-nowrap"
          [class.bg-[#5E6AD2]]="mobilePane() === 'products'"
          [class.text-white]="mobilePane() === 'products'"
          [class.text-[#9198A8]]="mobilePane() !== 'products'"
        >
          <mat-icon class="!text-sm !w-4 !h-4">inventory_2</mat-icon>
          <span>Plantillas</span>
        </button>
        <button
          type="button"
          (click)="mobilePane.set('inspector')"
          class="flex-1 py-2 text-xs font-medium rounded-md flex items-center justify-center gap-1.5 whitespace-nowrap"
          [class.bg-[#5E6AD2]]="mobilePane() === 'inspector'"
          [class.text-white]="mobilePane() === 'inspector'"
          [class.text-[#9198A8]]="mobilePane() !== 'inspector'"
        >
          <mat-icon class="!text-sm !w-4 !h-4">tune</mat-icon>
          <span>Estudio y IA</span>
        </button>
      </div>

      <div class="flex-1 grid grid-cols-1 lg:grid-cols-[292px_1fr_356px]">
        <!-- PANEL IZQUIERDO: EXPLORADOR DE INFOPRODUCTOS Y COMPATIBILIDAD -->
        <aside
          class="border-r border-white/8 bg-[#11141B] flex flex-col max-h-[calc(100vh-65px)]"
          [class.hidden]="mobilePane() !== 'products'"
          [class.lg:flex]="true"
        >
          <div class="p-4 border-b border-white/8 space-y-3">
            <div class="flex items-center justify-between">
              <h2 class="text-xs font-semibold text-[#E6E8EE]">Infoproductos (150)</h2>
              <button
                type="button"
                (click)="state.setView('catalog')"
                class="text-xs text-[#8D99F3] hover:text-white transition-colors whitespace-nowrap"
              >
                Ver tabla completa
              </button>
            </div>
            <div class="relative">
              <mat-icon class="!text-base !w-4 !h-4 text-[#9198A8] absolute left-3 top-1/2 -translate-y-1/2">
                search
              </mat-icon>
              <input
                type="text"
                [formControl]="productQueryControl"
                placeholder="Buscar plantilla o nicho..."
                class="w-full pl-9 pr-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white placeholder-[#687082] focus:outline-none focus:border-[#5E6AD2]"
              />
            </div>
            <select
              [formControl]="productNicheControl"
              aria-label="Filtrar infoproductos por nicho"
              class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-[#E6E8EE] focus:outline-none focus:border-[#5E6AD2]"
            >
              <option value="all">Todos los nichos (150)</option>
              @for (niche of niches; track niche) {
                <option [value]="niche">{{ niche }}</option>
              }
            </select>
          </div>

          <!-- Recomendación Inteligente de la Matriz para el producto actual -->
          <div class="p-4 border-b border-white/8 bg-[#141821]">
            <div class="text-[11px] font-medium text-[#9198A8] mb-2">
              Estilos sugeridos por la Matriz
            </div>
            <div class="space-y-1.5">
              <button
                type="button"
                (click)="state.selectStyle(state.recommendation().primary.id)"
                class="w-full text-left px-2.5 py-2 rounded-lg border text-xs transition-colors flex items-center justify-between gap-2"
                [class.border-[#5E6AD2]]="state.selectedStyleId() === state.recommendation().primary.id"
                [class.bg-[#5E6AD2]/15]="state.selectedStyleId() === state.recommendation().primary.id"
                [class.border-white/8]="state.selectedStyleId() !== state.recommendation().primary.id"
                [class.hover:border-white/20]="state.selectedStyleId() !== state.recommendation().primary.id"
              >
                <span class="truncate text-white font-medium">
                  1. {{ state.recommendation().primary.name }}
                </span>
                <span class="font-mono-tabular text-[10px] text-[#9198A8] shrink-0">Primario</span>
              </button>
              <button
                type="button"
                (click)="state.selectStyle(state.recommendation().secondary.id)"
                class="w-full text-left px-2.5 py-2 rounded-lg border text-xs transition-colors flex items-center justify-between gap-2"
                [class.border-[#5E6AD2]]="state.selectedStyleId() === state.recommendation().secondary.id"
                [class.bg-[#5E6AD2]/15]="state.selectedStyleId() === state.recommendation().secondary.id"
                [class.border-white/8]="state.selectedStyleId() !== state.recommendation().secondary.id"
                [class.hover:border-white/20]="state.selectedStyleId() !== state.recommendation().secondary.id"
              >
                <span class="truncate text-[#CBD5E1]">
                  2. {{ state.recommendation().secondary.name }}
                </span>
                <span class="font-mono-tabular text-[10px] text-[#9198A8] shrink-0">Secundario</span>
              </button>
              <button
                type="button"
                (click)="state.selectStyle(state.recommendation().alternative.id)"
                class="w-full text-left px-2.5 py-2 rounded-lg border text-xs transition-colors flex items-center justify-between gap-2"
                [class.border-[#5E6AD2]]="state.selectedStyleId() === state.recommendation().alternative.id"
                [class.bg-[#5E6AD2]/15]="state.selectedStyleId() === state.recommendation().alternative.id"
                [class.border-white/8]="state.selectedStyleId() !== state.recommendation().alternative.id"
                [class.hover:border-white/20]="state.selectedStyleId() !== state.recommendation().alternative.id"
              >
                <span class="truncate text-[#CBD5E1]">
                  3. {{ state.recommendation().alternative.name }}
                </span>
                <span class="font-mono-tabular text-[10px] text-[#9198A8] shrink-0">Alternativo</span>
              </button>
            </div>
            <p class="text-[11px] text-[#9198A8] leading-relaxed mt-2.5">
              {{ state.recommendation().rationale }}
            </p>
          </div>

          <!-- Lista desplazable de Infoproductos -->
          <div class="flex-1 overflow-y-auto p-2 space-y-1">
            @for (item of filteredProducts(); track item.id) {
              <button
                type="button"
                (click)="onPickProduct(item.id)"
                class="w-full text-left px-3 py-2.5 rounded-lg transition-colors border"
                [class.bg-[#1A1F2B]]="state.selectedProductId() === item.id"
                [class.border-[#5E6AD2]]="state.selectedProductId() === item.id"
                [class.border-transparent]="state.selectedProductId() !== item.id"
                [class.hover:bg-white/4]="state.selectedProductId() !== item.id"
              >
                <div class="flex items-center justify-between gap-2 text-[11px] text-[#9198A8]">
                  <span class="font-mono-tabular">{{ item.id }} · {{ item.niche }}</span>
                  <span class="font-mono-tabular text-[#CBD5E1]">€{{ item.priceEur }}</span>
                </div>
                <div class="text-xs font-medium text-[#EEF0F6] mt-0.5 truncate">
                  {{ item.title }}
                </div>
              </button>
            } @empty {
              <div class="p-6 text-center text-xs text-[#9198A8]">
                No hay plantillas que coincidan con tu búsqueda.
              </div>
            }
          </div>
        </aside>

        <!-- LIENZO CENTRAL: BARRA DE FORMATO + LIENZO INFINITO MULTI-ARTBOARD + RENDERIZADOR VIVO -->
        <section
          class="flex flex-col min-w-0 bg-[#090B0F]"
          [class.hidden]="mobilePane() !== 'canvas'"
          [class.lg:flex]="true"
        >
          <!-- Barra principal del estudio -->
          <div class="px-4 py-2.5 border-b border-white/8 bg-[#11141B] flex flex-wrap items-center justify-between gap-2.5">
            <!-- Selector de formato vivo -->
            <div class="flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg overflow-x-auto max-w-full">
              @for (fmt of formats; track fmt.id) {
                <button
                  type="button"
                  (click)="onSelectFormat(fmt.id)"
                  class="px-2.5 py-1.5 text-xs font-medium rounded-md flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
                  [class.bg-[#5E6AD2]]="state.previewFormat() === fmt.id && state.canvasMode() === 'focused'"
                  [class.text-white]="state.previewFormat() === fmt.id && state.canvasMode() === 'focused'"
                  [class.text-[#9198A8]]="state.previewFormat() !== fmt.id || state.canvasMode() !== 'focused'"
                  [class.hover:text-white]="state.previewFormat() !== fmt.id"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">{{ fmt.icon }}</mat-icon>
                  <span>{{ fmt.label }}</span>
                </button>
              }
            </div>

            <!-- Modos de Lienzo Infinito + Viewport + Acciones -->
            <div class="flex items-center gap-2 flex-wrap">
              <div class="flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg">
                @for (mode of canvasModes; track mode.id) {
                  <button
                    type="button"
                    (click)="state.canvasMode.set(mode.id)"
                    class="px-2.5 py-1.5 rounded-md text-xs font-medium flex items-center gap-1 whitespace-nowrap shrink-0 transition-colors"
                    [class.bg-white/12]="state.canvasMode() === mode.id"
                    [class.text-white]="state.canvasMode() === mode.id"
                    [class.text-[#9198A8]]="state.canvasMode() !== mode.id"
                    [title]="mode.title"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">{{ mode.icon }}</mat-icon>
                    <span class="hidden sm:inline">{{ mode.label }}</span>
                  </button>
                }
              </div>

              @if (state.canvasMode() === 'focused') {
                <div class="hidden xl:flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg">
                  <button
                    type="button"
                    (click)="state.viewportMode.set('desktop')"
                    class="px-2 py-1.5 rounded-md text-xs transition-colors"
                    [class.bg-white/10]="state.viewportMode() === 'desktop'"
                    [class.text-white]="state.viewportMode() === 'desktop'"
                    [class.text-[#9198A8]]="state.viewportMode() !== 'desktop'"
                    title="Vista escritorio"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">desktop_windows</mat-icon>
                  </button>
                  <button
                    type="button"
                    (click)="state.viewportMode.set('tablet')"
                    class="px-2 py-1.5 rounded-md text-xs transition-colors"
                    [class.bg-white/10]="state.viewportMode() === 'tablet'"
                    [class.text-white]="state.viewportMode() === 'tablet'"
                    [class.text-[#9198A8]]="state.viewportMode() !== 'tablet'"
                    title="Vista tablet"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">tablet_mac</mat-icon>
                  </button>
                  <button
                    type="button"
                    (click)="state.viewportMode.set('mobile')"
                    class="px-2 py-1.5 rounded-md text-xs transition-colors"
                    [class.bg-white/10]="state.viewportMode() === 'mobile'"
                    [class.text-white]="state.viewportMode() === 'mobile'"
                    [class.text-[#9198A8]]="state.viewportMode() !== 'mobile'"
                    title="Vista móvil"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">smartphone</mat-icon>
                  </button>
                </div>
              }

              <button
                type="button"
                (click)="state.saveCurrentProject()"
                class="px-3 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
              >
                <mat-icon class="!text-sm !w-4 !h-4">bookmark_add</mat-icon>
                <span>Guardar</span>
              </button>

              <button
                type="button"
                (click)="state.exportDrawerOpen.set(true)"
                class="px-3.5 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
              >
                <mat-icon class="!text-sm !w-4 !h-4">code</mat-icon>
                <span>Exportar</span>
              </button>
            </div>
          </div>

          <!-- Sub-barra contextual de Marketing Studio (cuando el formato Marketing está activo o en Multi-Artboard) -->
          @if (state.previewFormat() === 'marketing' || state.canvasMode() === 'multi-artboard') {
            <div class="px-4 py-2 border-b border-white/8 bg-[#0E1118] flex items-center gap-2 overflow-x-auto">
              <span class="text-[11px] font-mono-tabular text-[#8D99F3] shrink-0 mr-1">
                ARQUETIPO COMERCIAL:
              </span>
              @for (sub of marketingSubFormats; track sub.id) {
                <button
                  type="button"
                  (click)="onSelectMarketingSubFormat(sub.id)"
                  class="px-2.5 py-1 text-xs rounded-md border flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
                  [class.bg-[#5E6AD2]/20]="state.marketingSubFormat() === sub.id"
                  [class.border-[#5E6AD2]]="state.marketingSubFormat() === sub.id"
                  [class.text-white]="state.marketingSubFormat() === sub.id"
                  [class.border-white/8]="state.marketingSubFormat() !== sub.id"
                  [class.text-[#9198A8]]="state.marketingSubFormat() !== sub.id"
                  [class.hover:text-white]="state.marketingSubFormat() !== sub.id"
                >
                  <mat-icon class="!text-sm !w-3.5 !h-3.5">{{ sub.icon }}</mat-icon>
                  <span>{{ sub.name }}</span>
                </button>
              }
            </div>
          }

          <!-- Sub-barra contextual de Sistema PDF / Patrones / Componentes CSS Vanilla -->
          @if (state.previewFormat() === 'system-doc' && state.canvasMode() === 'focused') {
            <div class="px-4 py-2.5 border-b border-white/8 bg-[#0E1118] flex flex-wrap items-center gap-2.5">
              <div class="flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg">
                @for (sm of systemDocSubModes; track sm.id) {
                  <button
                    type="button"
                    (click)="state.systemDocSubMode.set(sm.id)"
                    class="px-2.5 py-1 text-xs rounded-md transition-colors whitespace-nowrap"
                    [class.bg-[#5E6AD2]]="state.systemDocSubMode() === sm.id"
                    [class.text-white]="state.systemDocSubMode() === sm.id"
                    [class.text-[#9198A8]]="state.systemDocSubMode() !== sm.id"
                  >
                    {{ sm.label }}
                  </button>
                }
              </div>

              <select
                aria-label="Seleccionar tema CSS auditado WCAG"
                [value]="state.selectedSystemThemeId()"
                (change)="onSystemThemeChange($event)"
                class="px-2.5 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white max-w-[200px]"
              >
                @for (th of resources.themes(); track th.id) {
                  <option [value]="th.id">{{ th.id }} · {{ th.title }}</option>
                } @empty {
                  <option [value]="state.selectedSystemThemeId()">Tema {{ state.selectedSystemThemeId() }}</option>
                }
              </select>

              <select
                aria-label="Seleccionar patrón estructural"
                [value]="state.selectedPatternId()"
                (change)="onPatternChange($event)"
                class="px-2.5 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white max-w-[180px]"
              >
                @for (pat of resources.patterns(); track pat.id) {
                  <option [value]="pat.id">Patrón: {{ pat.name }}</option>
                } @empty {
                  <option [value]="state.selectedPatternId()">Patrón: {{ state.selectedPatternId() }}</option>
                }
              </select>

              <select
                aria-label="Formato de papel Paged Media"
                [value]="state.paperFormat()"
                (change)="onPaperChange($event)"
                class="px-2.5 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white"
              >
                @for (p of paperFormats; track p.id) {
                  <option [value]="p.id">{{ p.label }}</option>
                }
              </select>

              <select
                aria-label="Esquema claro u oscuro"
                [value]="state.colorSchemeMode()"
                (change)="onSchemeChange($event)"
                class="px-2.5 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white"
              >
                <option value="light">Esquema Claro</option>
                <option value="dark">Esquema Oscuro</option>
              </select>

              <select
                aria-label="Cobertura de tinta en impresión"
                [value]="state.inkCoverageMode()"
                (change)="onInkCoverageChange($event)"
                class="px-2.5 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white"
              >
                <option value="low">Tinta Baja</option>
                <option value="medium">Tinta Media</option>
                <option value="high">Tinta Alta (Rescate PDF)</option>
              </select>
            </div>
          }

          <!-- Cinta de contexto activo -->
          <div class="px-5 py-2 border-b border-white/6 bg-[#0D1016] flex flex-wrap items-center justify-between gap-2 text-xs text-[#9198A8]">
            <div class="flex items-center gap-2 min-w-0">
              <span class="font-mono-tabular text-[#E6E8EE]">{{ state.activeProduct().id }}</span>
              <span aria-hidden="true">·</span>
              <span class="truncate text-[#E6E8EE] font-medium">{{ state.activeProduct().title }}</span>
              <span aria-hidden="true">/</span>
              <span class="font-mono-tabular text-[#8D99F3] truncate">{{ state.activeStyle().code }} {{ state.activeStyle().name }}</span>
            </div>
            <div class="flex items-center gap-3 font-mono-tabular text-[11px] shrink-0">
              <span>{{ state.resolvedTokens().displayFont }}</span>
              <span aria-hidden="true">·</span>
              <span>Efecto: {{ state.textEffect() }}</span>
              <span aria-hidden="true">·</span>
              <span>{{ state.activeStyle().ticketRange }}</span>
            </div>
          </div>

          <!-- Lienzo con retícula de puntos -->
          <div class="flex-1 overflow-auto p-4 sm:p-8 studio-dot-grid">
            @switch (state.canvasMode()) {
              @case ('focused') {
                @if (state.previewFormat() === 'system-doc') {
                  <app-system-doc-preview />
                } @else {
                  <app-live-preview
                    [product]="state.activeProduct()"
                    [style]="state.activeStyle()"
                    [tokens]="state.resolvedTokens()"
                    [format]="state.previewFormat()"
                    [marketingSubFormat]="state.marketingSubFormat()"
                    [viewport]="state.viewportMode()"
                    [textEffect]="state.textEffect()"
                    [textTracking]="state.textTracking()"
                    [vectorAssetId]="state.selectedVectorId()"
                    [vectorStrokeScale]="state.vectorStrokeScale()"
                    [brandName]="state.brandName()"
                    [badge]="state.badge()"
                    [headline]="state.headline()"
                    [subheadline]="state.subheadline()"
                    [ctaPrimary]="state.ctaPrimary()"
                    [ctaSecondary]="state.ctaSecondary()"
                    [author]="state.author()"
                    [moduleTitles]="state.moduleTitles()"
                  />
                }
              }

              @case ('multi-artboard') {
                <!-- MESA MULTI-ARTBOARD (4 FORMATOS SIMULTÁNEOS EN UN LIENZO INFINITO) -->
                <div class="space-y-4">
                  <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-[#9198A8]">
                    <span>
                      Lienzo Multi-Artboard: 4 formatos sincronizados con el mismo Brand DNA, vector y estilo visual.
                    </span>
                    <div class="flex items-center gap-1.5">
                      <button
                        type="button"
                        (click)="state.canvasZoom.set(0.85)"
                        class="px-2 py-1 rounded border border-white/10 text-[11px] font-mono-tabular"
                        [class.bg-[#5E6AD2]]="state.canvasZoom() === 0.85"
                        [class.text-white]="state.canvasZoom() === 0.85"
                      >
                        85%
                      </button>
                      <button
                        type="button"
                        (click)="state.canvasZoom.set(1)"
                        class="px-2 py-1 rounded border border-white/10 text-[11px] font-mono-tabular"
                        [class.bg-[#5E6AD2]]="state.canvasZoom() === 1"
                        [class.text-white]="state.canvasZoom() === 1"
                      >
                        100%
                      </button>
                    </div>
                  </div>

                  <div
                    class="grid grid-cols-1 xl:grid-cols-2 gap-6 origin-top-left transition-transform"
                    [style.transform]="state.canvasZoom() === 0.85 ? 'scale(0.92)' : 'none'"
                  >
                    <div class="space-y-2">
                      <div class="flex items-center justify-between text-[11px] font-mono-tabular text-[#8D99F3]">
                        <span>MESA 01 · LANDING WEB</span>
                        <button type="button" (click)="focusArtboard('web')" class="hover:text-white">Enfocar →</button>
                      </div>
                      <app-live-preview
                        [product]="state.activeProduct()"
                        [style]="state.activeStyle()"
                        [tokens]="state.resolvedTokens()"
                        format="web"
                        [marketingSubFormat]="state.marketingSubFormat()"
                        [textEffect]="state.textEffect()"
                        [textTracking]="state.textTracking()"
                        [vectorAssetId]="state.selectedVectorId()"
                        [vectorStrokeScale]="state.vectorStrokeScale()"
                        [brandName]="state.brandName()"
                        [badge]="state.badge()"
                        [headline]="state.headline()"
                        [subheadline]="state.subheadline()"
                        [ctaPrimary]="state.ctaPrimary()"
                        [ctaSecondary]="state.ctaSecondary()"
                        [author]="state.author()"
                        [moduleTitles]="state.moduleTitles()"
                      />
                    </div>

                    <div class="space-y-2">
                      <div class="flex items-center justify-between text-[11px] font-mono-tabular text-[#8D99F3]">
                        <span>MESA 02 · BRAND STYLESCAPE</span>
                        <button type="button" (click)="focusArtboard('brandkit')" class="hover:text-white">Enfocar →</button>
                      </div>
                      <app-live-preview
                        [product]="state.activeProduct()"
                        [style]="state.activeStyle()"
                        [tokens]="state.resolvedTokens()"
                        format="brandkit"
                        [marketingSubFormat]="state.marketingSubFormat()"
                        [textEffect]="state.textEffect()"
                        [textTracking]="state.textTracking()"
                        [vectorAssetId]="state.selectedVectorId()"
                        [vectorStrokeScale]="state.vectorStrokeScale()"
                        [brandName]="state.brandName()"
                        [badge]="state.badge()"
                        [headline]="state.headline()"
                        [subheadline]="state.subheadline()"
                        [ctaPrimary]="state.ctaPrimary()"
                        [ctaSecondary]="state.ctaSecondary()"
                        [author]="state.author()"
                        [moduleTitles]="state.moduleTitles()"
                      />
                    </div>

                    <div class="space-y-2">
                      <div class="flex items-center justify-between text-[11px] font-mono-tabular text-[#8D99F3]">
                        <span>MESA 03 · MARKETING ({{ state.marketingSubFormat().toUpperCase() }})</span>
                        <button type="button" (click)="focusArtboard('marketing')" class="hover:text-white">Enfocar →</button>
                      </div>
                      <app-live-preview
                        [product]="state.activeProduct()"
                        [style]="state.activeStyle()"
                        [tokens]="state.resolvedTokens()"
                        format="marketing"
                        [marketingSubFormat]="state.marketingSubFormat()"
                        [textEffect]="state.textEffect()"
                        [textTracking]="state.textTracking()"
                        [vectorAssetId]="state.selectedVectorId()"
                        [vectorStrokeScale]="state.vectorStrokeScale()"
                        [brandName]="state.brandName()"
                        [badge]="state.badge()"
                        [headline]="state.headline()"
                        [subheadline]="state.subheadline()"
                        [ctaPrimary]="state.ctaPrimary()"
                        [ctaSecondary]="state.ctaSecondary()"
                        [author]="state.author()"
                        [moduleTitles]="state.moduleTitles()"
                      />
                    </div>

                    <div class="space-y-2">
                      <div class="flex items-center justify-between text-[11px] font-mono-tabular text-[#8D99F3]">
                        <span>MESA 04 · EDITORIAL / WORKBOOK</span>
                        <button type="button" (click)="focusArtboard('editorial')" class="hover:text-white">Enfocar →</button>
                      </div>
                      <app-live-preview
                        [product]="state.activeProduct()"
                        [style]="state.activeStyle()"
                        [tokens]="state.resolvedTokens()"
                        format="editorial"
                        [marketingSubFormat]="state.marketingSubFormat()"
                        [textEffect]="state.textEffect()"
                        [textTracking]="state.textTracking()"
                        [vectorAssetId]="state.selectedVectorId()"
                        [vectorStrokeScale]="state.vectorStrokeScale()"
                        [brandName]="state.brandName()"
                        [badge]="state.badge()"
                        [headline]="state.headline()"
                        [subheadline]="state.subheadline()"
                        [ctaPrimary]="state.ctaPrimary()"
                        [ctaSecondary]="state.ctaSecondary()"
                        [author]="state.author()"
                        [moduleTitles]="state.moduleTitles()"
                      />
                    </div>
                  </div>
                </div>
              }

              @case ('split-compare') {
                <!-- COMPARADOR A/B DE ESTILOS EN VIVO -->
                <div class="space-y-4">
                  <div class="flex flex-wrap items-center justify-between gap-3 p-3 rounded-xl bg-[#11141B] border border-white/8">
                    <div class="text-xs text-[#CBD5E1]">
                      Comparativa en vivo: <span class="font-semibold text-white">{{ state.activeStyle().name }}</span> vs
                      <span class="font-semibold text-[#8D99F3]">{{ state.compareStyle().name }}</span>
                    </div>
                    <div class="flex items-center gap-2">
                      <label for="compare-style-select" class="text-xs text-[#9198A8]">Estilo B:</label>
                      <select
                        id="compare-style-select"
                        [formControl]="compareStyleControl"
                        class="px-3 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                      >
                        @for (st of state.styles; track st.id) {
                          <option [value]="st.id">{{ st.id }} · {{ st.name }}</option>
                        }
                      </select>
                      <button
                        type="button"
                        (click)="state.selectStyle(state.compareStyle().id)"
                        class="px-3 py-1.5 text-xs font-semibold rounded-lg bg-[#5E6AD2] text-white whitespace-nowrap"
                      >
                        Adoptar Estilo B
                      </button>
                    </div>
                  </div>

                  <div class="grid grid-cols-1 xl:grid-cols-2 gap-6">
                    <div class="space-y-2">
                      <div class="text-[11px] font-mono-tabular text-[#E6E8EE]">
                        OPCIÓN A · {{ state.activeStyle().code }} {{ state.activeStyle().name }}
                      </div>
                      <app-live-preview
                        [product]="state.activeProduct()"
                        [style]="state.activeStyle()"
                        [tokens]="state.resolvedTokens()"
                        [format]="state.previewFormat()"
                        [marketingSubFormat]="state.marketingSubFormat()"
                        [textEffect]="state.textEffect()"
                        [textTracking]="state.textTracking()"
                        [vectorAssetId]="state.selectedVectorId()"
                        [vectorStrokeScale]="state.vectorStrokeScale()"
                        [brandName]="state.brandName()"
                        [badge]="state.badge()"
                        [headline]="state.headline()"
                        [subheadline]="state.subheadline()"
                        [ctaPrimary]="state.ctaPrimary()"
                        [ctaSecondary]="state.ctaSecondary()"
                        [author]="state.author()"
                        [moduleTitles]="state.moduleTitles()"
                      />
                    </div>

                    <div class="space-y-2">
                      <div class="text-[11px] font-mono-tabular text-[#8D99F3]">
                        OPCIÓN B · {{ state.compareStyle().code }} {{ state.compareStyle().name }}
                      </div>
                      <app-live-preview
                        [product]="state.activeProduct()"
                        [style]="state.compareStyle()"
                        [tokens]="state.compareStyle().tokens"
                        [format]="state.previewFormat()"
                        [marketingSubFormat]="state.marketingSubFormat()"
                        [textEffect]="state.textEffect()"
                        [textTracking]="state.textTracking()"
                        [vectorAssetId]="state.selectedVectorId()"
                        [vectorStrokeScale]="state.vectorStrokeScale()"
                        [brandName]="state.brandName()"
                        [badge]="state.badge()"
                        [headline]="state.headline()"
                        [subheadline]="state.subheadline()"
                        [ctaPrimary]="state.ctaPrimary()"
                        [ctaSecondary]="state.ctaSecondary()"
                        [author]="state.author()"
                        [moduleTitles]="state.moduleTitles()"
                      />
                    </div>
                  </div>
                </div>
              }
            }
          </div>
        </section>

        <!-- PANEL DERECHO: INSPECTOR INTEGRAL (ESTILOS, VECTOR & TEXTO, AGENTE IA, CONTENIDO & QA) -->
        <aside
          class="border-l border-white/8 bg-[#11141B] flex flex-col max-h-[calc(100vh-65px)]"
          [class.hidden]="mobilePane() !== 'inspector'"
          [class.lg:flex]="true"
        >
          <div class="p-2.5 border-b border-white/8 grid grid-cols-4 gap-1 bg-[#0E1016]">
            <button
              type="button"
              (click)="inspectorTab.set('style')"
              class="py-2 text-[11px] font-medium rounded-md transition-colors whitespace-nowrap"
              [class.bg-[#1E2330]]="inspectorTab() === 'style'"
              [class.text-white]="inspectorTab() === 'style'"
              [class.text-[#9198A8]]="inspectorTab() !== 'style'"
            >
              Estilos
            </button>
            <button
              type="button"
              (click)="inspectorTab.set('vector')"
              class="py-2 text-[11px] font-medium rounded-md transition-colors whitespace-nowrap"
              [class.bg-[#1E2330]]="inspectorTab() === 'vector'"
              [class.text-white]="inspectorTab() === 'vector'"
              [class.text-[#9198A8]]="inspectorTab() !== 'vector'"
            >
              Vector/Texto
            </button>
            <button
              type="button"
              (click)="inspectorTab.set('agent')"
              class="py-2 text-[11px] font-medium rounded-md transition-colors whitespace-nowrap flex items-center justify-center gap-1"
              [class.bg-[#5E6AD2]]="inspectorTab() === 'agent'"
              [class.text-white]="inspectorTab() === 'agent'"
              [class.text-[#8D99F3]]="inspectorTab() !== 'agent'"
            >
              <mat-icon class="!text-xs !w-3.5 !h-3.5">auto_awesome</mat-icon>
              <span>IA</span>
            </button>
            <button
              type="button"
              (click)="inspectorTab.set('content')"
              class="py-2 text-[11px] font-medium rounded-md transition-colors whitespace-nowrap"
              [class.bg-[#1E2330]]="inspectorTab() === 'content'"
              [class.text-white]="inspectorTab() === 'content'"
              [class.text-[#9198A8]]="inspectorTab() !== 'content'"
            >
              Copy/QA
            </button>
          </div>

          <div class="flex-1 overflow-y-auto p-4 space-y-5">
            @if (inspectorTab() === 'style') {
              <!-- Tokens activos y ajuste fino -->
              <div class="space-y-3">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold text-white">Estilo Aplicado (183)</span>
                  <button
                    type="button"
                    (click)="state.setView('styles')"
                    class="text-xs text-[#8D99F3] hover:text-white transition-colors"
                  >
                    Abrir Atlas
                  </button>
                </div>

                <div class="p-3.5 rounded-lg bg-[#0B0D11] border border-white/8 space-y-2.5">
                  <div class="flex items-center justify-between gap-2">
                    <span class="text-xs font-semibold text-white truncate">{{ state.activeStyle().name }}</span>
                    <span class="font-mono-tabular text-[11px] text-[#9198A8] shrink-0">{{ state.activeStyle().code }}</span>
                  </div>
                  <div class="text-[11px] text-[#9198A8]">
                    {{ state.activeStyle().collection }} · {{ state.activeStyle().ticketRange }}
                  </div>
                  <div class="grid grid-cols-4 gap-2 pt-1">
                    @for (sw of activeSwatches(); track sw.label) {
                      <button
                        type="button"
                        (click)="copyHex(sw.hex)"
                        class="text-left group"
                        [title]="'Copiar ' + sw.hex"
                      >
                        <div
                          class="h-6 rounded border border-white/15 mb-1"
                          [style.background-color]="sw.hex"
                        ></div>
                        <div class="text-[10px] font-mono-tabular text-[#9198A8] group-hover:text-white truncate">
                          {{ sw.hex }}
                        </div>
                      </button>
                    }
                  </div>
                </div>
              </div>

              <!-- Ajuste fino de tokens -->
              <form [formGroup]="overrideForm" class="space-y-3 pt-2 border-t border-white/8">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold text-white">Ajuste fino de tokens</span>
                  <button
                    type="button"
                    (click)="resetTokenOverrides()"
                    class="text-[11px] text-[#9198A8] hover:text-white"
                  >
                    Restablecer
                  </button>
                </div>
                <div class="grid grid-cols-[1fr_auto_auto] gap-2 items-center">
                  <label for="accent-color-input" class="text-xs text-[#9198A8]">Acento primario / secundario</label>
                  <input
                    id="accent-color-input"
                    type="color"
                    formControlName="accentColor"
                    aria-label="Color acento primario"
                    class="w-8 h-8 bg-transparent border border-white/15 rounded cursor-pointer"
                  />
                  <input
                    id="secondary-color-input"
                    type="color"
                    formControlName="secondaryColor"
                    aria-label="Color acento secundario"
                    class="w-8 h-8 bg-transparent border border-white/15 rounded cursor-pointer"
                  />
                </div>
                <div>
                  <div class="flex items-center justify-between text-xs text-[#9198A8] mb-1">
                    <label for="radius-range-input">Radio de esquinas</label>
                    <span class="font-mono-tabular text-white">{{ state.resolvedTokens().radiusPx }}px</span>
                  </div>
                  <input
                    id="radius-range-input"
                    type="range"
                    min="0"
                    max="24"
                    formControlName="radiusPx"
                    class="w-full accent-[#5E6AD2]"
                  />
                </div>
              </form>

              <!-- Selector rápido de los 183 estilos -->
              <div class="pt-3 border-t border-white/8 space-y-2.5">
                <div class="text-xs font-semibold text-white">Cambiar estilo en un clic</div>
                <input
                  type="text"
                  [formControl]="styleQueryControl"
                  placeholder="Filtrar 183 estilos (ej. Swiss, Lacquer, Bento)..."
                  class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white placeholder-[#687082] focus:outline-none focus:border-[#5E6AD2]"
                />
                <div class="space-y-1 max-h-[290px] overflow-y-auto pr-1">
                  @for (st of filteredStyles(); track st.id) {
                    <button
                      type="button"
                      (click)="state.selectStyle(st.id)"
                      class="w-full text-left px-2.5 py-2 rounded-lg border flex items-center justify-between gap-2 transition-colors"
                      [class.bg-[#1A1F2B]]="state.selectedStyleId() === st.id"
                      [class.border-[#5E6AD2]]="state.selectedStyleId() === st.id"
                      [class.border-transparent]="state.selectedStyleId() !== st.id"
                      [class.hover:bg-white/4]="state.selectedStyleId() !== st.id"
                    >
                      <div class="flex items-center gap-2.5 min-w-0">
                        <span
                          class="w-4 h-4 rounded shrink-0 border border-white/20"
                          [style.background-color]="st.tokens.bg"
                          [style.box-shadow]="'inset 0 0 0 2px ' + st.tokens.accent"
                        ></span>
                        <span class="text-xs text-[#EEF0F6] truncate">{{ st.name }}</span>
                      </div>
                      <span class="text-[10px] font-mono-tabular text-[#9198A8] shrink-0">{{ st.id }}</span>
                    </button>
                  }
                </div>
              </div>
            }

            @if (inspectorTab() === 'vector') {
              <!-- MOTOR TIPOGRÁFICO Y EFECTOS -->
              <div class="space-y-3">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold text-white">Efectos Tipográficos</span>
                  <span class="text-[11px] font-mono-tabular text-[#8D99F3]">{{ state.textEffect() }}</span>
                </div>
                <div class="grid grid-cols-2 gap-1.5">
                  @for (eff of textEffectPresets; track eff.id) {
                    <button
                      type="button"
                      (click)="state.textEffect.set(eff.id)"
                      class="text-left p-2 rounded-lg border transition-colors"
                      [class.bg-[#5E6AD2]/15]="state.textEffect() === eff.id"
                      [class.border-[#5E6AD2]]="state.textEffect() === eff.id"
                      [class.border-white/8]="state.textEffect() !== eff.id"
                      [class.hover:border-white/20]="state.textEffect() !== eff.id"
                    >
                      <div class="text-xs font-medium text-white">{{ eff.name }}</div>
                      <div class="text-[10px] text-[#9198A8] truncate">{{ eff.description }}</div>
                    </button>
                  }
                </div>
                <div>
                  <div class="flex items-center justify-between text-xs text-[#9198A8] mb-1">
                    <label for="tracking-range-input">Tracking tipográfico</label>
                    <span class="font-mono-tabular text-white">{{ state.textTracking() }}em</span>
                  </div>
                  <input
                    id="tracking-range-input"
                    type="range"
                    min="-0.06"
                    max="0.24"
                    step="0.01"
                    [value]="state.textTracking()"
                    (input)="onTrackingInput($event)"
                    class="w-full accent-[#5E6AD2]"
                  />
                </div>
              </div>

              <!-- FUNDICIÓN TIPOGRÁFICA (CURATED FONT COLLECTIONS) -->
              <div class="pt-3 border-t border-white/8 space-y-2.5">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold text-white">Colecciones Tipográficas</span>
                  <button
                    type="button"
                    (click)="state.fontCollectionId.set(null)"
                    class="text-[11px] text-[#9198A8] hover:text-white"
                  >
                    Original estilo
                  </button>
                </div>
                <div class="grid grid-cols-2 gap-1.5">
                  @for (fc of state.fontCollections; track fc.id) {
                    <button
                      type="button"
                      (click)="state.fontCollectionId.set(fc.id)"
                      class="text-left p-2.5 rounded-lg border transition-colors"
                      [class.bg-[#1A1F2B]]="state.fontCollectionId() === fc.id"
                      [class.border-[#5E6AD2]]="state.fontCollectionId() === fc.id"
                      [class.border-white/8]="state.fontCollectionId() !== fc.id"
                    >
                      <div class="text-xs font-semibold text-white truncate">{{ fc.name }}</div>
                      <div class="text-[10px] text-[#9198A8] truncate">{{ fc.displayFont }}</div>
                    </button>
                  }
                </div>
              </div>

              <!-- ESTUDIO VECTORIAL Y BIBLIOTECA DE EMBLEMAS SVG -->
              <div class="pt-3 border-t border-white/8 space-y-2.5">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold text-white">Biblioteca Vectorial SVG</span>
                  <button
                    type="button"
                    (click)="downloadCurrentSvg()"
                    class="text-[11px] text-[#8D99F3] hover:text-white flex items-center gap-1"
                  >
                    <mat-icon class="!text-xs !w-3.5 !h-3.5">download</mat-icon>
                    <span>.SVG</span>
                  </button>
                </div>

                <select
                  [formControl]="vectorCategoryControl"
                  aria-label="Filtrar activos vectoriales"
                  class="w-full px-3 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-[#E6E8EE]"
                >
                  <option value="all">Todas las categorías (20 SVG)</option>
                  @for (cat of vectorCategories; track cat) {
                    <option [value]="cat">{{ cat }}</option>
                  }
                </select>

                <div class="grid grid-cols-4 gap-2 max-h-[210px] overflow-y-auto pr-1">
                  @for (vec of filteredVectors(); track vec.id) {
                    <button
                      type="button"
                      (click)="state.selectedVectorId.set(vec.id)"
                      class="p-2 rounded-lg border flex flex-col items-center justify-center gap-1 transition-colors"
                      [class.bg-[#1A1F2B]]="state.selectedVectorId() === vec.id"
                      [class.border-[#5E6AD2]]="state.selectedVectorId() === vec.id"
                      [class.border-white/8]="state.selectedVectorId() !== vec.id"
                      [title]="vec.name"
                    >
                      <app-vector-emblem
                        [assetId]="vec.id"
                        [tokens]="state.resolvedTokens()"
                        [size]="28"
                        [strokeScale]="state.vectorStrokeScale()"
                      />
                    </button>
                  }
                </div>

                <div>
                  <div class="flex items-center justify-between text-xs text-[#9198A8] mb-1">
                    <label for="stroke-scale-input">Grosor de trazo vectorial</label>
                    <span class="font-mono-tabular text-white">{{ state.vectorStrokeScale() }}x</span>
                  </div>
                  <input
                    id="stroke-scale-input"
                    type="range"
                    min="0.6"
                    max="1.8"
                    step="0.1"
                    [value]="state.vectorStrokeScale()"
                    (input)="onStrokeScaleInput($event)"
                    class="w-full accent-[#5E6AD2]"
                  />
                </div>
              </div>

              <!-- BRAND STUDIO DNA REUTILIZABLE -->
              <div class="pt-3 border-t border-white/8 space-y-2.5">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold text-white">Brand Kit DNA Guardado</span>
                  <span class="text-[11px] text-[#9198A8] truncate max-w-[140px]">{{ state.brandKitDna().brandName }}</span>
                </div>
                <div class="grid grid-cols-2 gap-2">
                  <button
                    type="button"
                    (click)="state.saveBrandKitFromCurrent()"
                    class="py-2 px-2.5 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6"
                  >
                    Fijar marca actual
                  </button>
                  <button
                    type="button"
                    (click)="state.applyBrandKitDnaToCanvas()"
                    class="py-2 px-2.5 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white"
                  >
                    Aplicar Brand DNA
                  </button>
                </div>
              </div>
            }

            @if (inspectorTab() === 'agent') {
              <!-- AGENTE CREATIVO IA (GEMINI) -->
              <div class="space-y-3">
                <div>
                  <div class="flex items-center gap-1.5 text-xs font-semibold text-white mb-1">
                    <mat-icon class="!text-sm !w-4 !h-4 text-[#8D99F3]">auto_awesome</mat-icon>
                    <span>Agente Creativo & Dirección de Arte</span>
                  </div>
                  <p class="text-[11px] text-[#9198A8] leading-relaxed">
                    Describe tu infoproducto, marca o campaña. La IA seleccionará plantilla, estilo entre los 183 disponibles, efecto tipográfico, emblema SVG y copy completo.
                  </p>
                </div>

                <form [formGroup]="agentForm" (ngSubmit)="onRunAgent()" class="space-y-2.5">
                  <label for="agent-brief-input" class="sr-only">Brief para el Agente Creativo</label>
                  <textarea
                    id="agent-brief-input"
                    rows="3"
                    formControlName="brief"
                    placeholder="Ej: Ebook premium de finanzas personales para arquitectos, estilo editorial sobrio con sello dorado..."
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white placeholder-[#687082] focus:outline-none focus:border-[#5E6AD2]"
                  ></textarea>
                  <button
                    type="submit"
                    [disabled]="state.agentLoading()"
                    class="w-full py-2.5 px-3 rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] disabled:opacity-50 text-white text-xs font-semibold flex items-center justify-center gap-1.5 transition-colors"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">bolt</mat-icon>
                    <span>{{ state.agentLoading() ? 'Componiendo diseño...' : 'Componer Diseño Completo' }}</span>
                  </button>
                </form>

                @if (state.agentError()) {
                  <div class="p-3 rounded-lg bg-red-950/50 border border-red-500/30 text-xs text-red-200">
                    {{ state.agentError() }}
                  </div>
                }

                @if (state.agentRationale()) {
                  <div class="p-3 rounded-lg bg-[#0B0D11] border border-[#5E6AD2]/35 text-xs text-[#CBD5E1] space-y-1">
                    <div class="text-[10px] font-mono-tabular text-[#8D99F3]">CRITERIO DEL AGENTE</div>
                    <p class="leading-relaxed">{{ state.agentRationale() }}</p>
                  </div>
                }
              </div>

              <!-- FLUJOS DE TRABAJO 1-CLIC (AI WORKFLOWS) -->
              <div class="pt-3 border-t border-white/8 space-y-2">
                <div class="text-xs font-semibold text-white">Flujos Automatizados (1-Clic)</div>
                <div class="space-y-1.5">
                  @for (flow of state.aiFlows; track flow.id) {
                    <button
                      type="button"
                      [disabled]="state.agentLoading()"
                      (click)="onTriggerFlow(flow.id, flow.defaultBrief)"
                      class="w-full text-left p-2.5 rounded-lg bg-[#0B0D11] border border-white/8 hover:border-[#5E6AD2] transition-colors flex items-center gap-2.5 disabled:opacity-50"
                    >
                      <mat-icon class="!text-base !w-4 !h-4 text-[#8D99F3] shrink-0">{{ flow.icon }}</mat-icon>
                      <div class="min-w-0">
                        <div class="text-xs font-medium text-white truncate">{{ flow.name }}</div>
                        <div class="text-[10px] text-[#9198A8] truncate">{{ flow.subtitle }}</div>
                      </div>
                    </button>
                  }
                </div>
              </div>

              <!-- EXTRACTOR DE MARCA DESDE URL / DESCRIPCIÓN -->
              <div class="pt-3 border-t border-white/8 space-y-2.5">
                <div class="text-xs font-semibold text-white">Extractor de Marca (URL o Brief)</div>
                <form [formGroup]="brandExtractForm" (ngSubmit)="onExtractBrand()" class="space-y-2">
                  <label for="brand-url-input" class="sr-only">URL del sitio web o descripción de marca</label>
                  <input
                    id="brand-url-input"
                    type="text"
                    formControlName="brandInput"
                    placeholder="https://tuweb.com o describe tu marca..."
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white placeholder-[#687082] focus:outline-none focus:border-[#5E6AD2]"
                  />
                  <button
                    type="submit"
                    [disabled]="state.brandExtracting()"
                    class="w-full py-2 px-3 rounded-lg border border-white/14 hover:bg-white/6 disabled:opacity-50 text-xs font-medium text-white flex items-center justify-center gap-1.5"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">travel_explore</mat-icon>
                    <span>{{ state.brandExtracting() ? 'Analizando marca...' : 'Extraer y Aplicar Brand DNA' }}</span>
                  </button>
                </form>

                @if (state.brandExtractError()) {
                  <div class="p-3 rounded-lg bg-red-950/50 border border-red-500/30 text-xs text-red-200">
                    {{ state.brandExtractError() }}
                  </div>
                }
              </div>
            }

            @if (inspectorTab() === 'content') {
              <form [formGroup]="contentForm" class="space-y-3.5">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold text-white">Edición directa del infoproducto</span>
                  <button
                    type="button"
                    (click)="state.syncCopyFromProduct(state.activeProduct(), false)"
                    class="text-[11px] text-[#8D99F3] hover:text-white"
                  >
                    Restaurar texto base
                  </button>
                </div>

                <div>
                  <label for="content-brand" class="block text-[11px] text-[#9198A8] mb-1">Nombre de marca o estudio</label>
                  <input
                    id="content-brand"
                    type="text"
                    formControlName="brandName"
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                  />
                </div>

                <div>
                  <label for="content-badge" class="block text-[11px] text-[#9198A8] mb-1">Etiqueta superior</label>
                  <input
                    id="content-badge"
                    type="text"
                    formControlName="badge"
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                  />
                </div>

                <div>
                  <label for="content-headline" class="block text-[11px] text-[#9198A8] mb-1">Titular principal</label>
                  <textarea
                    id="content-headline"
                    rows="2"
                    formControlName="headline"
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                  ></textarea>
                </div>

                <div>
                  <label for="content-subheadline" class="block text-[11px] text-[#9198A8] mb-1">Subtítulo / Promesa</label>
                  <textarea
                    id="content-subheadline"
                    rows="3"
                    formControlName="subheadline"
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                  ></textarea>
                </div>

                <div class="grid grid-cols-2 gap-2.5">
                  <div>
                    <label for="content-cta-primary" class="block text-[11px] text-[#9198A8] mb-1">CTA Primario</label>
                    <input
                      id="content-cta-primary"
                      type="text"
                      formControlName="ctaPrimary"
                      class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                    />
                  </div>
                  <div>
                    <label for="content-cta-secondary" class="block text-[11px] text-[#9198A8] mb-1">CTA Secundario</label>
                    <input
                      id="content-cta-secondary"
                      type="text"
                      formControlName="ctaSecondary"
                      class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                    />
                  </div>
                </div>

                <div>
                  <label for="content-author" class="block text-[11px] text-[#9198A8] mb-1">Pie de autor / Edición</label>
                  <input
                    id="content-author"
                    type="text"
                    formControlName="author"
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white focus:outline-none focus:border-[#5E6AD2]"
                  />
                </div>

                <div class="pt-2 border-t border-white/8 space-y-2">
                  <div class="text-[11px] font-semibold text-white">Módulos / Capítulos</div>
                  <input type="text" formControlName="mod1" aria-label="Módulo 1" class="w-full px-3 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                  <input type="text" formControlName="mod2" aria-label="Módulo 2" class="w-full px-3 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                  <input type="text" formControlName="mod3" aria-label="Módulo 3" class="w-full px-3 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                  <input type="text" formControlName="mod4" aria-label="Módulo 4" class="w-full px-3 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>

                <div class="pt-2 border-t border-white/8">
                  <label for="content-notes" class="block text-[11px] text-[#9198A8] mb-1">Notas de equipo / Handoff</label>
                  <textarea
                    id="content-notes"
                    rows="2"
                    formControlName="projectNotes"
                    placeholder="Comentarios para cliente o revisión de diseño..."
                    class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white placeholder-[#687082]"
                  ></textarea>
                </div>
              </form>

              <!-- Checklist QA integrado al final de Copy/QA -->
              <div class="pt-4 border-t border-white/8 space-y-3">
                <div class="p-3 rounded-lg bg-[#0B0D11] border border-white/8">
                  <div class="flex items-center justify-between text-xs mb-1">
                    <span class="text-[#9198A8]">Checklist QA (Mín. 90/100)</span>
                    <span class="font-mono-tabular font-semibold text-white">{{ state.qaScore() }} / 100</span>
                  </div>
                  <div class="h-1.5 bg-white/8 rounded-full overflow-hidden">
                    <div
                      class="h-full bg-[#5E6AD2] transition-all duration-200"
                      [style.width.%]="state.qaScore()"
                    ></div>
                  </div>
                </div>

                <div class="space-y-1.5">
                  @for (qa of state.qaItems; track qa.id) {
                    <label class="flex items-start gap-2.5 p-2 rounded-lg hover:bg-white/4 cursor-pointer text-xs">
                      <input
                        type="checkbox"
                        [checked]="state.checkedQaIds().includes(qa.id)"
                        (change)="state.toggleQaItem(qa.id)"
                        class="mt-0.5 accent-[#5E6AD2]"
                      />
                      <div>
                        <span class="font-mono-tabular text-[10px] text-[#8D99F3] mr-1">{{ qa.id }}</span>
                        <span class="text-[#CBD5E1]">{{ qa.label }}</span>
                      </div>
                    </label>
                  }
                </div>
              </div>
              <!-- Instrumentación Growth y Tracking First-Party -->
              <div class="pt-4 border-t border-white/8 space-y-2.5">
                <div class="flex items-center justify-between gap-2">
                  <span class="text-xs font-semibold text-white">Growth y Seguimiento</span>
                  <span class="font-mono-tabular text-[10px] text-[#8D99F3] truncate">{{ state.activeSiteId() }}</span>
                </div>
                <label class="flex items-center gap-2 text-xs text-[#CBD5E1] cursor-pointer">
                  <input
                    type="checkbox"
                    [checked]="state.includeGrowthTracking()"
                    (change)="onToggleGrowthTracking($event)"
                    class="accent-[#5E6AD2]"
                  />
                  <span>Auto-inyectar script analítico al exportar</span>
                </label>
                <label class="flex items-center gap-2 text-xs text-[#CBD5E1] cursor-pointer">
                  <input
                    type="checkbox"
                    [checked]="state.includeCampaignBlock()"
                    (change)="onToggleCampaignBlock($event)"
                    class="accent-[#5E6AD2]"
                  />
                  <span>Incrustar campaña segmentada al exportar</span>
                </label>
                <button
                  type="button"
                  (click)="state.setView('growth')"
                  class="w-full py-2 px-3 rounded-lg border border-[#5E6AD2]/40 bg-[#5E6AD2]/10 hover:bg-[#5E6AD2]/20 text-xs font-semibold text-[#C7D2FE] flex items-center justify-center gap-1.5 transition-colors"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">analytics</mat-icon>
                  <span>Abrir Estudio Growth, UTM y SDKs</span>
                </button>
              </div>
            }
          </div>
        </aside>
      </div>
    </div>
  `,
})
export class StudioWorkspace {
  readonly state = inject(StudioState);
  readonly resources = inject(DesignSystemResources);
  private readonly exporter = inject(CodeExporter);
  private readonly platformId = inject(PLATFORM_ID);

  readonly inspectorTab = signal<InspectorTab>('style');
  readonly mobilePane = signal<MobilePane>('canvas');

  readonly textEffectPresets = TEXT_EFFECT_PRESETS;
  readonly marketingSubFormats = MARKETING_SUBFORMATS;

  readonly systemDocSubModes: { id: SystemDocSubMode; label: string }[] = [
    { id: 'editorial-doc', label: 'Documento Pro' },
    { id: 'interactive-css', label: 'Componente CSS' },
    { id: 'pattern-showcase', label: 'Patrón (32)' },
  ];

  readonly paperFormats: { id: PaperFormat; label: string }[] = [
    { id: 'A4', label: 'A4 (210mm)' },
    { id: 'Letter', label: 'Letter' },
    { id: 'A5', label: 'A5' },
    { id: 'Legal', label: 'Legal' },
    { id: 'A3', label: 'A3' },
    { id: 'landscape', label: 'Apaisado' },
  ];

  readonly vectorCategories: VectorCategory[] = [
    'Sellos y Emblemas',
    'Botánico y Skincare',
    'Geométrico y Tech',
    'Editorial y Comercio',
  ];

  readonly niches: ProductNiche[] = [
    'Consultoría',
    'Branding',
    'Creadores',
    'Educación',
    'Finanzas',
    'Salud y Coaching',
    'Marketing y Growth',
  ];

  readonly formats: { id: LiveTemplateArchetype; label: string; icon: string }[] = [
    { id: 'web', label: 'Web', icon: 'web' },
    { id: 'app', label: 'App', icon: 'space_dashboard' },
    { id: 'editorial', label: 'Editorial', icon: 'menu_book' },
    { id: 'brandkit', label: 'Brand Kit', icon: 'palette' },
    { id: 'marketing', label: 'Marketing', icon: 'campaign' },
    { id: 'system-doc', label: 'Sistema PDF', icon: 'layers' },
  ];

  readonly canvasModes: { id: StudioCanvasMode; label: string; icon: string; title: string }[] = [
    { id: 'focused', label: 'Único', icon: 'crop_square', title: 'Vista enfocada en un formato' },
    { id: 'multi-artboard', label: 'Multi-Mesa', icon: 'grid_view', title: 'Lienzo infinito con 4 artboards simultáneos' },
    { id: 'split-compare', label: 'Comparar', icon: 'compare', title: 'Comparar Estilo A vs Estilo B' },
  ];

  readonly productQueryControl = new FormControl('', { nonNullable: true });
  readonly productNicheControl = new FormControl('all', { nonNullable: true });
  readonly styleQueryControl = new FormControl('', { nonNullable: true });
  readonly vectorCategoryControl = new FormControl('all', { nonNullable: true });
  readonly compareStyleControl = new FormControl('087', { nonNullable: true });

  readonly productQuerySignal = signal('');
  readonly productNicheSignal = signal('all');
  readonly styleQuerySignal = signal('');
  readonly vectorCategorySignal = signal('all');

  readonly contentForm = new FormGroup({
    brandName: new FormControl('', { nonNullable: true }),
    badge: new FormControl('', { nonNullable: true }),
    headline: new FormControl('', { nonNullable: true }),
    subheadline: new FormControl('', { nonNullable: true }),
    ctaPrimary: new FormControl('', { nonNullable: true }),
    ctaSecondary: new FormControl('', { nonNullable: true }),
    author: new FormControl('', { nonNullable: true }),
    mod1: new FormControl('', { nonNullable: true }),
    mod2: new FormControl('', { nonNullable: true }),
    mod3: new FormControl('', { nonNullable: true }),
    mod4: new FormControl('', { nonNullable: true }),
    projectNotes: new FormControl('', { nonNullable: true }),
  });

  readonly overrideForm = new FormGroup({
    accentColor: new FormControl('#5E6AD2', { nonNullable: true }),
    secondaryColor: new FormControl('#22D3EE', { nonNullable: true }),
    radiusPx: new FormControl(12, { nonNullable: true }),
  });

  readonly agentForm = new FormGroup({
    brief: new FormControl('', { nonNullable: true }),
  });

  readonly brandExtractForm = new FormGroup({
    brandInput: new FormControl('', { nonNullable: true }),
  });

  readonly filteredProducts = computed(() => {
    const q = this.productQuerySignal().toLowerCase().trim();
    const niche = this.productNicheSignal();
    return this.state.products.filter((p) => {
      const nicheOk = niche === 'all' || p.niche === niche;
      const queryOk =
        !q ||
        p.title.toLowerCase().includes(q) ||
        p.description.toLowerCase().includes(q) ||
        p.id.includes(q);
      return nicheOk && queryOk;
    });
  });

  readonly filteredStyles = computed(() => {
    const q = this.styleQuerySignal().toLowerCase().trim();
    return this.state.styles.filter(
      (s) =>
        !q ||
        s.name.toLowerCase().includes(q) ||
        s.id.toLowerCase().includes(q) ||
        s.collection.toLowerCase().includes(q)
    );
  });

  readonly filteredVectors = computed(() => {
    const cat = this.vectorCategorySignal();
    if (cat === 'all') return this.state.vectorAssets;
    return this.state.vectorAssets.filter((v) => v.category === cat);
  });

  readonly activeSwatches = computed(() => {
    const t = this.state.resolvedTokens();
    return [
      { label: 'Bg', hex: t.bg },
      { label: 'Card', hex: t.card },
      { label: 'Accent', hex: t.accent },
      { label: 'Text', hex: t.text },
    ];
  });

  constructor() {
    this.resources.ensureCatalog();
    this.productQueryControl.valueChanges.subscribe((v) => this.productQuerySignal.set(v));
    this.productNicheControl.valueChanges.subscribe((v) => this.productNicheSignal.set(v));
    this.styleQueryControl.valueChanges.subscribe((v) => this.styleQuerySignal.set(v));
    this.vectorCategoryControl.valueChanges.subscribe((v) => this.vectorCategorySignal.set(v));
    this.compareStyleControl.valueChanges.subscribe((id) => this.state.compareStyleId.set(id));

    effect(() => {
      const mods = this.state.moduleTitles();
      this.contentForm.patchValue(
        {
          brandName: this.state.brandName(),
          badge: this.state.badge(),
          headline: this.state.headline(),
          subheadline: this.state.subheadline(),
          ctaPrimary: this.state.ctaPrimary(),
          ctaSecondary: this.state.ctaSecondary(),
          author: this.state.author(),
          mod1: mods[0] || '',
          mod2: mods[1] || '',
          mod3: mods[2] || '',
          mod4: mods[3] || '',
          projectNotes: this.state.projectNotes(),
        },
        { emitEvent: false }
      );
    });

    effect(() => {
      const t = this.state.resolvedTokens();
      this.overrideForm.patchValue(
        {
          accentColor: t.accent,
          secondaryColor: t.accentSecondary,
          radiusPx: t.radiusPx,
        },
        { emitEvent: false }
      );
    });

    this.contentForm.valueChanges.subscribe((val) => {
      if (val.brandName !== undefined) this.state.brandName.set(val.brandName);
      if (val.badge !== undefined) this.state.badge.set(val.badge);
      if (val.headline !== undefined) this.state.headline.set(val.headline);
      if (val.subheadline !== undefined) this.state.subheadline.set(val.subheadline);
      if (val.ctaPrimary !== undefined) this.state.ctaPrimary.set(val.ctaPrimary);
      if (val.ctaSecondary !== undefined) this.state.ctaSecondary.set(val.ctaSecondary);
      if (val.author !== undefined) this.state.author.set(val.author);
      if (val.projectNotes !== undefined) this.state.projectNotes.set(val.projectNotes);
      this.state.moduleTitles.set([
        val.mod1 ?? '',
        val.mod2 ?? '',
        val.mod3 ?? '',
        val.mod4 ?? '',
      ]);
    });

    this.overrideForm.controls.accentColor.valueChanges.subscribe((hex) => {
      this.state.customAccent.set(hex);
    });
    this.overrideForm.controls.secondaryColor.valueChanges.subscribe((hex) => {
      this.state.customSecondaryAccent.set(hex);
    });
    this.overrideForm.controls.radiusPx.valueChanges.subscribe((rad) => {
      this.state.customRadiusPx.set(Number(rad));
    });
  }

  onPickProduct(productId: string): void {
    this.state.selectProduct(productId, false, false);
    this.mobilePane.set('canvas');
  }

  onSelectFormat(fmt: LiveTemplateArchetype): void {
    this.state.previewFormat.set(fmt);
    if (this.state.canvasMode() !== 'split-compare') {
      this.state.canvasMode.set('focused');
    }
  }

  onSelectMarketingSubFormat(subId: typeof MARKETING_SUBFORMATS[number]['id']): void {
    this.state.marketingSubFormat.set(subId);
    if (this.state.canvasMode() === 'focused') {
      this.state.previewFormat.set('marketing');
    }
  }

  focusArtboard(fmt: LiveTemplateArchetype): void {
    this.state.previewFormat.set(fmt);
    this.state.canvasMode.set('focused');
  }

  onTrackingInput(event: Event): void {
    const val = Number((event.target as HTMLInputElement).value);
    this.state.textTracking.set(val);
  }

  onStrokeScaleInput(event: Event): void {
    const val = Number((event.target as HTMLInputElement).value);
    this.state.vectorStrokeScale.set(val);
  }

  onRunAgent(): void {
    const brief = this.agentForm.controls.brief.value.trim();
    if (!brief) {
      this.state.agentError.set('Escribe una breve descripción de lo que necesitas diseñar.');
      return;
    }
    this.state.runCreativeAgent(brief);
  }

  onTriggerFlow(flowId: string, defaultBrief: string): void {
    this.agentForm.controls.brief.setValue(defaultBrief);
    this.state.runCreativeAgent(defaultBrief, flowId);
  }

  onExtractBrand(): void {
    const input = this.brandExtractForm.controls.brandInput.value.trim();
    if (!input) {
      this.state.brandExtractError.set('Introduce una URL pública o describe tu marca.');
      return;
    }
    this.state.extractBrandFromInput(input);
  }

  resetTokenOverrides(): void {
    this.state.resetOverridesOnly();
    this.state.textEffect.set('none');
    this.state.textTracking.set(-0.02);
    this.state.notify('Tokens restablecidos al estándar MSD del estilo');
  }

  copyHex(hex: string): void {
    if (typeof navigator !== 'undefined' && navigator.clipboard) {
      navigator.clipboard.writeText(hex);
      this.state.notify(`Color ${hex} copiado`);
    }
  }

  onSystemThemeChange(event: Event): void {
    const val = (event.target as HTMLSelectElement).value;
    if (val) {
      this.state.selectedSystemThemeId.set(val);
    }
  }

  onPatternChange(event: Event): void {
    const val = (event.target as HTMLSelectElement).value;
    if (val) {
      this.state.selectedPatternId.set(val);
    }
  }

  onPaperChange(event: Event): void {
    const val = (event.target as HTMLSelectElement).value as PaperFormat;
    this.state.paperFormat.set(val);
  }

  onSchemeChange(event: Event): void {
    const val = (event.target as HTMLSelectElement).value as ColorSchemeMode;
    this.state.colorSchemeMode.set(val);
  }

  onInkCoverageChange(event: Event): void {
    const val = (event.target as HTMLSelectElement).value as InkCoverageMode;
    this.state.inkCoverageMode.set(val);
  }

  onToggleGrowthTracking(event: Event): void {
    this.state.includeGrowthTracking.set((event.target as HTMLInputElement).checked);
  }

  onToggleCampaignBlock(event: Event): void {
    this.state.includeCampaignBlock.set((event.target as HTMLInputElement).checked);
  }

  downloadCurrentSvg(): void {
    if (!isPlatformBrowser(this.platformId)) return;
    const svg = this.exporter.buildVectorSvg(
      this.state.selectedVectorId(),
      this.state.resolvedTokens(),
      256
    );
    const blob = new Blob([svg], { type: 'image/svg+xml;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${this.state.selectedVectorId()}-${this.state.activeStyle().id}.svg`;
    a.click();
    URL.revokeObjectURL(url);
    this.state.notify('Emblema vectorial SVG descargado');
  }
}
