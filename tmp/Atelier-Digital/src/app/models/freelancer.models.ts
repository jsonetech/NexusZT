export type ClientStage = 'lead' | 'contacted' | 'proposal' | 'active' | 'completed' | 'archived';

export interface ClientContact {
  id: string;
  name: string;
  company: string;
  email: string;
  phone: string;
  stage: ClientStage;
  dealValueEur: number;
  serviceInterest: string;
  notes: string;
  lastContactDate: string;
}

export type KanbanColumnId = 'backlog' | 'in_progress' | 'review' | 'completed';

export interface KanbanTask {
  id: string;
  title: string;
  description: string;
  columnId: KanbanColumnId;
  priority: 'low' | 'medium' | 'high' | 'urgent';
  clientName: string;
  dueDate: string;
  estimatedHours: number;
}

export interface HabitItem {
  id: string;
  title: string;
  category: 'deep-work' | 'client-outreach' | 'fitness' | 'learning' | 'finance';
  streakCount: number;
  completedDates: string[]; // YYYY-MM-DD format
  targetDaysPerWeek: number;
}

export interface CalendarEventItem {
  id: string;
  title: string;
  date: string; // YYYY-MM-DD
  time: string; // HH:mm
  type: 'meeting' | 'deadline' | 'launch' | 'invoice';
  clientName: string;
  completed: boolean;
}
