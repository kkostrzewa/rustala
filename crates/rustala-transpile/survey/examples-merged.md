# catala-examples (39006e63) on main after PRs 10–40 merged (abeb367), with --modules and hand-written externals

59 programs: 46 compile, 13 fail to compile, 0 fail to transpile.

Of the programs that compile, 26 have `#[test]` scopes that need no inputs; running their 86 test scopes, 86 pass and 0 fail (an assertion that does not hold, or another error).

External modules are implemented by hand-written Rust, not transpiled from Catala: `eligibilite_commune`, `logarithme`, `oracles`. A program that uses them compiles only with that Rust.

Counted as supported: Decimal.round_by_default, Decimal.sum, Duration.sum, List.first_element, Money.max, Money.sum, Period.Period, Period.intersection, Period.is_contained, assertion, code-location, conversions, external-module, external-type, list-aggregate, list-arg-extremum, list-comprehension, list-type, optional, polymorphic, scope-condition, state, struct-replace, topdef-signature, typed-operators, xor.

## Blocking features

Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. "Only blocker": failing programs for which it is the only such feature.

| Feature | Programs | Projects | Only blocker | What |
|---|---|---|---|---|

An order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):


13 failing programs use none of these features; see their first errors below.

## Programs

| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |
|---|---|---|---|---|---|---|
| `aides_logement/Aides_logement.catala_fr` | 23 | 28440 | compile error |  |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_calcul_al_accession_propriete.catala_fr` | 24 | 28556 | compile error | 2 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_calcul_al_locatif.catala_fr` | 24 | 28641 | compile error | 4 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_calcul_al_logement_foyer.catala_fr` | 24 | 28504 | compile error | 1 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_calcul_apl_accession_propriete.catala_fr` | 24 | 28643 | compile error | 4 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_calcul_apl_locatif.catala_fr` | 24 | 28839 | compile error | 9 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_calcul_apl_logement_foyer.catala_fr` | 24 | 28643 | compile error | 5 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_calculette_globale.catala_fr` | 24 | 28666 | compile error | 2 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_couverture_temporelle.catala_fr` | 24 | 28574 | compile error | 3 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `aides_logement/tests/tests_eligibilite_apl.catala_fr` | 24 | 28752 | compile error | 3 not run |  | line 7613: `CalculAidePersonnaliséeLogementLocatif` is not a structure — `CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale` |
| `allocations_familiales/Allocations_familiales.catala_fr` | 15 | 2914 | compiles |  |  |  |
| `allocations_familiales/tests/tests_allocations_familiales.catala_fr` | 16 | 3482 | compiles | 14 pass |  |  |
| `allocations_familiales/tests/tests_ouverture_droits.catala_fr` | 16 | 3003 | compiles | 1 pass |  |  |
| `asp/aide_fibre/Aide_travaux_raccordement_fibre_optique.catala_fr` | 2 | 971 | compiles |  |  |  |
| `asp/aide_fibre/Eligibilite_commune.catala_fr` | 1 | 303 | compiles |  |  |  |
| `asp/aide_fibre/tests/test_aide_fibre.catala_fr` | 3 | 1015 | compiles | 1 pass |  |  |
| `asp/bcae7/arrêts_cjue.catala_fr` | 1 | 32 | compiles |  |  |  |
| `asp/bcae7/BCAE7.catala_fr` | 3 | 2515 | compile error |  |  | line 532: struct `Period` has no field named `début` — `-- début: \|2025-01-01\|` |
| `asp/bcae7/plan_national_stratégique.catala_fr` | 1 | 256 | compiles |  |  |  |
| `asp/bcae7/tests/tests_bcae7.catala_fr` | 4 | 3271 | compile error | 5 not run |  | line 532: struct `Period` has no field named `début` — `-- début: \|2025-01-01\|` |
| `asp/fonpeps/fonpeps.catala_fr` | 3 | 1082 | compiles |  |  |  |
| `asp/fonpeps/tests/test_fonseps.catala_fr` | 4 | 1116 | compiles | 1 pass |  |  |
| `base_mensuelle_allocations_familiales/Bmaf.catala_fr` | 1 | 126 | compiles |  |  |  |
| `dotation_globale_fonctionnement/fpic_instruction.catala_fr` | 2 | 174 | compiles |  |  |  |
| `dotation_globale_fonctionnement/fpic_loi.catala_fr` | 2 | 408 | compiles |  |  |  |
| `dotation_globale_fonctionnement/logarithme.catala_fr` | 1 | 81 | compiles |  |  |  |
| `dotation_globale_fonctionnement/tests/tests_fpic.catala_fr` | 3 | 436 | compiles | 1 pass |  |  |
| `droit_successions/droit_successions.catala_fr` | 1 | 163 | compiles |  |  |  |
| `droit_successions/tests/tests_droit_succession.catala_fr` | 2 | 283 | compiles | 4 pass |  |  |
| `impot_revenu/impot_revenu.catala_fr` | 9 | 9071 | compiles |  |  |  |
| `impot_revenu/oracles.catala_fr` | 1 | 360 | compiles |  |  |  |
| `impot_revenu/tests/benefices_industriels_commerciaux.catala_fr` | 11 | 10548 | compiles | 3 pass |  |  |
| `impot_revenu/tests/benefices_non_commerciaux.catala_fr` | 11 | 10469 | compiles | 4 pass |  |  |
| `impot_revenu/tests/deficits_anterieurs.catala_fr` | 10 | 9127 | compiles | 1 pass |  |  |
| `impot_revenu/tests/interface.catala_fr` | 10 | 9645 | compiles |  |  |  |
| `impot_revenu/tests/nombre_de_parts.catala_fr` | 11 | 10535 | compiles | 5 pass |  |  |
| `impot_revenu/tests/prorata.catala_fr` | 2 | 482 | compiles | 3 pass |  |  |
| `impot_revenu/tests/traitements_salaires.catala_fr` | 11 | 12518 | compiles | 11 pass |  |  |
| `NSW_community_gaming/nsw_social_housie.catala_en` | 1 | 81 | compiles |  |  |  |
| `NSW_community_gaming/tests/test_nsw_art_union.catala_en` | 2 | 208 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_charity_housie.catala_en` | 2 | 207 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_club_bingo.catala_en` | 2 | 221 | compiles | 5 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_draw_lottery.catala_en` | 2 | 184 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_no_draw_lottery.catala_en` | 2 | 195 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_progressive_lottery.catala_en` | 2 | 171 | compiles | 4 pass |  |  |
| `polish_taxes/polish_taxes.catala_pl` | 3 | 163 | compiles |  |  |  |
| `polish_taxes/tests/test_a7_u1_p1.catala_pl` | 2 | 202 | compiles | 2 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p2.catala_pl` | 2 | 202 | compiles | 2 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p3.catala_pl` | 2 | 180 | compiles | 1 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p4.catala_pl` | 2 | 180 | compiles | 1 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p7.catala_pl` | 2 | 180 | compiles | 1 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p9.catala_pl` | 2 | 182 | compiles | 1 pass |  |  |
| `prestations_familiales/Prestations_familiales.catala_fr` | 6 | 797 | compiles |  |  |  |
| `prestations_familiales/tests/tests_ouverture_droits.catala_fr` | 7 | 876 | compiles | 1 pass |  |  |
| `prologue_france/France.catala_fr` | 1 | 58 | compiles |  |  |  |
| `smic/Smic.catala_fr` | 2 | 536 | compiles |  |  |  |
| `us_tax_code/tests/test_section_121.catala_en` | 5 | 884 | compile error | 6 not run |  | line 9: mismatched types — `rustala! {` |
| `us_tax_code/tests/test_section_132.catala_en` | 5 | 736 | compiles | 3 pass |  |  |
| `us_tax_code/us_tax_code.catala_en` | 4 | 651 | compiles |  |  |  |
