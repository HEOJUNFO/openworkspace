//! What Mail knows of the server's things, each under a name that says what it is. The types that come with the
//! capabilities take their names from the fields they stand in, where a message in a list and one in full are both a
//! `Message`.

pub use ows_api::mail::{
    access_policy_get::Imap as Way,
    ai_times_suggest::Slot,
    alias_list::Aliase as Alias,
    bulk_send::{Attachment as NewFile, Recipient as Addressee},
    card_check::Recipient as Reader,
    delivery_get::Recipient as Delivered,
    draft_get::{Attachment, Draft},
    draft_proofread::Change,
    folder_list::{Folder, Label},
    group_identities::Identity,
    import_personal_job_list::Job,
    mailbox_list::{Condition, Mailbox},
    message_search::Message as Listed,
    outbox_get::Recipient as Answered,
    sender_block::Blocked,
    thread_get::{CalendarInvite, Card, Message, Thread},
    vacation_update::Message as Away,
};
