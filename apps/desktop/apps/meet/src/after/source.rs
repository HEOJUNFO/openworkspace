//! What a link into a recording names, and finding it again. A passage that was cited may have moved in a later
//! revision of the transcript, or its words may have been corrected since: the page's
//! `modules/meet/client/knowledge-navigation.ts` says how the two are told apart.

use ows_api::{
    knowledge::{PassageGet, PassageGetInput},
    recording::{
        RecordingGet, RecordingGetInput, RecordingList, RecordingListInput,
        recording_get::Recording,
    },
    transcription::{
        TranscriptFind, TranscriptFindInput, TranscriptGet, TranscriptGetInput,
        transcript_get::{Segment, Transcript},
    },
};
use ows_client::api::Api;
use ows_ui::Route;

/// Something a recording is opened by.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// A recording, and the passage in it that is named, if one is.
    Recording { id: String, cited: Option<Cited> },
    /// A passage of a transcript.
    Passage(Cited),
    /// A point of minutes, and which of its passages.
    Minutes {
        summary: String,
        item: Option<usize>,
        revision: Option<i64>,
        evidence: Option<usize>,
    },
}

/// A passage as a link names it. Any of it may be missing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cited {
    pub transcript: Option<String>,
    pub call: Option<String>,
    pub revision: Option<i64>,
    pub segment: Option<String>,
    pub quote: Option<Quote>,
    pub passage: Option<String>,
}

/// The words that were cited, with what stood around them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quote {
    pub exact: String,
    pub prefix: String,
    pub suffix: String,
}

impl Cited {
    fn of(route: &Route) -> Self {
        let said = |name: &str| {
            let value = route.get(name)?.trim();
            (!value.is_empty()).then(|| value.to_owned())
        };
        let quote = said("quote").map(|exact| Quote {
            exact,
            prefix: route.get("prefix").unwrap_or_default().to_owned(),
            suffix: route.get("suffix").unwrap_or_default().to_owned(),
        });
        let revision = said("transcriptRevision").or(said("revision"));
        Self {
            transcript: said("transcript"),
            call: said("callId"),
            revision: revision.and_then(|revision| revision.parse().ok()),
            segment: said("segment"),
            quote,
            passage: said("passage"),
        }
    }

    fn names_something(&self) -> bool {
        self.segment.is_some() || self.quote.is_some() || self.passage.is_some()
    }
}

impl Source {
    /// The recording as a whole.
    pub fn recording(id: impl Into<String>) -> Self {
        Self::Recording {
            id: id.into(),
            cited: None,
        }
    }

    pub fn of(route: &Route) -> Option<Self> {
        let id = route.part(2)?.to_owned();
        let number = |at: usize| route.part(at).and_then(|part| part.parse::<i64>().ok());
        let cited = Cited::of(route);
        match route.part(1)? {
            "recording" => Some(Self::Recording {
                id,
                cited: Some(cited).filter(Cited::names_something),
            }),
            "transcript" => Some(Self::Passage(Cited {
                transcript: Some(id),
                revision: number(3),
                ..cited
            })),
            "transcript-anchor" => Some(Self::Passage(Cited {
                call: Some(id),
                revision: number(3),
                segment: route.part(4).map(str::to_owned),
                ..cited
            })),
            "minutes" => {
                let place = |at: usize| number(at).and_then(|it| usize::try_from(it).ok());
                Some(Self::Minutes {
                    summary: id,
                    item: place(3),
                    revision: number(4),
                    evidence: place(5),
                })
            }
            _ => None,
        }
    }
}

/// How a passage was found again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// Where the link says it is.
    Exact,
    /// Its words are elsewhere in the transcript now.
    Moved,
    /// Its words have changed. What is shown is the revision that was cited.
    Changed,
}

pub struct Found {
    pub how: How,
    pub transcript: Transcript,
    /// Not there for a point of minutes that rests on no passage.
    pub segment: Option<String>,
    pub recording: Option<Recording>,
}

/// Finds a cited passage, with the rights the reader has now. `None` where it is gone, or may not be read.
pub fn find(api: &Api, cited: &Cited) -> Option<Found> {
    let mut cited = cited.clone();
    if let Some(id) = &cited.passage {
        let input = PassageGetInput { id: id.clone() };
        let passage = api.call::<PassageGet>(&input).ok()?;
        let anchor = passage.anchor;
        let other = |named: &Option<String>, real: Option<&String>| {
            named.is_some() && named.as_ref() != real
        };
        if anchor.kind != "transcriptSegment"
            || other(&cited.transcript, Some(&passage.resource.id))
            || other(&cited.call, anchor.call_id.as_ref())
        {
            return None;
        }
        cited.transcript = Some(passage.resource.id);
        cited.call = cited.call.or(anchor.call_id);
        cited.segment = cited.segment.or(anchor.segment_id);
        let revision = anchor.transcript_revision;
        cited.revision = cited
            .revision
            .or(revision.and_then(|revision| revision.parse().ok()));
        cited.quote = cited.quote.or(anchor.quote.map(|quote| Quote {
            exact: quote.exact,
            prefix: quote.prefix.unwrap_or_default(),
            suffix: quote.suffix.unwrap_or_default(),
        }));
    }
    let id = match (&cited.transcript, &cited.call) {
        (Some(id), _) => id.clone(),
        (None, Some(call)) => transcript_of(api, call)?,
        (None, None) => return None,
    };
    let (latest, recording) = read(api, &id, None)?;
    let held = match (&recording, &latest.live_source) {
        (Some(recording), _) => Some(&recording.call_id),
        (None, live) => live.as_ref().map(|live| &live.call),
    };
    if cited.call.is_some() && cited.call.as_ref() != held {
        return None;
    }
    if let Some((how, segment)) = place(&latest, &cited) {
        return Some(Found {
            how,
            transcript: latest,
            segment: Some(segment),
            recording,
        });
    }
    let revision = cited.revision.filter(|it| *it != latest.revision)?;
    let (kept, _) = read(api, &id, Some(revision))?;
    let named = |segment: &&Segment| Some(&segment.segment_id) == cited.segment.as_ref();
    let by_id = kept.segments.iter().find(named);
    let quote = cited.quote.as_ref();
    let segment = by_id
        .or_else(|| quote.and_then(|quote| locate(&kept.segments, quote)))?
        .segment_id
        .clone();
    Some(Found {
        how: How::Changed,
        transcript: kept,
        segment: Some(segment),
        recording,
    })
}

/// A revision of a transcript with its recording, for the point of minutes that was drafted from it.
pub fn find_revision(
    api: &Api,
    transcript: &str,
    revision: i64,
    segment: Option<String>,
) -> Option<Found> {
    let (transcript, recording) = read(api, transcript, Some(revision))?;
    Some(Found {
        how: How::Exact,
        transcript,
        segment,
        recording,
    })
}

/// A finished transcript, and the recording it is of. Without a recording it was kept while the call ran.
fn read(api: &Api, id: &str, revision: Option<i64>) -> Option<(Transcript, Option<Recording>)> {
    let input = TranscriptGetInput {
        transcript: id.to_owned(),
        revision,
    };
    let transcript = api.call::<TranscriptGet>(&input).ok()?;
    if transcript.state != "ready" {
        return None;
    }
    let Some(recording) = &transcript.recording_ref else {
        return Some((transcript, None));
    };
    let input = RecordingGetInput {
        recording: recording.id.clone(),
    };
    let recording = api.call::<RecordingGet>(&input).ok()?;
    Some((transcript, Some(recording)))
}

/// The transcript of a call: the one that was kept while it ran, or else that of a recording the reader may open.
fn transcript_of(api: &Api, call: &str) -> Option<String> {
    let live = TranscriptFindInput {
        call: Some(call.to_owned()),
        ..Default::default()
    };
    if let Some(id) = api
        .call::<TranscriptFind>(&live)
        .ok()
        .and_then(|found| found.transcript)
    {
        return Some(id);
    }
    let input = RecordingListInput {
        call: Some(call.to_owned()),
        ..Default::default()
    };
    let recordings = api.call::<RecordingList>(&input).ok()?.recordings;
    recordings.into_iter().find_map(|recording| {
        let input = TranscriptFindInput {
            recording: Some(recording.id),
            source_revision: Some(recording.revision),
            call: None,
        };
        api.call::<TranscriptFind>(&input).ok()?.transcript
    })
}

/// Where the cited passage is in the latest transcript.
fn place(latest: &Transcript, cited: &Cited) -> Option<(How, String)> {
    let named = |segment: &&Segment| Some(&segment.segment_id) == cited.segment.as_ref();
    let by_id = latest.segments.iter().find(named);
    let quote = cited.quote.as_ref();
    let same = cited.revision.is_none_or(|it| it == latest.revision);
    let says = |segment: &Segment| {
        quote.is_none_or(|quote| segment.text.trim().contains(quote.exact.trim()))
    };
    if let Some(segment) = by_id.filter(|segment| same && says(segment)) {
        return Some((How::Exact, segment.segment_id.clone()));
    }
    let moved = locate(&latest.segments, quote?)?;
    Some((How::Moved, moved.segment_id.clone()))
}

/// The passage that has the words, and of several the one whose surroundings fit best.
fn locate<'a>(segments: &'a [Segment], quote: &Quote) -> Option<&'a Segment> {
    let exact = quote.exact.trim();
    if exact.is_empty() {
        return None;
    }
    let near = |mut texts: Box<dyn Iterator<Item = &'a Segment> + 'a>| {
        texts
            .find(|segment| !segment.text.trim().is_empty())
            .map_or("", |segment| segment.text.trim())
    };
    let mut best: Option<(i32, &Segment)> = None;
    for (at, segment) in segments.iter().enumerate() {
        let text = segment.text.trim();
        let Some(from) = text.find(exact) else {
            continue;
        };
        let mut score = if text == exact { 2 } else { 1 };
        let before = match &text[..from] {
            "" => near(Box::new(segments[..at].iter().rev())),
            before => before,
        };
        let after = match &text[from + exact.len()..] {
            "" => near(Box::new(segments[at + 1..].iter())),
            after => after,
        };
        let last: String = {
            let skip = quote.prefix.chars().count().saturating_sub(8);
            quote.prefix.chars().skip(skip).collect()
        };
        let first: String = quote.suffix.chars().take(8).collect();
        score += match () {
            _ if quote.prefix.is_empty() => 0,
            _ if before.ends_with(&quote.prefix) => 3,
            _ if before.ends_with(&last) => 1,
            _ => 0,
        };
        score += match () {
            _ if quote.suffix.is_empty() => 0,
            _ if after.starts_with(&quote.suffix) => 3,
            _ if after.starts_with(&first) => 1,
            _ => 0,
        };
        if best.is_none_or(|(known, _)| score > known) {
            best = Some((score, segment));
        }
    }
    best.map(|(_, segment)| segment)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(link: &str) -> Route {
        Route::parse(link, "").unwrap()
    }
    fn transcript(revision: i64, said: &[(&str, &str)]) -> Transcript {
        let segments = said.iter().map(|(id, text)| Segment {
            segment_id: (*id).into(),
            text: (*text).into(),
            ..Default::default()
        });
        Transcript {
            revision,
            segments: segments.collect(),
            ..Default::default()
        }
    }

    #[test]
    fn every_address_of_the_page_is_read() {
        let minutes = Source::of(&route("#/meet/minutes/m1/2/3/0"));
        assert_eq!(
            minutes,
            Some(Source::Minutes {
                summary: "m1".into(),
                item: Some(2),
                revision: Some(3),
                evidence: Some(0),
            })
        );
        let passage = Source::of(&route(
            "#/meet/transcript/t1/4?segment=s1&callId=c1&quote=a%20b",
        ));
        let Some(Source::Passage(cited)) = passage else {
            panic!("{passage:?}");
        };
        assert_eq!(cited.transcript.as_deref(), Some("t1"));
        assert_eq!(cited.revision, Some(4));
        assert_eq!(cited.segment.as_deref(), Some("s1"));
        assert_eq!(cited.quote.map(|quote| quote.exact).as_deref(), Some("a b"));
        let anchor = Source::of(&route("#/meet/transcript-anchor/c1/2/s9?startMs=10"));
        let Some(Source::Passage(cited)) = anchor else {
            panic!("{anchor:?}");
        };
        assert_eq!(cited.call.as_deref(), Some("c1"));
        assert_eq!(cited.segment.as_deref(), Some("s9"));
        assert_eq!(
            Source::of(&route("#/meet/recording/r1")),
            Some(Source::recording("r1"))
        );
        assert_eq!(Source::of(&route("#/meet/abc-defg-hij")), None);
    }

    #[test]
    fn a_passage_is_found_where_it_was_or_where_its_words_went() {
        let quote = |exact: &str| {
            Some(Quote {
                exact: exact.into(),
                ..Default::default()
            })
        };
        let latest = transcript(2, &[("a", "We start."), ("b", "Ship it on Monday.")]);
        let cited = |revision, segment: &str, exact: &str| Cited {
            revision: Some(revision),
            segment: Some(segment.into()),
            quote: quote(exact),
            ..Default::default()
        };
        let exact = place(&latest, &cited(2, "b", "on Monday"));
        assert_eq!(exact, Some((How::Exact, "b".into())));
        let moved = place(&latest, &cited(1, "a", "on Monday"));
        assert_eq!(moved, Some((How::Moved, "b".into())));
        assert_eq!(place(&latest, &cited(1, "b", "on Friday")), None);
    }

    #[test]
    fn of_equal_words_the_surroundings_decide() {
        let said = transcript(
            1,
            &[
                ("a", "Budget."),
                ("b", "Agreed."),
                ("c", "Launch."),
                ("d", "Agreed."),
            ],
        );
        let quote = Quote {
            exact: "Agreed.".into(),
            prefix: "Launch.".into(),
            suffix: String::new(),
        };
        let found = locate(&said.segments, &quote).map(|one| one.segment_id.as_str());
        assert_eq!(found, Some("d"));
    }
}
