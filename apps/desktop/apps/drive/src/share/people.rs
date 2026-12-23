//! Who has the file, one under another, with the role each has.

use super::*;

impl Share {
    /// Who a subject is, with their picture.
    pub(super) fn who(
        &self,
        subject: &Subject,
        cx: &Context<Self>,
    ) -> (SharedString, Option<SharedString>, AnyElement) {
        let round = |icon: &str| {
            row()
                .size(px(32.))
                .flex_none()
                .justify_center()
                .rounded_full()
                .bg(cx.paint().surface_container_high)
                .child(symbol(icon).size(px(18.)))
                .into_any_element()
        };
        match subject.kind.as_str() {
            "user" | "group" => match self.names.get(subject.id()) {
                Some(one) => (
                    one.name.clone().into(),
                    one.email.clone().map(Into::into),
                    one.face(32., cx),
                ),
                None if subject.kind == "user" => {
                    let one = Someone::person(subject.id(), subject.id());
                    (subject.id().to_owned().into(), None, one.face(32., cx))
                }
                None => (subject.id().to_owned().into(), None, round("group")),
            },
            ROLE => {
                let name = self.roles.iter().find(|role| role.id == subject.id());
                (
                    name.map_or(subject.id().to_owned(), |role| role.name.clone())
                        .into(),
                    Some(cx.text("drive.share.organizationRole")),
                    round("admin_panel_settings"),
                )
            }
            // People another app keeps together, such as those of a conversation.
            _ => (cx.text("drive.share.moduleSubject"), None, round("forum")),
        }
    }

    pub(super) fn draw_people(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let _ = window;
        let mut out = column().gap(px(4.));
        out = out.child(section(cx.text("drive.share.peopleWithAccess")));
        if let Some(hidden) = &self.hidden {
            return out
                .child(quiet(hidden.clone(), cx))
                .child(self.draw_foot(cx))
                .into_any_element();
        }
        let access = match &self.access {
            Loaded::Ready(access) => access,
            Loaded::Waiting => return out.child(waiting(cx)).into_any_element(),
            Loaded::Failed(error) => {
                return out.child(problem(cx.problem(error), cx)).into_any_element();
            }
        };
        if self.file.drive_id.is_some() {
            out = out.child(hint(cx.text("drive.share.projectAccessRemains"), cx));
        }
        let me = Workspace::of(cx).me.user.id.clone();
        let may_manage = self.file.capabilities.can_manage_access;
        let you = |own: bool, cx: &Context<Self>| {
            own.then(|| quiet(cx.text("drive.share.you"), cx).flex_none())
        };
        // The owner first: a person, or the shared drive.
        let owner = Subject::new("user", &access.owner);
        let (name, email, face) = if self.file.drive_id.is_some() {
            let name = if self.file.owner.name.is_empty() {
                cx.text("drive.share.teamDrive")
            } else {
                self.file.owner.name.clone().into()
            };
            let (icon, color) = crate::file::look("drive");
            let face = row()
                .size(px(32.))
                .justify_center()
                .child(symbol(icon).size(px(22.)).text_color(color));
            (name, None, face.into_any_element())
        } else {
            self.who(&owner, cx)
        };
        out = out.child(line(
            face,
            name,
            you(self.file.drive_id.is_none() && access.owner == me, cx),
            email,
            None,
            quiet(cx.text("drive.role.owner"), cx).into_any_element(),
            cx,
        ));
        for grant in access.lines() {
            if ["members", AUDIENCE].contains(&grant.subject.kind.as_str()) {
                continue;
            }
            let (name, email, face) = self.who(&grant.subject, cx);
            let own = grant.subject.kind == "user" && grant.subject.id() == me;
            let from = grant.inherited.as_ref().map(|id| {
                let folder = self.folder_name(id, cx);
                cx.text_with(
                    "drive.share.fromFolder",
                    &[("name", folder.as_str().into())],
                )
            });
            let end = if from.is_some() || !(may_manage || own) {
                quiet(cx.text(&format!("drive.role.{}", grant.role)), cx).into_any_element()
            } else {
                let mut offers = self.offers(&grant.role, cx);
                offers.push(Offer::new(
                    "remove",
                    cx.text(if self.file.drive_id.is_some() {
                        "drive.share.removeDirectAccess"
                    } else {
                        "drive.share.removeAccess"
                    }),
                ));
                let (view, subject) = (cx.entity(), grant.subject.clone());
                select(
                    format!("role {name}"),
                    &grant.role,
                    offers,
                    self.busy,
                    move |role, window, cx| {
                        let subject = subject.clone();
                        view.update(cx, |this, cx| {
                            if role == "remove" {
                                this.revoke(subject, window, cx);
                            } else {
                                this.grant(subject, role, window, cx);
                            }
                        });
                    },
                )
                .into_any_element()
            };
            out = out.child(line(face, name, you(own, cx), email, from, end, cx));
        }
        out.child(section(cx.text("drive.share.generalAccess")).mt(px(12.)))
            .child(self.draw_general(access, cx))
            .child(self.draw_foot(cx))
            .into_any_element()
    }
}

/// One who has the file: a picture, a name with what is under it, and the role.
fn line(
    face: AnyElement,
    name: SharedString,
    you: Option<gpui::Div>,
    email: Option<SharedString>,
    from: Option<SharedString>,
    end: AnyElement,
    cx: &Context<Share>,
) -> impl IntoElement {
    let known = format!("has {name}");
    row()
        .relative()
        .gap(px(12.))
        .py(px(4.))
        .child(face)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(
                    row()
                        .gap(px(6.))
                        .child(div().truncate().child(name))
                        .children(you),
                )
                .children(email.map(|email| hint(email, cx).truncate()))
                .children(from.map(|from| hint(from, cx).truncate())),
        )
        .child(end)
        .named(known)
}
