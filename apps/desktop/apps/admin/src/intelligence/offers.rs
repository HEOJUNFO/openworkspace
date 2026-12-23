//! AI models, Models: what the connections offer, what each can do, what it costs and whether it may be used.

use super::{key, page::Intelligence};
use crate::common::*;
use ows_api::models::{
    ModelList, ModelListInput, ModelUpdate, ModelUpdateInput, model_list::Model,
    model_update::Price,
};

type Page = Board<Intelligence>;
const ABLE: [&str; 10] = [
    "chat",
    "tools",
    "structured-output",
    "images-in",
    "reasoning",
    "embedding",
    "transcription",
    "speech",
    "translation",
    "image",
];

fn able(model: &Model, cx: &App) -> SharedString {
    let able = model.capabilities.iter();
    let able = able.map(|one| cx.text(&format!("admin.models.capability.{one}")));
    able.collect::<Vec<_>>().join(", ").into()
}
fn price(model: &Model, cx: &App) -> SharedString {
    let Some(price) = &model.price else {
        return "\u{2014}".into();
    };
    let written = |amount: Option<f64>| format!("${}", amount.unwrap_or_default());
    let given = [
        ("input", written(price.input).into()),
        ("output", written(price.output).into()),
    ];
    cx.text_with("admin.models.models.priceValue", &given)
}

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Model>> {
    let turn = on_one(cx, |board: &mut Page, model: Model, window, cx| {
        let on = !model.enabled;
        let said = if on {
            "admin.intelligence.modelOn"
        } else {
            "admin.intelligence.modelOff"
        };
        let input = ModelUpdateInput {
            connection: model.connection,
            model: model.model,
            enabled: Some(on),
            ..Default::default()
        };
        board.act(said, window, cx, move |api| api.call::<ModelUpdate>(&input));
    });
    let change = on_one(cx, |board: &mut Page, model: Model, window, cx| {
        edit(board, &model, window, cx);
    });
    cx.new(|cx| {
        Records::<Model>::new(
            |model| key(&model.connection, &model.model),
            |api, _| Ok(api.call::<ModelList>(&ModelListInput::default())?.into()),
            window,
            cx,
        )
        .column("admin.models.models.model", |model, _| {
            model.name.clone().into()
        })
        .drawn(|model, cx| {
            let mut under = Vec::new();
            if model.name != model.model {
                under.push(SharedString::from(model.model.clone()));
            }
            if let Some(until) = model.resting_until {
                let time = cx.clock().time(until as i64);
                under.push(with("admin.models.models.resting", "time", time, cx));
            }
            two(model.name.clone(), under.join(" \u{b7} "), cx)
        })
        .column("admin.models.models.connection", |model, _| {
            model.connection_name.clone().into()
        })
        .wide(150.)
        .column("admin.models.models.can", able)
        .drawn(|model, cx| {
            let corrected = model
                .corrected
                .then(|| cx.text("admin.models.models.corrected"));
            two(able(model, cx), corrected.unwrap_or_default(), cx)
        })
        .column("admin.models.models.price", price)
        .wide(170.)
        .column("admin.models.connections.data", |model, cx| {
            cx.text(if model.private {
                "admin.models.connections.stays"
            } else {
                "admin.models.connections.leaves"
            })
        })
        .wide(150.)
        .column("admin.models.models.on", |model, cx| {
            cx.text(if model.enabled {
                "admin.models.on"
            } else {
                "admin.models.off"
            })
        })
        .drawn(|model, cx| {
            let (words, tone) = if model.enabled {
                ("admin.models.on", Tone::Good)
            } else {
                ("admin.models.off", Tone::Plain)
            };
            chip_in(cx.text(words), tone, cx)
        })
        .wide(80.)
        .searched("admin.intelligence.searchModels", window, cx)
        .act(
            "turn",
            "power_settings_new",
            "admin.intelligence.turn",
            turn,
        )
        .may(|_, cx| Known::is_deployment(cx))
        .act("edit", "edit", "admin.models.edit", change)
        .may(|_, cx| Known::is_deployment(cx))
        .says("smart_toy", "admin.models.models.none", None)
        .saves("models")
    })
}
fn edit(board: &mut Page, model: &Model, window: &mut Window, cx: &mut Context<Page>) {
    let now = model.clone();
    let able = choices("admin.models.capability.", ABLE, cx);
    let written = |amount: Option<f64>| amount.map(|amount| amount.to_string()).unwrap_or_default();
    let price = now.price.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        form.note("admin.models.models.editLead")
            .ticks(
                "able",
                "admin.models.models.can",
                now.capabilities.clone(),
                able,
            )
            .line(
                "input",
                "admin.models.models.priceIn",
                &written(price.input),
            )
            .line(
                "output",
                "admin.models.models.priceOut",
                &written(price.output),
            );
    });
    let title = with(
        "admin.models.models.editTitle",
        "name",
        now.name.clone(),
        cx,
    );
    let ask = Ask::new(title, cx.text("admin.models.save")).width(540.);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let price = given.number("input").zip(given.number("output"));
        api.call::<ModelUpdate>(&ModelUpdateInput {
            connection: now.connection.clone(),
            model: now.model.clone(),
            capabilities: Some(given.many("able")),
            price: Some(price.map(|(input, output)| Price { input, output })),
            ..Default::default()
        })
    });
}
