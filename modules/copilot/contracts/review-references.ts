/** A reference only relates two sources already linked to a project. It grants no access. */
export const reviewReferenceIds = {
  list: "copilot.pendingchange.references",
  set: "copilot.pendingchange.reference",
} as const;

export interface ReviewReferenceChoice {
  documentBinding: string;
  sourceBinding: string;
  document: string;
  version?: string;
  kind: "communication" | "approval";
  title: string;
  href: string;
  savedId?: string;
}

export interface ReviewReferencesView {
  projects: { id: string; title: string }[];
  projectId?: string;
  choices: ReviewReferenceChoice[];
  unavailable: string[];
  enabled: boolean;
}
