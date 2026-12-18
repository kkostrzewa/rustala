// Hand-written Rust for the external module `oracles`, from
// crates/rustala/tests/example_impot_revenu.rs.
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
