# Language and region settings

Choose **Settings → Language and region** to open `#/settings` without changing the language. Signed-in product bars have no language toggle. Sign-in keeps its own chooser. The page puts the interface language, format region and time zone in one form with a preview of the saved format. It suggests the browser's language, regional format and time zone for fields the person has never set. The region picker shows local names and distinguishes regions with multiple conventions by language. The source and any organization lock appear beside the input. **Use organization default** clears just the selected override. The other fields keep their values. Until somebody chooses a format region, for the organization or for themselves, dates and numbers follow the interface language ([decision 0144](../decisions/0144-formats-follow-language.md)).

Welcome and profile setup leave these preferences untouched. Members can change each one in **Settings → Language and region**.

Admin › Account › Language and region (`#/admin/localization`) sets organization defaults. The language picker lists installed translations. The personal chooser groups languages by translation coverage, keeps the native names and uses each language’s direction. Search filters both groups and hides empty groups. A scrollable results area keeps the search field and actions in place as results change. It reserves 320px or 44% of the viewport height, whichever is smaller, and 88px when the organization offers at most two languages. Region and time zone suggestions also accept custom locale tags and IANA zone identifiers. Each organization row includes the effective source, lock reason and saved version. **Default currency** follows **Currency display** and lists every ISO 4217 currency in use by code and name in the reader's language, such as `CNY · Chinese Yuan`; until somebody chooses one it shows the currency of the format region. Deployment administrators can open the read-only deployment view from that page.

## Account page layout

Personal account pages opt into the shared AccountShell column. The column has a maximum width of 840 px, 24 px side padding on desktop and 16 px on phones. The additional section navigation on Language and region occupies a separate 240 px track when space allows. Chrome measured the same 792 px content width in the Google pack at 1440 × 900 for Language and region, Signing in and security, Notifications, Permissions & approvals, MCP / CLI settings, Connections and learning privacy. Before this change the corresponding page widths varied from 536 to 1152 px. The setup wizard retains its own layout.

Connections groups the eleven service presets and the custom server action in one responsive grid. Personal data connections have their own policy and action. Shared dialogs keep the title and actions visible while long OAuth and database forms scroll. The read-only redirect URL wraps and selects on focus. An account without permission to add its own servers still sees the organization notice.

Language and region and the learning privacy page display the translated default notice and preserve the organization's own text. Both ask for confirmation before a learning-data erasure request. Cancelling preserves an optional reason already entered.

## App launcher

In the Google pack, each app tile, organization link and full-page shortcut in the nine-dot menu opens a separate browser tab. The source tab keeps its route and unsaved work. Pinning and opening a side panel stay in place. The Slack rail and its overflow menu retain in-place workspace navigation.

## Account panel

Both interface packs use a single surface up to 360px wide, with an 8px inset and thin dividers between groups. **Settings** opens `#/settings/personal` in the same tab. **First-time setup** appears above Settings only while the current account has steps left. **MCP / CLI settings** opens `#/connect` directly below Settings. Three equal segments below the links switch between System, Light and Dark in place. Palette choices remain on Profile and appearance. In Chrome at 1440 × 900 the local Google pack menu measures 342 × 467 px. The identity block has 14px padding and 16px corners. Menu icons use a 20px column with a 12px gap before each label. The shared Settings logo in the product bar measures 136 × 48 px on Notifications. The main desktop actions are 40px high. On small screens and coarse pointers, links and shortcuts have a 44px minimum. The menu scrolls within the available height. The header's open menus sit above sticky page content, including the date strip in Meet and floating attention cards.

## Personal settings

**Profile and appearance** opens with an editable profile and the theme controls below it. Portrait changes apply immediately. Save applies the display name and signature together. The editor waits for the organization’s permissions and offers a retry if it cannot read them. The local workspace has only appearance controls. The desktop navigation and phone drawer list the same available sections.

**AI assistant** groups peer links for Agent profile, Instructions & style, Memory, Background work, Permissions & approvals, Activity log and Voice & speech. Skills appears when models are available. **Apps & connections** groups Shared agents, Connections, Workspace apps and Model service according to the current account's access. Each link changes the content in the same settings shell. The mobile drawer closes on selection.

**Ask** holds the operational pages. Task progress shows running work, results and failures. Needs approval collects decisions and pending changes. The Pending changes link in Permissions & approvals opens this queue. When Ask is unavailable, it opens the review page for outside agents directly. Scheduled tasks holds concrete schedules including reports and meeting preparation. Settings in Ask opens Agent profile in the same shell as the account menu.

## Reference review

The comparison points are Google Account's language chooser and Google Calendar's distinct language, region and time zone settings. The workspace combines these controls in its own single-column form and places the preview beside Save. The Google Admin console was read on 2026-11-23 in the Plus test organization: Account › Account settings › Profile has a "Language and timezone" group with "Language for <organization>", one choice from a select list of every language, and "Timezone for <organization>" as a country then a zone. It has no list of languages members may choose and no lock; a setting row opens to a lifted panel with Cancel and Save ([admin.md](admin.md#measured-on-2026-11-23)).

Read from the signed-in references on 2026-11-23 in a Chrome window of 1440×900 (viewport 1440×747), light theme. The add-language dialog was opened and closed without choosing a language; nothing was changed.

| Part | Google Account › Language | Google Calendar › Settings › General |
| --- | --- | --- |
| Top bar | 64px on `#f0f4f9` | A 64px bar with the back arrow and "Settings" in 20px |
| Title | 500 28px/36px at x 340, after a back arrow | — |
| Introduction | 16px/24px `#444746`, 552px wide | — |
| Side column | — | 240px; the current section on `#d3e3fd`, 500 14px/20px `#0842a0`, radius 0 40px 40px 0, 40px high; its subsections 14px/20px indented by 20px |
| Section | A white card 624px wide, 1px `#e1e3e1`, radius 8px; headings 500 16px/24px with padding 16px 24px 8px | Headings 16px/24px `#444746` at x 408, 24px |
| A value | Rows 72px high, padding 0 24px: name 16px/24px `#1f1f1f`, region 14px/20px `#444746`; 48px round icon buttons in `#444746` | Filled select fields 352×52 on `#e9eef6`, radius 4px, padding-left 16px; label 12px/16px `#444746` above a 16px/24px value; 8px between fields |
| Adding | An outlined button 40px high, radius 20px, 1px `#747775`, padding 0 24px 0 16px, label 500 14px/20px `#0b57d0` | — |
| Time zone | — | A 40px checkbox row "Ask to update my primary time zone to current location", then the zone in a 352×52 field with a clear button and a 100×52 label field |
| Dialog | 560×232 on `#e9eef6`, radius 28px; title 24px/32px; a 504×56 outlined search field; Cancel and Save as text buttons, Save at 38% `#1f1f1f` until a language is chosen; scrim `rgb(0 0 0 / .32)` | — |

## Workspace comparison on 2026-11-23

The personal Settings components were rendered in Chromium with fixture preferences at 1440×747 and 390×844. The signed-in Google readings above cover the desktop light theme. The 390×844 Google readings are under [Google Account on a phone](#google-account-on-a-phone).

| Part | Workspace at 1440×747 | Workspace at 390×844 |
| --- | --- | --- |
| Navigation and title | 240px side column; title at x 340, 500 28px/36px | Side column hidden; title at x 16 |
| Language and format region | 352×52, radius 4px, 16px value, on `#e9eef6` in light and `#35363a` in dark | 352×52 with the same colors |
| Language chooser with the two available languages | 560×232, radius 28px; 504×56 search field | 358×232 with 16px on either side; 302×56 search field |
| Form Save | 40px high, radius 20px | Same size |

The personal settings cards have a 16px gap. The language, format region and start page controls share a 10×5px arrow centered vertically, 14px from the trailing edge. The section navigation collapses when the space left by the account sidebar falls below 680px. Save feedback floats above the page so cards keep their positions.

The chooser searches the languages allowed by the workspace, including their native names and BCP 47 tags. Its Save button stages a language for the form; the form's Save commits all changed preferences together. Cancel and Escape discard the dialog selection.

Setup, sign-in, home preferences, Help, personal settings and Office share language change feedback. The current interface stays available while the requested language loads. The shared loading bar appears after 180ms. After one second, a status message names the requested language. A later selection supersedes an earlier download. If a download fails, **Retry** keeps the existing form or editor open. An administrator inheriting a new default retries the download without repeating the organization write.

The first setup steps fetch a small catalog per language. The signed-in workspace loads module catalogs separately. Languages already loaded on the page reuse their resources. Changing the interface language leaves saved document content and field identifiers intact.

The format region list uses localized language-and-region names. **Other format region** accepts a BCP 47 tag and preserves saved custom tags after a reload. Workspace derives the date and time conventions from that tag; Calendar offers additional selectors. Workspace also shows each field's source, organization lock and inheritance action beside the individual preference.

The browser acceptance tests exercise personal and administrative settings, pending edits, persisted custom tags, focus and mobile layout in [the localization suite](../../tests/language-and-region.spec.ts).

## Google Account on a phone

Read on 2026-11-24 at 390×844 with a phone's user agent, light theme ([how](references.md#what-google-serves-to-a-phone-browser)). The add-language dialog was opened and closed without choosing a language.

| Part | Google Account › Language at 390×844 |
| --- | --- |
| Top bar | 56px on `#f0f4f9`; Help 48×48, the apps and account buttons 40×40 |
| Title | A 48×48 round back button at x 12, then 500 28px/36px `#1f1f1f` at x 64 |
| Introduction | 14px/20px `#444746` at x 24, 342px wide |
| Section | No card: headings 500 16px/24px with padding 16px 0 8px at x 24, a 1px rule between sections |
| A value | A row 72px high at x 24: name 16px/24px, region 14px/20px; a 48×48 round edit button at the right edge |
| Adding | The outlined button of the desktop page, 214×40, radius 20px, 1px `#747775`, label 500 14px/20px `#0b57d0` |
| Dialog | 288×232 on `#e9eef6`, radius 28px, 51px from either side; title 24px/32px with padding 24px 24px 16px; an outlined field 215×56; Cancel and Save 40px high, Save at 30% until a language is chosen |

Google Calendar has no phone layout in a browser: its settings and its calendar are the desktop page in a 980px layout viewport, panned sideways. There is nothing of Calendar to compare the phone form with.

Against these, the workspace's phone form differs in three places, each on purpose. Its title starts at x 16 without a back button, because Settings is a page of the workspace's own navigation and not a page under an account. Its fields are the 352×52 filled selects of Calendar's desktop page, because the form holds Calendar's region, formats and time zone beside the language, for which Google has no phone page. Its language chooser is 358px wide with 16px on either side where Google's is 288px, because every dialog of the workspace keeps 16px from the edges of a phone ([editor.md](editor.md)).
