//! Lexer for the code blocks of a Catala file, following Catala's own
//! (`compiler/surface/lexer.cppo.ml`): keywords may span several words,
//! the longest match wins, and a keyword wins over an identifier of the same
//! length.

use crate::lang::{Lang, Spec};

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// Spaces and newlines, kept so the output keeps the input's layout.
    Ws(String),
    /// A keyword, already in English (`depends on`, `under condition`).
    Kw(&'static str),
    /// A lowercase identifier, as written (`montant'`).
    Lident(String),
    /// An uppercase identifier: a type, scope, constructor or module.
    Uident(String),
    /// Digits, and for a decimal the digits after the separator.
    Int(String),
    Decimal(String, String),
    /// Whole units without separators, and two digits of cents.
    Money {
        negative: bool,
        units: String,
        cents: String,
    },
    /// `|2024-01-31|`, as written.
    Date(String),
    Str(String),
    /// An operator or punctuation, in Rustala's spelling (`+$` for `+€`).
    Punct(String),
    /// `# comment`, without the `#`.
    Comment(String),
    /// `## docstring`, without the `##`.
    Doc(String),
    /// `#[...]`, without `#[` and `]`.
    Attr(String),
}

impl Tok {
    pub fn is_trivia(&self) -> bool {
        matches!(self, Tok::Ws(_) | Tok::Comment(_))
    }
}

#[derive(Debug)]
pub struct LexError {
    /// 1-based line within the code block.
    pub line: usize,
    pub text: String,
}

fn is_idchar(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\''
}

/// Length in bytes of `kw` (words separated by single spaces) matched at the
/// start of `s`, where any run of whitespace may separate the words.
fn match_keyword(s: &str, kw: &str) -> Option<usize> {
    let mut pos = 0;
    for (i, word) in kw.split(' ').enumerate() {
        if i > 0 {
            let ws = s[pos..].len() - s[pos..].trim_start().len();
            if ws == 0 {
                return None;
            }
            pos += ws;
        }
        if !s[pos..].starts_with(word) {
            return None;
        }
        pos += word.len();
    }
    Some(pos)
}

fn ident_len(s: &str) -> usize {
    s.char_indices()
        .find(|(_, c)| !is_idchar(*c))
        .map_or(s.len(), |(i, _)| i)
}

fn digits_len(s: &str) -> usize {
    s.char_indices()
        .find(|(_, c)| !c.is_ascii_digit())
        .map_or(s.len(), |(i, _)| i)
}

/// `|dddd-dd-dd|`.
fn date_len(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    if b.len() < 12 || b[0] != b'|' || b[11] != b'|' || b[5] != b'-' || b[8] != b'-' {
        return None;
    }
    let digits = [1, 2, 3, 4, 6, 7, 9, 10];
    digits.iter().all(|&i| b[i].is_ascii_digit()).then_some(12)
}

/// A money literal at the start of `s`: `$1,000.50` in English,
/// `1 000,50 €` in French. Returns its length, units and cents.
fn money(s: &str, spec: &Spec) -> Option<(usize, String, String)> {
    let mut pos = 0;
    if !spec.money_unit_right {
        pos = s.strip_prefix(spec.money_unit)?.len();
        pos = s.len() - pos;
        let rest = &s[pos..];
        pos += rest.len() - rest.trim_start_matches([' ', '\t']).len();
    }
    let body = &s[pos..];
    if !body.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    // The longest run of digits and delimiters, then back off to each
    // earlier digit until a complete literal follows.
    let run = body
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == spec.money_delim))
        .map_or(body.len(), |(i, _)| i);
    let mut ends: Vec<usize> = body[..run]
        .char_indices()
        .filter(|(_, c)| c.is_ascii_digit())
        .map(|(i, _)| i + 1)
        .collect();
    ends.reverse();
    for end in ends {
        let units: String = body[..end].chars().filter(|c| c.is_ascii_digit()).collect();
        let mut tail = end;
        let mut cents = String::new();
        let rest = &body[end..];
        if let Some(after) = rest.strip_prefix(spec.decimal_separator) {
            let n = digits_len(after);
            if (1..=2).contains(&n) {
                cents = after[..n].to_string();
                tail = end + spec.decimal_separator.len_utf8() + n;
            }
        }
        let mut len = pos + tail;
        if spec.money_unit_right {
            let rest = &s[len..];
            let trimmed = rest.trim_start_matches([' ', '\t']);
            let Some(after) = trimmed.strip_prefix(spec.money_unit) else {
                continue;
            };
            if spec.money_unit.chars().all(char::is_alphabetic) && after.starts_with(is_idchar) {
                continue;
            }
            len = s.len() - after.len();
        }
        while cents.len() < 2 {
            cents.push('0');
        }
        return Some((len, units, cents));
    }
    None
}

/// Lexes one code block.
pub fn lex(src: &str, lang: Lang) -> Result<Vec<Tok>, LexError> {
    let spec = lang.spec();
    // Longest keywords first, so `depends on` is tried before `of`.
    let mut keywords: Vec<(&str, &'static str)> = spec.keywords.to_vec();
    keywords.sort_by_key(|(k, _)| std::cmp::Reverse(k.len()));
    let mut toks = Vec::new();
    let mut pos = 0;
    let line_of = |pos: usize| src[..pos].matches('\n').count() + 1;
    while pos < src.len() {
        let s = &src[pos..];
        let c = s.chars().next().unwrap();
        if c.is_whitespace() {
            let n = s.len() - s.trim_start().len();
            toks.push(Tok::Ws(s[..n].to_string()));
            pos += n;
            continue;
        }
        if s.starts_with("#[") {
            // Up to the matching `]`, skipping strings.
            let mut depth = 0;
            let mut in_str = false;
            let mut end = None;
            for (i, ch) in s.char_indices().skip(1) {
                match ch {
                    '"' => in_str = !in_str,
                    '[' if !in_str => depth += 1,
                    ']' if !in_str => {
                        depth -= 1;
                        if depth == 0 {
                            end = Some(i);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let Some(end) = end else {
                return Err(LexError {
                    line: line_of(pos),
                    text: "unterminated `#[`".into(),
                });
            };
            toks.push(Tok::Attr(s[2..end].to_string()));
            pos += end + 1;
            continue;
        }
        if c == '#' {
            let n = s.find('\n').unwrap_or(s.len());
            let text = &s[..n];
            if let Some(doc) = text.strip_prefix("##") {
                toks.push(Tok::Doc(
                    doc.strip_prefix(' ').unwrap_or(doc).trim_end().to_string(),
                ));
            } else {
                toks.push(Tok::Comment(text[1..].trim_end().to_string()));
            }
            pos += n;
            continue;
        }
        if c == '"' {
            let mut end = None;
            let mut escaped = false;
            for (i, ch) in s.char_indices().skip(1) {
                match ch {
                    '\\' if !escaped => escaped = true,
                    '"' if !escaped => {
                        end = Some(i);
                        break;
                    }
                    _ => escaped = false,
                }
            }
            let Some(end) = end else {
                return Err(LexError {
                    line: line_of(pos),
                    text: "unterminated string".into(),
                });
            };
            toks.push(Tok::Str(s[1..end].to_string()));
            pos += end + 1;
            continue;
        }
        // Money, before numbers and before `-`/`$` as operators.
        {
            let (neg, body) = match s.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, s),
            };
            if let Some((n, units, cents)) = money(body, spec) {
                // `x -$5` would be `x - $5`; keep the minus as an operator
                // unless nothing that could be an operand precedes it.
                let prev_operand = toks.iter().rev().find(|t| !t.is_trivia()).is_some_and(|t| {
                    matches!(
                        t,
                        Tok::Lident(_)
                            | Tok::Uident(_)
                            | Tok::Int(_)
                            | Tok::Decimal(..)
                            | Tok::Money { .. }
                            | Tok::Date(_)
                    ) || *t == Tok::Punct(")".into())
                });
                if !neg || !prev_operand {
                    toks.push(Tok::Money {
                        negative: neg,
                        units,
                        cents,
                    });
                    pos += n + usize::from(neg);
                    continue;
                }
            }
        }
        if let Some(n) = date_len(s) {
            toks.push(Tok::Date(s[..n].to_string()));
            pos += n;
            continue;
        }
        if c.is_ascii_digit() {
            let n = digits_len(s);
            let rest = &s[n..];
            if let Some(after) = rest.strip_prefix(spec.decimal_separator) {
                let m = digits_len(after);
                if m > 0 {
                    toks.push(Tok::Decimal(s[..n].to_string(), after[..m].to_string()));
                    pos += n + spec.decimal_separator.len_utf8() + m;
                    continue;
                }
            }
            toks.push(Tok::Int(s[..n].to_string()));
            pos += n;
            continue;
        }
        if c.is_alphabetic() {
            let id = ident_len(s);
            let kw = keywords
                .iter()
                .find_map(|(native, en)| match_keyword(s, native).map(|n| (n, *en)));
            // The keyword's last word must end on a word boundary for the
            // identifier to be no longer; the longest match wins.
            match kw {
                Some((n, en)) if n >= id => {
                    toks.push(Tok::Kw(en));
                    pos += n;
                }
                _ => {
                    let text = s[..id].to_string();
                    toks.push(if c.is_uppercase() {
                        Tok::Uident(text)
                    } else {
                        Tok::Lident(text)
                    });
                    pos += id;
                }
            }
            continue;
        }
        // Operators, with Catala's typed suffixes: `+!` integer, `+.` decimal,
        // `+€`/`+$` money, `+@` date, `+^` duration.
        let ops = [
            "<=", ">=", "!=", "--", "++", "<", ">", "-", "+", "*", "/", "=", "%", "(", ")", "{",
            "}", "[", "]", ":", ";", ".", ",",
        ];
        if let Some(op) = ops.iter().find(|op| s.starts_with(**op)) {
            let mut n = op.len();
            let mut text = op.to_string();
            if ["<=", ">=", "<", ">", "-", "+", "*", "/"].contains(op) {
                let rest = &s[n..];
                if let Some(r) = rest.strip_prefix(spec.money_unit) {
                    n += rest.len() - r.len();
                    text.push('$');
                } else if let Some(k) = rest.chars().next().filter(|k| "!.@^$".contains(*k)) {
                    // `x -.5`-style literals do not exist in Catala; `.` is the decimal suffix.
                    n += k.len_utf8();
                    text.push(k);
                }
            }
            toks.push(Tok::Punct(text));
            pos += n;
            continue;
        }
        return Err(LexError {
            line: line_of(pos),
            text: format!("unexpected character `{c}`"),
        });
    }
    Ok(toks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sig(src: &str, lang: Lang) -> Vec<Tok> {
        lex(src, lang)
            .unwrap()
            .into_iter()
            .filter(|t| !t.is_trivia())
            .collect()
    }

    #[test]
    fn multiword_keywords() {
        assert_eq!(
            sig("x content integer depends on y content money", Lang::En),
            vec![
                Tok::Lident("x".into()),
                Tok::Kw("content"),
                Tok::Lident("integer".into()),
                Tok::Kw("depends on"),
                Tok::Lident("y".into()),
                Tok::Kw("content"),
                Tok::Lident("money".into()),
            ]
        );
        assert_eq!(
            sig("offset of", Lang::En),
            vec![Tok::Lident("offset".into()), Tok::Kw("of")]
        );
        assert_eq!(
            sig(
                "champ d'application Foo:\n  définition x égal à 1",
                Lang::Fr
            ),
            vec![
                Tok::Kw("scope"),
                Tok::Uident("Foo".into()),
                Tok::Punct(":".into()),
                Tok::Kw("definition"),
                Tok::Lident("x".into()),
                Tok::Kw("equals"),
                Tok::Int("1".into()),
            ]
        );
    }

    #[test]
    fn literals() {
        let money = |u: &str, c: &str| Tok::Money {
            negative: false,
            units: u.into(),
            cents: c.into(),
        };
        assert_eq!(sig("$1,000.5", Lang::En), vec![money("1000", "50")]);
        assert_eq!(sig("1 000,50 €", Lang::Fr), vec![money("1000", "50")]);
        assert_eq!(
            sig("3 mois", Lang::Fr),
            vec![Tok::Int("3".into()), Tok::Kw("month")]
        );
        assert_eq!(
            sig("0,5", Lang::Fr),
            vec![Tok::Decimal("0".into(), "5".into())]
        );
        assert_eq!(
            sig("|2024-01-31|", Lang::En),
            vec![Tok::Date("|2024-01-31|".into())]
        );
        assert_eq!(sig("x +€ y", Lang::Fr)[1], Tok::Punct("+$".into()));
        assert_eq!(sig("x - $5", Lang::En)[1], Tok::Punct("-".into()));
    }
}
