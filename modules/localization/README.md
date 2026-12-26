# Localization

Personal display follows the device time zone by default. A configured time zone takes precedence unless someone explicitly enables device following. A locked time zone always applies.

Which language, format region and time zone apply, for whom, and why: the setting definitions and their resolution layer by layer, the localization context of every request and task, and the language packs of every module with their overrides, validation and publishing. A person sets their own in Settings; an administrator sets the organization's and the deployment's in Admin.

Technical design: [DESIGN.md](DESIGN.md). Implementation plan: [PLAN.md](PLAN.md).

| | |
| --- | --- |
| Work packages | G2, G3, in the [roadmap](../../docs/roadmap.md#globalization) |
| Requirements | GLB-001 to GLB-005, GLB-008, GLB-011, GLB-013 to GLB-018, GLB-021 to GLB-026, GLB-060 |
| Read first | [Globalization](../../docs/design/globalization.md), [decision 0009](../../docs/decisions/0009-globalization-baseline.md), [architecture, section 12](../../docs/architecture.md#12-configuration-environment-and-admin) |
| Depends on | `platform/*`, `modules/organization`, `modules/admin` |
| Today | The server resolves language, formats and time zone from the deployment, organization, primary department hierarchy, prioritized groups and caller. Until somebody chooses a format region, a person's dates and numbers follow their interface language ([decision 0144](../../docs/decisions/0144-formats-follow-language.md)). Administrators choose how to display each amount's original currency, and may choose the currency new amounts start in, which otherwise follows the organization's format region. Settings › Language and region offers searchable interface languages, regional formats and custom BCP 47 tags. Admin › Account shows the organization's defaults, policy and locks beside a read-only deployment page. The server keeps the context of each queued task. An organization's administrators publish language packs in versions under Admin › Account › Language packs (G3.2): texts by message id, each with the English it was written for, checked for syntax, arguments, markup and the glossary's terms, refused when published against an older version, and published again from an earlier version; the context's `catalogRevision` names the organization's current pack and the page shows its texts before the release's while their source is current. All 19 interface languages are selectable unless restricted by the deployment or organization. All 19 have a translation for each bundled message. The 17 awaiting linguistic review are marked partial. Only a complete language can serve as the deployment fallback. Managed deployments can publish translations for partial languages. |

## Owns

- The definitions of the interface language, format region, time zone and their details, with their scopes and locks
- How amounts are shown and the organization's own currency, the one setting every module starts new amounts from
- Resolving them into a `LocalizationContext` with its trace, for requests, sessions and tasks
- Language packs: their manifests, versions, states (`complete`, `partial`, `fallback`), an organization's overrides and glossary, validation, publishing and rolling back
- The Settings page "Language and region" and the Admin pages for the organization and the deployment

## Offers to others

- The `LOCALIZATION` service and the snapshot in `ExecutionContext`; `defaultCurrencyOf(context.localization)` on the server and `defaultCurrency()` in a client answer the currency something new starts in
- The `GLOSSARIES` service reads a bilingual glossary by organization and ID. Administrators read or save one with `localization.glossary.get` and `localization.glossary.save`. Each save requires its last version and publishes the new revision.
- `localization.preferences.get`, `localization.preferences.update`, `localization.preferences.reset` and `localization.resolution.explain`
- `localization.catalog.list`, `.get`, `.validate`, `.publish`, `.rollback` for administrators, and `localization.catalog.texts` for every member ([contracts](../../platform/core/src/language-packs.ts))
- The `localization.preferences.changed` and `localization.catalog.published` events

## Plan

| Step | Delivers | State |
| --- | --- | --- |
| G2 | The definitions on the configuration service, resolution with its trace, the context in requests and tasks, Settings and Admin pages (GAT-01, GAT-05 to GAT-08) | Settings, Admin and the request and task contexts are on main. The [desktop comparison](../../docs/ui/settings.md) is recorded. The signed-in 390×844 Account and Calendar readings remain open in [#7](https://github.com/dream-num/openworkspace/issues/7). |
| G3.1 | Messages with ids in catalogs per module; English and Chinese complete; the other 17 languages selectable with all registered keys and per-message fallback (GAT-09, GAT-10) | done on the page; the server's messages come with the first server text a person reads (W8) |
| G3.2 | Packs an administrator publishes, overrides and glossary, rollback; the other 17 finalized at once (GAT-03, GAT-08, GAT-11) | in progress: steps 1 and 2 built; the 17 additional languages have translations and await human review in step 3 |

Set a step's state here when it is merged (`planned`, `in progress`, `done`), and keep the "Today" line true.

## Rules here

- No table of settings of its own: the configuration service keeps the values
- A language is offered only with packs; a language without them is not listed as supported
- An override changes texts, never an id, an error code, an action or a policy
- Nothing about a person's language or time zone moves data or changes a stored document
