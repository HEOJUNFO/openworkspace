//! What is shown while the workspace does not answer: each place says so and offers to try again, which works once the
//! workspace is back.

use crate::{SIZE, Server, go, own_name, place};
use ows_client::testing::Relay;
use ows_shell::testing::tour_at;
use ows_ui::{Language, tour::Tour};
use serde_json::json;

fn unanswered(look: &str, language: Language) {
    let name = "flows-unanswered";
    let Some((address, cookie)) = place(name, look) else {
        return;
    };
    let server = Server::new();
    let steps = json!([{ "note": { "set": { "note": 1 } } }]);
    let flow = server.flow(&own_name("unanswered"), json!({}), steps);
    let run = server.run(&flow);
    server.ended(&run);

    let relay = Relay::to(address.strip_prefix("http://").expect("without encryption"));
    let entries = vec![ows_flows::entry()];
    let at = (relay.address.clone(), cookie.as_str());
    let mut tour = tour_at(&at.0.to_string(), at.1, name, look, language, SIZE, entries);
    tour.wait("card flows");
    relay.cut();
    tour.wait("offline");
    tour.click("card flows");
    // The way back is each place's own button, pressed as soon as the workspace is there again.
    let again = |tour: &mut Tour, shot: &str, shown: &str| {
        tour.wait("retry");
        tour.shot(shot);
        relay.mend();
        tour.click("retry");
        tour.wait(shown);
        tour.wait_gone("retry");
        relay.cut();
        tour.wait("offline");
    };
    again(&mut tour, "home", "use-featured");
    go(&mut tour, ["flows", "mine"]);
    again(&mut tour, "list", "filter-view");
    go(&mut tour, ["flows", "f", &flow]);
    again(&mut tour, "editor", "step note");
    go(&mut tour, ["flows", "activity"]);
    again(&mut tour, "runs", "activity-flow");
    go(&mut tour, ["flows", "r", &run]);
    again(&mut tour, "run", "state done");
    go(&mut tour, ["flows", "traces"]);
    again(&mut tour, "traces", "timeline");
    go(&mut tour, ["flows", "catalog"]);
    again(&mut tour, "library", "search-steps");
    go(&mut tour, ["flows", "connections", "mine"]);
    again(&mut tour, "connections", "add-server");
    // A workspace that answers may refuse: a flow that is not there, or no longer the person's to see.
    relay.mend();
    tour.wait("online");
    go(&mut tour, ["flows", "f", "no-such-flow"]);
    tour.wait("retry");
    tour.shot("refused");
    tour.click("back");
    tour.wait("search-flows");
    server.remove(&flow);
}

walks!(unanswered);
