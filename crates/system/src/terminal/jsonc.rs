//! Small edits to JSON with comments that leave everything else as it is.
use serde_json::Value;
use std::ops::Range;

const MAX_DEPTH: u32 = 64;

#[derive(Debug, Clone)]
pub struct Node {
    /// Where the value stands in the text.
    pub span: Range<usize>,
    pub kind: Kind,
}

#[derive(Debug, Clone)]
pub enum Kind {
    Object(Vec<Member>),
    Array(Vec<Node>),
    Other(Value),
}

#[derive(Debug, Clone)]
pub struct Member {
    pub key: String,
    start: usize,
    pub node: Node,
}

impl Node {
    /// `None` when the text is not JSON, even allowing comments and commas at
    /// the end of a list.
    pub fn parse(text: &str) -> Option<Self> {
        let mut p = Parser { text, at: if text.starts_with('\u{feff}') { 3 } else { 0 } };
        let node = p.value(0)?;
        p.skip()?;
        (p.at == text.len()).then_some(node)
    }

    pub fn get(&self, key: &str) -> Option<&Node> {
        let Kind::Object(members) = &self.kind else { return None };
        // The last one wins when a key is there twice.
        members.iter().rev().find(|m| m.key == key).map(|m| &m.node)
    }
    pub fn at(&self, path: &[&str]) -> Option<&Node> {
        path.iter().try_fold(self, |node, key| node.get(key))
    }
    pub fn items(&self) -> &[Node] {
        if let Kind::Array(items) = &self.kind { items } else { &[] }
    }
    pub fn is_object(&self) -> bool {
        matches!(self.kind, Kind::Object(_))
    }
    pub fn is_empty(&self) -> bool {
        match &self.kind {
            Kind::Object(m) => m.is_empty(),
            Kind::Array(i) => i.is_empty(),
            Kind::Other(_) => false,
        }
    }
    pub fn value(&self) -> Value {
        match &self.kind {
            Kind::Object(members) => members.iter().map(|m| (m.key.clone(), m.node.value())).collect(),
            Kind::Array(items) => items.iter().map(Node::value).collect(),
            Kind::Other(v) => v.clone(),
        }
    }
}

/// Sets the value at `path`, adding objects on the way as needed.
pub fn set(text: &str, path: &[&str], raw: &str) -> Option<String> {
    let root = Node::parse(text)?;
    let mut node = &root;
    for (depth, key) in path.iter().enumerate() {
        match node.get(key) {
            Some(next) => node = next,
            None => {
                let nested = path[depth + 1..].iter().rev().fold(raw.to_string(), |inner, k| format!("{{ {}: {inner} }}", quote(k)));
                return insert_first(text, node, &format!("{}: {nested}", quote(key)));
            }
        }
    }
    Some(splice(text, node.span.clone(), raw))
}

/// Puts `raw` in front of the first member or item of `parent`. The front is
/// the one place where no comment can end up on the wrong line.
pub fn insert_first(text: &str, parent: &Node, raw: &str) -> Option<String> {
    let first = match &parent.kind {
        Kind::Object(members) => members.first().map(|m| m.start),
        Kind::Array(items) => items.first().map(|n| n.span.start),
        Kind::Other(_) => return None,
    };
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let inside = parent.span.start + 1;
    let outer = indent_at(text, parent.span.start);
    let new = match first {
        Some(first) if !text[inside..first].contains('\n') => format!(" {raw},"),
        Some(first) => {
            let indent = indent_at(text, first);
            format!("{newline}{indent}{},", reindent(raw, indent, newline))
        }
        None => {
            let indent = format!("{outer}    ");
            let close = if text[inside..parent.span.end - 1].contains('\n') { String::new() } else { format!("{newline}{outer}") };
            format!("{newline}{indent}{}{close}", reindent(raw, &indent, newline))
        }
    };
    Some(splice(text, inside..inside, &new))
}

/// Takes out the member at `path`; the exact opposite of adding it with `set`.
pub fn remove(text: &str, path: &[&str]) -> Option<String> {
    let root = Node::parse(text)?;
    let (last, parents) = path.split_last()?;
    let Kind::Object(members) = &root.at(parents)?.kind else { return None };
    let i = members.iter().rposition(|m| m.key == *last)?;
    let previous = i.checked_sub(1).map(|p| members[p].node.span.end);
    close_up(&cut(text, members[i].start..members[i].node.span.end, previous), parents)
}

/// Takes out one item of the array at `path`.
pub fn remove_item(text: &str, path: &[&str], index: usize) -> Option<String> {
    let root = Node::parse(text)?;
    let items = root.at(path)?.items();
    let previous = index.checked_sub(1).map(|p| items[p].span.end);
    close_up(&cut(text, items.get(index)?.span.clone(), previous), path)
}

/// Turns brackets with only white space left between them into `{}` or `[]`.
fn close_up(text: &str, path: &[&str]) -> Option<String> {
    let root = Node::parse(text)?;
    let node = root.at(path)?;
    let inside = node.span.start + 1..node.span.end - 1;
    let blank = node.is_empty() && text[inside.clone()].trim().is_empty();
    Some(if blank { splice(text, inside, "") } else { text.to_string() })
}

fn cut(text: &str, span: Range<usize>, previous_end: Option<usize>) -> String {
    let comma_after = |from: usize| {
        let mut p = Parser { text, at: from };
        p.skip()?;
        text[p.at..].starts_with(',').then_some(p.at)
    };
    let before = &text[..span.start];
    let blank = before.len() - before.trim_end_matches([' ', '\t']).len();
    let mut start = span.start - blank;
    if text[..start].ends_with("\r\n") {
        start -= 2;
    } else if text[..start].ends_with('\n') {
        start -= 1;
    }
    match (comma_after(span.end), previous_end.and_then(comma_after)) {
        (Some(comma), _) => format!("{}{}{}", &text[..start], &text[span.end..comma], &text[comma + 1..]),
        // The last one: the comma in front of it has to go as well.
        (None, Some(comma)) if comma < start => format!("{}{}{}", &text[..comma], &text[comma + 1..start], &text[span.end..]),
        _ => format!("{}{}", &text[..start.min(span.start)], &text[span.end..]),
    }
}

pub fn quote(s: &str) -> String {
    Value::from(s).to_string()
}

fn splice(text: &str, span: Range<usize>, new: &str) -> String {
    format!("{}{new}{}", &text[..span.start], &text[span.end..])
}

/// White space at the start of the line that holds `at`.
fn indent_at(text: &str, at: usize) -> &str {
    let line = &text[text[..at].rfind('\n').map_or(0, |i| i + 1)..];
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

fn reindent(raw: &str, indent: &str, newline: &str) -> String {
    raw.replace('\n', &format!("{newline}{indent}"))
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    /// Skips white space and comments; `None` for a comment without an end.
    fn skip(&mut self) -> Option<()> {
        loop {
            let rest = self.rest();
            let trimmed = rest.trim_start_matches([' ', '\t', '\r', '\n']);
            let blank = rest.len() - trimmed.len();
            let comment = if trimmed.starts_with("//") {
                trimmed.find('\n').unwrap_or(trimmed.len())
            } else if trimmed.starts_with("/*") {
                trimmed.find("*/")? + 2
            } else {
                0
            };
            self.at += blank + comment;
            if comment == 0 {
                return Some(());
            }
        }
    }

    fn take(&mut self, c: char) -> bool {
        let found = self.rest().starts_with(c);
        self.at += usize::from(found);
        found
    }

    fn value(&mut self, depth: u32) -> Option<Node> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.skip()?;
        let start = self.at;
        let kind = if self.take('{') {
            let mut members = vec![];
            while !self.end_of_list('}', members.is_empty())? {
                let start = self.at;
                let Value::String(key) = self.scalar()? else { return None };
                self.skip()?;
                if !self.take(':') {
                    return None;
                }
                members.push(Member { key, start, node: self.value(depth + 1)? });
            }
            Kind::Object(members)
        } else if self.take('[') {
            let mut items = vec![];
            while !self.end_of_list(']', items.is_empty())? {
                items.push(self.value(depth + 1)?);
            }
            Kind::Array(items)
        } else {
            Kind::Other(self.scalar()?)
        };
        Some(Node { span: start..self.at, kind })
    }

    /// Steps over the comma or closing bracket between two entries.
    fn end_of_list(&mut self, close: char, first: bool) -> Option<bool> {
        self.skip()?;
        if self.take(close) {
            return Some(true);
        }
        if first {
            return Some(false);
        }
        if !self.take(',') {
            return None;
        }
        self.skip()?;
        Some(self.take(close))
    }

    fn scalar(&mut self) -> Option<Value> {
        let rest = self.rest();
        let end = if rest.starts_with('"') {
            let mut escaped = false;
            1 + rest[1..].find(|c| {
                let end = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                end
            })? + 1
        } else {
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c))).unwrap_or(rest.len())
        };
        let value = serde_json::from_str(&rest[..end]).ok()?;
        self.at += end;
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "\u{feff}{\r\n    // my settings\r\n    \"a\": 1, // one\r\n    \"b\": {\r\n        \"c\": [1, 2,],\r\n    },\r\n    /* last */ \"d\": \"x // \\\" }\"\r\n}\r\n";

    #[test]
    fn adding_and_removing_is_exact() {
        for path in [&["new"][..], &["b", "new"], &["b", "e", "f"], &["g", "h", "i"]] {
            let changed = set(FILE, path, "{\n    \"deep\": true\n}").unwrap();
            let value = Node::parse(&changed).unwrap().at(path).unwrap().value();
            assert_eq!(value, serde_json::json!({ "deep": true }));
            assert!(changed.contains("// my settings\r\n    \"a\": 1, // one"));
            assert!(!changed.replace("\r\n", "").contains('\n'));
            let added = (1..=path.len()).find(|n| Node::parse(FILE).unwrap().at(&path[..*n]).is_none()).unwrap();
            assert_eq!(remove(&changed, &path[..added]).unwrap(), FILE, "{changed}");
        }
    }

    #[test]
    fn replacing_and_empty_containers() {
        assert_eq!(set("{\"a\": [ 1 ] /*x*/}", &["a"], "2").unwrap(), "{\"a\": 2 /*x*/}");
        assert_eq!(set("{}", &["a"], "2").unwrap(), "{\n    \"a\": 2\n}");
        assert_eq!(set("{ \"b\": 1 }", &["a"], "2").unwrap(), "{ \"a\": 2, \"b\": 1 }");
        assert_eq!(remove("{ \"a\": 2, \"b\": 1 }", &["a"]).unwrap(), "{ \"b\": 1 }");
        assert_eq!(remove("{ \"a\": 2, \"b\": 1 }", &["b"]).unwrap(), "{ \"a\": 2 }");
        assert_eq!(remove("{\n  \"a\": 2, // two\n  \"b\": 1\n}", &["b"]).unwrap(), "{\n  \"a\": 2 // two\n}");
        assert_eq!(remove("{\"a\": 2}", &["a"]).unwrap(), "{}");
        assert_eq!(remove_item("{\"a\": [1, 2, 3]}", &["a"], 1).unwrap(), "{\"a\": [1, 3]}");
    }

    #[test]
    fn broken_text_is_refused() {
        for bad in ["", "{", "{\"a\"}", "{\"a\": 1 \"b\": 2}", "[1,,2]", "{} x", "/* {}", "{\"a\": \"x}", "{é: 1}"] {
            assert!(Node::parse(bad).is_none(), "{bad}");
        }
        assert!(Node::parse(&"[".repeat(100_000)).is_none());
    }
}
