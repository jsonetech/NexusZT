import { ChangeDetectionStrategy, Component, inject, OnDestroy } from '@angular/core';
import { CommonModule } from '@angular/common';
import { MatIconModule } from '@angular/material/icon';
import { FreelancerService } from '../services/freelancer-service';
import { HabitItem } from '../models/freelancer.models';

@Component({
  selector: 'app-habits-view',
  standalone: true,
  imports: [CommonModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="space-y-6">
      <!-- Header Banner -->
      <div class="bg-gradient-to-r from-teal-900/40 via-zinc-900 to-zinc-900 border border-teal-500/20 rounded-2xl p-6 flex flex-col md:flex-row items-start md:items-center justify-between gap-4 shadow-xl">
        <div>
          <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-teal-500/10 border border-teal-500/30 text-teal-400 text-xs font-mono uppercase tracking-wider mb-2">
            <mat-icon class="text-xs w-4 h-4">local_fire_department</mat-icon> Hábitos & Productividad
          </div>
          <h2 class="text-2xl font-bold text-white tracking-tight">Racha de Hábitos y Enfoque Diario</h2>
          <p class="text-zinc-400 text-sm mt-1">Mantén el impulso diario con disciplina en deep work, prospección y finanzas.</p>
        </div>
        <div class="flex items-center gap-3">
          <div class="bg-zinc-800/80 border border-white/10 rounded-xl px-4 py-3 text-right">
            <span class="text-xs text-zinc-400 block font-mono">Hábitos Activos</span>
            <span class="text-xl font-bold text-teal-400 font-mono">{{ freelancer.habits().length }}</span>
          </div>
        </div>
      </div>

      <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <!-- Habits List (2 Cols) -->
        <div class="lg:col-span-2 space-y-4">
          <h3 class="text-lg font-bold text-white flex items-center gap-2">
            <mat-icon class="text-teal-400">check_circle</mat-icon> Rutinas Diarias de Alto Rendimiento
          </h3>

          <div class="space-y-3">
            @for (habit of freelancer.habits(); track habit.id) {
              <div class="bg-zinc-900/80 border border-white/10 rounded-2xl p-5 flex items-center justify-between gap-4 hover:border-teal-500/40 transition-all shadow-lg">
                <div class="flex items-center gap-4">
                  <button
                    type="button"
                    (click)="freelancer.toggleHabitToday(habit.id)"
                    [class]="'w-12 h-12 rounded-xl border flex items-center justify-center transition-all cursor-pointer ' + (isCompletedToday(habit) ? 'bg-teal-500 border-teal-400 text-zinc-950 shadow-lg shadow-teal-500/30' : 'bg-zinc-800 border-white/10 text-zinc-500 hover:border-white/30')"
                    aria-label="Completar hábito"
                  >
                    <mat-icon class="text-xl">{{ isCompletedToday(habit) ? 'check' : 'radio_button_unfilled' }}</mat-icon>
                  </button>
                  <div>
                    <h4 class="text-base font-bold text-white">{{ habit.title }}</h4>
                    <div class="flex items-center gap-3 mt-1 text-xs text-zinc-400 font-mono">
                      <span class="inline-flex items-center gap-1 text-amber-400">
                        <mat-icon class="text-sm w-4 h-4">local_fire_department</mat-icon> {{ habit.streakCount }} días de racha
                      </span>
                      <span>•</span>
                      <span>Meta: {{ habit.targetDaysPerWeek }} días/sem</span>
                    </div>
                  </div>
                </div>

                <div class="text-right">
                  <span class="text-xs font-mono px-3 py-1 rounded-full bg-zinc-800 text-teal-300 border border-white/5 uppercase">
                    {{ habit.category }}
                  </span>
                </div>
              </div>
            }
          </div>
        </div>

        <!-- Pomodoro Focus Timer (1 Col) -->
        <div class="bg-zinc-900/80 border border-white/10 rounded-2xl p-6 flex flex-col justify-between shadow-xl">
          <div>
            <div class="flex items-center justify-between pb-3 border-b border-white/10 mb-6">
              <h3 class="text-base font-bold text-white flex items-center gap-2">
                <mat-icon class="text-teal-400">timer</mat-icon> Temporizador Deep Work
              </h3>
              <span class="text-xs font-mono px-2 py-0.5 rounded bg-teal-500/10 text-teal-400 border border-teal-500/30">
                Pomodoro
              </span>
            </div>

            <div class="text-center py-6">
              <div class="text-6xl font-black text-white font-mono tracking-wider mb-2">
                {{ formatTimer() }}
              </div>
              <span class="text-xs text-zinc-400 uppercase font-mono tracking-widest">
                {{ timerMode === 'work' ? 'Modo Enfoque Profundo' : 'Descanso Merecido' }}
              </span>
            </div>
          </div>

          <div class="space-y-3 pt-6 border-t border-white/10">
            <div class="grid grid-cols-2 gap-2">
              <button
                type="button"
                (click)="toggleTimer()"
                [class]="'w-full py-3 rounded-xl font-bold text-sm flex items-center justify-center gap-2 transition-all cursor-pointer ' + (isTimerRunning ? 'bg-amber-600 hover:bg-amber-500 text-white shadow-lg shadow-amber-600/20' : 'bg-teal-600 hover:bg-teal-500 text-white shadow-lg shadow-teal-600/20')"
              >
                <mat-icon>{{ isTimerRunning ? 'pause' : 'play_arrow' }}</mat-icon>
                {{ isTimerRunning ? 'Pausar' : 'Iniciar' }}
              </button>
              <button
                type="button"
                (click)="resetTimer()"
                class="w-full py-3 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-xl font-medium text-sm flex items-center justify-center gap-2 cursor-pointer"
              >
                <mat-icon class="text-sm">restart_alt</mat-icon> Reiniciar
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  `,
})
export class HabitsView implements OnDestroy {
  readonly freelancer = inject(FreelancerService);

  timerSeconds = 25 * 60;
  isTimerRunning = false;
  timerMode: 'work' | 'break' = 'work';
  private timerInterval: ReturnType<typeof setInterval> | null = null;

  ngOnDestroy(): void {
    if (this.timerInterval) clearInterval(this.timerInterval);
  }

  isCompletedToday(habit: HabitItem): boolean {
    const today = new Date().toISOString().slice(0, 10);
    return habit.completedDates.includes(today);
  }

  formatTimer(): string {
    const mins = Math.floor(this.timerSeconds / 60);
    const secs = this.timerSeconds % 60;
    return `${mins.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`;
  }

  toggleTimer(): void {
    if (this.isTimerRunning) {
      if (this.timerInterval) clearInterval(this.timerInterval);
      this.isTimerRunning = false;
    } else {
      this.isTimerRunning = true;
      this.timerInterval = setInterval(() => {
        if (this.timerSeconds > 0) {
          this.timerSeconds--;
        } else {
          if (this.timerInterval) clearInterval(this.timerInterval);
          this.isTimerRunning = false;
        }
      }, 1000);
    }
  }

  resetTimer(): void {
    if (this.timerInterval) clearInterval(this.timerInterval);
    this.isTimerRunning = false;
    this.timerSeconds = this.timerMode === 'work' ? 25 * 60 : 5 * 60;
  }
}
