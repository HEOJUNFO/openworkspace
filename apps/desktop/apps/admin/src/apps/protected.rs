//! Security, Protected files: the places whose content opens only in browsers that were approved, and the browsers
//! that asked.

use crate::common::*;
use ows_api::{
    authorization::{
        ApprovalApprove, ApprovalApproveInput, ApprovalDecline, ApprovalDeclineInput, ApprovalList,
        ApprovalListInput, ApprovalRevoke, ApprovalRevokeInput, ProtectionList,
        ProtectionListInput, ProtectionRemove, ProtectionRemoveInput, ProtectionSet,
        ProtectionSetInput,
        approval_list::{Approval, Browser},
        protection_list::Place,
        protection_set::Resource,
    },
    drive::{FileList, FileListInput},
};
use std::{collections::BTreeMap, sync::Arc};

/// The kind of resource that files, folders and shared drives are.
const FILES: &str = "drive.file";
const APPROVERS: [&str; 2] = ["managers", "administrators"];
/// What can be protected: a shared drive, a folder or a spreadsheet.
const KINDS: [&str; 3] = ["project", "folder", "sheet"];
const HOURS: std::ops::RangeInclusive<i64> = 1..=24;
const DAYS: std::ops::RangeInclusive<i64> = 1..=365;
const SAVED: &str = "ui.saved";

type Names = Arc<BTreeMap<String, String>>;

pub struct Protected {
    places: Entity<Records<Place>>,
    browsers: Entity<Records<Browser>>,
}

fn place_name(id: &str, own: Option<&String>, names: &Names) -> SharedString {
    own.or_else(|| names.get(id))
        .map_or(id, |name| name)
        .to_owned()
        .into()
}
/// The names of the places the person can see, for what is known by its id alone.
fn names(cx: &App, board: &Entity<Board<Protected>>) -> Names {
    board.read(cx).read.ready().cloned().unwrap_or_default()
}
fn is_waiting(browser: &Browser) -> bool {
    browser
        .approvals
        .iter()
        .any(|approval| approval.state == "pending")
}
fn person_of(browser: &Browser) -> SharedString {
    browser
        .user_name
        .as_ref()
        .unwrap_or(&browser.user)
        .clone()
        .into()
}
fn browser_words(browser: &Browser, cx: &App) -> SharedString {
    let key = if browser.hardware {
        "hardware"
    } else {
        "software"
    };
    let key = cx.text(&format!("admin.drive.protected.{key}"));
    format!("{} \u{b7} {} \u{b7} {key}", browser.name, browser.system).into()
}
fn approval_words(approval: &Approval, names: &Names, cx: &App) -> String {
    let name = place_name(&approval.place.id, None, names);
    let state = cx.text(&format!("admin.drive.protected.state.{}", approval.state));
    let until = approval.expires_at.map(|at| {
        let words = with(
            "admin.drive.protected.until",
            "date",
            when(Some(at), cx),
            cx,
        );
        format!(" {words}")
    });
    format!("{name}: {state}{}", until.unwrap_or_default())
}

impl Made for Protected {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let board = cx.entity();
        let edit = on_one(cx, |board: &mut Board<Self>, place: Place, window, cx| {
            protect(board, Some(place), window, cx);
        });
        let opened = on(cx, |board: &mut Board<Self>, place: Place, window, cx| {
            protect(board, Some(place), window, cx);
        });
        let remove = on_one(cx, |board: &mut Board<Self>, place: Place, window, cx| {
            let names = board.read.ready().cloned().unwrap_or_default();
            let name = place_name(&place.id, place.name.as_ref(), &names);
            let words = (
                with("admin.protected.removeTitle", "name", name, cx),
                cx.text("admin.protected.removeLead"),
                cx.text("admin.drive.protected.remove"),
            );
            let input = ProtectionRemoveInput {
                resource: Resource {
                    r#type: place.r#type,
                    id: place.id,
                },
            };
            board.sure(words, true, SAVED, window, cx, move |api| {
                api.call::<ProtectionRemove>(&input)
            });
        });
        let named = board.clone();
        let places = cx.new(|cx| {
            Records::<Place>::new(
                |place| place.id.clone(),
                |api, _| {
                    Ok(api
                        .call::<ProtectionList>(&ProtectionListInput {})?
                        .places
                        .into())
                },
                window,
                cx,
            )
            .column("admin.drive.adminFiles.name", move |place, cx| {
                place_name(&place.id, place.name.as_ref(), &names(cx, &named))
            })
            .column("admin.drive.protected.approvers", |place, cx| {
                cx.text(&format!(
                    "admin.drive.protected.approvers.{}",
                    place.approvers
                ))
            })
            .column("admin.drive.protected.reverifyHours", |place, _| {
                place.reverify_hours.to_string().into()
            })
            .by(|place| place.reverify_hours as f64)
            .wide(150.)
            .column("admin.drive.protected.approvalDays", |place, _| {
                place.approval_days.to_string().into()
            })
            .by(|place| place.approval_days as f64)
            .wide(150.)
            .act("edit", "edit", "admin.change", edit)
            .act(
                "unprotect",
                "lock_open",
                "admin.drive.protected.remove",
                remove,
            )
            .opens(move |place, window, cx| opened(place.clone(), window, cx))
            .says(
                "encrypted",
                "admin.drive.protected.nonePlaces",
                Some("admin.drive.protected.lead"),
            )
            .follows(&["authorization."], cx)
        });
        let approve = on_one(
            cx,
            |board: &mut Board<Self>, browser: Browser, window, cx| {
                let input = ApprovalApproveInput {
                    key: browser.key,
                    user: browser.user,
                    places: None,
                };
                let said = "admin.protected.approved";
                board.act(said, window, cx, move |api| {
                    api.call::<ApprovalApprove>(&input)
                });
            },
        );
        let decline = on_one(
            cx,
            |board: &mut Board<Self>, browser: Browser, window, cx| {
                let input = ApprovalDeclineInput {
                    key: browser.key,
                    user: browser.user,
                    places: None,
                };
                let said = "admin.protected.declined";
                board.act(said, window, cx, move |api| {
                    api.call::<ApprovalDecline>(&input)
                });
            },
        );
        let revoke = on_one(
            cx,
            |board: &mut Board<Self>, browser: Browser, window, cx| {
                let words = (
                    with(
                        "admin.protected.revokeTitle",
                        "name",
                        person_of(&browser),
                        cx,
                    ),
                    cx.text("admin.protected.revokeLead"),
                    cx.text("admin.drive.protected.revoke"),
                );
                let input = ApprovalRevokeInput {
                    key: browser.key,
                    user: browser.user,
                };
                let said = "admin.protected.revoked";
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<ApprovalRevoke>(&input)
                });
            },
        );
        let states = vec![
            (String::new(), cx.text("admin.protected.allBrowsers")),
            (
                "pending".into(),
                cx.text("admin.drive.protected.state.pending"),
            ),
            (
                "approved".into(),
                cx.text("admin.drive.protected.state.approved"),
            ),
        ];
        let browsers = cx.new(|cx| {
            Records::<Browser>::new(
                |browser| browser.key.clone(),
                |api, query| {
                    let input = ApprovalListInput {
                        state: query.get("state"),
                    };
                    Ok(api.call::<ApprovalList>(&input)?.browsers.into())
                },
                window,
                cx,
            )
            .column("admin.drive.protected.person", |browser, _| {
                person_of(browser)
            })
            .drawn(|browser, cx| {
                let words = browser_words(browser, cx).to_string();
                who(&browser.user, &person_of(browser), None, Some(&words), cx)
            })
            .column("admin.drive.protected.places", move |browser, cx| {
                let names = names(cx, &board);
                let places = browser.approvals.iter();
                let places = places.map(|approval| approval_words(approval, &names, cx));
                places.collect::<Vec<_>>().join(", ").into()
            })
            .column("admin.protected.asked", |browser, cx| {
                when(Some(browser.created_at), cx)
            })
            .by(|browser| browser.created_at)
            .wide(150.)
            .filtered("state", states)
            .act("approve", "check", "admin.drive.protected.approve", approve)
            .may(|browser, _| is_waiting(browser))
            .act("decline", "close", "admin.drive.protected.decline", decline)
            .may(|browser, _| is_waiting(browser))
            .act("revoke", "block", "admin.drive.protected.revoke", revoke)
            .may(|browser, _| browser.revoked_at.is_none())
            .says("devices", "admin.drive.protected.noneBrowsers", None)
            .follows(&["authorization."], cx)
        });
        Self { places, browsers }
    }
}

fn protect(
    board: &mut Board<Protected>,
    place: Option<Place>,
    window: &mut Window,
    cx: &mut Context<Board<Protected>>,
) {
    let names = board.read.ready().cloned().unwrap_or_default();
    let approvers = choices("admin.drive.protected.approvers.", APPROVERS, cx);
    let places = names
        .iter()
        .map(|(id, name)| (id.clone(), name.clone()).into());
    let places: Vec<Choice> = places.collect();
    let now = place.clone().unwrap_or(Place {
        approvers: "managers".into(),
        reverify_hours: 8,
        approval_days: 90,
        ..Default::default()
    });
    let form = Form::new(window, cx, |form| {
        if place.is_none() {
            form.pick("place", "admin.drive.protected.place", "", places)
                .needed()
                .help("admin.protected.placeHelp");
        }
        form.one(
            "approvers",
            "admin.drive.protected.approvers",
            &now.approvers,
            approvers,
        )
        .number(
            "hours",
            "admin.drive.protected.reverifyHours",
            Some(now.reverify_hours),
        )
        .needed()
        .number(
            "days",
            "admin.drive.protected.approvalDays",
            Some(now.approval_days),
        )
        .needed()
        .yes(
            "export",
            "admin.drive.protected.exportVerify",
            now.export_verify,
        );
    });
    let title = match &place {
        Some(place) => place_name(&place.id, place.name.as_ref(), &names),
        None => cx.text("admin.protected.title"),
    };
    let action = if place.is_some() {
        "admin.save"
    } else {
        "admin.drive.protected.protect"
    };
    let ask = Ask::new(title, cx.text(action)).width(520.);
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let resource = match &place {
            Some(place) => Resource {
                r#type: place.r#type.clone(),
                id: place.id.clone(),
            },
            None => Resource {
                r#type: FILES.into(),
                id: given.text("place"),
            },
        };
        let within = |field, range: std::ops::RangeInclusive<i64>| {
            given
                .whole(field)
                .map(|number| number.clamp(*range.start(), *range.end()))
        };
        api.call::<ProtectionSet>(&ProtectionSetInput {
            resource,
            approvers: given.some("approvers"),
            reverify_hours: within("hours", HOURS),
            export_verify: Some(given.yes("export")),
            approval_days: within("days", DAYS),
        })
    });
}

impl Sheet for Protected {
    type Read = Names;
    fn read(&self, _: &Route, _: &App) -> Reading<Names> {
        reading(|api| {
            // What can be chosen is what the person sees in Drive: without it the protected places are still shown.
            let files = api.call::<FileList>(&FileListInput::default());
            let files = files.unwrap_or_default().into_iter();
            let files = files.filter(|file| KINDS.contains(&file.kind.as_str()));
            Ok(Arc::new(files.map(|file| (file.id, file.name)).collect()))
        })
    }
    fn title(&self, _: Option<&Names>, cx: &App) -> SharedString {
        cx.text("admin.drive.protected.title")
    }
    fn tabs(&self, _: &Names) -> Vec<(&'static str, &'static str)> {
        vec![
            ("places", "admin.drive.protected.places"),
            ("browsers", "admin.drive.protected.browsers"),
        ]
    }
    fn actions(_: &Board<Self>, _: &Names, cx: &mut Context<Board<Self>>) -> Parts {
        let label = "admin.drive.protected.protect";
        vec![first("protect", label, cx, |board, window, cx| {
            protect(board, None, window, cx);
        })]
    }
    fn draw(board: &Board<Self>, _: &Names, _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        match board.tab() {
            "browsers" => filling(vec![], board.sheet.browsers.clone()),
            _ => filling(vec![], board.sheet.places.clone()),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.places.update(cx, |list, cx| list.again(cx));
        self.browsers.update(cx, |list, cx| list.again(cx));
    }
}
