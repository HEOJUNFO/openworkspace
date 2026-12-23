//! Where the parts of a flowchart stand. Nothing is placed by hand: the same definition is the same picture for
//! everyone, from top to bottom, with the paths of a choice side by side and what a loop repeats inside a frame.

use crate::model::tree::{Kind, Node, ROOT, STARTER, Slot};
use std::collections::HashSet;

pub const CARD: (f32, f32) = (288., 64.);
/// Between two steps: room for the place where one is put in.
const GAP: f32 = 46.;
const LABEL: f32 = 30.;
const BUS: f32 = 22.;
const BESIDE: f32 = 28.;
const FRAME: f32 = 18.;
/// The least a path takes, so that its name can be read.
const PATH: f32 = 190.;

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub pointer: String,
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Debug)]
pub struct Place {
    pub slot: Slot,
    /// Its middle.
    pub x: f32,
    pub y: f32,
    /// The end of the whole flow, which says in words what can be done there.
    pub last: bool,
}
#[derive(Clone, Debug)]
pub struct Label {
    /// The step it belongs to, and which of its parts it names.
    pub pointer: String,
    pub part: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
}
#[derive(Clone, Debug)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A part of the picture around its middle line, which is half its width.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub cards: Vec<Card>,
    pub places: Vec<Place>,
    pub labels: Vec<Label>,
    pub frames: Vec<Frame>,
    /// Lines with right angles, by their corners.
    pub lines: Vec<Vec<(f32, f32)>>,
}

impl Layout {
    pub fn new(nodes: &[Node], folded: &HashSet<String>) -> Self {
        let mut whole = Self::default();
        let steps = sequence(nodes, ROOT, folded);
        whole.width = steps.width.max(CARD.0);
        whole.card(STARTER, 0.);
        whole.put(steps, whole.width / 2., CARD.1);
        for place in &mut whole.places {
            place.last = place.slot.sequence == ROOT && place.slot.index == nodes.len();
        }
        whole
    }

    fn card(&mut self, pointer: &str, y: f32) {
        self.cards.push(Card {
            pointer: pointer.to_owned(),
            x: (self.width - CARD.0) / 2.,
            y,
        });
        self.height = self.height.max(y + CARD.1);
    }

    /// Puts a part in with its middle line at `middle` and its top at `top`.
    fn put(&mut self, part: Self, middle: f32, top: f32) {
        let left = middle - part.width / 2.;
        self.height = self.height.max(top + part.height);
        self.cards.extend(part.cards.into_iter().map(|card| Card {
            x: card.x + left,
            y: card.y + top,
            ..card
        }));
        self.places
            .extend(part.places.into_iter().map(|place| Place {
                x: place.x + left,
                y: place.y + top,
                ..place
            }));
        self.labels
            .extend(part.labels.into_iter().map(|label| Label {
                x: label.x + left,
                y: label.y + top,
                ..label
            }));
        self.frames
            .extend(part.frames.into_iter().map(|frame| Frame {
                x: frame.x + left,
                y: frame.y + top,
                ..frame
            }));
        let moved = |line: Vec<(f32, f32)>| line.into_iter().map(|(x, y)| (x + left, y + top));
        self.lines
            .extend(part.lines.into_iter().map(|line| moved(line).collect()));
    }

    pub fn card_at(&self, pointer: &str) -> Option<&Card> {
        self.cards.iter().find(|card| card.pointer == pointer)
    }

    /// The nearest card in a direction, for the arrow keys. The way there counts double across it.
    pub fn towards(&self, from: &str, (right, down): (f32, f32)) -> Option<&Card> {
        let start = self.card_at(from)?;
        let away = |card: &Card| {
            let (x, y) = (card.x - start.x, card.y - start.y);
            let (along, across) = if down == 0. {
                (x * right, y)
            } else {
                (y * down, x)
            };
            (along > 1.).then_some(along + 2. * across.abs())
        };
        self.cards
            .iter()
            .filter_map(|card| Some((away(card)?, card)))
            .min_by(|(one, _), (other, _)| one.total_cmp(other))
            .map(|(_, card)| card)
    }
}

/// Steps one under the other, with a place before, between and after them.
fn sequence(nodes: &[Node], at: &str, folded: &HashSet<String>) -> Layout {
    let parts: Vec<_> = nodes.iter().map(|node| step(node, folded)).collect();
    let mut whole = Layout {
        width: parts.iter().map(|part| part.width).fold(0., f32::max),
        ..Layout::default()
    };
    let middle = whole.width / 2.;
    let mut y = 0.;
    for index in 0..=parts.len() {
        whole.places.push(Place {
            slot: Slot {
                sequence: at.to_owned(),
                index,
            },
            x: middle,
            y: y + GAP / 2.,
            last: false,
        });
        whole.lines.push(vec![(middle, y), (middle, y + GAP)]);
        y += GAP;
        if let Some(part) = parts.get(index) {
            let height = part.height;
            whole.put(part.clone(), middle, y);
            y += height;
        }
    }
    whole.height = y;
    whole
}

fn step(node: &Node, folded: &HashSet<String>) -> Layout {
    let inside = node.inside();
    if inside.is_empty() || folded.contains(&node.pointer) {
        let mut card = Layout {
            width: CARD.0,
            ..Layout::default()
        };
        card.card(&node.pointer, 0.);
        return card;
    }
    let parts: Vec<_> = inside
        .into_iter()
        .map(|(at, steps)| sequence(steps, &at, folded))
        .collect();
    match &node.kind {
        Kind::Loop(_) | Kind::Group(_) => {
            let inner = parts.into_iter().next().unwrap_or_default();
            framed(|whole| {
                whole.width = inner.width.max(CARD.0);
                whole.card(&node.pointer, 0.);
                whole.put(inner, whole.width / 2., CARD.1);
            })
        }
        Kind::Try(..) => framed(|whole| {
            *whole = beside(&node.pointer, parts);
        }),
        _ => beside(&node.pointer, parts),
    }
}

/// A card over parts that stand side by side and join again below.
fn beside(pointer: &str, parts: Vec<Layout>) -> Layout {
    let widths: Vec<_> = parts.iter().map(|part| part.width.max(PATH)).collect();
    let across = widths.iter().sum::<f32>() + BESIDE * (parts.len() - 1) as f32;
    let tallest = parts.iter().map(|part| part.height).fold(0., f32::max);
    let mut whole = Layout {
        width: across.max(CARD.0),
        ..Layout::default()
    };
    whole.card(pointer, 0.);
    let middle = whole.width / 2.;
    let top = CARD.1 + BUS;
    let bottom = top + LABEL + tallest;
    let mut left = middle - across / 2.;
    for (at, (part, width)) in parts.into_iter().zip(widths).enumerate() {
        let x = left + width / 2.;
        left += width + BESIDE;
        whole.lines.push(vec![
            (middle, CARD.1),
            (middle, top - BUS / 2.),
            (x, top - BUS / 2.),
            (x, top),
        ]);
        whole.labels.push(Label {
            pointer: pointer.to_owned(),
            part: at,
            x,
            y: top + LABEL / 2.,
            width,
        });
        let end = top + LABEL + part.height;
        whole.put(part, x, top + LABEL);
        whole.lines.push(vec![
            (x, end),
            (x, bottom + BUS / 2.),
            (middle, bottom + BUS / 2.),
            (middle, bottom + BUS),
        ]);
    }
    whole.height = bottom + BUS;
    whole
}

fn framed(fill: impl FnOnce(&mut Layout)) -> Layout {
    let mut inner = Layout::default();
    fill(&mut inner);
    let (width, height) = (inner.width + 2. * FRAME, inner.height + FRAME);
    let mut whole = Layout {
        width,
        ..Layout::default()
    };
    whole.frames.push(Frame {
        x: 0.,
        y: 0.,
        width,
        height,
    });
    whole.put(inner, width / 2., FRAME);
    whole.height = height;
    whole
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tree::{read, walk};
    use serde_json::{Value, json};

    #[test]
    fn every_step_has_a_place_of_its_own() {
        let page: Value =
            serde_json::from_str(include_str!("../../tests/as_the_page.json")).unwrap();
        for step in page["steps"].as_array().unwrap() {
            let nodes = read(&step["makes"]);
            let layout = Layout::new(&nodes, &HashSet::new());
            assert_eq!(layout.cards.len(), walk(&nodes).len() + 1);
            for (at, one) in layout.cards.iter().enumerate() {
                assert!(one.x >= 0. && one.x + CARD.0 <= layout.width + 0.01);
                assert!(one.y + CARD.1 <= layout.height + 0.01);
                for other in &layout.cards[at + 1..] {
                    let apart =
                        (one.x - other.x).abs() >= CARD.0 || (one.y - other.y).abs() >= CARD.1;
                    assert!(apart, "{one:?} {other:?}");
                }
            }
        }
    }

    #[test]
    fn the_arrows_find_the_next_card() {
        let nodes = read(&json!({ "do": [{ "a": { "set": {} } }, { "b": { "set": {} } }] }));
        let layout = Layout::new(&nodes, &HashSet::new());
        assert_eq!(
            layout.towards("/do/0/a", (0., 1.)).unwrap().pointer,
            "/do/1/b"
        );
        assert_eq!(
            layout.towards("/do/0/a", (0., -1.)).unwrap().pointer,
            STARTER
        );
        assert_eq!(layout.towards("/do/0/a", (1., 0.)), None);
    }
}
