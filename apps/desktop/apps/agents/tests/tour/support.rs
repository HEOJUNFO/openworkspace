//! What the tours share: the client on the test workspace, and an app the tour's person connected there.

use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};

pub fn start(name: &str, look: &str, language: Language) -> Option<Tour> {
    let entries = vec![
        ows_agents::agents(),
        ows_agents::connect(),
        ows_agents::learning(),
    ];
    tour(name, look, language, (1280., 800.), entries)
}

/// Opens an address, as a link does.
pub fn go(tour: &mut Tour, address: &str) {
    let route = ows_ui::Route::parse(&format!("#/{address}"), "").expect("an address");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}

/// A word that is this run's own.
pub fn stamp() -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    (now.as_millis() % 100_000_000).to_string()
}

/// Calls the workspace as the tour's person, to make what a stop needs or to see what it did.
pub fn call(id: &str, input: Value) -> Value {
    as_person(&format!("capabilities/{id}"), input)
}

fn as_person(path: &str, input: Value) -> Value {
    let (address, cookie) = Tour::at().expect("a workspace that runs");
    let answer = ureq::post(format!("{address}/workspace-api/{path}"))
        .header("cookie", cookie.trim())
        .header("origin", &address)
        .send_json(input);
    let mut answer = answer.unwrap_or_else(|error| panic!("{path}: {error}"));
    answer.body_mut().read_json().unwrap_or(Value::Null)
}

fn as_program(path: &str, form: &[(&str, &str)]) -> Value {
    let (address, _) = Tour::at().expect("a workspace that runs");
    let answer = ureq::post(format!("{address}/workspace-api/{path}")).send_form(form.to_vec());
    let mut answer = answer.unwrap_or_else(|error| panic!("{path}: {error}"));
    answer.body_mut().read_json().unwrap_or(Value::Null)
}

const DEVICE: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// An app the person connected, with two permissions: making folders, and browsing files. It lives in this run alone.
pub struct App {
    token: String,
}

impl App {
    pub fn connected(name: &str) -> Self {
        let kinds = json!({ "client_name": name, "grant_types": [DEVICE, "refresh_token"] });
        let client = as_person("oauth/register", kinds);
        let client = client["client_id"].as_str().expect("a client").to_owned();
        let item = |kind: &str, act: &str| json!({ "type": "open_workspace_grant", "actions": [act], "resource": { "kind": kind } });
        let items = json!([item("drive.folder", "create"), item("drive.file", "reach")]);
        let device = as_program(
            "oauth/device",
            &[
                ("client_id", &client),
                ("scope", "read write"),
                ("authorization_details", &items.to_string()),
            ],
        );
        let code = &device["user_code"];
        let asked = as_person("oauth/request", json!({ "userCode": code }));
        let week = |index: u8| json!({ "index": index, "duration": "P7D" });
        as_person(
            "oauth/consent",
            json!({
                "userCode": code,
                "approve": true,
                "account": asked["person"]["id"],
                "workspace": asked["workspace"]["id"],
                "selected": [week(0), week(1)],
            }),
        );
        let device = device["device_code"].as_str().expect("a device code");
        let tokens = as_program(
            "oauth/token",
            &[
                ("grant_type", DEVICE),
                ("client_id", &client),
                ("device_code", device),
            ],
        );
        let token = tokens["access_token"].as_str().expect("a token");
        Self {
            token: token.to_owned(),
        }
    }

    /// Makes a folder as the app, and says whether it may.
    pub fn makes(&self, folder: &str) -> bool {
        let (address, _) = Tour::at().expect("a workspace that runs");
        let path = "workspace-api/capabilities/drive.folder.create";
        ureq::post(format!("{address}/{path}"))
            .header("authorization", format!("Bearer {}", self.token))
            .send_json(json!({ "name": folder }))
            .is_ok()
    }
}
