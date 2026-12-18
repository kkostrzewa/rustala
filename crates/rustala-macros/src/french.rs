//! `rustala_fr!`: Catala's French syntax, translated token by token into the
//! English syntax that `rustala!` parses. The keywords come from Catala's
//! `languages/french.json`.
//!
//! Rust's tokenizer runs before the macro, so a few French forms are written
//! differently: `champ d'application` is `champ_d_application` and
//! `n'importe quel` is `n_importe_quel` (Rust 2021 reserves `d'` and `n'`
//! as prefixes); the euro sign is not a Rust token, so `100 €` is written
//! `100 EUR` (spaces between thousands are allowed: `100 000 EUR`), and
//! comments start with `//` rather than `#`. Decimal commas work as in
//! Catala: `0,5` is a decimal when the comma touches both digits, and
//! `(0, 5)` is a tuple.

use proc_macro2::{Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// French phrases and the English words they stand for. Several words of a
/// phrase are matched token by token; `champ d'application` reaches the
/// macro as `champ`, `d`, `'`, `application`.
const KEYWORDS: &[(&str, &str)] = &[
    // Rust 2021 rejects `d'application` and `n'importe` (reserved
    // prefixes), so these are written with underscores. The tokenized
    // forms remain for crates on earlier editions.
    ("champ_d_application", "scope"),
    ("n_importe_quel", "anything"),
    ("champ d ' application", "scope"),
    ("n ' importe quel", "anything"),
    ("ou si liste vide", "or if list empty"),
    ("mais en remplaçant", "but replace"),
    ("par ordre croissant", "in increasing order"),
    ("par ordre décroissant", "in decreasing order"),
    ("transforme chaque", "map each"),
    ("sous condition", "under condition"),
    ("sous forme", "with pattern"),
    ("dépend de", "depends on"),
    ("liste de", "list of"),
    ("optionnel de", "optional of"),
    ("nombre de", "number of"),
    ("égal à", "equals"),
    ("on a", "we have"),
    ("ou bien", "xor"),
    ("tel que", "such that"),
    ("déclaration", "declaration"),
    ("conséquence", "consequence"),
    ("donnée", "data"),
    ("contexte", "context"),
    ("inférieur", "down"),
    ("supérieur", "up"),
    ("de", "of"),
    ("contient", "contains"),
    ("énumération", "enumeration"),
    ("somme", "sum"),
    ("rempli", "fulfilled"),
    ("définition", "definition"),
    ("état", "state"),
    ("étiquette", "label"),
    ("selon", "match"),
    ("si", "if"),
    ("alors", "then"),
    ("sinon", "else"),
    ("contenu", "content"),
    ("avec", "with"),
    ("pour", "for"),
    ("tout", "all"),
    ("règle", "rule"),
    ("soit", "let"),
    ("existe", "exists"),
    ("dans", "in"),
    ("parmi", "among"),
    ("en", "to"),
    ("trie", "sort"),
    ("puis", "and then"),
    ("et", "and"),
    ("ou", "or"),
    ("non", "not"),
    ("est", "is"),
    ("initialement", "initially"),
    ("an", "year"),
    ("mois", "month"),
    ("jour", "day"),
    ("vrai", "true"),
    ("faux", "false"),
    ("entrée", "input"),
    ("résultat", "output"),
    ("interne", "internal"),
    ("entier", "integer"),
    ("argent", "money"),
    ("décimal", "decimal"),
    ("durée", "duration"),
    ("booléen", "boolean"),
    ("arrondi", "round"),
    ("Présent", "Present"),
];

/// Catala keywords that are the same in both languages need no entry:
/// `exception`, `structure`, `condition`, `assertion`, `combine`, `type`,
/// `maximum`, `minimum`, `date`, `impossible`, `Absent`.
pub fn translate(input: TokenStream) -> TokenStream {
    let phrases: Vec<(Vec<&str>, &str)> = {
        let mut p: Vec<_> = KEYWORDS.iter().map(|(fr, en)| (fr.split(' ').collect::<Vec<_>>(), *en)).collect();
        // Longest phrases first, so that `liste de` wins over `de`.
        p.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        p
    };
    translate_with(input, &phrases)
}

fn word(t: &TokenTree) -> Option<String> {
    match t {
        TokenTree::Ident(i) => Some(i.to_string()),
        TokenTree::Punct(p) if p.as_char() == '\'' => Some("'".into()),
        _ => None,
    }
}

fn translate_with(input: TokenStream, phrases: &[(Vec<&str>, &str)]) -> TokenStream {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let mut out: Vec<TokenTree> = Vec::new();
    let mut i = 0;
    'tokens: while i < tokens.len() {
        // A French keyword or phrase.
        for (words, english) in phrases {
            let matches = words.len() <= tokens.len() - i
                && words.iter().enumerate().all(|(k, w)| word(&tokens[i + k]).as_deref() == Some(*w));
            if matches {
                let span = tokens[i].span();
                out.extend(english.split(' ').map(|w| TokenTree::Ident(Ident::new(w, span))));
                i += words.len();
                continue 'tokens;
            }
        }
        match &tokens[i] {
            TokenTree::Group(g) => {
                let mut group = Group::new(g.delimiter(), translate_with(g.stream(), phrases));
                group.set_span(g.span());
                out.push(TokenTree::Group(group));
            }
            // `0,5`: a decimal comma, when it touches the digits on both sides.
            TokenTree::Punct(p) if p.as_char() == ',' && is_decimal_comma(&out, &tokens, i) => {
                let TokenTree::Literal(whole) = out.pop().unwrap() else { unreachable!() };
                let TokenTree::Literal(fraction) = &tokens[i + 1] else { unreachable!() };
                let mut literal: Literal = format!("{whole}.{fraction}").parse().unwrap();
                literal.set_span(whole.span());
                out.push(TokenTree::Literal(literal));
                i += 2;
                continue;
            }
            // `100 000 EUR`: money, which `rustala!` writes `$100000`.
            TokenTree::Ident(id) if id == "EUR" && matches!(out.last(), Some(TokenTree::Literal(_))) => {
                let mut amount = String::new();
                let mut span = id.span();
                // The last number, then groups of digits before it, as long
                // as each group after the first has exactly three digits.
                let mut group_len = 0;
                while let Some(TokenTree::Literal(l)) = out.last() {
                    let text = l.to_string();
                    let whole = text.split('.').next().unwrap_or("");
                    let numeric = !whole.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == '.');
                    let fits = if amount.is_empty() { numeric } else { group_len == 3 && !text.contains('.') && numeric && whole.len() <= 3 };
                    if !fits {
                        break;
                    }
                    group_len = whole.len();
                    span = l.span();
                    amount = format!("{text}{amount}");
                    out.pop();
                }
                if amount.is_empty() {
                    out.push(tokens[i].clone());
                } else {
                    let mut dollar = Punct::new('$', Spacing::Alone);
                    dollar.set_span(span);
                    out.push(TokenTree::Punct(dollar));
                    let mut literal: Literal = amount.parse().unwrap();
                    literal.set_span(span);
                    out.push(TokenTree::Literal(literal));
                }
            }
            other => out.push(other.clone()),
        }
        i += 1;
    }
    out.into_iter().collect()
}

fn is_digits(t: &TokenTree) -> bool {
    matches!(t, TokenTree::Literal(l) if l.to_string().chars().all(|c| c.is_ascii_digit()))
}

fn is_decimal_comma(out: &[TokenTree], tokens: &[TokenTree], i: usize) -> bool {
    let (Some(before), Some(after)) = (out.last(), tokens.get(i + 1)) else { return false };
    is_digits(before) && is_digits(after) && touches(before.span(), tokens[i].span()) && touches(tokens[i].span(), after.span())
}

fn touches(a: Span, b: Span) -> bool {
    let (end, start) = (a.end(), b.start());
    end.line == start.line && end.column == start.column
}

