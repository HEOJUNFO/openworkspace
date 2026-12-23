//! Billing, Storage: the room the organization has and what fills it, the limits of members and Shared drives, and
//! what could be cleared away.

use crate::common::*;
use ows_api::admin::{
    StorageDrivesList, StorageDrivesListInput, StorageLimitsSet, StorageLimitsSetInput,
    StorageOverview, StorageOverviewInput, StorageOverviewOutput, StorageUsersList,
    StorageUsersListInput,
    storage_limits_set::{DriveLimit, UserLimit},
    storage_overview::{TopDrive as Drive, TopUser as User},
};
use ows_ui::when::size;

pub struct Storage {
    users: Entity<Records<User>>,
    drives: Entity<Records<Drive>>,
}
/// The most either list gives, by how much is used.
const MOST: i64 = 500;

fn state_text(status: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.storage.status.{status}"))
}
fn state_tone(status: &str) -> Tone {
    match status {
        "critical" | "exceeded" | "full" => Tone::Bad,
        "warning" => Tone::Look,
        _ => Tone::Good,
    }
}
fn limit_text(limit: Option<f64>, cx: &App) -> SharedString {
    limit.map_or_else(
        || cx.text("admin.storage.poolShared"),
        |limit| size(limit as i64).into(),
    )
}

/// How much, as a person writes it: a number and a unit, or a number of gigabytes.
fn written(bytes: Option<f64>) -> String {
    let Some(bytes) = bytes else {
        return String::new();
    };
    let units = [("TB", 4), ("GB", 3), ("MB", 2), ("KB", 1), ("B", 0)];
    let fits = units
        .into_iter()
        .find(|(_, power)| bytes >= 1024_f64.powi(*power) && bytes % 1024_f64.powi(*power) == 0.);
    match fits {
        Some((unit, power)) => format!("{} {unit}", bytes / 1024_f64.powi(power)),
        None => format!("{bytes} B"),
    }
}
fn bytes(text: &str) -> Option<f64> {
    let text = text.trim().to_uppercase();
    let split = text.find(|letter: char| letter.is_ascii_alphabetic());
    let (number, unit) = text.split_at(split.unwrap_or(text.len()));
    let power = match unit.trim() {
        "TB" | "T" => 4,
        "" | "GB" | "G" => 3,
        "MB" | "M" => 2,
        "KB" | "K" => 1,
        "B" => 0,
        _ => return None,
    };
    let number: f64 = number.trim().parse().ok()?;
    (number >= 0.).then(|| (number * 1024_f64.powi(power)).round())
}
/// An empty field is no limit; anything that is no size is refused before it is sent.
fn asked(given: &Given, name: &str, wrong: &SharedString) -> Answer<Option<f64>> {
    match given.some(name) {
        None => Ok(None),
        Some(text) => bytes(&text).map(Some).ok_or_else(|| gone(wrong.clone())),
    }
}

impl Made for Storage {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let limit = on_one(cx, |board: &mut Board<Self>, user: User, window, cx| {
            limit_user(board, user, window, cx);
        });
        let opened = on(cx, |board: &mut Board<Self>, user: User, window, cx| {
            limit_user(board, user, window, cx);
        });
        let users = cx.new(|cx| {
            Records::<User>::new(
                |user| user.user_id.clone(),
                |api, query| {
                    let input = StorageUsersListInput {
                        limit: Some(MOST),
                        query: query.words(),
                    };
                    Ok(api.call::<StorageUsersList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.storage.col.user", |user, _| user.name.clone().into())
            .drawn(|user, cx| who(&user.user_id, &user.name, None, user.email.as_ref(), cx))
            .column("admin.storage.col.total", |user, _| {
                size(user.used_bytes as i64).into()
            })
            .by(|user| user.used_bytes)
            .wide(100.)
            .column("admin.storage.app.drive", |user, _| {
                size(user.by_app.drive as i64).into()
            })
            .by(|user| user.by_app.drive)
            .wide(90.)
            .column("admin.storage.app.mail", |user, _| {
                size(user.by_app.mail as i64).into()
            })
            .by(|user| user.by_app.mail)
            .wide(90.)
            .column("admin.storage.app.chat", |user, _| {
                size(user.by_app.chat as i64).into()
            })
            .by(|user| user.by_app.chat)
            .wide(90.)
            .column("admin.storage.app.meet", |user, _| {
                size(user.by_app.meet as i64).into()
            })
            .by(|user| user.by_app.meet)
            .wide(90.)
            .column("admin.storage.col.limit", |user, cx| {
                limit_text(user.effective_limit_bytes, cx)
            })
            .wide(120.)
            .column("admin.storage.col.status", |user, cx| {
                state_text(&user.status, cx)
            })
            .drawn(|user, cx| chip_in(state_text(&user.status, cx), state_tone(&user.status), cx))
            .wide(110.)
            .asked("admin.storage.searchUsers", window, cx)
            .act("limit", "tune", "admin.storage.setLimit", limit)
            .opens(move |user, window, cx| opened(user.clone(), window, cx))
            .ordered(1, true)
            .saves("storage-members.csv")
            .says("database", "admin.storage.noUsers", None)
        });
        let limit = on_one(cx, |board: &mut Board<Self>, drive: Drive, window, cx| {
            limit_drive(board, drive, window, cx);
        });
        let opened = on(cx, |board: &mut Board<Self>, drive: Drive, window, cx| {
            limit_drive(board, drive, window, cx);
        });
        let drives = cx.new(|cx| {
            Records::<Drive>::new(
                |drive| drive.drive_id.clone(),
                |api, query| {
                    let input = StorageDrivesListInput {
                        limit: Some(MOST),
                        query: query.words(),
                    };
                    Ok(api.call::<StorageDrivesList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.storage.col.drive", |drive, _| {
                drive.name.clone().into()
            })
            .column("admin.storage.col.files", |drive, _| {
                drive.file_count.to_string().into()
            })
            .by(|drive| drive.file_count as f64)
            .wide(90.)
            .column("admin.storage.col.trash", |drive, _| {
                size(drive.trashed_bytes as i64).into()
            })
            .by(|drive| drive.trashed_bytes)
            .wide(100.)
            .column("admin.storage.col.total", |drive, _| {
                size(drive.used_bytes as i64).into()
            })
            .by(|drive| drive.used_bytes)
            .wide(100.)
            .column("admin.storage.col.limit", |drive, cx| {
                limit_text(drive.limit_bytes, cx)
            })
            .wide(130.)
            .column("admin.storage.col.status", |drive, cx| {
                state_text(&drive.status, cx)
            })
            .drawn(|drive, cx| {
                chip_in(state_text(&drive.status, cx), state_tone(&drive.status), cx)
            })
            .wide(110.)
            .asked("admin.storage.searchDrives", window, cx)
            .act("limit", "tune", "admin.storage.setLimit", limit)
            .opens(move |drive, window, cx| opened(drive.clone(), window, cx))
            .ordered(3, true)
            .saves("storage-drives.csv")
            .says("database", "admin.storage.noDrives", None)
        });
        Self { users, drives }
    }
}

fn limit_form(
    limit: Option<f64>,
    note: Option<&String>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Form> {
    Form::new(window, cx, |form| {
        let hint = form.app().text("admin.storage.unlimited");
        form.line("limit", "admin.storage.overrideLimitLabel", &written(limit))
            .hint(hint)
            .help("admin.storage.limitHelp")
            .line(
                "note",
                "admin.storage.overrideNoteLabel",
                note.map(String::as_str).unwrap_or_default(),
            );
    })
}
fn limit_user(
    board: &mut Board<Storage>,
    user: User,
    window: &mut Window,
    cx: &mut Context<Board<Storage>>,
) {
    let form = limit_form(
        user.override_limit_bytes,
        user.override_note.as_ref(),
        window,
        cx,
    );
    let title = with("admin.storage.editUserLimitTitle", "name", &user.name, cx);
    let ask = Ask::new(title, cx.text("admin.storage.saveLimit")).width(480.);
    let wrong = cx.text("admin.storage.invalidUserLimit");
    let said = "admin.storage.limitSavedNotice";
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<StorageLimitsSet>(&StorageLimitsSetInput {
            user_limit: Some(UserLimit {
                user_id: user.user_id.clone(),
                limit_bytes: asked(given, "limit", &wrong)?,
                note: given.some("note"),
            }),
            ..Default::default()
        })
    });
}
fn limit_drive(
    board: &mut Board<Storage>,
    drive: Drive,
    window: &mut Window,
    cx: &mut Context<Board<Storage>>,
) {
    let form = limit_form(drive.limit_bytes, drive.note.as_ref(), window, cx);
    let title = with("admin.storage.editDriveLimitTitle", "name", &drive.name, cx);
    let ask = Ask::new(title, cx.text("admin.storage.saveLimit")).width(480.);
    let wrong = cx.text("admin.storage.invalidUserLimit");
    let said = "admin.storage.limitSavedNotice";
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<StorageLimitsSet>(&StorageLimitsSetInput {
            drive_limit: Some(DriveLimit {
                drive_id: drive.drive_id.clone(),
                limit_bytes: asked(given, "limit", &wrong)?,
                note: given.some("note"),
            }),
            ..Default::default()
        })
    });
}
fn change(
    board: &mut Board<Storage>,
    now: &StorageOverviewOutput,
    window: &mut Window,
    cx: &mut Context<Board<Storage>>,
) {
    let limits = &now.limits;
    let form = Form::new(window, cx, |form| {
        let none = form.app().text("admin.storage.unlimited");
        form.line(
            "seat",
            "admin.storage.perSeatLabel",
            &written(Some(limits.per_seat_bytes)),
        )
        .needed()
        .help("admin.storage.sizeHelp")
        .line(
            "extra",
            "admin.storage.extraPoolLabel",
            &written(Some(limits.extra_pool_bytes)),
        )
        .needed()
        .line(
            "user",
            "admin.storage.defaultUserLabel",
            &written(limits.default_user_limit_bytes),
        )
        .hint(none)
        .number(
            "warning",
            "admin.storage.warningPercentLabel",
            Some(limits.warning_percent),
        )
        .needed()
        .number(
            "critical",
            "admin.storage.criticalPercentLabel",
            Some(limits.critical_percent),
        )
        .needed()
        .yes(
            "hard",
            "admin.storage.enforceHardLimit",
            limits.enforce_hard_limit,
        );
    });
    let ask = asking(
        "admin.storage.policyHeading",
        "admin.storage.saveSettings",
        cx,
    );
    let wrong = cx.text("admin.storage.invalidUserLimit");
    let said = "admin.storage.savedNotice";
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<StorageLimitsSet>(&StorageLimitsSetInput {
            per_seat_bytes: asked(given, "seat", &wrong)?,
            extra_pool_bytes: asked(given, "extra", &wrong)?,
            default_user_limit_bytes: Some(asked(given, "user", &wrong)?),
            warning_percent: given.whole("warning"),
            critical_percent: given.whole("critical"),
            enforce_hard_limit: Some(given.yes("hard")),
            ..Default::default()
        })
    });
}

impl Sheet for Storage {
    type Read = StorageOverviewOutput;
    const FOLLOWS: &'static [&'static str] = &["admin.storage."];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| api.call::<StorageOverview>(&StorageOverviewInput {}))
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.storage.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.storage.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, _: &Self::Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("pool", "admin.storage.poolHeading"),
            ("members", "admin.storage.usersHeading"),
            ("drives", "admin.storage.drivesHeading"),
            ("cleanup", "admin.storage.cleanupHeading"),
        ]
    }
    fn draw(
        board: &Board<Self>,
        now: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match board.tab() {
            "members" => filling(vec![], board.sheet.users.clone()),
            "drives" => filling(vec![], board.sheet.drives.clone()),
            "cleanup" => Body::Parts(draw_cleanup(now, cx)),
            _ => Body::Parts(vec![
                draw_pool(now, cx),
                draw_apps(now, cx),
                draw_limits(now, cx),
            ]),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.users.update(cx, |list, cx| list.again(cx));
        self.drives.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_pool(now: &StorageOverviewOutput, cx: &App) -> AnyElement {
    let of = [
        ("total", size(now.pool_total_bytes as i64).into()),
        ("percent", now.percent_used.to_string().into()),
    ];
    let formula = [
        ("seats", now.licensed_seats.into()),
        ("perSeat", size(now.per_seat_bytes as i64).into()),
        ("extra", size(now.extra_pool_bytes as i64).into()),
        ("remaining", size(now.remaining_bytes as i64).into()),
    ];
    let tone = state_tone(&now.status);
    let chip = state(state_text(&now.status, cx), tone, cx).into_any_element();
    let bar = if matches!(tone, Tone::Good) {
        Tone::Plain
    } else {
        tone
    };
    block(cx.text("admin.storage.poolHeading"), None, vec![chip], cx)
        .child(
            row()
                .items_baseline()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(26.))
                        .font_weight(FontWeight::BOLD)
                        .child(size(now.used_bytes as i64)),
                )
                .child(quiet(cx.text_with("admin.storage.ofPoolTotal", &of), cx)),
        )
        .child(meter(now.percent_used / 100., bar, cx))
        .child(quiet(
            cx.text_with("admin.storage.poolFormula", &formula),
            cx,
        ))
        .into_any_element()
}
fn draw_apps(now: &StorageOverviewOutput, cx: &App) -> AnyElement {
    let used = now.used_bytes.max(1.);
    let apps = [
        ("drive", now.by_app.drive),
        ("mail", now.by_app.mail),
        ("chat", now.by_app.chat),
        ("meet", now.by_app.meet),
    ];
    let apps = apps.map(|(app, bytes)| {
        column()
            .gap(px(6.))
            .child(
                row()
                    .justify_between()
                    .child(cx.text(&format!("admin.storage.app.{app}")))
                    .child(quiet(size(bytes as i64), cx)),
            )
            .child(meter(bytes / used, Tone::Plain, cx))
    });
    block(cx.text("admin.storage.appsHeading"), None, vec![], cx)
        .children(apps)
        .into_any_element()
}
fn draw_limits(now: &StorageOverviewOutput, cx: &mut Context<Board<Storage>>) -> AnyElement {
    let limits = &now.limits;
    let whole = now.clone();
    let change = also("change", "admin.change", cx, move |board, window, cx| {
        change(board, &whole, window, cx);
    });
    let rows = vec![
        (
            cx.text("admin.storage.perSeatLabel"),
            size(limits.per_seat_bytes as i64).into(),
        ),
        (
            cx.text("admin.storage.extraPoolLabel"),
            size(limits.extra_pool_bytes as i64).into(),
        ),
        (
            cx.text("admin.storage.defaultUserLabel"),
            limit_text(limits.default_user_limit_bytes, cx),
        ),
        (
            cx.text("admin.storage.warningPercentLabel"),
            format!("{}%", limits.warning_percent).into(),
        ),
        (
            cx.text("admin.storage.criticalPercentLabel"),
            format!("{}%", limits.critical_percent).into(),
        ),
        (
            cx.text("admin.storage.hardLimit"),
            cx.text(if limits.enforce_hard_limit {
                "admin.storage.hardLimitOn"
            } else {
                "admin.storage.hardLimitOff"
            }),
        ),
    ];
    block(
        cx.text("admin.storage.policyHeading"),
        None,
        vec![change],
        cx,
    )
    .child(facts(rows, cx))
    .into_any_element()
}
fn draw_cleanup(now: &StorageOverviewOutput, cx: &App) -> Parts {
    let clean = &now.cleanup;
    let of = |bytes: f64| size(bytes as i64);
    let trash = counted("admin.storage.trashItems", clean.trashed_count as usize, cx);
    let drafts = counted("admin.storage.draftItems", clean.drafts_count as usize, cx);
    let tiles = [
        (
            cx.text("admin.storage.reclaimable"),
            of(clean.total_reclaimable_bytes),
        ),
        (trash, of(clean.trashed_bytes)),
        (drafts, of(clean.drafts_bytes)),
    ];
    let tiles = tiles.map(|(label, value)| figure(label, value, None, cx).into_any_element());
    let largest = clean.largest_files.iter().map(|file| {
        let what = match file.kind.as_str() {
            "trash" => cx.text("admin.storage.removeTrash"),
            "large_file" => cx.text("admin.storage.reviewFile"),
            _ => file.recommendation.clone().into(),
        };
        let owner = file.owner_name.clone().unwrap_or_default();
        let back = vec![quiet(size(file.bytes as i64), cx).into_any_element()];
        line(None, file.name.clone(), [owner.into(), what], back, cx).into_any_element()
    });
    let largest: Parts = largest.collect();
    let none = largest
        .is_empty()
        .then(|| quiet(cx.text("admin.storage.noLargestFiles"), cx));
    vec![
        figures(tiles.into()).into_any_element(),
        block(cx.text("admin.storage.largest"), None, vec![], cx)
            .children(none)
            .child(lines(largest, cx))
            .into_any_element(),
    ]
}

#[cfg(test)]
mod tests {
    use super::{bytes, written};

    #[test]
    fn a_size_is_read_as_it_is_written() {
        for text in ["5 TB", "15 GB", "512 MB", "1 KB", "10 B"] {
            assert_eq!(written(bytes(text)), text);
        }
        assert_eq!(bytes("20"), bytes("20 gb"));
        assert_eq!(bytes("1.5T"), bytes("1536 GB"));
        assert_eq!(bytes("much"), None);
        assert_eq!(bytes("3 days"), None);
    }
}
