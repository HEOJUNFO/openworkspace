//! Learning data, Data sets: what is gathered of the kept work, the releases built of it, the look a person takes at
//! every sample, and the packages that leave.

use super::{
    chip, count_at,
    learning::{Learning, Read},
};
use crate::common::*;
use ows_api::models::{
    LearningDatasetCreate, LearningDatasetCreateInput, LearningDatasetDelete,
    LearningDatasetDeleteInput, LearningExportCreate, LearningExportCreateInput,
    LearningReleaseApprove, LearningReleaseApproveInput, LearningReleaseBuild,
    LearningReleaseBuildInput, LearningSampleList, LearningSampleListInput, LearningSampleReview,
    LearningSampleReviewInput, learning_dataset_create::DeidentificationRules as Rules,
    learning_dataset_list::Dataset, learning_release_get::Release, learning_sample_list::Sample,
};

type Page = Board<Learning>;
const KINDS: [&str; 5] = [
    "trajectories",
    "preference_pairs",
    "cited_qa",
    "org_style",
    "eval_set",
];
const FORMATS: [&str; 2] = ["trl_jsonl", "openai_dpo"];
const TARGETS: [&str; 4] = ["download", "s3", "huggingface", "provider_api"];

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    vec![
        lead("admin.models.learning.lead", cx),
        draw_datasets(board, &read.datasets, cx),
        draw_releases(board, read, cx),
        draw_exports(board, read, cx),
    ]
}
fn kinds_of(kinds: &[String], cx: &App) -> String {
    let kinds = kinds.iter();
    let kinds = kinds.map(|kind| cx.text(&format!("admin.models.learning.kind.{kind}")));
    kinds.collect::<Vec<_>>().join(", ")
}
pub(super) fn release_name(release: &Release) -> String {
    let set = release.definition_snapshot.as_ref();
    let name = set.map_or(release.dataset_id.as_str(), |set| set.name.as_str());
    format!("{name} v{}", release.release_number)
}

fn draw_datasets(board: &Page, datasets: &[Dataset], cx: &mut Context<Page>) -> AnyElement {
    let title = cx.text("admin.models.learning.datasetsTitle");
    let part = block(title, None, vec![], cx);
    if datasets.is_empty() {
        let none = quiet(cx.text("admin.learning.noDatasets"), cx);
        return part.child(none).into_any_element();
    }
    let rows = datasets.iter().map(|set| {
        let mut under = vec![
            SharedString::from(set.description.clone()),
            kinds_of(&set.kinds, cx).into(),
        ];
        if !set.excluded_providers.is_empty() {
            let label = cx.text("admin.learning.without");
            under.push(format!("{label}: {}", set.excluded_providers.join(", ")).into());
        }
        let (id, name) = (set.id.clone(), set.name.clone());
        let label = "admin.models.learning.buildRelease";
        let build = tool(format!("build {id}"), "deployed_code", label, board, cx, {
            let id = id.clone();
            move |board, window, cx| build(board, &id, window, cx)
        });
        let label = "admin.models.remove";
        let remove = tool(
            format!("remove {id}"),
            "delete",
            label,
            board,
            cx,
            move |board, window, cx| {
                let words = (
                    with("admin.learning.removeTitle", "name", name.clone(), cx),
                    cx.text("admin.learning.removeLead"),
                    cx.text("admin.models.remove"),
                );
                let input = LearningDatasetDeleteInput { id: id.clone() };
                let said = "admin.learning.datasetRemoved";
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<LearningDatasetDelete>(&input)
                });
            },
        );
        line(None, set.name.clone(), under, vec![build, remove], cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn build(board: &mut Page, dataset: &str, window: &mut Window, cx: &mut Context<Page>) {
    let input = LearningReleaseBuildInput {
        dataset_id: dataset.to_owned(),
    };
    let work = move |api: &Api| api.call::<LearningReleaseBuild>(&input);
    board.act_then(window, cx, work, |board, built, window, cx| {
        let given = [
            ("version", built.release_number.into()),
            ("count", count_at(&built.stats, "/includedCount").into()),
        ];
        toast(
            cx.text_with("admin.models.learning.releaseBuilt", &given),
            window,
            cx,
        );
        board.touched(cx);
    });
}
pub fn create(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let kinds = choices("admin.models.learning.kind.", KINDS, cx);
    let departments = Known::of(cx).departments.clone();
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.models.learning.datasetName", "")
            .needed()
            .line("about", "admin.models.learning.datasetDescription", "")
            .ticks(
                "kinds",
                "admin.models.learning.datasetKinds",
                ["preference_pairs".to_owned()],
                kinds,
            )
            .needed()
            .day("first", "admin.models.learning.periodStart", None)
            .day("last", "admin.models.learning.periodEnd", None)
            .line("apps", "admin.models.learning.filterApps", "")
            .hint("copilot, office")
            .ticks(
                "departments",
                "admin.learning.onlyDepartments",
                [],
                departments,
            )
            .line("without", "admin.models.learning.excludedProviders", "")
            .hint("openai, anthropic")
            .heading("admin.models.learning.deidRulesTitle")
            .yes("person", "admin.models.learning.deidReplacePerson", true)
            .yes("money", "admin.models.learning.deidReplaceMoney", true)
            .yes(
                "identifier",
                "admin.models.learning.deidReplaceIdentifier",
                true,
            )
            .line("types", "admin.models.learning.deidCustomTypes", "")
            .hint("ProjectCode, CustomerId");
    });
    let label = "admin.models.learning.createDataset";
    let said = "admin.models.learning.datasetCreated";
    let ask = asking(label, label, cx).width(580.);
    board.ask(ask, form, said, window, cx, |api, given| {
        // The days of a data set are those of UTC, as its texts say.
        let at = |name: &str, time: &str| {
            let day = given.some(name)?;
            let at = format!("{day}T{time}Z").parse::<jiff::Timestamp>().ok()?;
            Some(at.as_millisecond())
        };
        api.call::<LearningDatasetCreate>(&LearningDatasetCreateInput {
            name: given.text("name"),
            description: given.some("about"),
            kinds: given.many("kinds"),
            apps: Some(given.apart("apps")),
            departments: Some(given.many("departments")),
            period_start: at("first", "00:00:00"),
            period_end: at("last", "23:59:59.999"),
            excluded_providers: Some(given.apart("without")),
            deidentification_rules: Some(Rules {
                replace_person: Some(given.yes("person")),
                replace_money: Some(given.yes("money")),
                replace_identifier: Some(given.yes("identifier")),
                custom_types: Some(given.apart("types")).filter(|types| !types.is_empty()),
            }),
        })
    });
}

fn draw_releases(board: &Page, read: &Read, cx: &mut Context<Page>) -> AnyElement {
    let part = block(
        cx.text("admin.models.learning.releasesTitle"),
        None,
        vec![],
        cx,
    );
    if read.releases.is_empty() {
        let none = quiet(cx.text("admin.models.learning.noReleases"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read.releases.iter().map(|release| {
        let approved = count_at(&release.stats, "/approvedSamples");
        let given = [
            ("approved", approved.into()),
            (
                "pending",
                count_at(&release.stats, "/pendingSamples").into(),
            ),
            ("total", count_at(&release.stats, "/includedCount").into()),
        ];
        let samples = cx.text_with("admin.models.learning.sampleCounts", &given);
        let ontology = cx.text("admin.models.learning.ontologyVersion");
        let under = [
            samples,
            format!(
                "{ontology} v{} \u{b7} {}",
                release.ontology_version,
                cx.long(release.created_at)
            )
            .into(),
        ];
        let mut back = vec![chip(&release.status, cx)];
        let id = release.id.clone();
        let label = "admin.models.learning.openReviewQueue";
        back.push(tool(
            format!("review {id}"),
            "fact_check",
            label,
            board,
            cx,
            {
                let id = id.clone();
                move |board, window, cx| {
                    let id = id.clone();
                    board.beside::<Samples>(id.clone(), window, cx, |_, _| Samples { id });
                }
            },
        ));
        if release.status == "in_review" && approved > 0 {
            let (id, name) = (id.clone(), release_name(release));
            let label = "admin.models.learning.approveRelease";
            let button = format!("approve {id}");
            back.push(tool(
                button,
                "check",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let words = (
                        with("admin.learning.approveTitle", "name", name.clone(), cx),
                        cx.text("admin.learning.approveLead"),
                        cx.text("admin.models.learning.approveRelease"),
                    );
                    let input = LearningReleaseApproveInput { id: id.clone() };
                    let said = "admin.models.learning.releaseApproved";
                    board.sure(words, false, said, window, cx, move |api| {
                        api.call::<LearningReleaseApprove>(&input)
                    });
                },
            ));
        }
        if matches!(release.status.as_str(), "approved" | "exported") {
            let release = release.clone();
            let label = "admin.models.learning.startExport";
            let button = format!("export {id}");
            back.push(tool(
                button,
                "upload",
                label,
                board,
                cx,
                move |board, window, cx| {
                    export(board, &release, window, cx);
                },
            ));
        }
        line(None, release_name(release), under, back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
/// A package of an approved release: kept here to be downloaded, or handed to a store or a provider.
fn export(board: &mut Page, release: &Release, window: &mut Window, cx: &mut Context<Page>) {
    let targets = choices("admin.models.learning.target.", TARGETS, cx);
    let formats = FORMATS.map(|format| Choice::from((format, format)));
    let connections = board
        .read
        .ready()
        .into_iter()
        .flat_map(|read| &read.connections);
    let connections = connections.filter(|one| one.enabled);
    let connections = connections.map(|one| Choice::from((one.id.clone(), one.name.clone())));
    let connections: Vec<_> = connections.collect();
    let form = Form::new(window, cx, |form| {
        const STORE: &[&str] = &["s3"];
        const HUB: &[&str] = &["huggingface"];
        form.one(
            "format",
            "admin.models.learning.exportFormat",
            "trl_jsonl",
            formats.into(),
        )
        .one(
            "target",
            "admin.models.learning.exportTarget",
            "download",
            targets,
        )
        .note("admin.learning.leaves")
        .when("target", &["s3", "huggingface", "provider_api"])
        .line("bucket", "admin.models.learning.exportS3Bucket", "")
        .when("target", STORE)
        .line("prefix", "admin.models.learning.exportS3Prefix", "")
        .when("target", STORE)
        .line("endpoint", "admin.models.learning.exportS3Endpoint", "")
        .when("target", STORE)
        .line("region", "admin.models.learning.exportS3Region", "")
        .when("target", STORE)
        .line("repository", "admin.models.learning.exportHfRepo", "")
        .when("target", HUB)
        .line("hub", "admin.models.learning.exportHfHubUrl", "")
        .when("target", HUB)
        .secret("token", "admin.models.learning.exportToken")
        .when("target", &["s3", "huggingface"])
        .pick(
            "connection",
            "admin.models.learning.exportConnection",
            "",
            connections,
        )
        .needed()
        .when("target", &["provider_api"]);
    });
    let label = "admin.models.learning.startExport";
    let title = SharedString::from(release_name(release));
    let ask = Ask::new(title, cx.text(label)).width(560.);
    let id = release.id.clone();
    let said = "admin.models.learning.exportStarted";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let target = given.text("target");
        let only =
            |on: &[&str], name: &str| given.some(name).filter(|_| on.contains(&target.as_str()));
        api.call::<LearningExportCreate>(&LearningExportCreateInput {
            release_id: id.clone(),
            format: given.some("format"),
            bucket: only(&["s3"], "bucket"),
            prefix: only(&["s3"], "prefix"),
            endpoint: only(&["s3"], "endpoint"),
            region: only(&["s3"], "region"),
            repo_id: only(&["huggingface"], "repository"),
            hub_url: only(&["huggingface"], "hub"),
            token: only(&["s3", "huggingface"], "token"),
            connection_id: only(&["provider_api"], "connection"),
            upload_path: None,
            target: target.clone(),
        })
    });
}
fn draw_exports(board: &Page, read: &Read, cx: &mut Context<Page>) -> AnyElement {
    let part = block(
        cx.text("admin.models.learning.exportsTitle"),
        None,
        vec![],
        cx,
    );
    if read.exports.is_empty() {
        let none = quiet(cx.text("admin.learning.noExports"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read.exports.iter().map(|export| {
        let mut releases = read.releases.iter();
        let release = releases.find(|release| release.id == export.release_id);
        let name = release.map_or_else(|| export.release_id.clone(), release_name);
        let target = cx.text(&format!("admin.models.learning.target.{}", export.target));
        let told = format!(
            "{target} \u{b7} {} \u{b7} {}",
            export.format,
            cx.long(export.created_at)
        );
        let mut under = vec![SharedString::from(told)];
        under.extend(export.delivery_location.clone().map(SharedString::from));
        under.extend(export.error.clone().map(SharedString::from));
        let mut back = vec![chip(&export.status, cx)];
        if let Some(address) = export.download_url.clone() {
            let suggested = format!("{}.zip", name.replace(' ', "-"));
            let label = "admin.models.learning.downloadPackage";
            let id = format!("download {}", export.id);
            back.push(tool(
                id,
                "download",
                label,
                board,
                cx,
                move |_, window, cx| {
                    let address = address.clone();
                    files::place(&suggested, window, cx, move |board, path, window, cx| {
                        board.act("ui.saved", window, cx, move |api| {
                            save(api, &address, &path)
                        });
                    });
                },
            ));
        }
        line(None, name, under, back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}

/// The samples of a release, each looked at by a person before the release may leave.
struct Samples {
    id: String,
}
impl Sheet for Samples {
    type Read = Vec<Sample>;
    const FOLLOWS: &'static [&'static str] = &["models.learning"];

    fn read(&self, _: &Route, _: &App) -> Reading<Vec<Sample>> {
        let input = LearningSampleListInput {
            release_id: self.id.clone(),
            ..Default::default()
        };
        reading(move |api| Ok(api.call::<LearningSampleList>(&input)?.samples))
    }
    fn title(&self, _: Option<&Vec<Sample>>, cx: &App) -> SharedString {
        cx.text("admin.models.learning.reviewQueue")
    }
    fn draw(
        board: &Board<Self>,
        samples: &Vec<Sample>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        if samples.is_empty() {
            let none = quiet(cx.text("admin.models.learning.noSamples"), cx);
            return Body::Parts(vec![none.into_any_element()]);
        }
        let samples = samples.iter().map(|sample| draw_sample(board, sample, cx));
        Body::Parts(samples.collect())
    }
}
fn draw_sample(
    board: &Board<Samples>,
    sample: &Sample,
    cx: &mut Context<Board<Samples>>,
) -> AnyElement {
    let kind = cx.text(&format!(
        "admin.models.learning.kind.{}",
        sample.sample_kind
    ));
    let mode = cx.text(&format!(
        "admin.models.learning.mode.{}",
        sample.capture_mode
    ));
    let mut actions = vec![chip(&sample.review_status, cx)];
    for (decision, icon, label) in [
        ("approved", "check", "admin.models.learning.approveSample"),
        ("rejected", "close", "admin.models.learning.rejectSample"),
    ] {
        let input = LearningSampleReviewInput {
            release_id: board.sheet.id.clone(),
            sample_id: sample.id.clone(),
            decision: decision.into(),
            note: None,
        };
        let name = format!("{decision} {}", sample.id);
        actions.push(tool(
            name,
            icon,
            label,
            board,
            cx,
            move |board, window, cx| {
                let input = input.clone();
                board.act("ui.saved", window, cx, move |api| {
                    api.call::<LearningSampleReview>(&input)
                });
            },
        ));
    }
    let payload = serde_json::to_string_pretty(&sample.payload).unwrap_or_default();
    let paint = cx.paint();
    block(kind, Some(mode), actions, cx)
        .child(
            div()
                .w_full()
                .p(px(10.))
                .rounded(px(6.))
                .bg(paint.surface_container)
                .text_size(px(12.))
                .child(payload),
        )
        .into_any_element()
}
