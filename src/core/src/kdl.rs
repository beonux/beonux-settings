//! Read and write the part of KDL that niri files use.

use std::fmt::Write as _;

/// The deepest nesting accepted, so that a hostile file cannot use up the stack.
const MAX_DEPTH: usize = 32;

/// One entry of a KDL file: `name arguments key=value { children }`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    /// The first word of the entry.
    pub name: String,
    /// The values after the name, without quotes.
    pub args: Vec<String>,
    /// The `key=value` pairs.
    pub props: Vec<(String, String)>,
    /// The entries between the braces.
    pub children: Vec<Node>,
}

impl Node {
    /// Make an entry with a name and values.
    pub fn new(name: &str, args: &[&str]) -> Self {
        Self {
            name: name.to_owned(),
            args: args.iter().map(|&a| a.to_owned()).collect(),
            ..Self::default()
        }
    }

    /// Make an entry that holds other entries.
    pub fn with(name: &str, args: &[&str], children: Vec<Node>) -> Self {
        Self {
            children,
            ..Self::new(name, args)
        }
    }

    /// The last child with this name; niri also lets the last one win.
    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().rev().find(|c| c.name == name)
    }

    /// The first value of a child.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.child(name)?.args.first().map(String::as_str)
    }

    /// The first value of a child, as a finite number.
    pub fn number(&self, name: &str) -> Option<f64> {
        finite(self.value(name)?)
    }

    /// The value of a `key=value` pair.
    pub fn prop(&self, key: &str) -> Option<&str> {
        let found = self.props.iter().rev().find(|(k, _)| k == key);
        found.map(|(_, v)| v.as_str())
    }
}

/// Read a number, refusing infinity and "not a number".
pub fn finite(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Read a file. The error names the line.
pub fn parse(text: &str) -> Result<Vec<Node>, String> {
    let mut reader = Reader {
        chars: text.chars().collect(),
        at: 0,
    };
    let nodes = reader.nodes(0)?;
    match reader.peek() {
        None => Ok(nodes),
        Some(_) => Err(reader.error("a closing brace without an opening one")),
    }
}

/// Write entries in the layout niri's own files use.
pub fn render(nodes: &[Node]) -> String {
    let mut out = String::new();
    write_nodes(&mut out, nodes, 0);
    out
}

fn write_nodes(out: &mut String, nodes: &[Node], depth: usize) {
    for node in nodes {
        let pad = "    ".repeat(depth);
        let _ = write!(out, "{pad}{}", word(&node.name));
        for arg in &node.args {
            let _ = write!(out, " {}", quote(arg));
        }
        for (key, value) in &node.props {
            let _ = write!(out, " {}={}", word(key), quote(value));
        }
        if !node.children.is_empty() {
            out.push_str(" {\n");
            write_nodes(out, &node.children, depth + 1);
            let _ = write!(out, "{pad}}}");
        }
        out.push('\n');
    }
}

/// Numbers, truth values and null stay bare; everything else is quoted.
fn quote(value: &str) -> String {
    let plain_number = finite(value).is_some()
        && value.starts_with(|c: char| c.is_ascii_digit() || c == '-')
        && value.ends_with(|c: char| c.is_ascii_digit());
    if plain_number || ["true", "false", "null"].contains(&value) {
        return value.to_owned();
    }
    quoted(value)
}

/// A name stays bare unless it holds something other than letters, digits, `-` and `_`.
fn word(name: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if !name.is_empty() && name.chars().all(plain) {
        name.to_owned()
    } else {
        quoted(name)
    }
}

fn quoted(value: &str) -> String {
    let mut out = String::from('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Whether a sign only keeps others apart; with `lines`, also a line end and a semicolon.
fn is_blank(c: char, lines: bool) -> bool {
    match c {
        '\n' | ';' => lines,
        _ => c.is_whitespace() || c == '\u{feff}',
    }
}

struct Reader {
    chars: Vec<char>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn starts(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(i, c)| self.chars.get(self.at + i) == Some(&c))
    }

    fn error(&self, what: &str) -> String {
        let end = self.at.min(self.chars.len());
        let line = 1 + self.chars[..end].iter().filter(|&&c| c == '\n').count();
        format!("line {line}: {what}")
    }

    /// Skip blanks and comments; with `lines`, also line ends and semicolons.
    fn skip(&mut self, lines: bool) -> Result<(), String> {
        while let Some(c) = self.peek() {
            if self.starts("//") {
                self.line_comment();
            } else if self.starts("/*") {
                self.block_comment()?;
            } else if c == '\\' && !lines {
                self.continued_line()?;
            } else if is_blank(c, lines) {
                self.at += 1;
            } else {
                break;
            }
        }
        Ok(())
    }

    fn line_comment(&mut self) {
        while self.peek().is_some_and(|c| c != '\n') {
            self.at += 1;
        }
    }

    fn block_comment(&mut self) -> Result<(), String> {
        let mut open = 0_usize;
        while self.at < self.chars.len() {
            if self.starts("/*") {
                open += 1;
                self.at += 2;
            } else if self.starts("*/") {
                open -= 1;
                self.at += 2;
                if open == 0 {
                    return Ok(());
                }
            } else {
                self.at += 1;
            }
        }
        Err(self.error("a comment is not closed"))
    }

    fn continued_line(&mut self) -> Result<(), String> {
        self.at += 1;
        while self.peek().is_some_and(|c| c.is_whitespace() && c != '\n') {
            self.at += 1;
        }
        if self.peek() != Some('\n') {
            return Err(self.error("a backslash must end the line"));
        }
        self.at += 1;
        Ok(())
    }

    fn nodes(&mut self, depth: usize) -> Result<Vec<Node>, String> {
        if depth > MAX_DEPTH {
            return Err(self.error("too many levels"));
        }
        let mut out = Vec::new();
        loop {
            self.skip(true)?;
            match self.peek() {
                None | Some('}') => return Ok(out),
                Some(_) => {
                    let dropped = self.slashdash()?;
                    let node = self.node(depth)?;
                    if !dropped {
                        out.push(node);
                    }
                }
            }
        }
    }

    /// `/-` turns off the entry after it.
    fn slashdash(&mut self) -> Result<bool, String> {
        let found = self.starts("/-");
        if found {
            self.at += 2;
            self.skip(true)?;
        }
        Ok(found)
    }

    fn node(&mut self, depth: usize) -> Result<Node, String> {
        let mut node = Node {
            name: self.value()?,
            ..Node::default()
        };
        loop {
            self.skip(false)?;
            let dropped = self.slashdash()?;
            match self.peek() {
                None | Some('\n' | ';' | '}') => return Ok(node),
                Some('{') => self.children(&mut node, depth, dropped)?,
                Some(_) => self.argument(&mut node, dropped)?,
            }
        }
    }

    fn children(&mut self, node: &mut Node, depth: usize, dropped: bool) -> Result<(), String> {
        self.at += 1;
        let children = self.nodes(depth + 1)?;
        if self.peek() != Some('}') {
            return Err(self.error("a brace is not closed"));
        }
        self.at += 1;
        if !dropped {
            node.children = children;
        }
        Ok(())
    }

    fn argument(&mut self, node: &mut Node, dropped: bool) -> Result<(), String> {
        let value = self.value()?;
        if self.peek() == Some('=') {
            self.at += 1;
            let of_key = self.value()?;
            if !dropped {
                node.props.push((value, of_key));
            }
        } else if !dropped {
            node.args.push(value);
        }
        Ok(())
    }

    fn value(&mut self) -> Result<String, String> {
        if self.peek() == Some('"') {
            self.at += 1;
            return self.quoted();
        }
        let hashes = self.raw_hashes();
        if let Some(count) = hashes {
            return self.raw(count);
        }
        let start = self.at;
        while self
            .peek()
            .is_some_and(|c| !c.is_whitespace() && !"{}\"=;\\".contains(c))
        {
            self.at += 1;
        }
        if start == self.at {
            return Err(self.error("a name or a value is missing"));
        }
        Ok(self.chars[start..self.at].iter().collect())
    }

    /// How many `#` a raw string opens with, if one starts here.
    fn raw_hashes(&self) -> Option<usize> {
        if self.peek() != Some('r') {
            return None;
        }
        let rest = &self.chars[self.at + 1..];
        let count = rest.iter().take_while(|&&c| c == '#').count();
        (rest.get(count) == Some(&'"')).then_some(count)
    }

    fn raw(&mut self, hashes: usize) -> Result<String, String> {
        self.at += hashes + 2;
        let end = format!("\"{}", "#".repeat(hashes));
        let start = self.at;
        while self.at < self.chars.len() {
            if self.starts(&end) {
                let text = self.chars[start..self.at].iter().collect();
                self.at += end.len();
                return Ok(text);
            }
            self.at += 1;
        }
        Err(self.error("a text is not closed"))
    }

    fn quoted(&mut self) -> Result<String, String> {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            self.at += 1;
            match c {
                '"' => return Ok(out),
                '\\' => out.push(self.escape()?),
                c => out.push(c),
            }
        }
        Err(self.error("a text is not closed"))
    }

    fn escape(&mut self) -> Result<char, String> {
        let c = self.peek();
        self.at += 1;
        match c {
            Some('n') => Ok('\n'),
            Some('r') => Ok('\r'),
            Some('t') => Ok('\t'),
            Some('b') => Ok('\u{8}'),
            Some('f') => Ok('\u{c}'),
            Some(c @ ('"' | '\\' | '/')) => Ok(c),
            Some('u') => self.unicode(),
            _ => Err(self.error("an unknown escape")),
        }
    }

    fn unicode(&mut self) -> Result<char, String> {
        let rest = &self.chars[self.at.min(self.chars.len())..];
        let end = rest.iter().take(8).position(|&c| c == '}');
        let found = end.filter(|_| rest.first() == Some(&'{')).and_then(|end| {
            let hex: String = rest[1..end].iter().collect();
            let code = u32::from_str_radix(&hex, 16).ok()?;
            Some((end, char::from_u32(code)?))
        });
        let (end, c) = found.ok_or_else(|| self.error("an unknown escape"))?;
        self.at += end + 1;
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_niri_files_use() {
        let text = r##"
// a comment
/* another /* inside */ one */
layout { gaps 12; default-column-width { proportion 0.5; }
}
/-output "old" { scale 2; }
window-rule { match app-id=r#"^kitty\.x$"# title="a \"b\" \u{e9}" ; opacity 0.88 }
include optional=true "beonux/windows.kdl" // end
long 1 \
  2
off
"##;
        let nodes = parse(text).unwrap();
        let names: Vec<_> = nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["layout", "window-rule", "include", "long", "off"]);
        assert_eq!(nodes[0].number("gaps"), Some(12.0));
        let width = nodes[0].child("default-column-width").unwrap();
        assert_eq!(width.number("proportion"), Some(0.5));
        let rule = nodes[1].child("match").unwrap();
        assert_eq!(rule.prop("app-id"), Some(r"^kitty\.x$"));
        assert_eq!(rule.prop("title"), Some("a \"b\" é"));
        assert_eq!(nodes[2].args, ["beonux/windows.kdl"]);
        assert_eq!(nodes[3].args, ["1", "2"]);
    }

    #[test]
    fn dropped_values_and_blocks_stay_out() {
        let nodes = parse("a 1 /-2 /-k=3 /-{ b; }").unwrap();
        assert_eq!(nodes, [Node::new("a", &["1"])]);
    }

    #[test]
    fn errors_name_the_line() {
        for (text, line) in [
            ("a {\n b\n", "line 3"),
            ("a\n}", "line 2"),
            ("a \"b", "line 1"),
            ("a r#\"b\"", "line 1"),
            ("/* a", "line 1"),
            ("a \"\\q\"", "line 1"),
            ("a \"\\u{110000}\"", "line 1"),
            ("a \"\\u", "line 1"),
            ("a \"\\", "line 1"),
            ("a \\ b", "line 1"),
            ("a =b", "line 1"),
        ] {
            let error = parse(text).unwrap_err();
            assert!(error.starts_with(line), "{text:?}: {error}");
        }
    }

    #[test]
    fn refuses_a_file_that_nests_without_end() {
        assert!(parse(&"a {".repeat(100_000)).is_err());
    }

    #[test]
    fn what_is_written_reads_back_the_same() {
        let odd = [
            "1",
            "-0.5",
            "1e5",
            "nan",
            "inf",
            "true",
            "",
            "a b",
            "\"\\\n\r\t\u{1}é",
            "+1",
            "1.",
        ];
        let mut node = Node::with("n", &odd, vec![Node::new("child", &["x"])]);
        node.props.push(("k".into(), "v w".into()));
        let nodes = vec![node, Node::new("off", &[])];
        assert_eq!(parse(&render(&nodes)).unwrap(), nodes);
    }

    #[test]
    fn numbers_must_be_finite() {
        assert_eq!(finite("1.5"), Some(1.5));
        assert_eq!(finite("inf"), None);
        assert_eq!(finite("NaN"), None);
        assert_eq!(finite("x"), None);
    }
}
