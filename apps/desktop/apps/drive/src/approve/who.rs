//! Who approves, in which order, and what each of them stands for.

use super::*;

impl Approving {
    pub(super) fn draw_who(&self, cx: &mut Context<Self>) -> Div {
        let view = cx.entity();
        let offers = KINDS
            .into_iter()
            .filter(|kind| *kind != "department_head" || !self.departments.is_empty())
            .map(|kind| {
                let text = match kind {
                    "department_head" => "drive.approvals.target.departmentHead".to_owned(),
                    kind => format!("drive.approvals.target.{kind}"),
                };
                Offer::new(kind, cx.text(&text)).allowed(kind != "external" || self.may_ask_outside)
            })
            .collect();
        let chosen = view.clone();
        let kinds = select(
            "approver-kind",
            &self.kind,
            offers,
            self.busy,
            move |kind, _, cx| {
                chosen.update(cx, |this, cx| {
                    (this.kind, this.everyone, this.problem) = (kind, false, None);
                    cx.notify();
                });
            },
        );
        let field: Option<AnyElement> = match self.kind.as_str() {
            "user" => Some(
                div()
                    .relative()
                    .flex_1()
                    .child(self.people.clone())
                    .named("approver")
                    .into_any_element(),
            ),
            "group" => {
                let mut offers = vec![Offer::new(
                    "",
                    cx.text("drive.approvals.selectGroupPlaceholder"),
                )];
                // Of a department's two groups the one with everything below it stands for both.
                offers.extend(
                    self.groups
                        .iter()
                        .filter(|group| {
                            group.kind.as_deref() != Some("department")
                                || group.include_descendants == Some(true)
                        })
                        .map(|group| Offer::new(&*group.id, group.name.clone())),
                );
                let view = view.clone();
                Some(
                    select(
                        "approver-group",
                        &self.group,
                        offers,
                        self.busy,
                        move |id, _, cx| {
                            view.update(cx, |this, cx| {
                                this.group = id;
                                cx.notify();
                            });
                        },
                    )
                    .into_any_element(),
                )
            }
            "department_head" => {
                let mut offers = vec![Offer::new("", cx.text("drive.approvals.deptHeadOwn"))];
                offers.extend(self.departments.iter().map(|one| {
                    let name = one.display_path.clone().unwrap_or(one.name.clone());
                    Offer::new(&*one.id, name)
                }));
                let view = view.clone();
                Some(
                    select(
                        "approver-department",
                        &self.department,
                        offers,
                        self.busy,
                        move |id, _, cx| {
                            view.update(cx, |this, cx| {
                                this.department = id;
                                cx.notify();
                            });
                        },
                    )
                    .into_any_element(),
                )
            }
            "external" => Some(
                row()
                    .flex_1()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&self.email).small())
                            .named("approver-email"),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&self.name).small())
                            .named("approver-name"),
                    )
                    .into_any_element(),
            ),
            _ => None,
        };
        let add = (self.kind != "user").then(|| {
            Button::new("add-approver")
                .outline()
                .small()
                .icon(symbol("add"))
                .label(cx.text("drive.approvals.add"))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))
                .named("add-approver")
        });
        let several = matches!(self.kind.as_str(), "group" | "department_head").then(|| {
            tick(
                "require-all",
                cx.text("drive.approvals.requireAll"),
                self.everyone,
                self.busy,
                move |on, _, cx| {
                    view.update(cx, |this, cx| {
                        this.everyone = on;
                        cx.notify();
                    });
                },
            )
        });
        column()
            .gap(px(8.))
            .child(quiet(cx.text("drive.approvals.addApprovers"), cx))
            .child(row().gap(px(8.)).child(kinds).children(field).children(add))
            .children(several)
            .when(!self.may_ask_outside, |part| {
                part.child(hint(cx.text("drive.approvals.externalDisabledHint"), cx))
            })
            .children(
                (0..self.approvers.len())
                    .map(|at| self.draw_approver(at, cx))
                    .collect::<Vec<_>>(),
            )
    }

    pub(super) fn draw_approver(
        &self,
        at: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (approver, label) = &self.approvers[at];
        let last = at + 1 == self.approvers.len();
        let arrow = |name: &str, icon: &str, text: &str, by: isize, cx: &mut Context<Self>| {
            icon_button(
                SharedString::from(format!("{name} {at}")),
                icon,
                cx.text(text),
            )
            .disabled(if by < 0 { at == 0 } else { last })
            .on_click(cx.listener(move |this, _, _, cx| this.move_approver(at, by, cx)))
            .named(format!("{name} {at}"))
        };
        let up = self
            .in_order
            .then(|| arrow("earlier", "arrow_upward", "drive.approvals.moveUp", -1, cx));
        let down = self
            .in_order
            .then(|| arrow("later", "arrow_downward", "drive.approvals.moveDown", 1, cx));
        row()
            .relative()
            .gap(px(8.))
            .child(quiet(format!("{}", at + 1), cx).w(px(16.)))
            .child(match &approver.user_id {
                Some(id) => person(id, label.clone(), None, 20., cx).into_any_element(),
                None => symbol(match approver.kind.as_str() {
                    "external" => "mail",
                    "group" => "group",
                    _ => "person",
                })
                .size(px(18.))
                .into_any_element(),
            })
            .child(div().flex_1().min_w_0().truncate().child(label.clone()))
            .children(up)
            .children(down)
            .child(
                icon_button(
                    SharedString::from(format!("drop {at}")),
                    "close",
                    cx.text("drive.approvals.removeApprover"),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.approvers.remove(at);
                    cx.notify();
                }))
                .named(format!("drop approver {at}")),
            )
            .named(format!("approver {label}"))
    }
}
