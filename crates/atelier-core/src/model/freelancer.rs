//! Freelancer workspace: CRM, kanban, habits, and calendar.
//!
//! Ports every exported type of `freelancer.models.ts`.

use serde::{Deserialize, Serialize};

/// Stage of a client in the CRM pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClientStage {
    /// Lead.
    #[serde(rename = "lead")]
    Lead,
    /// Contacted.
    #[serde(rename = "contacted")]
    Contacted,
    /// Proposal sent.
    #[serde(rename = "proposal")]
    Proposal,
    /// Active engagement.
    #[serde(rename = "active")]
    Active,
    /// Completed engagement.
    #[serde(rename = "completed")]
    Completed,
    /// Archived.
    #[serde(rename = "archived")]
    Archived,
}

/// CRM client contact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientContact {
    /// Stable identifier.
    pub id: String,
    /// Contact name.
    pub name: String,
    /// Company.
    pub company: String,
    /// Email address.
    pub email: String,
    /// Phone number.
    pub phone: String,
    /// Pipeline stage.
    pub stage: ClientStage,
    /// Deal value in euros.
    pub deal_value_eur: f64,
    /// Service the client is interested in.
    pub service_interest: String,
    /// Free-form notes.
    pub notes: String,
    /// Date of the last contact.
    pub last_contact_date: String,
}

/// Kanban column identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KanbanColumnId {
    /// Backlog.
    #[serde(rename = "backlog")]
    Backlog,
    /// In progress.
    #[serde(rename = "in_progress")]
    InProgress,
    /// Review.
    #[serde(rename = "review")]
    Review,
    /// Completed.
    #[serde(rename = "completed")]
    Completed,
}

/// Priority of a kanban task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KanbanPriority {
    /// Low.
    #[serde(rename = "low")]
    Low,
    /// Medium.
    #[serde(rename = "medium")]
    Medium,
    /// High.
    #[serde(rename = "high")]
    High,
    /// Urgent.
    #[serde(rename = "urgent")]
    Urgent,
}

/// Kanban task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KanbanTask {
    /// Stable identifier.
    pub id: String,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Column the task belongs to.
    pub column_id: KanbanColumnId,
    /// Priority.
    pub priority: KanbanPriority,
    /// Client name.
    pub client_name: String,
    /// Due date.
    pub due_date: String,
    /// Estimated hours.
    pub estimated_hours: f64,
}

/// Category of a habit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HabitCategory {
    /// Deep work.
    #[serde(rename = "deep-work")]
    DeepWork,
    /// Client outreach.
    #[serde(rename = "client-outreach")]
    ClientOutreach,
    /// Fitness.
    #[serde(rename = "fitness")]
    Fitness,
    /// Learning.
    #[serde(rename = "learning")]
    Learning,
    /// Finance.
    #[serde(rename = "finance")]
    Finance,
}

/// Habit track record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitItem {
    /// Stable identifier.
    pub id: String,
    /// Title.
    pub title: String,
    /// Category.
    pub category: HabitCategory,
    /// Current streak count.
    pub streak_count: f64,
    /// Completed dates, `YYYY-MM-DD`.
    pub completed_dates: Vec<String>,
    /// Weekly target.
    pub target_days_per_week: f64,
}

/// Event kind of a calendar entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CalendarEventType {
    /// Meeting.
    #[serde(rename = "meeting")]
    Meeting,
    /// Deadline.
    #[serde(rename = "deadline")]
    Deadline,
    /// Launch.
    #[serde(rename = "launch")]
    Launch,
    /// Invoice.
    #[serde(rename = "invoice")]
    Invoice,
}

/// Calendar event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventItem {
    /// Stable identifier.
    pub id: String,
    /// Title.
    pub title: String,
    /// Date, `YYYY-MM-DD`.
    pub date: String,
    /// Time, `HH:mm`.
    pub time: String,
    /// Event kind; the source field is named `type`.
    #[serde(rename = "type")]
    pub event_type: CalendarEventType,
    /// Client name.
    pub client_name: String,
    /// Whether the event is completed.
    pub completed: bool,
}
