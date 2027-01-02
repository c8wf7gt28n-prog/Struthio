//! The JSON the game keeps its memory in: a strict reader and two writers.
//!
//! Stored text comes back from anywhere (an old build, a full disk, a curious
//! player), so the reader refuses what the game never writes rather than
//! guess at it: fractions and exponents, a key given twice, half a surrogate
//! pair, text longer than `TEXT_LIMIT_BYTES` or nested deeper than
//! `DEPTH_LIMIT`. It never panics.
//!
//! `written` keeps the fields in the order they are held, as `JSON.stringify`
//! does; `canonical` sorts them, which is the form a checksum is taken of.
//!
//! ```
//! use struthio::save::json::Json;
//!
//! let best = Json::read(r#"{"score": 4250, "round": 2}"#).unwrap();
//! assert_eq!(best.field("score").and_then(Json::number), Some(4250));
//! assert_eq!(best.canonical(), r#"{"round":2,"score":4250}"#);
//! ```
/// Longer text than this is not read. A saved run is four to six kilobytes.
const TEXT_LIMIT_BYTES: usize = 256 * 1024;
/// Lists and objects nested deeper than this are not read. A saved run nests
/// six deep.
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
        let mut reader = Reader { rest: text };
        let value = reader.value(DEPTH_LIMIT)?;
        reader.skip_space();
        if reader.rest.is_empty() { Ok(value) } else { Err(Flaw::Malformed) }
    }

    /// What stored text holds, which is nothing if it is missing or has a
    /// flaw.
    pub fn stored(text: Option<&str>) -> Json {
        text.and_then(|text| Json::read(text).ok()).unwrap_or(Json::Null)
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

    /// Whether this is a record that says it is of a format and version.
    pub fn is_of(&self, format: &str, version: i64) -> bool {
        self.field("format").and_then(Json::text) == Some(format)
            && self.field("version").and_then(Json::number) == Some(version)
    }

    fn write(&self, out: &mut String, order: Order) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(value) => out.push_str(&value.to_string()),
            Json::Number(value) => out.push_str(&value.to_string()),
            Json::Text(value) => write_text(out, value),
            Json::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    out.push_str(if i > 0 { "," } else { "" });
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
                    out.push_str(if i > 0 { "," } else { "" });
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
    for letter in text.chars() {
        match letter {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if control < ' ' => {
                out.push_str(&format!("\\u{:04x}", u32::from(control)))
            }
            plain => out.push(plain),
        }
    }
    out.push('"');
}

/// What is left to read of a text.
struct Reader<'a> {
    rest: &'a str,
}

impl<'a> Reader<'a> {
    /// One value, which may nest `depth` deep.
    fn value(&mut self, depth: usize) -> Result<Json, Flaw> {
        self.skip_space();
        match self.rest.chars().next().ok_or(Flaw::Malformed)? {
            'n' => self.expect("null").map(|()| Json::Null),
            't' => self.expect("true").map(|()| Json::Bool(true)),
            'f' => self.expect("false").map(|()| Json::Bool(false)),
            '"' => self.string().map(Json::Text),
            '-' | '0'..='9' => self.number().map(Json::Number),
            '[' | '{' if depth == 0 => Err(Flaw::TooDeep),
            '[' => self.list(depth - 1).map(Json::List),
            '{' => self.object(depth - 1).map(Json::Object),
            _ => Err(Flaw::Malformed),
        }
    }

    fn list(&mut self, depth: usize) -> Result<Vec<Json>, Flaw> {
        let mut items = Vec::new();
        self.expect("[")?;
        while self.another("]", items.is_empty())? {
            items.push(self.value(depth)?);
        }
        Ok(items)
    }

    fn object(&mut self, depth: usize) -> Result<Vec<(String, Json)>, Flaw> {
        let mut fields: Vec<(String, Json)> = Vec::new();
        self.expect("{")?;
        while self.another("}", fields.is_empty())? {
            let key = self.string()?;
            if fields.iter().any(|(name, _)| *name == key) {
                return Err(Flaw::Repeated);
            }
            self.skip_space();
            self.expect(":")?;
            fields.push((key, self.value(depth)?));
        }
        Ok(fields)
    }

    /// Steps to the next item of a list or an object, if `close` does not end
    /// it here. All but the first have a comma before them.
    fn another(&mut self, close: &str, first: bool) -> Result<bool, Flaw> {
        self.skip_space();
        if self.take(close) {
            return Ok(false);
        }
        if !first {
            self.expect(",")?;
            self.skip_space();
        }
        Ok(true)
    }

    fn number(&mut self) -> Result<i64, Flaw> {
        let negative = self.take("-");
        let digits = self.take_while(|letter| letter.is_ascii_digit());
        let padded = digits.len() > 1 && digits.starts_with('0');
        if digits.is_empty() || padded {
            return Err(Flaw::Malformed);
        }
        let number: i64 = digits.parse().map_err(|_| Flaw::NotWhole)?;
        let goes_on = self.rest.starts_with(['.', 'e', 'E']);
        let minus_zero = negative && number == 0;
        if goes_on || minus_zero || number > LARGEST_NUMBER {
            return Err(Flaw::NotWhole);
        }
        Ok(if negative { -number } else { number })
    }

    fn string(&mut self) -> Result<String, Flaw> {
        self.expect("\"")?;
        let mut out = String::new();
        loop {
            out += self
                .take_while(|letter| !matches!(letter, '"' | '\\' | '\0'..' '));
            if self.take("\"") {
                return Ok(out);
            }
            self.expect("\\")?;
            out.push(self.escape()?);
        }
    }

    /// The character an escape stands for, the backslash already read.
    fn escape(&mut self) -> Result<char, Flaw> {
        Ok(match self.next()? {
            mark @ ('"' | '\\' | '/') => mark,
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => self.escaped_character()?,
            _ => return Err(Flaw::Malformed),
        })
    }

    /// A `\u` escape, or the two that make a pair, the `\u` of the first
    /// already read.
    fn escaped_character(&mut self) -> Result<char, Flaw> {
        let mut units = vec![self.four_hex()?];
        if matches!(units[0], 0xD800..0xDC00) {
            self.expect("\\u")?;
            units.push(self.four_hex()?);
        }
        let letter = char::decode_utf16(units).next();
        letter.and_then(Result::ok).ok_or(Flaw::Malformed)
    }

    fn four_hex(&mut self) -> Result<u16, Flaw> {
        let mut code = 0;
        for _ in 0..4 {
            let digit = self.next()?.to_digit(16).ok_or(Flaw::Malformed)?;
            code = code << 4 | digit as u16;
        }
        Ok(code)
    }

    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\n', '\r']);
    }

    fn expect(&mut self, word: &str) -> Result<(), Flaw> {
        if self.take(word) { Ok(()) } else { Err(Flaw::Malformed) }
    }

    /// Steps over `word` if it is next.
    fn take(&mut self, word: &str) -> bool {
        let Some(after) = self.rest.strip_prefix(word) else { return false };
        self.rest = after;
        true
    }

    fn next(&mut self) -> Result<char, Flaw> {
        let mut letters = self.rest.chars();
        let next = letters.next().ok_or(Flaw::Malformed)?;
        self.rest = letters.as_str();
        Ok(next)
    }

    /// Steps over as many characters as are `wanted`, and gives them.
    fn take_while(&mut self, wanted: impl Fn(char) -> bool) -> &'a str {
        let end = self.rest.find(|letter| !wanted(letter));
        let (taken, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest;
        taken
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
