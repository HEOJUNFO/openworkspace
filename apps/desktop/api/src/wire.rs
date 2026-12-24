//! How the types are read and written. Each of them names its fields in calls of the few functions here. What serde
//! derives for thousands of types took the compiler twice the memory and five times as long. To whoever uses them they
//! are serde's types as any other.

use serde::{de, ser::Error as _};
use serde_json::{Error, Map, Value};
use std::collections::BTreeMap;

pub trait Wire: Sized {
    fn read(value: Value) -> Result<Self, Error>;
    fn write(&self) -> Value;
}

fn expected<T>(what: &str, value: &Value) -> Result<T, Error> {
    let found = match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a text",
        Value::Array(_) => "a list",
        Value::Object(_) => "an object",
    };
    Err(Error::custom(format_args!(
        "expected {what}, found {found}"
    )))
}

/// The fields of an object that is read. An error is kept until all are, so that a type is one plain expression.
pub struct Reader {
    fields: Map<String, Value>,
    wrong: Option<Error>,
}

impl Reader {
    pub fn of(value: Value) -> Self {
        match value {
            Value::Object(fields) => Self {
                fields,
                wrong: None,
            },
            other => Self {
                fields: Map::new(),
                wrong: expected::<()>("an object", &other).err(),
            },
        }
    }

    /// A field that is absent reads as empty: an older workspace does not have it.
    #[inline(never)]
    pub fn get<T: Wire + Default>(&mut self, name: &str) -> T {
        match self.fields.remove(name).map(T::read) {
            None => T::default(),
            Some(Ok(value)) => value,
            Some(Err(wrong)) => {
                self.wrong
                    .get_or_insert_with(|| Error::custom(format_args!("{name}: {wrong}")));
                T::default()
            }
        }
    }

    pub fn end<T>(self, read: T) -> Result<T, Error> {
        match self.wrong {
            None => Ok(read),
            Some(wrong) => Err(wrong),
        }
    }
}

#[derive(Default)]
pub struct Writer(Map<String, Value>);

impl Writer {
    #[inline(never)]
    pub fn put<T: Wire>(&mut self, name: &str, value: &T) {
        self.0.insert(name.to_owned(), value.write());
    }

    /// A field that may be left out, and is where nothing is said about it.
    #[inline(never)]
    pub fn put_some<T: Wire>(&mut self, name: &str, value: &Option<T>) {
        if let Some(value) = value {
            self.0.insert(name.to_owned(), value.write());
        }
    }

    pub fn end(self) -> Value {
        Value::Object(self.0)
    }
}

impl Wire for Value {
    fn read(value: Value) -> Result<Self, Error> {
        Ok(value)
    }
    fn write(&self) -> Value {
        self.clone()
    }
}

impl Wire for String {
    fn read(value: Value) -> Result<Self, Error> {
        match value {
            Value::String(text) => Ok(text),
            other => expected("a text", &other),
        }
    }
    fn write(&self) -> Value {
        Value::String(self.clone())
    }
}

macro_rules! plain {
    ($($kind:ty, $as:ident, $what:literal;)*) => {$(
        impl Wire for $kind {
            fn read(value: Value) -> Result<Self, Error> {
                value.$as().map_or_else(|| expected($what, &value), Ok)
            }
            fn write(&self) -> Value {
                Value::from(*self)
            }
        }
    )*};
}
plain! {
    i64, as_i64, "a whole number";
    f64, as_f64, "a number";
    bool, as_bool, "a boolean";
}

impl<T: Wire> Wire for Option<T> {
    fn read(value: Value) -> Result<Self, Error> {
        if value.is_null() {
            Ok(None)
        } else {
            T::read(value).map(Some)
        }
    }
    fn write(&self) -> Value {
        self.as_ref().map_or(Value::Null, T::write)
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn read(value: Value) -> Result<Self, Error> {
        match value {
            Value::Array(items) => items.into_iter().map(T::read).collect(),
            other => expected("a list", &other),
        }
    }
    fn write(&self) -> Value {
        Value::Array(self.iter().map(T::write).collect())
    }
}

impl<T: Wire> Wire for BTreeMap<String, T> {
    fn read(value: Value) -> Result<Self, Error> {
        match value {
            Value::Object(fields) => fields
                .into_iter()
                .map(|(name, value)| Ok((name, T::read(value)?)))
                .collect(),
            other => expected("an object", &other),
        }
    }
    fn write(&self) -> Value {
        Value::Object(
            self.iter()
                .map(|(name, value)| (name.clone(), value.write()))
                .collect(),
        )
    }
}

pub fn deserialize<'de, T: Wire, D: de::Deserializer<'de>>(from: D) -> Result<T, D::Error> {
    T::read(de::Deserialize::deserialize(from)?).map_err(de::Error::custom)
}

/// Serde's own traits for a type, by the functions above.
macro_rules! wired {
    ($kind:ty) => {
        impl serde::Serialize for $kind {
            fn serialize<S: serde::Serializer>(
                &self,
                into: S,
            ) -> core::result::Result<S::Ok, S::Error> {
                serde::Serialize::serialize(&crate::wire::Wire::write(self), into)
            }
        }
        impl<'de> serde::Deserialize<'de> for $kind {
            fn deserialize<D: serde::Deserializer<'de>>(
                from: D,
            ) -> core::result::Result<Self, D::Error> {
                crate::wire::deserialize(from)
            }
        }
    };
}
pub(crate) use wired;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OrId;
    use serde_json::json;

    #[derive(Clone, Debug, Default, PartialEq)]
    struct Thing {
        id: String,
        size: Option<f64>,
        parent: Option<Option<String>>,
        tags: Vec<String>,
    }
    impl Wire for Thing {
        fn read(value: Value) -> Result<Self, Error> {
            let mut from = Reader::of(value);
            let read = Self {
                id: from.get("id"),
                size: from.get("size"),
                parent: from.get("parent"),
                tags: from.get("tags"),
            };
            from.end(read)
        }
        fn write(&self) -> Value {
            let mut to = Writer::default();
            to.put("id", &self.id);
            to.put_some("size", &self.size);
            to.put_some("parent", &self.parent);
            to.put("tags", &self.tags);
            to.end()
        }
    }
    wired!(Thing);

    #[test]
    fn a_field_that_is_absent_reads_as_empty_and_one_that_is_new_is_passed_over() {
        let thing: Thing = serde_json::from_str(r#"{ "id": "a", "size": 2, "new": [1] }"#).unwrap();
        assert_eq!(
            thing,
            Thing {
                id: "a".into(),
                size: Some(2.0),
                ..Thing::default()
            }
        );
        assert_eq!(
            serde_json::from_str::<Thing>(r#"{ "id": "a", "size": null }"#)
                .unwrap()
                .size,
            None
        );
    }

    #[test]
    fn what_is_not_said_is_left_out_and_what_is_cleared_is_null() {
        let mut thing = Thing {
            id: "a".into(),
            ..Thing::default()
        };
        assert_eq!(
            serde_json::to_value(&thing).unwrap(),
            json!({ "id": "a", "tags": [] })
        );
        thing.parent = Some(None);
        assert_eq!(
            serde_json::to_value(&thing).unwrap(),
            json!({ "id": "a", "parent": null, "tags": [] })
        );
    }

    #[test]
    fn what_does_not_fit_is_named() {
        let read = |text| {
            serde_json::from_str::<Vec<Thing>>(text)
                .unwrap_err()
                .to_string()
        };
        assert!(read(r#"[{ "id": null }]"#).contains("id: expected a text, found null"));
        assert!(
            read(r#"[{ "id": "a", "tags": ["b", 3] }]"#)
                .contains("tags: expected a text, found a number")
        );
        assert!(read(r#"["a"]"#).contains("expected an object, found a text"));
    }

    #[test]
    fn an_id_stands_for_the_whole() {
        let read: Vec<OrId<Thing>> = serde_json::from_value(json!(["a", { "id": "b" }])).unwrap();
        assert!(matches!(&read[..], [OrId::Id(a), OrId::Whole(b)] if a == "a" && b.id == "b"));
        assert_eq!(serde_json::to_value(&read[0]).unwrap(), json!("a"));
    }
}
