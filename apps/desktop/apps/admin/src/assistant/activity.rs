//! What agents did where people meet and talk: the records of the audit that are about them.

use super::Page;
use crate::{common::*, reporting::event};
pub use ows_api::admin::audit_list::Audit as Record;
use ows_api::admin::{AuditList, AuditListInput};

/// What the records of agents begin with, besides those of an appointment.
const OURS: [&str; 6] = [
    "meet.agent.",
    "chat.agent.",
    "identity.delegation.",
    "identity.activity.",
    "copilot.pendingchange.",
    "copilot.injection.",
];

fn grant(record: &Record) -> Option<String> {
    let operation = record
        .operation
        .as_ref()
        .and_then(|of| of.appointment.clone());
    operation.or_else(|| record.delegation.as_ref()?.grant.clone())
}
pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Record>> {
    cx.new(|cx| {
        Records::<Record>::new(
            |record| record.id.clone(),
            |api, _| {
                let input = AuditListInput {
                    limit: Some(200),
                    ..Default::default()
                };
                let ours = api.call::<AuditList>(&input)?.into_iter().filter(|record| {
                    let appointed = record
                        .operation
                        .as_ref()
                        .is_some_and(|of| of.appointment.is_some());
                    appointed || OURS.iter().any(|head| record.capability.starts_with(head))
                });
                Ok(ours.collect::<Vec<_>>().into())
            },
            window,
            cx,
        )
        .column("admin.copilot.adminControls.when", |record, cx| {
            when(Some(record.at), cx)
        })
        .wide(170.)
        .column("admin.copilot.adminAgents.agent", event::actor)
        .column("admin.copilot.adminControls.capability", |record, _| {
            record.capability.clone().into()
        })
        .column("admin.copilot.adminControls.delegationId", |record, _| {
            grant(record).unwrap_or_else(|| "\u{2014}".into()).into()
        })
        .column("admin.copilot.adminAgents.state", |record, cx| {
            cx.text(&format!("admin.outcome.{}", record.outcome))
        })
        .drawn(event::outcome)
        .wide(120.)
        .searched("ui.search", window, cx)
        .says("history", "admin.copilot.adminControls.activityEmpty", None)
    })
}
