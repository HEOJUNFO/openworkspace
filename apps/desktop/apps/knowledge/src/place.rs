//! The places of this app and their addresses.

use ows_ui::Route;

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// The search, with the words that are looked for.
    Search(String),
    Notebook(String),
    /// What suggests the person to colleagues, and colleagues to them.
    People,
}
impl Default for Place {
    fn default() -> Self {
        Self::Search(String::new())
    }
}

impl Place {
    /// What names no place of its own is the search.
    pub fn of(route: &Route) -> Self {
        match (route.part(1), route.part(2)) {
            (Some("notebooks"), Some(id)) => Self::Notebook(id.to_owned()),
            (Some("people"), _) => Self::People,
            _ => Self::Search(route.get("q").unwrap_or_default().to_owned()),
        }
    }
    pub fn route(&self) -> Route {
        match self {
            Self::Search(line) if line.is_empty() => Route::of(["knowledge"]),
            Self::Search(line) => Route::of(["knowledge", "search"]).with("q", line.as_str()),
            Self::Notebook(id) => Route::of(["knowledge", "notebooks", id]),
            Self::People => Route::of(["knowledge", "people"]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_lead_back_to_their_places() {
        for place in [
            Place::default(),
            Place::Search("solar roofs & tiles".into()),
            Place::Notebook("n1".into()),
            Place::People,
        ] {
            assert_eq!(Place::of(&place.route()), place);
        }
    }
}
