import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { FreelancerService } from '../services/freelancer-service';
import { ClientStage } from '../models/freelancer.models';

@Component({
  selector: 'app-crm-view',
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="space-y-6">
      <!-- Header Banner -->
      <div class="bg-gradient-to-r from-emerald-900/40 via-zinc-900 to-zinc-900 border border-emerald-500/20 rounded-2xl p-6 flex flex-col md:flex-row items-start md:items-center justify-between gap-4 shadow-xl">
        <div>
          <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 text-xs font-mono uppercase tracking-wider mb-2">
            <mat-icon class="text-xs w-4 h-4">hub</mat-icon> Módulo CRM & Clientes
          </div>
          <h2 class="text-2xl font-bold text-white tracking-tight">Gestión Comercial y Pipeline de Clientes</h2>
          <p class="text-zinc-400 text-sm mt-1">Controla leads, propuestas, proyectos activos y valor del pipeline en tiempo real.</p>
        </div>
        <div class="flex items-center gap-3">
          <div class="bg-zinc-800/80 border border-white/10 rounded-xl px-4 py-3 text-right">
            <span class="text-xs text-zinc-400 block font-mono">Valor Total Pipeline</span>
            <span class="text-xl font-bold text-emerald-400 font-mono">€ {{ freelancer.totalPipelineValue() | number }}</span>
          </div>
          <button
            type="button"
            (click)="openAddModal.set(true)"
            class="px-4 py-3 bg-emerald-600 hover:bg-emerald-500 text-white rounded-xl font-medium text-sm flex items-center gap-2 transition-all shadow-lg shadow-emerald-600/20 cursor-pointer"
          >
            <mat-icon class="w-5 h-5">person_add</mat-icon> Nuevo Cliente
          </button>
        </div>
      </div>

      <!-- Stage Filters & Summary -->
      <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-6 gap-3">
        @for (st of stages; track st.id) {
          <button
            type="button"
            (click)="selectedStageFilter.set(st.id)"
            [class]="'p-4 rounded-xl border text-left cursor-pointer transition-all ' + (selectedStageFilter() === st.id ? 'bg-emerald-500/10 border-emerald-500/50 shadow-md' : 'bg-zinc-900/60 border-white/5 hover:border-white/20')"
          >
            <span class="text-xs font-mono text-zinc-400 block">{{ st.label }}</span>
            <span class="text-lg font-bold text-white font-mono mt-1 block">
              {{ getCountForStage(st.id) }}
            </span>
          </button>
        }
      </div>

      <!-- Client Cards Grid -->
      <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
        @for (client of filteredClients(); track client.id) {
          <div class="bg-zinc-900/80 border border-white/10 rounded-2xl p-5 hover:border-emerald-500/40 transition-all flex flex-col justify-between group shadow-lg">
            <div>
              <div class="flex items-start justify-between gap-2 mb-3">
                <div>
                  <span class="text-xs font-mono px-2.5 py-1 rounded-full border uppercase tracking-wider {{ getStageBadgeClass(client.stage) }}">
                    {{ client.stage }}
                  </span>
                  <h3 class="text-lg font-bold text-white mt-2 group-hover:text-emerald-400 transition-colors">
                    {{ client.name }}
                  </h3>
                  <span class="text-sm text-zinc-400 font-medium">{{ client.company }}</span>
                </div>
                <div class="text-right">
                  <span class="text-lg font-bold text-emerald-400 font-mono">€ {{ client.dealValueEur | number }}</span>
                  <span class="text-xs text-zinc-500 block font-mono">Deal Value</span>
                </div>
              </div>

              <div class="space-y-2 my-4 text-sm text-zinc-300 border-t border-b border-white/5 py-3">
                <div class="flex items-center gap-2">
                  <mat-icon class="text-zinc-500 text-sm w-4 h-4">mail</mat-icon>
                  <span class="truncate text-xs font-mono">{{ client.email }}</span>
                </div>
                <div class="flex items-center gap-2">
                  <mat-icon class="text-zinc-500 text-sm w-4 h-4">phone</mat-icon>
                  <span class="text-xs font-mono">{{ client.phone }}</span>
                </div>
                <div class="flex items-center gap-2">
                  <mat-icon class="text-zinc-500 text-sm w-4 h-4">work</mat-icon>
                  <span class="text-xs font-medium text-emerald-300">{{ client.serviceInterest }}</span>
                </div>
              </div>

              <p class="text-xs text-zinc-400 italic bg-black/30 p-3 rounded-xl border border-white/5">
                "{{ client.notes }}"
              </p>
            </div>

            <div class="mt-5 pt-3 border-t border-white/5 flex items-center justify-between">
              <select
                [value]="client.stage"
                (change)="onStageChange(client.id, $event)"
                class="bg-zinc-800 text-xs font-medium text-zinc-200 border border-white/10 rounded-lg px-2.5 py-1.5 focus:outline-none focus:border-emerald-500 cursor-pointer"
                aria-label="Estado del cliente"
              >
                <option value="lead">Lead</option>
                <option value="contacted">Contactado</option>
                <option value="proposal">Propuesta</option>
                <option value="active">Activo</option>
                <option value="completed">Completado</option>
                <option value="archived">Archivado</option>
              </select>

              <button
                type="button"
                (click)="freelancer.deleteClient(client.id)"
                class="p-2 text-zinc-400 hover:text-red-400 hover:bg-red-500/10 rounded-lg transition-colors cursor-pointer"
                aria-label="Eliminar Cliente"
              >
                <mat-icon class="text-sm w-4 h-4">delete</mat-icon>
              </button>
            </div>
          </div>
        } @empty {
          <div class="col-span-full py-12 text-center bg-zinc-900/40 rounded-2xl border border-dashed border-white/10">
            <mat-icon class="text-zinc-600 text-4xl w-12 h-12 mb-2">group_off</mat-icon>
            <p class="text-zinc-400 text-sm">No hay clientes en este estado o filtro.</p>
          </div>
        }
      </div>

      <!-- Add Client Modal -->
      @if (openAddModal()) {
        <div class="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
          <div class="bg-zinc-900 border border-white/10 rounded-2xl max-w-lg w-full p-6 shadow-2xl space-y-4">
            <div class="flex items-center justify-between pb-3 border-b border-white/10">
              <h3 class="text-lg font-bold text-white flex items-center gap-2">
                <mat-icon class="text-emerald-400">person_add</mat-icon> Registrar Nuevo Cliente
              </h3>
              <button type="button" (click)="openAddModal.set(false)" class="text-zinc-400 hover:text-white cursor-pointer" aria-label="Cerrar modal">
                <mat-icon>close</mat-icon>
              </button>
            </div>

            <form (submit)="createClient($event)" class="space-y-4 text-sm">
              <label class="block">
                <span class="block text-zinc-400 text-xs font-mono mb-1">Nombre Completo</span>
                <input
                  type="text"
                  name="name"
                  required
                  [(ngModel)]="newClient.name"
                  class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-emerald-500"
                  placeholder="Ej. Sofia Alarcón"
                />
              </label>

              <div class="grid grid-cols-2 gap-3">
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Empresa</span>
                  <input
                    type="text"
                    name="company"
                    [(ngModel)]="newClient.company"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-emerald-500"
                    placeholder="Ej. Studio Alarcón"
                  />
                </label>
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Valor del Deal (€)</span>
                  <input
                    type="number"
                    name="dealValueEur"
                    required
                    [(ngModel)]="newClient.dealValueEur"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white font-mono focus:outline-none focus:border-emerald-500"
                    placeholder="2500"
                  />
                </label>
              </div>

              <div class="grid grid-cols-2 gap-3">
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Correo Electrónico</span>
                  <input
                    type="email"
                    name="email"
                    required
                    [(ngModel)]="newClient.email"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-emerald-500"
                    placeholder="sofia@studio.com"
                  />
                </label>
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Teléfono</span>
                  <input
                    type="text"
                    name="phone"
                    [(ngModel)]="newClient.phone"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-emerald-500"
                    placeholder="+34 600..."
                  />
                </label>
              </div>

              <div class="grid grid-cols-2 gap-3">
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Estado Inicial</span>
                  <select
                    name="stage"
                    [(ngModel)]="newClient.stage"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-emerald-500 cursor-pointer"
                  >
                    <option value="lead">Lead</option>
                    <option value="contacted">Contactado</option>
                    <option value="proposal">Propuesta</option>
                    <option value="active">Activo</option>
                  </select>
                </label>
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Servicio de Interés</span>
                  <input
                    type="text"
                    name="serviceInterest"
                    [(ngModel)]="newClient.serviceInterest"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-emerald-500"
                    placeholder="Ej. Brand Kit Pro"
                  />
                </label>
              </div>

              <label class="block">
                <span class="block text-zinc-400 text-xs font-mono mb-1">Notas y Requisitos</span>
                <textarea
                  name="notes"
                  rows="3"
                  [(ngModel)]="newClient.notes"
                  class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-emerald-500"
                  placeholder="Detalles sobre entregables y plazos..."
                ></textarea>
              </label>

              <div class="flex items-center justify-end gap-3 pt-3 border-t border-white/10">
                <button
                  type="button"
                  (click)="openAddModal.set(false)"
                  class="px-4 py-2 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-xl font-medium cursor-pointer"
                >
                  Cancelar
                </button>
                <button
                  type="submit"
                  class="px-5 py-2 bg-emerald-600 hover:bg-emerald-500 text-white rounded-xl font-medium shadow-lg shadow-emerald-600/20 cursor-pointer"
                >
                  Guardar Cliente
                </button>
              </div>
            </form>
          </div>
        </div>
      }
    </div>
  `,
})
export class CrmView {
  readonly freelancer = inject(FreelancerService);
  readonly openAddModal = signal(false);
  readonly selectedStageFilter = signal<string>('all');

  readonly stages: { id: string; label: string }[] = [
    { id: 'all', label: 'Todos' },
    { id: 'lead', label: 'Leads' },
    { id: 'contacted', label: 'Contactados' },
    { id: 'proposal', label: 'Propuesta' },
    { id: 'active', label: 'Activos' },
    { id: 'completed', label: 'Completados' },
  ];

  readonly newClient = {
    name: '',
    company: '',
    email: '',
    phone: '',
    stage: 'lead' as ClientStage,
    dealValueEur: 1500,
    serviceInterest: '',
    notes: '',
    lastContactDate: new Date().toISOString().slice(0, 10),
  };

  filteredClients = () => {
    const filter = this.selectedStageFilter();
    const clients = this.freelancer.clients();
    if (filter === 'all') return clients;
    return clients.filter((c) => c.stage === filter);
  };

  getCountForStage(stageId: string): number {
    const clients = this.freelancer.clients();
    if (stageId === 'all') return clients.length;
    return clients.filter((c) => c.stage === stageId).length;
  }

  getStageBadgeClass(stage: ClientStage): string {
    switch (stage) {
      case 'lead':
        return 'bg-blue-500/10 text-blue-400 border-blue-500/30';
      case 'contacted':
        return 'bg-purple-500/10 text-purple-400 border-purple-500/30';
      case 'proposal':
        return 'bg-amber-500/10 text-amber-400 border-amber-500/30';
      case 'active':
        return 'bg-emerald-500/10 text-emerald-400 border-emerald-500/30';
      case 'completed':
        return 'bg-teal-500/10 text-teal-400 border-teal-500/30';
      default:
        return 'bg-zinc-800 text-zinc-400 border-zinc-700';
    }
  }

  onStageChange(clientId: string, event: Event): void {
    const target = event.target as HTMLSelectElement;
    this.freelancer.updateClientStage(clientId, target.value as ClientStage);
  }

  createClient(event: Event): void {
    event.preventDefault();
    this.freelancer.addClient({ ...this.newClient });
    this.openAddModal.set(false);
    this.newClient.name = '';
    this.newClient.company = '';
    this.newClient.email = '';
    this.newClient.phone = '';
    this.newClient.serviceInterest = '';
    this.newClient.notes = '';
  }
}
