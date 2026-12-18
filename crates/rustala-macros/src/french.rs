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
    ("en tant que", "as"),
    ("Usage de", "Using"),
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

/// Catala's French standard library: module names, and the names inside
/// each module, from `stdlib/*_fr.catala_fr` against `*_en.catala_en`.
const STDLIB_MODULES: &[(&str, &str)] = &[
    ("Date", "Date"),
    ("Durée", "Duration"),
    ("Entier", "Integer"),
    ("Décimal", "Decimal"),
    ("Argent", "Money"),
    ("Liste", "List"),
    ("MoisAnnée", "MonthYear"),
    ("Période", "Period"),
];

const STDLIB_NAMES: &[(&str, &str)] = &[
    // Date
    ("ajout_arrondi_inférieur", "add_round_down"),
    ("ajout_arrondi_supérieur", "add_round_up"),
    ("soustraction_arrondi_inférieur", "sub_round_down"),
    ("soustraction_arrondi_supérieur", "sub_round_up"),
    ("depuis_année_mois_jour", "of_year_month_day"),
    ("vers_année_mois_jour", "to_year_month_day"),
    ("accès_année", "get_year"),
    ("accès_mois", "get_month"),
    ("accès_jour", "get_day"),
    ("premier_jour_du_mois", "first_day_of_month"),
    ("dernier_jour_du_mois", "last_day_of_month"),
    ("premier_jour_de_l_année", "first_day_of_year"),
    ("dernier_jour_de_l_année", "last_day_of_year"),
    ("Mois", "Month"),
    ("mois_vers_entier", "month_to_integer"),
    ("entier_vers_mois", "integer_to_month"),
    ("est_assez_âgé_arrondi_inférieur", "is_old_enough_rounding_down"),
    ("est_assez_âgé_arrondi_supérieur", "is_old_enough_rounding_up"),
    ("est_assez_jeune_arrondi_inférieur", "is_young_enough_rounding_down"),
    ("est_assez_jeune_arrondi_supérieur", "is_young_enough_rounding_up"),
    ("Jour_de_la_semaine", "Day_of_week"),
    ("jour_de_la_semaine", "day_of_week"),
    // MonthYear
    ("MoisAnnée", "MonthYear"),
    ("depuis_date", "from_date"),
    ("est_avant_le_mois", "is_before_the_month"),
    ("est_après_le_mois", "is_after_the_month"),
    ("est_dans_le_mois", "is_in_the_month"),
    ("est_avant_ou_pendant_le_mois", "is_before_or_during_month"),
    ("est_pendant_ou_après_le_mois", "is_during_or_after_month"),
    // Period
    ("Période", "Period"),
    ("depuis_mois_et_année", "of_month_and_year"),
    ("depuis_année", "of_year"),
    ("valide", "valid"),
    ("durée", "duration"),
    ("sont_adjacentes", "are_adjacent"),
    ("union", "join"),
    ("chevauche", "overlaps"),
    ("englobe", "covers"),
    ("est_contenue", "is_contained"),
    ("est_avant", "is_before"),
    ("est_après", "is_after"),
    ("trouve_période", "find_period"),
    ("tri_par_date", "sort_by_date"),
    ("divise_par_mois", "split_by_month"),
    ("divise_par_année", "split_by_year"),
    ("vers_tuple", "to_tuple"),
    ("vers_tuple_liste_associée", "to_tuple_associated_list"),
    ("vers_tuple_liste", "to_tuple_list"),
    ("depuis_tuple", "of_tuple"),
    ("depuis_tuple_liste_associée", "of_tuple_associated_list"),
    ("depuis_tuple_liste", "of_tuple_list"),
    // List
    ("séquence", "sequence"),
    ("nième_élément", "nth_element"),
    ("premier_élément", "first_element"),
    ("dernier_élément", "last_element"),
    ("retire_nième_élément", "remove_nth_element"),
    ("retire_premier_élément", "remove_first_element"),
    ("retire_dernier_élément", "remove_last_element"),
    ("inverse", "reverse"),
    // Integer, Decimal, Money, Duration
    ("plafond", "ceiling"),
    ("plancher", "floor"),
    ("positif", "positive"),
    ("troncature", "truncate"),
    ("arrondi_par_excès", "round_by_excess"),
    ("arrondi_par_défaut", "round_by_default"),
    ("arrondi_à_la_décimale", "round_to_decimal"),
    ("somme", "sum"),
    ("en_excès", "in_excess"),
    ("en_défaut", "in_default"),
];

/// The standard library's constructors, which Catala lets a program use
/// without the module's name.
const STDLIB_CONSTRUCTORS: &[(&str, &str)] = &[
    ("Janvier", "January"),
    ("Février", "February"),
    ("Mars", "March"),
    ("Avril", "April"),
    ("Mai", "May"),
    ("Juin", "June"),
    ("Juillet", "July"),
    ("Août", "August"),
    ("Septembre", "September"),
    ("Octobre", "October"),
    ("Novembre", "November"),
    ("Décembre", "December"),
    ("Lundi", "Monday"),
    ("Mardi", "Tuesday"),
    ("Mercredi", "Wednesday"),
    ("Jeudi", "Thursday"),
    ("Vendredi", "Friday"),
    ("Samedi", "Saturday"),
    ("Dimanche", "Sunday"),
];

/// The fields of the standard library's structures. They are translated
/// after `.` and `--` only, and only when the program declares no field of
/// that name itself.
const STDLIB_FIELDS: &[(&str, &str)] = &[("nom_mois", "month_name"), ("année", "year_number"), ("début", "begin"), ("fin", "end")];

fn lookup(table: &[(&str, &'static str)], name: &str) -> Option<&'static str> {
    table.iter().find(|(fr, _)| *fr == name).map(|(_, en)| *en)
}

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
    let fields = declared_fields(&input);
    let types = declared_types(&input);
    translate_with(input, &phrases, &fields, &types)
}

/// The standard library's types that a program may write without their
/// module: Catala exposes a module's type of the same name.
const STDLIB_TYPES: &[(&str, &str)] = &[("Période", "Period"), ("MoisAnnée", "MonthYear")];

/// The names after `structure` or `énumération`: the program's own types.
fn declared_types(input: &TokenStream) -> Vec<String> {
    let mut names = Vec::new();
    let tokens: Vec<TokenTree> = input.clone().into_iter().collect();
    for pair in tokens.windows(2) {
        if let [TokenTree::Ident(a), TokenTree::Ident(b)] = pair {
            if a == "structure" || a == "énumération" {
                names.push(b.to_string());
            }
        }
    }
    for t in &tokens {
        if let TokenTree::Group(g) = t {
            names.extend(declared_types(&g.stream()));
        }
    }
    names
}

/// The names after `donnée` anywhere in the program: its own fields.
fn declared_fields(input: &TokenStream) -> Vec<String> {
    let mut names = Vec::new();
    let tokens: Vec<TokenTree> = input.clone().into_iter().collect();
    for pair in tokens.windows(2) {
        if let [TokenTree::Ident(a), TokenTree::Ident(b)] = pair {
            if a == "donnée" {
                names.push(b.to_string());
            }
        }
    }
    for t in &tokens {
        if let TokenTree::Group(g) = t {
            names.extend(declared_fields(&g.stream()));
        }
    }
    names
}

fn word(t: &TokenTree) -> Option<String> {
    match t {
        TokenTree::Ident(i) => Some(i.to_string()),
        TokenTree::Punct(p) if p.as_char() == '\'' => Some("'".into()),
        _ => None,
    }
}

fn translate_with(input: TokenStream, phrases: &[(Vec<&str>, &str)], fields: &[String], types: &[String]) -> TokenStream {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let mut out: Vec<TokenTree> = Vec::new();
    let mut i = 0;
    'tokens: while i < tokens.len() {
        if let TokenTree::Ident(id) = &tokens[i] {
            let name = id.to_string();
            let after_dot = matches!(out.last(), Some(TokenTree::Punct(p)) if p.as_char() == '.');
            let before_dot = matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '.');
            let after_alt = out.len() >= 2
                && matches!(&out[out.len() - 2..], [TokenTree::Punct(a), TokenTree::Punct(b)] if a.as_char() == '-' && b.as_char() == '-');
            let module_before = out.len() >= 2
                && matches!(&out[out.len() - 2], TokenTree::Ident(m) if STDLIB_MODULES.iter().any(|(_, en)| m == en));
            let english = if before_dot && !after_dot { lookup(STDLIB_MODULES, &name) } else { None }
                .or_else(|| if after_dot && module_before { lookup(STDLIB_NAMES, &name) } else { None })
                .or_else(|| lookup(STDLIB_CONSTRUCTORS, &name))
                .or_else(|| {
                    if !before_dot && !after_dot && !types.contains(&name) {
                        lookup(STDLIB_TYPES, &name)
                    } else {
                        None
                    }
                })
                .or_else(|| {
                    if (after_dot || after_alt) && !fields.contains(&name) {
                        lookup(STDLIB_FIELDS, &name)
                    } else {
                        None
                    }
                });
            if let Some(english) = english {
                out.push(TokenTree::Ident(Ident::new(english, id.span())));
                i += 1;
                continue;
            }
        }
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
                let mut group = Group::new(g.delimiter(), translate_with(g.stream(), phrases, fields, types));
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

