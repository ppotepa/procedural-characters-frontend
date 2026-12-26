//! A small JSON reader and writer, all that the settings need.

pub(super) enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
impl Json {
    pub(super) fn get(&self, key: &str) -> Option<&Json> {
        self.entries().iter().find(|e| e.0 == key).map(|e| &e.1)
    }
    pub(super) fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }
    pub(super) fn is_map(&self) -> bool {
        matches!(self, Json::Map(_))
    }
    /// What is not an object has no entries.
    pub(super) fn entries(&self) -> &[(String, Json)] {
        match self {
            Json::Map(m) => m,
            _ => &[],
        }
    }
    /// As JavaScript takes it in a condition.
    pub(super) fn truthy(&self) -> bool {
        match self {
            Json::Null | Json::Bool(false) => false,
            Json::Number(n) => *n != 0.0,
            Json::Text(t) => !t.is_empty(),
            _ => true,
        }
    }
    pub(super) fn number(&self, least: f64, most: f64) -> Option<f64> {
        match self {
            Json::Number(n) if (least..=most).contains(n) => Some(*n),
            _ => None,
        }
    }
    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Json::Text(t) => Some(t),
            _ => None,
        }
    }
}

/// Deeper than any settings go; a text that nests further is refused.
const DEEPEST: usize = 32;
struct Reader<'a> {
    rest: &'a str,
}
impl Reader<'_> {
    fn skip(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\n', '\r']);
    }
    fn eat(&mut self, what: &str) -> bool {
        self.skip();
        match self.rest.strip_prefix(what) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }
    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > DEEPEST {
            return None;
        }
        if self.eat("{") {
            self.map(depth)
        } else if self.eat("[") {
            self.list(depth)
        } else if self.eat("\"") {
            self.string().map(Json::Text)
        } else if self.eat("true") {
            Some(Json::Bool(true))
        } else if self.eat("false") {
            Some(Json::Bool(false))
        } else if self.eat("null") {
            Some(Json::Null)
        } else {
            self.number()
        }
    }
    fn map(&mut self, depth: usize) -> Option<Json> {
        let mut all: Vec<(String, Json)> = Vec::new();
        if self.eat("}") {
            return Some(Json::Map(all));
        }
        loop {
            if !self.eat("\"") {
                return None;
            }
            let key = self.string()?;
            if !self.eat(":") {
                return None;
            }
            let value = self.value(depth + 1)?;
            // a key said twice keeps its place and takes the later value
            match all.iter_mut().find(|e| e.0 == key) {
                Some(old) => old.1 = value,
                None => all.push((key, value)),
            }
            if self.eat("}") {
                return Some(Json::Map(all));
            }
            if !self.eat(",") {
                return None;
            }
        }
    }
    fn list(&mut self, depth: usize) -> Option<Json> {
        let mut all = Vec::new();
        if self.eat("]") {
            return Some(Json::List(all));
        }
        loop {
            all.push(self.value(depth + 1)?);
            if self.eat("]") {
                return Some(Json::List(all));
            }
            if !self.eat(",") {
                return None;
            }
        }
    }
    fn number(&mut self) -> Option<Json> {
        let end = self
            .rest
            .find(|c: char| !matches!(c, '0'..='9' | '-' | '+' | '.' | 'e' | 'E'))
            .unwrap_or(self.rest.len());
        let (word, rest) = self.rest.split_at(end);
        if !word.starts_with(|c: char| c == '-' || c.is_ascii_digit()) {
            return None;
        }
        self.rest = rest;
        word.parse().ok().map(Json::Number)
    }
    fn next_char(&mut self) -> Option<char> {
        let c = self.rest.chars().next()?;
        self.rest = &self.rest[c.len_utf8()..];
        Some(c)
    }
    fn unit(&mut self) -> Option<u16> {
        let digits = self.rest.get(..4)?;
        let unit = u16::from_str_radix(digits, 16).ok()?;
        self.rest = &self.rest[4..];
        Some(unit)
    }
    /// The rest of a string whose opening quote is read.
    fn string(&mut self) -> Option<String> {
        let mut out = String::new();
        loop {
            match self.next_char()? {
                '"' => return Some(out),
                '\\' => match self.next_char()? {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let mut units = vec![self.unit()?];
                        if (0xd800..0xdc00).contains(&units[0]) && self.rest.starts_with("\\u") {
                            self.rest = &self.rest[2..];
                            units.push(self.unit()?);
                        }
                        out.extend(
                            char::decode_utf16(units)
                                .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)),
                        );
                    }
                    c @ ('"' | '\\' | '/') => out.push(c),
                    _ => return None,
                },
                c if c < ' ' => return None,
                c => out.push(c),
            }
        }
    }
}
pub(super) fn parse(text: &str) -> Option<Json> {
    let mut reader = Reader { rest: text };
    let value = reader.value(0)?;
    reader.skip();
    reader.rest.is_empty().then_some(value)
}

fn quoted(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
}
fn line(depth: usize, out: &mut String) {
    out.push('\n');
    out.extend(std::iter::repeat_n("  ", depth));
}
pub(super) fn print(value: &Json, depth: usize, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        // adding zero takes the sign off a zero
        Json::Number(n) => out.push_str(&(n + 0.0).to_string()),
        Json::Text(t) => quoted(t, out),
        Json::List(all) if all.is_empty() => out.push_str("[]"),
        Json::Map(all) if all.is_empty() => out.push_str("{}"),
        Json::List(all) => {
            out.push('[');
            for (i, v) in all.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                line(depth + 1, out);
                print(v, depth + 1, out);
            }
            line(depth, out);
            out.push(']');
        }
        Json::Map(all) => {
            out.push('{');
            for (i, (key, v)) in all.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                line(depth + 1, out);
                quoted(key, out);
                out.push_str(": ");
                print(v, depth + 1, out);
            }
            line(depth, out);
            out.push('}');
        }
    }
}
