import { caseFields } from "./starter-pack-cases.ts";
import { forecastFields, northstarSamples } from "./northstar-samples.ts";
import { SIMULATED_COMPANY } from "./simulated-company.ts";
import { starterTeams, teamMessages } from "./starter-team-catalog.ts";
import type { StarterPackDefinition, StarterPackLocalizedText } from "./starter-packs.ts";

// Only shipped fields have a catalog key. Technical values, formulas, sample identities and text
// supplied by an administrator are never inspected for words that happen to match a translation.
export function starterPackFields(packs: readonly StarterPackDefinition[]) {
  const fields: Record<string, StarterPackLocalizedText> = {};
  for (const pack of packs) {
    const id = pack.id;
    for (const key of ["name", "tagline", "description", "audience"] as const) fields[id + "." + key] = pack[key];
    if (pack.policiesDrive) fields["policies.name"] = pack.policiesDrive.driveName;
    for (const department of pack.departments) fields[id + ".department." + department.key] = department.name;
    for (const role of pack.orgRoles) {
      fields[id + ".role." + role.key + ".name"] = role.name;
      fields[id + ".role." + role.key + ".description"] = role.description;
    }
    for (const doc of pack.policiesDrive?.documents ?? []) {
      for (const key of ["title", "summary", "body"] as const) fields[id + ".policy." + doc.key + "." + key] = doc[key];
    }
    for (const skill of pack.skills) {
      for (const key of ["name", "description", "instructions"] as const) fields[id + ".skill." + skill.key + "." + key] = skill[key];
    }
  }
  Object.assign(fields, caseFields());
  for (const [key, text] of Object.entries(teamMessages)) fields["team." + key] = text;
  for (const [id, team] of Object.entries(starterTeams)) {
    const prefix = id + ".team.";
    for (const key of ["brief", "share", "workflow"] as const) fields[prefix + key] = team[key];
    team.meetings.forEach((field, i) => { fields[prefix + "meeting." + i] = field; });
    team.tasks.forEach((field, i) => { fields[prefix + "task." + i] = field; });
    for (const { speaker, at, text } of team.comments) {
      fields[prefix + "comment." + speaker] = text;
      if (typeof at === "object") fields[prefix + "quote." + speaker] = at;
    }
    team.colleagues.forEach((person, i) => {
      fields[prefix + "colleague." + i + ".title"] = person.title;
      fields[prefix + "colleague." + i + ".line"] = person.line;
    });
  }
  for (const [key, text] of Object.entries(forecastFields)) fields["forecast." + key] = text;
  for (const sample of northstarSamples) {
    const prefix = sample.key + ".";
    fields[prefix + "title"] = sample.title;
    fields[prefix + "summary"] = sample.summary;
    if (sample.kind !== "sheet") fields[prefix + "body"] = sample.body;
    sample.additionalSlides?.forEach((slide, i) => {
      for (const key of ["title", "body", "notes"] as const) fields[prefix + "slide." + (i + 2) + "." + key] = slide[key];
    });
  }
  for (const person of SIMULATED_COMPANY.people) fields[person.id + ".title"] = person.title;
  for (const document of SIMULATED_COMPANY.documents) {
    fields[document.id + ".title"] = document.title;
    fields[document.id + ".summary"] = document.summary;
  }
  for (const item of SIMULATED_COMPANY.replayCases) fields[item.id + ".prompt"] = item.snapshot.prompt;
  return fields;
}
