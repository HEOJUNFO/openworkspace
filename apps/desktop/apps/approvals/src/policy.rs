//! The rest of the advanced setup: what happens when nobody can decide or nobody does, the table the results are
//! copied to, and what changed since a version.

use crate::{
    designer::{Designer, Kind},
    edit::{self, is_on, list, text},
    model::{FileList, ReportingSync, TemplateGet},
};
use gpui::{Context, Div, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_api::{Value, approvals::TemplateGetInput};
use ows_client::Api;
use ows_ui::{
    Answer, Calls, Named, Paints, Words,
    drive::ask_files,
    parts::{column, field, part, quiet, row, symbol, toast, toast_problem},
};
use serde_json::json;

/// Where a rule stands in the design, what it is called, and what it may say.
type Rule = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

/// What differs between a version and the design, in words. Only the order of steps and fields means something.
fn changes(before: &Value, now: &Value, cx: &Context<Designer>) -> Vec<String> {
    let mut all = vec![];
    let word = |id: &str| cx.text(id);
    let mut compare = |path: &str, title: SharedString| {
        let (old, new) = (list(before, path), list(now, path));
        let label = |one: &Value| match text(one, "/label") {
            "" => word("approvals.designer.branchTitle"),
            label => label.to_owned().into(),
        };
        let place =
            |all: &[Value], one: &Value| all.iter().position(|other| other["id"] == one["id"]);
        for one in old.iter().filter(|one| place(new, one).is_none()) {
            all.push(format!(
                "{title} \u{b7} {} \u{b7} {}",
                label(one),
                word("approvals.routing.deleted")
            ));
        }
        for (at, one) in new.iter().enumerate() {
            let state = match place(old, one) {
                None => "approvals.routing.added",
                Some(was) if was != at || old[was] != *one => "approvals.routing.modified",
                Some(_) => continue,
            };
            all.push(format!(
                "{title} \u{b7} {} \u{b7} {}",
                label(one),
                word(state)
            ));
        }
    };
    compare("/formSchema/fields", word("approvals.designer.formFields"));
    compare("/chainSpec/nodes", word("approvals.designer.nav.chain"));
    let without = |design: &Value, part: &str, list: &str| {
        let mut part = design[part].clone();
        part[list] = Value::Null;
        part
    };
    let differs = [
        (before["name"] != now["name"], "approvals.designer.name"),
        (
            before["description"] != now["description"],
            "approvals.designer.description",
        ),
        (
            super::designer::rules(&before["specialCases"]) != now["specialCases"],
            "approvals.designer.specialCasesHeading",
        ),
        (
            before["submitterAudience"] != now["submitterAudience"],
            "approvals.routing.who",
        ),
        (
            before["departmentOverrides"] != now["departmentOverrides"],
            "approvals.author.section.departmentOverrides",
        ),
        (
            without(before, "formSchema", "fields") != without(now, "formSchema", "fields"),
            "approvals.designer.formFields",
        ),
        (
            without(before, "chainSpec", "nodes") != without(now, "chainSpec", "nodes"),
            "approvals.designer.nav.chain",
        ),
    ];
    all.extend(
        differs
            .into_iter()
            .filter(|(differs, _)| *differs)
            .map(|(_, id)| word(id).to_string()),
    );
    all
}

impl Designer {
    fn draw_rules(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        const RULES: [Rule; 3] = [
            (
                "approverIsSubmitter",
                "approvals.special.approverIsSubmitter",
                &[
                    ("escalate_next_level", "approvals.special.escalateNext"),
                    ("skip", "approvals.special.skip"),
                ],
            ),
            (
                "duplicateApprover",
                "approvals.special.duplicateApprover",
                &[
                    ("auto_pass", "approvals.special.autoPass"),
                    ("require_each", "approvals.special.requireEach"),
                ],
            ),
            (
                "noApproverFound",
                "approvals.special.noApproverFound",
                &[
                    (
                        "escalate_department_tree",
                        "approvals.special.escalateDeptTree",
                    ),
                    (
                        "route_to_template_admins",
                        "approvals.special.routeTemplateAdmins",
                    ),
                    ("stop_with_reason", "approvals.special.stopWithReason"),
                ],
            ),
        ];
        const LATE: [(&str, &str); 3] = [
            ("escalate_next_level", "approvals.author.toManager"),
            ("reassign_template_admins", "approvals.author.toAdmins"),
            ("expire", "approvals.author.expire"),
        ];
        let choices = RULES.map(|(name, title, words)| {
            let path = format!("/specialCases/{name}");
            field(
                cx.text(title),
                self.word(&path, text(&self.design, &path), words, cx),
                cx,
            )
        });
        let hours = [
            ("remindAfterHours", "approvals.special.remindHours"),
            ("escalateAfterHours", "approvals.special.escalateHours"),
        ];
        let hours = hours.map(|(name, title)| {
            let line = self.line(
                &format!("/specialCases/timeouts/{name}"),
                Kind::Number,
                "",
                window,
                cx,
            );
            field(cx.text(title), line.w(px(110.)), cx)
        });
        let action = "/specialCases/timeouts/action";
        let action = field(
            cx.text("approvals.author.timeoutAction"),
            self.word(action, text(&self.design, action), &LATE, cx),
            cx,
        );
        let number = |name: &str| self.design["specialCases"]["timeouts"][name].as_f64();
        let early = number("escalateAfterHours") <= number("remindAfterHours");
        let wrong = early.then(|| {
            div()
                .text_color(paint.error)
                .child(cx.text("approvals.author.timing"))
        });
        let ticks = [
            (
                "/specialCases/awayDelegate/enabled",
                "approvals.special.awayDelegate",
            ),
            (
                "/specialCases/separationOfDuties/enforceRoleConflicts",
                "approvals.special.enforceSod",
            ),
        ];
        let ticks =
            ticks.map(|(path, word)| self.tick(path, cx.text(word), is_on(&self.design, path), cx));
        let body = column()
            .gap(px(14.))
            .children(choices)
            .child(
                row()
                    .flex_wrap()
                    .items_start()
                    .gap(px(16.))
                    .children(hours)
                    .child(action),
            )
            .children(wrong)
            .children(ticks);
        part(
            cx.text("approvals.designer.specialCasesHeading"),
            Some(cx.text("approvals.author.exceptions")),
            body,
            cx,
        )
    }

    /// The name of the file the results go to, which the design knows only by its id.
    pub fn read_report_file(&mut self, cx: &mut Context<Self>) {
        let id = text(&self.design, "/reportingBaseFileId").to_owned();
        if id.is_empty() {
            return;
        }
        cx.read::<FileList>("report-file", json!({}), move |this, answer, _| {
            let file = answer.into_iter().flatten().find(|file| file.id == id);
            this.report_file = file.map(|file| file.name);
        });
    }
    fn draw_report(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let id = text(&self.design, "/reportingBaseFileId").to_owned();
        let title = cx.text("approvals.designer.reportingHeading");
        let name = match (&self.report_file, id.is_empty()) {
            (Some(name), false) => name.clone().into(),
            (_, true) => cx.text("approvals.designer.none"),
            _ => id.clone().into(),
        };
        let choose = Button::new("report-file")
            .outline()
            .icon(symbol("table"))
            .label(cx.text("approvals.report.choose"))
            .on_click(cx.listener(move |_, _, window, cx| {
                ask_files(
                    title.clone(),
                    false,
                    &["base"],
                    vec![],
                    window,
                    cx,
                    |this: &mut Self, files, _, cx| {
                        if let Some(file) = files.into_iter().next() {
                            this.report_file = Some(file.name);
                            this.put("/reportingBaseFileId", file.id, cx);
                        }
                    },
                );
            }))
            .named("report-file");
        let clear = (!id.is_empty()).then(|| {
            Button::new("no-report-file")
                .ghost()
                .label(cx.text("approvals.action.remove"))
                .on_click(cx.listener(|this, _, _, cx| {
                    // A table is one of its file.
                    this.change(cx, |design| {
                        for path in ["/reportingBaseFileId", "/reportingBaseTableId"] {
                            edit::put(design, path, Some("".into()));
                        }
                    });
                }))
                .named("no-report-file")
        });
        let table = self.line("/reportingBaseTableId", Kind::Text, "", window, cx);
        let sync = self.id.as_ref().filter(|_| !id.is_empty()).map(|_| {
            Button::new("sync-report")
                .outline()
                .icon(symbol("sync"))
                .label(cx.text("approvals.designer.syncNow"))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.sync_report(window, cx)))
                .named("sync-report")
        });
        let body = column()
            .gap(px(12.))
            .child(
                row()
                    .gap(px(10.))
                    .child(div().child(name))
                    .child(choose)
                    .children(clear),
            )
            .child(
                row()
                    .items_end()
                    .gap(px(12.))
                    .child(field(
                        cx.text("approvals.designer.reportingTableId"),
                        table.w(px(260.)),
                        cx,
                    ))
                    .children(sync),
            );
        part(
            cx.text("approvals.designer.reportingHeading"),
            Some(cx.text("approvals.designer.reportingHelp")),
            body,
            cx,
        )
    }
    fn sync_report(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut input =
            json!({ "templateId": self.id, "baseFileId": self.design["reportingBaseFileId"] });
        let table = text(&self.design, "/reportingBaseTableId");
        if !table.is_empty() {
            input["tableId"] = table.into();
        }
        // Syncing writes the table into the template, which makes it a later one. Whoever goes on designing here is
        // not in the way of anyone by that, unless someone changed the template before.
        let revision = self.revision;
        let work = move |api: Api| {
            let of = TemplateGetInput {
                id: text(&input, "/templateId").to_owned(),
            };
            let now = || Ok(Some(api.call::<TemplateGet>(&of)?.template.updated_at));
            let known = now()? == revision;
            let synced = api.call::<ReportingSync>(&input)?;
            Ok((synced, if known { now()? } else { revision }))
        };
        self.busy = true;
        cx.notify();
        cx.work_in(window, work, |this, answer: Answer<_>, window, cx| {
            this.busy = false;
            match answer {
                Ok((synced, revision)) => {
                    let count = synced.synced_count;
                    this.synced(revision, synced.table_id, cx);
                    toast(
                        cx.text_with(
                            "approvals.templates.syncedNotice",
                            &[("count", count.into())],
                        ),
                        window,
                        cx,
                    );
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }

    fn draw_versions(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        let base = self.versions.get(self.compared)?;
        let name = |version: &Value| {
            let number = version["versionNumber"].as_i64().unwrap_or_default();
            format!(
                "{} \u{b7} {}",
                cx.text_with("approvals.versionBadge", &[("version", number.into())]),
                text(version, "/name")
            )
        };
        let choices = self
            .versions
            .iter()
            .enumerate()
            .map(|(at, version)| (at.to_string(), name(version).into()))
            .collect();
        let act = |this: &mut Self, at: String, cx: &mut Context<Self>| {
            this.compared = at.parse().unwrap_or_default();
            cx.notify();
        };
        let choose = self.choice("compare", &self.compared.to_string(), choices, act, cx);
        let changes = changes(base, &self.design, cx);
        let same = changes
            .is_empty()
            .then(|| quiet(cx.text("approvals.routing.same"), cx));
        let changes = changes
            .into_iter()
            .map(|words| div().child(format!("\u{2022} {words}")));
        let body = column()
            .gap(px(10.))
            .child(field(cx.text("approvals.routing.compare"), choose, cx))
            .children(same)
            .child(column().gap(px(4.)).children(changes));
        Some(part(
            cx.text("approvals.designer.versionsHeading"),
            None,
            body,
            cx,
        ))
    }

    pub fn draw_rest(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Div> {
        let rules = self.draw_rules(window, cx);
        let report = self.draw_report(window, cx);
        [rules, report]
            .into_iter()
            .chain(self.draw_versions(cx))
            .collect()
    }
}
