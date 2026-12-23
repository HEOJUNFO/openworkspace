//! The synced folder, walked through as a person, on a real folder of the test's own. Drive is a stand-in, so that
//! everything that can go wrong does: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-sync-folder -- --ignored`.
//! The engine against a workspace that runs is `sync/tests/workspace.rs`.

use ows_shell::testing::tour;
use ows_sync::{
    disk::Disk,
    remote::{Kept, MINE},
    testing::{Fuse, cloud::Cloud},
};
use ows_sync_folder::{Folder, Means};
use ows_ui::{Language, tour::Tour};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

struct Walk {
    tour: Tour,
    cloud: Arc<Cloud>,
    home: PathBuf,
}
impl Drop for Walk {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.home);
    }
}

impl Walk {
    fn begin(name: &str, look: &str, language: Language) -> Option<Self> {
        let entries = vec![ows_sync_folder::entry()];
        let mut tour = tour(name, look, language, (1280., 860.), entries)?;
        let home = std::env::temp_dir().join(format!(
            "ows-{name}-{}-{}",
            language.tag(),
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join("place")).unwrap();
        let cloud = Arc::new(Cloud::new(Arc::new(Fuse::new()), 1));
        cloud.options.lock().unwrap().part = 256 * 1024;
        let means = Means {
            data: home.join("data"),
            place: home.join("place"),
            files: Arc::new(Disk::with_trash(home.join("trash"))),
            remote: cloud.clone(),
            picked: None,
        };
        tour.update(|_, cx| {
            cx.set_global(means);
            ows_sync_folder::begin(cx);
        });
        Some(Self { tour, cloud, home })
    }
    fn folder(&self) -> PathBuf {
        self.home.join("place/Open Workspace")
    }
    /// The system's dialog would answer with this folder.
    fn picks(&mut self, folder: &Path) {
        let folder = folder.to_owned();
        self.tour.update(|_, cx| {
            Folder::of(cx).update(cx, |synced, _| synced.means.picked = Some(folder));
        });
    }
    /// Lets the engine's threads and the window go on until something is so.
    fn until(&mut self, what: &str, so: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !so(self) {
            assert!(
                start.elapsed() < Duration::from_secs(40),
                "it never came: {what}"
            );
            std::thread::sleep(Duration::from_millis(30));
            self.tour.pass(Duration::from_millis(30));
        }
    }
    fn drive(&self, name: &str) -> Option<String> {
        let items = self.cloud.items();
        let (id, _) = items
            .iter()
            .find(|(id, item)| item.name == name && !self.cloud.is_gone(id))?;
        Some(String::from_utf8_lossy(&self.cloud.bytes(id)?).into_owned())
    }
    /// What the live channel says, which the stand-in does not have.
    fn hear(&mut self) {
        let news = self.cloud.news();
        self.tour.update(|_, cx| {
            if let ows_sync_folder::Stands::On(sync, _) = &Folder::of(cx).read(cx).stands {
                news.iter().for_each(|id| sync.changed_there(Some(id)));
            }
        });
    }
}

fn walk(look: &str, language: Language) {
    let Some(mut at) = Walk::begin("sync", look, language) else {
        return;
    };
    let (mine, home) = (
        at.folder().join(if language == Language::English {
            "My files"
        } else {
            "\u{6211}\u{7684}\u{6587}\u{4ef6}"
        }),
        at.home.clone(),
    );
    let campaign = at.cloud.folder(MINE, "Spring campaign");
    let pictures = at.cloud.folder(&campaign, "Pictures");
    for number in 1..=4 {
        at.cloud.file(
            &pictures,
            &format!("Booth {number}.jpg"),
            &vec![number; 700_000],
        );
    }
    let brief = at.cloud.file(&campaign, "Brief.md", b"The first brief");
    let contracts = at.cloud.folder(MINE, "Contracts");
    let signed = at.cloud.file(&contracts, "Signed.pdf", b"Signed");
    at.cloud
        .change(&signed, |item| item.kept_there = Some(Kept::Protected));
    at.cloud.folder(MINE, "Archive");
    let shared = at.cloud.folder("elsewhere", "Brand assets");
    at.cloud.file(&shared, "Logo.svg", b"<svg/>");

    // Setting it up, in the settings.
    at.tour.wait("app settings");
    at.tour.click("app settings");
    at.tour.wait("settings sync");
    at.tour.click("settings sync");
    at.tour.wait("keep Brand assets");
    at.tour.click("fold Spring campaign");
    at.tour.shot("begin");
    let taken = home.join("Dropbox");
    fs::create_dir_all(&taken).unwrap();
    at.picks(&taken);
    at.tour.click("place");
    at.tour.pass(Duration::from_millis(200));
    at.tour.click("begin");
    at.tour.wait("unfit");
    at.tour.shot("other-cloud");
    fs::create_dir_all(at.folder()).unwrap();
    fs::write(at.folder().join("Notes.txt"), "from before").unwrap();
    at.picks(&home.join("place"));
    at.tour.click("place");
    at.tour.pass(Duration::from_millis(200));
    at.tour.click("begin");
    at.tour.wait("unfit");
    at.tour.shot("not-empty");
    // Slowly, so that there is something on its way to be seen.
    let slow = Arc::new(AtomicBool::new(true));
    let still = slow.clone();
    *at.cloud.fuse.meanwhile.lock().unwrap() = Some(Box::new(move |_| {
        if still.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(150));
        }
    }));
    at.tour.click("begin");
    at.tour.wait("state working");
    at.until("a file on its way", |at| {
        at.tour
            .names()
            .iter()
            .any(|name| name.starts_with("moving "))
    });
    at.tour.shot("working");
    slow.store(false, Ordering::Relaxed);
    at.tour.wait("state even");
    assert_eq!(
        fs::read(mine.join("Spring campaign/Pictures/Booth 3.jpg")).unwrap(),
        vec![3; 700_000]
    );
    assert!(!mine.join("Contracts/Signed.pdf").exists());
    assert!(!at.folder().join("Brand assets").exists());
    at.tour.wait("line Notes.txt");
    at.tour.shot("even");

    // Both change the same file, and more that does not go.
    fs::write(mine.join("Spring campaign/Brief.md"), "Ada's brief").unwrap();
    at.cloud.save(&brief, b"Grace's brief");
    at.cloud.options.lock().unwrap().largest = Some(1_000_000);
    fs::write(mine.join("Film.mov"), vec![0; 1_500_000]).unwrap();
    at.hear();
    at.until("the copy in Drive", |at| {
        at.cloud
            .items()
            .values()
            .any(|item| item.name.starts_with("Brief ("))
    });
    assert_eq!(at.drive("Brief.md").unwrap(), "Grace's brief");
    assert_eq!(
        fs::read_to_string(mine.join("Spring campaign/Brief.md")).unwrap(),
        "Grace's brief"
    );
    at.until("what is too large", |at| {
        at.tour
            .names()
            .iter()
            .any(|name| name.ends_with("Film.mov"))
    });
    at.tour.shot("conflict");
    fs::remove_file(mine.join("Film.mov")).unwrap();

    // Paused, without a connection, signed out.
    at.tour.click("pause");
    at.tour.wait("state paused");
    at.tour.shot("paused");
    at.tour.click("pause");
    at.tour.wait("state even");
    at.cloud.options.lock().unwrap().offline = true;
    fs::write(
        mine.join("On the train.txt"),
        "written without a connection",
    )
    .unwrap();
    at.tour.wait("state offline");
    at.tour.shot("offline");
    at.cloud.options.lock().unwrap().offline = false;
    at.cloud.options.lock().unwrap().signed_out = true;
    at.tour.click("menu");
    at.tour.wait("look-again");
    at.tour.shot("menu");
    at.tour.click("look-again");
    at.tour.wait("state signed-out");
    at.tour.shot("signed-out");
    at.cloud.options.lock().unwrap().signed_out = false;
    at.tour.click("menu");
    at.tour.wait("look-again");
    at.tour.click("look-again");
    at.until("what was written on the train", |at| {
        at.drive("On the train.txt").is_some()
    });

    // Another folder is kept, and one no longer.
    at.tour.wait("state even");
    at.tour.click("choose");
    at.tour.wait("keep Brand assets");
    // The dialog has to come to rest first.
    at.tour.pass(Duration::from_millis(400));
    at.tour.click("keep Brand assets");
    at.tour.pass(Duration::from_millis(100));
    at.tour.shot("choose");
    at.tour.click("confirm");
    let logo = at.folder().join("Brand assets/Logo.svg");
    at.until("the shared folder", |_| logo.exists());
    at.tour.wait("kept Brand assets");
    at.tour.click("choose");
    at.tour.wait("keep Brand assets");
    // The dialog has to come to rest first.
    at.tour.pass(Duration::from_millis(400));
    at.tour.click("keep Brand assets");
    at.tour.wait("leaves");
    at.tour.shot("leave");
    at.tour.click("confirm");
    at.until("its end", |_| !logo.exists());
    assert_eq!(at.drive("Logo.svg").unwrap(), "<svg/>");
    at.tour.wait("state even");
}

/// What the engine asks before it goes on.
fn answers(look: &str, language: Language) {
    let Some(mut at) = Walk::begin("sync-answers", look, language) else {
        return;
    };
    let plans = at.cloud.folder(MINE, "Plans");
    for number in 1..=14 {
        at.cloud.file(
            &plans,
            &format!("Plan {number}.txt"),
            format!("plan {number}").as_bytes(),
        );
    }
    at.tour.wait("card sync");
    at.tour.click("card sync");
    at.tour.wait("begin");
    at.tour.wait("keep Plans");
    at.tour.click("begin");
    at.tour.wait("state even");
    let mine = fs::read_dir(at.folder())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path());
    let mine = mine
        .into_iter()
        .find(|path| path.join("Plans").exists())
        .unwrap();
    let plans = mine.join("Plans");
    let count = move || fs::read_dir(&plans).map_or(0, Iterator::count);
    assert_eq!(count(), 14);

    fs::remove_dir_all(mine.join("Plans")).unwrap();
    at.tour.wait("question");
    assert!(at.drive("Plan 3.txt").is_some());
    at.tour.shot("many-gone");
    at.tour.click("back");
    at.until("the files", |_| count() == 14);
    at.tour.wait("state even");
    fs::remove_dir_all(mine.join("Plans")).unwrap();
    at.tour.wait("question");
    at.tour.click("go");
    at.until("Drive's trash", |at| at.drive("Plan 3.txt").is_none());
    at.tour.wait("state even");
    at.tour.shot("trashed");

    let moved = at.home.join("Elsewhere");
    fs::rename(at.folder(), &moved).unwrap();
    at.tour.wait("question");
    at.tour.shot("folder-gone");
    at.picks(&moved);
    at.tour.click("where");
    at.tour.wait("state even");
    fs::write(
        moved.join(mine.file_name().unwrap()).join("New.txt"),
        "after the move",
    )
    .unwrap();
    at.until("the new file", |at| at.drive("New.txt").is_some());

    // A fault of the client's own, at the next thing the engine asks Drive.
    at.tour.wait("state even");
    *at.cloud.fuse.meanwhile.lock().unwrap() = Some(Box::new(|step| {
        panic!("the fault in {step} that the tour wants")
    }));
    at.cloud.file(MINE, "Later.txt", b"later");
    at.hear();
    at.tour.wait("state broken");
    at.tour.shot("broken");
    at.tour.click("again");
    at.until("the file after the fault", |_| {
        moved
            .join(mine.file_name().unwrap())
            .join("Later.txt")
            .exists()
    });

    at.tour.wait("state even");
    at.tour.click("menu");
    at.tour.wait("stop");
    at.tour.click("stop");
    at.tour.wait("confirm");
    at.tour.shot("stop");
    at.tour.click("confirm");
    at.tour.wait("begin");
    assert!(
        moved
            .join(mine.file_name().unwrap())
            .join("New.txt")
            .exists()
    );
    assert!(!moved.join(".open-workspace").exists());
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("slack.emerald:dark", Language::English);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn answers_in_english() {
    answers("slack:light", Language::English);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn answers_in_chinese() {
    answers("slack.emerald:dark", Language::Chinese);
}
