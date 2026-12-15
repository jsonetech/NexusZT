import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { FreelancerService } from '../services/freelancer-service';
import { KanbanColumnId } from '../models/freelancer.models';

@Component({
  selector: 'app-kanban-view',
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="space-y-6">
      <!-- Header -->
      <div class="bg-gradient-to-r from-purple-900/40 via-zinc-900 to-zinc-900 border border-purple-500/20 rounded-2xl p-6 flex flex-col md:flex-row items-start md:items-center justify-between gap-4 shadow-xl">
        <div>
          <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-purple-500/10 border border-purple-500/30 text-purple-400 text-xs font-mono uppercase tracking-wider mb-2">
            <mat-icon class="text-xs w-4 h-4">view_kanban</mat-icon> Tablero Kanban Pro
          </div>
          <h2 class="text-2xl font-bold text-white tracking-tight">Gestión de Tareas y Entregables</h2>
          <p class="text-zinc-400 text-sm mt-1">Organiza el flujo de trabajo de diseño, redacción y desarrollo por fases.</p>
        </div>
        <div class="flex items-center gap-3">
          <div class="bg-zinc-800/80 border border-white/10 rounded-xl px-4 py-3 text-right">
            <span class="text-xs text-zinc-400 block font-mono">Tareas Completadas</span>
            <span class="text-xl font-bold text-purple-400 font-mono">{{ freelancer.completedTasksCount() }} / {{ freelancer.tasks().length }}</span>
          </div>
          <button
            type="button"
            (click)="openModal.set(true)"
            class="px-4 py-3 bg-purple-600 hover:bg-purple-500 text-white rounded-xl font-medium text-sm flex items-center gap-2 transition-all shadow-lg shadow-purple-600/20 cursor-pointer"
          >
            <mat-icon class="w-5 h-5">add_task</mat-icon> Nueva Tarea
          </button>
        </div>
      </div>

      <!-- Kanban Columns Grid -->
      <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        @for (col of columns; track col.id) {
          <div class="bg-zinc-900/70 border border-white/10 rounded-2xl p-4 flex flex-col min-h-[500px]">
            <div class="flex items-center justify-between pb-3 mb-4 border-b border-white/10">
              <div class="flex items-center gap-2">
                <span [class]="'w-2.5 h-2.5 rounded-full ' + col.dotColor"></span>
                <h3 class="text-sm font-bold text-white tracking-wide uppercase font-mono">{{ col.label }}</h3>
              </div>
              <span class="text-xs font-mono px-2 py-0.5 rounded-full bg-zinc-800 text-zinc-300">
                {{ getTasksForColumn(col.id).length }}
              </span>
            </div>

            <div class="space-y-3 flex-1">
              @for (task of getTasksForColumn(col.id); track task.id) {
                <div class="bg-zinc-800/90 border border-white/10 rounded-xl p-4 hover:border-purple-500/40 transition-all shadow-md group">
                  <div class="flex items-start justify-between gap-2 mb-2">
                    <span [class]="'text-[10px] font-mono px-2 py-0.5 rounded border uppercase ' + getPriorityBadge(task.priority)">
                      {{ task.priority }}
                    </span>
                    <button
                      type="button"
                      (click)="freelancer.deleteTask(task.id)"
                      class="text-zinc-500 hover:text-red-400 opacity-0 group-hover:opacity-100 transition-opacity cursor-pointer"
                      aria-label="Eliminar tarea"
                    >
                      <mat-icon class="text-xs w-4 h-4">delete</mat-icon>
                    </button>
                  </div>

                  <h4 class="text-sm font-bold text-white mb-1">{{ task.title }}</h4>
                  <p class="text-xs text-zinc-400 mb-3 line-clamp-2">{{ task.description }}</p>

                  <div class="flex items-center justify-between pt-3 border-t border-white/5 text-xs">
                    <span class="text-purple-300 font-medium truncate max-w-[120px]">{{ task.clientName }}</span>
                    <span class="text-zinc-400 font-mono">{{ task.dueDate }}</span>
                  </div>

                  <div class="mt-3 pt-2 border-t border-white/5 flex items-center justify-between">
                    <select
                      [value]="task.columnId"
                      (change)="onColumnChange(task.id, $event)"
                      class="bg-zinc-900 text-[11px] font-mono text-zinc-300 border border-white/10 rounded-lg px-2 py-1 focus:outline-none focus:border-purple-500 cursor-pointer w-full"
                      aria-label="Cambiar columna de tarea"
                    >
                      <option value="backlog">Backlog</option>
                      <option value="in_progress">En Curso</option>
                      <option value="review">Revisión</option>
                      <option value="completed">Completado</option>
                    </select>
                  </div>
                </div>
              } @empty {
                <div class="py-8 text-center border border-dashed border-white/5 rounded-xl">
                  <p class="text-xs text-zinc-500 font-mono">Sin tareas</p>
                </div>
              }
            </div>
          </div>
        }
      </div>

      <!-- Add Task Modal -->
      @if (openModal()) {
        <div class="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
          <div class="bg-zinc-900 border border-white/10 rounded-2xl max-w-md w-full p-6 shadow-2xl space-y-4">
            <div class="flex items-center justify-between pb-3 border-b border-white/10">
              <h3 class="text-lg font-bold text-white flex items-center gap-2">
                <mat-icon class="text-purple-400">add_task</mat-icon> Crear Nueva Tarea
              </h3>
              <button type="button" (click)="openModal.set(false)" class="text-zinc-400 hover:text-white cursor-pointer" aria-label="Cerrar modal">
                <mat-icon>close</mat-icon>
              </button>
            </div>

            <form (submit)="createTask($event)" class="space-y-4 text-sm">
              <label class="block">
                <span class="block text-zinc-400 text-xs font-mono mb-1">Título de la Tarea</span>
                <input
                  type="text"
                  name="title"
                  required
                  [(ngModel)]="newTask.title"
                  class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-purple-500"
                  placeholder="Ej. Diseñar branding corporativo"
                />
              </label>

              <label class="block">
                <span class="block text-zinc-400 text-xs font-mono mb-1">Descripción</span>
                <textarea
                  name="description"
                  rows="2"
                  [(ngModel)]="newTask.description"
                  class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-purple-500"
                  placeholder="Detalles de ejecución..."
                ></textarea>
              </label>

              <div class="grid grid-cols-2 gap-3">
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Cliente / Proyecto</span>
                  <input
                    type="text"
                    name="clientName"
                    [(ngModel)]="newTask.clientName"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-purple-500"
                    placeholder="Valeria Sotomayor"
                  />
                </label>
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Prioridad</span>
                  <select
                    name="priority"
                    [(ngModel)]="newTask.priority"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-purple-500 cursor-pointer"
                  >
                    <option value="low">Baja</option>
                    <option value="medium">Media</option>
                    <option value="high">Alta</option>
                    <option value="urgent">Urgente</option>
                  </select>
                </label>
              </div>

              <div class="grid grid-cols-2 gap-3">
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Columna</span>
                  <select
                    name="columnId"
                    [(ngModel)]="newTask.columnId"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white focus:outline-none focus:border-purple-500 cursor-pointer"
                  >
                    <option value="backlog">Backlog</option>
                    <option value="in_progress">En Curso</option>
                    <option value="review">Revisión</option>
                    <option value="completed">Completado</option>
                  </select>
                </label>
                <label class="block">
                  <span class="block text-zinc-400 text-xs font-mono mb-1">Fecha Límite</span>
                  <input
                    type="date"
                    name="dueDate"
                    [(ngModel)]="newTask.dueDate"
                    class="w-full bg-zinc-800 border border-white/10 rounded-xl px-3.5 py-2.5 text-white font-mono focus:outline-none focus:border-purple-500"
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
                  class="px-5 py-2 bg-purple-600 hover:bg-purple-500 text-white rounded-xl font-medium shadow-lg shadow-purple-600/20 cursor-pointer"
                >
                  Crear Tarea
                </button>
              </div>
            </form>
          </div>
        </div>
      }
    </div>
  `,
})
export class KanbanView {
  readonly freelancer = inject(FreelancerService);
  readonly openModal = signal(false);

  readonly columns: { id: KanbanColumnId; label: string; dotColor: string }[] = [
    { id: 'backlog', label: 'Backlog', dotColor: 'bg-zinc-500' },
    { id: 'in_progress', label: 'En Curso', dotColor: 'bg-blue-500' },
    { id: 'review', label: 'Revisión', dotColor: 'bg-amber-500' },
    { id: 'completed', label: 'Completado', dotColor: 'bg-emerald-500' },
  ];

  readonly newTask = {
    title: '',
    description: '',
    columnId: 'backlog' as KanbanColumnId,
    priority: 'medium' as const,
    clientName: '',
    dueDate: new Date().toISOString().slice(0, 10),
    estimatedHours: 4,
  };

  getTasksForColumn(columnId: KanbanColumnId) {
    return this.freelancer.tasks().filter((t) => t.columnId === columnId);
  }

  getPriorityBadge(priority: string): string {
    switch (priority) {
      case 'urgent':
        return 'bg-red-500/10 text-red-400 border-red-500/30';
      case 'high':
        return 'bg-amber-500/10 text-amber-400 border-amber-500/30';
      case 'medium':
        return 'bg-blue-500/10 text-blue-400 border-blue-500/30';
      default:
        return 'bg-zinc-800 text-zinc-400 border-zinc-700';
    }
  }

  onColumnChange(taskId: string, event: Event): void {
    const target = event.target as HTMLSelectElement;
    this.freelancer.updateTaskColumn(taskId, target.value as KanbanColumnId);
  }

  createTask(event: Event): void {
    event.preventDefault();
    this.freelancer.addTask({ ...this.newTask });
    this.openModal.set(false);
    this.newTask.title = '';
    this.newTask.description = '';
    this.newTask.clientName = '';
  }
}
