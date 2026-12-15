import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { VectorEmblem } from './vector-emblem';
import {
  InfoproductTemplate,
  LiveTemplateArchetype,
  MarketingSubFormat,
  TextEffectPreset,
  VisualStyle,
  VisualStyleTokens,
} from '../models/studio.models';

@Component({
  selector: 'app-live-preview',
  imports: [MatIconModule, VectorEmblem],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div
      class="w-full mx-auto transition-all duration-200 overflow-hidden"
      [class.max-w-full]="viewport() === 'desktop'"
      [class.max-w-[768px]]="viewport() === 'tablet'"
      [class.max-w-[390px]]="viewport() === 'mobile'"
      [class.effect-blueprint]="tokens().effectStyle === 'blueprint'"
      [class.effect-neon-scanlines]="tokens().effectStyle === 'neon'"
      [style.background-color]="tokens().bg"
      [style.color]="tokens().text"
      [style.font-family]="bodyFontStack()"
      [style.border-radius.px]="tokens().radiusPx"
      [style.border-width.px]="tokens().borderWidthPx"
      [style.border-style]="'solid'"
      [style.border-color]="tokens().borderColor"
      [style.box-shadow]="tokens().shadowCss"
    >
      @switch (format()) {
        @case ('web') {
          <!-- FORMATO 1: WEB / LANDING PAGE -->
          <div class="flex flex-col">
            <div
              class="flex items-center justify-between gap-4 px-6 py-4"
              [style.background-color]="tokens().surface"
              [style.border-bottom]="'1px solid ' + tokens().borderColor"
            >
              <div class="flex items-center gap-2.5 min-w-0">
                <app-vector-emblem
                  [assetId]="vectorAssetId()"
                  [tokens]="tokens()"
                  [size]="28"
                  [strokeScale]="vectorStrokeScale()"
                />
                <span
                  class="font-bold tracking-tight truncate"
                  [style.font-family]="displayFontStack()"
                >
                  {{ brandName() }}
                </span>
              </div>
              <div class="hidden sm:flex items-center gap-5 text-xs" [style.color]="tokens().mutedText">
                <span>Sistema</span>
                <span>Módulos</span>
                <span>Licencias</span>
              </div>
              <span
                class="px-3 py-1.5 text-xs font-semibold whitespace-nowrap shrink-0"
                [style.background-color]="tokens().accent"
                [style.color]="accentForeground()"
                [style.border-radius.px]="buttonRadius()"
              >
                {{ ctaPrimary() }}
              </span>
            </div>

            <div class="px-6 py-10 sm:px-10 sm:py-12">
              <p
                class="text-xs tracking-wide mb-3 font-mono-tabular"
                [style.color]="tokens().accent"
              >
                {{ badge() }} · {{ style().name }}
              </p>

              @if (textEffect() === 'arch') {
                <div class="mb-4 max-w-xl">
                  <svg viewBox="0 0 520 110" class="w-full max-w-[460px] overflow-visible" aria-hidden="true">
                    <defs>
                      <path id="atelier-arch-web" d="M 24,96 A 240,120 0 0,1 496,96" />
                    </defs>
                    <text
                      [attr.fill]="tokens().text"
                      [attr.font-family]="displayFontStack()"
                      font-size="30"
                      font-weight="800"
                      [attr.letter-spacing]="archLetterSpacing()"
                    >
                      <textPath href="#atelier-arch-web" startOffset="50%" text-anchor="middle">
                        {{ shortHeadline() }}
                      </textPath>
                    </text>
                  </svg>
                  <h2
                    class="text-xl sm:text-2xl font-bold leading-tight mt-1 max-w-2xl"
                    [style.font-family]="displayFontStack()"
                    [style.letter-spacing]="trackingCss()"
                  >
                    {{ headline() }}
                  </h2>
                </div>
              } @else {
                <h2
                  class="text-2xl sm:text-4xl font-bold leading-tight mb-4 max-w-2xl"
                  [style.font-family]="displayFontStack()"
                  [style.letter-spacing]="trackingCss()"
                  [style.color]="headlineColor()"
                  [style.text-shadow]="headlineShadow()"
                  [style.-webkit-text-stroke]="headlineStroke()"
                  [style.background-image]="headlineGradient()"
                  [style.-webkit-background-clip]="textEffect() === 'metallic' ? 'text' : null"
                  [style.background-clip]="textEffect() === 'metallic' ? 'text' : null"
                >
                  {{ headline() }}
                </h2>
              }

              <p
                class="text-sm sm:text-base leading-relaxed mb-7 max-w-xl"
                [style.color]="tokens().mutedText"
              >
                {{ subheadline() }}
              </p>
              <div class="flex flex-wrap items-center gap-3">
                <span
                  class="px-5 py-2.5 text-xs sm:text-sm font-semibold whitespace-nowrap shrink-0"
                  [style.background-color]="tokens().accent"
                  [style.color]="accentForeground()"
                  [style.border-radius.px]="buttonRadius()"
                >
                  {{ ctaPrimary() }}
                </span>
                <span
                  class="px-5 py-2.5 text-xs sm:text-sm font-medium whitespace-nowrap shrink-0"
                  [style.border]="'1px solid ' + tokens().borderColor"
                  [style.border-radius.px]="buttonRadius()"
                  [style.color]="tokens().text"
                >
                  {{ ctaSecondary() }}
                </span>
              </div>
            </div>

            <div
              class="grid grid-cols-1 sm:grid-cols-3"
              [style.border-top]="'1px solid ' + tokens().borderColor"
              [style.border-bottom]="'1px solid ' + tokens().borderColor"
              [style.background-color]="tokens().surface"
            >
              @for (metric of product().sampleContent.metrics; track metric.label) {
                <div
                  class="px-6 py-5"
                  [style.border-bottom]="'1px solid ' + tokens().borderColor"
                >
                  <div
                    class="text-xl sm:text-2xl font-bold tabular-nums"
                    [style.font-family]="displayFontStack()"
                    [style.color]="tokens().accent"
                  >
                    {{ metric.value }}
                  </div>
                  <div class="text-xs mt-1" [style.color]="tokens().mutedText">
                    {{ metric.label }}
                  </div>
                </div>
              }
            </div>

            <div class="p-6 sm:p-10 grid grid-cols-1 sm:grid-cols-2 gap-4">
              @for (mod of moduleTitles(); track $index) {
                <div
                  class="p-5 transition-colors"
                  [style.background-color]="tokens().card"
                  [style.border-width.px]="tokens().borderWidthPx"
                  [style.border-style]="'solid'"
                  [style.border-color]="tokens().borderColor"
                  [style.border-radius.px]="tokens().radiusPx"
                  [style.backdrop-filter]="tokens().effectStyle === 'glass' ? 'blur(12px)' : 'none'"
                >
                  <div class="text-[11px] font-mono-tabular mb-2" [style.color]="tokens().accent">
                    Módulo 0{{ $index + 1 }}
                  </div>
                  <div class="font-semibold text-sm sm:text-base mb-1.5" [style.font-family]="displayFontStack()">
                    {{ mod }}
                  </div>
                  <div class="text-xs leading-relaxed" [style.color]="tokens().mutedText">
                    {{ deliverableAt($index) }}
                  </div>
                </div>
              }
            </div>

            <div
              class="px-6 py-4 flex flex-wrap items-center justify-between gap-2 text-xs"
              [style.border-top]="'1px solid ' + tokens().borderColor"
              [style.color]="tokens().mutedText"
            >
              <span>{{ author() }}</span>
              <span class="font-mono-tabular">{{ style().code }} · €{{ product().priceEur }}</span>
            </div>
          </div>
        }

        @case ('app') {
          <!-- FORMATO 2: APP / DASHBOARD OPERATIVO -->
          <div class="grid grid-cols-1 md:grid-cols-[210px_1fr] min-h-[540px]">
            <aside
              class="p-5 flex flex-col justify-between"
              [style.background-color]="tokens().surface"
              [style.border-right]="'1px solid ' + tokens().borderColor"
            >
              <div>
                <div class="flex items-center gap-2 mb-6">
                  <app-vector-emblem
                    [assetId]="vectorAssetId()"
                    [tokens]="tokens()"
                    [size]="24"
                    [strokeScale]="vectorStrokeScale()"
                  />
                  <div class="font-bold text-sm truncate" [style.font-family]="displayFontStack()">
                    {{ brandName() }}
                  </div>
                </div>
                <div class="space-y-1.5 text-xs">
                  <div
                    class="px-3 py-2 font-medium flex items-center gap-2"
                    [style.background-color]="tokens().accent"
                    [style.color]="accentForeground()"
                    [style.border-radius.px]="buttonRadius()"
                  >
                    <mat-icon class="!text-sm !w-4 !h-4">space_dashboard</mat-icon>
                    <span>Panel General</span>
                  </div>
                  @for (mod of moduleTitles(); track $index) {
                    <div
                      class="px-3 py-2 truncate"
                      [style.color]="tokens().mutedText"
                    >
                      {{ mod }}
                    </div>
                  }
                </div>
              </div>
              <div class="pt-4 mt-6 text-[11px]" [style.border-top]="'1px solid ' + tokens().borderColor" [style.color]="tokens().mutedText">
                {{ style().name }} · {{ product().formats[0] }}
              </div>
            </aside>

            <div class="p-6 flex flex-col gap-5">
              <div class="flex flex-wrap items-center justify-between gap-3 pb-4" [style.border-bottom]="'1px solid ' + tokens().borderColor">
                <div>
                  <div class="text-[11px] font-mono-tabular" [style.color]="tokens().accent">{{ badge() }}</div>
                  <h2
                    class="text-lg sm:text-xl font-bold mt-0.5"
                    [style.font-family]="displayFontStack()"
                    [style.letter-spacing]="trackingCss()"
                    [style.color]="headlineColor()"
                    [style.text-shadow]="headlineShadow()"
                    [style.-webkit-text-stroke]="headlineStroke()"
                  >
                    {{ headline() }}
                  </h2>
                </div>
                <span
                  class="px-3.5 py-2 text-xs font-semibold whitespace-nowrap shrink-0"
                  [style.background-color]="tokens().accent"
                  [style.color]="accentForeground()"
                  [style.border-radius.px]="buttonRadius()"
                >
                  {{ ctaPrimary() }}
                </span>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                @for (metric of product().sampleContent.metrics; track metric.label) {
                  <div
                    class="p-4"
                    [style.background-color]="tokens().card"
                    [style.border-width.px]="tokens().borderWidthPx"
                    [style.border-style]="'solid'"
                    [style.border-color]="tokens().borderColor"
                    [style.border-radius.px]="tokens().radiusPx"
                  >
                    <div class="text-xs mb-1" [style.color]="tokens().mutedText">{{ metric.label }}</div>
                    <div class="text-lg font-bold tabular-nums" [style.font-family]="displayFontStack()">
                      {{ metric.value }}
                    </div>
                  </div>
                }
              </div>

              <div
                class="p-5 flex-1 flex flex-col justify-between"
                [style.background-color]="tokens().card"
                [style.border-width.px]="tokens().borderWidthPx"
                [style.border-style]="'solid'"
                [style.border-color]="tokens().borderColor"
                [style.border-radius.px]="tokens().radiusPx"
              >
                <div>
                  <div class="text-xs font-semibold mb-3" [style.font-family]="displayFontStack()">
                    Flujo de Implementación Activo
                  </div>
                  <div class="space-y-2.5">
                    @for (mod of moduleTitles(); track $index) {
                      <div
                        class="flex items-center justify-between gap-3 py-2 text-xs"
                        [style.border-bottom]="'1px solid ' + tokens().borderColor"
                      >
                        <span class="truncate font-medium">{{ mod }}</span>
                        <span class="font-mono-tabular shrink-0" [style.color]="tokens().accent">
                          {{ 100 - $index * 15 }}%
                        </span>
                      </div>
                    }
                  </div>
                </div>
                <div class="pt-4 mt-4 text-[11px] flex justify-between" [style.color]="tokens().mutedText">
                  <span>{{ author() }}</span>
                  <span class="font-mono-tabular">Complejidad {{ product().complexity }}</span>
                </div>
              </div>
            </div>
          </div>
        }

        @case ('editorial') {
          <!-- FORMATO 3: EDITORIAL / WORKBOOK / EBOOK / SLIDE -->
          <div class="grid grid-cols-1 md:grid-cols-2 min-h-[540px]">
            <div
              class="p-8 sm:p-10 flex flex-col justify-between"
              [style.background-color]="tokens().surface"
              [style.border-right]="'1px solid ' + tokens().borderColor"
            >
              <div class="flex items-center justify-between text-xs font-mono-tabular" [style.color]="tokens().mutedText">
                <div class="flex items-center gap-2">
                  <app-vector-emblem
                    [assetId]="vectorAssetId()"
                    [tokens]="tokens()"
                    [size]="26"
                    [strokeScale]="vectorStrokeScale()"
                  />
                  <span>{{ brandName() }}</span>
                </div>
                <span>VOL. {{ product().id }}</span>
              </div>

              <div class="my-8">
                <div class="h-0.5 w-12 mb-5" [style.background-color]="tokens().accent"></div>
                <p class="text-xs tracking-wide mb-2" [style.color]="tokens().accent">{{ badge() }}</p>
                <h2
                  class="text-3xl sm:text-4xl font-bold leading-[1.08] mb-4"
                  [style.font-family]="displayFontStack()"
                  [style.letter-spacing]="trackingCss()"
                  [style.color]="headlineColor()"
                  [style.text-shadow]="headlineShadow()"
                  [style.-webkit-text-stroke]="headlineStroke()"
                  [style.background-image]="headlineGradient()"
                  [style.-webkit-background-clip]="textEffect() === 'metallic' ? 'text' : null"
                  [style.background-clip]="textEffect() === 'metallic' ? 'text' : null"
                >
                  {{ headline() }}
                </h2>
                <p class="text-sm leading-relaxed" [style.color]="tokens().mutedText">
                  {{ subheadline() }}
                </p>
              </div>

              <div class="flex items-center justify-between pt-4 text-xs" [style.border-top]="'1px solid ' + tokens().borderColor">
                <span>{{ author() }}</span>
                <span class="font-mono-tabular" [style.color]="tokens().accent">{{ style().code }}</span>
              </div>
            </div>

            <div class="p-8 sm:p-10 flex flex-col justify-between">
              <div>
                <div class="flex items-center justify-between text-[11px] font-mono-tabular mb-6" [style.color]="tokens().mutedText">
                  <span>ÍNDICE DE TRABAJO</span>
                  <span>PÁG. 01 — 48</span>
                </div>

                <div class="space-y-4">
                  @for (mod of moduleTitles(); track $index) {
                    <div
                      class="p-4"
                      [style.background-color]="tokens().card"
                      [style.border-width.px]="tokens().borderWidthPx"
                      [style.border-style]="'solid'"
                      [style.border-color]="tokens().borderColor"
                      [style.border-radius.px]="tokens().radiusPx"
                    >
                      <div class="flex items-baseline justify-between gap-2 mb-1">
                        <span class="font-semibold text-sm" [style.font-family]="displayFontStack()">{{ mod }}</span>
                        <span class="text-xs font-mono-tabular" [style.color]="tokens().accent">0{{ $index + 1 }}</span>
                      </div>
                      <p class="text-xs" [style.color]="tokens().mutedText">
                        {{ deliverableAt($index) }}
                      </p>
                    </div>
                  }
                </div>
              </div>

              <div class="mt-6 pt-4 flex items-center justify-between" [style.border-top]="'1px solid ' + tokens().borderColor">
                <span class="text-xs" [style.color]="tokens().mutedText">Formatos: {{ product().formats.join(' · ') }}</span>
                <span
                  class="px-3 py-1.5 text-xs font-semibold"
                  [style.background-color]="tokens().accent"
                  [style.color]="accentForeground()"
                  [style.border-radius.px]="buttonRadius()"
                >
                  {{ ctaPrimary() }}
                </span>
              </div>
            </div>
          </div>
        }

        @case ('brandkit') {
          <!-- FORMATO 4: BRAND STUDIO & STYLESCAPE COMPLETO -->
          <div class="p-6 sm:p-10 space-y-6">
            <div class="flex flex-wrap items-end justify-between gap-4 pb-5" [style.border-bottom]="'1px solid ' + tokens().borderColor">
              <div class="flex items-center gap-3.5">
                <app-vector-emblem
                  [assetId]="vectorAssetId()"
                  [tokens]="tokens()"
                  [size]="48"
                  [strokeScale]="vectorStrokeScale()"
                />
                <div>
                  <div class="text-xs font-mono-tabular mb-1" [style.color]="tokens().accent">
                    BRAND STYLESCAPE · {{ style().code }}
                  </div>
                  <h2
                    class="text-2xl sm:text-3xl font-bold"
                    [style.font-family]="displayFontStack()"
                    [style.letter-spacing]="trackingCss()"
                  >
                    {{ brandName() }}
                  </h2>
                </div>
              </div>
              <div class="text-xs text-right" [style.color]="tokens().mutedText">
                <div>{{ headline() }}</div>
                <div class="font-mono-tabular mt-0.5">{{ tokens().displayFont }} + {{ tokens().bodyFont }}</div>
              </div>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-12 gap-4">
              <div
                class="md:col-span-7 p-6 flex flex-col justify-between"
                [style.background-color]="tokens().card"
                [style.border-width.px]="tokens().borderWidthPx"
                [style.border-style]="'solid'"
                [style.border-color]="tokens().borderColor"
                [style.border-radius.px]="tokens().radiusPx"
              >
                <div class="text-[11px] font-mono-tabular mb-4" [style.color]="tokens().mutedText">
                  01. SISTEMA TIPOGRÁFICO Y EMPRESARIAL
                </div>
                <div class="my-4">
                  <div
                    class="text-3xl sm:text-4xl font-bold"
                    [style.font-family]="displayFontStack()"
                    [style.letter-spacing]="trackingCss()"
                    [style.color]="headlineColor()"
                    [style.text-shadow]="headlineShadow()"
                    [style.-webkit-text-stroke]="headlineStroke()"
                  >
                    {{ brandName() }}
                  </div>
                  <p class="text-sm mt-2 leading-relaxed" [style.color]="tokens().mutedText">
                    {{ subheadline() }}
                  </p>
                </div>
                <div class="flex flex-wrap items-center gap-3 pt-4" [style.border-top]="'1px solid ' + tokens().borderColor">
                  <span class="text-xs font-mono-tabular">Aa Bb Cc · {{ tokens().displayFont }}</span>
                  <span aria-hidden="true">·</span>
                  <span class="text-xs font-mono-tabular">{{ tokens().bodyFont }}</span>
                </div>
              </div>

              <div
                class="md:col-span-5 p-6"
                [style.background-color]="tokens().card"
                [style.border-width.px]="tokens().borderWidthPx"
                [style.border-style]="'solid'"
                [style.border-color]="tokens().borderColor"
                [style.border-radius.px]="tokens().radiusPx"
              >
                <div class="text-[11px] font-mono-tabular mb-4" [style.color]="tokens().mutedText">
                  02. PALETA Y PROPORCIONES
                </div>
                <div class="h-3 w-full flex overflow-hidden mb-3" [style.border-radius.px]="buttonRadius()">
                  <span class="w-[45%] h-full" [style.background-color]="tokens().bg"></span>
                  <span class="w-[25%] h-full" [style.background-color]="tokens().card"></span>
                  <span class="w-[20%] h-full" [style.background-color]="tokens().accent"></span>
                  <span class="w-[10%] h-full" [style.background-color]="tokens().accentSecondary"></span>
                </div>
                <div class="grid grid-cols-2 gap-2.5">
                  @for (swatch of paletteSwatches(); track swatch.label) {
                    <div
                      class="p-2.5 flex items-center gap-2.5"
                      [style.border]="'1px solid ' + tokens().borderColor"
                      [style.border-radius.px]="buttonRadius()"
                    >
                      <span
                        class="w-6 h-6 shrink-0 border border-white/20"
                        [style.background-color]="swatch.hex"
                        [style.border-radius.px]="buttonRadius() > 4 ? 6 : 2"
                      ></span>
                      <div class="min-w-0">
                        <div class="text-[11px] font-medium truncate">{{ swatch.label }}</div>
                        <div class="text-[10px] font-mono-tabular" [style.color]="tokens().mutedText">{{ swatch.hex }}</div>
                      </div>
                    </div>
                  }
                </div>
              </div>
            </div>

            <!-- Lockup inverso + Tarjeta Corporativa + Entregables -->
            <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
              <div
                class="p-5 flex flex-col justify-between"
                [style.background-color]="tokens().accent"
                [style.color]="accentForeground()"
                [style.border-radius.px]="tokens().radiusPx"
              >
                <div class="text-[10px] font-mono-tabular opacity-80">03. SELLO SOBRE ACENTO</div>
                <div class="my-4 flex items-center gap-3">
                  <div class="p-2 rounded-lg bg-black/15">
                    <app-vector-emblem
                      [assetId]="vectorAssetId()"
                      [tokens]="tokens()"
                      [size]="34"
                      [strokeScale]="vectorStrokeScale()"
                    />
                  </div>
                  <div class="font-bold text-sm leading-tight" [style.font-family]="displayFontStack()">
                    {{ brandName() }}
                  </div>
                </div>
                <div class="text-[11px] opacity-85">{{ ctaPrimary() }}</div>
              </div>

              <div
                class="p-5 sm:col-span-2"
                [style.background-color]="tokens().surface"
                [style.border]="'1px solid ' + tokens().borderColor"
                [style.border-radius.px]="tokens().radiusPx"
              >
                <div class="text-[11px] font-mono-tabular mb-3" [style.color]="tokens().accent">
                  04. ENTREGABLES DEL BRAND STYLESCAPE
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs">
                  @for (mod of moduleTitles(); track $index) {
                    <div class="flex items-center gap-2">
                      <mat-icon class="!text-sm !w-4 !h-4" [style.color]="tokens().accent">check</mat-icon>
                      <span class="truncate">{{ mod }}</span>
                    </div>
                  }
                </div>
              </div>
            </div>
          </div>
        }

        @case ('marketing') {
          <!-- FORMATO 5: MARKETING STUDIO MULTI-CANAL (6 ARQUETIPOS COMERCIALES) -->
          @switch (marketingSubFormat()) {
            @case ('poster-bundle') {
              <div class="p-8 sm:p-12 flex flex-col items-center text-center min-h-[560px] justify-between">
                <div class="w-full flex items-center justify-between text-[11px] font-mono-tabular pb-4" [style.border-bottom]="'1px solid ' + tokens().borderColor" [style.color]="tokens().mutedText">
                  <span>EDICIÓN PÓSTER {{ product().id }}</span>
                  <span>{{ brandName() }}</span>
                  <span>{{ style().code }}</span>
                </div>

                <div class="my-8 max-w-lg flex flex-col items-center">
                  <div class="mb-6">
                    <app-vector-emblem
                      [assetId]="vectorAssetId()"
                      [tokens]="tokens()"
                      [size]="72"
                      [strokeScale]="vectorStrokeScale()"
                    />
                  </div>
                  <span class="text-xs font-mono-tabular mb-3" [style.color]="tokens().accent">{{ badge() }}</span>
                  <h2
                    class="text-3xl sm:text-5xl font-extrabold uppercase leading-[0.98] mb-5"
                    [style.font-family]="displayFontStack()"
                    [style.letter-spacing]="trackingCss()"
                    [style.color]="headlineColor()"
                    [style.text-shadow]="headlineShadow()"
                    [style.-webkit-text-stroke]="headlineStroke()"
                    [style.background-image]="headlineGradient()"
                    [style.-webkit-background-clip]="textEffect() === 'metallic' ? 'text' : null"
                    [style.background-clip]="textEffect() === 'metallic' ? 'text' : null"
                  >
                    {{ headline() }}
                  </h2>
                  <p class="text-sm leading-relaxed max-w-md" [style.color]="tokens().mutedText">
                    {{ subheadline() }}
                  </p>
                </div>

                <div class="w-full pt-5 flex flex-wrap items-center justify-between gap-3 text-xs" [style.border-top]="'1px solid ' + tokens().borderColor">
                  <span class="font-mono-tabular" [style.color]="tokens().mutedText">{{ author() }}</span>
                  <span
                    class="px-4 py-2 font-semibold"
                    [style.background-color]="tokens().accent"
                    [style.color]="accentForeground()"
                    [style.border-radius.px]="buttonRadius()"
                  >
                    {{ ctaPrimary() }}
                  </span>
                </div>
              </div>
            }

            @case ('etsy-banner') {
              <div class="p-6 sm:p-8 space-y-6">
                <!-- Banner Panorámico Tienda POD / Etsy -->
                <div
                  class="p-8 sm:p-10 flex flex-col md:flex-row items-center justify-between gap-6"
                  [style.background-color]="tokens().surface"
                  [style.border]="'1px solid ' + tokens().borderColor"
                  [style.border-radius.px]="tokens().radiusPx"
                >
                  <div class="flex items-center gap-5 min-w-0">
                    <div
                      class="p-4 shrink-0"
                      [style.background-color]="tokens().card"
                      [style.border]="'1px solid ' + tokens().borderColor"
                      [style.border-radius.px]="tokens().radiusPx"
                    >
                      <app-vector-emblem
                        [assetId]="vectorAssetId()"
                        [tokens]="tokens()"
                        [size]="54"
                        [strokeScale]="vectorStrokeScale()"
                      />
                    </div>
                    <div class="min-w-0">
                      <div class="text-[11px] font-mono-tabular mb-1" [style.color]="tokens().accent">
                        STOREFRONT BANNER · {{ badge() }}
                      </div>
                      <h2
                        class="text-2xl sm:text-3xl font-bold leading-tight"
                        [style.font-family]="displayFontStack()"
                        [style.letter-spacing]="trackingCss()"
                        [style.color]="headlineColor()"
                        [style.text-shadow]="headlineShadow()"
                      >
                        {{ brandName() }}
                      </h2>
                      <p class="text-xs sm:text-sm mt-1.5 max-w-xl" [style.color]="tokens().mutedText">
                        {{ subheadline() }}
                      </p>
                    </div>
                  </div>
                  <div class="shrink-0 flex flex-col items-end gap-2">
                    <span
                      class="px-5 py-2.5 text-xs font-semibold whitespace-nowrap"
                      [style.background-color]="tokens().accent"
                      [style.color]="accentForeground()"
                      [style.border-radius.px]="buttonRadius()"
                    >
                      {{ ctaPrimary() }}
                    </span>
                    <span class="text-[11px] font-mono-tabular" [style.color]="tokens().mutedText">
                      2400 × 750 px · Descarga Inmediata
                    </span>
                  </div>
                </div>

                <!-- Mini Grid de Productos de Tienda -->
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                  @for (mod of moduleTitles(); track $index) {
                    <div
                      class="p-4 flex flex-col justify-between min-h-[130px]"
                      [style.background-color]="tokens().card"
                      [style.border]="'1px solid ' + tokens().borderColor"
                      [style.border-radius.px]="tokens().radiusPx"
                    >
                      <span class="text-[10px] font-mono-tabular" [style.color]="tokens().accent">PACK 0{{ $index + 1 }}</span>
                      <div class="text-xs font-semibold my-2" [style.font-family]="displayFontStack()">{{ mod }}</div>
                      <span class="text-[11px] font-mono-tabular" [style.color]="tokens().mutedText">€{{ product().priceEur }}</span>
                    </div>
                  }
                </div>
              </div>
            }

            @case ('brochure') {
              <!-- Folleto Tríptico 3 Columnas -->
              <div class="grid grid-cols-1 md:grid-cols-3 min-h-[540px]">
                <div
                  class="p-7 flex flex-col justify-between"
                  [style.background-color]="tokens().surface"
                  [style.border-right]="'1px solid ' + tokens().borderColor"
                >
                  <div>
                    <div class="text-[11px] font-mono-tabular mb-4" [style.color]="tokens().accent">PANEL 01 · PORTADA</div>
                    <app-vector-emblem
                      [assetId]="vectorAssetId()"
                      [tokens]="tokens()"
                      [size]="46"
                      [strokeScale]="vectorStrokeScale()"
                    />
                    <h2
                      class="text-2xl font-bold mt-5 mb-3 leading-tight"
                      [style.font-family]="displayFontStack()"
                      [style.letter-spacing]="trackingCss()"
                    >
                      {{ headline() }}
                    </h2>
                    <p class="text-xs leading-relaxed" [style.color]="tokens().mutedText">
                      {{ subheadline() }}
                    </p>
                  </div>
                  <div class="pt-4 text-xs font-semibold" [style.color]="tokens().accent">{{ brandName() }}</div>
                </div>

                <div
                  class="p-7 flex flex-col justify-between"
                  [style.border-right]="'1px solid ' + tokens().borderColor"
                >
                  <div>
                    <div class="text-[11px] font-mono-tabular mb-4" [style.color]="tokens().mutedText">PANEL 02 · METODOLOGÍA</div>
                    <div class="space-y-3">
                      @for (mod of moduleTitles(); track $index) {
                        <div class="p-3" [style.background-color]="tokens().card" [style.border]="'1px solid ' + tokens().borderColor" [style.border-radius.px]="buttonRadius()">
                          <div class="text-[10px] font-mono-tabular" [style.color]="tokens().accent">0{{ $index + 1 }}</div>
                          <div class="text-xs font-semibold mt-0.5">{{ mod }}</div>
                        </div>
                      }
                    </div>
                  </div>
                  <div class="text-[11px]" [style.color]="tokens().mutedText">{{ badge() }}</div>
                </div>

                <div class="p-7 flex flex-col justify-between" [style.background-color]="tokens().surface">
                  <div>
                    <div class="text-[11px] font-mono-tabular mb-4" [style.color]="tokens().mutedText">PANEL 03 · RESULTADOS</div>
                    <div class="space-y-3">
                      @for (metric of product().sampleContent.metrics; track metric.label) {
                        <div class="pb-3" [style.border-bottom]="'1px solid ' + tokens().borderColor">
                          <div class="text-xl font-bold font-mono-tabular" [style.color]="tokens().accent">{{ metric.value }}</div>
                          <div class="text-xs" [style.color]="tokens().mutedText">{{ metric.label }}</div>
                        </div>
                      }
                    </div>
                  </div>
                  <div>
                    <div
                      class="w-full text-center py-2.5 text-xs font-semibold mb-2"
                      [style.background-color]="tokens().accent"
                      [style.color]="accentForeground()"
                      [style.border-radius.px]="buttonRadius()"
                    >
                      {{ ctaPrimary() }}
                    </div>
                    <div class="text-[11px] text-center" [style.color]="tokens().mutedText">{{ author() }}</div>
                  </div>
                </div>
              </div>
            }

            @case ('skincare-label') {
              <!-- Etiqueta Cosmética / Packaging Botánico -->
              <div class="p-8 sm:p-10 flex items-center justify-center min-h-[540px]">
                <div
                  class="w-full max-w-md p-8 text-center space-y-5"
                  [style.background-color]="tokens().surface"
                  [style.border]="'2px solid ' + tokens().borderColor"
                  [style.border-radius.px]="tokens().radiusPx"
                >
                  <div class="flex items-center justify-between text-[10px] font-mono-tabular uppercase tracking-widest" [style.color]="tokens().mutedText">
                    <span>FORM. {{ product().id }}</span>
                    <span>BOTANICAL GRADE</span>
                    <span>50 ML / 1.7 FL.OZ</span>
                  </div>
                  <div class="pt-3 flex justify-center">
                    <app-vector-emblem
                      [assetId]="vectorAssetId()"
                      [tokens]="tokens()"
                      [size]="56"
                      [strokeScale]="vectorStrokeScale()"
                    />
                  </div>
                  <div>
                    <div class="text-xs uppercase tracking-[0.25em] mb-2" [style.color]="tokens().accent">{{ brandName() }}</div>
                    <h2
                      class="text-2xl sm:text-3xl font-bold leading-tight"
                      [style.font-family]="displayFontStack()"
                      [style.letter-spacing]="trackingCss()"
                    >
                      {{ headline() }}
                    </h2>
                    <p class="text-xs mt-3 leading-relaxed" [style.color]="tokens().mutedText">
                      {{ subheadline() }}
                    </p>
                  </div>
                  <div class="grid grid-cols-2 gap-2 pt-4 text-left text-[11px]" [style.border-top]="'1px solid ' + tokens().borderColor">
                    @for (mod of moduleTitles(); track $index) {
                      <div class="truncate">• {{ mod }}</div>
                    }
                  </div>
                  <div class="pt-4 flex items-center justify-between text-[10px] font-mono-tabular" [style.border-top]="'1px solid ' + tokens().borderColor" [style.color]="tokens().mutedText">
                    <span>{{ style().name }}</span>
                    <span>BATCH #AT-{{ product().id }}</span>
                  </div>
                </div>
              </div>
            }

            @case ('business-card') {
              <!-- Tarjeta de Visita + Decal Escaparate -->
              <div class="p-8 sm:p-10 grid grid-cols-1 md:grid-cols-2 gap-6 items-center min-h-[520px]">
                <!-- Anverso -->
                <div
                  class="aspect-[1.75/1] p-7 flex flex-col justify-between"
                  [style.background-color]="tokens().surface"
                  [style.border]="'1px solid ' + tokens().borderColor"
                  [style.border-radius.px]="tokens().radiusPx"
                  [style.box-shadow]="tokens().shadowCss"
                >
                  <div class="flex items-center justify-between">
                    <app-vector-emblem
                      [assetId]="vectorAssetId()"
                      [tokens]="tokens()"
                      [size]="38"
                      [strokeScale]="vectorStrokeScale()"
                    />
                    <span class="text-[10px] font-mono-tabular" [style.color]="tokens().accent">{{ style().code }}</span>
                  </div>
                  <div>
                    <div class="text-xl font-bold" [style.font-family]="displayFontStack()" [style.letter-spacing]="trackingCss()">
                      {{ brandName() }}
                    </div>
                    <div class="text-xs mt-1" [style.color]="tokens().mutedText">{{ badge() }}</div>
                  </div>
                </div>

                <!-- Reverso -->
                <div
                  class="aspect-[1.75/1] p-7 flex flex-col justify-between"
                  [style.background-color]="tokens().accent"
                  [style.color]="accentForeground()"
                  [style.border-radius.px]="tokens().radiusPx"
                >
                  <div class="text-xs font-mono-tabular opacity-80">{{ author() }}</div>
                  <div>
                    <div class="text-sm font-semibold mb-2" [style.font-family]="displayFontStack()">{{ headline() }}</div>
                    <div class="text-xs opacity-85">{{ ctaPrimary() }} · {{ ctaSecondary() }}</div>
                  </div>
                </div>
              </div>
            }

            @case ('menu-calendar') {
              <!-- Menú Board & Calendario Mensual -->
              <div class="p-6 sm:p-8 space-y-5">
                <div class="flex flex-wrap items-center justify-between gap-3 pb-4" [style.border-bottom]="'1px solid ' + tokens().borderColor">
                  <div class="flex items-center gap-3">
                    <app-vector-emblem
                      [assetId]="vectorAssetId()"
                      [tokens]="tokens()"
                      [size]="32"
                      [strokeScale]="vectorStrokeScale()"
                    />
                    <div>
                      <div class="text-[11px] font-mono-tabular" [style.color]="tokens().accent">{{ brandName() }} · PLANIFICACIÓN</div>
                      <h2 class="text-xl font-bold" [style.font-family]="displayFontStack()">{{ headline() }}</h2>
                    </div>
                  </div>
                  <span class="text-xs font-mono-tabular" [style.color]="tokens().mutedText">{{ badge() }}</span>
                </div>

                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                  @for (mod of moduleTitles(); track $index) {
                    <div
                      class="p-4 flex flex-col justify-between min-h-[150px]"
                      [style.background-color]="tokens().card"
                      [style.border]="'1px solid ' + tokens().borderColor"
                      [style.border-radius.px]="tokens().radiusPx"
                    >
                      <div class="flex items-center justify-between text-xs font-mono-tabular">
                        <span [style.color]="tokens().accent">SEM. 0{{ $index + 1 }}</span>
                        <span [style.color]="tokens().mutedText">0{{ $index + 1 }}/04</span>
                      </div>
                      <div class="text-sm font-semibold my-2" [style.font-family]="displayFontStack()">{{ mod }}</div>
                      <div class="text-[11px]" [style.color]="tokens().mutedText">{{ deliverableAt($index) }}</div>
                    </div>
                  }
                </div>
              </div>
            }
          }
        }
      }
    </div>
  `,
})
export class LivePreview {
  readonly product = input.required<InfoproductTemplate>();
  readonly style = input.required<VisualStyle>();
  readonly tokens = input.required<VisualStyleTokens>();
  readonly format = input.required<LiveTemplateArchetype>();
  readonly marketingSubFormat = input<MarketingSubFormat>('poster-bundle');
  readonly viewport = input<'desktop' | 'tablet' | 'mobile'>('desktop');

  readonly textEffect = input<TextEffectPreset>('none');
  readonly textTracking = input<number>(-0.02);
  readonly vectorAssetId = input<string>('vec-atelier-crest');
  readonly vectorStrokeScale = input<number>(1);

  readonly brandName = input.required<string>();
  readonly badge = input.required<string>();
  readonly headline = input.required<string>();
  readonly subheadline = input.required<string>();
  readonly ctaPrimary = input.required<string>();
  readonly ctaSecondary = input.required<string>();
  readonly author = input.required<string>();
  readonly moduleTitles = input.required<string[]>();

  readonly displayFontStack = computed(
    () => `'${this.tokens().displayFont}', 'Plus Jakarta Sans', sans-serif`
  );
  readonly bodyFontStack = computed(
    () => `'${this.tokens().bodyFont}', 'DM Sans', sans-serif`
  );

  readonly buttonRadius = computed(() => Math.min(this.tokens().radiusPx, 10));

  readonly trackingCss = computed(() => `${this.textTracking()}em`);
  readonly archLetterSpacing = computed(() => `${Math.max(0, this.textTracking() * 16 + 1)}px`);

  readonly shortHeadline = computed(() => {
    const text = this.brandName().toUpperCase();
    return text.length > 26 ? text.slice(0, 26) : text;
  });

  readonly headlineColor = computed(() => {
    const eff = this.textEffect();
    if (eff === 'outline' || eff === 'metallic') return 'transparent';
    return this.tokens().text;
  });

  readonly headlineShadow = computed(() => {
    const eff = this.textEffect();
    const t = this.tokens();
    if (eff === 'shadow-3d') {
      return `2px 2px 0 ${t.accent}, 4px 4px 0 ${t.accentSecondary}, 6px 6px 14px rgba(0,0,0,0.35)`;
    }
    if (eff === 'outline') {
      return `3px 3px 0 ${t.accent}`;
    }
    if (eff === 'double-layer') {
      return `-2px -2px 0 ${t.accent}, 3px 3px 0 ${t.accentSecondary}`;
    }
    return 'none';
  });

  readonly headlineStroke = computed(() => {
    return this.textEffect() === 'outline' ? `1.5px ${this.tokens().text}` : null;
  });

  readonly headlineGradient = computed(() => {
    if (this.textEffect() !== 'metallic') return null;
    const t = this.tokens();
    return `linear-gradient(135deg, ${t.text} 0%, ${t.accent} 45%, #ffffff 55%, ${t.accentSecondary} 100%)`;
  });

  readonly accentForeground = computed(() => {
    const hex = this.tokens().accent.replace('#', '');
    if (hex.length !== 6) return '#FFFFFF';
    const r = parseInt(hex.slice(0, 2), 16) / 255;
    const g = parseInt(hex.slice(2, 4), 16) / 255;
    const b = parseInt(hex.slice(4, 6), 16) / 255;
    const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    return lum > 0.52 ? '#0B0D11' : '#FFFFFF';
  });

  readonly paletteSwatches = computed(() => [
    { label: 'Fondo', hex: this.tokens().bg },
    { label: 'Superficie', hex: this.tokens().card },
    { label: 'Acento 1', hex: this.tokens().accent },
    { label: 'Acento 2', hex: this.tokens().accentSecondary },
  ]);

  deliverableAt(index: number): string {
    const list = this.product().sampleContent.deliverables;
    if (!list.length) return 'Plantilla modular lista para editar.';
    return list[index % list.length];
  }
}
