import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { FreelancerService } from '../services/freelancer-service';

@Component({
  selector: 'app-calendar-view',
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="space-y-6">
      <!-- Header Banner -->
      <div class="bg-gradient-to-r from-blue-900/40 via-zinc-900 to-zinc-900 border border-blue-500/20 rounded-2xl p-6 flex flex-col md:flex-row items-start md:items-center justify-between gap-4 shadow-xl">
        <div>
          <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-blue-500/10 border border-blue-500/30 text-blue-400 text-xs font-mono uppercase tracking-wider mb-2">
            <mat-icon class="text-xs w-4 h-4">calendar_month</mat-icon> Calendario & Planificación
          </div>
          <h2 class="text-2xl font-bold text-white tracking-tight">Agenda de Entregas, Reuniones y Hitos</h2>
          <p class="text-zinc-400 text-sm mt-1">Controla los plazos de entrega de cada proyecto y llamadas con clientes.</p>
        </div>
        <button
          type="button"
          (click)="openModal.set(true)"
          class="px-4 py-3 bg-blue-600 hover:bg-blue-500 text-white rounded-xl font-medium text-sm flex items-center gap-2 transition-all shadow-lg shadow-blue-600/20 cursor-pointer"
        >
          <mat-icon class="w-5 h-5">event_available</mat-icon> Agendar Evento
        </button>
      </div>

      <!-- Events List -->
      <div class="bg-zinc-900/80 border border-white/10 rounded-2xl p-6 shadow-xl space-y-4">
        <h3 class="text-lg font-bold text-white flex items-center gap-2 pb-3 border-b border-white/10">
          <mat-icon class="text-blue-400">schedule</mat-icon> Próximos Eventos y Plazos de Entrega
        </h3>

        <div class="space-y-3">
          @for (ev of freelancer.calendarEvents(); track ev.id) {
            <div class="bg-zinc-800/80 border border-white/10 rounded-xl p-4 flex items-center justify-between gap-4 hover:border-blue-500/40 transition-all">
              <div class="flex items-center gap-4">
                <button
                  type="button"
                  (click)="freelancer.toggleCalendarEvent(ev.id)"
                  [class]="'w-10 h-10 rounded-xl border flex items-center justify-center transition-all cursor-pointer ' + (ev.completed ? 'bg-blue-500 border-blue-400 text-zinc-950' : 'bg-zinc-900 border-white/10 text-zinc-500 hover:border-white/30')"
                  aria-label="Marcar evento como completado"
                >
                  <mat-icon class="text-sm">{{ ev.completed ? 'check' : 'radio_button_unfilled' }}</mat-icon>
                </button>
                <div>
                  <h4 [class]="'text-base font-bold ' + (ev.completed ? 'text-zinc-500 line-through' : 'text-white')">
                    {{ ev.title }}
                  </h4>
                  <div class="flex items-center gap-3 mt-1 text-xs text-zinc-400 font-mono">
                    <span class="text-blue-300">{{ ev.clientName }}</span>
                    <span>•</span>
                    <span>{{ ev.date }} a las {{ ev.time }}</span>
                  </div>
                </div>
              </div>

              <div class="flex items-center gap-3">
                <span class="text-xs font-mono px-3 py-1 rounded-full bg-zinc-900 text-blue-400 border border-white/5 uppercase">
                  {{ ev.type }}
                </span>
              </div>
            </div>
          } @empty {
            <div class="py-12 text-center">
              <p class="text-zinc-400 text-sm font-mono">No hay eventos programados.</p>
            </div>
          }
        </div>
      </div>

      <!-- Add Event Modal -->
      @if (openModal()) {
        <div class="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
          <div class="bg-zinc-900 border border-white/10 rounded-2xl max-w-md w-full p-6 shadow-2xl space-y-4">
            <div class="flex items-center justify-between pb-3 border-b border-white/10">
              <h3 class="text-lg font-bold text-white flex items-center gap-2">
                <mat-icon class="text-blue-400">event_available</mat-icon> Agendar Nuevo Evento
              </h3>
              <button type="button" (click)="openModal.set(false)" class="text-zinc-400 hover:text-white cursor-pointer" aria-label="Cerrar modal">
                <mat-icon>close</mat-icon>
              </button>
            </div>

            <form (submit)="createEvent($event)" class="space-y-4 text-sm">
              <label class="block">
                <span class="block text-zinc-400 text-xs font-mono mb-1">Título del Evento</span>
                <input
                  type="text"
                  name="title"
                  required
                  [(ngModel)]="newEvent.title"
                  class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-blue-500"
                  placeholder="Ej. Revisión final de diseño"
                />
              </label>

              <div class="grid grid-cols-2 gap-3">
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Cliente / Proyecto</span>
                  <input
                    type="text"
                    name="clientName"
                    [(ngModel)]="newEvent.clientName"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-blue-500"
                    placeholder="Valeria Sotomayor"
                  />
                </label>
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Tipo</span>
                  <select
                    name="type"
                    [(ngModel)]="newEvent.type"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-blue-500 cursor-pointer"
                  >
                    <option value="meeting">Reunión</option>
                    <option value="deadline">Entrega (Deadline)</option>
                    <option value="launch">Lanzamiento</option>
                    <option value="invoice">Facturación</option>
                  </select>
                </label>
              </div>

              <div class="grid grid-cols-2 gap-3">
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Fecha</span>
                  <input
                    type="date"
                    name="date"
                    [(ngModel)]="newEvent.date"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white font-mono focus:outline-none focus:border-blue-500"
                  />
                </label>
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Hora</span>
                  <input
                    type="time"
                    name="time"
                    [(ngModel)]="newEvent.time"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white font-mono focus:outline-none focus:border-blue-500"
                  />
                </label>
              </div>

              <div class="flex items-center justify-end gap-3 pt-3 border-t border-white/10">
                <button
                  type="button"
                  (click)="openModal.set(false)"
                  class="px-4 py-2 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-xl font-medium cursor-pointer"
                >
                  Cancelar
                </button>
                <button
                  type="submit"
                  class="px-5 py-2 bg-blue-600 hover:bg-blue-500 text-white rounded-xl font-medium shadow-lg shadow-blue-600/20 cursor-pointer"
                >
                  Guardar Evento
                </button>
              </div>
            </form>
          </div>
        </div>
      }
    </div>
  `,
})
export class CalendarView {
  readonly freelancer = inject(FreelancerService);
  readonly openModal = signal(false);

  readonly newEvent = {
    title: '',
    date: new Date().toISOString().slice(0, 10),
    time: '10:00',
    type: 'meeting' as const,
    clientName: '',
  };

  createEvent(event: Event): void {
    event.preventDefault();
    this.freelancer.addCalendarEvent({ ...this.newEvent });
    this.openModal.set(false);
    this.newEvent.title = '';
    this.newEvent.clientName = '';
  }
}
