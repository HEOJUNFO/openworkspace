# 0144 Dates and numbers follow the interface language until somebody chooses a format region

Date: 2026-12-26. Status: proposed. Decision stage **prepare**. GLB-001, GLB-013.

## Context

The interface language, the format region and the time zone are separate settings (GLB-001), and setup asks for the language alone. Until somebody opened Settings or Admin, the format region was the product's default, `en-US`. An administrator who set the workspace up in Chinese then read "Monday, December 28" and "10:00 AM" in an otherwise Chinese Workbench, and so did every member after them. Nothing on the page said why.

## Decision

**While nobody has chosen a format region, at any layer, a person's formats take the region of the interface language they are shown.** `zh-CN` gives 12月28日星期一 and 10:00, `de-DE` gives 28.12.2026. The week and the hour cycle come from the region, as before.

A chosen region comes first, whoever chose it: the person, a group, a department, the organization, or the deployment through `WORKSPACE_I18N_DEFAULT_FORMAT_LOCALE`. From then on the language no longer matters to the formats. A lock on the default keeps `en-US`. The settings stay separate and nothing is written: the followed region is worked out on each reading, and the explanation of a person's settings gives its source as `derived`.

Only what a person reads follows their language. The setting's own default remains `en-US`, so the currency an organization starts new amounts in ([decision 0143](0143-organization-currency.md)) does not change with anybody's language.

Considered and left:

- **Asking for the region during setup.** Setup was cut down to what cannot be guessed. This can.
- **Writing the region into the organization during setup.** It would be a choice nobody made, and wrong for a colleague who works in another language.
- **The browser's region.** It differs between the same person's devices, and a program, a mail and a notification have no browser. Settings goes on offering it as a suggestion.
- **Letting the organization's default follow its language too.** It would also move the currency of organizations that never chose one.

## Consequences

- After the upgrade, people whose interface is not in English and for whom nobody chose a region see dates, times and numbers in their language's own form. Nothing stored changes. Whoever wants the previous form chooses the United States in **Settings › Language and region**, or for everyone in **Admin › Account**.
- A new file still fixes its own settings when it is first read (GLB-015), from what its owner sees at that moment. For an owner without a chosen region the calculation locale is therefore the region of their language. It is kept and shown with the file. Univer does not apply it yet, so the numbers and dates in a new sheet look as they did before. Files that were read before keep what they have. The separators and the date order offered for a CSV import begin the same way, and an ambiguous file is still asked about.
- The formats setting reads "Follows each person's interface language" in **Admin** and "Follows the interface language" in Settings instead of naming a region nobody chose. Saving the region the list opens on, the United States, keeps it for everyone.
- Persian formats use the Persian calendar and digits and Arabic ones Arabic digits, as when their region is chosen.
- Messages, mail and capability answers written for a person follow the same rule, because they are written from the same context.
