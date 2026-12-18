//! catala-examples' dotation_globale_fonctionnement (FPIC), transpiled by
//! catala2rustala (PR 25) from tests/tests_fpic.catala_fr with `--modules`,
//! at CatalaLang/catala-examples HEAD of 2026-12-18. The external module
//! Logarithme is written by hand in Rust below, after its OCaml version.

#![allow(non_snake_case, non_camel_case_types, dead_code, mixed_script_confusables, uncommon_codepoints)]


/// logarithme.catala_fr
pub mod logarithme {
    use rustala::rustala;

    // Hand-written in Rust after catala-examples'
    // dotation_globale_fonctionnement/ocaml/logarithme.ml: the base-10
    // logarithm by Taylor series in exact rationals, as there.
    use rustala::runtime::ops::{add, decimal_of, div, mul, sub, Compare, Site};
    use rustala::runtime::Rounding;
    use rustala::{Decimal, Error, Integer};

    fn site() -> Site {
        Site::new(Rounding::Abort, file!(), line!())
    }

    fn int(n: i64) -> Decimal {
        decimal_of(&Integer::from(n))
    }

    const NUMBER_OF_TAYLOR_SERIES_TERMS: i64 = 500;

    fn ln_approx_between_1_and_2(x: &Decimal) -> Result<Decimal, Error> {
        let mut acc = int(0);
        let mut power_acc = int(1);
        let x_minus_one = sub(x, &int(1), site())?;
        for k in 1..=NUMBER_OF_TAYLOR_SERIES_TERMS {
            power_acc = mul(&power_acc, &x_minus_one, site())?;
            let new_term = div(&power_acc, &int(k), site())?;
            acc = if k % 2 == 0 { sub(&acc, &new_term, site())? } else { add(&acc, &new_term, site())? };
        }
        Ok(acc)
    }

    fn ln_approx(x: &Decimal) -> Result<Decimal, Error> {
        let mut small_x = x.clone();
        let mut log_2_of_x = 0;
        while small_x.compare(&int(2), site())?.is_ge() {
            small_x = div(&small_x, &int(2), site())?;
            log_2_of_x += 1;
        }
        let ln_2: Decimal = "0.693147180559945309417232121458176568075500134360255254120680009493393621969694715605863326996418687"
            .parse()
            .unwrap();
        add(&mul(&int(log_2_of_x), &ln_2, site())?, &ln_approx_between_1_and_2(&small_x)?, site())
    }

    #[allow(non_snake_case)]
    pub fn base_10_précision_cent_millionième(x: Decimal) -> Result<Decimal, Error> {
        if x.compare(&int(1), site())?.is_lt() {
            return Err(Error::AssertionFailed {
                message: Some("La fonction de logarithme n'accepte que des valeurs supérieures à 1."),
                file: file!(),
                line: line!(),
            });
        }
        div(&ln_approx(&x)?, &ln_approx(&int(10))?, site())
    }

    rustala! {
      > Module Logarithme external
      // > Module Logarithme externe
      //

      metadata {
      declaration base_10_précision_cent_millionième
        content decimal
        depends on x content decimal
      }
    }
}

/// fpic_loi.catala_fr
pub mod fpic_loi {
    use rustala::rustala;

    rustala! {
      > Module Fpic_loi
      > Using Logarithme
      // > Module Fpic_loi
      //
      // # Prologue
      //
      // > Usage de Logarithme
      //

      metadata {
      declaration scope PotentielFinancierAgrégéParHabitant:
        input population_L2334_2 content integer
        input potentiel_financier_agrégé_L2334_4 content money
        internal coefficient_logarithmique_R2336_1 content decimal
        output potentiel_financier_agrégé_par_habitant_L2336_2_III content money
      }
      ///
      /// # Code général des collectivités territoriales
      ///
      /// ## Partie législative
      ///
      /// ### DEUXIÈME PARTIE : LA COMMUNE
      ///
      /// #### LIVRE III : FINANCES COMMUNALES
      ///
      /// ##### TITRE III : RECETTES
      ///
      /// ###### CHAPITRE VI : Péréquation des ressources
      ///
      /// ####### Article L2336-2 | LEGIARTI000051731929
      ///
      /// I. – A compter de 2012, le potentiel fiscal agrégé d'un ensemble intercommunal
      /// est déterminé en additionnant les montants suivants :
      ///
      /// 1° Le produit déterminé par l'application aux bases d'imposition communales de
      /// la taxe d'habitation sur les résidences secondaires et de la taxe foncière sur
      /// les propriétés non bâties du taux moyen national d'imposition à chacune de ces
      /// taxes ;
      ///
      /// 1° bis Le produit déterminé par l'application aux bases communales d'imposition
      /// de taxe foncière sur les propriétés bâties de la somme des taux de taxe foncière
      /// sur les propriétés bâties communal et départemental appliqués sur le territoire
      /// de la commune en 2020 multipliée par le coefficient correcteur mentionné au B du
      /// IV de l'article 16 de la loi n° 2019-1479 du 28 décembre 2019 de finances pour
      /// 2020 ;
      ///
      /// 1° ter Le produit déterminé par l'application aux bases communales d'imposition
      /// de taxe foncière sur les propriétés bâties de la différence entre le taux moyen
      /// national d'imposition de cette taxe et la somme des taux de taxe foncière sur
      /// les propriétés bâties communal et départemental appliqués sur le territoire de
      /// la commune en 2020 ;
      ///
      /// 1° quater (Abrogé) ;
      ///
      /// 2° La somme :
      ///
      /// a) Du produit déterminé par l'application aux bases d'imposition communales de
      /// cotisation foncière des entreprises du taux moyen national d'imposition à cette
      /// taxe ;
      ///
      /// b) Et des produits des impositions forfaitaires sur les entreprises de réseaux,
      /// de la taxe additionnelle à la taxe foncière sur les propriétés non bâties prévus
      /// aux articles 1379 et 1379-0 bis du code général des impôts, ainsi que de la taxe
      /// sur les surfaces commerciales prévue au 6° de l'article L. 2331-3 du présent
      /// code perçus par le groupement et ses communes membres ;
      ///
      /// 3° La somme des montants positifs ou négatifs résultant de l'application des 1.1
      /// et 2.1 de l'article 78 de la loi n° 2009-1673 du 30 décembre 2009 de finances
      /// pour 2010, y compris les montants prévus au VIII du même 2.1, perçus ou
      /// supportés par le groupement et ses communes membres l'année précédente ;
      ///
      /// 4° La somme des produits perçus par le groupement et ses communes membres au
      /// titre des prélèvements sur le produit brut des jeux mentionnés aux articles L.
      /// 2333-54 à L. 2333-56 du présent code, et des produits perçus par les communes au
      /// titre de la contribution sur les eaux minérales prévue à l'article 1582 du code
      /// général des impôts, de la majoration prévue à l'article 1407 ter du même code,
      /// de l'imposition forfaitaire prévue à l'article 1519 A dudit code et de la taxe
      /// additionnelle à la taxe sur les installations nucléaires de base prévue au VI de
      /// l'article 43 de la loi de finances pour 2000 (n° 99-1172 du 30 décembre 1999) ;
      ///
      /// 4° bis La somme des produits, constatés dans le compte financier unique afférent
      /// à l'avant-dernier exercice, perçus par les communes membres au titre de la
      /// redevance des mines mentionnée à l'article 1519 du code général des impôts et de
      /// la taxe locale sur la publicité extérieure prévue à l'article L. 2333-6 du
      /// présent code ;
      ///
      /// 4° ter La somme, divisée par trois, des produits perçus par les communes membres
      /// au titre de la taxe additionnelle aux droits d'enregistrement ou à la taxe de
      /// publicité foncière exigibles sur les mutations à titre onéreux prévue à
      /// l'article 1584 du code général des impôts et au titre du fonds de péréquation
      /// prévu à l'article 1595 bis du même code au cours de la pénultième année et des
      /// deux années précédentes ;
      ///
      /// 5° Les montants perçus l'année précédente par les communes appartenant au
      /// groupement au titre de leur part de la dotation forfaitaire définie au 3° du I
      /// de l'article L. 2334-7 du présent code et indexée, à compter de 2014, sur le
      /// taux d'évolution de la dotation forfaitaire de la commune l'année précédant la
      /// répartition, hors le montant correspondant à la compensation prévue au 2° bis du
      /// II de l'article 1648 B du code général des impôts, dans sa rédaction antérieure
      /// à la loi de finances pour 2004 (n° 2003-1311 du 30 décembre 2003), et par le
      /// groupement au titre de la dotation de compensation prévue à l'article L.
      /// 5211-28-1 du présent code, hors le montant correspondant à la compensation
      /// prévue au 2° bis du II de l'article 1648 B du code général des impôts, dans sa
      /// rédaction antérieure à la loi de finances pour 2004 précitée.
      ///
      /// 6° La fraction du produit net de la taxe sur la valeur ajoutée prévue au B du V
      /// de l'article 16 de la loi n° 2019-1479 du 28 décembre 2019 de finances pour 2020
      /// perçue par le groupement l'année précédente ;
      ///
      /// 7° La somme des produits perçus par le groupement et ses communes membres
      /// l'année précédente au titre du prélèvement sur les recettes de l'Etat prévu au
      /// III de l'article 29 de la loi n° 2020-1721 du 29 décembre 2020 de finances pour
      /// 2021\. La part du prélèvement compensant la perte de recettes de taxe foncière
      /// sur les propriétés bâties résultant des dispositions du 1° du I du même article
      /// 29 prise en compte est, pour chaque commune, multipliée par le coefficient
      /// mentionné au B du IV de l'article 16 de la loi n° 2019-1479 du 28 décembre 2019
      /// de finances pour 2020 ;
      ///
      /// 8° La somme des produits perçus par le groupement et ses communes membres
      /// l'année précédente au titre de la fraction du produit net de la taxe sur la
      /// valeur ajoutée perçue en application des A à C du XXIV de l'article 55 de la loi
      /// n° 2022-1726 du 30 décembre 2022 de finances pour 2023.
      ///
      /// Les bases retenues sont les bases brutes de la dernière année dont les résultats
      /// sont connus servant à l'assiette des impositions communales. Les produits
      /// retenus sont, sauf mention contraire, les produits bruts de la dernière année
      /// dont les résultats sont connus. Les taux moyens nationaux retenus sont ceux
      /// constatés lors de la dernière année dont les résultats sont connus. Pour les
      /// communes membres de la métropole de Lyon, le taux départemental d'imposition à
      /// la taxe foncière sur les propriétés bâties s'entend du taux de taxe foncière sur
      /// les propriétés bâties adopté en 2014 par le département du Rhône.
      ///
      /// Le potentiel financier agrégé d'un ensemble intercommunal est égal à son
      /// potentiel fiscal agrégé, majoré de la somme des dotations forfaitaires définies
      /// à l'article L. 2334-7 du présent code perçues par les communes membres l'année
      /// précédente, hors la part mentionnée au 3° du I du même article L. 2334-7 et
      /// indexée à compter de 2014 sur le taux d'évolution de la dotation forfaitaire de
      /// la commune l'année précédant la répartition. Il est également majoré du montant
      /// perçu par les communes membres l'année précédente au titre de la dotation en
      /// faveur des communes nouvelles prévue à l'article L. 2113-22-1. Il est minoré, le
      /// cas échéant, des minorations mentionnées à l'article L. 2334-7-3.
      ///
      /// Le potentiel fiscal et le potentiel financier des communes n'appartenant à aucun
      /// établissement public de coopération intercommunale à fiscalité propre sont
      /// calculés selon les modalités définies à l'article L. 2334-4.
      ///
      /// II. – Pour les ensembles intercommunaux et les communes n'appartenant à aucun
      /// groupement à fiscalité propre de la région d'Ile-de-France, le potentiel
      /// financier agrégé ou le potentiel financier est minoré ou majoré, respectivement,
      /// de la somme des montants prélevés ou perçus l'année précédente par les communes
      /// en application des articles L. 2531-13 et L. 2531-14.
      ///
      /// III. – Le potentiel financier agrégé par habitant d'un ensemble intercommunal et
      /// le potentiel financier par habitant d'une commune n'appartenant à aucun
      /// groupement à fiscalité propre sont égaux, respectivement, au potentiel financier
      /// agrégé de l'ensemble intercommunal et au potentiel financier de la commune
      /// calculés selon les modalités de l'article L. 2334-4, divisés par le nombre
      /// d'habitants constituant la population de cet ensemble ou de la commune, corrigé
      /// par un coefficient logarithmique dont la valeur varie de 1 à 2 en fonction de la
      /// population de l'ensemble ou de la commune dans des conditions fixées par décret
      /// en Conseil d'Etat.
      ///

      scope PotentielFinancierAgrégéParHabitant:
        definition potentiel_financier_agrégé_par_habitant_L2336_2_III equals
          potentiel_financier_agrégé_L2334_4
          / (decimal of population_L2334_2 * coefficient_logarithmique_R2336_1)
      ///
      /// IV. – Le potentiel financier agrégé moyen par habitant est égal à la somme des
      /// potentiels financiers agrégés des ensembles intercommunaux et des potentiels
      /// financiers des communes n'appartenant à aucun groupement à fiscalité propre
      /// rapportée à la somme des populations des ensembles intercommunaux et des
      /// communes n'appartenant à aucun groupement à fiscalité propre, corrigées par les
      /// coefficients définis au III.
      ///
      /// V. – L'effort fiscal d'un ensemble intercommunal est déterminé par le rapport
      /// entre :
      ///
      /// 1° D'une part, la somme des produits des impôts définis au 1° de l'article L.
      /// 2334-5, perçus par l'établissement public de coopération intercommunale à
      /// fiscalité propre et ses communes membres ;
      ///
      /// 2° D'autre part, la part du potentiel fiscal agrégé mentionnée aux 1° à 1° ter
      /// du I du présent article.
      ///
      /// Les bases et les produits pris en compte le sont dans les conditions prévues au
      /// quinzième alinéa du I.
      ///
      /// L'effort fiscal d'une commune n'appartenant à aucun établissement public de
      /// coopération intercommunale à fiscalité propre est calculé dans les conditions
      /// prévues aux six premiers alinéas de l'article L. 2334-5.
      ///
      /// VI. – L'effort fiscal moyen est égal à la somme des produits des impôts tels que
      /// définis au 1° de l'article L. 2334-5, perçus par les ensembles intercommunaux et
      /// les communes n'appartenant à aucun établissement public de coopération
      /// intercommunale à fiscalité propre, rapportée à la somme des montants pris en
      /// compte au dénominateur du calcul de leur effort fiscal.
      ///
      /// VII.-En cas de division d'une commune n'appartenant à aucun groupement à
      /// fiscalité propre, les indicateurs financiers prévus au présent article
      /// applicables aux communes n'appartenant à aucun groupement à fiscalité propre
      /// issues de la division sont ceux calculés pour l'ancienne commune l'année
      /// précédant la division, répartis entre elles au prorata de leur population.
      ///
      /// Les autres critères utilisés pour la répartition du fonds applicables aux
      /// communes n'appartenant à aucun groupement à fiscalité propre issues de la
      /// division d'une commune n'appartenant à aucun groupement à fiscalité propre sont
      /// ceux retenus pour l'ancienne commune l'année précédant la division, répartis
      /// entre elles au prorata de leur population.
      ///
      /// En cas de division d'un établissement public de coopération intercommunale à
      /// fiscalité propre, les indicateurs financiers prévus au présent article
      /// applicables aux ensembles intercommunaux issus de la division sont ceux calculés
      /// pour l'ancien ensemble intercommunal l'année précédant la division, répartis
      /// entre eux au prorata de leur population.
      ///
      /// Les autres critères utilisés pour la répartition du fonds applicables aux
      /// ensembles intercommunaux issus de la division d'un établissement public de
      /// coopération intercommunale à fiscalité propre sont ceux retenus pour l'ancien
      /// ensemble intercommunal l'année précédant la division, répartis entre eux au
      /// prorata de leur population.
      ///
      /// Les quatre premiers alinéas du présent VII sont applicables tant qu'il n'existe
      /// pas de données relatives au périmètre des nouvelles communes ou des nouveaux
      /// établissements publics de coopération intercommunale à fiscalité propre
      /// disponibles dans les conditions légales et réglementaires prévues pour la prise
      /// en compte de chacune de ces données.
      ///
      /// NOTA :
      ///
      /// Conformément au B du VII de l'article 110 de la loi n° 2025-127 du 14 février
      /// 2025, les dispositions issues du I de l'article précité, à l'exception du b du
      /// 8°, et des II à VI s'appliquent à compter des impositions établies au titre de
      /// l'année 2025.
      ///
      /// Conformément à l'article 12 de l'ordonnance n° 2025-526 du 12 juin 2025, les
      /// dispositions de ladite ordonnance s'appliquent à compter de l'exercice
      /// budgétaire 2026.
      ///
      /// ## Partie réglementaire
      ///
      /// ### DEUXIEME PARTIE : LA COMMUNE
      ///
      /// #### LIVRE III : FINANCES COMMUNALES
      ///
      /// ##### TITRE III : RECETTES
      ///
      /// ###### CHAPITRE VI : Avances et emprunts
      ///
      /// ####### CHAPITRE VI : Péréquation des ressources
      ///
      /// ######## Article R2336-1 | LEGIARTI000051639808
      ///
      /// I. - Pour l'application des III et IV de l'article L. 2336-2 et du I de
      /// l'article L. 2336-5, le coefficient logarithmique varie en fonction de la
      /// population déterminée en application de l'article L. 2334-2 dans les conditions
      /// suivantes :
      ///
      /// 1° Si la population est inférieure ou égale à 7 500 habitants, le coefficient
      /// est égal à 1 ;
      ///

      scope PotentielFinancierAgrégéParHabitant:
        definition coefficient_logarithmique_R2336_1
        under condition population_L2334_2 <= 7500
        consequence equals
          1.0
      ///
      /// 2° Si la population est supérieure à 7 500 habitants et inférieure à 500 000
      /// habitants, le coefficient est égal à 1 + 0,54827305 × log (population/7500) ;
      ///

      scope PotentielFinancierAgrégéParHabitant:
        definition coefficient_logarithmique_R2336_1
        under condition population_L2334_2 > 7500 and population_L2334_2 <= 500000
        consequence equals
          // Cette formule est bien continue avec les valeurs avant 7500 habitants et
          // après 500000 habitants. Cependant, le calcul n'est précis qu'avec 8 chiffres
          // significatifs. C'est donc la précision requise pour notre fonction qui approxime
          // le logarithme.
          1.0
          + 0.54827305
            * (
              Logarithme.base_10_précision_cent_millionième of
                ((decimal of population_L2334_2) / 7500.0)
            )
      ///
      /// 3° Si la population est égale ou supérieure à 500 000 habitants, le coefficient
      /// est égal à 2.
      ///

      scope PotentielFinancierAgrégéParHabitant:
        definition coefficient_logarithmique_R2336_1
        under condition population_L2334_2 > 500000
        consequence equals
          2.0
      //
      // II. - Pour l'application du 2° du V de l'article L. 2336-2, le taux moyen
      // national d'imposition d'une taxe correspond à la somme du taux moyen national
      // d'imposition communale et du taux moyen national d'imposition des établissements
      // publics de coopération intercommunale à fiscalité propre de cette taxe.
      //
      // IV. - Pour l'application du VII de l'article L. 2336-2 :
      //
      // 1° La population des communes est celle résultant du recensement mentionné au
      // premier alinéa de l'article L. 2334-2 au titre de l'année civile suivant la
      // publication de l'arrêté du représentant de l'Etat prononçant la modification des
      // limites territoriales de la commune et la population des établissements publics
      // de coopération intercommunale correspond à la somme des populations totales des
      // communes qu'ils regroupent l'année civile suivant la publication de l'arrêté du
      // représentant de l'Etat prononçant la division de l'établissement public de
      // coopération intercommunale ;
      //
      // 2° Ces dispositions sont également applicables aux divisions de communes
      // résultant de l'annulation juridictionnelle d'une décision de fusion de communes
      // et aux divisions d'établissements publics de coopération intercommunale à
      // fiscalité propre résultant de l'annulation juridictionnelle d'une décision de
      // fusion ou de création d'un établissement public de coopération intercommunale à
      // fiscalité propre.
    }
}

/// tests_fpic.catala_fr
pub mod program {
    use rustala::rustala;

    rustala! {
      > Using Fpic_loi
      // > Usage de Fpic_loi
      ///

      /* #[test] */
      declaration scope Test1:
        output calcul content Fpic_loi.PotentielFinancierAgrégéParHabitant

      scope Test1:
        definition calcul equals
          output of Fpic_loi.PotentielFinancierAgrégéParHabitant with {
            -- population_L2334_2: 56351
            -- potentiel_financier_agrégé_L2334_4: $2,699,121.00
          }

        assertion calcul.potentiel_financier_agrégé_par_habitant_L2336_2_III = $32.36
    }
}

#[test]
fn test1() {
    // Catala: assertion calcul.potentiel_financier_agrégé_par_habitant_L2336_2_III = 32,36 €
    program::test1(&program::Test1In {}).unwrap();
}
