//! The desktop client of Open Workspace. `README.md` and `DESIGN.md` beside this crate say what it is.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod apps;
mod arriving;
mod first_run;
mod home;

use arriving::Arriving;
use first_run::Services;
use futures_channel::mpsc;
use futures_util::StreamExt;
use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, Window, WindowBounds, WindowOptions,
    actions, px, size,
};
use gpui_component::{Root, TitleBar};
use home::Home;
use ows_client::{Address, Client, Keychain, Store};
use ows_computer::{Installed, once, reports, start_up, update};
use ows_shell::{Appearance, keeps_running};
use ows_ui::{Language, Look, assets::Assets};
use std::sync::Arc;

actions!(open_workspace, [Quit]);
/// The client's name for the system: its bundle, its windows and its notifications go by it.
const ID: &str = "io.openworkspace.desktop";
const QUIT: &str = if cfg!(target_os = "macos") {
    "cmd-q"
} else {
    "ctrl-q"
};

/// How the client was started.
#[derive(Default)]
struct Start {
    /// The page's link or a document, where the system hands it over as an argument (Windows and Linux).
    link: Option<String>,
    /// With the computer: no window comes up before the person asks for it.
    background: bool,
    /// For trying a language or a palette without changing the system's.
    language: Option<Language>,
    look: Option<Look>,
    /// Takes the update of the workspace at this address and ends, without a window: for scripts, and the workflow.
    update: Option<String>,
    /// Says which version this is and ends.
    version: bool,
    /// Ends once the window has been drawn: the workflow's proof that the client starts on a system.
    once: bool,
}

impl Start {
    fn read(arguments: impl Iterator<Item = String>) -> Self {
        let mut start = Self::default();
        let mut arguments = arguments.peekable();
        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                "--language" => start.language = arguments.next().map(|tag| Language::of([tag])),
                "--look" => start.look = arguments.next().and_then(|look| Look::parse(&look)),
                "--update" => start.update = arguments.next(),
                "--version" => start.version = true,
                "--once" => start.once = true,
                start_up::BACKGROUND => start.background = true,
                _ => start.link = Arriving::words(argument).or(start.link),
            }
        }
        start
    }
}

/// Adds the texts of the first run.
fn texts() {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
}

/// What apps begin with the client, before a window opens.
fn begin(cx: &mut App) {
    ows_sync_folder::begin(cx);
    ows_copilot::begin(cx);
    ows_notices::settings().add(cx);
}

fn device() -> String {
    let name = std::env::var(if cfg!(windows) {
        "COMPUTERNAME"
    } else {
        "HOSTNAME"
    })
    .ok()
    .filter(|name| !name.is_empty());
    name.unwrap_or_else(|| match ows_client::SYSTEM {
        "macos" => "Mac".into(),
        "windows" => "Windows".into(),
        _ => "Linux".into(),
    })
}

fn main() {
    let start = Start::read(std::env::args().skip(1));
    if start.version {
        return println!("{}", ows_client::VERSION);
    }
    let folder = Store::folder();
    if let Some(address) = &start.update {
        std::process::exit(take_update(address, &folder));
    }
    // One client runs for a person. A second start hands its link to it, and brings it to the front.
    let first = match once::start(&folder, start.link.as_deref().unwrap_or_default()) {
        Ok(once::Start::Handed) if !start.once => return,
        Ok(once::Start::First(first)) => Some(first),
        _ => None,
    };
    if let Some(installed) = Installed::here() {
        // Links lead here from the first start on, also for a client that no package manager put here.
        let _ = start_up::register(&installed);
    }
    let left = reports::left(&folder);
    reports::watch(&folder);
    let application = gpui_platform::application().with_assets(Assets);
    let (links, mut arriving) = mpsc::unbounded();
    let from_system = links.clone();
    // macOS hands a link over as an event, also to the client that is running already.
    application.on_open_urls(move |urls| {
        for link in urls.iter().filter_map(|url| Arriving::read(url)) {
            let _ = from_system.unbounded_send(link);
        }
    });
    let (asked, mut asks) = mpsc::unbounded();
    if let Some(first) = first {
        let links = links.clone();
        first.listen(move |words| {
            if let Some(link) = Arriving::read(&words) {
                let _ = links.unbounded_send(link);
            }
            asked.unbounded_send(()).is_ok()
        });
    }
    // The person opens an application that has no window in front: from the Dock, or by starting it again.
    application.on_reopen(show);
    if let Some(link) = start.link.as_deref().and_then(Arriving::read) {
        let _ = links.unbounded_send(link);
    }
    application.run(move |cx: &mut App| {
        // Kept here, so that the channel stays open while the client runs.
        let _links = &links;
        gpui_component::init(cx);
        cx.set_app_identity(ID, "Open Workspace");
        texts();
        ows_shell::init();
        ows_shell::keys(cx);
        // A computer whose disk takes nothing still runs the client: it only forgets.
        let store = Store::open(&folder).unwrap_or_else(|_| Store::in_memory());
        match start.look {
            Some(look) => look.apply(cx),
            None => Appearance::kept(&store).apply(cx),
        }
        let language = start.language.unwrap_or_else(Language::of_system);
        home::speak(language, cx);
        let title = language.text("window.title");
        cx.on_action(|_: &Quit, cx| quit(cx));
        ows_ui::offer::before_leaving(ows_web::leave_all, cx);
        begin(cx);
        cx.bind_keys([KeyBinding::new(QUIT, Quit, None)]);
        cx.set_menus([
            Menu::new(title.clone()).items([MenuItem::action(language.text("window.quit"), Quit)])
        ]);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1180.), px(760.)),
                cx,
            ))),
            window_min_size: Some(size(px(860.), px(560.))),
            app_id: Some(ID.into()),
            show: !start.background,
            focus: !start.background,
            ..TitleBar::window_options()
        };
        let quits = folder.clone();
        let (once, look, background) = (start.once, start.look, start.background);
        let services = Services {
            client: Client::default(),
            vault: Arc::new(Keychain),
            language,
            device: device(),
        };
        let opened = cx.open_window(options, move |window, cx| {
            window.set_window_title(&title);
            let kept = store.clone();
            let choices = store.clone();
            window.on_window_should_close(cx, move |window, cx| {
                let stays = keeps_running(&choices) && !once;
                if stays {
                    put_away(window, cx);
                    return false;
                }
                // A page with changes saves them first, and the window goes after that.
                ows_web::may_close(window, cx, |window, _| window.remove_window())
            });
            let home = cx.new(|cx| Home::new(services, store, window, cx));
            // Links wait in the channel until there is a window to ask in.
            let view = home.downgrade();
            if let Some(report) = left {
                home.update(cx, |home, cx| home.ask_about(report, window, cx));
            }
            window
                .spawn(cx, async move |cx| {
                    while asks.next().await.is_some() {
                        if cx.update(|_, cx| show(cx)).is_err() {
                            break;
                        }
                    }
                })
                .detach();
            if background && !cfg!(target_os = "macos") {
                window.minimize_window();
            }
            window
                .spawn(cx, async move |cx| {
                    while let Some(link) = arriving.next().await {
                        let taken =
                            view.update_in(cx, |home, window, cx| home.arrive(link, window, cx));
                        if taken.is_err() {
                            break;
                        }
                    }
                })
                .detach();
            if look.is_none() {
                window
                    .observe_window_appearance(move |_, cx| Appearance::kept(&kept).apply(cx))
                    .detach();
            }
            if once {
                window.on_next_frame(|window, _| {
                    window.on_next_frame(|_, cx| {
                        println!("The first window was drawn.");
                        cx.quit();
                    });
                });
            }
            cx.new(|cx| Root::new(home, window, cx))
        });
        cx.spawn(async move |_| {
            if let Err(error) = opened.await {
                eprintln!("The window could not be opened: {error}");
                std::process::exit(1);
            }
        })
        .detach();
        cx.on_app_quit(move |_| {
            reports::ended_well(&quits);
            async {}
        })
        .detach();
        if !start.background {
            cx.activate(true);
        }
    });
}

fn take_update(address: &str, folder: &std::path::Path) -> i32 {
    let client = Client::default();
    let take = || {
        let installed = Installed::here().ok_or("this client was not installed from a package")?;
        let address = Address::parse(address).map_err(|_| "that is no address")?;
        let said = |error: update::Failed| format!("{error:?}");
        let Some(found) = update::find(&client, &address, &installed).map_err(said)? else {
            return Ok(None);
        };
        let package = update::fetch(&client, &address, &found, folder, |_| true).map_err(said)?;
        update::install(&package, &installed).map_err(said)?;
        Ok::<_, String>(Some(found.version))
    };
    match take() {
        Ok(Some(version)) => println!("Open Workspace {version} is in its place."),
        Ok(None) => println!("Open Workspace {} is up to date.", ows_client::VERSION),
        Err(why) => {
            eprintln!("The update could not be taken: {why}");
            return 1;
        }
    }
    0
}

/// Ends the client, once every page that is open has saved.
fn quit(cx: &mut App) {
    let Some(window) = cx.windows().first().copied() else {
        return cx.quit();
    };
    let asked = window.update(cx, |_, window, cx| {
        if ows_web::may_close(window, cx, |_, cx| cx.quit()) {
            cx.quit();
        } else {
            // It may have to ask, and the person may have put the window away.
            window.activate_window();
        }
    });
    if asked.is_err() {
        cx.quit();
    }
}

/// Closing the window leaves the client running: macOS hides an application, elsewhere it goes to the taskbar.
fn put_away(window: &Window, cx: &App) {
    if cfg!(target_os = "macos") {
        cx.hide();
    } else {
        window.minimize_window();
    }
}

/// Brings the client's window to the front, from wherever it was put away.
fn show(cx: &mut App) {
    cx.activate(true);
    if let Some(window) = cx.windows().first() {
        let _ = window.update(cx, |_, window, _| window.activate_window());
    }
}

#[cfg(test)]
mod tests {
    use gpui::AssetSource;
    use ows_ui::{Language, assets::Assets};
    use std::{
        collections::{BTreeSet, HashSet},
        path::{Path, PathBuf},
    };

    /// What the rail draws of an app is there, and no two apps answer to one address.
    #[test]
    fn every_app_is_whole() {
        let (mut ids, mut routes) = (HashSet::new(), HashSet::new());
        for app in crate::apps::all() {
            assert!(ids.insert(app.id), "two apps are called {}", app.id);
            for icon in [app.icon.to_owned(), format!("{}-fill", app.icon)] {
                let drawn = Assets.load(&format!("symbols/{icon}.svg")).unwrap();
                assert!(drawn.is_some(), "{} has no icon {icon}", app.id);
            }
            for route in app.routes {
                assert!(routes.insert(*route), "two apps answer to {route}");
            }
            for language in [Language::English, Language::Chinese] {
                assert_ne!(language.text(app.name), app.name, "{} has a name", app.id);
            }
        }
    }

    /// Every text the code of any crate asks for by its id is there. A crate's own test knows the ids of that crate
    /// alone, and a button named by an id that nobody has shows the id.
    #[test]
    fn every_text_is_there() {
        fn sources(folder: &Path, all: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(folder).unwrap().flatten() {
                let path = entry.path();
                let name = entry.file_name();
                if path.is_dir() {
                    if name != "target" && name != "tests" {
                        sources(&path, all);
                    }
                } else if path.extension().is_some_and(|kind| kind == "rs") {
                    all.push(path);
                }
            }
        }
        super::texts();
        crate::apps::all();
        ows_shell::init();
        ows_ui::texts::add(
            include_str!("../../web/texts/en.json"),
            include_str!("../../web/texts/zh-CN.json"),
        );
        let mut all = vec![];
        sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join(".."), &mut all);
        assert!(all.len() > 200, "the code is where it was");
        let mut lost = BTreeSet::new();
        for path in all {
            let code = std::fs::read_to_string(&path).unwrap();
            let mut before = "";
            for (at, word) in code.split('"').enumerate() {
                let asked = [".text(", ".text_with("]
                    .iter()
                    .any(|ask| before.trim_end().ends_with(ask));
                let id = word.contains('.')
                    && word
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
                    && !word.ends_with('.');
                if at % 2 == 1
                    && id
                    && (asked || word.starts_with("ui."))
                    && !Language::English.has(word)
                {
                    lost.insert(format!("{word} in {}", path.display()));
                }
                before = word;
            }
        }
        assert!(lost.is_empty(), "these ids have no text: {lost:#?}");
    }

    #[test]
    fn the_first_runs_texts() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[include_str!("first_run.rs"), include_str!("home.rs")],
            &[
                "address.",
                "browser.",
                "cancel",
                "connected.",
                "error.",
                "link.",
                "plain.",
                "searching",
                "window.",
                "working",
            ],
        );
    }
}
