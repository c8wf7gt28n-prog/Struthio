//! The fields of a stored object, read one at a time by a reader that takes
//! nothing on trust: each must be there, of the kind and within the range it
//! should be, and in the end there must be no others.
use std::ops::RangeInclusive;

use super::json::Json;

pub struct Fields<'a> {
    fields: &'a [(String, Json)],
    read: usize,
}

impl<'a> Fields<'a> {
    pub fn of(json: &'a Json) -> Option<Fields<'a>> {
        Some(Fields { fields: json.object_fields()?, read: 0 })
    }

    pub fn has(&self, key: &str) -> bool {
        self.fields.iter().any(|(name, _)| name == key)
    }

    /// The field with this key. The reader of JSON refuses repeated keys, so
    /// asking for each key once counts each field once.
    pub fn field(&mut self, key: &str) -> Option<&'a Json> {
        let (_, value) = self.fields.iter().find(|(name, _)| name == key)?;
        self.read += 1;
        Some(value)
    }

    pub fn object(&mut self, key: &str) -> Option<Fields<'a>> {
        Fields::of(self.field(key)?)
    }

    pub fn number(
        &mut self,
        key: &str,
        range: RangeInclusive<i64>,
    ) -> Option<i64> {
        self.field(key)?.number().filter(|number| range.contains(number))
    }

    pub fn bool(&mut self, key: &str) -> Option<bool> {
        self.field(key)?.bool()
    }

    pub fn named<T>(
        &mut self,
        key: &str,
        from_name: fn(&str) -> Option<T>,
    ) -> Option<T> {
        from_name(self.field(key)?.text()?)
    }

    /// Nothing unless every field has been read: a save may hold nothing the
    /// game does not know.
    pub fn end(self) -> Option<()> {
        (self.read == self.fields.len()).then_some(())
    }
}
