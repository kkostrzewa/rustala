//! Catala's tests written in French, through `rustala_fr!`, with
//! `champ d'application` written `champ_d_application` (Rust 2021 reserves
//! the `d'` prefix).
#![allow(non_snake_case)]

use rustala::*;

/// tests/date/good/rounding_option_fr.catala_fr
mod date_rounding_option_fr {
    use super::*;
    rustala_fr! {
      déclaration champ_d_application VérificationÂgeInférieurOuÉgalÀ:
        entrée date_naissance contenu date
        entrée date_courante contenu date
        entrée années contenu durée
        résultat r contenu booléen

      champ_d_application VérificationÂgeInférieurOuÉgalÀ:
        définition r égal à date_naissance + années <= date_courante
        date arrondi supérieur

      déclaration champ_d_application Test:
        résultat r contenu booléen

      champ_d_application Test:
        définition r égal à (résultat de VérificationÂgeInférieurOuÉgalÀ avec
                            { -- date_naissance: |2000-02-29|
                              -- date_courante: |2018-03-01|
                              -- années: 18 an}).r
        assertion r
    }

    #[test]
    fn catala() {
        assert!(test(&TestIn {}).unwrap().r);
    }
}

/// tests/date/bad/rounding_option_fr.catala_fr
mod date_bad_rounding_option_fr {
    use super::*;
    rustala_fr! {
      déclaration champ_d_application Test:
        interne bday contenu date
        interne today contenu date
        résultat ambiguité contenu booléen

      champ_d_application Test:
        définition bday égal à |2000-02-29|
        définition today égal à |2018-03-01|
        définition ambiguité égal à bday + 18 an <= today
    }

    #[test]
    fn catala() {
        // Catala: ambiguous date computation with no rounding mode specified.
        assert!(matches!(test(&TestIn {}), Err(Error::AmbiguousDateComputation { .. })));
    }
}

/// tests/enum/good/or_pattern_fr.catala_fr
mod enum_or_pattern_fr {
    use super::*;
    rustala_fr! {
      déclaration énumération E:
        -- A contenu entier
        -- B contenu entier
        -- F

      déclaration champ_d_application S:
        interne valeurs contenu liste de E
        résultat filtrage contenu liste de entier
        résultat test_motif contenu liste de booléen

      champ_d_application S:
        définition valeurs égal à [A contenu 1; B contenu 2; F]

        définition filtrage égal à
          transforme chaque v parmi valeurs en
            selon v sous forme
            -- A contenu x ou B contenu x: x
            -- F: 0

        définition test_motif égal à
          transforme chaque v parmi valeurs en
            v sous forme (A ou F)
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.filtrage, vec![1.into(), 2.into(), 0.into()]);
        assert_eq!(out.test_motif, vec![true, false, true]);
    }
}

/// tests/exception/good/utf8_conditions.catala_fr, `€` written `EUR`. Catala's test prints the exception tree; this runs the scope.
mod exception_utf8_conditions {
    use super::*;
    rustala_fr! {
      déclaration structure Individu:
        donnée revenu contenu argent

      déclaration champ_d_application Test:
        entrée individu contenu Individu
        interne x contenu décimal

      champ_d_application Test:
        étiquette base
        définition x
        sous condition individu.revenu <= 100 000 EUR
        conséquence égal à 0,0

        étiquette haut_revenu exception base
        définition x
        sous condition individu.revenu > 100 000 EUR
        conséquence égal à 0,1

        étiquette très_haut_revenu exception haut_revenu
        définition x
        sous condition individu.revenu > 100 000 EUR et individu.revenu <= 200 000 EUR
        conséquence égal à 0,2
    }

    #[test]
    fn catala() {
        let x = |revenu: i64| test(&TestIn { individu: Individu { revenu: Money::from_units(revenu) } }).map(|_| ());
        // `x` is internal, so only its successful computation shows.
        assert!(x(50_000).is_ok());
        assert!(x(150_000).is_ok());
        assert!(x(300_000).is_ok());
    }
}

/// tests/money/good/literal_parsing_fr.catala_fr, `€` written `EUR`.
mod money_literal_parsing_fr {
    use super::*;
    rustala_fr! {
      déclaration champ_d_application A:
        résultat x contenu argent
        résultat y contenu argent

      champ_d_application A:
        définition x égal à 0,15 EUR * 2,0
        définition y égal à -0,3 EUR
        assertion x = -y
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!(out.x, Money::from_cents(30));
        assert_eq!(out.y, Money::from_cents(-30));
    }
}

/// tests/typing/good/type_tokens.catala_fr
mod typing_type_tokens {
    use super::*;
    rustala_fr! {
      déclaration énumération TypePensionRetraiteRente:
        -- PensionsRetraitesRentes

      déclaration champ_d_application TraitementsSalairesDéclarant:
        interne abattement_selon_158_5_a contenu booléen
          dépend de type_retraite contenu TypePensionRetraiteRente

      champ_d_application TraitementsSalairesDéclarant:
        définition abattement_selon_158_5_a de type_retraite égal à vrai
    }

    #[test]
    fn catala() {
        // Catala's test only type-checks the program.
        assert!(traitements_salaires_déclarant(&TraitementsSalairesDéclarantIn {}).is_ok());
        let _ = TypePensionRetraiteRente::PensionsRetraitesRentes;
    }
}

/// French literals: decimal commas, tuples, euros with spaces between
/// thousands, and more keywords than Catala's French tests use.
mod literals {
    use super::*;
    rustala_fr! {
      déclaration structure Paire:
        donnée a contenu entier
        donnée b contenu entier

      déclaration champ_d_application Littéraux:
        entrée montants contenu liste de argent
        résultat d contenu décimal
        résultat t contenu (entier, entier)
        résultat gros contenu argent
        résultat centimes contenu argent
        résultat total contenu argent
        résultat aucun contenu booléen
        résultat paire contenu Paire
        résultat trié contenu liste de entier
        résultat premier contenu optionnel de argent

      champ_d_application Littéraux:
        définition d égal à 0,5 + 1,25
        définition t égal à (0, 5)
        définition gros égal à 1 234 567 EUR
        définition centimes égal à 1 234,56 EUR
        définition total égal à
          combine tout m parmi montants dans acc initialement 0 EUR avec acc + m
        définition aucun égal à
          non (existe m parmi montants tel que m > 1 000 000 EUR) et
          (pour tout m parmi montants on a m >= 0 EUR)
        définition paire égal à
          Paire { -- a: 1 -- b: 2 } mais en remplaçant { -- b: nombre de montants }
        définition trié égal à trie [3; 1; 2] par ordre décroissant
        définition premier égal à
          contenu de m parmi montants tel que m > 10 EUR
    }

    #[test]
    fn literals() {
        let out = littéraux(&LittérauxIn { montants: vec![Money::from_units(5), Money::from_units(20)] }).unwrap();
        assert_eq!(out.d, "1.75".parse().unwrap());
        assert_eq!(out.t, (0.into(), 5.into()));
        assert_eq!(out.gros, Money::from_units(1_234_567));
        assert_eq!(out.centimes, Money::from_cents(123_456));
        assert_eq!(out.total, Money::from_units(25));
        assert!(out.aucun);
        assert_eq!(out.paire, Paire { a: 1.into(), b: 2.into() });
        assert_eq!(out.trié, vec![3.into(), 2.into(), 1.into()]);
        assert_eq!(out.premier, Some(Money::from_units(20)));
    }
}

/// tests/date/good/jour_de_la_semaine.catala_fr
mod date_jour_de_la_semaine {
    use super::*;
    rustala_fr! {
      déclaration champ_d_application S:
        résultat lundi contenu Date.Jour_de_la_semaine
        résultat mardi contenu Date.Jour_de_la_semaine
        résultat mercredi contenu Date.Jour_de_la_semaine
        résultat samedi contenu Date.Jour_de_la_semaine
        résultat dimanche contenu Date.Jour_de_la_semaine

      champ_d_application S:
        définition lundi égal à Date.jour_de_la_semaine de |2026-03-23|
        définition mardi égal à Date.jour_de_la_semaine de |2026-03-24|
        définition mercredi égal à Date.jour_de_la_semaine de |2026-03-25|
        définition samedi égal à Date.jour_de_la_semaine de |2026-03-28|
        définition dimanche égal à Date.jour_de_la_semaine de |2026-03-29|
    }

    #[test]
    fn catala() {
        use rustala::runtime::stdlib::date::DayOfWeek;
        let out = s(&SIn {}).unwrap();
        assert_eq!(
            [out.lundi, out.mardi, out.mercredi, out.samedi, out.dimanche],
            [DayOfWeek::Monday, DayOfWeek::Tuesday, DayOfWeek::Wednesday, DayOfWeek::Saturday, DayOfWeek::Sunday]
        );
    }
}

/// The French names of the standard library: modules, functions,
/// constructors and structure fields.
mod stdlib_names {
    use super::*;
    rustala_fr! {
      déclaration champ_d_application Noms:
        résultat ma contenu MoisAnnée.MoisAnnée
        résultat le_mois contenu Date.Mois
        résultat année contenu entier
        résultat p contenu Période.Période
        résultat jours contenu durée
        résultat plafonné contenu argent
        résultat arrondi_excès contenu décimal
        résultat dernier contenu optionnel de entier
        résultat inversée contenu liste de entier
        résultat est_mars contenu booléen

      champ_d_application Noms:
        définition ma égal à MoisAnnée.depuis_date de |2000-03-15|
        définition le_mois égal à ma.nom_mois
        définition année égal à ma.année
        définition p égal à Période.depuis_mois_et_année de Mars, 2000
        définition jours égal à Période.durée de p
        définition plafonné égal à Argent.plafond de 150 EUR, 100 EUR
        définition arrondi_excès égal à Décimal.arrondi_par_excès de 2,1
        définition dernier égal à Liste.dernier_élément de [1; 2; 3]
        définition inversée égal à Liste.inverse de Liste.séquence de 1, 3
        définition est_mars égal à le_mois = Mars et p.début = |2000-03-01|
    }

    #[test]
    fn names() {
        let out = noms(&NomsIn {}).unwrap();
        assert_eq!(out.année, 2000.into());
        assert_eq!(out.plafonné, Money::from_units(100));
        assert_eq!(out.arrondi_excès, "3.0".parse().unwrap());
        assert_eq!(out.dernier, Some(3.into()));
        assert_eq!(out.inversée, vec![3.into(), 2.into(), 1.into()]);
        assert!(out.est_mars);
    }
}

/// tests/json/good/alltypes_fr.catala_fr writes `Période` alone for the
/// type `Période.Période`, and builds one with `Période { -- début ... }`.
mod period_without_module {
    use super::*;
    rustala_fr! {
      déclaration structure S:
        donnée p contenu optionnel de Période

      déclaration champ_d_application A:
        résultat s contenu S
        résultat fin_p contenu date

      champ_d_application A:
        définition s égal à S { -- p: Présent contenu Période { -- début: |2001-01-01| -- fin: |2001-07-01| } }
        définition fin_p égal à
          selon s.p sous forme
          -- Présent contenu p : p.fin
          -- Absent : |2000-01-01|
    }

    #[test]
    fn period() {
        // derived: the period's end.
        assert_eq!(a(&AIn {}).unwrap().fin_p, Date::new(2001, 7, 1).unwrap());
    }
}

/// A program's own `Période`, with its own `année`, hides the standard
/// library's names.
mod own_period {
    use super::*;
    rustala_fr! {
      déclaration structure Période:
        donnée année contenu entier

      déclaration champ_d_application A:
        résultat a contenu entier

      champ_d_application A:
        définition a égal à (Période { -- année: 2020 }).année
    }

    #[test]
    fn own() {
        // derived: the field's value.
        assert_eq!(a(&AIn {}).unwrap().a, 2020.into());
    }
}
