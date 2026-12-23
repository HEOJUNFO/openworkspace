//! What to do with one entry, from three states: what Drive has, what this computer has, and what both last agreed on.
//! Pure, so that every combination is in the table below the code. How it is done, and in which order, is not here.
//!
//! The rules behind the table: a change is never lost to a change of the other side; a deletion loses to a change; and
//! what one side alone did is done on the other.

/// The entry on this computer, against what both agreed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Here {
    Gone,
    Same,
    /// Other bytes, or an entry both never agreed on.
    Changed,
}

/// The entry in Drive, against what both agreed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    /// Not in Drive, in its Trash, or no longer the person's to see.
    Gone,
    /// Still in Drive, outside every folder that is kept on this computer. `true` where its bytes changed.
    Away(bool),
    /// In a folder that is kept here. `true` where its bytes changed, or both never agreed on it.
    Here(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct May {
    /// Put other bytes into the entry in Drive.
    pub edit: bool,
    pub trash: bool,
    /// Put a new entry into its folder in Drive.
    pub add: bool,
    /// The entry in Drive is locked for everyone, for a while.
    pub locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Nothing,
    /// Drive's bytes come here. What is here is what both agreed on, or nothing.
    Take,
    /// The bytes here go to the entry in Drive, whose bytes are the ones both agreed on.
    Give,
    /// The entry here becomes a new one in Drive.
    GiveNew,
    /// Both changed. Drive's bytes come here. Equal bytes are an agreement; otherwise what is here steps aside as a
    /// copy, and Drive's take the place.
    Meet,
    /// What is here cannot go to Drive's entry: it steps aside as a copy, and Drive's bytes come again.
    StepAside,
    /// Moves what is here to the system's trash.
    TrashHere,
    /// Moves the entry in Drive to Drive's trash.
    TrashThere,
    /// Drive's entry is gone and what is here changed: both no longer agree on anything, and what is here is new.
    Release,
    /// Both are gone.
    Forget,
    /// It waits until the entry in Drive is unlocked.
    WaitForLock,
    /// Drive does not take it: it is on this computer alone.
    StaysHere,
}

/// `agreed` says whether both ever agreed on the entry. Without that, what is there is new.
pub fn decide(agreed: bool, here: Here, there: There, may: May) -> Do {
    match (agreed, here, there) {
        (true, Here::Same, There::Here(false)) => Do::Nothing,
        (true, Here::Same, There::Here(true)) => Do::Take,
        (true, Here::Same, There::Away(_) | There::Gone) => Do::TrashHere,

        (true, Here::Changed, There::Here(false) | There::Away(false)) if may.locked => {
            Do::WaitForLock
        }
        (true, Here::Changed, There::Here(false) | There::Away(false)) if may.edit => Do::Give,
        (true, Here::Changed, There::Here(false) | There::Away(_)) => Do::StepAside,
        (true, Here::Changed, There::Here(true)) => Do::Meet,
        (true, Here::Changed, There::Gone) => Do::Release,

        (true, Here::Gone, There::Here(false)) if may.trash && !may.locked => Do::TrashThere,
        (true, Here::Gone, There::Here(_)) => Do::Take,
        (true, Here::Gone, There::Away(_) | There::Gone) => Do::Forget,

        (false, Here::Gone, There::Here(_)) => Do::Take,
        (false, Here::Gone, There::Away(_) | There::Gone) => Do::Nothing,
        (false, _, There::Here(_)) => Do::Meet,
        (false, _, There::Away(_) | There::Gone) if may.add => Do::GiveNew,
        (false, _, There::Away(_) | There::Gone) => Do::StaysHere,
    }
}

/// Where an entry is and what it is called, when both have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shift {
    Nothing,
    /// Drive's entry goes where it is here.
    There,
    /// What is here goes where it is in Drive.
    Here,
    /// Both already have it at the same place under the same name.
    Agreed,
}

/// `equal` says whether both have it at the same place under the same name now. Where both moved it to different
/// places, Drive's stands: other people see that one, and nothing is lost by it.
pub fn shift(moved_here: bool, moved_there: bool, equal: bool, may: bool) -> Shift {
    match (moved_here, moved_there) {
        (false, false) => Shift::Nothing,
        _ if equal => Shift::Agreed,
        (true, false) if may => Shift::There,
        _ => Shift::Here,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: May = May {
        edit: true,
        trash: true,
        add: true,
        locked: false,
    };
    const NONE: May = May {
        edit: false,
        trash: false,
        add: false,
        locked: false,
    };
    const LOCKED: May = May {
        locked: true,
        ..ALL
    };

    /// Every combination: what the person may do everything with, what they may only read, and what is locked.
    #[test]
    fn every_combination_has_its_answer() {
        use Do::*;
        use Here::{Changed, Gone, Same};
        let away = There::Away;
        let there = There::Here;
        let table = [
            // agreed, here, there, all rights, only reading, locked
            (true, Same, there(false), Nothing, Nothing, Nothing),
            (true, Same, there(true), Take, Take, Take),
            (true, Same, away(false), TrashHere, TrashHere, TrashHere),
            (true, Same, away(true), TrashHere, TrashHere, TrashHere),
            (true, Same, There::Gone, TrashHere, TrashHere, TrashHere),
            (true, Changed, there(false), Give, StepAside, WaitForLock),
            (true, Changed, there(true), Meet, Meet, Meet),
            (true, Changed, away(false), Give, StepAside, WaitForLock),
            (true, Changed, away(true), StepAside, StepAside, StepAside),
            (true, Changed, There::Gone, Release, Release, Release),
            (true, Gone, there(false), TrashThere, Take, Take),
            (true, Gone, there(true), Take, Take, Take),
            (true, Gone, away(false), Forget, Forget, Forget),
            (true, Gone, away(true), Forget, Forget, Forget),
            (true, Gone, There::Gone, Forget, Forget, Forget),
            // What both never agreed on is new on the side that has it.
            (false, Gone, there(true), Take, Take, Take),
            (false, Gone, there(false), Take, Take, Take),
            (false, Gone, away(true), Nothing, Nothing, Nothing),
            (false, Gone, away(false), Nothing, Nothing, Nothing),
            (false, Gone, There::Gone, Nothing, Nothing, Nothing),
            (false, Changed, there(true), Meet, Meet, Meet),
            (false, Changed, there(false), Meet, Meet, Meet),
            (false, Changed, away(true), GiveNew, StaysHere, GiveNew),
            (false, Changed, away(false), GiveNew, StaysHere, GiveNew),
            (false, Changed, There::Gone, GiveNew, StaysHere, GiveNew),
            (false, Same, there(true), Meet, Meet, Meet),
            (false, Same, there(false), Meet, Meet, Meet),
            (false, Same, away(true), GiveNew, StaysHere, GiveNew),
            (false, Same, away(false), GiveNew, StaysHere, GiveNew),
            (false, Same, There::Gone, GiveNew, StaysHere, GiveNew),
        ];
        // Two of whether they agreed, three states here and five there.
        assert_eq!(table.len(), 2 * 3 * 5);
        for (at, (agreed, here, there, all, reading, locked)) in table.into_iter().enumerate() {
            let twin = |row: &(bool, Here, There, Do, Do, Do)| {
                (row.0, row.1, row.2) == (agreed, here, there)
            };
            assert_eq!(table.iter().filter(|row| twin(row)).count(), 1, "row {at}");
            for (may, expected) in [(ALL, all), (NONE, reading), (LOCKED, locked)] {
                let done = decide(agreed, here, there, may);
                assert_eq!(done, expected, "{agreed} {here:?} {there:?} {may:?}");
            }
        }
    }

    #[test]
    fn nothing_that_changed_is_thrown_away() {
        for there in [
            There::Gone,
            There::Away(false),
            There::Away(true),
            There::Here(false),
            There::Here(true),
        ] {
            for rights in 0..16 {
                let bit = |at: u32| rights >> at & 1 == 1;
                let may = May {
                    edit: bit(0),
                    trash: bit(1),
                    add: bit(2),
                    locked: bit(3),
                };
                for agreed in [true, false] {
                    let done = decide(agreed, Here::Changed, there, may);
                    // `Take` would write over it, and trash would hide it.
                    assert!(
                        !matches!(done, Do::Take | Do::TrashHere | Do::Forget),
                        "{done:?}"
                    );
                    // Bytes in Drive that nobody here has seen are not written over.
                    if matches!(there, There::Here(true) | There::Away(true)) {
                        assert_ne!(done, Do::Give);
                    }
                    let gone = decide(agreed, Here::Gone, there, may);
                    if there != There::Here(false) {
                        assert_ne!(gone, Do::TrashThere);
                    }
                }
            }
        }
    }

    #[test]
    fn a_move_follows_the_side_that_made_it() {
        for (here, there, equal, may, expected) in [
            (false, false, true, true, Shift::Nothing),
            (false, false, false, true, Shift::Nothing),
            (true, false, false, true, Shift::There),
            (true, false, false, false, Shift::Here),
            (false, true, false, true, Shift::Here),
            (false, true, false, false, Shift::Here),
            (true, true, true, true, Shift::Agreed),
            (true, true, true, false, Shift::Agreed),
            (true, true, false, true, Shift::Here),
            (true, true, false, false, Shift::Here),
            // Here it already has the name that Drive got: a start after a break in between.
            (false, true, true, true, Shift::Agreed),
            (true, false, true, true, Shift::Agreed),
        ] {
            assert_eq!(shift(here, there, equal, may), expected);
        }
    }
}
