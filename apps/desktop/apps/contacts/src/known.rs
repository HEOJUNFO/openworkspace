//! What Contacts knows of the server's things, each under a name that says what it is. The types that come with the
//! capabilities take their names from the fields they stand in, where a contact that is written and one that is kept
//! are not told apart.

pub use ows_api::contacts::{
    addressbook_resolve::Entry,
    addressbook_search::Result as Colleague,
    batch_create::{
        Address as NewAddress, Batch as Contact, Birthday as NewBirthday, Contact as NewContact,
        ExtraField, Name, Phone as NewPhone, Phonetic,
    },
    contact_combine::GroupItem,
    contact_duplicates::Contact as Match,
    contact_duplicates_all::Pair,
    contact_get::{Address, Birthday, Phone},
    directory_list::{Department, Group},
    external_get::External,
    frequent_list::Frequent,
    label_list::Label,
    trash_list::Trash,
};
