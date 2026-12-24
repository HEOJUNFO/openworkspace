//! What a person needs of a page and of a letter, tried on the engine that is there.

mod server;

use gpui::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Context, Entity, IntoElement,
    ParentElement, QuitMode, Render, Styled, WeakEntity, Window, WindowBounds, WindowOptions, div,
    point, px, size,
};
use gpui_component::{Root, WindowExt};
use ows_client::{Address, Api, Client, Store};
use ows_ui::{
    Language, Look, Named, Paints, Route, Workspace, assets::Assets, parts, speak, tour::Stands,
    when::Clock, workspace::Here,
};
use ows_web::{
    Pictures, WebPage, WebText,
    testing::{ask_page, ask_text, browsed},
};
use server::Server;
use std::{
    cell::RefCell,
    collections::HashSet,
    path::PathBuf,
    process::{Command, exit},
    rc::Rc,
    sync::Mutex,
    time::Duration,
};

const COOKIE: &str = "trial_session=of-nobody";
const MOST: Duration = Duration::from_secs(60);
/// What is waited for, for whoever reads why the trial did not end.
static WAITS: Mutex<String> = Mutex::new(String::new());

const LETTER: &str = "<h2 style='color:#0b57d0'>Autumn letter</h2><p id='said'>Forty people came.</p>\
    <p><a href='https://elsewhere.example/letter'>Read on</a></p>\
    <img src='x' onerror=\"document.getElementById('said').textContent = 'A script ran'\">\
    <script>document.getElementById('said').textContent = 'A script ran';</script>";

/// The client's window, with room for one page or letter.
struct Room {
    page: Option<Entity<WebPage>>,
    letter: Option<Entity<WebText>>,
}
impl Render for Room {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .p(px(48.))
            .bg(cx.paint().surface_container)
            .children(self.page.clone())
            .children(self.letter.clone())
            .named("room")
    }
}

pub fn main() {
    if std::env::var("OWS_WEB_TRIAL").is_ok_and(|wanted| wanted == "1") {
        println!("The engine is {:?}.", wry::webview_version());
    } else {
        println!("OWS_WEB_TRIAL is not 1: no window is opened.");
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(MOST);
        eprintln!(
            "After {MOST:?} it still waits for: {}",
            WAITS.lock().unwrap()
        );
        exit(1);
    });
    let server = Server::start();
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            gpui_component::init(cx);
            speak(Language::English, cx);
            Look::parse("google:light").expect("a look").apply(cx);
            // The trial goes on after its window.
            cx.set_quit_mode(QuitMode::Explicit);
            cx.spawn(async move |cx| {
                everything(&server, cx).await;
                exit(0);
            })
            .detach();
        });
}

/// The workspace at a port, as a person with a session has it.
fn workspace(port: u16) -> Api {
    let address = Address::parse(&format!("127.0.0.1:{port}")).expect("an address");
    Api::with_cookie(&Client::default(), address.unencrypted(), COOKIE, "en-US")
}

async fn everything(server: &Server, cx: &mut AsyncApp) {
    let opened = Rc::new(RefCell::new(vec![]));
    cx.update(|cx| {
        let here = Here {
            api: workspace(server.port),
            store: Store::in_memory(),
            me: Default::default(),
            clock: Clock::new(Language::English),
            modules: HashSet::new(),
            portraits: false,
        };
        let opened = opened.clone();
        let open = move |route: Route, _: &mut Window, _: &mut App| {
            opened.borrow_mut().push(route.to_string());
        };
        Workspace::begin(here, open, cx);
    });
    let trial = Trial::open(cx).await;

    let page = trial.page();
    trial
        .until("the page is shown", async || trial.stands("web-view").await)
        .await;
    let cookies = server.cookies();
    assert!(cookies.iter().all(|sent| sent == COOKIE), "{cookies:?}");
    println!("it was asked for with the session's cookie ... ok");
    trial
        .until("a message of the page reaches the client", async || {
            trial.update(|_, cx| page.read(cx).title().starts_with("cookie: "))
        })
        .await;
    let title = trial.update(|_, cx| page.read(cx).title().to_string());
    assert_eq!(title, "cookie: none");
    println!("the page's script does not see the cookie ... ok");
    trial
        .until("the page is given no notice to put up", async || {
            let notice = "document.getElementById('notice').textContent";
            trial.ask(&page, notice).await == "1 waits, and no card stands here."
        })
        .await;
    trial.picture("page").await;

    trial.ask(&page, "location.hash = '#/drive'; ''").await;
    trial
        .until(
            "another place of the workspace is the client's to open",
            async || opened.borrow().iter().any(|route| route.contains("drive")),
        )
        .await;
    for (link, leads) in [("out", "link"), ("window", "window")] {
        trial
            .ask(
                &page,
                &format!("document.getElementById('{link}').click(); ''"),
            )
            .await;
        let leads = format!("https://elsewhere.example/{leads}");
        trial
            .until(&format!("{leads} goes to the browser"), async || {
                browsed().contains(&leads)
            })
            .await;
    }
    let stays = trial
        .ask(&page, "document.querySelector('h1').textContent")
        .await;
    assert_eq!(stays, "A page of the trial");
    println!("and the page stays ... ok");

    trial.update(|window, cx| {
        let lead = "The page makes room for it.";
        parts::confirm(
            "A dialog of the client",
            lead,
            "Close",
            false,
            |_, _| {},
            window,
            cx,
        );
    });
    trial
        .until("the page is hidden for a dialog", async || {
            !trial.stands("web-view").await
                && trial.ask(&page, "document.visibilityState").await == "hidden"
        })
        .await;
    trial.picture("dialog").await;
    trial.update(|window, cx| window.close_dialog(cx));
    trial
        .until("the page is back after the dialog", async || {
            trial.stands("web-view").await
                && trial.ask(&page, "document.visibilityState").await == "visible"
        })
        .await;
    drop(page);

    // Nobody listens at a port that was just given back.
    let nowhere = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = nowhere.local_addr().expect("the port").port();
    drop(nowhere);
    trial.update(|_, cx| cx.global_mut::<Workspace>().api = workspace(port));
    let missing = trial.page();
    trial
        .until("a page that is missing says so", async || {
            trial.stands("web-problem").await
        })
        .await;
    trial.picture("missing").await;
    trial.update(|_, cx| cx.global_mut::<Workspace>().api = workspace(server.port));
    drop(missing);

    trial.letter().await;

    // One page is taken away while the window stays, and one goes with its window.
    let last = trial.page();
    trial
        .until("another page is shown", async || {
            trial.stands("web-view").await
        })
        .await;
    drop(last);
    trial.update(|_, cx| trial.put(None, None, cx));
    trial.pass(500).await;
    println!("the page is taken away ... ok");
    let last = trial.page();
    trial
        .until("one more page is shown", async || {
            trial.stands("web-view").await
        })
        .await;
    drop(last);
    trial.update(|window, _| window.remove_window());
    trial.pass(1000).await;
    println!("the window is closed with a page in it ... ok");
}

struct Trial {
    cx: AsyncApp,
    window: AnyWindowHandle,
    /// The window alone keeps what is in it, so that it goes with the window.
    room: WeakEntity<Room>,
}

impl Trial {
    async fn open(cx: &mut AsyncApp) -> Self {
        let bounds = Bounds::new(point(px(40.), px(40.)), size(px(900.), px(640.)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        let room = cx.new(|_| Room {
            page: None,
            letter: None,
        });
        let kept = room.downgrade();
        let window = cx
            .open_window(options, |window, cx| {
                cx.new(|cx| Root::new(room, window, cx))
            })
            .await
            .expect("a window")
            .into();
        Self {
            cx: cx.clone(),
            window,
            room: kept,
        }
    }
    fn update<R>(&self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        self.window
            .update(&mut self.cx.clone(), |_, window, cx| act(window, cx))
            .expect("the window is open")
    }
    async fn pass(&self, millis: u64) {
        let time = Duration::from_millis(millis);
        self.cx.background_executor().timer(time).await;
    }
    /// Puts something else in the room.
    fn put(&self, page: Option<Entity<WebPage>>, letter: Option<Entity<WebText>>, cx: &mut App) {
        let changed = self.room.update(cx, |room, cx| {
            (room.page, room.letter) = (page, letter);
            cx.notify();
        });
        changed.expect("the window is open");
    }
    /// A new page in the room, in the place of what was there.
    fn page(&self) -> Entity<WebPage> {
        self.update(|window, cx| {
            let route = Route::of(["file", "trial"]);
            let page = cx.new(|cx| WebPage::new(&["file"], route, window, cx));
            self.put(Some(page.clone()), None, cx);
            page
        })
    }

    async fn until(&self, what: &str, mut done: impl AsyncFnMut() -> bool) {
        what.clone_into(&mut WAITS.lock().unwrap());
        while !done().await {
            self.pass(100).await;
        }
        println!("{what} ... ok");
    }
    /// Whether a part of the client is on the screen, once the window is drawn again.
    async fn stands(&self, name: &str) -> bool {
        Stands::begin_drawing();
        while Stands::place("room").is_none() {
            self.update(|window, _| window.refresh());
            self.pass(50).await;
        }
        Stands::place(name).is_some()
    }
    async fn ask(&self, page: &Entity<WebPage>, script: &str) -> String {
        let answer = self.update(|_, cx| ask_page(page.read(cx), script));
        match answer {
            Some(answer) => answer.await.ok().flatten().unwrap_or_default(),
            None => String::new(),
        }
    }

    /// Given text: its script does not run, it is as high as the client is told, and its link goes to the app.
    async fn letter(&self) {
        let followed = Rc::new(RefCell::new(vec![]));
        let letter = self.update(|window, cx| {
            let followed = followed.clone();
            let follow = move |address: &str, _: &mut Window, _: &mut App| {
                followed.borrow_mut().push(address.to_owned());
            };
            let letter = cx.new(|cx| WebText::new(LETTER, Pictures::Blocked, follow, window, cx));
            self.put(None, Some(letter.clone()), cx);
            letter
        });
        self.until("a letter is shown", async || self.stands("web-text").await)
            .await;
        self.until("it is as high as its text", async || {
            let high = self.update(|_, cx| letter.read(cx).height());
            high.is_some_and(|high| high > px(80.) && high < px(500.))
        })
        .await;
        self.picture("letter").await;
        let ask = async |script: &str| {
            let answer = self.update(|_, cx| ask_text(letter.read(cx), script));
            let answer = answer.expect("the letter has a view");
            answer.await.ok().flatten().unwrap_or_default()
        };
        let said = ask("document.getElementById('said').textContent").await;
        assert_eq!(said, "Forty people came.");
        println!("its script does not run ... ok");
        // WebView2 takes a script's click for the text's own doing, which goes nowhere.
        if cfg!(target_os = "linux") {
            ask("document.querySelector('a').click(); ''").await;
            self.until("its link goes to the app", async || {
                followed.borrow().as_slice() == ["https://elsewhere.example/letter"]
            })
            .await;
        }
    }

    /// The whole screen, as a person has it: what the web view draws is in no picture GPUI makes. Without a folder for
    /// it, or a system that takes one, there is none.
    async fn picture(&self, name: &str) {
        let Some(folder) = std::env::var_os("OWS_PICTURES").map(PathBuf::from) else {
            return;
        };
        std::fs::create_dir_all(&folder).expect("a folder for the pictures");
        self.pass(700).await;
        let system = std::env::consts::OS;
        let file = folder.join(format!("web-{system}-{name}.png"));
        let taken = self
            .cx
            .background_executor()
            .spawn(async move { taken(&file) })
            .await;
        println!("a picture of it: {taken:?}");
    }
}

#[cfg(target_os = "linux")]
fn taken(file: &std::path::Path) -> std::io::Result<std::process::ExitStatus> {
    Command::new("import")
        .args(["-window", "root"])
        .arg(file)
        .status()
        .or_else(|_| {
            Command::new("xwd")
                .args(["-root", "-silent", "-out"])
                .arg(file.with_extension("xwd"))
                .status()
        })
}
#[cfg(windows)]
fn taken(file: &std::path::Path) -> std::io::Result<std::process::ExitStatus> {
    const TAKE: &str = "Add-Type -AssemblyName System.Windows.Forms, System.Drawing; \
        $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; \
        $picture = New-Object System.Drawing.Bitmap $screen.Width, $screen.Height; \
        $draws = [System.Drawing.Graphics]::FromImage($picture); \
        $draws.CopyFromScreen($screen.Location, [System.Drawing.Point]::Empty, $screen.Size); \
        $picture.Save($env:OWS_PICTURE)";
    Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", TAKE])
        .env("OWS_PICTURE", file)
        .status()
}
