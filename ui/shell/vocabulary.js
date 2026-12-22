// Label resolution for the shell: the active profile's vocabulary first, then
// the generic English system text, then the key itself. Keys are generic UI
// keys (blueprint UI §6.1); industry wording only ever lives in the profile.

/** Generic system text; a profile may override any of it through `[vocabulary]`. */
export const SYSTEM_TEXT = Object.freeze({
  "shell.brand": "NEXUS-ZT",
  "shell.nav": "Sections",
  "shell.commands": "Commands",
  "shell.command_placeholder": "Search commands",
  "shell.command_empty": "No matching command",
  "shell.notifications": "Notifications",
  "shell.dismiss": "Dismiss",
  "shell.logout": "Sign out",
  "shell.settings": "Settings",
  "shell.all": "All",
  "grid.label": "Dashboard",
  "grid.toolbar": "Layout",
  "grid.locked": "Locked",
  "grid.required": "Required",
  "grid.move": "Move",
  "grid.resize": "Resize",
  "grid.readonly": "The layout is read-only; use Edit layout to move widgets.",
  "grid.blocked": "Blocked by a locked widget.",
  "grid.desktop_only": "Positions are edited on the desktop breakpoint.",
  "grid.no_changes": "No pending changes.",
  "grid.cancelled": "Changes discarded.",
  "grid.edit": "Edit layout",
  "grid.edit_hint": "Drag a widget by its header, resize from the corner, or use the keyboard.",
  "grid.save": "Save",
  "grid.saving": "Saving...",
  "grid.saved": "Layout saved.",
  "grid.save_failed": "The layout could not be saved:",
  "grid.load_failed": "The layout could not be loaded:",
  "grid.cancel": "Cancel",
  "grid.reset": "Reset to the profile layout",
  "grid.reset_done": "Layout reset to the profile default.",
  "grid.export": "Export",
  "grid.exported": "Layout exported.",
  "grid.import": "Import",
  "grid.imported": "Layout imported.",
  "grid.import_bad_json": "The file is not a layout JSON document.",
  "grid.source": "Source:",
  "grid.hidden": "Widgets not available in this profile:",
  "grid.discard_confirm": "Discard unsaved layout changes?",
  "grid.widget": "widget",
  "widget.error": "This widget failed to render",
  "widget.retry": "Retry",
  "widget.empty": "No renderer is available for this widget in this build.",
  "widget.config": "Configuration",
  "layout.source.user": "Your layout",
  "layout.source.role": "Role layout",
  "layout.source.profile": "Profile layout",
  "layout.source.legacy": "Legacy layout",
  "layout.hidden.capability_not_enabled": "not enabled by this profile",
  "layout.hidden.role_not_admitted": "not available for your role",
  "layout.hidden.unknown_widget": "not in the widget catalog",
  "command.edit_layout": "Edit layout",
  "command.reset_layout": "Reset to the profile layout",
  "command.export_layout": "Export layout",
  "command.import_layout": "Import layout",
});

/**
 * Returns `translate(key, fallback)`: the profile's vocabulary, then the system
 * text, then the caller's fallback, then the key.
 */
export function createVocab(vocabulary = {}) {
  const profile = vocabulary && typeof vocabulary === "object" ? vocabulary : {};
  return (key, fallback) => {
    if (Object.hasOwn(profile, key)) return profile[key];
    if (Object.hasOwn(SYSTEM_TEXT, key)) return SYSTEM_TEXT[key];
    return fallback ?? key;
  };
}
