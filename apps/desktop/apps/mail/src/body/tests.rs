use super::*;

fn read(html: &str) -> Body {
    simple(html).unwrap_or_else(|reason| panic!("{reason:?}: {html}"))
}
fn words(block: &Block) -> String {
    match block {
        Block::Text(text) => text.words(),
        other => panic!("no text: {other:?}"),
    }
}

#[test]
fn ordinary_mail_is_read_as_text() {
    let body = read(
        r#"<div>Hello <b>Ada</b>,</div><div><br></div><p>The <a href="https://a.example/plan">plan</a>
        is  <span style="color:#c00;font-style:italic">late</span>.</p><hr><h2>Next</h2>"#,
    );
    assert_eq!(words(&body.blocks[0]), "Hello Ada,");
    let Block::Text(first) = &body.blocks[0] else {
        panic!()
    };
    assert!(first.runs[1].style.bold && !first.runs[0].style.bold);
    assert_eq!(words(&body.blocks[1]), "");
    let Block::Text(plan) = &body.blocks[2] else {
        panic!()
    };
    assert_eq!(plan.words(), "The plan is late.");
    assert!(plan.apart);
    assert_eq!(
        plan.runs[1].style.link.as_deref(),
        Some("https://a.example/plan")
    );
    assert_eq!(plan.runs[3].style.color, Some(0xcc_00_00));
    assert!(plan.runs[3].style.italic);
    assert_eq!(body.blocks[3], Block::Rule);
    assert!(matches!(&body.blocks[4], Block::Text(text) if text.heading == Some(2)));
}

#[test]
fn lists_stand_in_lists() {
    let body = read("<ol start=3><li>One<ul><li>Inner</li></ul></li><li><p>Two</p></li></ol>");
    let Block::List { first, items } = &body.blocks[0] else {
        panic!()
    };
    assert_eq!((*first, items.len()), (Some(3), 2));
    assert_eq!(words(&items[0][0]), "One");
    assert!(matches!(&items[0][1], Block::List { first: None, items } if items.len() == 1));
    assert_eq!(words(&items[1][0]), "Two");
}

#[test]
fn a_table_of_data_stays_one() {
    let body = read(
        r#"<table border=1><thead><tr><th>Item</th><th align=right>Cost</th></tr></thead>
        <tbody><tr><td>Desk</td><td align=right style="background:#fce8e6">120</td></tr>
        <tr><td colspan=2>In all <b>120</b></td></tr></tbody></table>"#,
    );
    let Block::Table(rows) = &body.blocks[0] else {
        panic!()
    };
    assert_eq!(rows.len(), 3);
    assert!(rows[0][0].head && rows[0][1].lines[0].align == Align::End);
    assert_eq!(rows[1][1].ground, Some(0xfc_e8_e6));
    assert_eq!(rows[2][0].span, 2);
}

#[test]
fn a_table_that_only_holds_the_message_is_left_away() {
    let body =
        read("<table width=600><tr><td><p>Dear all,</p><ul><li>One</li></ul></td></tr></table>");
    assert_eq!(words(&body.blocks[0]), "Dear all,");
    assert!(matches!(body.blocks[1], Block::List { .. }));
}

#[test]
fn what_lays_a_page_out_is_too_complex() {
    let cases = [
        (
            "<table><tr><td><h1>Left</h1><img data-remote=0></td><td>Right</td></tr></table>",
            TooComplex::Layout,
        ),
        (
            "<table><tr><td>a<table><tr><td>b</td><td>c</td></tr></table></td><td>d</td></tr></table>",
            TooComplex::Layout,
        ),
        (
            "<div style='display:flex'><div>a</div><div>b</div></div>",
            TooComplex::Layout,
        ),
        ("<div style='float:left'>a</div>", TooComplex::Layout),
        (
            "<div style='background:#0b57d0;color:#fff'>Now</div>",
            TooComplex::Ground,
        ),
        (
            "<style>.hero{background:#123456}</style><div class=hero>Now</div>",
            TooComplex::Ground,
        ),
        (
            "<style>table .hero{float:left}</style><p class=hero>Now</p>",
            TooComplex::Layout,
        ),
        (
            "<div dir=rtl>\u{5e9}\u{5dc}\u{5d5}\u{5dd}</div>",
            TooComplex::Direction,
        ),
        ("x<sup>note 4</sup>", TooComplex::Element),
    ];
    for (html, reason) in cases {
        assert_eq!(simple(html), Err(reason), "{html}");
    }
}

#[test]
fn sheets_that_only_dress_words_are_followed() {
    let body = read(
        r#"<style><!-- /* x */ @font-face{font-family:Calibri} p.MsoNormal, li.MsoNormal {margin:0cm;margin-bottom:.0001pt;font-size:11.0pt}
        a:hover{background:red} .hot{color:red;font-weight:700} @media(max-width:600px){.hot{display:none}} .away{display:none} --></style>
        <p class="MsoNormal">One</p><p class="MsoNormal">Two <span class="hot">hot</span></p><div class="away">Nobody sees this</div>"#,
    );
    assert_eq!(body.blocks.len(), 2);
    let Block::Text(two) = &body.blocks[1] else {
        panic!()
    };
    assert!(!two.apart);
    assert_eq!(two.runs[1].style.color, Some(0xff_00_00));
    assert!(two.runs[1].style.bold);
}

#[test]
fn nothing_hidden_or_hostile_is_drawn() {
    let body = read(
        "<div>Seen</div><script>alert(1)</script><iframe src=x>frame</iframe><div style='display:none'>preheader</div>\
         <img data-remote=0 width=1 height=1><img src='https://track.example/a.png'>\
         <span>safe\u{202e}gpj.exe</span>",
    );
    let text: Vec<String> = body.blocks.iter().map(words).collect();
    assert!(!text.join(" ").contains("preheader"));
    assert!(!text.join(" ").contains('\u{202e}'));
    assert!(
        !body
            .blocks
            .iter()
            .any(|block| matches!(block, Block::Pictures(_)))
    );
}

#[test]
fn pictures_stand_between_the_lines() {
    let body = read("Before<img data-cid=chart width=300 alt=Chart><img data-remote=2>After");
    let Block::Pictures(pictures) = &body.blocks[1] else {
        panic!()
    };
    assert_eq!(pictures.len(), 2);
    assert_eq!(pictures[0].source, Source::Carried("chart".into()));
    assert_eq!(pictures[0].width, Some(300.));
    assert_eq!(pictures[1].source, Source::Remote(2));
    assert_eq!(words(&body.blocks[2]), "After");
    assert_eq!(body.carried(), ["chart"]);
}

#[test]
fn the_message_answered_is_told_from_the_answer() {
    let sent = "Yes.<br><br><div><div>On Mon, 5 Jan 2026, ada@example.com wrote:</div><blockquote style=\"margin:0 0 0 0.8ex;border-left:1px solid #ccc\">Shall we?</blockquote></div>";
    let body = read(sent);
    let from = body.quoted_from().unwrap();
    assert!(words(&body.blocks[from]).ends_with("wrote:"));
    assert_eq!(
        read("<blockquote type=cite>All of it</blockquote>").quoted_from(),
        None
    );
    assert_eq!(
        read("<p>As they say</p><blockquote>To be</blockquote>").quoted_from(),
        None
    );

    let body = plain("Yes.\n\nOn Monday, ada@example.com wrote:\n> Shall we?\n>> Earlier\n");
    let from = body.quoted_from().unwrap();
    assert!(words(&body.blocks[from]).starts_with("On Monday"));
    let Block::Quote { blocks, .. } = &body.blocks[from + 1] else {
        panic!()
    };
    assert!(matches!(blocks[1], Block::Quote { .. }));
}

#[test]
fn addresses_in_plain_text_lead_where_they_say() {
    let body = plain("See https://a.example/x?b=1, or http://b.example.\nNot https:// this");
    let Block::Text(line) = &body.blocks[0] else {
        panic!()
    };
    let links: Vec<_> = line
        .runs
        .iter()
        .filter_map(|run| run.style.link.as_deref())
        .collect();
    assert_eq!(links, ["https://a.example/x?b=1", "http://b.example"]);
    assert_eq!(
        line.words(),
        "See https://a.example/x?b=1, or http://b.example."
    );
    assert_eq!(words(&body.blocks[1]), "Not https:// this");
}

#[test]
fn an_index_is_never_read_as_a_number() {
    assert_eq!(
        words(&read("x<sup>2</sup> and H<sub>2</sub>O on the 3<sup>rd</sup>").blocks[0]),
        "x\u{b2} and H\u{2082}O on the 3rd"
    );
}

#[test]
fn colors_are_read() {
    assert_eq!(css::color("#fa0"), Some(0xff_aa_00));
    assert_eq!(css::color("rgb(1, 2, 3)"), Some(0x01_02_03));
    assert_eq!(css::color("rgba(1,2,3,0)"), None);
    assert_eq!(css::color("Navy"), Some(0x80));
    assert_eq!(css::color("currentcolor"), None);
}

#[test]
fn a_page_can_still_be_read() {
    let html = "<table bgcolor=#123456><tr><td><h1>News</h1></td></tr><tr><td><table><tr><td><img data-remote=1><p>Left <a href='https://a.example/'>more</a></p></td><td><h2>Right</h2></td></tr></table></td></tr></table>";
    assert!(simple(html).is_err());
    let body = readable(html);
    let text = body.blocks.iter().filter_map(|block| match block {
        Block::Text(text) => Some(text.words()),
        _ => None,
    });
    assert_eq!(text.collect::<Vec<_>>(), ["News", "Left more", "Right"]);
    assert!(
        body.blocks
            .iter()
            .any(|block| matches!(block, Block::Pictures(_)))
    );
}

#[test]
fn a_layout_gets_the_pictures_that_are_here() {
    let mut pictures = draw::Pictures::default();
    pictures
        .carried
        .insert("a&b".into(), "data:image/png;base64,AA".into());
    pictures.remote.insert(1, "data:image/gif;base64,BB".into());
    let html = "<img data-cid=\"a&amp;b\"><img data-remote=\"0\"><img width=1 data-remote=\"1\" alt=\"data-remote\">";
    assert_eq!(
        with_pictures(html, &pictures),
        "<img src=\"data:image/png;base64,AA\"><img data-remote=\"0\">\
         <img width=1 src=\"data:image/gif;base64,BB\" alt=\"data-remote\">"
    );
}
