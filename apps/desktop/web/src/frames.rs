//! Where a Site is drawn from. A Site's pages run in frames of an origin of their own, so that they reach nothing of the
//! workspace (docs/design/sites.md, section 4), and a view that shows one has to allow that origin beside its own.

use gpui::{App, Task};
use ows_ui::{Answer, Workspace, work::aside};
use serde_json::{Value, json};

/// The origins for [`crate::WebPage::framing`], as the workspace names them for this person: of the published site, or
/// of the draft for those who may see it. Empty when there is nothing to show yet.
pub fn origins_of_site(site: &str, cx: &App) -> Task<Vec<String>> {
    let api = Workspace::of(cx).api.clone();
    let input = json!({ "site": site });
    let asked = aside(move || {
        let published: Answer<Value> = api.post("/workspace-api/sites/frame", &input);
        let shown = published
            .or_else(|_| api.call_value("sites.preview.create", &input))
            .unwrap_or_default();
        let origin = shown["origin"].as_str().or(shown["url"].as_str());
        origin.map(str::to_owned).into_iter().collect()
    });
    cx.background_executor()
        .spawn(async move { asked.await.unwrap_or_default() })
}
