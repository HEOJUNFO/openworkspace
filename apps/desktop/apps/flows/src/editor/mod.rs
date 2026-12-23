use crate::catalog::Catalog;
use gpui::{Context, Entity, IntoElement, Render, Window, div};
pub struct Editor;
impl Editor {
    pub fn new(_: &str, _: Entity<Catalog>, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}
impl Render for Editor {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
