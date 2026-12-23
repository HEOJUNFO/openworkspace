//! Account, Domains: the domains the organization holds, and the record that proves each.

use crate::common::*;
use ows_api::organization::{
    DomainAdd, DomainAddInput, DomainList, DomainListInput, DomainRemove, DomainRemoveInput,
    DomainVerify, DomainVerifyInput, domain_list::Domain,
};

pub struct Domains {
    list: Entity<Records<Domain>>,
}

impl Made for Domains {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let verify = on_one(cx, |board: &mut Board<Self>, domain: Domain, window, cx| {
            board.act("admin.domains.verified", window, cx, move |api| {
                let domain = domain.domain.clone();
                api.call::<DomainVerify>(&DomainVerifyInput { domain })
            });
        });
        let record = on_one(cx, |_: &mut Board<Self>, domain: Domain, window, cx| {
            show_record(&domain, window, cx);
        });
        let opened = on(cx, |_: &mut Board<Self>, domain: Domain, window, cx| {
            show_record(&domain, window, cx);
        });
        let remove = on_one(cx, |board: &mut Board<Self>, domain: Domain, window, cx| {
            let words = (
                with(
                    "admin.organization.domains.removeTitle",
                    "domain",
                    &domain.domain,
                    cx,
                ),
                cx.text("admin.organization.domains.removeLead"),
                cx.text("admin.organization.domains.remove"),
            );
            board.sure(
                words,
                true,
                "admin.domains.removed",
                window,
                cx,
                move |api| {
                    let domain = domain.domain.clone();
                    api.call::<DomainRemove>(&DomainRemoveInput { domain })
                },
            );
        });
        let list = cx.new(|cx| {
            Records::<Domain>::new(
                |domain| domain.domain.clone(),
                |api, _| Ok(api.call::<DomainList>(&DomainListInput {})?.into()),
                window,
                cx,
            )
            .column("admin.organization.domains.domain", |domain, _| {
                domain.domain.clone().into()
            })
            .wide(240.)
            .column("admin.organization.status", |domain, cx| {
                match domain.verified_at {
                    Some(at) => {
                        let date = day(Some(at), cx);
                        with("admin.organization.domains.verifiedOn", "date", date, cx)
                    }
                    None => cx.text("admin.organization.domains.unverified"),
                }
            })
            .drawn(|domain, cx| match domain.verified_at {
                Some(at) => {
                    let date = day(Some(at), cx);
                    let words = with("admin.organization.domains.verifiedOn", "date", date, cx);
                    chip_in(words, Tone::Good, cx)
                }
                None => chip_in(
                    cx.text("admin.organization.domains.unverified"),
                    Tone::Look,
                    cx,
                ),
            })
            .wide(210.)
            .column("admin.organization.domains.record", |domain, _| {
                domain.record.clone().unwrap_or_default().into()
            })
            .act(
                "record",
                "content_copy",
                "admin.organization.domains.copy",
                record,
            )
            .act(
                "verify",
                "check_circle",
                "admin.organization.domains.verify",
                verify,
            )
            .may(|domain, _| domain.verified_at.is_none())
            .act(
                "remove",
                "delete",
                "admin.organization.domains.remove",
                remove,
            )
            .opens(move |domain, window, cx| opened(domain.clone(), window, cx))
            .says("domain", "admin.organization.domains.none", None)
            .follows(&["organization.domain"], cx)
        });
        Self { list }
    }
}

fn show_record(domain: &Domain, window: &mut Window, cx: &mut App) {
    let record = domain.record.clone().unwrap_or_default();
    handed(
        domain.domain.clone(),
        cx.text("admin.organization.domains.addLead"),
        vec![("record", "admin.organization.domains.record", record)],
        window,
        cx,
    );
}
fn add(board: &mut Board<Domains>, window: &mut Window, cx: &mut Context<Board<Domains>>) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.domains.addLead")
            .line("domain", "admin.organization.domains.domain", "")
            .needed()
            .hint("example.com");
    });
    let label = "admin.organization.domains.add";
    let ask = asking(label, label, cx);
    let work = |api: &Api, given: &Given| {
        let domain = given.text("domain");
        api.call::<DomainAdd>(&DomainAddInput { domain })
    };
    board.ask_then(ask, form, window, cx, work, |_, added, window, cx| {
        let record = added.record.unwrap_or_default();
        handed(
            added.domain,
            cx.text("admin.organization.domains.addLead"),
            vec![("record", "admin.organization.domains.record", record)],
            window,
            cx,
        );
    });
}

impl Sheet for Domains {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.organization.domains.title")
    }
    fn actions(_: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![first(
            "add-domain",
            "admin.organization.domains.add",
            cx,
            add,
        )]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let above = vec![lead("admin.organization.domains.lead", cx)];
        filling(above, board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
