//! What a template of the library is made of, and the form that asks for it.

use super::*;

/// Publishes a template from a file in Drive or from a few words, or changes one. A template's own file is made in the
/// browser, where the editors that read other formats are.
pub(super) fn publish(
    board: &mut Page,
    now: Option<Shared>,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let kinds: Vec<_> = KINDS.into_iter().filter(|kind| *kind != "form").collect();
    let kind = now.as_ref().map_or("doc", |one| one.kind.as_str());
    let own = read.access.types.iter().filter(|one| {
        let is_free = one.default_category.is_none() && !one.archived && one.kind != "form";
        is_free
            || now
                .as_ref()
                .is_some_and(|now| now.type_id.as_ref() == Some(&one.id))
    });
    let own = own.map(|one| {
        let name = category_name(one, cx);
        Choice::from((one.id.clone(), name)).with(kind_label(&one.kind, cx).to_string())
    });
    // A category says the kind and the audience. Without one, the template is for the whole organization.
    let mut categories: Vec<Choice> = own.collect();
    if read.access.organization {
        let name = cx.text("admin.office.admin.library.organization");
        categories.insert(0, Choice::from((String::new(), name)));
    }
    if categories.is_empty() {
        return toast(cx.text("admin.office.admin.library.empty"), window, cx);
    }
    let kinds = kinds
        .into_iter()
        .map(|kind| Choice::from((kind, kind_label(kind, cx))));
    let kinds: Vec<_> = kinds.collect();
    let general = cx.text("admin.office.admin.docMgmt.defaultCategory");
    let hint = |id: &str| cx.text(&format!("admin.office.admin.docMgmt.{id}"));
    let (title_hint, content_hint) = (
        hint("templateTitlePlaceholder"),
        hint("templateContentPlaceholder"),
    );
    let is_new = now.is_none();
    let was = now.clone().unwrap_or_default();
    let types = read.access.types.clone();
    let form = Form::new(window, cx, |form| {
        const NONE: &[&str] = &[""];
        let label = "admin.office.admin.docMgmt.templateTitle";
        form.line("title", label, &was.title)
            .needed()
            .hint(title_hint);
        if is_new {
            let first = categories[0].value.clone();
            form.pick(
                "type",
                "admin.office.admin.library.type",
                &first,
                categories,
            )
            .pick("kind", "admin.office.admin.library.kind", kind, kinds)
            .when("type", NONE);
        }
        if was.type_id.is_none() {
            let category = if is_new {
                general.to_string()
            } else {
                was.category.clone()
            };
            form.line(
                "category",
                "admin.office.admin.docMgmt.templateCategory",
                &category,
            )
            .when("type", NONE);
        }
        let label = "admin.office.admin.docMgmt.templateDescription";
        form.lines("description", label, &was.description)
            .heading(if is_new {
                "admin.library.content"
            } else {
                "admin.office.admin.library.replace"
            })
            .line("source", "admin.library.source", "")
            .help("admin.library.sourceHelp");
        if is_new {
            form.lines("content", "admin.office.admin.docMgmt.templateContent", "")
                .hint(content_hint);
        }
        form.note("admin.library.uploads").yes(
            "rights",
            "admin.office.admin.library.rights",
            false,
        );
    });
    let ask = match now {
        Some(_) => asking("admin.office.admin.library.editTitle", "ui.save", cx),
        None => asking(
            "admin.office.admin.library.add",
            "admin.library.publish",
            cx,
        ),
    };
    let said = match now {
        Some(_) => "admin.office.admin.docMgmt.templateUpdated",
        None => "admin.office.admin.docMgmt.templatePublished",
    };
    let ask = ask.width(580.);
    let first = cx.text("admin.library.rightsFirst");
    board.ask(ask, form, said, window, cx, move |api, given| {
        if !given.yes("rights") {
            return Err(gone(first.clone()));
        }
        let source = given.some("source").map(|link| file_of(&link));
        if let Some(now) = &now {
            api.call::<TemplateOrgUpdate>(&TemplateOrgUpdateInput {
                id: now.id.clone(),
                expected_version: now.version,
                title: given.some("title"),
                description: Some(given.text("description")),
                category: given.some("category").filter(|_| now.type_id.is_none()),
                source_file_id: source,
                ..Default::default()
            })?;
            return Ok(());
        }
        let type_id = given.some("type");
        let of = types.iter().find(|one| Some(&one.id) == type_id.as_ref());
        let kind = of.map_or_else(|| given.text("kind"), |one| one.kind.clone());
        let mut input = TemplateOrgPublishInput {
            title: given.text("title"),
            description: given.some("description"),
            category: given.some("category").filter(|_| type_id.is_none()),
            type_id,
            source_file_id: source,
            ..Default::default()
        };
        if input.source_file_id.is_none() {
            fill(&mut input, &kind, given.some("content"));
        }
        input.kind = Some(kind);
        api.call::<TemplateOrgPublish>(&input)?;
        Ok(())
    });
}
/// What a template begins with, of the words that were written for it.
pub(super) fn fill(input: &mut TemplateOrgPublishInput, kind: &str, content: Option<String>) {
    let Some(content) = content else {
        return;
    };
    match kind {
        "doc" | "smartdoc" => input.text = Some(content),
        "site" => {
            input.files = Some(vec![Label {
                path: "index.html".into(),
                content,
            }]);
        }
        "sheet" => {
            let rows = content.lines().map(|line| {
                let cells = line.split(',').map(|cell| json!(cell.trim()));
                cells.collect()
            });
            input.rows = Some(rows.collect());
        }
        "slide" => {
            input.slides = Some(vec![Slide {
                layout: Some("title_and_body".into()),
                title: Some(input.title.clone()),
                body: Some(content),
                notes: None,
            }]);
        }
        _ => {}
    }
}
