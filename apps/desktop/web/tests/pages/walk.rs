//! Pages, given text, and what goes in and out of them.

use gpui::{
    AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Window, div, px,
};
use gpui_component::input::{Input, InputState};
use ows_client::{Address, Api, Client};
use ows_ui::{Entry, Language, Look, Named, News, Page, Paints, Route, Workspace, page};
use ows_web::{
    Pictures, WebPage, WebText,
    testing::{Stage, Stages, browsed, choose, play, print_into, save_in},
};
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

thread_local!(static BESIDE: RefCell<Option<Entity<Beside>>> = const { RefCell::new(None) });

/// An app with a field of the client's beside a page, and a panel that stands over both.
struct Beside {
    field: Entity<InputState>,
    page: Option<Entity<WebPage>>,
    text: Option<Entity<WebText>>,
    narrow: bool,
    over: bool,
}
impl Beside {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        BESIDE.set(Some(cx.entity()));
        Self {
            field: cx.new(|cx| InputState::new(window, cx).placeholder("A field of the client")),
            page: None,
            text: None,
            narrow: false,
            over: false,
        }
    }
}
impl Page for Beside {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        self.text = None;
        self.page = Some(cx.new(|cx| WebPage::new(&["file"], route.clone(), window, cx)));
        cx.notify();
    }
}
impl Render for Beside {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let field = div()
            .relative()
            .child(Input::new(&self.field))
            .named("field");
        div()
            .relative()
            .size_full()
            .flex()
            .bg(paint.surface)
            .child(
                div()
                    .w(px(if self.narrow { 420. } else { 180. }))
                    .flex_none()
                    .p(px(12.))
                    .child(field),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .children(self.page.clone())
                    .children(self.text.clone()),
            )
            .children(self.over.then(|| {
                div()
                    .id("over")
                    .occlude()
                    .absolute()
                    .left(px(120.))
                    .top(px(160.))
                    .w(px(360.))
                    .h(px(220.))
                    .rounded(px(12.))
                    .shadow_xl()
                    .bg(paint.surface_container)
                    .text_color(paint.on_surface)
                    .p(px(16.))
                    .child("A panel of the client over the live page")
                    .named("over")
            }))
    }
}

fn beside(stage: &Stage, change: impl FnOnce(&mut Beside, &mut Window, &mut Context<Beside>)) {
    let beside = BESIDE.with_borrow(Clone::clone).expect("the app is open");
    stage.update(|window, cx| {
        beside.update(cx, |beside, cx| {
            change(beside, window, cx);
            cx.notify();
        })
    });
}

fn entry() -> Entry {
    Entry {
        id: "beside",
        name: "web.opening",
        icon: "task_alt",
        module: "drive",
        routes: &["file"],
        pinned: true,
        admins: false,
        page: page!(Beside),
    }
}

/// The shell with the app at a place.
async fn at(stages: &Stages, look: &str, language: Language, route: Route) -> Stage {
    let stage = stages
        .shell("web", look, language, (1280., 800.), vec![entry()])
        .await;
    stage.update(|window, cx| ows_ui::open(route, window, cx));
    stage
}

fn api(stage: &Stage) -> Api {
    stage.update(|_, cx| Workspace::of(cx).api.clone())
}
fn call(api: &Api, id: &str, input: Value) -> Value {
    api.call_value(id, &input)
        .unwrap_or_else(|error| panic!("{id}: {error}"))
}
/// A file of the test's own.
fn make(api: &Api, kind: &str) -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let name = format!("Web view {kind} {}", now.as_millis());
    let made = call(
        api,
        "office.document.create",
        json!({ "kind": kind, "name": name }),
    );
    made["id"].as_str().expect("the file's id").to_owned()
}
fn trash(api: &Api, id: &str) {
    call(api, "drive.file.trash", json!({ "id": id }));
}
fn text_of(api: &Api, id: &str) -> String {
    call(api, "office.doc.read", json!({ "id": id })).to_string()
}
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("ows-web-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// Typing, an input method, the clipboard, the keyboard's way to and from the client, what stands over the page, and
/// leaving with something unsaved.
async fn writing(stages: &Stages) {
    let stage = at(
        stages,
        "google:light",
        Language::English,
        Route::of(["home"]),
    )
    .await;
    let api = api(&stage);
    let doc = make(&api, "doc");
    stage.update(|window, cx| ows_ui::open(Route::of(["file", &doc]), window, cx));
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;
    stage.pass(Duration::from_millis(1500)).await;
    assert_eq!(page.run("return document.cookie").await, "");
    let channel = page.run("return String(window.webkit?.messageHandlers?.client)");
    assert_eq!(channel.await, "undefined");

    page.click_into_text(400., 250.).await;
    assert!(page.has_keyboard());
    stage.write("Hello from the desktop ").await;
    page.compose(&["n", "ni", "ni h", "ni hao"], "\u{4f60}\u{597d}")
        .await;
    stage.write(" done").await;
    stage.shot("typed").await;
    let expected = "Hello from the desktop \u{4f60}\u{597d} done";
    stage
        .until("the text in the workspace", async || {
            text_of(&api, &doc).contains(expected).then_some(())
        })
        .await;

    stage.click("field").await;
    assert!(!page.has_keyboard());
    stage.write("native").await;
    let held = stage.update(|_, cx| {
        let beside = BESIDE.with_borrow(Clone::clone).unwrap();
        beside.read(cx).field.read(cx).value().to_string()
    });
    assert_eq!(held, "native");
    page.click_into_text(400., 250.).await;
    assert!(page.has_keyboard());

    let words = ClipboardItem::new_string("pasted words".into());
    stage.update(|_, cx| cx.write_to_clipboard(words));
    stage.key("cmd-v").await;
    stage
        .until("the pasted words", async || {
            text_of(&api, &doc).contains("pasted words").then_some(())
        })
        .await;
    stage.key("cmd-a").await;
    stage.key("cmd-c").await;
    stage
        .until("the copied text", async || {
            let copied = stage.update(|_, cx| cx.read_from_clipboard());
            let copied = copied.and_then(|item| item.text()).unwrap_or_default();
            (copied.contains("pasted words") && copied.contains("desktop")).then_some(())
        })
        .await;

    beside(&stage, |beside, _, _| beside.over = true);
    stage.wait("over").await;
    stage.shot("over").await;
    let over = stage.wait("over").await;
    stage
        .click_at(
            f32::from(over.right()) - 20.,
            f32::from(over.bottom()) - 20.,
        )
        .await;
    beside(&stage, |beside, _, _| {
        beside.over = false;
        beside.narrow = true;
    });
    stage.wait_gone("over").await;
    let wide = f32::from(stage.page().await.place().size.width);
    page.wait(&format!("innerWidth === {wide}")).await;
    stage.update(|_, cx| Look::parse("google:dark").unwrap().apply(cx));
    page.wait("matchMedia('(prefers-color-scheme: dark)').matches && document.documentElement.dataset.theme === 'dark'")
        .await;
    stage.shot("dark").await;

    // Leaving at once after typing: the page saves first.
    page.click_into_text(400., 250.).await;
    stage.write("last ").await;
    let left = leaving(&stage).await;
    beside(&stage, |beside, _, _| beside.page = None);
    assert!(left, "the page saves");
    // The page is gone: what is there now is all there will be.
    stage.pass(Duration::from_millis(500)).await;
    assert!(text_of(&api, &doc).contains("last "));
    stage.update(|window, cx| ows_ui::open(Route::of(["file", &doc]), window, cx));

    // And where it cannot save, the person decides.
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;
    stage.pass(Duration::from_millis(1500)).await;
    page.run(
        "window.fetch = () => Promise.reject(new TypeError('no network')); \
         navigator.sendBeacon = () => false; \
         WebSocket.prototype.send = () => {}; XMLHttpRequest.prototype.send = () => {}; return ''",
    )
    .await;
    page.click_into_text(400., 250.).await;
    stage.write("unsaved ").await;
    let left = leaving(&stage);
    stage.wait("web-saving").await;
    stage.shot("saving").await;
    stage.wait("confirm").await;
    stage.shot("leave").await;
    stage.click("cancel").await;
    assert!(!stage.answer(left).await, "the page stays");
    let left = leaving(&stage);
    stage.wait("confirm").await;
    stage.click("confirm").await;
    assert!(stage.answer(left).await, "the changes are given up");
    trash(&api, &doc);
    stage.close();
}

/// A window that nobody can see: minimized, covered, on another space or behind the lock. Its page has no frames to draw
/// to, and still loads, saves and hears of changes; it draws when the window is back.
async fn away(stages: &Stages) {
    let route = Route::of(["home"]);
    let stage = at(stages, "google:light", Language::English, route).await;
    let api = api(&stage);
    let doc = make(&api, "doc");
    stage.set_away(true);
    stage.update(|window, cx| ows_ui::open(Route::of(["file", &doc]), window, cx));
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;
    stage.pass(Duration::from_millis(2000)).await;
    assert_eq!(page.run("return document.visibilityState").await, "hidden");
    stage.shot("away").await;
    stage.set_away(false);
    page.wait("document.visibilityState === 'visible'").await;
    page.wait("!document.querySelector('[data-u-comp=workbench-skeleton-toolbar]')")
        .await;
    stage.shot("back").await;

    // Typed right before the window goes.
    page.click_into_text(400., 250.).await;
    stage.write("typed and gone ").await;
    stage.set_away(true);
    stage
        .until("the text typed right before", async || {
            text_of(&api, &doc).contains("typed and gone").then_some(())
        })
        .await;
    page.wait("document.visibilityState === 'hidden'").await;
    // Written elsewhere meanwhile.
    call(
        &api,
        "office.doc.write",
        json!({ "id": doc, "text": "written elsewhere" }),
    );
    stage.pass(Duration::from_millis(1500)).await;
    stage.set_away(false);
    page.wait("document.visibilityState === 'visible'").await;
    page.click_into_text(400., 250.).await;
    stage
        .until("both texts in the page", async || {
            stage.key("cmd-a").await;
            stage.key("cmd-c").await;
            let copied = stage.update(|_, cx| cx.read_from_clipboard());
            let copied = copied.and_then(|item| item.text()).unwrap_or_default();
            let both = copied.contains("typed and gone") && copied.contains("written elsewhere");
            both.then_some(())
        })
        .await;

    // And typed, gone and left: nobody is there to be asked.
    page.click_into_text(400., 250.).await;
    stage.write("last ").await;
    stage.set_away(true);
    assert!(stage.answer(leaving(&stage)).await, "the page saves");
    beside(&stage, |beside, _, _| beside.page = None);
    stage.pass(Duration::from_millis(500)).await;
    let text = text_of(&api, &doc);
    assert!(
        text.contains("last") && text.contains("typed and gone"),
        "{text}"
    );
    trash(&api, &doc);
    stage.close();
}

fn leaving(stage: &Stage) -> gpui::Task<bool> {
    let page = BESIDE.with_borrow(Clone::clone).unwrap();
    stage.update(|window, cx| {
        let page = page.read(cx).page.clone().expect("a page");
        page.update(cx, |page, cx| page.leave(window, cx))
    })
}

/// The client tells what is new itself: the page inside puts up no card of its own when somebody writes, and does not
/// tell the workspace that it had. It needs somebody else's session, and an hour at which cards are shown.
async fn notices(stages: &Stages) {
    let Some(cookie) = std::env::var_os("OWS_TOUR_OTHER_COOKIE") else {
        return println!("notices: OWS_TOUR_OTHER_COOKIE names nobody who could write");
    };
    let route = Route::of(["home"]);
    let stage = at(stages, "google:light", Language::English, route).await;
    let api = api(&stage);
    let next = || call(&api, "notifications.attention.nextcard", json!({}));
    let doc = make(&api, "doc");
    stage.update(|window, cx| ows_ui::open(Route::of(["file", &doc]), window, cx));
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;

    let cookie = std::fs::read_to_string(cookie).unwrap();
    let home = api.address().clone();
    let other = Api::with_cookie(&Client::default(), home, cookie.trim(), "en-US");
    let me = stage.update(|_, cx| Workspace::of(cx).me.user.id.clone());
    let with = json!({ "kind": "direct", "people": [me] });
    let room = call(&other, "chat.conversation.create", with)["id"].clone();
    let first = next();
    page.run("performance.clearResourceTimings(); return ''")
        .await;
    let text = json!({ "conversation": room, "text": "Web view: a message while a file is open" });
    let sent = call(&other, "chat.message.send", text)["id"].clone();
    page.wait(
        "performance.getEntriesByType('resource').some(asked => asked.name.endsWith('nextcard'))",
    )
    .await;
    stage.pass(Duration::from_millis(1500)).await;
    let cards = "return String(document.querySelectorAll('[data-testid=attention-card]').length)";
    assert_eq!(page.run(cards).await, "0");
    stage.shot("notices").await;
    match first["item"]["id"].as_str() {
        Some(id) => {
            let now = call(&api, "notifications.attention.get", json!({ "id": id }));
            assert_eq!(
                now["item"]["updatedAt"], first["item"]["updatedAt"],
                "{now}"
            );
        }
        None => println!("notices: no card is due now: {first}"),
    }
    call(&other, "chat.message.remove", json!({ "message": sent }));
    trash(&api, &doc);
    stage.close();
}

/// Every kind of file, one after another in the same window, in the language of the account.
async fn kinds(stages: &Stages) {
    let route = Route::of(["home"]);
    let stage = at(stages, "slack:light", Language::Chinese, route).await;
    let api = api(&stage);
    let account = call(&api, "localization.preferences.get", json!({}));
    let language = account["context"]["uiLocale"].as_str().unwrap().to_owned();
    for kind in ["sheet", "slide", "base", "board", "smartdoc"] {
        let id = make(&api, kind);
        stage.update(|window, cx| ows_ui::open(Route::of(["file", &id]), window, cx));
        stage.wait("web-view").await;
        let page = stage.page().await;
        page.wait("document.querySelector('canvas, [contenteditable=true]')")
            .await;
        page.wait(&format!("document.documentElement.lang === '{language}'"))
            .await;
        stage.shot(kind).await;
        trash(&api, &id);
    }
    stage.close();
}

/// Files that go out of a page and into it, printing, finding, and what the page may not do.
async fn doors(stages: &Stages) {
    let route = Route::of(["home"]);
    let stage = at(stages, "google:light", Language::English, route).await;
    let api = api(&stage);
    let doc = make(&api, "doc");
    stage.update(|window, cx| ows_ui::open(Route::of(["file", &doc]), window, cx));
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;
    stage.pass(Duration::from_millis(800)).await;
    // What a person clicks in the page, one after another: only a click may open a window or a file chooser.
    let button = async |act: &str| {
        page.run(&format!(
            "document.getElementById('trial')?.remove(); const trial = document.createElement('button'); \
             trial.id = 'trial'; trial.style = 'position:fixed;left:40%;top:40%;width:200px;height:60px;z-index:2147483647'; \
             trial.onclick = async () => {{ {act} }}; document.body.append(trial); return ''"
        ))
        .await;
        page.click("document.getElementById('trial')").await;
    };

    // Saving.
    let saved = folder("saved");
    save_in(&saved);
    button(
        "const link = document.createElement('a'); link.download = 'a/b: report.txt'; \
         link.href = URL.createObjectURL(new Blob(['forty people'])); link.click();",
    )
    .await;
    let file = stage
        .until("the saved file", async || {
            let mut files = std::fs::read_dir(&saved).unwrap().flatten();
            let file = files.next()?.path();
            (file.extension()? == "txt").then_some(file)
        })
        .await;
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "forty people");
    stage.shot("saved").await;

    // Choosing a file.
    let chosen = folder("chosen").join("notes.txt");
    std::fs::write(&chosen, "from the disk").unwrap();
    choose(vec![chosen]);
    button(
        "const field = document.createElement('input'); field.type = 'file'; \
         field.onchange = async () => { window.chosen = field.files[0].name + ': ' + await field.files[0].text(); }; field.click();",
    )
    .await;
    page.wait("window.chosen === 'notes.txt: from the disk'")
        .await;

    // Windows and addresses.
    browsed();
    button("window.open('https://elsewhere.example/a');").await;
    button("location.href = 'https://elsewhere.example/b';").await;
    button("window.open('mailto:someone@example.com');").await;
    button("location.href = 'file:///etc/hosts';").await;
    stage.pass(Duration::from_millis(500)).await;
    assert_eq!(
        browsed(),
        [
            "https://elsewhere.example/a",
            "https://elsewhere.example/b",
            "mailto:someone@example.com"
        ]
    );
    let framed = "const frame = document.createElement('iframe'); frame.src = 'https://elsewhere.example/c'; \
                  document.body.append(frame);";
    button(framed).await;
    stage.pass(Duration::from_millis(500)).await;
    assert!(browsed().is_empty(), "a frame opens nothing on its own");
    assert!(page.run("return location.href").await.contains(&doc));

    // The microphone and the camera.
    button(
        "window.heard = await (navigator.mediaDevices?.getUserMedia({ audio: true }) ?? Promise.reject(new Error('none')))\
         .then(() => 'listens', () => 'refused');",
    )
    .await;
    page.wait("window.heard === 'refused'").await;

    // A place that is not the page's is the client's to open, and the page stays.
    button("location.hash = '#/chat/x';").await;
    stage.pass(Duration::from_millis(300)).await;
    assert!(page.run("return location.hash").await.contains(&doc));
    page.run("document.getElementById('trial').remove(); return ''")
        .await;
    // It stands in the browser's pages, since no app here takes it.
    stage.update(|window, cx| ows_ui::open(Route::of(["file", &doc]), window, cx));
    browsed();
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;

    // Finding, and the size of the page.
    let web = BESIDE.with_borrow(Clone::clone).unwrap();
    let web = stage.update(|_, cx| web.read(cx).page.clone().unwrap());
    stage.update(|window, cx| web.update(cx, |page, cx| page.find(window, cx)));
    stage.wait("find-text").await;
    stage.write("Share").await;
    stage.key("enter").await;
    stage.pass(Duration::from_millis(300)).await;
    stage.shot("find").await;
    stage.click("find-text").await;
    stage.write("zzz").await;
    stage.key("enter").await;
    stage.wait("find-none").await;
    stage.click("find-close").await;
    stage.wait_gone("find-text").await;

    // Printing the page itself.
    let printed = folder("printed").join("page.pdf");
    print_into(&printed);
    stage.update(|window, cx| web.update(cx, |page, _| page.print(window)));
    stage
        .until("the printed page", async || {
            let pdf = std::fs::read(&printed).ok()?;
            pdf.starts_with(b"%PDF").then_some(())
        })
        .await;

    // Without the network a new page says so, and comes when it is back.
    let nowhere = Address::parse("127.0.0.1:3269").unwrap().unencrypted();
    let nowhere = Api::with_cookie(&Client::default(), nowhere, "none=none", "en-US");
    stage.update(|_, cx| cx.global_mut::<Workspace>().api = nowhere);
    beside(&stage, |beside, window, cx| {
        beside.go(&Route::of(["file", &doc]), window, cx)
    });
    stage.wait("web-problem").await;
    stage.shot("offline").await;
    let back = api.clone();
    stage.update(move |_, cx| cx.global_mut::<Workspace>().api = back);
    stage.click("retry").await;
    stage.wait("web-view").await;
    // And with the session goes the page.
    stage.update(|_, cx| Workspace::hub(cx).update(cx, |_, cx| cx.emit(News::SignedOut)));
    stage.wait("web-problem").await;
    trash(&api, &doc);
    stage.close();
}

/// Given text: no script, no pictures unless they are wanted, and links that go to the client.
async fn letters(stages: &Stages) {
    let asked = Rc::new(RefCell::new(vec![]));
    let pictures = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    pictures.set_nonblocking(true).unwrap();
    let from = pictures.local_addr().unwrap();
    let html = format!(
        "<h2 style='color:#0b57d0'>Autumn letter</h2><p id='said'>Forty people came.</p>\
         <table border='1' cellpadding='8'><tr><td>Left</td><td>Right</td></tr></table>\
         <p><a id='link' href='https://elsewhere.example/letter'>Read on</a></p>\
         <img src='http://{from}/open.png' width='80' height='40'>\
         <img id='carried' src='data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=='>\
         <script>document.getElementById('said').textContent = 'A script ran';</script>\
         <img src='x' onerror=\"document.getElementById('said').textContent = 'A script ran'\">\
         <meta http-equiv='refresh' content='0;url=https://elsewhere.example/led'>"
    );
    let route = Route::of(["home"]);
    let stage = at(stages, "slack:dark", Language::English, route).await;
    stage.update(|window, cx| ows_ui::open(Route::of(["file", "none"]), window, cx));
    stage.wait("field").await;
    let heard = asked.clone();
    beside(&stage, move |beside, window, cx| {
        beside.page = None;
        beside.text = Some(cx.new(|cx| {
            let follow = move |address: &str, _: &mut Window, _: &mut gpui::App| {
                heard.borrow_mut().push(address.to_owned())
            };
            WebText::new(html, Pictures::Blocked, follow, window, cx)
        }));
    });
    stage.wait("web-text").await;
    stage.pass(Duration::from_millis(1500)).await;
    assert!(
        pictures.accept().is_err(),
        "no picture is fetched before it is wanted"
    );
    stage.shot("letter").await;
    let text = BESIDE.with_borrow(Clone::clone).unwrap();
    let text = stage.update(|_, cx| text.read(cx).text.clone().unwrap());
    let high = stage.update(|_, cx| text.read(cx).height());
    assert!(
        high.is_some_and(|high| high > px(150.) && high < px(700.)),
        "{high:?}"
    );
    let page = stage.page().await;
    let said = page
        .run("return document.getElementById('said').textContent")
        .await;
    assert_eq!(said, "Forty people came.");
    let carried = "return String(document.getElementById('carried').naturalWidth)";
    assert_eq!(page.run(carried).await, "1");
    // The place the stage began at is no app of this shell's.
    browsed();
    page.click("document.getElementById('link')").await;
    stage.pass(Duration::from_millis(300)).await;
    assert_eq!(*asked.borrow(), ["https://elsewhere.example/letter"]);
    assert_eq!(browsed(), Vec::<String>::new());

    stage.update(|window, cx| {
        text.update(cx, |text, cx| {
            text.set_pictures(Pictures::Shown, window, cx)
        })
    });
    stage
        .until("the picture's request", async || pictures.accept().ok())
        .await;
    stage.close();
}

pub fn main() {
    let part = std::env::args().nth(1);
    play(async move |stages| {
        macro_rules! run {
            ($($name:ident)*) => {$(
                if part.as_deref().is_none_or(|part| part == stringify!($name)) {
                    $name(stages).await;
                    println!("{} ... ok", stringify!($name));
                }
            )*};
        }
        run!(writing away notices kinds doors letters);
    });
}
