//! The rules of formats against what mediasoup-client makes of the same capabilities (`scripts/desktop-negotiation.ts`).

use ows_calls::rtp::{self, Capabilities, Kind, Sent};
use serde_json::Value;

#[test]
fn formats_are_matched_as_the_page_matches_them() {
    let recorded: Vec<Value> =
        serde_json::from_str(include_str!("negotiation/rules.json")).unwrap();
    assert_eq!(recorded.len(), 6);
    for case in recorded {
        let name = case["name"].as_str().unwrap();
        let read = |what: &str| serde_json::from_value::<Capabilities>(case[what].clone()).unwrap();
        let (mut local, mut router) = (read("local"), read("router"));
        rtp::normalize(&mut local).unwrap();
        rtp::normalize(&mut router).unwrap();
        let shared = rtp::shared(&mut local, &mut router);
        for (what, sending) in [("receives", false), ("sends", true)] {
            let own = serde_json::to_value(shared.capabilities(sending)).unwrap();
            assert_eq!(filled(own), filled(case[what].clone()), "{name}: {what}");
        }
        for kind in [Kind::Audio, Kind::Video] {
            for (what, mut own) in [
                ("sending", shared.sending(kind)),
                ("answering", shared.answering(kind)),
            ] {
                own.codecs = rtp::chosen(own.codecs, None).unwrap_or_default();
                let theirs = &case[kind.name()][what];
                let theirs: Sent = serde_json::from_value(theirs.clone()).unwrap();
                assert_eq!(own, theirs, "{name}: {what} {}", kind.name());
            }
        }
    }
}

/// An empty parameter of a feedback and none at all are the same.
fn filled(mut capabilities: Value) -> Value {
    for codec in capabilities["codecs"].as_array_mut().unwrap() {
        for feedback in codec["rtcpFeedback"].as_array_mut().unwrap() {
            let feedback = feedback.as_object_mut().unwrap();
            feedback.entry("parameter").or_insert("".into());
        }
    }
    capabilities
}
