//! The pages of the console: where each stands, who may open it, and what makes it. The ids are the page's, so that a
//! link into the console leads to the same place in both.

use crate::known::Known;
use gpui::{App, AppContext, Context, SharedString, Window};
use ows_ui::{
    Words,
    board::{Board, Sheet},
    workspace::Opened,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
    Directory,
    Apps,
    Connections,
    Security,
    Reporting,
    Billing,
    Account,
}
impl Section {
    pub const ALL: [Self; 7] = [
        Self::Directory,
        Self::Apps,
        Self::Connections,
        Self::Security,
        Self::Reporting,
        Self::Billing,
        Self::Account,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::Apps => "apps",
            Self::Connections => "connections",
            Self::Security => "security",
            Self::Reporting => "reporting",
            Self::Billing => "billing",
            Self::Account => "account",
        }
    }
    pub fn name(self, cx: &App) -> SharedString {
        cx.text(&format!("admin.section.{}", self.id()))
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Directory => "group",
            Self::Apps => "apps",
            Self::Connections => "link",
            Self::Security => "shield",
            Self::Reporting => "monitoring",
            Self::Billing => "database",
            Self::Account => "settings",
        }
    }
}

/// Who may open a page.
#[derive(Clone, Copy)]
pub enum For {
    /// The organization's administrators alone.
    Whole,
    /// Whoever runs the deployment.
    Deployment,
    /// Anyone with some admin role.
    Any,
    /// Whoever holds one of these.
    Holders(&'static [&'static str]),
}

pub struct Spec {
    pub id: &'static str,
    pub section: Section,
    /// The part of a long section it stands in.
    pub group: Option<&'static str>,
    pub order: u16,
    pub open_to: For,
    /// It needs a model that answers.
    pub model: bool,
    /// It needs this suite of features.
    pub suite: Option<&'static str>,
    pub make: Make,
}
pub type Make = fn(&mut Window, &mut App) -> Box<dyn Opened>;

/// A page of the console that is a [`Sheet`].
pub trait Made: Sheet {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self;
}
/// What makes the page of a sheet.
pub fn sheet<S: Made>(window: &mut Window, cx: &mut App) -> Box<dyn Opened> {
    Box::new(cx.new(|cx| Board::new(window, cx, S::new)))
}

impl Spec {
    pub fn name(&self, cx: &App) -> SharedString {
        cx.text(&format!("admin.page.{}", self.id))
    }
    /// Whether the person sees it, as the page decides; the workspace decides again.
    pub fn is_open(&self, cx: &App) -> bool {
        let session = Known::of(cx).session.ready();
        let model = !self.model || session.is_some_and(|session| session.models_configured);
        let suite = self.suite.is_none_or(|suite| {
            session.is_some_and(|session| session.enabled_suites.iter().any(|on| on == suite))
        });
        let allowed = match self.open_to {
            For::Deployment => Known::is_deployment(cx),
            _ if Known::is_whole(cx) => true,
            For::Whole => false,
            For::Any => !Known::of(cx).grants.is_empty(),
            For::Holders(privileges) => {
                privileges.iter().any(|privilege| Known::may(privilege, cx))
            }
        };
        model && suite && allowed
    }
}

/// A page, without what it needs beyond an administrator.
const fn page(
    id: &'static str,
    section: Section,
    group: &'static str,
    order: u16,
    open_to: For,
    make: Make,
) -> Spec {
    Spec {
        id,
        section,
        group: if group.is_empty() { None } else { Some(group) },
        order,
        open_to,
        model: false,
        suite: None,
        make,
    }
}
const fn needing(mut spec: Spec, model: bool, suite: &'static str) -> Spec {
    spec.model = model;
    spec.suite = Some(suite);
    spec
}

pub fn find(id: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.id == id)
}

use For::{Any, Deployment, Holders, Whole};
use Section::{Account, Apps, Billing, Connections, Directory, Reporting, Security};

pub static SPECS: &[Spec] = &[page(
    "console.apps",
    Apps,
    "",
    0,
    Holders(&["workspace.services.manage"]),
    sheet::<crate::home::Services>,
)];
const _: (Spec, For, Section, Section) = (
    needing(
        page("", Billing, "", 0, Whole, sheet::<crate::home::Services>),
        false,
        "",
    ),
    Any,
    Connections,
    Directory,
);
const _: (For, Section, Section, Section) = (Deployment, Reporting, Security, Account);
