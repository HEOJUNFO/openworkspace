//! Who stands on the stage and how large. Pure rules, the page's own (`modules/meet/client/call/roster.ts`).

use ows_api::rtc::call_get::Participant;
use std::collections::HashSet;

/// The most people the stage shows at once.
pub const MOST: usize = 16;
pub const GAP: f32 = 8.;
/// From this size of the stage on, one's own picture floats over the other person's in a call of two.
const FLOATS: (f32, f32) = (720., 400.);
const WIDE: f32 = 16. / 9.;

/// The people the stage shows, in their order. A large meeting shows oneself, whoever has a camera on, agents and
/// raised hands before the others.
pub fn chosen<'a>(
    people: Vec<&'a Participant>,
    you: &str,
    cameras: &HashSet<&str>,
) -> Vec<&'a Participant> {
    if people.len() <= MOST {
        return people;
    }
    let is_agent = |it: &&Participant| it.kind.as_deref() == Some("agent") || it.hand.is_some();
    let first = |it: &&Participant| it.id == you || cameras.contains(it.id.as_str());
    let ranked = people.iter().copied().filter(first);
    let ranked = ranked
        .chain(people.iter().copied().filter(is_agent))
        .chain(people.iter().copied());
    let mut taken = HashSet::new();
    for person in ranked {
        if taken.len() < MOST {
            taken.insert(person.id.as_str());
        }
    }
    let shown = people.into_iter();
    shown.filter(|it| taken.contains(it.id.as_str())).collect()
}

/// How many are in the call, for a roster that may name only some of a large one.
pub fn count(people: usize, complete: bool) -> String {
    if !complete && people > MOST {
        format!("{MOST}+")
    } else {
        people.to_string()
    }
}

pub fn floats(people: usize, width: f32, height: f32) -> bool {
    people == 2 && width >= FLOATS.0 && height >= FLOATS.1
}

/// Tiles of one size in rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub columns: usize,
    pub width: f32,
    pub height: f32,
}

/// The arrangement in which a picture of 16 to 9 is largest.
pub fn grid(count: usize, width: f32, height: f32) -> Grid {
    let count = count.max(1);
    let mut best = Grid {
        columns: 1,
        width: 0.,
        height: 0.,
    };
    let mut largest = -1.;
    for columns in 1..=count {
        let rows = count.div_ceil(columns);
        let wide = ((width - GAP * (columns - 1) as f32) / columns as f32).max(1.);
        let high = ((height - GAP * (rows - 1) as f32) / rows as f32).max(1.);
        let shown = wide.min(high * WIDE);
        if shown > largest {
            largest = shown;
            best = Grid {
                columns,
                // A tile fills its place, but is neither a strip nor a tower.
                width: wide.min(high * WIDE),
                height: high.min(wide),
            };
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people(count: usize) -> Vec<Participant> {
        let one = |at: usize| Participant {
            id: format!("p{at}"),
            ..Default::default()
        };
        (0..count).map(one).collect()
    }

    #[test]
    fn a_large_meeting_shows_whoever_there_is_something_to_see_of() {
        let mut all = people(20);
        all[17].hand = Some(1);
        all[18].kind = Some("agent".into());
        let cameras = HashSet::from(["p19"]);
        let shown = chosen(all.iter().collect(), "p16", &cameras);
        let ids: Vec<_> = shown.iter().map(|it| it.id.as_str()).collect();
        assert_eq!(ids.len(), MOST);
        assert_eq!(ids[12..], ["p16", "p17", "p18", "p19"]);
        assert_eq!(ids[11], "p11");
        let few = people(3);
        assert_eq!(chosen(few.iter().collect(), "p0", &cameras).len(), 3);
        assert_eq!(
            (count(17, false), count(17, true)),
            ("16+".into(), "17".into())
        );
    }

    #[test]
    fn tiles_are_as_large_as_they_can_be() {
        assert_eq!(grid(1, 1600., 900.).columns, 1);
        assert_eq!(grid(2, 1600., 700.).columns, 2);
        assert_eq!(grid(2, 500., 900.).columns, 1);
        assert_eq!(grid(3, 1800., 500.).columns, 3);
        assert_eq!(grid(4, 1200., 800.).columns, 2);
        assert_eq!(grid(16, 1200., 800.).columns, 4);
        for count in 1..=MOST {
            let it = grid(count, 1000., 640.);
            let rows = count.div_ceil(it.columns);
            let wide = it.width * it.columns as f32 + GAP * (it.columns - 1) as f32;
            let high = it.height * rows as f32 + GAP * (rows - 1) as f32;
            assert!(wide <= 1000.5 && high <= 640.5, "{count}: {it:?}");
        }
        assert!(floats(2, 900., 600.) && !floats(2, 600., 600.) && !floats(3, 900., 600.));
    }
}
