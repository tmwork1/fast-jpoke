//! 依存なしの最小 JSON (差分テスト用, DESIGN §5)。所有: P2-F。
//!
//! 出力は Python `json.dumps(obj, ensure_ascii=False[, sort_keys=True])` と同じ文字列
//! (区切り `", "` / `": "`、非 ASCII はそのまま)。入力はシナリオ JSON の読み込み用。

/// JSON 値。`Obj` は挿入順を保持する (Python dict と同じ)。
#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl From<&str> for J {
    fn from(s: &str) -> J {
        J::Str(s.to_string())
    }
}
impl From<String> for J {
    fn from(s: String) -> J {
        J::Str(s)
    }
}
impl From<bool> for J {
    fn from(b: bool) -> J {
        J::Bool(b)
    }
}
impl From<i64> for J {
    fn from(v: i64) -> J {
        J::Int(v)
    }
}
impl<T: Into<J>> From<Option<T>> for J {
    fn from(v: Option<T>) -> J {
        v.map_or(J::Null, Into::into)
    }
}

/// `J::Obj` を組み立てるヘルパ。
pub fn obj<const N: usize>(kv: [(&str, J); N]) -> J {
    J::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

impl J {
    /// Python `json.dumps(self, ensure_ascii=False, sort_keys=sort_keys)`。
    pub fn dump(&self, sort_keys: bool) -> String {
        let mut s = String::new();
        self.write(&mut s, sort_keys);
        s
    }

    fn write(&self, out: &mut String, sort_keys: bool) {
        match self {
            J::Null => out.push_str("null"),
            J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            J::Int(v) => out.push_str(&v.to_string()),
            J::Float(f) => write_float(out, *f),
            J::Str(s) => write_str(out, s),
            J::Arr(a) => {
                out.push('[');
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    v.write(out, sort_keys);
                }
                out.push(']');
            }
            J::Obj(kv) => {
                let mut items: Vec<&(String, J)> = kv.iter().collect();
                if sort_keys {
                    // Rust の str 比較 (UTF-8 バイト順) は Python の符号位置順と一致する。
                    items.sort_by(|a, b| a.0.cmp(&b.0));
                }
                out.push('{');
                for (i, (k, v)) in items.into_iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_str(out, k);
                    out.push_str(": ");
                    v.write(out, sort_keys);
                }
                out.push('}');
            }
        }
    }

    /// オブジェクトのキー参照。
    pub fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(kv) => kv.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            J::Int(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            J::Int(v) => Some(*v as f64),
            J::Float(f) => Some(*f),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            J::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&[J]> {
        match self {
            J::Arr(a) => Some(a),
            _ => None,
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, J::Null)
    }

    /// JSON 文字列を読む (シナリオ用。数値は整数か f64)。
    pub fn parse(s: &str) -> Result<J, String> {
        let mut p = Parser {
            s: s.as_bytes(),
            i: 0,
        };
        let v = p.value()?;
        p.ws();
        if p.i != p.s.len() {
            return Err(format!("JSON: 余分な文字 (位置 {})", p.i));
        }
        Ok(v)
    }
}

fn write_float(out: &mut String, f: f64) {
    if f.is_finite() && f == f.trunc() && f.abs() < 1e16 {
        out.push_str(&format!("{f:.1}"));
    } else {
        out.push_str(&format!("{f}"));
    }
}

fn write_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("JSON: {msg} (位置 {})", self.i))
    }
    fn eat(&mut self, lit: &str) -> Result<(), String> {
        if self.s[self.i..].starts_with(lit.as_bytes()) {
            self.i += lit.len();
            Ok(())
        } else {
            self.err(&format!("{lit} を期待"))
        }
    }
    fn value(&mut self) -> Result<J, String> {
        self.ws();
        match self.s.get(self.i) {
            None => self.err("値が無い"),
            Some(b'n') => self.eat("null").map(|_| J::Null),
            Some(b't') => self.eat("true").map(|_| J::Bool(true)),
            Some(b'f') => self.eat("false").map(|_| J::Bool(false)),
            Some(b'"') => self.string().map(J::Str),
            Some(b'[') => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(J::Arr(a));
                }
                loop {
                    a.push(self.value()?);
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(J::Arr(a));
                        }
                        _ => return self.err(", か ] を期待"),
                    }
                }
            }
            Some(b'{') => {
                self.i += 1;
                let mut kv = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(J::Obj(kv));
                }
                loop {
                    self.ws();
                    if self.s.get(self.i) != Some(&b'"') {
                        return self.err("キー文字列を期待");
                    }
                    let k = self.string()?;
                    self.ws();
                    self.eat(":")?;
                    let v = self.value()?;
                    kv.push((k, v));
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(J::Obj(kv));
                        }
                        _ => return self.err(", か } を期待"),
                    }
                }
            }
            Some(_) => self.number(),
        }
    }
    fn number(&mut self) -> Result<J, String> {
        let start = self.i;
        while self.i < self.s.len()
            && matches!(
                self.s[self.i],
                b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
            )
        {
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.s[start..self.i]).unwrap();
        if let Ok(v) = t.parse::<i64>() {
            return Ok(J::Int(v));
        }
        match t.parse::<f64>() {
            Ok(f) => Ok(J::Float(f)),
            Err(_) => self.err("数値が不正"),
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let t = self.s.get(self.i..self.i + 4).ok_or("JSON: \\u が短い")?;
        let v = u32::from_str_radix(std::str::from_utf8(t).map_err(|e| e.to_string())?, 16)
            .map_err(|e| e.to_string())?;
        self.i += 4;
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; // "
        let mut out = String::new();
        loop {
            let start = self.i;
            while self.i < self.s.len() && self.s[self.i] != b'"' && self.s[self.i] != b'\\' {
                self.i += 1;
            }
            out.push_str(std::str::from_utf8(&self.s[start..self.i]).map_err(|e| e.to_string())?);
            match self.s.get(self.i) {
                None => return self.err("文字列が閉じていない"),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(_) => {
                    self.i += 1;
                    let c = *self.s.get(self.i).ok_or("JSON: エスケープが途切れた")?;
                    self.i += 1;
                    match c {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0c}'),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp) {
                                self.eat("\\u")?;
                                let lo = self.hex4()?;
                                cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                            }
                            out.push(char::from_u32(cp).ok_or("JSON: 不正な \\u")?);
                        }
                        _ => return self.err("不正なエスケープ"),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_matches_python_style() {
        let v = obj([
            ("b", J::Int(1)),
            ("a", "ピカ\"\n".into()),
            ("c", J::Arr(vec![J::Null, J::Bool(true)])),
            ("d", J::Obj(vec![])),
            ("e", J::Float(0.5)),
            ("f", J::Float(1.0)),
        ]);
        // python: json.dumps({...}, ensure_ascii=False)
        assert_eq!(
            v.dump(false),
            r#"{"b": 1, "a": "ピカ\"\n", "c": [null, true], "d": {}, "e": 0.5, "f": 1.0}"#
        );
        assert_eq!(
            v.dump(true),
            r#"{"a": "ピカ\"\n", "b": 1, "c": [null, true], "d": {}, "e": 0.5, "f": 1.0}"#
        );
        // 日本語キーの並び (符号位置順)
        let w = obj([("ぼ", J::Int(1)), ("あ", J::Int(2)), ("z", J::Int(3))]);
        assert_eq!(w.dump(true), r#"{"z": 3, "あ": 2, "ぼ": 1}"#);
    }

    #[test]
    fn parse_roundtrip() {
        let s = r#" {"seed": 3, "x": [1, -2.5, "aあ\"", null, true, {}], "y": {"k": false}} "#;
        let v = J::parse(s).unwrap();
        assert_eq!(v.get("seed").unwrap().as_i64(), Some(3));
        let x = v.get("x").unwrap().as_arr().unwrap();
        assert_eq!(x[1].as_f64(), Some(-2.5));
        assert_eq!(x[2].as_str(), Some("aあ\""));
        assert_eq!(J::parse(&v.dump(false)).unwrap(), v);
        assert!(J::parse("[1,").is_err());
        assert!(J::parse("{} x").is_err());
    }
}
