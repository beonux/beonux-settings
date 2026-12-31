//! Read the JSON that niri answers with, and write text for its requests.

use std::fmt::{self, Write as _};

/// The deepest nesting accepted, so that an answer cannot use up the stack.
const MAX_DEPTH: usize = 64;

/// A JSON value. An object keeps its entries in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// `null`
    Null,
    /// `true` or `false`
    Bool(bool),
    /// A number
    Number(f64),
    /// A text
    Text(String),
    /// A list
    List(Vec<Value>),
    /// An object
    Object(Vec<(String, Value)>),
}

impl Value {
    /// The entry of an object, or nothing.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The text, if it is one.
    pub fn text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The number, if it is one.
    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Number(number) => Some(*number),
            _ => None,
        }
    }

    /// The items of a list; nothing else has any.
    pub fn items(&self) -> &[Value] {
        match self {
            Value::List(items) => items,
            _ => &[],
        }
    }
}

/// Written as JSON, so that it reads back the same.
impl fmt::Display for Value {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => to.write_str("null"),
            Value::Bool(truth) => write!(to, "{truth}"),
            Value::Number(number) => write!(to, "{number}"),
            Value::Text(text) => to.write_str(&quote(text)),
            Value::List(items) => {
                let items: Vec<_> = items.iter().map(Value::to_string).collect();
                write!(to, "[{}]", items.join(","))
            }
            Value::Object(entries) => {
                let one = |(key, value): &(String, Value)| format!("{}:{value}", quote(key));
                let entries: Vec<_> = entries.iter().map(one).collect();
                write!(to, "{{{}}}", entries.join(","))
            }
        }
    }
}

/// Write a text as JSON, with its quotes.
pub fn quote(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Read one JSON value. The error names the place.
pub fn parse(text: &str) -> Result<Value, String> {
    let mut reader = Reader { text, at: 0 };
    let value = reader.value(0)?;
    reader.blanks();
    if reader.at == text.len() {
        Ok(value)
    } else {
        Err(reader.error())
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn error(&self) -> String {
        format!("this is not JSON at byte {}", self.at)
    }

    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn blanks(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    /// Step over `mark` if it is next, after any blanks.
    fn take(&mut self, mark: &str) -> bool {
        self.blanks();
        let found = self.rest().starts_with(mark);
        if found {
            self.at += mark.len();
        }
        found
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err(self.error());
        }
        for (mark, value) in [
            ("null", Value::Null),
            ("true", Value::Bool(true)),
            ("false", Value::Bool(false)),
        ] {
            if self.take(mark) {
                return Ok(value);
            }
        }
        if self.take("[") {
            self.list(depth)
        } else if self.take("{") {
            self.object(depth)
        } else if self.take("\"") {
            self.string().map(Value::Text)
        } else {
            self.number()
        }
    }

    fn list(&mut self, depth: usize) -> Result<Value, String> {
        let mut items = Vec::new();
        if self.take("]") {
            return Ok(Value::List(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            if self.take("]") {
                return Ok(Value::List(items));
            }
            if !self.take(",") {
                return Err(self.error());
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, String> {
        let mut entries = Vec::new();
        if self.take("}") {
            return Ok(Value::Object(entries));
        }
        loop {
            if !self.take("\"") {
                return Err(self.error());
            }
            let key = self.string()?;
            if !self.take(":") {
                return Err(self.error());
            }
            entries.push((key, self.value(depth + 1)?));
            if self.take("}") {
                return Ok(Value::Object(entries));
            }
            if !self.take(",") {
                return Err(self.error());
            }
        }
    }

    fn number(&mut self) -> Result<Value, String> {
        let rest = self.rest();
        let end = rest
            .find(|c: char| !c.is_ascii_digit() && !"+-.eE".contains(c))
            .unwrap_or(rest.len());
        let number = crate::kdl::finite(&rest[..end]).ok_or_else(|| self.error())?;
        self.at += end;
        Ok(Value::Number(number))
    }

    fn string(&mut self) -> Result<String, String> {
        let mut out = String::new();
        loop {
            let c = self.next()?;
            match c {
                '"' => return Ok(out),
                '\\' => out.push(self.escape()?),
                c if c.is_control() => return Err(self.error()),
                c => out.push(c),
            }
        }
    }

    fn next(&mut self) -> Result<char, String> {
        let c = self.rest().chars().next().ok_or_else(|| self.error())?;
        self.at += c.len_utf8();
        Ok(c)
    }

    fn escape(&mut self) -> Result<char, String> {
        match self.next()? {
            'n' => Ok('\n'),
            'r' => Ok('\r'),
            't' => Ok('\t'),
            'b' => Ok('\u{8}'),
            'f' => Ok('\u{c}'),
            c @ ('"' | '\\' | '/') => Ok(c),
            'u' => self.unicode(),
            _ => Err(self.error()),
        }
    }

    /// `\uXXXX`, or two of them for a character beyond the first 65,536.
    fn unicode(&mut self) -> Result<char, String> {
        let first = self.hex()?;
        if !(0xD800..0xDC00).contains(&first) {
            return self.char(first);
        }
        if !self.rest().starts_with("\\u") {
            return Err(self.error());
        }
        self.at += 2;
        let second = self.hex()?;
        if !(0xDC00..0xE000).contains(&second) {
            return Err(self.error());
        }
        self.char(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00))
    }

    fn char(&self, code: u32) -> Result<char, String> {
        char::from_u32(code).ok_or_else(|| self.error())
    }

    fn hex(&mut self) -> Result<u32, String> {
        let digits = self.rest().get(..4).unwrap_or("?");
        let code = digits
            .chars()
            .try_fold(0, |code, digit| Some(code * 16 + digit.to_digit(16)?));
        let code = code.ok_or_else(|| self.error())?;
        self.at += 4;
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_kind_of_value() {
        let value = parse(r#" {"a":[1,-2.5e1,true,false,null],"b":{},"c":[],"d":"x"} "#).unwrap();
        let list = value.get("a").unwrap().items();
        assert_eq!(list[1].number(), Some(-25.0));
        assert_eq!(list[2], Value::Bool(true));
        assert_eq!(list[4], Value::Null);
        assert_eq!(value.get("d").unwrap().text(), Some("x"));
        assert_eq!(value.get("missing"), None);
        assert_eq!(Value::Null.get("a"), None);
        assert_eq!(Value::Null.text(), None);
        assert_eq!(Value::Null.number(), None);
        assert!(Value::Null.items().is_empty());
    }

    #[test]
    fn refuses_what_is_not_json() {
        for text in [
            "",
            "[",
            "[1",
            "[1 2]",
            "{",
            "{1}",
            "{\"a\"}",
            "{\"a\":1 2}",
            "\"",
            "\"\\q\"",
            "\"\\u12\"",
            "\"\\ud800\"",
            "\"\\ud800\\u0041\"",
            "\"\\udc00\"",
            "\"\\u+123\"",
            "\"\n\"",
            "1 2",
            "-",
            "1e999",
            "nan",
        ] {
            assert!(parse(text).is_err(), "{text:?}");
        }
        assert!(parse(&"[".repeat(100_000)).is_err());
    }

    #[test]
    fn a_value_reads_back_the_same() {
        let text = r#"{"a":[1,-25,0.5,true,false,null],"b":{},"c":[],"\"d\\":"x"}"#;
        let value = parse(text).unwrap();
        assert_eq!(value.to_string(), text);
        assert_eq!(parse(&value.to_string()), Ok(value));
    }

    #[test]
    fn a_text_reads_back_the_same() {
        let text = "a \"b\" \\ \n \u{1} é 😀 /";
        assert_eq!(parse(&quote(text)).unwrap().text(), Some(text));
        assert_eq!(
            parse(r#""\ud83d\ude00\b\f\n\r\t\/""#).unwrap().text(),
            Some("😀\u{8}\u{c}\n\r\t/")
        );
    }
}
