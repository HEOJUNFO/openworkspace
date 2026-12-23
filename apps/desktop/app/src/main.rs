//! The desktop client of Open Workspace. `README.md` and `DESIGN.md` beside this crate say what it is.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod apps;
mod first_run;
mod home;

use first_run::Services;
use futures_channel::mpsc;
use futures_util::StreamExt;
use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, WindowBounds, WindowOptions, actions, px,
    size,
};
use gpui_component::{Root, TitleBar};
use home::Home;
use ows_client::{Client, Keychain, Link, Store};
use ows_shell::Appearance;
use ows_ui::{Language, Look, assets::Assets};
use std::sync::Arc;

actions!(open_workspace, [Quit]);
const QUIT: &str = if cfg!(target_os = "macos") {
    "cmd-q"
} else {
    "ctrl-q"
};

/// How the client was started.
#[derive(Default)]
struct Start {
    /// The page's link, where the system hands it over as an argument (Windows and Linux).
    link: Option<Link>,
    /// For trying a language or a palette without changing the system's.
    language: Option<Language>,
    look: Option<Look>,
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
                "--once" => start.once = true,
                link => start.link = Link::parse(link).or(start.link),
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
    let application = gpui_platform::application().with_assets(Assets);
    let (links, mut arriving) = mpsc::unbounded();
    let from_system = links.clone();
    // macOS hands a link over as an event, also to the client that is running already.
    application.on_open_urls(move |urls| {
        for link in urls.iter().filter_map(|url| Link::parse(url)) {
            let _ = from_system.unbounded_send(link);
        }
    });
    if let Some(link) = start.link {
        let _ = links.unbounded_send(link);
    }
    application.run(move |cx: &mut App| {
        // Kept here, so that the channel stays open while the client runs.
        let _links = &links;
        gpui_component::init(cx);
        texts();
        ows_shell::init();
        ows_shell::keys(cx);
        // A computer whose disk takes nothing still runs the client: it only forgets.
        let store = Store::open(&Store::folder()).unwrap_or_else(|_| Store::in_memory());
        match start.look {
            Some(look) => look.apply(cx),
            None => Appearance::kept(&store).apply(cx),
        }
        let language = start.language.unwrap_or_else(Language::of_system);
        home::speak(language, cx);
        let title = language.text("window.title");
        cx.on_action(|_: &Quit, cx| cx.quit());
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
            ..TitleBar::window_options()
        };
        let (once, look) = (start.once, start.look);
        let services = Services {
            client: Client::default(),
            vault: Arc::new(Keychain),
            language,
            device: device(),
        };
        let opened = cx.open_window(options, move |window, cx| {
            window.set_window_title(&title);
            let kept = store.clone();
            let home = cx.new(|cx| Home::new(services, store, window, cx));
            // Links wait in the channel until there is a window to ask in.
            let view = home.downgrade();
            window
                .spawn(cx, async move |cx| {
                    while let Some(link) = arriving.next().await {
                        let taken =
                            view.update_in(cx, |home, window, cx| home.open_link(link, window, cx));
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
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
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
