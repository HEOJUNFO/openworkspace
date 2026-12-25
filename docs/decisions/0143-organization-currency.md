# 0143 The organization's own currency follows its format region until somebody sets it

Date: 2026-12-25. Status: proposed. Decision stage **prepare**. GLB-039.

## Context

An amount keeps the currency it was saved with, and the display setting changes only how that currency is written. What was fixed in the code was the currency a new amount starts in: US dollars, for every organization. The first option of an expense's currency question was dollars too, so somebody in a company that works in yuan could file 8,600 yuan as 8,600 dollars and see nothing wrong.

The organization needs a currency of its own to start with. Few administrators would look for such a setting before the first wrong request, so what it is without being set matters more than the setting.

## Decision

`localization.defaultCurrency` is one ISO 4217 code beside the currency display option. It can be set for the deployment, an organization, a department or a group, with a lock like the settings around it. A person cannot set it, because it says what the organization works in and not how someone reads.

**Until somebody sets it, it follows `localization.formatLocale`** at the deployment, organization, department and group levels: `zh-CN` gives CNY and `de-DE` gives EUR. The first set-up already takes the format region from the administrator, so most organizations are right without a step. A tag that names no country, such as `es-419`, gives USD, which is what everybody had before. Once somebody chooses a currency, the region no longer matters to it.

A person's own format region is never followed. Somebody in Berlin who reads a Shanghai company's numbers the German way still files in yuan.

The configuration service carries the rule as `defaultFrom` on the definition: another setting, and how its value becomes this one's. Admin and every other reader see the followed value with the source `default`. The table of currencies and the regions that use them is data in `platform/intl/src/currency.ts`, from CLDR, because `Intl` writes currencies and does not say where they are used.

**It is only the first value of something new**, for people and for programs: the currency question of a request, a new template or question that asks for money, a limit for somebody's agent, and an approval limit of a role. Reading saved data does not involve it. An amount, a template or a question saved without a currency was shown and checked in USD and still is.

Considered and left:

- **A setting that starts at USD.** Every organization outside the United States would have to find it first.
- **The data region** (`modules/region`). It says where data is kept. A Chinese company may keep its data in Singapore.
- **The person's format region.** Two colleagues would file the same expense in different currencies.
- **Writing the currency into the organization at set-up.** It would be a value nobody chose, and would not move when the format region is corrected.
- **A setting in Approvals and another in Forms.** One organization works in one currency; two settings could disagree.

## Consequences

- An organization whose format region is already set, and is not one that uses dollars, starts new amounts in its own currency after the upgrade. Nothing saved changes.
- A program that creates a template or a question without a currency, or leaves a request's currency question out, gets the organization's instead of dollars or a refusal. One that names a currency gets what it names.
- A template's own currency comes before the organization's. USD does not count as one, because every template had it before; to have requests start in USD elsewhere, leave the organization's currency out of the options or put USD in the default currency.
- A form that does not offer the organization's currency starts at its first option, as before.
- No amount is converted. An industry pack installed later writes its roles' approval limits with the same numbers in the organization's currency, because a route compares a request only with limits in its own currency.
- Role limits that exist keep the currency they are written in. A request whose route ends at such a limit starts in a currency the limits can be compared with, so an organization that has them in dollars and works in another currency goes on filing in dollars. Its requests start in its own currency once an administrator has written every limit in it.
- The table of currencies is updated by hand when a country changes its currency.

The [localization design](../../modules/localization/DESIGN.md#the-organizations-currency) describes the resolution, [Approvals](../../modules/approvals/DESIGN.md#currencies) and [Forms](../../modules/forms/DESIGN.md#currencies) what each starts with it. [organization-currency.test.ts](../../apps/api/src/organization-currency.test.ts) and [organization-currency.spec.ts](../../tests/organization-currency.spec.ts) prove it.
