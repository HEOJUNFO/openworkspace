//! The files of a recording, as they are named and saved. Nothing here plays them: they are Ogg, WebM and MP4, which
//! the browser and the person's own players read.

use super::Recording;
use gpui::{App, Context, SharedString, Window};
use ows_api::recording::recording_get::Object;
use ows_client::transfer;
use ows_ui::{
    Calls, Route, Words, files,
    parts::{toast, toast_problem},
    workspace::open_in_browser,
};
use std::path::PathBuf;

/// What of a recording can be played or saved, the whole meeting first.
pub fn playable(recording: &Recording) -> Vec<Object> {
    if !matches!(recording.state.as_str(), "ready" | "partial") {
        return vec![];
    }
    let mut objects = recording.objects.clone();
    objects.sort_by_key(|object| object.track.is_some());
    objects
}

/// What a file of a recording holds: the whole meeting, or whose microphone, camera or screen.
pub fn label_of(recording: &Recording, object: &Object, cx: &App) -> SharedString {
    let holds = |track: &&ows_api::recording::recording_get::Track| {
        let part = |object: &Option<String>, name: &str| object.as_deref() == Some(name);
        part(&track.object, &object.name)
            || track
                .segments
                .iter()
                .any(|it| part(&it.object, &object.name))
    };
    let Some(track) = recording.tracks.iter().find(holds) else {
        let format = if object.media_type.contains("mp4") {
            "MP4"
        } else {
            "WebM"
        };
        let sound = recording.tracks.iter().any(|track| track.kind == "audio");
        return if object.media_type.starts_with("audio/") {
            cx.text("meet.recording.combinedAudio")
        } else if sound {
            cx.text_with("meet.recording.combinedVideo", &[("format", format.into())])
        } else {
            cx.text_with("meet.recording.videoOnly", &[("format", format.into())])
        };
    };
    let source = cx.text(match track.source.as_str() {
        "microphone" => "meet.devices.microphone",
        "camera" => "meet.devices.camera",
        "screen-audio" => "meet.recording.screenAudio",
        _ => "meet.recording.screen",
    });
    let given = [
        ("name", (&track.user.name).into()),
        ("source", source.to_string().into()),
    ];
    let mut label = cx.text_with("meet.recording.source", &given);
    let same = recording
        .tracks
        .iter()
        .filter(|one| one.user.id == track.user.id && one.source == track.source);
    let same: Vec<_> = same.map(|one| &one.id).collect();
    let numbered = |id: &str, label: SharedString, number: usize| {
        let given = [
            ("source", label.to_string().into()),
            ("number", number.into()),
        ];
        cx.text_with(id, &given)
    };
    if same.len() > 1 {
        let at = same.iter().position(|id| **id == track.id).unwrap_or(0);
        label = numbered("meet.recording.take", label, at + 1);
    }
    let named = |object: &Option<String>, name: &str| object.as_deref() == Some(name);
    let part = track
        .segments
        .iter()
        .find(|it| named(&it.object, &object.name));
    match part.filter(|_| track.segments.len() > 1) {
        Some(part) => numbered("meet.recording.segment", label, part.index as usize + 1),
        None => label,
    }
}

/// Saves a file of a recording where the person says.
pub fn save<V: 'static>(
    recording: &Recording,
    object: &Object,
    window: &Window,
    cx: &mut Context<V>,
) {
    let route = format!(
        "/workspace-api/recording/recordings/{}/objects/{}?download=1",
        recording.id, object.name
    );
    files::place(&object.name, window, cx, move |_, path, window, cx| {
        fetch(route, path, window, cx);
    });
}

fn fetch<V: 'static>(route: String, path: PathBuf, window: &Window, cx: &mut Context<V>) {
    let name = path.file_name().unwrap_or_default();
    let name = name.to_string_lossy().into_owned();
    cx.work_in(
        window,
        move |api| transfer::download(&api, &route, &path, |_, _| true),
        move |_, answer, window, cx| match answer {
            Ok(_) => saved(&name, window, cx),
            Err(error) => toast_problem(&error, window, cx),
        },
    );
}

/// Saves text the workspace wrote, where the person says.
pub fn save_text<V: 'static>(name: &str, text: String, window: &Window, cx: &mut Context<V>) {
    files::place(name, window, cx, move |_, path, window, cx| {
        let name = path.file_name().unwrap_or_default();
        let name = name.to_string_lossy().into_owned();
        match std::fs::write(&path, text) {
            Ok(()) => saved(&name, window, cx),
            Err(error) => {
                let error = ows_ui::CallError::Unreadable(error.to_string());
                toast_problem(&error, window, cx);
            }
        }
    });
}

fn saved(name: &str, window: &mut Window, cx: &mut App) {
    let given = [("name", name.into())];
    toast(cx.text_with("meet.detail.saved", &given), window, cx);
}

/// Plays a recording where it can be played, from a passage of its transcript where one is named.
pub fn play(
    recording: &str,
    passage: Option<(
        &ows_api::transcription::transcript_get::Transcript,
        &ows_api::transcription::transcript_get::Segment,
    )>,
    window: &mut Window,
    cx: &mut App,
) {
    let mut route = Route::of(["file", recording]);
    if let Some((transcript, segment)) = passage {
        route = route
            .with("transcript", transcript.id.clone())
            .with("transcriptRevision", transcript.revision.to_string())
            .with("segment", segment.segment_id.clone())
            .with("startMs", segment.start_ms.to_string())
            .with("endMs", segment.end_ms.to_string());
    }
    open_in_browser(&route, cx);
    toast(cx.text("meet.detail.playsInBrowser"), window, cx);
}
