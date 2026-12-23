//! Where things go in the calendar, worked out apart from drawing them, so that it is tested without a window. Days
//! are dates on the person's wall clock. What happens at a time is placed by its instants as that clock shows them,
//! and what lasts all day by its own dates, which no time zone moves.

use jiff::{
    Span, Timestamp,
    civil::{Date, DateTime, Weekday},
    tz::TimeZone,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum View {
    Day,
    Week,
    Month,
    Year,
    Schedule,
    FourDays,
}
impl View {
    pub const ALL: [Self; 6] = [
        Self::Day,
        Self::Week,
        Self::Month,
        Self::Year,
        Self::Schedule,
        Self::FourDays,
    ];
    /// Its name in the page's addresses and texts.
    pub fn name(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
            Self::Schedule => "schedule",
            Self::FourDays => "fourDays",
        }
    }
    pub fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.name() == name)
    }
    /// Whether it shows the hours of its days.
    pub fn has_hours(self) -> bool {
        matches!(self, Self::Day | Self::Week | Self::FourDays)
    }
}

pub fn add_days(date: Date, days: i32) -> Date {
    date.saturating_add(Span::new().days(days))
}
pub fn days_between(from: Date, to: Date) -> i32 {
    (to.duration_since(from).as_hours() / 24) as i32
}
pub fn is_weekend(date: Date) -> bool {
    matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
}

/// The first day of the week a date is in.
pub fn week_start(date: Date, first: Weekday) -> Date {
    add_days(date, -i32::from(date.weekday().since(first)))
}

/// The weeks that have a day of the month: five or six of them, and four in some Februaries.
pub fn month_days(date: Date, first: Weekday) -> Vec<Date> {
    let last = date.last_of_month();
    let start = week_start(date.first_of_month(), first);
    let mut days: Vec<Date> = vec![];
    while !days.len().is_multiple_of(7) || days.last().is_none_or(|day| *day < last) {
        days.push(add_days(start, days.len() as i32));
    }
    days
}

/// The days a view shows. The year shows its first and its last, which is all its reading needs.
pub fn days_of(view: View, date: Date, first: Weekday, weekends: bool) -> Vec<Date> {
    let run = |from: Date, count: i32| (0..count).map(|day| add_days(from, day)).collect();
    let mut days: Vec<Date> = match view {
        View::Day => return vec![date],
        View::FourDays => return run(date, 4),
        View::Year => return vec![date.first_of_year(), date.last_of_year()],
        View::Schedule => return run(date, 90),
        View::Week => run(week_start(date, first), 7),
        View::Month => month_days(date, first),
    };
    if !weekends {
        days.retain(|day| !is_weekend(*day));
    }
    days
}

/// The date the page before or after starts from.
pub fn step(view: View, date: Date, by: i32) -> Date {
    match view {
        View::Day => add_days(date, by),
        View::FourDays => add_days(date, 4 * by),
        View::Week => add_days(date, 7 * by),
        View::Schedule => add_days(date, 30 * by),
        View::Month => date.first_of_month().saturating_add(Span::new().months(by)),
        View::Year => date.saturating_add(Span::new().years(by)),
    }
}

/// What is placed: its instants, and its own dates where it lasts all day, the last one included.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub start: Timestamp,
    pub end: Timestamp,
    pub dates: Option<(Date, Date)>,
}
impl Placed {
    /// Whether it stands above the hours: it lasts all day, or a day and longer.
    pub fn is_long(&self) -> bool {
        self.dates.is_some() || self.end.as_second() - self.start.as_second() >= 86_400
    }
    /// The first and the last date it covers. What ends at midnight ends on the day before.
    pub fn dates(&self, zone: &TimeZone) -> (Date, Date) {
        if let Some(dates) = self.dates {
            return dates;
        }
        let first = zone.to_datetime(self.start).date();
        let last = if self.end > self.start {
            let before = Timestamp::from_millisecond(self.end.as_millisecond() - 1);
            zone.to_datetime(before.unwrap_or(self.end)).date()
        } else {
            first
        };
        (first, last)
    }
}

/// Something with a time, on one day: minutes from the day's midnight, and its column among those it overlaps.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Which of the given it is.
    pub of: usize,
    pub day: usize,
    pub top: i32,
    pub bottom: i32,
    pub column: usize,
    pub columns: usize,
    /// It goes on after this day, or began before it.
    pub continues: bool,
    pub continued: bool,
}
/// Something above the hours: the first of the shown days it covers, how many, and its lane.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub of: usize,
    pub first: usize,
    pub span: usize,
    pub lane: usize,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laid {
    pub bars: Vec<Bar>,
    pub blocks: Vec<Block>,
}
impl Laid {
    pub fn lanes(&self) -> usize {
        self.bars.iter().map(|bar| bar.lane + 1).max().unwrap_or(0)
    }
}

pub const DAY: i32 = 24 * 60;
/// The shortest block drawn, so that a short event can still be read and pressed.
pub const SHORTEST: i32 = 15;

/// Minutes from the midnight of `day` to `at`, on the wall clock.
pub fn minutes_from(day: Date, at: DateTime) -> i32 {
    days_between(day, at.date()) * DAY + i32::from(at.hour()) * 60 + i32::from(at.minute())
}

/// A mark within a day, such as the time a to-do is due: the day, and the minutes its label covers.
pub type Label = (usize, i32, i32);

/// Lays out what falls on `days`, which stand in order: bars above the hours, and blocks with their columns. The
/// labels take part in the columns: the block of a label is numbered after those of the items.
pub fn lay_out(items: &[Placed], labels: &[Label], days: &[Date], zone: &TimeZone) -> Laid {
    let (Some(from), Some(to)) = (days.first().copied(), days.last().copied()) else {
        return Laid::default();
    };
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|at| (items[*at].start, std::cmp::Reverse(items[*at].end)));
    let mut laid = Laid::default();
    let mut lanes: Vec<Vec<(usize, usize)>> = vec![];
    for of in order {
        let item = &items[of];
        let (first, last) = item.dates(zone);
        if last < from || first > to {
            continue;
        }
        if item.is_long() {
            // With the weekend left out, an end on it falls on the shown day beside it.
            let left = days.iter().position(|day| *day >= first);
            let right = days.iter().rposition(|day| *day <= last);
            let (Some(left), Some(right)) = (left, right) else {
                continue;
            };
            if left > right {
                continue;
            }
            let free = |lane: &Vec<(usize, usize)>| {
                lane.iter()
                    .all(|(start, end)| right < *start || left > *end)
            };
            let lane = lanes.iter().position(free).unwrap_or_else(|| {
                lanes.push(vec![]);
                lanes.len() - 1
            });
            lanes[lane].push((left, right));
            laid.bars.push(Bar {
                of,
                first: left,
                span: right - left + 1,
                lane,
            });
            continue;
        }
        let (start, end) = (zone.to_datetime(item.start), zone.to_datetime(item.end));
        for (at, day) in days.iter().enumerate() {
            if *day < first || *day > last {
                continue;
            }
            let (top, bottom) = (minutes_from(*day, start), minutes_from(*day, end));
            let shown = (top.max(0), bottom.min(DAY));
            laid.blocks.push(Block {
                of,
                day: at,
                top: shown.0,
                bottom: shown.1.max(shown.0 + SHORTEST).min(DAY),
                column: 0,
                columns: 1,
                continues: bottom > DAY,
                continued: top < 0,
            });
        }
    }
    let labels = labels.iter().enumerate().map(|(at, label)| Block {
        of: items.len() + at,
        day: label.0,
        top: label.1,
        bottom: label.2,
        column: 0,
        columns: 1,
        continues: false,
        continued: false,
    });
    laid.blocks.extend(labels);
    for day in 0..days.len() {
        columns(&mut laid.blocks, day);
    }
    laid
}

/// Puts what overlaps on a day side by side. Those that touch one another share the width in equal columns, and what
/// comes after them has all of it again.
fn columns(blocks: &mut [Block], day: usize) {
    let mut today: Vec<&mut Block> = blocks.iter_mut().filter(|block| block.day == day).collect();
    today.sort_by_key(|block| (block.top, -block.bottom));
    let (mut from, mut reach) = (0, i32::MIN);
    let mut ends: Vec<i32> = vec![];
    for at in 0..=today.len() {
        if at == today.len() || today[at].top >= reach {
            for block in &mut today[from..at] {
                block.columns = ends.len().max(1);
            }
            if at == today.len() {
                break;
            }
            (from, reach) = (at, i32::MIN);
            ends.clear();
        }
        let top = today[at].top;
        let column = ends.iter().position(|end| *end <= top).unwrap_or_else(|| {
            ends.push(0);
            ends.len() - 1
        });
        ends[column] = today[at].bottom;
        today[at].column = column;
        reach = reach.max(today[at].bottom);
    }
}

/// What a month's cell lists: what covers the date all day first, then what begins on it.
pub fn on_date(items: &[Placed], date: Date, zone: &TimeZone) -> Vec<usize> {
    let mut on: Vec<usize> = (0..items.len())
        .filter(|at| {
            let (first, last) = items[*at].dates(zone);
            if items[*at].is_long() {
                first <= date && date <= last
            } else {
                first == date
            }
        })
        .collect();
    on.sort_by_key(|at| (!items[*at].is_long(), items[*at].start));
    on
}

/// Where a busy stretch stands on the wall clock. When the clocks change within it, the hour they skip stays free,
/// and the hour they repeat is busy once.
pub fn wall_times(start: Timestamp, end: Timestamp, zone: &TimeZone) -> Vec<(DateTime, DateTime)> {
    if start >= end {
        return vec![];
    }
    let (from, to) = (zone.to_datetime(start), zone.to_datetime(end));
    let changes = zone
        .following(start)
        .take_while(|change| change.timestamp() < end)
        .next()
        .map(|change| change.timestamp());
    let Some(change) = changes else {
        return vec![(from, to)];
    };
    let before = Timestamp::from_second(change.as_second() - 1).unwrap_or(change);
    let left = zone
        .to_datetime(before)
        .saturating_add(Span::new().seconds(1));
    let right = zone.to_datetime(change);
    if left < right {
        vec![(from, left), (right, to)]
    } else {
        vec![(from.min(right), left.max(to))]
    }
}

/// Snaps minutes to the quarter of an hour.
pub fn snap(minutes: f32) -> i32 {
    ((minutes / 15.).round() as i32 * 15).clamp(0, DAY)
}

/// The stretch between where a drag began and where it is, at least `least` minutes long.
pub fn stretch(anchor: i32, at: i32, least: i32) -> (i32, i32) {
    let (low, high) = (anchor.min(at).max(0), anchor.max(at).min(DAY));
    if high - low >= least {
        return (low, high);
    }
    let end = (low + least).min(DAY);
    ((end - least).max(0), end)
}

/// The wall-clock time `minutes` after the midnight of `day`, which may be on another day.
pub fn at_minutes(day: Date, minutes: i32) -> DateTime {
    let day = add_days(day, minutes.div_euclid(DAY));
    let minutes = minutes.rem_euclid(DAY);
    day.at((minutes / 60) as i8, (minutes % 60) as i8, 0, 0)
}

/// An event that was dragged: moved by days and minutes, or its end alone moved by `longer` minutes.
pub fn moved(
    (start, end): (DateTime, DateTime),
    days: i32,
    minutes: i32,
    longer: i32,
) -> (DateTime, DateTime) {
    let from = minutes_from(start.date(), start) + minutes;
    let length = (minutes_from(start.date(), end) - minutes_from(start.date(), start) + longer)
        .max(SHORTEST);
    let day = add_days(start.date(), days);
    (at_minutes(day, from), at_minutes(day, from + length))
}

/// Where a card that belongs to `anchor` stands: beside it on the right, on the left where the right is too narrow,
/// and otherwise in the middle of `panel`. All are distances from the window's left.
pub fn beside(anchor: (f32, f32), width: f32, panel: (f32, f32)) -> f32 {
    const GAP: f32 = 12.;
    const MARGIN: f32 = 16.;
    if panel.1 - anchor.1 - GAP - MARGIN >= width {
        anchor.1 + GAP
    } else if anchor.0 - GAP - MARGIN >= width {
        anchor.0 - GAP - width
    } else {
        ((panel.0 + panel.1 - width) / 2.).clamp(MARGIN, (panel.1 - MARGIN - width).max(MARGIN))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }
    fn zone(name: &str) -> TimeZone {
        TimeZone::get(name).unwrap()
    }
    fn timed(start: &str, end: &str) -> Placed {
        Placed {
            start: start.parse().unwrap(),
            end: end.parse().unwrap(),
            dates: None,
        }
    }
    fn whole(first: &str, last: &str) -> Placed {
        Placed {
            dates: Some((day(first), day(last))),
            ..timed(
                &format!("{first}T05:00:00Z"),
                &format!("{}T05:00:00Z", add_days(day(last), 1)),
            )
        }
    }
    const SUNDAY: Weekday = Weekday::Sunday;

    #[test]
    fn views_know_their_days() {
        let week = days_of(View::Week, day("2026-11-25"), SUNDAY, true);
        assert_eq!((week.len(), week[0]), (7, day("2026-11-22")));
        let worked = days_of(View::Week, day("2026-11-25"), SUNDAY, false);
        assert_eq!((worked.len(), worked[0]), (5, day("2026-11-23")));
        let monday = days_of(View::Week, day("2026-11-25"), Weekday::Monday, true);
        assert_eq!(monday[0], day("2026-11-23"));
        assert_eq!(
            days_of(View::FourDays, day("2026-11-25"), SUNDAY, true)[3],
            day("2026-11-28")
        );
        let november = month_days(day("2026-11-20"), SUNDAY);
        assert_eq!(
            (november.len(), november[0], november[34]),
            (35, day("2026-11-01"), day("2026-12-05"))
        );
        let august = month_days(day("2026-08-10"), SUNDAY);
        assert_eq!((august.len(), august[0]), (42, day("2026-07-26")));
        assert_eq!(month_days(day("2026-02-10"), SUNDAY).len(), 28);
    }

    #[test]
    fn a_page_leads_to_the_next() {
        for (view, from, by, to) in [
            (View::Month, "2026-12-31", 1, "2027-01-01"),
            (View::Month, "2026-01-15", -1, "2025-12-01"),
            (View::Week, "2026-11-20", -1, "2026-11-13"),
            (View::FourDays, "2026-11-20", 1, "2026-11-24"),
            (View::Schedule, "2026-11-20", 1, "2026-12-20"),
            (View::Year, "2024-02-29", 1, "2025-02-28"),
        ] {
            assert_eq!(step(view, day(from), by), day(to), "{view:?}");
        }
    }

    #[test]
    fn what_lasts_all_day_keeps_its_dates_in_every_zone() {
        let week = days_of(View::Week, day("2026-11-20"), SUNDAY, true);
        for place in ["America/New_York", "Asia/Tokyo"] {
            let laid = lay_out(
                &[whole("2026-11-20", "2026-11-22")],
                &[],
                &week,
                &zone(place),
            );
            assert_eq!((laid.bars[0].first, laid.bars[0].span), (5, 2), "{place}");
        }
        // Without the weekend it stands on the Friday alone.
        let worked = days_of(View::Week, day("2026-11-20"), SUNDAY, false);
        let laid = lay_out(
            &[
                whole("2026-11-20", "2026-11-22"),
                whole("2026-11-21", "2026-11-21"),
            ],
            &[],
            &worked,
            &zone("UTC"),
        );
        assert_eq!(laid.bars.len(), 1);
        assert_eq!((laid.bars[0].first, laid.bars[0].span), (4, 1));
    }

    #[test]
    fn bars_take_the_first_free_lane() {
        let week = days_of(View::Week, day("2026-11-20"), SUNDAY, true);
        let items = [
            whole("2026-11-16", "2026-11-18"),
            whole("2026-11-17", "2026-11-17"),
            whole("2026-11-19", "2026-11-20"),
            timed("2026-11-16T10:00:00Z", "2026-11-17T12:00:00Z"),
        ];
        let laid = lay_out(&items, &[], &week, &zone("UTC"));
        let lanes: Vec<_> = laid.bars.iter().map(|bar| (bar.of, bar.lane)).collect();
        assert_eq!(lanes, [(0, 0), (3, 1), (1, 2), (2, 0)]);
        assert_eq!(laid.lanes(), 3);
    }

    #[test]
    fn a_time_stands_on_the_persons_clock_and_crosses_midnight() {
        let week = days_of(View::Week, day("2026-11-20"), SUNDAY, true);
        let call = [timed("2026-11-20T14:00:00Z", "2026-11-20T15:30:00Z")];
        let here = lay_out(&call, &[], &week, &zone("America/New_York")).blocks;
        assert_eq!((here[0].day, here[0].top, here[0].bottom), (5, 540, 630));
        let there = lay_out(&call, &[], &week, &zone("Asia/Tokyo")).blocks;
        let shown: Vec<_> = there
            .iter()
            .map(|block| {
                (
                    block.day,
                    block.top,
                    block.bottom,
                    block.continues,
                    block.continued,
                )
            })
            .collect();
        assert_eq!(
            shown,
            [(5, 1380, 1440, true, false), (6, 0, 30, false, true)]
        );
        // What ends at midnight is not drawn on the day after.
        let late = [timed("2026-11-20T22:00:00Z", "2026-11-21T00:00:00Z")];
        assert_eq!(lay_out(&late, &[], &week, &zone("UTC")).blocks.len(), 1);
    }

    #[test]
    fn what_overlaps_shares_the_width() {
        let items = [
            timed("2026-11-20T09:00:00Z", "2026-11-20T11:00:00Z"),
            timed("2026-11-20T10:00:00Z", "2026-11-20T10:30:00Z"),
            timed("2026-11-20T10:30:00Z", "2026-11-20T12:00:00Z"),
            timed("2026-11-20T13:00:00Z", "2026-11-20T13:05:00Z"),
        ];
        let laid = lay_out(&items, &[], &[day("2026-11-20")], &zone("UTC"));
        let shown: Vec<_> = laid
            .blocks
            .iter()
            .map(|block| {
                (
                    block.of,
                    block.column,
                    block.columns,
                    block.bottom - block.top,
                )
            })
            .collect();
        assert_eq!(
            shown,
            [(0, 0, 2, 120), (1, 1, 2, 30), (2, 1, 2, 90), (3, 0, 1, 15)]
        );
    }

    #[test]
    fn a_label_shares_the_width_and_moves_nothing() {
        let review = [timed("2026-11-20T10:00:00Z", "2026-11-20T11:00:00Z")];
        let labels = [(0, 587, 614), (0, 600, 627), (0, 660, 687)];
        let laid = lay_out(&review, &labels, &[day("2026-11-20")], &zone("UTC"));
        let shown: Vec<_> = laid
            .blocks
            .iter()
            .map(|block| (block.of, block.top, block.column, block.columns))
            .collect();
        assert_eq!(
            shown,
            [
                (0, 600, 1, 3),
                (1, 587, 0, 3),
                (2, 600, 2, 3),
                (3, 660, 0, 1)
            ]
        );
    }

    /// Hundreds of events are laid out in far less than a frame.
    #[test]
    fn hundreds_are_laid_out() {
        let items: Vec<_> = (0..800)
            .map(|at| {
                let start = Timestamp::from_second(1_795_132_800 + at * 700).unwrap();
                Placed {
                    start,
                    end: Timestamp::from_second(start.as_second() + 2700).unwrap(),
                    dates: None,
                }
            })
            .collect();
        let days: Vec<_> = (0..7).map(|at| add_days(day("2026-11-20"), at)).collect();
        let laid = lay_out(&items, &[], &days, &zone("Asia/Shanghai"));
        for (at, block) in laid.blocks.iter().enumerate() {
            assert!(block.column < block.columns);
            let clash = laid.blocks[..at].iter().any(|other| {
                other.day == block.day
                    && other.column == block.column
                    && other.top < block.bottom
                    && block.top < other.bottom
            });
            assert!(!clash, "two blocks stand on one another");
        }
    }

    #[test]
    fn the_clocks_change() {
        let new_york = zone("America/New_York");
        // An hour that comes twice is one hour of the grid.
        let twice = wall_times(
            "2026-11-01T05:30:00Z".parse().unwrap(),
            "2026-11-01T06:30:00Z".parse().unwrap(),
            &new_york,
        );
        let first = day("2026-11-01");
        assert_eq!(twice, [(first.at(1, 0, 0, 0), first.at(2, 0, 0, 0))]);
        // An hour that never comes stays empty.
        let skipped = wall_times(
            "2026-03-08T06:30:00Z".parse().unwrap(),
            "2026-03-08T07:30:00Z".parse().unwrap(),
            &new_york,
        );
        let day = day("2026-03-08");
        assert_eq!(
            skipped,
            [
                (day.at(1, 30, 0, 0), day.at(2, 0, 0, 0)),
                (day.at(3, 0, 0, 0), day.at(3, 30, 0, 0))
            ]
        );
        // A block over the repeated hour still has a height.
        let block = lay_out(
            &[timed("2026-11-01T05:30:00Z", "2026-11-01T06:15:00Z")],
            &[],
            &[first],
            &new_york,
        )
        .blocks;
        assert!(block[0].bottom > block[0].top);
    }

    #[test]
    fn a_months_cell_lists_what_lasts_first() {
        let items = [
            timed("2026-11-20T20:00:00Z", "2026-11-20T21:00:00Z"),
            whole("2026-11-19", "2026-11-21"),
        ];
        assert_eq!(
            on_date(&items, day("2026-11-20"), &zone("America/New_York")),
            [1, 0]
        );
        assert_eq!(
            on_date(&items, day("2026-11-21"), &zone("Asia/Tokyo")),
            [1, 0]
        );
        assert!(on_date(&items, day("2026-11-22"), &zone("America/New_York")).is_empty());
    }

    #[test]
    fn dragging() {
        assert_eq!((snap(570.2), snap(588.), snap(-20.)), (570, 585, 0));
        assert_eq!(
            (stretch(720, 600, 15), stretch(600, 600, 30)),
            ((600, 720), (600, 630))
        );
        assert_eq!(stretch(1440, 1440, 60), (1380, 1440));
        let from = (
            day("2026-11-20").at(10, 0, 0, 0),
            day("2026-11-20").at(11, 0, 0, 0),
        );
        let next = day("2026-11-21");
        assert_eq!(
            moved(from, 1, 90, 30),
            (next.at(11, 30, 0, 0), next.at(13, 0, 0, 0))
        );
        assert_eq!(moved(from, 1, -660, 0).0, day("2026-11-20").at(23, 0, 0, 0));
        assert_eq!(
            moved(from, 0, 0, -300).1,
            day("2026-11-20").at(10, 15, 0, 0)
        );
    }

    #[test]
    fn a_card_stands_beside_what_it_belongs_to() {
        assert_eq!(beside((300., 420.), 448., (256., 1440.)), 432.);
        assert_eq!(beside((1000., 1120.), 448., (256., 1440.)), 540.);
        assert_eq!(beside((300., 1400.), 448., (256., 1440.)), 624.);
    }
}
