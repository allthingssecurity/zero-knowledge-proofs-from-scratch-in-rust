//! Just enough JSON to read and write the three files snarkjs exchanges
//! for a Groth16 proof (proof.json, public.json, verification_key.json):
//! objects, lists, text in quotes, numbers, true, false and null. snarkjs
//! writes every big number as text in quotes ("35"), so no number here
//! ever needs more than its digits. No serde: mum depends on veil alone.

/// One JSON value. Numbers keep their digits as written.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    List(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    /// The value under `key` in an object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(kv) => kv.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn list(&self) -> Option<&[Json]> {
        match self {
            Json::List(v) => Some(v),
            _ => None,
        }
    }

    /// Text in quotes, or a bare number: snarkjs writes both kinds.
    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Str(s) | Json::Num(s) => Some(s),
            _ => None,
        }
    }

    /// Written out, with two spaces per level as snarkjs writes it, so
    /// that the files read the same whoever made them.
    pub fn write(&self) -> String {
        let mut out = String::new();
        self.write_at(&mut out, 0);
        out.push('\n');
        out
    }

    fn write_at(&self, out: &mut String, level: usize) {
        let pad = |n: usize| " ".repeat(2 * n);
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(s) => out.push_str(s),
            Json::Str(s) => out.push_str(&format!("\"{s}\"")),
            Json::List(v) if v.is_empty() => out.push_str("[]"),
            Json::List(v) => {
                out.push_str("[\n");
                for (i, x) in v.iter().enumerate() {
                    out.push_str(&pad(level + 1));
                    x.write_at(out, level + 1);
                    out.push_str(if i + 1 < v.len() { ",\n" } else { "\n" });
                }
                out.push_str(&pad(level));
                out.push(']');
            }
            Json::Obj(kv) => {
                out.push_str("{\n");
                for (i, (k, x)) in kv.iter().enumerate() {
                    out.push_str(&format!("{}\"{k}\": ", pad(level + 1)));
                    x.write_at(out, level + 1);
                    out.push_str(if i + 1 < kv.len() { ",\n" } else { "\n" });
                }
                out.push_str(&pad(level));
                out.push('}');
            }
        }
    }
}

/// Read a JSON text. The error says what was expected and where.
pub fn parse(text: &str) -> Result<Json, String> {
    let mut r = Reader {
        b: text.as_bytes(),
        at: 0,
    };
    let v = r.value()?;
    r.space();
    if r.at != r.b.len() {
        return Err(r.err("the end of the text"));
    }
    Ok(v)
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn err(&self, want: &str) -> String {
        format!("JSON: expected {want} at byte {}", self.at)
    }

    fn space(&mut self) {
        while self.at < self.b.len() && self.b[self.at].is_ascii_whitespace() {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.space();
        if self.b.get(self.at) == Some(&c) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn word(&mut self, w: &str, v: Json) -> Result<Json, String> {
        if self.b[self.at..].starts_with(w.as_bytes()) {
            self.at += w.len();
            Ok(v)
        } else {
            Err(self.err(w))
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.b.get(self.at) {
            Some(b'{') => self.object(),
            Some(b'[') => self.list(),
            Some(b'"') => self.string().map(Json::Str),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            Some(c) if *c == b'-' || c.is_ascii_digit() => {
                let start = self.at;
                while self.at < self.b.len()
                    && (self.b[self.at].is_ascii_digit()
                        || b"-+.eE".contains(&self.b[self.at]))
                {
                    self.at += 1;
                }
                let s = std::str::from_utf8(&self.b[start..self.at])
                    .map_err(|_| self.err("a number"))?;
                Ok(Json::Num(s.to_string()))
            }
            _ => Err(self.err("a value")),
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1; // the opening quote
        let start = self.at;
        while self.at < self.b.len() && self.b[self.at] != b'"' {
            if self.b[self.at] == b'\\' {
                return Err(self.err("text without escapes"));
            }
            self.at += 1;
        }
        if self.at >= self.b.len() {
            return Err(self.err("a closing quote"));
        }
        let s = std::str::from_utf8(&self.b[start..self.at])
            .map_err(|_| self.err("UTF-8 text"))?;
        self.at += 1;
        Ok(s.to_string())
    }

    fn list(&mut self) -> Result<Json, String> {
        self.at += 1;
        let mut v = Vec::new();
        if self.eat(b']') {
            return Ok(Json::List(v));
        }
        loop {
            v.push(self.value()?);
            if self.eat(b']') {
                return Ok(Json::List(v));
            }
            if !self.eat(b',') {
                return Err(self.err("',' or ']'"));
            }
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.at += 1;
        let mut kv = Vec::new();
        if self.eat(b'}') {
            return Ok(Json::Obj(kv));
        }
        loop {
            self.space();
            if self.b.get(self.at) != Some(&b'"') {
                return Err(self.err("a key in quotes"));
            }
            let k = self.string()?;
            if !self.eat(b':') {
                return Err(self.err("':'"));
            }
            kv.push((k, self.value()?));
            if self.eat(b'}') {
                return Ok(Json::Obj(kv));
            }
            if !self.eat(b',') {
                return Err(self.err("',' or '}'"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        let text = r#"{"pi_a": ["1", "2", "1"], "n": 3, "ok": true,
                       "e": [], "x": null}"#;
        let v = parse(text).unwrap();
        assert_eq!(v.get("pi_a").unwrap().list().unwrap()[1].text(), Some("2"));
        assert_eq!(v.get("n").unwrap().text(), Some("3"));
        assert_eq!(parse(&v.write()).unwrap(), v);
    }

    #[test]
    fn says_where_it_stopped() {
        let e = parse(r#"{"a": [1, 2}"#).unwrap_err();
        assert_eq!(e, "JSON: expected ',' or ']' at byte 11");
    }
}
