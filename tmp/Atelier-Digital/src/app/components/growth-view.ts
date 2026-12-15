import { isPlatformBrowser } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  effect,
  inject,
  PLATFORM_ID,
  signal,
} from '@angular/core';
import { FormControl, FormGroup, ReactiveFormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import {
  CampaignZoneType,
  GrowthRange,
  GrowthSubTab,
  GrowthTrafficQuality,
  SdkPlatformId,
} from '../models/studio.models';
import { GrowthService } from '../services/growth-service';
import { StudioState } from '../services/studio-state';

@Component({
  selector: 'app-growth-view',
  imports: [ReactiveFormsModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="max-w-[1440px] mx-auto px-4 sm:px-8 py-8 space-y-6">
      <!-- Cabecera Operativa -->
      <div class="flex flex-col xl:flex-row xl:items-end justify-between gap-4 pb-6 border-b border-white/8">
        <div>
          <div class="flex flex-wrap items-center gap-2 text-xs text-[#9198A8] mb-1.5">
            <span class="font-mono-tabular text-[#8D99F3]">{{ state.activeSiteId() }}</span>
            <span aria-hidden="true">·</span>
            <span>{{ state.activeProduct().title }}</span>
            <span aria-hidden="true">·</span>
            <span>{{ state.activeStyle().name }}</span>
          </div>
          <h1 class="text-2xl sm:text-3xl font-bold text-white">
            Estudio Growth, Analítica First-Party e Integraciones
          </h1>
          <p class="text-sm text-[#9198A8] mt-1 max-w-3xl">
            Instrumenta cualquier infoproducto con seguimiento propio sin muestreo, filtro de bots, embudos de conversión, enlaces UTM con QR, campañas segmentadas y SDKs multiplataforma.
          </p>
        </div>

        <div class="flex flex-wrap items-center gap-2 shrink-0">
          <button
            type="button"
            (click)="onSimulateJourney()"
            [disabled]="growth.simulatingJourney()"
            class="px-3.5 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] disabled:opacity-50 text-white flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
          >
            <mat-icon class="!text-sm !w-4 !h-4">bolt</mat-icon>
            <span>{{ growth.simulatingJourney() ? 'Enviando eventos...' : 'Disparar recorrido de prueba' }}</span>
          </button>
          <button
            type="button"
            (click)="growth.loadReport(state.activeSiteId())"
            class="px-3 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
          >
            <mat-icon class="!text-sm !w-4 !h-4">refresh</mat-icon>
            <span>Actualizar</span>
          </button>
          <button
            type="button"
            (click)="onResetEvents()"
            class="px-3 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#9198A8] hover:text-white hover:bg-white/6 flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
          >
            <mat-icon class="!text-sm !w-4 !h-4">delete_outline</mat-icon>
            <span>Reiniciar</span>
          </button>
        </div>
      </div>

      <!-- Barra de Módulos Growth -->
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="flex items-center gap-1 p-1 bg-[#11141B] border border-white/8 rounded-lg overflow-x-auto max-w-full">
          @for (tab of subTabs; track tab.id) {
            <button
              type="button"
              (click)="activeTab.set(tab.id)"
              class="px-3.5 py-2 text-xs font-medium rounded-md flex items-center gap-1.5 whitespace-nowrap shrink-0 transition-colors"
              [class.bg-[#5E6AD2]]="activeTab() === tab.id"
              [class.text-white]="activeTab() === tab.id"
              [class.text-[#9198A8]]="activeTab() !== tab.id"
              [class.hover:text-white]="activeTab() !== tab.id"
            >
              <mat-icon class="!text-sm !w-4 !h-4">{{ tab.icon }}</mat-icon>
              <span>{{ tab.label }}</span>
            </button>
          }
        </div>

        <button
          type="button"
          (click)="state.setView('studio')"
          class="text-xs text-[#8D99F3] hover:text-white flex items-center gap-1 whitespace-nowrap shrink-0 transition-colors"
        >
          <mat-icon class="!text-sm !w-4 !h-4">arrow_back</mat-icon>
          <span>Volver al Estudio Visual</span>
        </button>
      </div>

      <!-- ══════════════════════════════════════════════════════════════════ -->
      <!-- MÓDULO 1: ANALÍTICA FIRST-PARTY, BOTS Y DIAGNÓSTICO WEBMASTER       -->
      <!-- ══════════════════════════════════════════════════════════════════ -->
      @if (activeTab() === 'analytics') {
        <section class="space-y-6">
          <!-- Filtros de calidad, rango y probador rápido -->
          <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-3 p-4 rounded-xl bg-[#11141B] border border-white/8">
            <div class="flex flex-wrap items-center gap-2">
              <div class="flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg">
                @for (q of qualityOptions; track q.id) {
                  <button
                    type="button"
                    (click)="onChangeQuality(q.id)"
                    class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap transition-colors"
                    [class.bg-[#1E2330]]="growth.qualityFilter() === q.id"
                    [class.text-white]="growth.qualityFilter() === q.id"
                    [class.text-[#9198A8]]="growth.qualityFilter() !== q.id"
                  >
                    {{ q.label }}
                  </button>
                }
              </div>

              <div class="flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg">
                @for (r of rangeOptions; track r.id) {
                  <button
                    type="button"
                    (click)="onChangeRange(r.id)"
                    class="px-2.5 py-1.5 text-xs font-mono-tabular rounded-md whitespace-nowrap transition-colors"
                    [class.bg-[#1E2330]]="growth.rangeFilter() === r.id"
                    [class.text-white]="growth.rangeFilter() === r.id"
                    [class.text-[#9198A8]]="growth.rangeFilter() !== r.id"
                  >
                    {{ r.label }}
                  </button>
                }
              </div>
            </div>

            <!-- Disparador manual de eventos individuales -->
            <div class="flex flex-wrap items-center gap-1.5">
              <span class="text-xs text-[#9198A8] mr-1">Probar evento:</span>
              <button
                type="button"
                (click)="fireQuickEvent('page_view')"
                class="px-2.5 py-1.5 text-xs rounded-md border border-white/10 text-[#CBD5E1] hover:bg-white/6 whitespace-nowrap"
              >
                Vista
              </button>
              <button
                type="button"
                (click)="fireQuickEvent('lead_download')"
                class="px-2.5 py-1.5 text-xs rounded-md border border-white/10 text-[#CBD5E1] hover:bg-white/6 whitespace-nowrap"
              >
                Descarga
              </button>
              <button
                type="button"
                (click)="fireQuickEvent('purchase')"
                class="px-2.5 py-1.5 text-xs rounded-md border border-[#16A34A]/40 text-[#86EFAC] hover:bg-[#16A34A]/15 whitespace-nowrap"
              >
                Compra
              </button>
              <button
                type="button"
                (click)="fireBotSample()"
                class="px-2.5 py-1.5 text-xs rounded-md border border-[#D97706]/40 text-[#FCD34D] hover:bg-[#D97706]/15 whitespace-nowrap"
              >
                Bot Scraper
              </button>
              <button
                type="button"
                (click)="fireWebmasterErrorSample()"
                class="px-2.5 py-1.5 text-xs rounded-md border border-[#DC2626]/40 text-[#FCA5A5] hover:bg-[#DC2626]/15 whitespace-nowrap"
              >
                Error 404
              </button>
            </div>
          </div>

          @if (growth.reportError()) {
            <div class="p-4 rounded-xl bg-[#DC2626]/10 border border-[#DC2626]/30 text-xs text-[#FCA5A5]">
              {{ growth.reportError() }}
            </div>
          }

          @if (growth.reportLoading() && !growth.report()) {
            <div class="grid grid-cols-2 md:grid-cols-5 gap-3">
              @for (sk of [1, 2, 3, 4, 5]; track sk) {
                <div class="h-24 rounded-xl bg-[#11141B] border border-white/8 animate-pulse"></div>
              }
            </div>
          } @else if (!growth.report() || (growth.report()!.humanEvents === 0 && growth.report()!.botEvents === 0)) {
            <div class="p-10 rounded-xl bg-[#11141B] border border-white/8 text-center space-y-4">
              <div class="w-12 h-12 rounded-xl bg-[#5E6AD2]/15 text-[#8D99F3] flex items-center justify-center mx-auto">
                <mat-icon>analytics</mat-icon>
              </div>
              <div class="max-w-lg mx-auto space-y-1.5">
                <h2 class="text-base font-semibold text-white">
                  Colector listo para recibir eventos de {{ state.activeSiteId() }}
                </h2>
                <p class="text-xs text-[#9198A8] leading-relaxed">
                  Aún no hay eventos registrados para este proyecto. Puedes exportar el HTML instrumentado, copiar el script desde SDKs o disparar ahora un recorrido de prueba real al backend.
                </p>
              </div>
              <button
                type="button"
                (click)="onSimulateJourney()"
                class="px-4 py-2.5 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white inline-flex items-center gap-1.5"
              >
                <mat-icon class="!text-sm !w-4 !h-4">bolt</mat-icon>
                <span>Disparar recorrido de prueba real</span>
              </button>
            </div>
          } @else if (growth.report(); as rep) {
            <!-- KPIs Tabulares -->
            <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-3">
              <div class="p-4 rounded-xl bg-[#11141B] border border-white/8">
                <div class="text-xs text-[#9198A8]">Eventos en vista</div>
                <div class="text-2xl font-bold font-mono-tabular text-white mt-1">{{ rep.totalEvents }}</div>
                <div class="text-[11px] text-[#9198A8] mt-1">Sin muestreo (100%)</div>
              </div>
              <div class="p-4 rounded-xl bg-[#11141B] border border-white/8">
                <div class="text-xs text-[#9198A8]">Tráfico Humano</div>
                <div class="text-2xl font-bold font-mono-tabular text-[#4ADE80] mt-1">{{ rep.humanEvents }}</div>
                <div class="text-[11px] text-[#86EFAC] mt-1">Verificado</div>
              </div>
              <div class="p-4 rounded-xl bg-[#11141B] border border-white/8">
                <div class="text-xs text-[#9198A8]">Bots Filtrados</div>
                <div class="text-2xl font-bold font-mono-tabular text-[#FBBF24] mt-1">{{ rep.botEvents }}</div>
                <div class="text-[11px] text-[#FCD34D] mt-1">Scrapers / Crawlers</div>
              </div>
              <div class="p-4 rounded-xl bg-[#11141B] border border-white/8">
                <div class="text-xs text-[#9198A8]">Tasa de Conversión</div>
                <div class="text-2xl font-bold font-mono-tabular text-white mt-1">{{ rep.conversionRatePct }}%</div>
                <div class="text-[11px] text-[#9198A8] mt-1">Vista a Compra</div>
              </div>
              <div class="p-4 rounded-xl bg-[#11141B] border border-white/8">
                <div class="text-xs text-[#9198A8]">Alertas Webmaster</div>
                <div class="text-2xl font-bold font-mono-tabular text-[#F87171] mt-1">{{ rep.webmasterIssues.length }}</div>
                <div class="text-[11px] text-[#FCA5A5] mt-1">HTTP 4xx/5xx y JS</div>
              </div>
            </div>

            <!-- Desglose por Canales y Dispositivos / Bots -->
            <div class="grid grid-cols-1 lg:grid-cols-3 gap-4">
              <div class="p-5 rounded-xl bg-[#11141B] border border-white/8 space-y-3">
                <h3 class="text-sm font-semibold text-white">Canales de Adquisición</h3>
                @for (ch of rep.channels; track ch.name) {
                  <div class="space-y-1">
                    <div class="flex items-center justify-between text-xs">
                      <span class="text-[#E6E8EE]">{{ ch.name }}</span>
                      <span class="font-mono-tabular text-[#9198A8]">{{ ch.count }} ({{ ch.sharePct }}%)</span>
                    </div>
                    <div class="h-1.5 rounded-full bg-[#0B0D11] overflow-hidden">
                      <div class="h-full bg-[#5E6AD2]" [style.width.%]="ch.sharePct"></div>
                    </div>
                  </div>
                } @empty {
                  <p class="text-xs text-[#9198A8]">Sin datos de canales para este filtro.</p>
                }
              </div>

              <div class="p-5 rounded-xl bg-[#11141B] border border-white/8 space-y-3">
                <h3 class="text-sm font-semibold text-white">Dispositivos y Entorno</h3>
                @for (dv of rep.devices; track dv.name) {
                  <div class="space-y-1">
                    <div class="flex items-center justify-between text-xs">
                      <span class="text-[#E6E8EE] capitalize">{{ dv.name }}</span>
                      <span class="font-mono-tabular text-[#9198A8]">{{ dv.count }} ({{ dv.sharePct }}%)</span>
                    </div>
                    <div class="h-1.5 rounded-full bg-[#0B0D11] overflow-hidden">
                      <div class="h-full bg-[#22D3EE]" [style.width.%]="dv.sharePct"></div>
                    </div>
                  </div>
                } @empty {
                  <p class="text-xs text-[#9198A8]">Sin datos de dispositivos.</p>
                }
              </div>

              <div class="p-5 rounded-xl bg-[#11141B] border border-white/8 space-y-3">
                <h3 class="text-sm font-semibold text-white">Clasificación de Tráfico Bot</h3>
                @for (bt of rep.botCategories; track bt.name) {
                  <div class="space-y-1">
                    <div class="flex items-center justify-between text-xs">
                      <span class="text-[#FCD34D]">{{ bt.name }}</span>
                      <span class="font-mono-tabular text-[#9198A8]">{{ bt.count }} ({{ bt.sharePct }}%)</span>
                    </div>
                    <div class="h-1.5 rounded-full bg-[#0B0D11] overflow-hidden">
                      <div class="h-full bg-[#D97706]" [style.width.%]="bt.sharePct"></div>
                    </div>
                  </div>
                } @empty {
                  <p class="text-xs text-[#9198A8]">No se ha detectado tráfico automatizado.</p>
                }
              </div>
            </div>

            <!-- Tabla UTM + Diagnóstico Webmaster -->
            <div class="grid grid-cols-1 xl:grid-cols-2 gap-4">
              <div class="rounded-xl bg-[#11141B] border border-white/8 overflow-hidden">
                <div class="px-5 py-3.5 border-b border-white/8 flex items-center justify-between">
                  <h3 class="text-sm font-semibold text-white">Rendimiento de Campañas UTM</h3>
                  <span class="text-xs font-mono-tabular text-[#9198A8]">{{ rep.utmTable.length }} campañas</span>
                </div>
                <div class="overflow-x-auto">
                  <table class="w-full text-left text-xs">
                    <thead class="bg-[#0B0D11] text-[#9198A8] border-b border-white/8">
                      <tr>
                        <th class="px-4 py-2.5 font-medium">Source / Medium</th>
                        <th class="px-4 py-2.5 font-medium">Campaña</th>
                        <th class="px-4 py-2.5 font-medium text-right">Eventos</th>
                        <th class="px-4 py-2.5 font-medium text-right">Conv.</th>
                      </tr>
                    </thead>
                    <tbody class="divide-y divide-white/6">
                      @for (row of rep.utmTable; track row.source + row.campaign) {
                        <tr class="hover:bg-white/2">
                          <td class="px-4 py-2.5 font-mono-tabular text-white">{{ row.source }} / {{ row.medium }}</td>
                          <td class="px-4 py-2.5 text-[#CBD5E1]">{{ row.campaign }}</td>
                          <td class="px-4 py-2.5 text-right font-mono-tabular text-[#CBD5E1]">{{ row.hits }}</td>
                          <td class="px-4 py-2.5 text-right font-mono-tabular text-[#4ADE80]">{{ row.conversionPct }}%</td>
                        </tr>
                      } @empty {
                        <tr>
                          <td colspan="4" class="px-4 py-6 text-center text-[#9198A8]">
                            Aún no hay visitas con parámetros UTM registrados.
                          </td>
                        </tr>
                      }
                    </tbody>
                  </table>
                </div>
              </div>

              <div class="rounded-xl bg-[#11141B] border border-white/8 overflow-hidden">
                <div class="px-5 py-3.5 border-b border-white/8 flex items-center justify-between">
                  <h3 class="text-sm font-semibold text-white">Monitor Webmaster (404 / 500 / Errores JS)</h3>
                  <span class="text-xs font-mono-tabular text-[#9198A8]">{{ rep.webmasterIssues.length }} incidencias</span>
                </div>
                <div class="divide-y divide-white/6 max-h-64 overflow-y-auto">
                  @for (issue of rep.webmasterIssues; track issue.id) {
                    <div class="px-5 py-3 flex items-start justify-between gap-3 text-xs">
                      <div class="min-w-0">
                        <div class="font-mono-tabular text-[#FCA5A5]">
                          HTTP {{ issue.statusCode }} · {{ issue.path }}
                        </div>
                        <div class="text-[#CBD5E1] mt-0.5">{{ issue.message }}</div>
                      </div>
                      <span class="font-mono-tabular text-[11px] text-[#9198A8] shrink-0">
                        {{ issue.device }}
                      </span>
                    </div>
                  } @empty {
                    <div class="px-5 py-6 text-center text-xs text-[#9198A8]">
                      Sin errores 404, 500 ni fallos JavaScript detectados.
                    </div>
                  }
                </div>
              </div>
            </div>
          }
        </section>
      }

      <!-- ══════════════════════════════════════════════════════════════════ -->
      <!-- MÓDULO 2: CONSTRUCTOR DE EMBUDOS DE CONVERSIÓN Y CALCULADORA ROI   -->
      <!-- ══════════════════════════════════════════════════════════════════ -->
      @if (activeTab() === 'funnels') {
        <section class="grid grid-cols-1 lg:grid-cols-[380px_1fr] gap-6">
          <!-- Editor de etapas del embudo -->
          <div class="p-5 rounded-xl bg-[#11141B] border border-white/8 space-y-5">
            <div>
              <h2 class="text-base font-semibold text-white">Etapas del Embudo</h2>
              <p class="text-xs text-[#9198A8] mt-0.5">
                Define cada paso de conversión y vincúlalo al nombre de evento enviado por tu landing o app.
              </p>
            </div>

            <div class="space-y-2">
              @for (st of growth.funnelStages(); track st.id; let idx = $index) {
                <div class="p-3 rounded-lg bg-[#0B0D11] border border-white/8 flex items-center justify-between gap-2">
                  <div class="min-w-0">
                    <div class="text-xs font-semibold text-white truncate">
                      0{{ idx + 1 }}. {{ st.label }}
                    </div>
                    <div class="text-[11px] font-mono-tabular text-[#8D99F3]">
                      {{ st.eventName }} · Meta {{ st.benchmarkPct }}%
                    </div>
                  </div>
                  <div class="flex items-center gap-1 shrink-0">
                    <button
                      type="button"
                      (click)="growth.moveFunnelStage(idx, -1)"
                      [disabled]="idx === 0"
                      class="p-1.5 rounded text-[#9198A8] hover:text-white disabled:opacity-30"
                      aria-label="Subir etapa"
                    >
                      <mat-icon class="!text-sm !w-4 !h-4">arrow_upward</mat-icon>
                    </button>
                    <button
                      type="button"
                      (click)="growth.moveFunnelStage(idx, 1)"
                      [disabled]="idx === growth.funnelStages().length - 1"
                      class="p-1.5 rounded text-[#9198A8] hover:text-white disabled:opacity-30"
                      aria-label="Bajar etapa"
                    >
                      <mat-icon class="!text-sm !w-4 !h-4">arrow_downward</mat-icon>
                    </button>
                    <button
                      type="button"
                      (click)="growth.removeFunnelStage(st.id)"
                      [disabled]="growth.funnelStages().length <= 2"
                      class="p-1.5 rounded text-[#9198A8] hover:text-[#FCA5A5] disabled:opacity-30"
                      aria-label="Eliminar etapa"
                    >
                      <mat-icon class="!text-sm !w-4 !h-4">close</mat-icon>
                    </button>
                  </div>
                </div>
              }
            </div>

            <form [formGroup]="stageForm" (ngSubmit)="onAddFunnelStage()" class="pt-4 border-t border-white/8 space-y-3">
              <div class="text-xs font-semibold text-white">Añadir paso personalizado</div>
              <div>
                <label for="funnel-label" class="block text-[11px] text-[#9198A8] mb-1">Nombre visible</label>
                <input
                  id="funnel-label"
                  type="text"
                  formControlName="label"
                  placeholder="Ej. Upsell Plantilla Pro"
                  class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white"
                />
              </div>
              <div class="grid grid-cols-2 gap-2">
                <div>
                  <label for="funnel-event" class="block text-[11px] text-[#9198A8] mb-1">Evento técnico</label>
                  <input
                    id="funnel-event"
                    type="text"
                    formControlName="eventName"
                    placeholder="upsell_click"
                    class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white"
                  />
                </div>
                <div>
                  <label for="funnel-bench" class="block text-[11px] text-[#9198A8] mb-1">Meta (%)</label>
                  <input
                    id="funnel-bench"
                    type="number"
                    min="1"
                    max="100"
                    formControlName="benchmarkPct"
                    class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white"
                  />
                </div>
              </div>
              <button
                type="submit"
                class="w-full py-2 px-4 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white"
              >
                Agregar Etapa al Embudo
              </button>
            </form>
          </div>

          <!-- Cascada del Embudo + Detector de Cuellos de Botella -->
          <div class="p-6 rounded-xl bg-[#11141B] border border-white/8 space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-4 border-b border-white/8">
              <div>
                <h2 class="text-base font-semibold text-white">Cascada de Conversión y Cuellos de Botella</h2>
                <p class="text-xs text-[#9198A8] mt-0.5">
                  Ticket de referencia: <span class="font-mono-tabular text-white">€{{ state.activeProduct().priceEur }}</span> ({{ state.activeProduct().title }})
                </p>
              </div>
              <div class="flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg">
                <button
                  type="button"
                  (click)="funnelMode.set('live')"
                  class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap"
                  [class.bg-[#5E6AD2]]="funnelMode() === 'live'"
                  [class.text-white]="funnelMode() === 'live'"
                  [class.text-[#9198A8]]="funnelMode() !== 'live'"
                >
                  Datos Reales
                </button>
                <button
                  type="button"
                  (click)="funnelMode.set('projected')"
                  class="px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap"
                  [class.bg-[#5E6AD2]]="funnelMode() === 'projected'"
                  [class.text-white]="funnelMode() === 'projected'"
                  [class.text-[#9198A8]]="funnelMode() !== 'projected'"
                >
                  Proyector ROI
                </button>
              </div>
            </div>

            @if (funnelMode() === 'projected') {
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 p-4 rounded-lg bg-[#0B0D11] border border-white/8">
                <div>
                  <div class="flex justify-between text-xs text-[#9198A8] mb-1">
                    <label for="sim-traffic">Tráfico mensual proyectado</label>
                    <span class="font-mono-tabular text-white">{{ projectedVisits() }} visitas</span>
                  </div>
                  <input
                    id="sim-traffic"
                    type="range"
                    min="200"
                    max="25000"
                    step="200"
                    [value]="projectedVisits()"
                    (input)="onProjectedVisitsChange($event)"
                    class="w-full accent-[#5E6AD2]"
                  />
                </div>
                <div class="flex items-center justify-between sm:justify-end gap-6">
                  <div>
                    <div class="text-[11px] text-[#9198A8]">Ingreso proyectado/mes</div>
                    <div class="text-xl font-bold font-mono-tabular text-[#4ADE80]">
                      €{{ projectedRevenue().toLocaleString('es-ES') }}
                    </div>
                  </div>
                </div>
              </div>
            }

            <div class="space-y-3">
              @for (row of computedFunnelRows(); track row.id; let idx = $index) {
                <div class="p-4 rounded-lg bg-[#0B0D11] border border-white/8 space-y-2">
                  <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex items-center gap-2">
                      <span class="font-mono-tabular text-xs text-[#8D99F3]">0{{ idx + 1 }}</span>
                      <span class="text-sm font-semibold text-white">{{ row.label }}</span>
                      <span class="text-xs font-mono-tabular text-[#9198A8]">({{ row.eventName }})</span>
                    </div>
                    <div class="flex items-center gap-4 text-xs font-mono-tabular">
                      <span class="text-white font-semibold">{{ row.count }} usuarios</span>
                      <span class="text-[#8D99F3]">{{ row.stepRatePct }}% acumulado</span>
                      @if (row.dropPct > 0) {
                        <span class="text-[#FCA5A5]">-{{ row.dropPct }}% fuga</span>
                      }
                    </div>
                  </div>
                  <div class="h-2.5 rounded-full bg-[#161A23] overflow-hidden">
                    <div
                      class="h-full transition-all duration-300"
                      [class.bg-[#5E6AD2]]="!row.isBottleneck"
                      [class.bg-[#D97706]]="row.isBottleneck"
                      [style.width.%]="row.stepRatePct"
                    ></div>
                  </div>
                  @if (row.isBottleneck) {
                    <div class="text-xs text-[#FCD34D]">
                      Cuello de botella principal detectado en esta transición. Mejorar un 5% esta etapa aporta ~€{{ bottleneckGainEur() }} adicionales por ciclo.
                    </div>
                  }
                </div>
              }
            </div>
          </div>
        </section>
      }

      <!-- ══════════════════════════════════════════════════════════════════ -->
      <!-- MÓDULO 3: CONSTRUCTOR MAESTRO DE ENLACES UTM Y QR SVG               -->
      <!-- ══════════════════════════════════════════════════════════════════ -->
      @if (activeTab() === 'utm') {
        <section class="grid grid-cols-1 xl:grid-cols-[1.1fr_0.9fr] gap-6">
          <div class="p-6 rounded-xl bg-[#11141B] border border-white/8 space-y-5">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <div>
                <h2 class="text-base font-semibold text-white">Constructor de Enlaces UTM</h2>
                <p class="text-xs text-[#9198A8] mt-0.5">
                  Etiqueta cada canal de difusión para medir exactamente qué fuente genera ventas reales.
                </p>
              </div>
              <div class="flex flex-wrap gap-1.5">
                @for (pre of utmPresets; track pre.label) {
                  <button
                    type="button"
                    (click)="applyUtmPreset(pre)"
                    class="px-2.5 py-1 text-xs rounded-md border border-white/10 text-[#CBD5E1] hover:bg-white/6 whitespace-nowrap"
                  >
                    {{ pre.label }}
                  </button>
                }
              </div>
            </div>

            <form [formGroup]="utmForm" (ngSubmit)="onSaveUtmLink()" class="space-y-3">
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                <div>
                  <label for="utm-label" class="block text-xs text-[#9198A8] mb-1">Nombre interno del enlace</label>
                  <input id="utm-label" type="text" formControlName="label" class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
                <div>
                  <label for="utm-base" class="block text-xs text-[#9198A8] mb-1">URL de destino</label>
                  <input id="utm-base" type="text" formControlName="baseUrl" class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                <div>
                  <label for="utm-src" class="block text-xs text-[#9198A8] mb-1">utm_source</label>
                  <input id="utm-src" type="text" formControlName="utmSource" class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
                <div>
                  <label for="utm-med" class="block text-xs text-[#9198A8] mb-1">utm_medium</label>
                  <input id="utm-med" type="text" formControlName="utmMedium" class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
                <div>
                  <label for="utm-camp" class="block text-xs text-[#9198A8] mb-1">utm_campaign</label>
                  <input id="utm-camp" type="text" formControlName="utmCampaign" class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                <div>
                  <label for="utm-cont" class="block text-xs text-[#9198A8] mb-1">utm_content (opcional)</label>
                  <input id="utm-cont" type="text" formControlName="utmContent" class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
                <div>
                  <label for="utm-term" class="block text-xs text-[#9198A8] mb-1">utm_term (opcional)</label>
                  <input id="utm-term" type="text" formControlName="utmTerm" class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
              </div>

              <div class="p-3.5 rounded-lg bg-[#0B0D11] border border-white/8 space-y-2">
                <div class="text-[11px] text-[#9198A8]">URL Final Generada</div>
                <div class="text-xs font-mono-tabular text-[#8D99F3] break-all">{{ liveUtmPreviewUrl() }}</div>
              </div>

              <div class="flex flex-wrap items-center gap-2 pt-1">
                <button
                  type="submit"
                  class="px-4 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white"
                >
                  Guardar en Campañas
                </button>
                <button
                  type="button"
                  (click)="copyText(liveUtmPreviewUrl(), 'URL UTM copiada')"
                  class="px-3.5 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">content_copy</mat-icon>
                  <span>Copiar URL</span>
                </button>
              </div>
            </form>
          </div>

          <!-- Código QR + Tabla de Campañas Guardadas -->
          <div class="space-y-4">
            <div class="p-5 rounded-xl bg-[#11141B] border border-white/8 flex flex-col sm:flex-row items-center gap-5">
              <div class="p-2.5 rounded-lg bg-white shrink-0">
                <svg
                  width="136"
                  height="136"
                  [attr.viewBox]="'0 0 ' + liveQrMatrix().total + ' ' + liveQrMatrix().total"
                  shape-rendering="crispEdges"
                  aria-label="Código QR de la URL UTM activa"
                >
                  <rect
                    x="0"
                    y="0"
                    [attr.width]="liveQrMatrix().total"
                    [attr.height]="liveQrMatrix().total"
                    fill="#FFFFFF"
                  />
                  @for (cell of liveQrMatrix().cells; track cell.key) {
                    <rect [attr.x]="cell.x" [attr.y]="cell.y" width="1" height="1" fill="#0B0D11" />
                  }
                </svg>
              </div>
              <div class="space-y-2.5 flex-1">
                <h3 class="text-sm font-semibold text-white">Código QR Vectorial Escaneable</h3>
                <p class="text-xs text-[#9198A8] leading-relaxed">
                  Úsalo en material impreso, tarjetas, workbooks PDF o presentaciones para atribuir escaneos físicos directamente a esta campaña UTM.
                </p>
                <button
                  type="button"
                  (click)="downloadQrSvg()"
                  class="px-3.5 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 inline-flex items-center gap-1.5"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">qr_code_2</mat-icon>
                  <span>Descargar QR SVG</span>
                </button>
              </div>
            </div>

            <div class="rounded-xl bg-[#11141B] border border-white/8 overflow-hidden">
              <div class="px-5 py-3.5 border-b border-white/8 flex items-center justify-between gap-2">
                <h3 class="text-sm font-semibold text-white">Biblioteca UTM ({{ growth.utmLinks().length }})</h3>
                <button
                  type="button"
                  (click)="downloadUtmCsv()"
                  class="px-3 py-1.5 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">download</mat-icon>
                  <span>Exportar CSV</span>
                </button>
              </div>
              <div class="divide-y divide-white/6 max-h-[300px] overflow-y-auto">
                @for (item of growth.utmLinks(); track item.id) {
                  <div class="px-5 py-3 flex items-start justify-between gap-3">
                    <div class="min-w-0">
                      <div class="text-xs font-semibold text-white">{{ item.label }}</div>
                      <div class="text-[11px] font-mono-tabular text-[#8D99F3] truncate">{{ item.fullUrl }}</div>
                      <div class="text-[11px] text-[#9198A8] mt-0.5">
                        {{ item.utmSource }} · {{ item.utmMedium }} · {{ item.utmCampaign }}
                      </div>
                    </div>
                    <div class="flex items-center gap-1 shrink-0">
                      <button
                        type="button"
                        (click)="copyText(item.fullUrl, 'Enlace UTM copiado')"
                        class="p-1.5 rounded text-[#9198A8] hover:text-white"
                        aria-label="Copiar enlace UTM"
                      >
                        <mat-icon class="!text-sm !w-4 !h-4">content_copy</mat-icon>
                      </button>
                      <button
                        type="button"
                        (click)="growth.deleteUtmLink(item.id)"
                        class="p-1.5 rounded text-[#9198A8] hover:text-[#FCA5A5]"
                        aria-label="Eliminar enlace UTM"
                      >
                        <mat-icon class="!text-sm !w-4 !h-4">delete_outline</mat-icon>
                      </button>
                    </div>
                  </div>
                } @empty {
                  <div class="px-5 py-6 text-center text-xs text-[#9198A8]">
                    No hay enlaces UTM guardados todavía.
                  </div>
                }
              </div>
            </div>
          </div>
        </section>
      }

      <!-- ══════════════════════════════════════════════════════════════════ -->
      <!-- MÓDULO 4: ESTUDIO DE CAMPAÑAS, ROTACIÓN A/B Y SEGMENTACIÓN VISUAL  -->
      <!-- ══════════════════════════════════════════════════════════════════ -->
      @if (activeTab() === 'campaigns') {
        <section class="grid grid-cols-1 xl:grid-cols-[440px_1fr] gap-6">
          <form [formGroup]="campaignForm" class="p-5 rounded-xl bg-[#11141B] border border-white/8 space-y-4">
            <div>
              <h2 class="text-base font-semibold text-white">Configuración de Zona Promocional</h2>
              <p class="text-xs text-[#9198A8] mt-0.5">
                Hereda automáticamente la paleta y tipografía del estilo {{ state.activeStyle().name }}.
              </p>
            </div>

            <div class="grid grid-cols-3 gap-1.5">
              @for (zt of zoneTypes; track zt.id) {
                <button
                  type="button"
                  (click)="onSelectZoneType(zt.id)"
                  class="py-2 px-2.5 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap"
                  [class.bg-[#5E6AD2]/20]="campaignForm.controls.zoneType.value === zt.id"
                  [class.border-[#5E6AD2]]="campaignForm.controls.zoneType.value === zt.id"
                  [class.text-white]="campaignForm.controls.zoneType.value === zt.id"
                  [class.border-white/10]="campaignForm.controls.zoneType.value !== zt.id"
                  [class.text-[#9198A8]]="campaignForm.controls.zoneType.value !== zt.id"
                >
                  {{ zt.label }}
                </button>
              }
            </div>

            <div class="grid grid-cols-2 gap-3">
              <div>
                <label for="cmp-badge" class="block text-xs text-[#9198A8] mb-1">Etiqueta superior</label>
                <input id="cmp-badge" type="text" formControlName="badgeText" class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
              </div>
              <div>
                <label for="cmp-url" class="block text-xs text-[#9198A8] mb-1">URL de destino</label>
                <input id="cmp-url" type="text" formControlName="destinationUrl" class="w-full px-3 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
              </div>
            </div>

            <div>
              <label for="cmp-head" class="block text-xs text-[#9198A8] mb-1">Titular Variante A</label>
              <input id="cmp-head" type="text" formControlName="headline" class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
            </div>

            <div class="grid grid-cols-2 gap-3">
              <div>
                <label for="cmp-cta" class="block text-xs text-[#9198A8] mb-1">Botón Variante A</label>
                <input id="cmp-cta" type="text" formControlName="ctaLabel" class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
              </div>
              <div>
                <label for="cmp-sub" class="block text-xs text-[#9198A8] mb-1">Descripción breve</label>
                <input id="cmp-sub" type="text" formControlName="subtext" class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
              </div>
            </div>

            <div class="pt-3 border-t border-white/8 space-y-3">
              <div class="flex items-center justify-between text-xs">
                <span class="font-semibold text-white">Rotación A/B y Reglas de Segmentación</span>
                <span class="font-mono-tabular text-[#8D99F3]">{{ campaignForm.controls.splitRatioA.value }}% A / {{ 100 - campaignForm.controls.splitRatioA.value }}% B</span>
              </div>
              <div class="grid grid-cols-2 gap-3">
                <div>
                  <label for="cmp-head-b" class="block text-xs text-[#9198A8] mb-1">Titular Variante B</label>
                  <input id="cmp-head-b" type="text" formControlName="variantBHeadline" class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
                <div>
                  <label for="cmp-cta-b" class="block text-xs text-[#9198A8] mb-1">Botón Variante B</label>
                  <input id="cmp-cta-b" type="text" formControlName="variantBCta" class="w-full px-3 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
              </div>

              <div class="grid grid-cols-3 gap-2">
                <div>
                  <label for="tgt-device" class="block text-[11px] text-[#9198A8] mb-1">Dispositivo</label>
                  <select id="tgt-device" formControlName="device" class="w-full px-2.5 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white">
                    <option value="all">Todos</option>
                    <option value="mobile">Solo Móvil</option>
                    <option value="desktop">Solo Escritorio</option>
                  </select>
                </div>
                <div>
                  <label for="tgt-locale" class="block text-[11px] text-[#9198A8] mb-1">Idioma</label>
                  <select id="tgt-locale" formControlName="locale" class="w-full px-2.5 py-2 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white">
                    <option value="all">Todos</option>
                    <option value="es">Español (es)</option>
                    <option value="en">Inglés (en)</option>
                    <option value="pt">Portugués (pt)</option>
                  </select>
                </div>
                <div>
                  <label for="tgt-utm" class="block text-[11px] text-[#9198A8] mb-1">UTM Source</label>
                  <input id="tgt-utm" type="text" formControlName="utmSource" placeholder="Opcional" class="w-full px-2.5 py-2 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
              </div>
            </div>
          </form>

          <!-- Simulador de Segmentación + Código Embebible -->
          <div class="space-y-4">
            <div class="p-5 rounded-xl bg-[#11141B] border border-white/8 space-y-4">
              <div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-white/8">
                <div>
                  <h3 class="text-sm font-semibold text-white">Simulador de Visitante y Vista Previa Viva</h3>
                  <p class="text-xs text-[#9198A8]">Comprueba si tu bloque promocional se muestra según dispositivo, idioma y fuente UTM.</p>
                </div>
                <div class="flex items-center gap-1 p-1 bg-[#0B0D11] border border-white/8 rounded-lg">
                  <button
                    type="button"
                    (click)="simVariant.set('A')"
                    class="px-2.5 py-1 text-xs rounded-md"
                    [class.bg-[#5E6AD2]]="simVariant() === 'A'"
                    [class.text-white]="simVariant() === 'A'"
                    [class.text-[#9198A8]]="simVariant() !== 'A'"
                  >
                    Variante A
                  </button>
                  <button
                    type="button"
                    (click)="simVariant.set('B')"
                    class="px-2.5 py-1 text-xs rounded-md"
                    [class.bg-[#5E6AD2]]="simVariant() === 'B'"
                    [class.text-white]="simVariant() === 'B'"
                    [class.text-[#9198A8]]="simVariant() !== 'B'"
                  >
                    Variante B
                  </button>
                </div>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                <div>
                  <label for="sim-dev" class="block text-[11px] text-[#9198A8] mb-1">Visitante simulado: Dispositivo</label>
                  <select id="sim-dev" [formControl]="simDeviceControl" class="w-full px-2.5 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white">
                    <option value="desktop">Escritorio</option>
                    <option value="mobile">Móvil</option>
                  </select>
                </div>
                <div>
                  <label for="sim-loc" class="block text-[11px] text-[#9198A8] mb-1">Visitante simulado: Idioma</label>
                  <select id="sim-loc" [formControl]="simLocaleControl" class="w-full px-2.5 py-1.5 text-xs bg-[#0B0D11] border border-white/10 rounded-lg text-white">
                    <option value="es">Español (es)</option>
                    <option value="en">Inglés (en)</option>
                    <option value="pt">Portugués (pt)</option>
                  </select>
                </div>
                <div>
                  <label for="sim-utm" class="block text-[11px] text-[#9198A8] mb-1">Visitante simulado: utm_source</label>
                  <input id="sim-utm" type="text" [formControl]="simUtmControl" placeholder="ej. instagram" class="w-full px-2.5 py-1.5 text-xs font-mono-tabular bg-[#0B0D11] border border-white/10 rounded-lg text-white" />
                </div>
              </div>

              @if (campaignMatchesVisitor()) {
                <div class="p-5 rounded-xl border border-white/10 bg-[#0B0D11]">
                  <div
                    class="p-4 flex flex-wrap items-center justify-between gap-4"
                    [style.background-color]="state.resolvedTokens().card"
                    [style.color]="state.resolvedTokens().text"
                    [style.border]="'1px solid ' + state.resolvedTokens().borderColor"
                    [style.border-radius.px]="state.resolvedTokens().radiusPx"
                    [style.font-family]="state.resolvedTokens().bodyFont + ', sans-serif'"
                  >
                    <div class="space-y-1 flex-1 min-w-[200px]">
                      <div class="text-[11px] font-bold" [style.color]="state.resolvedTokens().accent">
                        {{ growth.campaign().badgeText }} · Variante {{ simVariant() }}
                      </div>
                      <div
                        class="text-base font-bold leading-snug"
                        [style.font-family]="state.resolvedTokens().displayFont + ', sans-serif'"
                      >
                        {{ simVariant() === 'A' ? growth.campaign().headline : growth.campaign().variantBHeadline }}
                      </div>
                      @if (growth.campaign().zoneType !== 'top-bar') {
                        <div class="text-xs" [style.color]="state.resolvedTokens().mutedText">
                          {{ growth.campaign().subtext }}
                        </div>
                      }
                    </div>
                    <span
                      class="px-4 py-2 text-xs font-semibold whitespace-nowrap shrink-0"
                      [style.background-color]="state.resolvedTokens().accent"
                      [style.color]="state.resolvedTokens().isDark ? '#0B0D11' : '#FFFFFF'"
                      [style.border-radius.px]="state.resolvedTokens().radiusPx > 10 ? 8 : state.resolvedTokens().radiusPx"
                    >
                      {{ simVariant() === 'A' ? growth.campaign().ctaLabel : growth.campaign().variantBCta }}
                    </span>
                  </div>
                </div>
              } @else {
                <div class="p-6 rounded-xl bg-[#0B0D11] border border-[#D97706]/35 text-xs text-[#FCD34D]">
                  Bloque oculto para este visitante simulado: no cumple las reglas de segmentación actuales (dispositivo, idioma o UTM source).
                </div>
              }
            </div>

            <div class="rounded-xl bg-[#11141B] border border-white/8 overflow-hidden">
              <div class="px-5 py-3 border-b border-white/8 flex items-center justify-between">
                <span class="text-xs font-semibold text-white">Snippet Autónomo Embebible (HTML + Targeting JS)</span>
                <button
                  type="button"
                  (click)="copyText(campaignEmbedCode(), 'Snippet de campaña copiado')"
                  class="px-3 py-1.5 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">content_copy</mat-icon>
                  <span>Copiar Snippet</span>
                </button>
              </div>
              <pre class="p-4 text-[11px] font-mono-tabular text-[#CBD5E1] bg-[#0B0D11] max-h-56 overflow-auto whitespace-pre-wrap break-words">{{ campaignEmbedCode() }}</pre>
            </div>
          </div>
        </section>
      }

      <!-- ══════════════════════════════════════════════════════════════════ -->
      <!-- MÓDULO 5: HUB DE SDKS MULTIPLATAFORMA Y GUÍAS CMS                  -->
      <!-- ══════════════════════════════════════════════════════════════════ -->
      @if (activeTab() === 'sdks') {
        <section class="grid grid-cols-1 lg:grid-cols-[260px_1fr] gap-6">
          <div class="p-3 rounded-xl bg-[#11141B] border border-white/8 space-y-1 h-fit">
            <div class="px-3 py-2 text-xs font-semibold text-[#9198A8]">Entorno e Integración</div>
            @for (sdk of sdkPlatforms; track sdk.id) {
              <button
                type="button"
                (click)="selectedSdk.set(sdk.id)"
                class="w-full text-left px-3 py-2.5 rounded-lg text-xs font-medium flex items-center justify-between gap-2 transition-colors"
                [class.bg-[#5E6AD2]]="selectedSdk() === sdk.id"
                [class.text-white]="selectedSdk() === sdk.id"
                [class.text-[#CBD5E1]]="selectedSdk() !== sdk.id"
                [class.hover:bg-white/5]="selectedSdk() !== sdk.id"
              >
                <span class="truncate">{{ sdk.label }}</span>
                <span class="font-mono-tabular text-[10px] opacity-80 shrink-0">{{ sdk.badge }}</span>
              </button>
            }
          </div>

          <div class="rounded-xl bg-[#11141B] border border-white/8 overflow-hidden flex flex-col">
            <div class="px-6 py-4 border-b border-white/8 flex flex-wrap items-center justify-between gap-3">
              <div>
                <h2 class="text-base font-semibold text-white">{{ activeSdkOutput().title }}</h2>
                <p class="text-xs text-[#9198A8] mt-0.5">{{ activeSdkOutput().summary }}</p>
              </div>
              <div class="flex items-center gap-2 shrink-0">
                <button
                  type="button"
                  (click)="copyText(activeSdkOutput().code, 'Código SDK copiado')"
                  class="px-3 py-2 text-xs font-medium rounded-lg border border-white/12 text-[#E6E8EE] hover:bg-white/6 flex items-center gap-1.5"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">content_copy</mat-icon>
                  <span>Copiar</span>
                </button>
                <button
                  type="button"
                  (click)="downloadSdkFile()"
                  class="px-3.5 py-2 text-xs font-semibold rounded-lg bg-[#5E6AD2] hover:bg-[#6E7AE2] text-white flex items-center gap-1.5"
                >
                  <mat-icon class="!text-sm !w-4 !h-4">download</mat-icon>
                  <span>Descargar</span>
                </button>
              </div>
            </div>
            <pre class="p-6 bg-[#0B0D11] text-xs leading-relaxed font-mono-tabular text-[#CBD5E1] overflow-x-auto whitespace-pre-wrap break-words">{{ activeSdkOutput().code }}</pre>
          </div>
        </section>
      }
    </div>
  `,
})
export class GrowthView {
  readonly state = inject(StudioState);
  readonly growth = inject(GrowthService);
  private readonly platformId = inject(PLATFORM_ID);
  private readonly isBrowser = isPlatformBrowser(this.platformId);

  readonly activeTab = signal<GrowthSubTab>('analytics');
  readonly funnelMode = signal<'live' | 'projected'>('live');
  readonly projectedVisits = signal<number>(2400);
  readonly selectedSdk = signal<SdkPlatformId>('js-client');
  readonly simVariant = signal<'A' | 'B'>('A');

  readonly subTabs: { id: GrowthSubTab; label: string; icon: string }[] = [
    { id: 'analytics', label: 'Analítica y Bots', icon: 'analytics' },
    { id: 'funnels', label: 'Embudos y ROI', icon: 'filter_alt' },
    { id: 'utm', label: 'Enlaces UTM y QR', icon: 'link' },
    { id: 'campaigns', label: 'Campañas y Targeting', icon: 'campaign' },
    { id: 'sdks', label: 'SDKs y Plugins CMS', icon: 'integration_instructions' },
  ];

  readonly qualityOptions: { id: GrowthTrafficQuality; label: string }[] = [
    { id: 'all', label: 'Todo el tráfico' },
    { id: 'human', label: 'Solo Humanos' },
    { id: 'bot', label: 'Solo Bots' },
  ];

  readonly rangeOptions: { id: GrowthRange; label: string }[] = [
    { id: '24h', label: '24h' },
    { id: '7d', label: '7d' },
    { id: '30d', label: '30d' },
    { id: 'all', label: 'Todo' },
  ];

  readonly zoneTypes: { id: CampaignZoneType; label: string }[] = [
    { id: 'top-bar', label: 'Barra Top' },
    { id: 'inline-card', label: 'Tarjeta Oferta' },
    { id: 'slide-in', label: 'Slide-in' },
  ];

  readonly sdkPlatforms: { id: SdkPlatformId; label: string; badge: string }[] = [
    { id: 'js-client', label: 'Cliente Web JS', badge: 'HTML' },
    { id: 'node-sdk', label: 'Node.js / Express', badge: 'ESM' },
    { id: 'php-sdk', label: 'PHP 8+ Server SDK', badge: 'PHP' },
    { id: 'asp-net-core', label: 'ASP.NET Core', badge: 'C#' },
    { id: 'asp-net-framework', label: 'ASP.NET Framework', badge: '.NET' },
    { id: 'ios-swift', label: 'iOS SDK Nativo', badge: 'Swift' },
    { id: 'android-kotlin', label: 'Android SDK Nativo', badge: 'Kotlin' },
    { id: 'cms-plugins', label: 'Guías CMS Sin Código', badge: 'CMS' },
  ];

  readonly utmPresets = [
    { label: 'Instagram', source: 'instagram', medium: 'organic_social', campaign: 'bio_lanzamiento' },
    { label: 'YouTube', source: 'youtube', medium: 'video', campaign: 'descripcion_tutorial' },
    { label: 'Newsletter', source: 'newsletter', medium: 'email', campaign: 'edicion_semanal' },
    { label: 'Meta Ads', source: 'meta_ads', medium: 'cpc', campaign: 'trafico_frio' },
    { label: 'Afiliado', source: 'partner', medium: 'referral', campaign: 'programa_socios' },
  ];

  readonly stageForm = new FormGroup({
    label: new FormControl('', { nonNullable: true }),
    eventName: new FormControl('', { nonNullable: true }),
    benchmarkPct: new FormControl(25, { nonNullable: true }),
  });

  readonly utmForm = new FormGroup({
    label: new FormControl('Campaña Principal', { nonNullable: true }),
    baseUrl: new FormControl('https://tusitio.com/kit-digital', { nonNullable: true }),
    utmSource: new FormControl('instagram', { nonNullable: true }),
    utmMedium: new FormControl('organic_social', { nonNullable: true }),
    utmCampaign: new FormControl('lanzamiento_activo', { nonNullable: true }),
    utmContent: new FormControl('cta_hero', { nonNullable: true }),
    utmTerm: new FormControl('', { nonNullable: true }),
  });

  readonly utmPreviewSignal = signal(this.utmForm.getRawValue());

  readonly campaignForm = new FormGroup({
    zoneType: new FormControl<CampaignZoneType>(this.growth.campaign().zoneType, { nonNullable: true }),
    badgeText: new FormControl(this.growth.campaign().badgeText, { nonNullable: true }),
    headline: new FormControl(this.growth.campaign().headline, { nonNullable: true }),
    subtext: new FormControl(this.growth.campaign().subtext, { nonNullable: true }),
    ctaLabel: new FormControl(this.growth.campaign().ctaLabel, { nonNullable: true }),
    variantBHeadline: new FormControl(this.growth.campaign().variantBHeadline, { nonNullable: true }),
    variantBCta: new FormControl(this.growth.campaign().variantBCta, { nonNullable: true }),
    splitRatioA: new FormControl(this.growth.campaign().splitRatioA, { nonNullable: true }),
    destinationUrl: new FormControl(this.growth.campaign().destinationUrl, { nonNullable: true }),
    device: new FormControl<'all' | 'desktop' | 'mobile'>(this.growth.campaign().targeting.device, { nonNullable: true }),
    locale: new FormControl<'all' | 'es' | 'en' | 'pt' | 'fr'>(this.growth.campaign().targeting.locale, { nonNullable: true }),
    utmSource: new FormControl(this.growth.campaign().targeting.utmSource, { nonNullable: true }),
  });

  readonly simDeviceControl = new FormControl<'desktop' | 'mobile'>('desktop', { nonNullable: true });
  readonly simLocaleControl = new FormControl<'es' | 'en' | 'pt'>('es', { nonNullable: true });
  readonly simUtmControl = new FormControl('', { nonNullable: true });
  readonly simDeviceSignal = signal<'desktop' | 'mobile'>('desktop');
  readonly simLocaleSignal = signal<'es' | 'en' | 'pt'>('es');
  readonly simUtmSignal = signal<string>('');

  readonly liveUtmPreviewUrl = computed(() => {
    const v = this.utmPreviewSignal();
    const safeBase = this.growth.sanitizeExternalUrl(v.baseUrl);
    try {
      const u = new URL(safeBase);
      if (v.utmSource.trim()) u.searchParams.set('utm_source', v.utmSource.trim());
      if (v.utmMedium.trim()) u.searchParams.set('utm_medium', v.utmMedium.trim());
      if (v.utmCampaign.trim()) u.searchParams.set('utm_campaign', v.utmCampaign.trim());
      if (v.utmContent.trim()) u.searchParams.set('utm_content', v.utmContent.trim());
      if (v.utmTerm.trim()) u.searchParams.set('utm_term', v.utmTerm.trim());
      return u.toString();
    } catch {
      return safeBase;
    }
  });

  readonly liveQrMatrix = computed(() => this.growth.getQrMatrix(this.liveUtmPreviewUrl()));

  readonly campaignMatchesVisitor = computed(() => {
    const tgt = this.growth.campaign().targeting;
    const dev = this.simDeviceSignal();
    const loc = this.simLocaleSignal();
    const utm = this.simUtmSignal().trim().toLowerCase();

    if (tgt.device !== 'all' && tgt.device !== dev) return false;
    if (tgt.locale !== 'all' && tgt.locale !== loc) return false;
    if (tgt.utmSource.trim() && tgt.utmSource.trim().toLowerCase() !== utm) return false;
    return true;
  });

  readonly campaignEmbedCode = computed(() =>
    this.growth.buildCampaignEmbedBlock(
      this.growth.campaign(),
      this.state.resolvedTokens(),
      this.state.activeSiteId()
    )
  );

  readonly activeSdkOutput = computed(() =>
    this.growth.buildSdkSnippet(
      this.selectedSdk(),
      this.state.activeSiteId(),
      this.state.activeProduct().title
    )
  );

  readonly computedFunnelRows = computed(() => {
    const stages = this.growth.funnelStages();
    const rep = this.growth.report();
    const isProjected = this.funnelMode() === 'projected';
    const baseTraffic = this.projectedVisits();

    const rawCounts = stages.map((st, idx) => {
      if (isProjected) {
        return Math.max(1, Math.round((baseTraffic * st.benchmarkPct) / 100));
      }
      const real = rep?.eventCounts?.[st.eventName] ?? 0;
      if (idx === 0 && real === 0 && rep && rep.totalEvents > 0) {
        return rep.totalEvents;
      }
      return real;
    });

    const top = Math.max(1, rawCounts[0] || 0);
    let maxDrop = -1;
    let bottleneckIdx = -1;

    const rows = stages.map((st, idx) => {
      const count = rawCounts[idx];
      const prev = idx > 0 ? rawCounts[idx - 1] : count;
      const dropPct = idx > 0 && prev > 0 ? Math.max(0, Math.round(((prev - count) / prev) * 100)) : 0;
      if (idx > 0 && dropPct > maxDrop && prev > 0) {
        maxDrop = dropPct;
        bottleneckIdx = idx;
      }
      return {
        id: st.id,
        label: st.label,
        eventName: st.eventName,
        count,
        stepRatePct: rawCounts[0] > 0 ? Math.min(100, Math.round((count / top) * 100)) : 0,
        dropPct,
        isBottleneck: false,
      };
    });

    if (bottleneckIdx >= 0 && rawCounts[0] > 0) {
      rows[bottleneckIdx].isBottleneck = true;
    }
    return rows;
  });

  readonly projectedRevenue = computed(() => {
    const rows = this.computedFunnelRows();
    const last = rows[rows.length - 1];
    return (last?.count || 0) * this.state.activeProduct().priceEur;
  });

  readonly bottleneckGainEur = computed(() => {
    const rows = this.computedFunnelRows();
    const first = rows[0]?.count || 100;
    const extraConversions = Math.max(1, Math.round(first * 0.05));
    return (extraConversions * this.state.activeProduct().priceEur).toLocaleString('es-ES');
  });

  constructor() {
    effect(() => {
      const siteId = this.state.activeSiteId();
      if (this.isBrowser) {
        void this.growth.loadReport(siteId);
      }
    });

    this.utmForm.valueChanges.subscribe(() => {
      this.utmPreviewSignal.set(this.utmForm.getRawValue());
    });

    this.campaignForm.valueChanges.subscribe(() => {
      const v = this.campaignForm.getRawValue();
      const prev = this.growth.campaign();
      this.growth.updateCampaign({
        ...prev,
        zoneType: v.zoneType,
        badgeText: v.badgeText,
        headline: v.headline,
        subtext: v.subtext,
        ctaLabel: v.ctaLabel,
        variantBHeadline: v.variantBHeadline,
        variantBCta: v.variantBCta,
        splitRatioA: Number(v.splitRatioA) || 50,
        destinationUrl: v.destinationUrl,
        targeting: {
          ...prev.targeting,
          device: v.device,
          locale: v.locale,
          utmSource: v.utmSource,
        },
      });
    });

    this.simDeviceControl.valueChanges.subscribe((v) => this.simDeviceSignal.set(v));
    this.simLocaleControl.valueChanges.subscribe((v) => this.simLocaleSignal.set(v));
    this.simUtmControl.valueChanges.subscribe((v) => this.simUtmSignal.set(v));
  }

  onChangeQuality(q: GrowthTrafficQuality): void {
    this.growth.qualityFilter.set(q);
    void this.growth.loadReport(this.state.activeSiteId());
  }

  onChangeRange(r: GrowthRange): void {
    this.growth.rangeFilter.set(r);
    void this.growth.loadReport(this.state.activeSiteId());
  }

  onSimulateJourney(): void {
    void this.growth.simulateCustomerJourney(this.state.activeSiteId());
    this.state.notify('Recorrido de eventos reales enviado al colector');
  }

  onResetEvents(): void {
    void this.growth.resetEvents(this.state.activeSiteId());
    this.state.notify('Eventos del proyecto reiniciados');
  }

  fireQuickEvent(eventName: string): void {
    void this.growth.trackRealEvent(this.state.activeSiteId(), eventName, {
      path: eventName === 'purchase' ? '/gracias' : '/',
      utmSource: 'studio_test',
      utmMedium: 'manual',
      utmCampaign: 'validacion',
    });
    this.state.notify(`Evento "${eventName}" registrado en backend`);
  }

  fireBotSample(): void {
    void this.growth.trackRealEvent(this.state.activeSiteId(), 'page_view', {
      path: '/api/probe',
      botHint: 'scraper',
    });
    this.state.notify('Impacto de Bot Scraper registrado y clasificado');
  }

  fireWebmasterErrorSample(): void {
    void this.growth.trackRealEvent(this.state.activeSiteId(), 'http_error', {
      path: '/recurso-no-encontrado',
      statusCode: 404,
      errorMessage: 'Prueba de monitoreo Webmaster 404 Not Found',
    });
    this.state.notify('Incidencia HTTP 404 registrada en Webmaster');
  }

  onAddFunnelStage(): void {
    const v = this.stageForm.getRawValue();
    if (!v.label.trim() || !v.eventName.trim()) return;
    this.growth.addFunnelStage(v.label, v.eventName, Number(v.benchmarkPct) || 20);
    this.stageForm.reset({ label: '', eventName: '', benchmarkPct: 20 });
    this.state.notify('Etapa añadida al embudo');
  }

  onProjectedVisitsChange(ev: Event): void {
    this.projectedVisits.set(Number((ev.target as HTMLInputElement).value) || 200);
  }

  applyUtmPreset(pre: { label: string; source: string; medium: string; campaign: string }): void {
    this.utmForm.patchValue({
      label: `Campaña ${pre.label}`,
      utmSource: pre.source,
      utmMedium: pre.medium,
      utmCampaign: pre.campaign,
    });
  }

  onSaveUtmLink(): void {
    const v = this.utmForm.getRawValue();
    this.growth.addUtmLink(v);
    this.state.notify('Enlace UTM guardado en biblioteca');
  }

  onSelectZoneType(zt: CampaignZoneType): void {
    this.campaignForm.controls.zoneType.setValue(zt);
  }

  copyText(text: string, msg: string): void {
    if (!this.isBrowser) return;
    navigator.clipboard?.writeText(text);
    this.state.notify(msg);
  }

  downloadQrSvg(): void {
    if (!this.isBrowser) return;
    const svg = this.growth.generateQrSvg(this.liveUtmPreviewUrl(), 256);
    const blob = new Blob([svg], { type: 'image/svg+xml;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `qr-utm-${this.state.activeSiteId()}.svg`;
    a.click();
    URL.revokeObjectURL(url);
    this.state.notify('Código QR SVG descargado');
  }

  downloadUtmCsv(): void {
    if (!this.isBrowser) return;
    const csv = this.growth.buildUtmCsv();
    const blob = new Blob([csv], { type: 'text/csv;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `atelier-utm-${this.state.activeSiteId()}.csv`;
    a.click();
    URL.revokeObjectURL(url);
    this.state.notify('Tabla de campañas UTM exportada en CSV');
  }

  downloadSdkFile(): void {
    if (!this.isBrowser) return;
    const out = this.activeSdkOutput();
    const blob = new Blob([out.code], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = out.filename;
    a.click();
    URL.revokeObjectURL(url);
    this.state.notify(`Archivo ${out.filename} descargado`);
  }
}
