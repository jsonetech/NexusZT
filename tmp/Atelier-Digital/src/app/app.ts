import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { StudioState } from './services/studio-state';
import { StudioWorkspace } from './components/studio-workspace';
import { CatalogView } from './components/catalog-view';
import { StylesAtlasView } from './components/styles-atlas-view';
import { MatrixBundlesView } from './components/matrix-bundles-view';
import { GrowthView } from './components/growth-view';
import { LibraryView } from './components/library-view';
import { CrmView } from './components/crm-view';
import { KanbanView } from './components/kanban-view';
import { HabitsView } from './components/habits-view';
import { CalendarView } from './components/calendar-view';
import { ExportModal } from './components/export-modal';
import { WorkspaceView } from './models/studio.models';

@Component({
  selector: 'app-root',
  imports: [
    MatIconModule,
    StudioWorkspace,
    CatalogView,
    StylesAtlasView,
    MatrixBundlesView,
    GrowthView,
    LibraryView,
    CrmView,
    KanbanView,
    HabitsView,
    CalendarView,
    ExportModal,
  ],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './app.html',
  styleUrl: './app.css',
})
export class App {
  readonly state = inject(StudioState);
  readonly mobileMenuOpen = signal(false);

  readonly navItems: { id: WorkspaceView; label: string }[] = [
    { id: 'studio', label: 'Estudio' },
    { id: 'catalog', label: 'Catálogo' },
    { id: 'styles', label: 'Estilos' },
    { id: 'matrix', label: 'Matriz' },
    { id: 'growth', label: 'Growth' },
    { id: 'library', label: 'Biblioteca' },
    { id: 'crm', label: 'CRM' },
    { id: 'kanban', label: 'Kanban' },
    { id: 'habits', label: 'Hábitos' },
    { id: 'calendar', label: 'Calendario' },
  ];

  navigate(view: WorkspaceView): void {
    this.state.setView(view);
    this.mobileMenuOpen.set(false);
  }
}
