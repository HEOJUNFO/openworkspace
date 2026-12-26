/** The apps whose record of a person's own work is kept. */
export type Recorded = "tasks" | "drive" | "approvals" | "chat";
/** One thing the person did, as the record of work tells it. */
export interface Fact {
  source: Recorded; id: string; at: number; title?: string;
  /** A completed task that is open again now. */
  reopened?: boolean;
  action: "completed" | "sent" | "created" | "edited" | "submitted" | "decided" | "returned";
}
