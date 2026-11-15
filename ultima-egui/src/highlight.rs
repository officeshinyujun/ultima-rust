//! CodeBlock 문법 색 — 가벼운 자체 토크나이저 (ts/tsx/js/json/rust/css/html/bash/python).
//!
//! 색: 주석 text/tertiary · 문자열 feedback/success · 숫자 · 상수 feedback/warning · 키워드 brand/fg ·
//! 함수 이름 feedback/info · 타입 · 일반 글자 text/primary · 기호 text/secondary.

/// 토큰 종류
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tok {
    Plain,
    Comment,
    Str,
    Number,
    Keyword,
    Function,
    Type,
    Punct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lang {
    Js,
    Json,
    Rust,
    Css,
    Html,
    Bash,
    Python,
}

impl Lang {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "ts" | "tsx" | "typescript" | "js" | "jsx" | "javascript" | "mjs" | "cjs" => Lang::Js,
            "json" | "jsonc" => Lang::Json,
            "rust" | "rs" => Lang::Rust,
            "css" | "scss" => Lang::Css,
            "html" | "xml" | "svg" | "vue" => Lang::Html,
            "bash" | "sh" | "shell" | "zsh" | "console" => Lang::Bash,
            "python" | "py" => Lang::Python,
            _ => return None,
        })
    }
    fn keywords(self) -> &'static [&'static str] {
        match self {
            Lang::Js => &[
                "abstract", "as", "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "declare", "default", "delete",
                "do", "else", "enum", "export", "extends", "finally", "for", "from", "function", "if", "implements", "import", "in", "instanceof",
                "interface", "keyof", "let", "namespace", "new", "of", "private", "protected", "public", "readonly", "return", "satisfies", "static",
                "super", "switch", "this", "throw", "try", "type", "typeof", "var", "void", "while", "with", "yield",
            ],
            Lang::Rust => &[
                "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "fn", "for", "if", "impl", "in", "let",
                "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "type", "unsafe",
                "use", "where", "while",
            ],
            Lang::Python => &[
                "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "finally", "for", "from",
                "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
            ],
            Lang::Bash => &[
                "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac", "in", "function", "return", "local", "export",
                "readonly", "declare", "select", "sudo",
            ],
            Lang::Json | Lang::Css | Lang::Html => &[],
        }
    }
    fn constants(self) -> &'static [&'static str] {
        match self {
            Lang::Js => &["true", "false", "null", "undefined", "NaN", "Infinity"],
            Lang::Rust => &["true", "false", "None", "Some", "Ok", "Err"],
            Lang::Python => &["True", "False", "None", "self"],
            Lang::Bash => &["true", "false"],
            Lang::Json => &["true", "false", "null"],
            Lang::Css | Lang::Html => &[],
        }
    }
    fn line_comment(self) -> Option<&'static str> {
        match self {
            Lang::Js | Lang::Rust => Some("//"),
            Lang::Bash | Lang::Python => Some("#"),
            _ => None,
        }
    }
    fn block_comment(self) -> Option<(&'static str, &'static str)> {
        match self {
            Lang::Js | Lang::Rust | Lang::Css => Some(("/*", "*/")),
            Lang::Html => Some(("<!--", "-->")),
            _ => None,
        }
    }
}

fn is_ident_start(c: char) -> bool { c.is_alphabetic() || c == '_' || c == '$' }
fn is_ident(c: char) -> bool { c.is_alphanumeric() || c == '_' || c == '$' }

/// 코드를 (바이트 범위, 종류) 조각으로. 조각을 이으면 원문 전체가 된다
pub(crate) fn tokenize(code: &str, lang: Lang) -> Vec<(std::ops::Range<usize>, Tok)> {
    let cs: Vec<(usize, char)> = code.char_indices().collect();
    let n = cs.len();
    let at = |i: usize| if i < n { cs[i].0 } else { code.len() };
    let ch = |i: usize| if i < n { cs[i].1 } else { '\0' };
    let starts = |i: usize, s: &str| code[at(i)..].starts_with(s);
    let mut out: Vec<(std::ops::Range<usize>, Tok)> = vec![];
    let mut push = |a: usize, b: usize, t: Tok| {
        if a >= b { return; }
        if let Some(last) = out.last_mut() {
            if last.1 == t && last.0.end == a { last.0.end = b; return; }
        }
        out.push((a..b, t));
    };
    let mut i = 0;
    let mut prev_word: Option<String> = None; // 직전 단어 (fn · def · function 다음 이름 = 함수)
    let mut line_start = true; // bash: 줄 첫 단어 = 명령
    let mut in_tag = false; // html: < … > 안
    let mut css_depth = 0; // css: { } 깊이
    while i < n {
        let c = ch(i);
        // 줄 주석
        if let Some(lc) = lang.line_comment() {
            let ok = starts(i, lc) && !(lang == Lang::Bash && c == '#' && i > 0 && !ch(i - 1).is_whitespace());
            if ok {
                let mut j = i;
                while j < n && ch(j) != '\n' { j += 1; }
                push(at(i), at(j), Tok::Comment);
                i = j;
                continue;
            }
        }
        // 블록 주석
        if let Some((open, close)) = lang.block_comment() {
            if starts(i, open) {
                let rest = &code[at(i) + open.len()..];
                let end = rest.find(close).map(|k| at(i) + open.len() + k + close.len()).unwrap_or(code.len());
                push(at(i), end, Tok::Comment);
                while i < n && at(i) < end { i += 1; }
                continue;
            }
        }
        // 문자열
        let quotes: &[char] = match lang {
            Lang::Js => &['"', '\'', '`'],
            Lang::Rust => &['"'],
            Lang::Html => if in_tag { &['"', '\''] } else { &[] },
            _ => &['"', '\''],
        };
        if quotes.contains(&c) {
            let triple = lang == Lang::Python && (starts(i, "\"\"\"") || starts(i, "'''"));
            let mut j = i + if triple { 3 } else { 1 };
            loop {
                if j >= n { break; }
                let d = ch(j);
                if d == '\\' { j += 2; continue; }
                if triple {
                    if d == c && ch(j + 1) == c && ch(j + 2) == c { j += 3; break; }
                } else if d == c {
                    j += 1;
                    break;
                } else if d == '\n' && c != '`' {
                    break;
                }
                j += 1;
            }
            let j = j.min(n);
            // json 키 ("…" 다음 :) = 함수 색
            let mut k = j;
            while k < n && (ch(k) == ' ' || ch(k) == '\t') { k += 1; }
            let t = if lang == Lang::Json && ch(k) == ':' { Tok::Function } else { Tok::Str };
            push(at(i), at(j), t);
            i = j;
            line_start = false;
            continue;
        }
        // rust 문자 리터럴 'a' (수명 'a 는 키워드 색)
        if lang == Lang::Rust && c == '\'' {
            if ch(i + 2) == '\'' || (ch(i + 1) == '\\' && ch(i + 3) == '\'') {
                let j = if ch(i + 1) == '\\' { i + 4 } else { i + 3 };
                push(at(i), at(j.min(n)), Tok::Str);
                i = j.min(n);
            } else {
                let mut j = i + 1;
                while j < n && is_ident(ch(j)) { j += 1; }
                push(at(i), at(j), Tok::Keyword);
                i = j;
            }
            continue;
        }
        // 숫자 (css #hex 포함)
        let css_hex = lang == Lang::Css && c == '#' && css_depth > 0 && ch(i + 1).is_ascii_hexdigit();
        if c.is_ascii_digit() || css_hex || (c == '.' && ch(i + 1).is_ascii_digit() && !(i > 0 && is_ident(ch(i - 1)))) {
            let mut j = i + 1;
            while j < n && (ch(j).is_ascii_alphanumeric() || ch(j) == '_' || ch(j) == '.' || ch(j) == '%') {
                if ch(j) == '.' && !ch(j + 1).is_ascii_digit() { break; }
                j += 1;
            }
            push(at(i), at(j), Tok::Number);
            i = j;
            line_start = false;
            continue;
        }
        // bash 변수 $X ${X}
        if lang == Lang::Bash && c == '$' {
            let mut j = i + 1;
            if ch(j) == '{' {
                while j < n && ch(j) != '}' { j += 1; }
                j += 1;
            } else {
                while j < n && (is_ident(ch(j)) && ch(j) != '$') { j += 1; }
            }
            push(at(i), at(j.min(n)), Tok::Number);
            i = j.min(n);
            continue;
        }
        // css @규칙 · html < 태그
        if lang == Lang::Css && c == '@' {
            let mut j = i + 1;
            while j < n && (is_ident(ch(j)) || ch(j) == '-') { j += 1; }
            push(at(i), at(j), Tok::Keyword);
            i = j;
            continue;
        }
        if lang == Lang::Html && c == '<' {
            let mut j = i + 1;
            if ch(j) == '/' || ch(j) == '!' { j += 1; }
            push(at(i), at(j), Tok::Punct);
            let s = j;
            while j < n && (is_ident(ch(j)) || ch(j) == '-' || ch(j) == ':' || ch(j) == '.') { j += 1; }
            let t = if ch(s).is_uppercase() { Tok::Type } else { Tok::Keyword };
            push(at(s), at(j), t);
            in_tag = true;
            i = j;
            continue;
        }
        if lang == Lang::Html && c == '>' {
            in_tag = false;
            push(at(i), at(i + 1), Tok::Punct);
            i += 1;
            continue;
        }
        if lang == Lang::Html && !in_tag {
            let mut j = i + 1;
            while j < n && ch(j) != '<' { j += 1; }
            push(at(i), at(j), Tok::Plain);
            i = j;
            continue;
        }
        // 이름
        if is_ident_start(c) || (lang == Lang::Css && c == '-' && is_ident_start(ch(i + 1))) {
            let mut j = i + 1;
            let dash = matches!(lang, Lang::Css | Lang::Html | Lang::Bash);
            while j < n && (is_ident(ch(j)) || (dash && ch(j) == '-')) { j += 1; }
            let word = &code[at(i)..at(j)];
            let mut k = j;
            while k < n && (ch(k) == ' ' || ch(k) == '\t') { k += 1; }
            let next = ch(k);
            let t = if lang.keywords().contains(&word) {
                Tok::Keyword
            } else if lang.constants().contains(&word) {
                Tok::Number
            } else if lang == Lang::Css {
                if css_depth > 0 && next == ':' { Tok::Function } else if css_depth > 0 { Tok::Plain } else { Tok::Keyword }
            } else if matches!(prev_word.as_deref(), Some("fn" | "def" | "function")) // 정의하는 이름
                || lang == Lang::Html // 속성 이름
                || (lang == Lang::Bash && line_start) // 명령
                || next == '('
                || (lang == Lang::Rust && next == '!' && ch(k + 1) != '=')
            {
                Tok::Function
            } else if word.chars().next().is_some_and(|f| f.is_uppercase()) {
                Tok::Type
            } else {
                Tok::Plain
            };
            let end = if lang == Lang::Rust && t == Tok::Function && next == '!' { k + 1 } else { j };
            push(at(i), at(end), t);
            prev_word = Some(word.to_string());
            i = end;
            line_start = false;
            continue;
        }
        if lang == Lang::Css {
            if c == '{' { css_depth += 1; }
            if c == '}' { css_depth = (css_depth - 1).max(0); }
        }
        if c == '\n' || (lang == Lang::Bash && matches!(c, ';' | '|' | '&')) { line_start = true; }
        let t = if c.is_whitespace() { Tok::Plain } else if c.is_ascii_punctuation() { Tok::Punct } else { Tok::Plain };
        if lang == Lang::Python && c == '@' {
            let mut j = i + 1;
            while j < n && (is_ident(ch(j)) || ch(j) == '.') { j += 1; }
            push(at(i), at(j), Tok::Function);
            i = j;
            continue;
        }
        push(at(i), at(i + 1), t);
        if !c.is_whitespace() { prev_word = None; }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn kinds(code: &str, lang: Lang) -> Vec<(String, Tok)> {
        tokenize(code, lang).into_iter().filter(|(_, t)| *t != Tok::Plain && *t != Tok::Punct).map(|(r, t)| (code[r].to_string(), t)).collect()
    }
    #[test]
    fn covers_everything() {
        for (code, lang) in [("fn main() { println!(\"hi\"); } // 끝", Lang::Rust), ("const a = f(1.5) /* x */", Lang::Js), ("<a href=\"x\">텍스트</a>", Lang::Html)] {
            let joined: String = tokenize(code, lang).into_iter().map(|(r, _)| &code[r]).collect();
            assert_eq!(joined, code);
        }
    }
    #[test]
    fn rust_tokens() {
        let k = kinds("pub fn add(a: i32) -> Option<u8> { let s = \"x\"; vec![1]; None } // c", Lang::Rust);
        assert!(k.contains(&("fn".into(), Tok::Keyword)));
        assert!(k.contains(&("add".into(), Tok::Function)));
        assert!(k.contains(&("Option".into(), Tok::Type)));
        assert!(k.contains(&("\"x\"".into(), Tok::Str)));
        assert!(k.contains(&("vec!".into(), Tok::Function)));
        assert!(k.contains(&("None".into(), Tok::Number)));
        assert!(k.contains(&("// c".into(), Tok::Comment)));
    }
    #[test]
    fn other_langs() {
        assert!(kinds("{\"name\": \"a\", \"n\": 2, \"ok\": true}", Lang::Json).contains(&("\"name\"".into(), Tok::Function)));
        assert!(kinds(".a { color: #fff; }", Lang::Css).contains(&("color".into(), Tok::Function)));
        assert!(kinds("npm i ultima-ds # 설치", Lang::Bash).contains(&("npm".into(), Tok::Function)));
        assert!(kinds("def run(x):\n    return None", Lang::Python).contains(&("run".into(), Tok::Function)));
        assert!(kinds("import { Button } from 'ultima-ds'", Lang::Js).contains(&("'ultima-ds'".into(), Tok::Str)));
    }
}
