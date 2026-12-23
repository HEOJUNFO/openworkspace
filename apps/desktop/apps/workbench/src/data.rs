//! What the overview is made of, each part asked of the app that has it, as the person who looks. One that does not
//! answer leaves the others alone.

use crate::{
    activity::{Kind, Record, Who, moment},
    file::{self, File},
    period::Range,
};
use jiff::Timestamp;
use ows_api::{
    OrId, approvals, automation,
    calendar::{self, event_get::Attendee, event_list::Occurrence, insights_get::DailyItem},
    chat, mail, organization, projects, todos, workbench, workspace,
};
use ows_client::Api;
use ows_ui::{Answer, CallError, Loaded, route::encode};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;

/// Something with a place of its own, in a list of the overview.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub title: String,
    pub link: String,
    pub detail: String,
    pub at: Option<i64>,
    pub end: Option<i64>,
    /// What it is, as projects name it: `todos.item/<id>`.
    pub resource: String,
    /// The meeting to join.
    pub meeting: Option<String>,
    pub mentions: i64,
    pub overdue: bool,
}
/// Rows, and whether there are more than these.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    pub rows: Vec<Row>,
    pub more: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub title: String,
    pub link: String,
    pub resources: Vec<String>,
    /// What is to come out of it.
    pub deliverables: Vec<String>,
    pub members: usize,
    pub due: Option<i64>,
    pub updated: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct Mail {
    /// Whether the person has a mailbox of their own here.
    pub connected: bool,
    pub may_connect: bool,
    pub send_from: Option<String>,
    pub records: Vec<Record>,
    /// The list changed while it was read, or is too long.
    pub incomplete: bool,
}

#[derive(Default)]
pub struct Data {
    pub evidence: Loaded<workbench::ActivityListOutput>,
    pub tasks: Loaded<Vec<todos::item_list::Item>>,
    /// What was on the calendar in the period.
    pub calendar: Loaded<Vec<Record>>,
    /// What is on it in the seven days ahead, and who comes to the first of it.
    pub agenda: Loaded<(Vec<Row>, Vec<Attendee>)>,
    pub insights: Loaded<Vec<DailyItem>>,
    pub approvals: Loaded<Rows>,
    pub sent: Loaded<Rows>,
    pub approved: Loaded<Rows>,
    pub projects: Loaded<Vec<Project>>,
    pub flows: Loaded<Rows>,
    pub groups: Loaded<Vec<organization::group_browse::Group>>,
    /// Whether someone waits for the person to let them in somewhere.
    pub requests: Loaded<bool>,
    pub chat: Loaded<Vec<Record>>,
    pub mail: Loaded<Mail>,
    pub files: Loaded<Vec<File>>,
}

/// One part of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Evidence,
    Tasks,
    Calendar,
    Agenda,
    Insights,
    Approvals,
    Sent,
    Approved,
    Projects,
    Flows,
    Groups,
    Requests,
    Chat,
    Mail,
    Files,
}
impl Part {
    pub const ALL: [Self; 15] = [
        Self::Evidence,
        Self::Files,
        Self::Tasks,
        Self::Agenda,
        Self::Calendar,
        Self::Approvals,
        Self::Projects,
        Self::Chat,
        Self::Mail,
        Self::Sent,
        Self::Flows,
        Self::Insights,
        Self::Approved,
        Self::Groups,
        Self::Requests,
    ];
    /// The module that answers for it.
    pub fn module(self) -> &'static str {
        match self {
            Self::Evidence => "workbench",
            Self::Tasks => "todos",
            Self::Calendar | Self::Agenda | Self::Insights => "calendar",
            Self::Approvals | Self::Sent | Self::Approved => "approvals",
            Self::Projects => "projects",
            Self::Flows => "automation",
            Self::Groups => "organization",
            Self::Requests => "authorization",
            Self::Chat => "chat",
            Self::Mail => "mail",
            Self::Files => "drive",
        }
    }
    /// The changes that make it another.
    pub fn hears(self, kind: &str) -> bool {
        let begins: &[&str] = match self {
            Self::Evidence => &["drive.", "todos.", "approvals.", "chat.message."],
            Self::Tasks => &["todos."],
            Self::Calendar | Self::Agenda | Self::Insights => &["calendar."],
            Self::Approvals | Self::Sent | Self::Approved => &["approvals."],
            Self::Projects => &["projects."],
            Self::Flows => &["automation."],
            Self::Groups => &["organization.group."],
            Self::Requests => &["workspace.request.", "authorization."],
            Self::Chat => &["chat."],
            Self::Mail => &["mail."],
            Self::Files => &["drive."],
        };
        begins.iter().any(|begin| kind.starts_with(begin))
    }
    /// Whether another period makes it another.
    pub fn is_of_period(self) -> bool {
        matches!(
            self,
            Self::Evidence | Self::Calendar | Self::Insights | Self::Approved | Self::Mail
        )
    }
}

/// What the reads need to know of the person.
#[derive(Clone)]
pub struct Reader {
    pub range: Range,
    pub zone: String,
    pub me: String,
    pub sources: Vec<String>,
}

pub fn instant(at: i64) -> String {
    Timestamp::from_millisecond(at)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_string()
}

/// What an answer holds that is told apart by its form alone. What has another form is left out.
pub fn each<T: DeserializeOwned>(values: Vec<Value>) -> Vec<T> {
    let read = |value| serde_json::from_value(value).ok();
    values.into_iter().filter_map(read).collect()
}
/// The same for a whole list whose form depends on what was asked.
pub fn listed<T: DeserializeOwned>(answer: Value) -> Answer<Vec<T>> {
    serde_json::from_value(answer).map_err(|error| CallError::Unreadable(error.to_string()))
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Requester {
    id: String,
    name: String,
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Approval {
    id: String,
    title: String,
    link: String,
    status: String,
    requester: Requester,
    current_step_label: Option<String>,
    template_name: Option<String>,
    completed_at: Option<f64>,
}

impl Reader {
    pub fn evidence(&self, api: &Api) -> Answer<workbench::ActivityListOutput> {
        api.call::<workbench::ActivityList>(&workbench::ActivityListInput {
            from: self.range.start(),
            to: self.range.end,
            sources: self.sources.clone(),
        })
    }

    pub fn tasks(&self, api: &Api) -> Answer<Vec<todos::item_list::Item>> {
        let input = todos::ItemListInput {
            view: Some("all".into()),
            time_zone: Some(self.zone.clone()),
            ..Default::default()
        };
        Ok(api.call::<todos::ItemList>(&input)?.items)
    }

    /// What is on the person's own calendars between two moments, and what they are invited to.
    fn occurrences(&self, api: &Api, from: i64, to: i64) -> Answer<Vec<Occurrence>> {
        let calendars = api.call::<calendar::CalendarList>(&Default::default())?;
        let own = |id: &str| {
            calendars
                .iter()
                .any(|calendar| calendar.id == id && calendar.owner.id == self.me)
        };
        let input = calendar::EventListInput {
            from: Some(instant(from)),
            to: Some(instant(to)),
            time_zone: Some(self.zone.clone()),
            ..Default::default()
        };
        let answer = api.call::<calendar::EventList>(&input)?;
        let mut all = answer.occurrences.unwrap_or_default();
        all.retain(|one| {
            one.hidden != Some(true)
                && !one.event.is_empty()
                && one.response.as_deref() != Some("declined")
                && (own(&one.calendar) || one.invited == Some(true))
        });
        all.sort_by_key(|one| moment(&one.start));
        Ok(all)
    }

    pub fn calendar(&self, api: &Api) -> Answer<Vec<Record>> {
        let all = self.occurrences(api, self.range.start(), self.range.end)?;
        let records = all.into_iter().filter_map(|one| {
            let row = appointment(&one)?;
            Some(Record {
                kind: Some(Kind::Calendar),
                action: "scheduled",
                at: row.at.filter(|at| self.range.has(*at))?,
                title: row.title,
                link: row.link,
                end: row.end,
                resource: row.resource,
                calendar: Some(format!("calendar.calendar/{}", one.calendar)),
                detail: row.detail,
                ..Default::default()
            })
        });
        Ok(records.collect())
    }

    pub fn agenda(&self, api: &Api) -> Answer<(Vec<Row>, Vec<Attendee>)> {
        let (now, ahead) = (self.range.now, self.range.ahead);
        let mut all = self.occurrences(api, now, ahead)?;
        all.retain(|one| {
            let (start, end) = (moment(&one.start), moment(&one.end));
            end.is_some_and(|end| end > now) && start.is_some_and(|start| start < ahead)
        });
        let guests = all.first().map(|first| {
            let input = calendar::EventGetInput {
                event: first.event.clone(),
            };
            // Who comes is good to know, and no reason to show nothing.
            let Ok(event) = api.call::<calendar::EventGet>(&input) else {
                return vec![];
            };
            if event.hidden == Some(true) {
                return vec![];
            }
            let changed = event.occurrences.into_iter().flatten();
            let changed = changed
                .filter(|one| one.recurrence_id == first.recurrence_id)
                .next_back();
            let without = changed
                .as_ref()
                .and_then(|one| one.excluded.clone())
                .unwrap_or_default();
            let mut guests: Vec<Attendee> = vec![];
            let added = changed.into_iter().flat_map(|one| one.attendees);
            for guest in event.attendees.into_iter().chain(added) {
                let known = guests.iter().any(|one| one.id == guest.id);
                if guest.name.is_some() && !known && !without.contains(&guest.id) {
                    guests.push(guest);
                }
            }
            guests
        });
        let rows = all.iter().filter_map(appointment).collect();
        Ok((rows, guests.unwrap_or_default()))
    }

    /// How long the meetings and the hours for one's own work were. The calendar answers for 90 days at a time.
    pub fn insights(&self, api: &Api) -> Answer<Vec<DailyItem>> {
        const MOST: usize = 89;
        let days = &self.range.days;
        let mut daily = vec![];
        for at in (0..days.len()).step_by(MOST) {
            let end = days.get(at + MOST).map_or(self.range.end, |day| day.1);
            let input = calendar::InsightsGetInput {
                from: instant(days[at].1),
                to: instant(end),
                time_zone: Some(self.zone.clone()),
                ..Default::default()
            };
            daily.extend(api.call::<calendar::InsightsGet>(&input)?.daily);
        }
        Ok(daily)
    }

    fn hub(&self, api: &Api, view: &str, most: usize) -> Answer<Rows> {
        let input = approvals::HubListInput {
            view: Some(view.into()),
            state: Some("pending".into()),
            limit: Some(most as i64 + 1),
            ..Default::default()
        };
        let items: Vec<Approval> = each(api.call::<approvals::HubList>(&input)?.items);
        Ok(Rows {
            more: items.len() > most,
            rows: items
                .into_iter()
                .take(most)
                .map(|item| Row {
                    title: item.title,
                    link: item.link,
                    detail: if view == "sent" {
                        item.current_step_label
                            .filter(|step| !step.is_empty())
                            .or(item.template_name)
                            .unwrap_or_default()
                    } else {
                        item.requester.name
                    },
                    ..Default::default()
                })
                .collect(),
        })
    }
    pub fn approvals(&self, api: &Api) -> Answer<Rows> {
        self.hub(api, "awaiting_me", 50)
    }
    pub fn sent(&self, api: &Api) -> Answer<Rows> {
        self.hub(api, "sent", 5)
    }
    /// The person's own requests that were let through in the period, whenever they made them.
    pub fn approved(&self, api: &Api) -> Answer<Rows> {
        let input = approvals::RequestListInput {
            view: Some("sent".into()),
            state: Some("approved".into()),
            completed_from: Some(self.range.start()),
            completed_before: Some(self.range.end),
            limit: Some(200),
            ..Default::default()
        };
        let answer = api.call::<approvals::RequestList>(&input)?;
        let items: Vec<Approval> = each(answer.items);
        let mine = items
            .into_iter()
            .filter(|item| item.status == "approved" && item.requester.id == self.me);
        let mut rows: Vec<_> = mine
            .filter_map(|item| {
                let at = item.completed_at? as i64;
                self.range.has(at).then(|| Row {
                    resource: format!("approvals.request/{}", item.id),
                    title: item.title,
                    link: item.link,
                    at: Some(at),
                    ..Default::default()
                })
            })
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.at));
        Ok(Rows {
            rows,
            more: answer.has_more == Some(true),
        })
    }

    pub fn projects(&self, api: &Api) -> Answer<Vec<Project>> {
        let input = projects::ProjectListInput {
            state: Some("active".into()),
            scope: Some("mine".into()),
            limit: Some(200),
            ..Default::default()
        };
        let goals = api.call::<projects::ProjectList>(&input)?.goals;
        let name = |one: &projects::project_list::Resource| format!("{}/{}", one.r#type, one.id);
        let projects = goals.into_iter().map(|goal| Project {
            link: format!("#/projects/p/{}", encode(&goal.id)),
            title: goal.title,
            members: goal.participants.len(),
            due: goal.deadline_at.as_deref().and_then(moment),
            updated: moment(&goal.updated_at),
            deliverables: goal
                .bindings
                .iter()
                .filter(|one| one.binding_role == "primary_artifact")
                .map(|one| name(&one.resource))
                .collect(),
            resources: goal
                .bindings
                .iter()
                .map(|one| name(&one.resource))
                .collect(),
        });
        Ok(projects.collect())
    }

    pub fn flows(&self, api: &Api) -> Answer<Rows> {
        const MOST: usize = 5;
        let input = automation::RunListInput {
            format: Some("document".into()),
            state: Some("running".into()),
            limit: Some(MOST as i64 + 1),
            ..Default::default()
        };
        let runs: Vec<automation::run_list::RunListOutputItem2> =
            listed(api.call::<automation::RunList>(&input)?)?;
        Ok(Rows {
            more: runs.len() > MOST,
            rows: runs
                .into_iter()
                .take(MOST)
                .map(|run| Row {
                    title: run.name.unwrap_or_default(),
                    link: format!("#/flows/r/{}", encode(&run.id)),
                    at: Some(run.at as i64),
                    ..Default::default()
                })
                .collect(),
        })
    }

    pub fn groups(&self, api: &Api) -> Answer<Vec<organization::group_browse::Group>> {
        api.call::<organization::GroupBrowse>(&organization::GroupBrowseInput {
            filter: Some("my_groups".into()),
            ..Default::default()
        })
    }

    pub fn requests(&self, api: &Api) -> Answer<bool> {
        Ok(!waiting_requests(api)?.0.is_empty())
    }

    pub fn chat(&self, api: &Api) -> Answer<Vec<Record>> {
        let rooms = api.call::<chat::ConversationList>(&Default::default())?;
        let rooms = rooms.into_iter().filter_map(OrId::whole);
        Ok(rooms
            .map(|room| {
                let sender = room.last.and_then(|last| last.sender);
                let unread = room.unread > 0
                    || room.thread_unread > 0
                    || room.mentions > 0
                    || room.marked_unread == Some(true);
                Record {
                    kind: Some(Kind::Chat),
                    action: "conversation",
                    title: room_name(room.name, room.people.unwrap_or_default(), &self.me),
                    link: format!("#/chat/c/{}", encode(&room.id)),
                    at: room.last_activity_at.unwrap_or_default(),
                    resource: format!("chat.conversation/{}", room.id),
                    who: sender.map(|sender| Who {
                        id: sender.id,
                        name: sender.name,
                    }),
                    unread,
                    mentions: room.mentions,
                    ..Default::default()
                }
            })
            .collect())
    }

    /// The mail of the period in the person's own mailboxes.
    pub fn mail(&self, api: &Api) -> Answer<Mail> {
        let boxes = api
            .call::<mail::MailboxList>(&Default::default())?
            .mailboxes;
        let boxes: Vec<_> = boxes
            .into_iter()
            .filter(|one| {
                one.kind == "personal"
                    && one.state.as_deref() != Some("reconnect")
                    && one.rights.read == Some(true)
            })
            .collect();
        if boxes.is_empty() {
            let status = api.call::<mail::StatusGet>(&Default::default());
            return Ok(Mail {
                may_connect: status.is_ok_and(|status| {
                    let mut ways = status.connect.into_iter().flatten();
                    ways.any(|way| way.available)
                }),
                ..Default::default()
            });
        }
        let mut mail = Mail {
            connected: true,
            send_from: boxes
                .iter()
                .find(|one| one.rights.send_as == Some(true))
                .map(|one| one.address.clone()),
            ..Default::default()
        };
        for one in &boxes {
            for folder in ["inbox", "sent"] {
                mail.incomplete |= !self.folder(api, &one.address, folder, &mut mail.records)?;
            }
        }
        Ok(mail)
    }

    /// The messages of a folder, and whether these are all of them.
    fn folder(
        &self,
        api: &Api,
        address: &str,
        folder: &str,
        records: &mut Vec<Record>,
    ) -> Answer<bool> {
        /// More than this in a period is counted from below.
        const MOST: i64 = 2000;
        let mut seen = std::collections::HashSet::new();
        let (mut position, mut total) = (0, None);
        loop {
            let answer = api.call::<mail::MessageSearch>(&mail::MessageSearchInput {
                mailbox: address.into(),
                folder: Some(folder.into()),
                after: Some(self.range.start()),
                before: Some(self.range.end),
                position: Some(position),
                limit: Some(50),
                ..Default::default()
            })?;
            let expected = *total.get_or_insert(answer.total);
            let before = seen.len();
            position += answer.messages.len() as i64;
            for message in answer.messages {
                if !self.range.has(message.received_at) || !seen.insert(message.id.clone()) {
                    continue;
                }
                let sent = folder == "sent";
                let name = if sent {
                    message.to.join(", ")
                } else {
                    message.from
                };
                let resource = serde_json::json!([address, message.id]);
                records.push(Record {
                    kind: Some(Kind::Mail),
                    action: if sent { "outgoing" } else { "received" },
                    title: message.subject,
                    link: format!("#/mail/{}/all/{}", encode(address), encode(&message.id)),
                    at: message.received_at,
                    resource: format!("mail.message/{resource}"),
                    who: Some(Who {
                        id: String::new(),
                        name,
                    }),
                    unread: !sent && message.unread,
                    ..Default::default()
                });
            }
            if seen.len() == before || position >= expected || position >= MOST {
                return Ok(seen.len() as i64 == expected && answer.total == expected);
            }
        }
    }

    pub fn files(&self, api: &Api) -> Answer<Vec<File>> {
        Ok(file::live(api.get("/workspace-api/files")?))
    }
}

/// The requests for access that wait for the person, and whether there may be more.
pub fn waiting_requests(api: &Api) -> Answer<(Vec<workspace::request_list::Request>, bool)> {
    const MOST: i64 = 200;
    let mut requests = api.call::<workspace::RequestList>(&workspace::RequestListInput {
        role: Some("decider".into()),
        states: Some(vec!["waiting".into()]),
        limit: Some(MOST),
        ..Default::default()
    })?;
    let more = requests.len() as i64 == MOST;
    requests.retain(|request| request.kind == "access" && request.may_decide);
    Ok((requests, more))
}

/// What a conversation is called: its own name, or who else is in it.
pub fn room_name(
    name: Option<String>,
    people: Vec<chat::conversation_list::AvatarPeopleItem>,
    me: &str,
) -> String {
    if let Some(name) = name.filter(|name| !name.is_empty()) {
        return name;
    }
    let others = people
        .into_iter()
        .filter(|person| person.id != me && person.state.as_deref() != Some("erased"));
    let names: Vec<_> = others.map(|person| person.name).collect();
    names.join(", ")
}

fn appointment(one: &Occurrence) -> Option<Row> {
    let long = one.time.kind == "allDay";
    let link = format!(
        "#/calendar?calendar={}&event={}&anchor=1&occurrence={}",
        encode(&one.calendar),
        encode(&one.event),
        encode(&one.recurrence_id)
    );
    Some(Row {
        title: one.title.clone(),
        link,
        detail: one.location.clone().unwrap_or_default(),
        at: Some(moment(&one.start)?),
        end: moment(&one.end).filter(|_| !long),
        resource: format!("calendar.event/{}", one.event),
        meeting: one
            .conference_url
            .clone()
            .filter(|url| url.to_lowercase().starts_with("https://")),
        ..Default::default()
    })
}
