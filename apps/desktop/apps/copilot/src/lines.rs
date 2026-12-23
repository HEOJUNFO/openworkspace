//! A chart of lines: every series on one scale, so that a crossing shows. Under the pointer stand the values of one
//! label. Drawn here because a chart of `gpui-component` holds one series and writes its axis as it counts.

use crate::{
    shown::{legend, tone},
    visual::{Series, amount},
};
use gpui::{
    AnyElement, App, IntoElement, ParentElement, PathBuilder, SharedString, Styled, canvas, div,
    point, prelude::*, px, relative,
};
use gpui_component::tooltip::Tooltip;
use ows_ui::{
    Paints,
    parts::{column, quiet, row},
};

const HEIGHT: f32 = 180.;

/// The marks of the scale: four or five round numbers around everything there is.
fn marks(series: &[Series]) -> Vec<f64> {
    let all = || series.iter().flat_map(|one| one.values.iter().copied());
    let (low, high) = (all().fold(0., f64::min), all().fold(0., f64::max));
    let high = if high > low { high } else { low + 1. };
    let range = high - low;
    let size = 10f64.powf((range / 4.).log10().floor());
    let step = [1., 2., 2.5, 5., 10.]
        .into_iter()
        .map(|step| step * size)
        .find(|step| *step * 4. >= range * 0.999)
        .unwrap_or(range);
    let first = (low / step).floor() as i64;
    let last = (high / step).ceil() as i64;
    // Rounded, so that 0.1 + 0.2 is written as 0.3.
    let round = |value: f64| (value * 1e6).round() / 1e6;
    (first..=last).map(|at| round(at as f64 * step)).collect()
}

pub fn lines(
    labels: &[String],
    series: &[Series],
    chosen: usize,
    unit: &str,
    cx: &App,
) -> AnyElement {
    let paint = cx.paint();
    let marks = marks(series);
    let (low, high) = (marks[0], marks[marks.len() - 1]);
    let height = move |value: f64| ((value - low) / (high - low)) as f32;
    let scale = marks.iter().map(|mark| {
        div()
            .absolute()
            .right(px(8.))
            .top(px(HEIGHT * (1. - height(*mark)) - 8.))
            .child(quiet(amount(*mark, unit), cx))
    });
    let rules = marks.iter().map(|mark| {
        div()
            .absolute()
            .w_full()
            .h(px(1.))
            .top(relative(1. - height(*mark)))
            .bg(paint.outline_variant)
    });
    // Each label has a column of its own, and its points stand in the middle of it.
    let count = labels.len() as f32;
    let drawn: Vec<_> = (series.iter().enumerate())
        .map(|(at, one)| {
            let heights: Vec<_> = one.values.iter().map(|value| height(*value)).collect();
            (heights, tone(at, cx), if at == chosen { 2.5 } else { 1.5 })
        })
        .collect();
    let curves = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            for (heights, ink, width) in &drawn {
                let mut path = PathBuilder::stroke(px(*width));
                for (at, height) in heights.iter().enumerate() {
                    let to = point(
                        bounds.left() + bounds.size.width * ((at as f32 + 0.5) / count),
                        bounds.top() + bounds.size.height * (1. - height),
                    );
                    if at == 0 {
                        path.move_to(to);
                    } else {
                        path.line_to(to);
                    }
                    let dot = gpui::Bounds::centered_at(to, gpui::size(px(7.), px(7.)));
                    window.paint_quad(gpui::fill(dot, *ink).corner_radii(px(3.5)));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, *ink);
                }
            }
        },
    )
    .absolute()
    .size_full();
    let columns = labels.iter().enumerate().map(|(at, label)| {
        let values = series
            .iter()
            .map(|one| format!("{}: {}", one.name, amount(one.values[at], unit)));
        let said: SharedString = std::iter::once(label.clone())
            .chain(values)
            .collect::<Vec<_>>()
            .join("\n")
            .into();
        div()
            .id(("label", at))
            .flex_1()
            .h_full()
            .hover(|part| part.bg(paint.surface_hover))
            .tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
    });
    let under = labels.iter().map(|label| {
        div()
            .flex_1()
            .min_w_0()
            .text_center()
            .truncate()
            .child(quiet(label.clone(), cx))
    });
    let legends = (series.len() > 1).then(|| {
        let legends = series.iter().enumerate();
        row()
            .flex_wrap()
            .gap(px(14.))
            .children(legends.map(|(at, one)| legend(&one.name, None, tone(at, cx))))
    });
    let widest = marks.iter().map(|mark| amount(*mark, unit).chars().count());
    let room = px(16. + 7. * widest.max().unwrap_or(1) as f32);
    column()
        .gap(px(8.))
        .pt(px(8.))
        .child(
            row()
                .h(px(HEIGHT))
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .w(room)
                        .h_full()
                        .children(scale),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .children(rules)
                        .child(row().absolute().size_full().children(columns))
                        .child(curves),
                ),
        )
        .child(row().pl(room).children(under))
        .children(legends)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_has_round_marks_around_all_values() {
        let series = |values: &[f64]| {
            let name = String::new();
            vec![Series {
                name,
                values: values.to_vec(),
            }]
        };
        assert_eq!(marks(&series(&[3.1, 2.8, 2.1])), [0., 1., 2., 3., 4.]);
        assert_eq!(
            marks(&series(&[-20., 180.])),
            [-50., 0., 50., 100., 150., 200.]
        );
        assert_eq!(marks(&series(&[0.])).len(), 5);
        assert_eq!(marks(&series(&[0.3, 0.1])), [0., 0.1, 0.2, 0.3]);
    }
}
