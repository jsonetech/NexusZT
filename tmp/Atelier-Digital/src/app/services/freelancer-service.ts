import { Injectable, signal, computed, inject } from '@angular/core';
import { ClientContact, KanbanTask, HabitItem, CalendarEventItem, KanbanColumnId, ClientStage } from '../models/freelancer.models';
import { GrowthService } from './growth-service';

@Injectable({
  providedIn: 'root',
})
export class FreelancerService {
  private readonly growth = inject(GrowthService);

  private readonly STORAGE_KEY_CRM = 'kitkraft_crm_clients_v1';
  private readonly STORAGE_KEY_KANBAN = 'kitkraft_kanban_tasks_v1';
  private readonly STORAGE_KEY_HABITS = 'kitkraft_habits_v1';
  private readonly STORAGE_KEY_CALENDAR = 'kitkraft_calendar_v1';

  // --- CRM State ---
  readonly clients = signal<ClientContact[]>(this.loadCrm());

  // --- Kanban State ---
  readonly tasks = signal<KanbanTask[]>(this.loadKanban());

  // --- Habits State ---
  readonly habits = signal<HabitItem[]>(this.loadHabits());

  // --- Calendar State ---
  readonly calendarEvents = signal<CalendarEventItem[]>(this.loadCalendar());

  // --- Computed Metrics ---
  readonly totalPipelineValue = computed(() =>
    this.clients().reduce((sum, c) => sum + (c.stage !== 'archived' ? c.dealValueEur : 0), 0)
  );

  readonly activeClientsCount = computed(() =>
    this.clients().filter((c) => c.stage === 'active').length
  );

  readonly completedTasksCount = computed(() =>
    this.tasks().filter((t) => t.columnId === 'completed').length
  );

  // --- Persistence Helpers ---
  private loadCrm(): ClientContact[] {
    const raw = localStorage.getItem(this.STORAGE_KEY_CRM);
    if (raw) {
      try {
        return JSON.parse(raw);
      } catch {
        // ignore parse error
      }
    }
    return [
      {
        id: 'cl-1',
        name: 'Valeria Sotomayor',
        company: 'Vanguard Academy',
        email: 'valeria@vanguard.edu',
        phone: '+34 600 123 456',
        stage: 'active',
        dealValueEur: 2850,
        serviceInterest: 'Brand Kit + Workbook System',
        notes: 'Requiere entrega de diseño en formato Canva y PDF interactivo antes del viernes.',
        lastContactDate: '2026-12-12',
      },
      {
        id: 'cl-2',
        name: 'Mateo Fernández',
        company: 'Fintech Nexus',
        email: 'mateo@nexusfin.io',
        phone: '+34 611 987 654',
        stage: 'proposal',
        dealValueEur: 4500,
        serviceInterest: 'Playbook Estratégico y Pitch Deck',
        notes: 'Enviada propuesta económica. Pendiente de aprobación por comité directivo.',
        lastContactDate: '2026-12-13',
      },
      {
        id: 'cl-3',
        name: 'Lucia Mondragón',
        company: 'Botanica Studio',
        email: 'lucia@botanicastudio.com',
        phone: '+34 622 334 556',
        stage: 'lead',
        dealValueEur: 1200,
        serviceInterest: 'Cosmetic Label Bundle',
        notes: 'Interesada en branding minimalista para línea de cosmética natural.',
        lastContactDate: '2026-12-14',
      },
    ];
  }

  private saveCrm(items: ClientContact[]): void {
    localStorage.setItem(this.STORAGE_KEY_CRM, JSON.stringify(items));
    this.clients.set(items);
  }

  private loadKanban(): KanbanTask[] {
    const raw = localStorage.getItem(this.STORAGE_KEY_KANBAN);
    if (raw) {
      try {
        return JSON.parse(raw);
      } catch {
        // ignore parse error
      }
    }
    return [
      {
        id: 'tsk-1',
        title: 'Diseñar paleta de colores y tipografías Vanguard',
        description: 'Definir tokens OKLCH y tipografías editoriales para la academia.',
        columnId: 'completed',
        priority: 'urgent',
        clientName: 'Valeria Sotomayor',
        dueDate: '2026-12-10',
        estimatedHours: 4,
      },
      {
        id: 'tsk-2',
        title: 'Maquetar Workbook interactivo 60 páginas',
        description: 'Estructurar módulos de ejercicios y cuadros de mando en PDF.',
        columnId: 'in_progress',
        priority: 'high',
        clientName: 'Valeria Sotomayor',
        dueDate: '2026-12-16',
        estimatedHours: 12,
      },
      {
        id: 'tsk-3',
        title: 'Preparar slides de presentación pitch deck',
        description: 'Estructura de 18 slides con propuesta de valor y proyecciones.',
        columnId: 'backlog',
        priority: 'medium',
        clientName: 'Mateo Fernández',
        dueDate: '2026-12-20',
        estimatedHours: 8,
      },
    ];
  }

  private saveKanban(items: KanbanTask[]): void {
    localStorage.setItem(this.STORAGE_KEY_KANBAN, JSON.stringify(items));
    this.tasks.set(items);
  }

  private loadHabits(): HabitItem[] {
    const raw = localStorage.getItem(this.STORAGE_KEY_HABITS);
    if (raw) {
      try {
        return JSON.parse(raw);
      } catch {
        // ignore parse error
      }
    }
    const today = new Date().toISOString().slice(0, 10);
    return [
      {
        id: 'hab-1',
        title: 'Bloque de Deep Work (2 horas)',
        category: 'deep-work',
        streakCount: 5,
        completedDates: [today],
        targetDaysPerWeek: 5,
      },
      {
        id: 'hab-2',
        title: 'Prospección de Leads & Outreach',
        category: 'client-outreach',
        streakCount: 3,
        completedDates: [today],
        targetDaysPerWeek: 4,
      },
      {
        id: 'hab-3',
        title: 'Revisión de Flujo de Caja y Métricas',
        category: 'finance',
        streakCount: 2,
        completedDates: [],
        targetDaysPerWeek: 2,
      },
    ];
  }

  private saveHabits(items: HabitItem[]): void {
    localStorage.setItem(this.STORAGE_KEY_HABITS, JSON.stringify(items));
    this.habits.set(items);
  }

  private loadCalendar(): CalendarEventItem[] {
    const raw = localStorage.getItem(this.STORAGE_KEY_CALENDAR);
    if (raw) {
      try {
        return JSON.parse(raw);
      } catch {
        // ignore parse error
      }
    }
    const today = new Date().toISOString().slice(0, 10);
    return [
      {
        id: 'cal-1',
        title: 'Kickoff Call con Valeria Sotomayor',
        date: today,
        time: '10:00',
        type: 'meeting',
        clientName: 'Valeria Sotomayor',
        completed: true,
      },
      {
        id: 'cal-2',
        title: 'Entrega Final Workbook Vanguard',
        date: '2026-12-16',
        time: '18:00',
        type: 'deadline',
        clientName: 'Valeria Sotomayor',
        completed: false,
      },
      {
        id: 'cal-3',
        title: 'Revisión Propuesta Fintech Nexus',
        date: '2026-12-18',
        time: '12:30',
        type: 'meeting',
        clientName: 'Mateo Fernández',
        completed: false,
      },
    ];
  }

  private saveCalendar(items: CalendarEventItem[]): void {
    localStorage.setItem(this.STORAGE_KEY_CALENDAR, JSON.stringify(items));
    this.calendarEvents.set(items);
  }

  // --- CRM Actions & Growth Wiring ---
  addClient(client: Omit<ClientContact, 'id'>): void {
    const newItem: ClientContact = {
      ...client,
      id: 'cl-' + Date.now(),
    };
    this.saveCrm([newItem, ...this.clients()]);
    this.growth.trackRealEvent('site-atelier', 'lead_download', { path: '/crm/clients' });
  }

  updateClientStage(id: string, stage: ClientStage): void {
    const updated = this.clients().map((c) => (c.id === id ? { ...c, stage } : c));
    this.saveCrm(updated);
    if (stage === 'completed' || stage === 'active') {
      this.growth.trackRealEvent('site-atelier', 'purchase', { path: '/crm/pipeline' });
    }
  }

  deleteClient(id: string): void {
    const updated = this.clients().filter((c) => c.id !== id);
    this.saveCrm(updated);
  }

  // --- Kanban Actions & Growth Wiring ---
  addTask(task: Omit<KanbanTask, 'id'>): void {
    const newItem: KanbanTask = {
      ...task,
      id: 'tsk-' + Date.now(),
    };
    this.saveKanban([newItem, ...this.tasks()]);
    this.growth.trackRealEvent('site-atelier', 'page_view', { path: '/kanban/tasks' });
  }

  updateTaskColumn(id: string, columnId: KanbanColumnId): void {
    const updated = this.tasks().map((t) => (t.id === id ? { ...t, columnId } : t));
    this.saveKanban(updated);
    if (columnId === 'completed') {
      this.growth.trackRealEvent('site-atelier', 'checkout_start', { path: '/kanban/completed' });
    }
  }

  deleteTask(id: string): void {
    const updated = this.tasks().filter((t) => t.id !== id);
    this.saveKanban(updated);
  }

  // --- Habit Actions & Growth Wiring ---
  toggleHabitToday(id: string): void {
    const today = new Date().toISOString().slice(0, 10);
    const updated = this.habits().map((h) => {
      if (h.id === id) {
        const hasToday = h.completedDates.includes(today);
        const completedDates = hasToday
          ? h.completedDates.filter((d) => d !== today)
          : [...h.completedDates, today];
        const streakCount = hasToday ? Math.max(0, h.streakCount - 1) : h.streakCount + 1;
        return { ...h, completedDates, streakCount };
      }
      return h;
    });
    this.saveHabits(updated);
    this.growth.trackRealEvent('site-atelier', 'page_view', { path: '/habits/streak' });
  }

  // --- Calendar Actions & Growth Wiring ---
  addCalendarEvent(event: Omit<CalendarEventItem, 'id' | 'completed'>): void {
    const newItem: CalendarEventItem = {
      ...event,
      id: 'cal-' + Date.now(),
      completed: false,
    };
    this.saveCalendar([...this.calendarEvents(), newItem]);
    this.growth.trackRealEvent('site-atelier', 'page_view', { path: '/calendar/events' });
  }

  toggleCalendarEvent(id: string): void {
    const updated = this.calendarEvents().map((e) => (e.id === id ? { ...e, completed: !e.completed } : e));
    this.saveCalendar(updated);
  }
}
