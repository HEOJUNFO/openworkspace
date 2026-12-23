//! What everyone with the link may do.

use super::*;

impl Share {
    pub(super) fn draw_general(&self, access: &Access, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let general = access.general();
        let audience = |id: &str| {
            let name = self
                .audiences
                .iter()
                .find(|audience| audience.id == id)
                .map_or(id, |audience| &audience.name);
            cx.text_with("drive.share.anyoneInAudience", &[("name", name.into())])
        };
        let value = general
            .as_ref()
            .map_or("restricted".to_owned(), |grant| grant.subject.value());
        let mut offers = vec![
            Offer::new("restricted", cx.text("drive.share.restricted")),
            Offer::new("members", self.organization(cx)),
        ];
        for one in &self.audiences {
            offers.push(Offer::new(
                format!("{AUDIENCE}:{}", one.id),
                audience(&one.id),
            ));
        }
        if !offers.iter().any(|offer| offer.value == value)
            && let Some(grant) = &general
        {
            offers.push(Offer::new(value.clone(), audience(grant.subject.id())));
        }
        let inherited = general
            .as_ref()
            .and_then(|grant| grant.inherited.as_deref())
            .map(|id| {
                let folder = self.folder_name(id, cx);
                cx.text_with(
                    "drive.share.fromFolder",
                    &[("name", folder.as_str().into())],
                )
            });
        let file = &self.file.capabilities;
        let may_open = inherited.is_none() && (file.can_share || file.can_manage_access);
        let view = cx.entity();
        let what = if may_open {
            select(
                "general",
                &value,
                offers,
                self.busy,
                move |value, window, cx| {
                    view.update(cx, |this, cx| this.open_to(value, window, cx));
                },
            )
            .into_any_element()
        } else {
            let text = offers
                .into_iter()
                .find(|offer| offer.value == value)
                .map(|offer| offer.text)
                .unwrap_or_default();
            div().child(text).into_any_element()
        };
        let lead = match &general {
            Some(grant) => cx.text(&format!("drive.share.anyoneInOrganization.{}", grant.role)),
            None => cx.text("drive.share.onlyPeopleWithAccess"),
        };
        let role = general.map(|grant| {
            if !may_open || !file.can_manage_access {
                return quiet(cx.text(&format!("drive.role.{}", grant.role)), cx)
                    .into_any_element();
            }
            let view = cx.entity();
            let subject = grant.subject.clone();
            select(
                "general-role",
                &grant.role,
                self.offers(&grant.role, cx),
                self.busy,
                move |role, window, cx| {
                    let subject = subject.clone();
                    view.update(cx, |this, cx| this.grant(subject, role, window, cx));
                },
            )
            .into_any_element()
        });
        row()
            .py(px(4.))
            .gap(px(12.))
            .child(
                row()
                    .size(px(32.))
                    .flex_none()
                    .justify_center()
                    .rounded_full()
                    .bg(if value == "restricted" {
                        paint.surface_container_high
                    } else {
                        paint.success_container
                    })
                    .child(
                        symbol(if value == "restricted" {
                            "lock"
                        } else {
                            "group"
                        })
                        .size(px(18.)),
                    ),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(row().child(what))
                    .child(hint(lead, cx))
                    .children(inherited.map(|from| hint(from, cx))),
            )
            .children(role)
            .into_any_element()
    }
}
