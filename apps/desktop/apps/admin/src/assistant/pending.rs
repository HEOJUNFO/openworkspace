//! What waits for a person's word before it is done: the drafts agents work in, and the content that tried to give
//! them orders.

use super::Page;
use crate::common::*;
use ows_api::{
    copilot::{
        InjectionClear, InjectionClearInput, InjectionList, InjectionListInput,
        injection_list::Injection,
    },
    office::{WorktreeStorageOutput as Drafts, WorktreeSweepstale, WorktreeSweepstaleInput},
};

pub fn flags(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Injection>> {
    let clear = on_one(cx, |board: &mut Page, flag: Injection, window, cx| {
        let hint = cx.text("admin.copilot.adminControls.pending.clearReasonPlaceholder");
        let form = Form::new(window, cx, |form| {
            form.note("admin.assistant.clearLead")
                .lines("reason", "admin.assistant.reason", "")
                .hint(hint)
                .needed();
        });
        let label = "admin.copilot.adminControls.pending.clearAction";
        let ask = Ask {
            danger: true,
            ..asking(label, label, cx)
        };
        let said = "admin.copilot.adminControls.pending.clearedNotice";
        board.ask(ask, form, said, window, cx, move |api, given| {
            api.call::<InjectionClear>(&InjectionClearInput {
                id: flag.id.clone(),
                reason: given.text("reason"),
            })
        });
    });
    cx.new(|cx| {
        Records::<Injection>::new(
            |flag| flag.id.clone(),
            |api, _| {
                let flags = api.call::<InjectionList>(&InjectionListInput::default())?;
                Ok(flags.into())
            },
            window,
            cx,
        )
        .column(
            "admin.copilot.adminControls.pending.sourceCol",
            |flag, _| format!("{} \u{b7} {}", flag.source_kind, flag.source_id).into(),
        )
        .drawn(|flag, cx| {
            let source = format!("{} \u{b7} {}", flag.source_kind, flag.source_id);
            two(source, when(Some(flag.flagged_at), cx), cx)
        })
        .column("admin.copilot.adminControls.pending.rulesCol", |flag, _| {
            flag.matched_rules.join(", ").into()
        })
        .column(
            "admin.copilot.adminControls.pending.excerptCol",
            |flag, _| flag.excerpt_redacted.clone().into(),
        )
        .column("admin.copilot.adminAgents.state", |flag, cx| {
            cx.text(&format!("admin.copilot.adminControls.flag.{}", flag.status))
        })
        .drawn(|flag, cx| {
            let waits = flag.status == "flagged";
            let words = cx.text(&format!("admin.copilot.adminControls.flag.{}", flag.status));
            let chip = chip_in(words, if waits { Tone::Look } else { Tone::Good }, cx);
            let reason = flag
                .clear_reason
                .clone()
                .map(|reason| quiet(reason, cx).truncate());
            column()
                .items_start()
                .child(chip)
                .children(reason)
                .into_any_element()
        })
        .wide(150.)
        .searched("ui.search", window, cx)
        .act(
            "clear",
            "check",
            "admin.copilot.adminControls.pending.clearAction",
            clear,
        )
        .may(|flag, _| flag.status == "flagged")
        .says(
            "shield",
            "admin.copilot.adminControls.pending.injectionEmpty",
            None,
        )
    })
}

pub fn draw(board: &Page, drafts: Option<&Drafts>, cx: &mut Context<Page>) -> Parts {
    let title = cx.text("admin.copilot.adminControls.pending.storageHeading");
    let mut actions = vec![];
    let summary = match drafts {
        Some(drafts) => {
            let label = "admin.copilot.adminControls.pending.runSweep";
            actions.push(also("sweep", label, cx, sweep));
            let size = ows_ui::when::size(drafts.total_bytes);
            let given = [
                ("bytes", size.into()),
                ("active", drafts.active_count.into()),
                ("stale", drafts.stale_count.into()),
            ];
            cx.text_with("admin.copilot.adminControls.pending.storageSummary", &given)
        }
        None => cx.text("admin.copilot.adminControls.pending.storageUnavailable"),
    };
    let storage = block(title, None, actions, cx).child(quiet(summary, cx));
    let title = cx.text("admin.copilot.adminControls.pending.injectionHeading");
    let lead = cx.text("admin.copilot.adminControls.pending.injectionLead");
    let flags = block(title, Some(lead), vec![], cx);
    let flags = flags.child(div().h(px(320.)).child(board.sheet.flags.clone()));
    vec![storage.into_any_element(), flags.into_any_element()]
}
fn sweep(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let ask = Ask {
        danger: true,
        ..asking(
            "admin.assistant.sweepTitle",
            "admin.copilot.adminControls.pending.runSweep",
            cx,
        )
    };
    let form = Form::new(window, cx, |form| {
        form.note("admin.assistant.sweepLead");
    });
    let work =
        |api: &Api, _: &Given| api.call::<WorktreeSweepstale>(&WorktreeSweepstaleInput::default());
    board.ask_then(ask, form, window, cx, work, |_, done, window, cx| {
        let given = [
            ("checked", done.checked.into()),
            ("reminded", done.reminded.into()),
            ("discarded", done.discarded.into()),
        ];
        toast(
            cx.text_with("admin.copilot.adminControls.pending.sweepDone", &given),
            window,
            cx,
        );
    });
}
