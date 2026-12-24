//! The engine on a real disk, with its threads and with what the system says about changes. Drive is in memory.

use ows_sync::{
    disk::Disk,
    files::Files,
    folder::Unfit,
    names::System,
    remote::MINE,
    report::State,
    run::{Setting, Sync},
    testing::{Fuse, cloud::Cloud, desk::words},
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

/// A folder of the test's own, gone when it ends.
struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("ows-sync-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn at(&self, inner: &str) -> PathBuf {
        self.0.join(inner)
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn setting(place: &Place, cloud: &Arc<Cloud>) -> Setting {
    Setting {
        files: Arc::new(Disk::with_trash(place.at("trash"))),
        remote: cloud.clone(),
        data: place.at("data"),
        words: words(),
    }
}
fn begin(place: &Place, cloud: &Arc<Cloud>, changed: impl Fn() + Send + 'static) -> Sync {
    let folder = place.at("Open Workspace");
    let mine = [MINE.to_owned()];
    setting(place, cloud)
        .begin(&folder, &mine, false, changed)
        .unwrap()
}

#[track_caller]
fn wait(what: &str, mut until: impl FnMut() -> bool) {
    let start = Instant::now();
    while !until() {
        assert!(
            start.elapsed() < Duration::from_secs(40),
            "it never came: {what}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}
fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}
fn drive(cloud: &Cloud, name: &str) -> Option<String> {
    let items = cloud.items();
    let (id, _) = items
        .iter()
        .find(|(_, item)| item.name == name && !item.trashed)?;
    Some(String::from_utf8(cloud.bytes(id)?).unwrap())
}

#[test]
fn a_folder_lives_while_the_client_is_open() {
    let place = Place::new("lives");
    let cloud = Arc::new(Cloud::new(Arc::new(Fuse::new()), 1));
    cloud.options.lock().unwrap().part = 64 * 1024;
    let plan = cloud.file(MINE, "Plan.txt", b"from Drive");
    let mine = place.at("Open Workspace/My files");
    let sync = begin(&place, &cloud, || {});
    wait("a file of Drive", || {
        read(&mine.join("Plan.txt")) == "from Drive"
    });

    // The system says that something changed.
    fs::write(mine.join("Plan.txt"), "from the computer").unwrap();
    fs::create_dir(mine.join("Team")).unwrap();
    fs::write(mine.join("Team/a.txt"), "a").unwrap();
    wait("the changed file", || {
        drive(&cloud, "Plan.txt").as_deref() == Some("from the computer")
    });
    wait("the new file", || {
        drive(&cloud, "a.txt").as_deref() == Some("a")
    });
    fs::rename(mine.join("Team"), mine.join("team")).unwrap();
    wait("another way to write a name", || {
        cloud.items().values().any(|item| item.name == "team")
    });
    assert_eq!(cloud.items().len(), 3);

    // Drive says it.
    cloud.save(&plan, b"by Grace");
    sync.changed_there(Some(&plan));
    wait("a change in Drive", || {
        read(&mine.join("Plan.txt")) == "by Grace"
    });
    let large = "0123456789".repeat(300_000);
    let id = cloud.file(MINE, "Large.txt", large.as_bytes());
    sync.changed_there(Some(&id));
    wait("a large file", || read(&mine.join("Large.txt")) == large);
    cloud.change(&plan, |item| item.trashed = true);
    sync.changed_there(Some(&plan));
    wait("a removal in Drive", || !mine.join("Plan.txt").exists());
    assert_eq!(fs::read_dir(place.at("trash")).unwrap().count(), 1);
    wait("rest", || sync.shown().status.state == State::Even);
    assert_eq!(sync.shown().status.troubles, []);

    // Another client does not open it as well.
    assert!(matches!(
        setting(&place, &cloud).open(|| {}),
        Err(Unfit::Store(_))
    ));

    // While it is closed.
    drop(sync);
    fs::write(mine.join("team/a.txt"), "while it was closed").unwrap();
    fs::rename(mine.join("Large.txt"), mine.join("team/Larger.txt")).unwrap();
    let sync = setting(&place, &cloud).open(|| {}).unwrap().unwrap();
    wait("what happened meanwhile", || {
        drive(&cloud, "a.txt").as_deref() == Some("while it was closed")
            && cloud.items()[&id].name == "Larger.txt"
    });

    // Paused, nothing moves.
    sync.pause(true);
    fs::write(mine.join("team/a.txt"), "paused").unwrap();
    wait("the pause", || sync.shown().status.state == State::Paused);
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(drive(&cloud, "a.txt").unwrap(), "while it was closed");
    sync.pause(false);
    wait("the rest", || {
        drive(&cloud, "a.txt").as_deref() == Some("paused")
    });

    // The person moves the whole folder and says where it is.
    wait("rest", || sync.shown().status.state == State::Even);
    fs::rename(place.at("Open Workspace"), place.at("Moved")).unwrap();
    wait("the question", || {
        matches!(sync.shown().status.state, State::Asking(_))
    });
    assert!(!sync.moved_to(&place.at("trash")).recv().unwrap());
    assert!(sync.moved_to(&place.at("Moved")).recv().unwrap());
    fs::write(place.at("Moved/My files/team/a.txt"), "moved").unwrap();
    wait("the moved folder", || {
        drive(&cloud, "a.txt").as_deref() == Some("moved")
    });

    wait("rest", || sync.shown().status.state == State::Even);
    assert_eq!(sync.stop(), []);
    assert_eq!(read(&place.at("Moved/My files/team/a.txt")), "moved");
    assert!(!place.at("Moved/.open-workspace").exists());
}

#[test]
fn at_rest_it_does_nothing() {
    let place = Place::new("rest");
    let fuse = Arc::new(Fuse::new());
    let cloud = Arc::new(Cloud::new(fuse.clone(), 1));
    for number in 0..50 {
        cloud.file(MINE, &format!("{number}.txt"), b"some");
    }
    let changed = Arc::new(AtomicUsize::new(0));
    let count = changed.clone();
    let sync = begin(&place, &cloud, move || {
        count.fetch_add(1, Ordering::SeqCst);
    });
    wait("the files", || {
        let status = sync.shown().status;
        status.state == State::Even && status.files == 50
    });
    std::thread::sleep(Duration::from_secs(4));
    let (calls, shown) = (fuse.burnt(), changed.load(Ordering::SeqCst));
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(fuse.burnt(), calls);
    assert_eq!(changed.load(Ordering::SeqCst), shown);
}

#[test]
fn after_a_fault_of_its_own_it_waits_to_be_told_to_go_on() {
    let place = Place::new("fault");
    let fuse = Arc::new(Fuse::new());
    let cloud = Arc::new(Cloud::new(fuse.clone(), 1));
    cloud.file(MINE, "a.txt", b"a");
    let faults = Arc::new(AtomicUsize::new(0));
    let fault = |wanted: &'static str| {
        let faults = faults.clone();
        *fuse.meanwhile.lock().unwrap() = Some(Box::new(move |step| {
            if step == wanted {
                faults.fetch_add(1, Ordering::SeqCst);
                panic!("the fault in {step} that the test wants");
            }
        }));
    };
    let broken = |sync: &Sync, times| {
        wait("the fault", || {
            faults.load(Ordering::SeqCst) == times && sync.shown().status.state == State::Broken
        });
    };
    // In a thread that carries bytes, and then in the engine's own.
    fault("fetch");
    let sync = begin(&place, &cloud, || {});
    let mine = place.at("Open Workspace/My files");
    broken(&sync, 1);
    assert!(!mine.join("a.txt").exists());
    fault("list");
    sync.try_again();
    broken(&sync, 2);
    sync.try_again();
    wait("the file", || read(&mine.join("a.txt")) == "a");
    wait("rest", || sync.shown().status.state == State::Even);
    assert_eq!(sync.stop(), []);
}

#[test]
fn some_folders_do_not_become_the_synced_one() {
    let place = Place::new("unfit");
    let cloud = Arc::new(Cloud::new(Arc::new(Fuse::new()), 1));
    let found = |folder: &Path| setting(&place, &cloud).begin(folder, &[], false, || {});
    fs::create_dir(place.at("full")).unwrap();
    fs::write(place.at("full/a.txt"), "a").unwrap();
    assert!(matches!(found(&place.at("full")), Err(Unfit::NotEmpty)));
    fs::create_dir(place.at("Dropbox")).unwrap();
    let inside = found(&place.at("Dropbox/Open Workspace"));
    assert!(matches!(inside, Err(Unfit::InCloud("Dropbox"))));
    let nowhere = found(&place.at("nowhere/Open Workspace"));
    assert!(matches!(nowhere, Err(Unfit::Here(_))));
    let _sync = found(&place.at("new")).unwrap();
    let inside = found(&place.at("new/folder"));
    assert!(matches!(
        inside,
        Err(Unfit::InCloud("Open Workspace") | Unfit::Store(_))
    ));
}

#[test]
fn the_disk_does_what_the_engine_counts_on() {
    let place = Place::new("disk");
    let disk = Disk::with_trash(place.at("trash"));
    let write = |name: &str, bytes: &str| {
        let mut file = disk.write(&place.at(name), false).unwrap();
        file.write_all(bytes.as_bytes()).unwrap();
        file.keep().unwrap();
    };
    write("a", "first");
    write("b", "second");
    let a = disk.look(&place.at("a")).unwrap();
    // A rename never replaces, and what a file is stays with it.
    let taken = disk.place(&place.at("a"), &place.at("b")).unwrap_err();
    assert_eq!(taken.kind(), std::io::ErrorKind::AlreadyExists);
    assert!(disk.write(&place.at("a"), false).is_err());
    disk.place(&place.at("a"), &place.at("c")).unwrap();
    let c = disk.look(&place.at("c")).unwrap();
    assert_eq!(
        (c.identity, c.modified, c.size),
        (a.identity, a.modified, a.size)
    );
    // Other letters for the same name are another name of the same file.
    if matches!(System::HERE, System::Mac | System::Windows) {
        disk.place(&place.at("c"), &place.at("C")).unwrap();
        let names = disk.list(&place.0).unwrap();
        assert!(names.iter().any(|(name, _)| name == "C"));
        disk.place(&place.at("C"), &place.at("c")).unwrap();
    }
    disk.replace(&place.at("b"), &place.at("c"), &place.at("old"))
        .unwrap();
    assert_eq!(
        (read(&place.at("c")), read(&place.at("old"))),
        ("second".into(), "first".into())
    );
    assert!(!place.at("b").exists());
    // Its time, and only reading.
    disk.dress(&place.at("c"), 1_600_000_000_123, true, None)
        .unwrap();
    let c = disk.look(&place.at("c")).unwrap();
    assert_eq!((c.modified, c.read_only), (1_600_000_000_123_000_000, true));
    assert!(fs::write(place.at("c"), "x").is_err());
    disk.set_read_only(&place.at("c"), false).unwrap();
    fs::write(place.at("c"), "x").unwrap();
    // Going on at the end.
    let mut file = disk.write(&place.at("c"), true).unwrap();
    file.write_all(b"yz").unwrap();
    drop(file);
    assert_eq!(read(&place.at("c")), "xyz");
    disk.trash(&place.at("c")).unwrap();
    assert!(!place.at("c").exists());
    assert_eq!(read(&place.at("trash/1 c")), "xyz");
    assert!(disk.room(&place.0).is_some_and(|room| room > 0));
    disk.keep_names(&place.0).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, symlink};
        // A link is a link, wherever it leads, and only the person reads what comes.
        symlink("/etc", place.at("link")).unwrap();
        assert_eq!(
            disk.look(&place.at("link")).unwrap().kind,
            ows_sync::files::Kind::Link
        );
        assert_eq!(fs::metadata(place.at("old")).unwrap().mode() & 0o777, 0o600);
        disk.make_folder(&place.at("folder")).unwrap();
        assert_eq!(
            fs::metadata(place.at("folder")).unwrap().mode() & 0o777,
            0o700
        );
    }
}
