//! In which sizes a meeting sends its pictures, and what goes first when the network is narrow. The numbers are the
//! page's (`modules/meet/client/call/camera-layers.ts`).

use crate::rtp::{Codec, Encoding, Kind, Parameter, Priority};

/// How a track is sent. Left empty, the library decides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub codec: Option<Codec>,
    pub encodings: Vec<Encoding>,
    /// What the network is thought to carry at first, in kbit/s, so that the large size opens at once.
    pub start: Option<u32>,
}

/// Speech and what is shared go before the cameras.
pub fn first() -> Profile {
    Profile {
        encodings: vec![Encoding {
            active: Some(true),
            priority: Some(Priority::High),
            network_priority: Some(Priority::High),
            ..Encoding::default()
        }],
        ..Profile::default()
    }
}

/// The formats a picture may go out in: of those this device sends, the ones the call shares. That is all of them
/// where the server names none, or none that this device has.
pub fn shared(codecs: &[Codec], formats: &[String]) -> Vec<Codec> {
    let named = |codec: &&Codec| {
        let mut formats = formats.iter();
        codec.kind == Kind::Video
            && formats.any(|format| format.eq_ignore_ascii_case(&codec.mime_type))
    };
    let shared: Vec<_> = codecs.iter().filter(named).cloned().collect();
    if shared.is_empty() {
        codecs.to_vec()
    } else {
        shared
    }
}

/// A camera of at least 720 lines goes out in two sizes where the computer has the processors for it: a small one for
/// the grids of the others and a large one. A device without the call's H.264 sends VP8.
pub fn camera(codecs: &[Codec], (width, height): (u32, u32), cores: usize) -> Option<Profile> {
    if cores < 6 || width.min(height) < 720 {
        return None;
    }
    let named = |name: &str| {
        codecs
            .iter()
            .filter(move |codec| codec.mime_type.eq_ignore_ascii_case(name))
            .cloned()
            .collect::<Vec<_>>()
    };
    let h264 = named("video/h264")
        .into_iter()
        .find(|codec| codec.parameters.get("packetization-mode") == Some(&Parameter::from(1)));
    let sharp = h264.is_some();
    let codec = h264.or_else(|| named("video/vp8").into_iter().next())?;
    let size = |scale: f64, frames: f64, most: u64| Encoding {
        active: Some(true),
        scale_resolution_down_by: Some(scale),
        max_framerate: Some(frames),
        max_bitrate: Some(most),
        ..Encoding::default()
    };
    Some(Profile {
        codec: Some(codec),
        start: Some(if sharp { 1500 } else { 1000 }),
        encodings: vec![
            // Eight small pictures of a grid share what is left of the network.
            if sharp {
                size(8., 5., 60_000)
            } else {
                size(4., 15., 150_000)
            },
            size(1., 30., if sharp { 1_500_000 } else { 2_500_000 }),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rtp::Parameters;

    #[test]
    fn only_a_sharp_camera_on_a_strong_computer_goes_out_in_two_sizes() {
        let codec = |name: &str, parameters: &str| Codec {
            kind: Kind::Video,
            mime_type: name.into(),
            parameters: Parameters::read(parameters),
            ..Codec::default()
        };
        let vp8 = codec("video/VP8", "");
        let h264 = codec("video/H264", "packetization-mode=1;profile-level-id=42e01f");
        let other = codec("video/H264", "");
        let hd = (1280, 720);
        let chosen = camera(&[vp8.clone(), h264.clone()], hd, 8).unwrap();
        assert_eq!(
            (chosen.codec, chosen.start),
            (Some(h264.clone()), Some(1500))
        );
        let scales = chosen
            .encodings
            .iter()
            .map(|size| size.scale_resolution_down_by);
        assert_eq!(scales.collect::<Vec<_>>(), [Some(8.), Some(1.)]);
        let plain = camera(std::slice::from_ref(&vp8), hd, 8).unwrap();
        assert_eq!(
            (plain.codec, plain.encodings[1].max_bitrate),
            (Some(vp8.clone()), Some(2_500_000))
        );
        // The strong computer sends what the weakest of the others can show.
        let own = [vp8.clone(), h264.clone()];
        let formats = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        };
        let both = shared(&own, &formats(&["video/vp8", "video/h264"]));
        assert_eq!(both, own);
        let one = shared(&own, &formats(&["video/vp8"]));
        assert_eq!(one, std::slice::from_ref(&vp8));
        assert_eq!(camera(&one, hd, 8).unwrap().codec, Some(vp8.clone()));
        for none in [&[][..], &["video/av1"]] {
            assert_eq!(shared(&own, &formats(none)), own);
        }
        for (codecs, size, cores) in [
            (&[other][..], hd, 8),
            (std::slice::from_ref(&h264), hd, 4),
            (std::slice::from_ref(&h264), (1280, 360), 8),
        ] {
            assert_eq!(camera(codecs, size, cores), None);
        }
    }
}
