//! The JSON the game keeps its memory in: a strict reader and two writers.
//!
//! Stored text comes back from anywhere (an old build, a full disk, a curious
//! player), so the reader refuses what the game never writes rather than
//! guess at it: fractions and exponents, a key given twice, half a surrogate
//! pair, text longer than `TEXT_LIMIT_BYTES` or nested deeper than
//! `DEPTH_LIMIT`. It never panics.
//!
//! `written` keeps the fields in the order they are held, as `JSON.stringify`
//! does; `canonical` sorts them, which is the form the old game hashes.
//!
//! ```
//! use struthio::save::json::Json;
//!
//! let best = Json::read(r#"{"score": 4250, "round": 2}"#).unwrap();
//! assert_eq!(best.field("score").and_then(Json::number), Some(4250));
//! assert_eq!(best.canonical(), r#"{"round":2,"score":4250}"#);
//! ```
use std::fmt::Write;

/// Longer text than this is not read. A saved run is about twelve kilobytes.
const TEXT_LIMIT_BYTES: usize = 256 * 1024;
/// Lists and objects nested deeper than this are not read. A saved run nests
/// five deep.
const DEPTH_LIMIT: usize = 16;
/// The largest whole number the old game's JavaScript holds exactly, and so
/// the largest a save may carry (and the smallest, negated).
pub const LARGEST_NUMBER: i64 = 9_007_199_254_740_991;

/// One JSON value.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Json {
    Null,
    Bool(bool),
    /// Whole, and no larger either way than `LARGEST_NUMBER`.
    Number(i64),
    Text(String),
    List(Vec<Json>),
    /// The fields in the order they were written, each key once.
    Object(Vec<(String, Json)>),
}

/// Why text was not read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flaw {
    /// Longer than `TEXT_LIMIT_BYTES`.
    TooLong,
    /// Nested deeper than `DEPTH_LIMIT`.
    TooDeep,
    /// A fraction, an exponent, a minus zero or a number beyond
    /// `LARGEST_NUMBER`.
    NotWhole,
    /// An object names the same key twice.
    Repeated,
    /// Not JSON: cut short, or something where it should not be.
    Malformed,
}

impl Json {
    /// Reads one value, which must be all the text holds.
    pub fn read(text: &str) -> Result<Json, Flaw> {
        if text.len() > TEXT_LIMIT_BYTES {
            return Err(Flaw::TooLong);
        }
        let mut reader = Reader { text, at: 0 };
        let value = reader.value(DEPTH_LIMIT)?;
        reader.skip_space();
        if reader.at == text.len() { Ok(value) } else { Err(Flaw::Malformed) }
    }

    /// An object from its fields, in the order given.
    pub fn object<const N: usize>(fields: [(&str, Json); N]) -> Json {
        Json::Object(
            fields
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    /// The value as text, fields in the order they are held: what
    /// `JSON.stringify` gives.
    pub fn written(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, Order::AsHeld);
        out
    }

    /// The value as text with every object's keys sorted: the one form a
    /// checksum can be taken over.
    pub fn canonical(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, Order::Sorted);
        out
    }

    pub fn bool(&self) -> Option<bool> {
        if let Json::Bool(value) = self { Some(*value) } else { None }
    }

    pub fn number(&self) -> Option<i64> {
        if let Json::Number(value) = self { Some(*value) } else { None }
    }

    pub fn text(&self) -> Option<&str> {
        if let Json::Text(value) = self { Some(value) } else { None }
    }

    pub fn list(&self) -> Option<&[Json]> {
        if let Json::List(items) = self { Some(items) } else { None }
    }

    /// The fields of an object.
    pub fn object_fields(&self) -> Option<&[(String, Json)]> {
        if let Json::Object(fields) = self { Some(fields) } else { None }
    }

    /// One field of an object, by its key.
    pub fn field(&self, key: &str) -> Option<&Json> {
        self.object_fields()?
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    fn write(&self, out: &mut String, order: Order) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(value) => {
                out.push_str(if *value { "true" } else { "false" })
            }
            Json::Number(value) => {
                write!(out, "{value}").expect("writing to a string")
            }
            Json::Text(value) => write_text(out, value),
            Json::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out, order);
                }
                out.push(']');
            }
            Json::Object(fields) => {
                let mut fields: Vec<&(String, Json)> = fields.iter().collect();
                if order == Order::Sorted {
                    // Rust compares text by code point, which is the order the
                    // old game sorts in.
                    fields.sort_by(|a, b| a.0.cmp(&b.0));
                }
                out.push('{');
                for (i, (key, value)) in fields.into_iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_text(out, key);
                    out.push(':');
                    value.write(out, order);
                }
                out.push('}');
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    AsHeld,
    Sorted,
}

/// Text in quotes, escaped exactly as `JSON.stringify` escapes it.
fn write_text(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if control < ' ' => {
                write!(out, "\\u{:04x}", control as u32)
                    .expect("writing to a string")
            }
            plain => out.push(plain),
        }
    }
    out.push('"');
}

/// A place in text being read.
struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// Steps over `word` if it is next.
    fn take(&mut self, word: &str) -> bool {
        let found = self
            .text
            .as_bytes()
            .get(self.at..)
            .is_some_and(|rest| rest.starts_with(word.as_bytes()));
        if found {
            self.at += word.len();
        }
        found
    }

    fn expect(&mut self, word: &str) -> Result<(), Flaw> {
        if self.take(word) { Ok(()) } else { Err(Flaw::Malformed) }
    }

    /// One value, which may nest `depth` deep.
    fn value(&mut self, depth: usize) -> Result<Json, Flaw> {
        self.skip_space();
        match self.peek().ok_or(Flaw::Malformed)? {
            b'n' => self.expect("null").map(|()| Json::Null),
            b't' => self.expect("true").map(|()| Json::Bool(true)),
            b'f' => self.expect("false").map(|()| Json::Bool(false)),
            b'"' => self.string().map(Json::Text),
            b'-' | b'0'..=b'9' => self.number().map(Json::Number),
            b'[' | b'{' if depth == 0 => Err(Flaw::TooDeep),
            b'[' => self.list(depth - 1).map(Json::List),
            b'{' => self.object(depth - 1).map(Json::Object),
            _ => Err(Flaw::Malformed),
        }
    }

    fn list(&mut self, depth: usize) -> Result<Vec<Json>, Flaw> {
        self.expect("[")?;
        let mut items = Vec::new();
        self.skip_space();
        if self.take("]") {
            return Ok(items);
        }
        loop {
            items.push(self.value(depth)?);
            self.skip_space();
            if self.take("]") {
                return Ok(items);
            }
            self.expect(",")?;
        }
    }

    fn object(&mut self, depth: usize) -> Result<Vec<(String, Json)>, Flaw> {
        self.expect("{")?;
        let mut fields: Vec<(String, Json)> = Vec::new();
        self.skip_space();
        if self.take("}") {
            return Ok(fields);
        }
        loop {
            self.skip_space();
            let key = self.string()?;
            if fields.iter().any(|(name, _)| *name == key) {
                return Err(Flaw::Repeated);
            }
            self.skip_space();
            self.expect(":")?;
            fields.push((key, self.value(depth)?));
            self.skip_space();
            if self.take("}") {
                return Ok(fields);
            }
            self.expect(",")?;
        }
    }

    fn number(&mut self) -> Result<i64, Flaw> {
        let negative = self.take("-");
        let start = self.at;
        let mut value: i64 = 0;
        while let Some(digit @ b'0'..=b'9') = self.peek() {
            value = value * 10 + i64::from(digit - b'0');
            if value > LARGEST_NUMBER {
                return Err(Flaw::NotWhole);
            }
            self.at += 1;
        }
        let digits =
            self.text.as_bytes().get(start..self.at).unwrap_or_default();
        match (digits, self.peek()) {
            ([], _) | ([b'0', _, ..], _) => Err(Flaw::Malformed),
            (_, Some(b'.' | b'e' | b'E')) => Err(Flaw::NotWhole),
            ([b'0'], _) if negative => Err(Flaw::NotWhole),
            _ => Ok(if negative { -value } else { value }),
        }
    }

    fn string(&mut self) -> Result<String, Flaw> {
        self.expect("\"")?;
        let mut out = String::new();
        loop {
            let run_start = self.at;
            while !matches!(self.peek(), None | Some(b'"' | b'\\' | 0..0x20)) {
                self.at += 1;
            }
            // The run ends at an ASCII byte or the end, so both ends are
            // character boundaries.
            out.push_str(
                self.text.get(run_start..self.at).ok_or(Flaw::Malformed)?,
            );
            if self.take("\"") {
                return Ok(out);
            }
            self.expect("\\")?;
            out.push(self.escape()?);
        }
    }

    /// The character an escape stands for, the backslash already read.
    fn escape(&mut self) -> Result<char, Flaw> {
        let letter = self.peek().ok_or(Flaw::Malformed)?;
        self.at += 1;
        Ok(match letter {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => return self.escaped_character(),
            _ => return Err(Flaw::Malformed),
        })
    }

    /// A `\u` escape, or the two that make a pair, the `\u` of the first
    /// already read.
    fn escaped_character(&mut self) -> Result<char, Flaw> {
        let first = self.four_hex()?;
        let code = match first {
            0xD800..0xDC00 => {
                self.expect("\\u")?;
                let second = self.four_hex()?;
                if !(0xDC00..0xE000).contains(&second) {
                    return Err(Flaw::Malformed);
                }
                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
            }
            _ => first,
        };
        char::from_u32(code).ok_or(Flaw::Malformed)
    }

    fn four_hex(&mut self) -> Result<u32, Flaw> {
        let mut code = 0;
        for _ in 0..4 {
            let digit = self
                .peek()
                .and_then(|byte| char::from(byte).to_digit(16))
                .ok_or(Flaw::Malformed)?;
            code = code << 4 | digit;
            self.at += 1;
        }
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_value_is_read() {
        let value = Json::read(
            " { \"a\" : [ 1 , -2 , true , false , null ] , \"b\" : \"c\" } ",
        )
        .unwrap();
        let list = [
            Json::Number(1),
            Json::Number(-2),
            Json::Bool(true),
            Json::Bool(false),
            Json::Null,
        ];
        assert_eq!(
            value,
            Json::object([
                ("a", Json::List(list.to_vec())),
                ("b", Json::Text("c".into()))
            ])
        );
        assert_eq!(Json::read("[]"), Ok(Json::List(vec![])));
        assert_eq!(Json::read("{}"), Ok(Json::Object(vec![])));
        assert_eq!(Json::read("0"), Ok(Json::Number(0)));
    }

    #[test]
    fn what_is_written_is_read_back_the_same() {
        let text = "quote \" slash \\ solidus / tab \t line \n bell \u{7} delete \u{7f} é 月 🌙";
        let value = Json::object([(
            text,
            Json::List(vec![
                Json::Text(text.into()),
                Json::Number(-LARGEST_NUMBER),
            ]),
        )]);
        assert_eq!(Json::read(&value.written()), Ok(value.clone()));
        assert_eq!(Json::read(&value.canonical()), Ok(value));
    }

    #[test]
    fn text_is_escaped_as_the_old_game_escaped_it() {
        // JSON.stringify("\" \\ / \b \f \n \r \t \u0001 \u001f \u007f é 🌙")
        let text = "\" \\ / \u{8} \u{c} \n \r \t \u{1} \u{1f} \u{7f} é 🌙";
        let expected = r#""\" \\ / \b \f \n \r \t \u0001 \u001f "#.to_string()
            + "\u{7f} é 🌙\"";
        assert_eq!(Json::Text(text.into()).written(), expected);
    }

    #[test]
    fn escapes_are_read_and_pairs_are_joined() {
        assert_eq!(
            Json::read(r#""\u0041\u00e9\uD83C\uDF19\/""#),
            Ok(Json::Text("Aé🌙/".into()))
        );
        for half in
            [r#""\uD83C""#, r#""\uDF19""#, r#""\uD83C\u0041""#, r#""\uD83Cx""#]
        {
            assert_eq!(Json::read(half), Err(Flaw::Malformed), "{half}");
        }
    }

    #[test]
    fn canonical_text_sorts_keys_at_every_depth_and_written_text_does_not() {
        let value =
            Json::read(r#"{"b":{"z":1,"a":2},"a":[{"d":1,"c":2}],"B":0}"#)
                .unwrap();
        assert_eq!(
            value.written(),
            r#"{"b":{"z":1,"a":2},"a":[{"d":1,"c":2}],"B":0}"#
        );
        assert_eq!(
            value.canonical(),
            r#"{"B":0,"a":[{"c":2,"d":1}],"b":{"a":2,"z":1}}"#
        );
    }

    #[test]
    fn only_whole_numbers_the_old_game_could_hold_are_read() {
        assert_eq!(
            Json::read("9007199254740991"),
            Ok(Json::Number(LARGEST_NUMBER))
        );
        assert_eq!(
            Json::read("-9007199254740991"),
            Ok(Json::Number(-LARGEST_NUMBER))
        );
        for text in [
            "9007199254740992",
            "-9007199254740992",
            "1.0",
            "1e3",
            "2E2",
            "-0",
            "123456789012345678901234567890",
        ] {
            assert_eq!(Json::read(text), Err(Flaw::NotWhole), "{text}");
        }
        for text in ["01", "-", "+1", "-a", ".5", "1 2", "0x10"] {
            assert_eq!(Json::read(text), Err(Flaw::Malformed), "{text}");
        }
    }

    #[test]
    fn a_key_given_twice_is_refused() {
        assert_eq!(Json::read(r#"{"a":1,"a":2}"#), Err(Flaw::Repeated));
        assert_eq!(Json::read(r#"{"a":1,"\u0061":2}"#), Err(Flaw::Repeated));
    }

    #[test]
    fn text_that_is_not_json_is_refused() {
        let broken = [
            "",
            " ",
            "nul",
            "truth",
            "[1,]",
            "[,1]",
            "[1 2]",
            "{\"a\"}",
            "{\"a\":}",
            "{a:1}",
            "{\"a\":1,}",
            "\"open",
            "\"bad \\x escape\"",
            "\"raw \n newline\"",
            "\"\\u12\"",
            "\"\\u12G4\"",
            "[1]]",
            "{}{}",
            "'single'",
            "\u{feff}1",
        ];
        for text in broken {
            assert_eq!(Json::read(text), Err(Flaw::Malformed), "{text:?}");
        }
    }

    #[test]
    fn nesting_is_read_to_the_limit_and_no_deeper() {
        let nested = |depth: usize| "[".repeat(depth) + &"]".repeat(depth);
        assert!(Json::read(&nested(DEPTH_LIMIT)).is_ok());
        assert_eq!(Json::read(&nested(DEPTH_LIMIT + 1)), Err(Flaw::TooDeep));
        assert_eq!(Json::read(&"[".repeat(100_000)), Err(Flaw::TooDeep));
        assert_eq!(
            Json::read(&"{\"a\":".repeat(DEPTH_LIMIT + 1)),
            Err(Flaw::TooDeep)
        );
    }

    #[test]
    fn text_is_read_to_the_size_limit_and_no_longer() {
        let padded = |length: usize| format!("{}1", " ".repeat(length - 1));
        assert_eq!(Json::read(&padded(TEXT_LIMIT_BYTES)), Ok(Json::Number(1)));
        assert_eq!(
            Json::read(&padded(TEXT_LIMIT_BYTES + 1)),
            Err(Flaw::TooLong)
        );
    }

    #[test]
    fn no_cut_of_any_text_panics_the_reader() {
        let text =
            r#"{"é月🌙":["\uD83C\uDF19\n",-12,true,null,{"k":"v"}]," ":false}"#;
        let whole = Json::read(text).unwrap();
        for (end, _) in text.char_indices() {
            assert!(
                Json::read(&text[..end]).is_err(),
                "the first {end} bytes were read as a value"
            );
            for start in text
                .char_indices()
                .map(|(start, _)| start)
                .filter(|start| *start <= end)
            {
                // Any slice at all: some are values, none may panic.
                let _ = Json::read(&text[start..end]);
            }
        }
        assert_eq!(Json::read(&whole.written()), Ok(whole));
    }
}
