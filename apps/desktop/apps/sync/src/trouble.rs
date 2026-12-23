//! What the engine says, in the person's words.

use gpui::{App, SharedString};
use ows_sync::{
    folder::Unfit,
    known::What,
    report::{Answer, Question, State, Status, Weight, Why},
};
use ows_ui::{Words, when::size};

pub fn why(why: &Why, cx: &App) -> SharedString {
    let problem = |id: &str, problem: &str| cx.text_with(id, &[("problem", problem.into())]);
    cx.text(match why {
        Why::Protected => "sync.why.protected",
        Why::NoCopies => "sync.why.noCopies",
        Why::TemporaryName => "sync.why.temporaryName",
        Why::NotThereYet => "sync.why.notThereYet",
        Why::OutsidePlaces => "sync.why.outsidePlaces",
        Why::NoRightToAdd => "sync.why.noRightToAdd",
        Why::NoFile => "sync.why.noFile",
        Why::CopyOfLink => "sync.why.copyOfLink",
        Why::Renamed => "sync.why.renamed",
        Why::NoName => "sync.why.noName",
        Why::TooLarge(None) => "sync.why.tooLarge.unknown",
        Why::TooLarge(Some(most)) => {
            let most = size(*most as i64);
            return cx.text_with("sync.why.tooLarge", &[("size", most.into())]);
        }
        Why::PlaceGone => "sync.why.placeGone",
        Why::ChangedAndProtected => "sync.why.changedAndProtected",
        Why::Locked => "sync.why.locked",
        Why::InUse => "sync.why.inUse",
        Why::StorageFull => "sync.why.storageFull",
        Why::DiskFull => "sync.why.diskFull",
        Why::Denied => "sync.why.denied",
        Why::TooLong => "sync.why.tooLong",
        Why::Refused(said) => return problem("sync.why.refused", said),
        Why::System(said) => return problem("sync.why.system", said),
    })
}

pub fn what(what: What, cx: &App) -> SharedString {
    cx.text(match what {
        What::Conflict => "sync.happened.conflict",
        What::CopyOfReadOnly => "sync.happened.copyOfReadOnly",
        What::Replaced => "sync.happened.replaced",
        What::TrashedHere => "sync.happened.trashedHere",
        What::TrashedThere => "sync.happened.trashedThere",
        What::RemovedProtected => "sync.happened.removedProtected",
        What::Recovered => "sync.happened.recovered",
        What::PutBack => "sync.happened.putBack",
        What::PlaceGone => "sync.happened.placeGone",
    })
}

/// Why a folder cannot be the synced one.
pub fn unfit(unfit: &Unfit, cx: &App) -> SharedString {
    match unfit {
        Unfit::NotEmpty => cx.text("sync.begin.notEmpty"),
        Unfit::InCloud(program) => {
            cx.text_with("sync.begin.inCloud", &[("program", (*program).into())])
        }
        Unfit::Here(error) => cx.text_with(
            "sync.begin.failed",
            &[("problem", error.to_string().into())],
        ),
        Unfit::Store(error) => {
            cx.text_with("sync.begin.store", &[("problem", error.to_string().into())])
        }
    }
}

/// An icon, how things stand, and what that means where it is not plain.
pub fn stands(status: &Status, cx: &App) -> (&'static str, SharedString, Option<SharedString>) {
    let said = |icon, id: &str| {
        let lead = cx.language().text_if(&format!("{id}.lead"));
        (icon, cx.text(id), lead)
    };
    match &status.state {
        State::Looking => said("sync", "sync.state.looking"),
        State::Working => {
            let left = [("count", status.waiting.into())];
            ("sync", cx.text_with("sync.state.working", &left), None)
        }
        State::Even => {
            let not = status.troubles.iter();
            let not = not.filter(|trouble| trouble.why.weight() != Weight::Told);
            match not.count() {
                0 => said("cloud_done", "sync.state.even"),
                not => {
                    let text = cx.text_with("sync.state.even.but", &[("count", not.into())]);
                    ("warning", text, None)
                }
            }
        }
        State::Paused => said("pause", "sync.state.paused"),
        State::Offline => said("cloud_off", "sync.state.offline"),
        State::SignedOut => said("lock", "sync.state.signedOut"),
        State::Asking(_) => said("help", "sync.state.asking"),
        State::Stuck(problem) => {
            let problem = SharedString::from(problem.clone());
            ("error", cx.text("sync.state.stuck"), Some(problem))
        }
        State::Broken => said("error", "sync.state.stuck"),
    }
}

/// What the engine asks: a title, what it means, some of the files, how many more, and the answers with their words.
pub struct Asked<'a> {
    pub title: SharedString,
    pub lead: SharedString,
    pub some: &'a [String],
    pub more: usize,
    pub answers: Vec<(Answer, SharedString)>,
}

pub fn asked<'a>(question: &'a Question, cx: &App) -> Asked<'a> {
    let many = |id: &str, files: &usize, some: &'a [String], answers: [(Answer, &str); 2]| Asked {
        title: cx.text_with(id, &[("count", (*files).into())]),
        lead: cx.text(&format!("{id}.lead")),
        some,
        more: files.saturating_sub(some.len()),
        answers: answers.map(|(answer, id)| (answer, cx.text(id))).into(),
    };
    match question {
        Question::ManyGoneHere { files, some } => many(
            "sync.question.goneHere",
            files,
            some,
            [
                (Answer::Back, "sync.answer.bringBack"),
                (Answer::Go, "sync.answer.toTrash"),
            ],
        ),
        Question::ManyGoneThere { files, some } => many(
            "sync.question.goneThere",
            files,
            some,
            [
                (Answer::Back, "sync.answer.keep"),
                (Answer::Go, "sync.answer.toTrashHere"),
            ],
        ),
        Question::PlaceGoneHere { name, .. } => Asked {
            title: cx.text_with("sync.question.placeGone", &[("name", name.into())]),
            lead: cx.text("sync.question.placeGone.lead"),
            some: &[],
            more: 0,
            answers: vec![
                (Answer::Back, cx.text("sync.answer.bringOneBack")),
                (Answer::Go, cx.text("sync.answer.stopKeeping")),
            ],
        },
        Question::FolderGone => Asked {
            title: cx.text("sync.question.folderGone"),
            lead: cx.text("sync.question.folderGone.lead"),
            some: &[],
            more: 0,
            answers: vec![(Answer::Back, cx.text("sync.answer.anew"))],
        },
    }
}
