//! One turn of a conversation as it is shown: what the person said, and what the assistant did and answered, in order.
//! While a run works, its events change the turn; one from the history is whole already. The events are `RunEvent` of
//! modules/copilot/contracts/runs.ts.

use ows_api::copilot::{
    run_read::{Ask, Attachment, Step},
    session_read::Turn as Run,
};
use serde::Deserialize;
use serde_json::Value;

/// What a run tells, by its `type`. Each fills the fields it has.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Told {
    pub r#type: String,
    pub seq: i64,
    pub at: f64,
    message: String,
    delta: String,
    text: String,
    call: String,
    capability: String,
    title: String,
    effect: String,
    input: Value,
    outcome: String,
    reason: Option<String>,
    output_file: Option<String>,
    output_worktree: Option<String>,
    ask: Value,
    state: String,
    error: Option<String>,
    flow_draft: Option<String>,
    search_sources: bool,
    attachments: Vec<Attachment>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Something of the answer. `message` tells it from others of the run.
    Text { message: String, text: String },
    /// A call, and the label its input leads to where the capability has more than one.
    Step {
        step: Box<Step>,
        variant: &'static str,
    },
    /// What the person added while it worked.
    Said(String),
}

#[derive(Clone, Debug)]
pub struct Turn {
    pub run: Run,
    pub parts: Vec<Part>,
    pub ask: Option<Ask>,
    /// The number of the last event the turn has.
    pub seq: i64,
    /// Whether the answer comes from sources that are checked again when they change.
    pub searched: bool,
}

impl Turn {
    /// A run that has just begun: its events tell the rest.
    pub fn begun(run: Run) -> Self {
        Self {
            run,
            parts: vec![],
            ask: None,
            seq: 0,
            searched: false,
        }
    }

    /// A run as it was kept: its calls, then its answer.
    pub fn kept(run: Run) -> Self {
        let mut parts: Vec<_> = run
            .steps
            .iter()
            .map(|step| Part::Step {
                step: Box::new(step.clone()),
                variant: "",
            })
            .collect();
        if !run.answer.is_empty() {
            parts.push(Part::Text {
                message: "answer".into(),
                text: run.answer.clone(),
            });
        }
        Self {
            ask: run.ask.clone(),
            parts,
            seq: 0,
            searched: false,
            run,
        }
    }

    pub fn ended(&self) -> bool {
        ended(&self.run)
    }
    /// Whether the answer is limited to sources the person chose.
    pub fn scoped(&self) -> bool {
        self.searched
            || (self.run.source_selection.as_ref()).is_some_and(|sources| !sources.is_empty())
    }

    /// Whether a tool runs or waits, after which nothing was written yet.
    pub fn busy(&self) -> bool {
        matches!(self.parts.last(), Some(Part::Step { step, .. })
            if matches!(step.outcome.as_str(), "running" | "waiting"))
    }

    /// The files this run made, each once with the worktree it was written in last.
    pub fn outputs(&self) -> Vec<(String, Option<String>)> {
        if !matches!(self.run.state.as_str(), "done" | "failed") {
            return vec![];
        }
        let mut files: Vec<(String, Option<String>)> = vec![];
        for part in &self.parts {
            let Part::Step { step, .. } = part else {
                continue;
            };
            let (Some(file), "done") = (&step.output_file, step.outcome.as_str()) else {
                continue;
            };
            files.retain(|(known, _)| known != file);
            files.push((file.clone(), step.output_worktree.clone()));
        }
        files
    }

    /// Takes one of the run's events. One it has already changes nothing.
    pub fn hear(&mut self, told: Told) {
        if told.seq <= self.seq {
            return;
        }
        self.seq = told.seq;
        match told.r#type.as_str() {
            "run.started" if !told.attachments.is_empty() => {
                self.run.attachments = Some(told.attachments);
            }
            "text.delta" => {
                match self.text_of(&told.message) {
                    Some(text) => text.push_str(&told.delta),
                    None => self.parts.push(Part::Text {
                        message: told.message,
                        text: told.delta,
                    }),
                }
                self.gather();
            }
            "text.done" => {
                match self.text_of(&told.message) {
                    Some(text) => *text = told.text,
                    None => self.parts.push(Part::Text {
                        message: told.message,
                        text: told.text,
                    }),
                }
                self.gather();
            }
            "tool.started" => self.parts.push(Part::Step {
                variant: variant(&told.capability, &told.input),
                step: Box::new(Step {
                    call: told.call,
                    capability: told.capability,
                    title: told.title,
                    effect: told.effect,
                    outcome: "running".into(),
                    at: told.at,
                    ..Default::default()
                }),
            }),
            "tool.ended" => {
                if let Some(step) = self.step_of(&told.call) {
                    step.outcome = told.outcome;
                    step.ended_at = Some(told.at);
                    step.reason = told.reason;
                    step.output_file = told.output_file;
                    step.output_worktree = told.output_worktree;
                }
            }
            "ask" => {
                self.ask = serde_json::from_value::<Ask>(told.ask).ok();
                let call = self.ask.as_ref().map(|ask| ask.call.clone());
                if let Some(step) = call.and_then(|call| self.step_of(&call)) {
                    step.outcome = "waiting".into();
                }
            }
            "answered" => self.ask = None,
            "steered" => self.parts.push(Part::Said(told.text)),
            "state" => self.run.state = told.state,
            "run.finished" => {
                self.run.state = told.state;
                self.run.ended_at = Some(told.at);
                self.run.error = told.error;
                self.run.flow_draft = told.flow_draft.or(self.run.flow_draft.take());
                self.searched |= told.search_sources;
                self.ask = None;
            }
            _ => {}
        }
    }

    /// Takes how the run stands after its stream broke, and keeps what was heard of it.
    pub fn stands(&mut self, run: Run) {
        if self.parts.is_empty() {
            *self = Self::kept(run);
            return;
        }
        self.ask = run.ask.clone();
        for step in &run.steps {
            if let Some(known) = self.step_of(&step.call) {
                *known = step.clone();
            }
        }
        // The kept answer is whole; of what was heard, the end may be missing.
        let heard = std::mem::replace(&mut self.run, run).answer;
        if !ended(&self.run) || self.run.answer.len() <= heard.len() {
            self.run.answer = heard;
            return;
        }
        self.parts.retain(|part| !matches!(part, Part::Text { .. }));
        self.parts.push(Part::Text {
            message: "answer".into(),
            text: self.run.answer.clone(),
        });
    }

    fn text_of(&mut self, message: &str) -> Option<&mut String> {
        self.parts.iter_mut().find_map(|part| match part {
            Part::Text { message: of, text } if of == message => Some(text),
            _ => None,
        })
    }
    fn step_of(&mut self, call: &str) -> Option<&mut Step> {
        self.parts.iter_mut().find_map(|part| match part {
            Part::Step { step, .. } if step.call == call => Some(&mut **step),
            _ => None,
        })
    }
    fn gather(&mut self) {
        let texts = self.parts.iter().filter_map(|part| match part {
            Part::Text { text, .. } => Some(text.as_str()),
            _ => None,
        });
        self.run.answer = texts.collect::<Vec<_>>().join("\n\n");
    }
}

pub fn ended(run: &Run) -> bool {
    matches!(run.state.as_str(), "done" | "failed" | "cancelled")
}

/// Which of its labels a capability has for what it was given.
fn variant(capability: &str, input: &Value) -> &'static str {
    if capability == "drive.folder.create" && input.get("name").is_some() {
        if input["project"] == true {
            ".sharedDrive"
        } else {
            ".folder"
        }
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn told(value: Value) -> Told {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn a_turn_grows_with_what_its_run_tells() {
        let mut turn = Turn::begun(Run {
            id: "run".into(),
            state: "running".into(),
            ..Default::default()
        });
        for event in [
            json!({"type":"run.started","seq":1,"at":1}),
            json!({"type":"text.delta","seq":2,"message":"a","delta":"Let me "}),
            json!({"type":"text.delta","seq":3,"message":"a","delta":"look."}),
            json!({"type":"text.delta","seq":3,"message":"a","delta":"look."}),
            json!({"type":"tool.started","seq":4,"call":"1","capability":"drive.folder.create","title":"Make","effect":"write","input":{"name":"Plans"},"target":false,"at":5}),
            json!({"type":"ask","seq":5,"ask":{"id":"r","call":"1","capability":"drive.folder.create","effect":"write","question":"Make?"}}),
        ] {
            turn.hear(told(event));
        }
        assert_eq!(turn.run.answer, "Let me look.");
        assert!(turn.busy() && turn.ask.as_ref().is_some_and(|ask| ask.id == "r"));
        assert!(
            matches!(&turn.parts[1], Part::Step { variant: ".folder", step } if step.outcome == "waiting")
        );
        for event in [
            json!({"type":"answered","seq":6,"ask":"r","allowed":true}),
            json!({"type":"tool.ended","seq":7,"call":"1","outcome":"done","outputFile":"file","at":8}),
            json!({"type":"steered","seq":8,"text":"In red"}),
            json!({"type":"text.done","seq":9,"message":"b","text":"Made it."}),
            json!({"type":"run.finished","seq":10,"state":"done","at":11}),
        ] {
            turn.hear(told(event));
        }
        assert!(turn.ended() && turn.ask.is_none() && !turn.busy());
        assert_eq!(turn.run.answer, "Let me look.\n\nMade it.");
        assert_eq!(turn.outputs(), [("file".to_owned(), None)]);
        assert_eq!(turn.parts[2], Part::Said("In red".into()));
    }

    #[test]
    fn a_broken_stream_is_made_whole_by_the_run() {
        let mut turn = Turn::begun(Run::default());
        turn.hear(told(
            json!({"type":"text.delta","seq":1,"message":"a","delta":"Half of"}),
        ));
        turn.stands(Run {
            state: "done".into(),
            answer: "Half of it, and the rest.".into(),
            ..Default::default()
        });
        assert_eq!(turn.parts.len(), 1);
        assert_eq!(turn.run.answer, "Half of it, and the rest.");
        assert!(turn.ended());
    }
}
