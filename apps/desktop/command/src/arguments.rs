//! The words after the command. What is understood is taken out, and what is left over is refused.

use crate::{
    outcome::{Outcome, Trouble},
    value,
};
use std::collections::VecDeque;

pub struct Arguments(VecDeque<String>);

/// `--wait [<seconds>]` and `--no-wait`.
pub struct Waiting {
    pub given: bool,
    pub no: bool,
    pub seconds: Option<f64>,
}

impl Arguments {
    pub fn new(words: Vec<String>) -> Self {
        Self(words.into())
    }
    pub fn first(&self) -> Option<&str> {
        self.0.front().map(String::as_str)
    }
    pub fn next(&mut self) -> Option<String> {
        self.0.pop_front()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn rest(self) -> Vec<String> {
        self.0.into()
    }

    /// Takes a flag that stands in front of everything, however often it does.
    pub fn leading(&mut self, name: &str) -> bool {
        let mut found = false;
        while self.first() == Some(name) {
            self.0.pop_front();
            found = true;
        }
        found
    }

    /// Takes every `--name` out, and says whether it was there.
    pub fn flag(&mut self, name: &str) -> bool {
        let before = self.0.len();
        self.0.retain(|word| word != name);
        self.0.len() < before
    }

    /// Takes `--name value` or `--name=value` out.
    pub fn value(&mut self, name: &str) -> Outcome<Option<String>> {
        let inline = |word: &str| {
            word.strip_prefix(name)
                .and_then(|rest| rest.strip_prefix('='))
                .map(str::to_owned)
        };
        let Some(at) = self
            .0
            .iter()
            .position(|word| word == name || inline(word).is_some())
        else {
            return Ok(None);
        };
        let missing = || Trouble::usage(format!("{name} needs a value."));
        let word = self.0.remove(at).expect("the word found");
        match inline(&word) {
            Some(value) if value.is_empty() => Err(missing()),
            Some(value) => Ok(Some(value)),
            None if self.0.get(at).is_some_and(|value| !value.starts_with("--")) => {
                Ok(self.0.remove(at))
            }
            None => Err(missing()),
        }
    }

    /// Takes the first word that is no flag.
    pub fn plain(&mut self) -> Option<String> {
        let at = self.0.iter().position(|word| !word.starts_with('-'))?;
        self.0.remove(at)
    }

    pub fn waiting(&mut self) -> Outcome<Waiting> {
        let no = self.flag("--no-wait");
        let Some(at) = self
            .0
            .iter()
            .position(|word| word == "--wait" || word.starts_with("--wait="))
        else {
            return Ok(Waiting {
                given: false,
                no,
                seconds: None,
            });
        };
        let word = self.0.remove(at).expect("the word found");
        let plain = |text: &String| {
            text.parse::<f64>().is_ok()
                && text
                    .chars()
                    .all(|letter| letter.is_ascii_digit() || letter == '.')
                && text.starts_with(|letter: char| letter.is_ascii_digit())
        };
        let text = match word.strip_prefix("--wait=") {
            Some(text) => Some(text.to_owned()),
            None if self.0.get(at).is_some_and(plain) => self.0.remove(at),
            None => None,
        };
        let seconds = text.map(|text| {
            value::number(&text)
                .filter(|seconds| *seconds >= 0.0)
                .ok_or_else(|| Trouble::usage("--wait takes a number of seconds."))
        });
        let seconds = seconds.transpose()?;
        if no {
            return Err(Trouble::usage("--wait and --no-wait cannot both be given."));
        }
        Ok(Waiting {
            given: true,
            no,
            seconds,
        })
    }

    pub fn wants_help(&self) -> bool {
        self.0.iter().any(|word| word == "--help" || word == "-h")
    }
    /// Whether help is all that is asked for.
    pub fn only_help(&self) -> bool {
        !self.is_empty() && self.0.iter().all(|word| word == "--help" || word == "-h")
    }

    pub fn nothing_else(&self, hint: &str) -> Outcome {
        if self.is_empty() {
            return Ok(());
        }
        let words: Vec<_> = self.0.iter().map(String::as_str).collect();
        Err(Trouble::usage(format!(
            "{} is not understood here. {hint}",
            words.join(" ")
        )))
    }
}
