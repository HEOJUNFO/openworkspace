//! Asks a workspace from a terminal, as the client does: `ask <address> <cookie file> <capability> [input] [seconds]`.
//! With seconds, it then prints the changes that arrive in that time. For trying the client against a server.
use ows_client::{Address, Api, Client, live};
use std::time::{Duration, Instant};

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let address = Address::parse(&arguments[0]).expect("an address");
    let cookie = std::fs::read_to_string(&arguments[1]).expect("a file with the session's cookie");
    let api = Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US");
    let input = arguments
        .get(3)
        .map_or(Ok(serde_json::json!({})), |input| {
            serde_json::from_str(input)
        })
        .expect("the input is JSON");
    let (_channel, heard) = live::queue(api.clone());
    match api.call_value(&arguments[2], &input) {
        Ok(answer) => println!("{answer}"),
        Err(error) => println!("{error}"),
    }
    let until = Instant::now()
        + Duration::from_secs(
            arguments
                .get(4)
                .map_or(0, |seconds| seconds.parse().unwrap()),
        );
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        if let Ok(live) = heard.recv_timeout(left) {
            println!("{live:?}");
        }
    }
}
