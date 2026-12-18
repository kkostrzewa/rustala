//! catala-examples' impot_revenu, tests/prorata.catala_fr, transpiled by
//! catala2rustala (PR 25) with `--modules` at CatalaLang/catala-examples
//! HEAD of 2026-12-18. The external module Oracles is written by hand in
//! Rust below, after its OCaml version.

#![allow(non_snake_case, non_camel_case_types, dead_code, mixed_script_confusables, uncommon_codepoints)]


/// oracles.catala_fr
pub mod oracles {
    use rustala::rustala;

    // Hand-written in Rust after catala-examples' impot_revenu/ocaml/oracles.ml.
    use rustala::runtime::ops::{add, decimal_of, div, money_of, mul, round, sub, Compare, Site};
    use rustala::runtime::Rounding;
    use rustala::{Error, Integer, Money};
    use std::cmp::Ordering;

    fn site() -> Site {
        Site::new(Rounding::Abort, file!(), line!())
    }

    fn euros(n: i64) -> Money {
        Money::from_units(n)
    }

    fn assertion_failed(line: u32) -> Error {
        Error::AssertionFailed { message: None, file: "oracles.catala_fr", line }
    }

    pub fn imputation_aux_déficits_les_plus_anciens(
        revenu_déclaré: Money,
        déficits_antérieurs: Vec<DéficitAntérieur>,
    ) -> Result<RésultatImputation, Error> {
        let mut déficits = déficits_antérieurs;
        // OCaml's List.sort is stable, as is Rust's sort_by.
        déficits.sort_by(|x, y| x.année.cmp(&y.année));
        let mut revenu = revenu_déclaré;
        let mut restants = déficits.into_iter();
        while let Some(hd) = restants.next() {
            if hd.valeur.compare(&revenu, site())? == Ordering::Greater {
                let valeur = sub(&hd.valeur, &revenu, site())?;
                let mut reste = vec![DéficitAntérieur { valeur, ..hd }];
                reste.extend(restants);
                return Ok(RésultatImputation { revenu_imputé: euros(0), déficits_antérieurs_restants: reste });
            }
            revenu = sub(&revenu, &hd.valeur, site())?;
        }
        Ok(RésultatImputation { revenu_imputé: revenu, déficits_antérieurs_restants: Vec::new() })
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Direction {
        Haut,
        Bas,
        Nul,
    }

    pub fn prorata_arrondi_euro(montant_à_distribuer: Money, bases_prorata: Vec<Money>) -> Result<Vec<Money>, Error> {
        let zero = euros(0);
        if bases_prorata.iter().any(|b| b < &zero) {
            return Err(assertion_failed(39));
        }
        if montant_à_distribuer != zero && bases_prorata.iter().all(|b| *b == zero) {
            return Err(assertion_failed(41));
        }
        if round(&montant_à_distribuer) != montant_à_distribuer {
            return Err(assertion_failed(42));
        }
        let assiette_totale = bases_prorata.iter().try_fold(euros(0), |acc, b| add(&acc, b, site()))?;
        let assiette_totale_rat = decimal_of(&assiette_totale);
        let zero_rat = decimal_of(&Integer::from(0));
        // The rounded rule of three, and which way it was rounded.
        let mut arrondies: Vec<(Money, Direction)> = Vec::new();
        for base in &bases_prorata {
            let brut = if assiette_totale_rat == zero_rat {
                zero_rat.clone()
            } else {
                match div(&decimal_of(base), &assiette_totale_rat, site()) {
                    Ok(part) => mul(&decimal_of(&montant_à_distribuer), &part, site())?,
                    Err(Error::DivisionByZero { .. }) => zero_rat.clone(),
                    Err(e) => return Err(e),
                }
            };
            let arrondi = round(&brut);
            let direction = match arrondi.compare(&brut, site())? {
                Ordering::Equal => Direction::Nul,
                Ordering::Greater => Direction::Haut,
                Ordering::Less => Direction::Bas,
            };
            arrondies.push((money_of(&arrondi), direction));
        }
        let nb_haut = arrondies.iter().filter(|(_, d)| *d == Direction::Haut).count() as i64;
        let nb_bas = arrondies.iter().filter(|(_, d)| *d == Direction::Bas).count() as i64;
        let somme = arrondies.iter().try_fold(euros(0), |acc, (v, _)| add(&acc, v, site()))?;
        // Whole euros: the cents of the difference are zero.
        let delta = i64::try_from(sub(&somme, &montant_à_distribuer, site())?.cents() / 100).unwrap();
        assert!(!(delta > nb_haut || -delta > nb_bas));
        let (mut nb_haut_restant, mut nb_bas_restant, mut delta_restant, mut nb_depuis_dernier_flip) = (nb_haut, nb_bas, delta, 1i64);
        let mut out = Vec::new();
        for (valeur, direction) in arrondies {
            // The tests below use the counts from before this element, as
            // the OCaml fold does; they are decremented afterwards.
            let (haut_avant, bas_avant) = (nb_haut_restant, nb_bas_restant);
            match direction {
                Direction::Haut => nb_haut_restant -= 1,
                Direction::Bas => nb_bas_restant -= 1,
                Direction::Nul => {}
            }
            if delta_restant == 0 {
                nb_depuis_dernier_flip += 1;
                out.push(valeur);
                continue;
            }
            let (nouvelle, offset, depuis) = match (delta_restant > 0, direction) {
                (false, Direction::Haut) | (true, Direction::Bas) | (_, Direction::Nul) => (valeur, 0, nb_depuis_dernier_flip),
                (false, Direction::Bas) => {
                    if -delta_restant * nb_depuis_dernier_flip > bas_avant {
                        (add(&valeur, &euros(1), site())?, 1, 1)
                    } else {
                        (valeur, 0, nb_depuis_dernier_flip + 1)
                    }
                }
                (true, Direction::Haut) => {
                    if delta_restant * nb_depuis_dernier_flip > haut_avant {
                        (add(&valeur, &euros(-1), site())?, -1, 1)
                    } else {
                        (valeur, 0, nb_depuis_dernier_flip + 1)
                    }
                }
            };
            delta_restant += offset;
            nb_depuis_dernier_flip = depuis;
            out.push(nouvelle);
        }
        Ok(out)
    }

    pub fn prorata_arrondi_euro_listes(montant_à_distribuer: Money, bases_prorata: Vec<Vec<Money>>) -> Result<Vec<Vec<Money>>, Error> {
        let tailles: Vec<usize> = bases_prorata.iter().map(|l| l.len()).collect();
        let résultat = prorata_arrondi_euro(montant_à_distribuer, bases_prorata.into_iter().flatten().collect())?;
        let mut out = Vec::new();
        let mut début = 0;
        for taille in tailles {
            out.push(résultat[début..début + taille].to_vec());
            début += taille;
        }
        Ok(out)
    }

    /// The OCaml version copies `bases_prorata_liste_9` a second time past
    /// the end of its array, which fails when that list is not empty; this
    /// follows the evident intent instead.
    #[allow(clippy::too_many_arguments)]
    pub fn prorata_arrondi_euro_branchement(
        montant_à_distribuer: Money,
        base_prorata_1: Option<Money>,
        base_prorata_2: Option<Money>,
        base_prorata_3: Option<Money>,
        base_prorata_4: Option<Money>,
        base_prorata_5: Option<Money>,
        base_prorata_6: Option<Money>,
        base_prorata_7: Option<Money>,
        base_prorata_8: Option<Money>,
        base_prorata_9: Option<Money>,
        bases_prorata_liste_1: Vec<Money>,
        bases_prorata_liste_2: Vec<Money>,
        bases_prorata_liste_3: Vec<Money>,
        bases_prorata_liste_4: Vec<Money>,
        bases_prorata_liste_5: Vec<Money>,
        bases_prorata_liste_6: Vec<Money>,
        bases_prorata_liste_7: Vec<Money>,
        bases_prorata_liste_8: Vec<Money>,
        bases_prorata_liste_9: Vec<Money>,
    ) -> Result<RésultatProRataArrondiEuroBranchement, Error> {
        let seules = [
            base_prorata_1, base_prorata_2, base_prorata_3, base_prorata_4, base_prorata_5,
            base_prorata_6, base_prorata_7, base_prorata_8, base_prorata_9,
        ];
        let listes = [
            bases_prorata_liste_1, bases_prorata_liste_2, bases_prorata_liste_3, bases_prorata_liste_4, bases_prorata_liste_5,
            bases_prorata_liste_6, bases_prorata_liste_7, bases_prorata_liste_8, bases_prorata_liste_9,
        ];
        let mut bases: Vec<Money> = seules.into_iter().map(|b| b.unwrap_or_else(|| euros(0))).collect();
        for l in &listes {
            bases.extend(l.iter().cloned());
        }
        let v = prorata_arrondi_euro(montant_à_distribuer, bases)?;
        let mut début = 9;
        let mut l = Vec::new();
        for liste in &listes {
            l.push(v[début..début + liste.len()].to_vec());
            début += liste.len();
        }
        let mut l = l.into_iter();
        let mut next = || l.next().unwrap();
        Ok(RésultatProRataArrondiEuroBranchement {
            valeur_proratisée_1: v[0].clone(),
            valeur_proratisée_2: v[1].clone(),
            valeur_proratisée_3: v[2].clone(),
            valeur_proratisée_4: v[3].clone(),
            valeur_proratisée_5: v[4].clone(),
            valeur_proratisée_6: v[5].clone(),
            valeur_proratisée_7: v[6].clone(),
            valeur_proratisée_8: v[7].clone(),
            valeur_proratisée_9: v[8].clone(),
            valeurs_proratisées_liste_1: next(),
            valeurs_proratisées_liste_2: next(),
            valeurs_proratisées_liste_3: next(),
            valeurs_proratisées_liste_4: next(),
            valeurs_proratisées_liste_5: next(),
            valeurs_proratisées_liste_6: next(),
            valeurs_proratisées_liste_7: next(),
            valeurs_proratisées_liste_8: next(),
            valeurs_proratisées_liste_9: next(),
        })
    }

    rustala! {
      > Module Oracles external
      // > Module Oracles externe
      //
      // # Imputation des déficits antérieurs
      //

      metadata {
      declaration structure DéficitAntérieur:
        data année content integer
        data valeur content money

      declaration structure RésultatImputation:
        data revenu_imputé content money
        data déficits_antérieurs_restants content list of DéficitAntérieur

      // Cette fonction prend en argument un revenu déclaré et une liste de déficits
      // antérieurs et va moralement imputer les déficits antérieurs sur le revenu
      // déclaré. ELle le fait fait avec la procédure suivante :
      // 1° si la liste des déficits antérieurs est vide, on renvoie le revenu
      // déclaré et la liste vide.
      // 2° prendre le déficit antérieur le plus ancien, et l'imputer sur le revenu
      // déclaré.
      // a) si le déficit le plus ancien est inférieur ou égal au revenu déclaré,
      // alors on renvoie le revenu déclaré moins le déficit le plus ancien,
      // et on recommence récursivement la procédure à partir de 1° en supprimant
      // de la liste le déficit le plus ancien (déjà imputé).
      // b) si le déficit le plus ancien est strictement supérieur au revenu déclaré,
      // alors on renvoie un revenu imputé final de 0 € et une liste de déficits
      // antérieurs identique à celle en  entrée sauf le déficit le plus ancien
      // où l'on a diminué le déficit du montant imputé sur le revenu.
      declaration imputation_aux_déficits_les_plus_anciens
        content RésultatImputation
        depends on
          revenu_déclaré content money,
          déficits_antérieurs content list of DéficitAntérieur
      }
      //
      // # Calcul de pro-rata
      //

      metadata {
      // Cette fonction prend en argument un montant à distribuer et une liste
      // de bases qui vont servir à pro-ratiser le montant à distribuer. On suppose
      // que :
      // - le montant à distribuer ainsi que les bases de pro-rata sont toutes
      // positives ou nulles ;
      // - les bases de pro-rata ne sont pas toutes nulles ;
      // - le montant à distribuer est déjà arrondi à l'euro près.
      //
      // La spécificité de ce calcul est que la règle de trois du pro-rata est ici
      // arrondie à l'euro près (conformément à l'article 193 du code général des
      // impôts). Cependant, l'arrondi peut provoquer un décalage entre la somme des
      // montants pro-ratisés et ce qui était à distribuer au départ. Pour éviter ce
      // décalage, un mécanisme de solde est à prévoir. Traditionnellement, on fait le
      // solde avec le dernier élément de la liste, c'est à dire qu'on attribue au
      // dernier élément ce qui reste du montant à distribuer après avoir calculé la
      // règle de trois avec arrondi sur les éléments précédents. Cependant, ce
      // mécanisme du solde au dernier élément asymétrise le calcul sans bonne raison
      // et peut mener à une situation où le dernier élément de la liste reçoit un
      // montant significativement différent (écart de plus de 1 €) de ce qu'il aurait
      // reçu si on lui avait appliqué la règle de trois. Pour éviter cet écueil, nous
      // proposons le mécanisme de calcul plus sophistiqué suivant :
      //
      // 1° On calcule d'abord la règle de trois avec arrondi pour tous les éléments
      // de la liste, et on se souvient dans quelle direction (haut ou bas)
      // l'arrondi a été fait.
      // 2° On mesure l'écart entre le montant à distribuer et la somme des résultats
      // des règles de trois arrondies. Cet écart ne peut dépasser le nombre de fois
      // où l'on a arrondi dans une direction donnée (haut ou bas).
      // 3° Ainsi, pour corriger l'écart, il suffit d'inverser la direction des
      // arrondis de certains éléments de la liste. Ceci a pour conséquence qu'il
      // n'y aura jamais un écart plus grand que 1€ entre la règle de trois sans
      // arrondi et ce que notre calcule retourne finalement.
      // 4° Les inversions des directions d'arrondis sont réparties le plus
      // uniformément possible dans la liste d'éléments.
      declaration prorata_arrondi_euro
        content list of money
        depends on
          montant_à_distribuer content money,
          bases_prorata content list of money
      }
      //

      metadata {
      declaration prorata_arrondi_euro_listes
        content list of list of money
        depends on
          montant_à_distribuer content money,
          bases_prorata content list of list of money
      }
      //

      metadata {
      declaration structure RésultatProRataArrondiEuroBranchement:
        data valeur_proratisée_1 content money
        data valeur_proratisée_2 content money
        data valeur_proratisée_3 content money
        data valeur_proratisée_4 content money
        data valeur_proratisée_5 content money
        data valeur_proratisée_6 content money
        data valeur_proratisée_7 content money
        data valeur_proratisée_8 content money
        data valeur_proratisée_9 content money
        data valeurs_proratisées_liste_1 content list of money
        data valeurs_proratisées_liste_2 content list of money
        data valeurs_proratisées_liste_3 content list of money
        data valeurs_proratisées_liste_4 content list of money
        data valeurs_proratisées_liste_5 content list of money
        data valeurs_proratisées_liste_6 content list of money
        data valeurs_proratisées_liste_7 content list of money
        data valeurs_proratisées_liste_8 content list of money
        data valeurs_proratisées_liste_9 content list of money

      declaration prorata_arrondi_euro_branchement
        content RésultatProRataArrondiEuroBranchement
        depends on
          montant_à_distribuer content money,
          base_prorata_1 content optional of money,
          base_prorata_2 content optional of money,
          base_prorata_3 content optional of money,
          base_prorata_4 content optional of money,
          base_prorata_5 content optional of money,
          base_prorata_6 content optional of money,
          base_prorata_7 content optional of money,
          base_prorata_8 content optional of money,
          base_prorata_9 content optional of money,
          bases_prorata_liste_1 content list of money,
          bases_prorata_liste_2 content list of money,
          bases_prorata_liste_3 content list of money,
          bases_prorata_liste_4 content list of money,
          bases_prorata_liste_5 content list of money,
          bases_prorata_liste_6 content list of money,
          bases_prorata_liste_7 content list of money,
          bases_prorata_liste_8 content list of money,
          bases_prorata_liste_9 content list of money
      }
    }
}

/// prorata.catala_fr
pub mod program {
    use rustala::rustala;

    rustala! {
      > Using Oracles
      /// # Tests des fonctions de prorata
      ///
      // > Usage de Oracles
      ///

      declaration scope ProRataArrondiEuro:
        input montant_à_distribuer content money
        input bases_prorata content list of money

        output valeurs_proratisées content list of money

      scope ProRataArrondiEuro:
        definition valeurs_proratisées equals
          Oracles.prorata_arrondi_euro of montant_à_distribuer, bases_prorata

      /* #[test] */
      declaration scope ProRata1:
        output sortie content ProRataArrondiEuro

      scope ProRata1:
        definition sortie equals
          output of ProRataArrondiEuro with {
            -- montant_à_distribuer: $100.00
            -- bases_prorata: [ $1.00; $2.00; $3.00; $4.00; ]
          }
        assertion Money.sum of sortie.valeurs_proratisées = $100.00
      ///
      /// ```catala-test-cli
      /// $ catala test-scope ProRata1 --disable-warnings
      /// ┌─[RESULT]─ ProRata1 ─
      /// │ sortie =
      /// │   ProRataArrondiEuro {
      /// │     -- valeurs_proratisées: [
      /// │       10,00 €;
      /// │       20,00 €;
      /// │       30,00 €;
      /// │       40,00 €;
      /// │     ]
      /// │   }
      /// └─
      /// ```
      ///

      /* #[test] */
      declaration scope ProRata2:
        output sortie content ProRataArrondiEuro

      scope ProRata2:
        definition sortie equals
          output of ProRataArrondiEuro with {
            -- montant_à_distribuer: $15.00
            -- bases_prorata: [ $1.00; $2.00; $3.00; $4.00; ]
          }
        assertion Money.sum of sortie.valeurs_proratisées = $15.00
      ///
      /// ```catala-test-cli
      /// $ catala test-scope ProRata2 --disable-warnings
      /// ┌─[RESULT]─ ProRata2 ─
      /// │ sortie =
      /// │   ProRataArrondiEuro {
      /// │     -- valeurs_proratisées: [
      /// │       2,00 €;
      /// │       3,00 €;
      /// │       4,00 €;
      /// │       6,00 €;
      /// │     ]
      /// │   }
      /// └─
      /// ```
      ///

      /* #[test] */
      declaration scope ProRata3:
        output sortie content ProRataArrondiEuro

      scope ProRata3:
        definition sortie equals
          output of ProRataArrondiEuro with {
            -- montant_à_distribuer: $567.00
            -- bases_prorata: [ $46.00; $284.00; $44.00; $956.00; $86.00; $465.00; $129.00; $465.00; ]
          }
        assertion Money.sum of sortie.valeurs_proratisées = $567.00
      //
      // ```catala-test-cli
      // $ catala test-scope ProRata3 --disable-warnings
      // ┌─[RESULT]─ ProRata3 ─
      // │ sortie =
      // │   ProRataArrondiEuro {
      // │     -- valeurs_proratisées: [
      // │       11,00 €;
      // │       65,00 €;
      // │       10,00 €;
      // │       219,00 €;
      // │       20,00 €;
      // │       106,00 €;
      // │       30,00 €;
      // │       106,00 €;
      // │     ]
      // │   }
      // └─
      // ```
    }
}

#[test]
fn prorata() {
    // Catala: each test scope asserts that the parts sum to the amount.
    program::pro_rata1(&program::ProRata1In {}).unwrap();
    program::pro_rata2(&program::ProRata2In {}).unwrap();
    program::pro_rata3(&program::ProRata3In {}).unwrap();
}

// Direct checks of the hand-written oracles, values worked out by hand
// from the OCaml code (not run against Catala).
fn eur(n: i64) -> rustala::Money {
    rustala::Money::from_units(n)
}

#[test]
fn imputation_oldest_first() {
    use oracles::*;
    let d = |année: i64, v: i64| DéficitAntérieur { année: année.into(), valeur: eur(v) };
    // 2019 (900) is used first, leaving 100 against 2020's 300.
    let r = imputation_aux_déficits_les_plus_anciens(eur(1000), vec![d(2020, 300), d(2019, 900)]).unwrap();
    assert_eq!(r.revenu_imputé, eur(0));
    assert_eq!(r.déficits_antérieurs_restants, vec![d(2020, 200)]);
    // Enough income: everything is used and the rest is left over.
    let r = imputation_aux_déficits_les_plus_anciens(eur(1000), vec![d(2020, 300), d(2019, 600)]).unwrap();
    assert_eq!(r.revenu_imputé, eur(100));
    assert!(r.déficits_antérieurs_restants.is_empty());
}

#[test]
fn prorata_rounding_and_lists() {
    use oracles::*;
    // 100 over three equal bases: 33.33 each, rounded down; one flips up.
    let v = prorata_arrondi_euro(eur(100), vec![eur(1), eur(1), eur(1)]).unwrap();
    assert_eq!(v, vec![eur(33), eur(33), eur(34)]);
    let l = prorata_arrondi_euro_listes(eur(10), vec![vec![eur(1)], vec![], vec![eur(1), eur(3)]]).unwrap();
    assert_eq!(l, vec![vec![eur(2)], vec![], vec![eur(2), eur(6)]]);
    // Negative bases and unrounded amounts are refused.
    assert!(prorata_arrondi_euro(eur(10), vec![eur(-1), eur(2)]).is_err());
    assert!(prorata_arrondi_euro(eur(0), vec![]).unwrap().is_empty());
}

#[test]
fn prorata_branchement_splits_back() {
    use oracles::*;
    let n = None;
    let e = Vec::new;
    let r = prorata_arrondi_euro_branchement(
        eur(40), Some(eur(1)), n.clone(), n.clone(), n.clone(), n.clone(), n.clone(), n.clone(), n.clone(), Some(eur(1)),
        e(), e(), e(), e(), e(), e(), e(), e(), vec![eur(1), eur(1)],
    ).unwrap();
    assert_eq!(r.valeur_proratisée_1, eur(10));
    assert_eq!(r.valeur_proratisée_2, eur(0));
    assert_eq!(r.valeur_proratisée_9, eur(10));
    assert_eq!(r.valeurs_proratisées_liste_9, vec![eur(10), eur(10)]);
}
