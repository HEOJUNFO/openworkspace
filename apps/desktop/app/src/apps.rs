//! The apps of the client, in the order of the rail. An app is a crate of its own under `apps/desktop/apps`.

use ows_ui::Entry;

pub fn all() -> Vec<Entry> {
    vec![
        ows_workbench::entry(),
        ows_chat::entry(),
        ows_mail::entry(),
        ows_meet::entry(),
        ows_calendar::entry(),
        ows_todos::entry(),
        ows_drive::entry(),
        ows_sync_folder::entry(),
        ows_files::entry(),
        ows_knowledge::entry(),
        ows_contacts::entry(),
        ows_groups::entry(),
        ows_copilot::copilot(),
        ows_copilot::agent(),
        ows_agents::agents(),
        ows_agents::connect(),
        ows_agents::learning(),
        ows_approvals::entry(),
        ows_projects::entry(),
        ows_flows::entry(),
        ows_forms::entry(),
        ows_sites::entry(),
        ows_sites::company_entry(),
        ows_notices::entry(),
        ows_admin::entry(),
        ows_admin::security(),
    ]
}

/// What apps begin when the client starts, before a window opens.
pub fn begin(cx: &mut gpui::App) {
    ows_sync_folder::begin(cx);
    ows_copilot::begin(cx);
}
