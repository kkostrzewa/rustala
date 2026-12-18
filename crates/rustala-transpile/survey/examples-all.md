# catala-examples (39006e63) on all open PRs combined (PR 31 tip + main + this PR, --modules)

59 programs: 28 compile, 31 fail to compile, 0 fail to transpile.

Of the programs that compile, 15 have `#[test]` scopes that need no inputs; running their 39 test scopes, 39 pass and 0 fail (an assertion that does not hold, or another error).

Counted as supported: Date.Day_of_week, Date.day_of_week, Decimal.round_by_default, Decimal.sum, Duration.sum, Integer.sum, List.first_element, Money.max, Money.sum, Period.Period, Period.intersection, Period.is_contained, assertion, code-location, conversions, external-type, list-aggregate, list-arg-extremum, list-comprehension, list-type, optional, polymorphic, scope-condition, state, struct-replace, topdef-signature, typed-operators, xor.

## Blocking features

Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. "Only blocker": failing programs for which it is the only such feature.

| Feature | Programs | Projects | Only blocker | What |
|---|---|---|---|---|
| `external-module` | 13 | 3 | 13 | a module implemented outside Catala (`> Module M external`) |

An order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):

1. `external-module`: 13 more (13 in all)

18 failing programs use none of these features; see their first errors below.

## Programs

| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |
|---|---|---|---|---|---|---|
| `aides_logement/Aides_logement.catala_fr` | 23 | 28440 | compile error |  |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_calcul_al_accession_propriete.catala_fr` | 24 | 28556 | compile error | 2 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_calcul_al_locatif.catala_fr` | 24 | 28641 | compile error | 4 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_calcul_al_logement_foyer.catala_fr` | 24 | 28504 | compile error | 1 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_calcul_apl_accession_propriete.catala_fr` | 24 | 28643 | compile error | 4 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_calcul_apl_locatif.catala_fr` | 24 | 28839 | compile error | 9 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_calcul_apl_logement_foyer.catala_fr` | 24 | 28643 | compile error | 5 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_calculette_globale.catala_fr` | 24 | 28666 | compile error | 2 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_couverture_temporelle.catala_fr` | 24 | 28574 | compile error | 3 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `aides_logement/tests/tests_eligibilite_apl.catala_fr` | 24 | 28752 | compile error | 3 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `allocations_familiales/Allocations_familiales.catala_fr` | 15 | 2914 | compile error |  |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `allocations_familiales/tests/tests_allocations_familiales.catala_fr` | 16 | 3482 | compile error | 14 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `allocations_familiales/tests/tests_ouverture_droits.catala_fr` | 16 | 3003 | compile error | 1 not run |  | line 2768: This constructor name is ambiguous, it can belong to SituationObligationScolaire or Prestations_familiales__SituationObligationScolaire. Disambiguate it by prefixing it with the enum name. — `-- obligation_scolaire: Pendant` |
| `asp/aide_fibre/Aide_travaux_raccordement_fibre_optique.catala_fr` | 2 | 693 | compile error |  | `external-module` | line 9: unresolved import `super::eligibilite_commune::éligibilité_commune` — `rustala! {` |
| `asp/aide_fibre/Eligibilite_commune.catala_fr` | 1 | 25 | compiles |  | `external-module` |  |
| `asp/aide_fibre/tests/test_aide_fibre.catala_fr` | 3 | 737 | compile error | 1 not run | `external-module` | line 9: unresolved import `super::eligibilite_commune::éligibilité_commune` — `rustala! {` |
| `asp/bcae7/arrêts_cjue.catala_fr` | 1 | 32 | compiles |  |  |  |
| `asp/bcae7/BCAE7.catala_fr` | 3 | 2515 | compile error |  |  | line 9: Catala cannot order values of type `Period` — `rustala! {` |
| `asp/bcae7/plan_national_stratégique.catala_fr` | 1 | 256 | compiles |  |  |  |
| `asp/bcae7/tests/tests_bcae7.catala_fr` | 4 | 3271 | compile error | 5 not run |  | line 9: Catala cannot order values of type `Period` — `rustala! {` |
| `asp/fonpeps/fonpeps.catala_fr` | 3 | 1082 | compiles |  |  |  |
| `asp/fonpeps/tests/test_fonseps.catala_fr` | 4 | 1116 | compiles | 1 pass |  |  |
| `base_mensuelle_allocations_familiales/Bmaf.catala_fr` | 1 | 126 | compiles |  |  |  |
| `dotation_globale_fonctionnement/fpic_instruction.catala_fr` | 2 | 118 | compile error |  | `external-module` | line 9: unresolved import `super::logarithme::base_10_précision_cent_millionième` — `rustala! {` |
| `dotation_globale_fonctionnement/fpic_loi.catala_fr` | 2 | 352 | compile error |  | `external-module` | line 9: unresolved import `super::logarithme::base_10_précision_cent_millionième` — `rustala! {` |
| `dotation_globale_fonctionnement/logarithme.catala_fr` | 1 | 25 | compiles |  | `external-module` |  |
| `dotation_globale_fonctionnement/tests/tests_fpic.catala_fr` | 3 | 380 | compile error | 1 not run | `external-module` | line 9: unresolved import `super::logarithme::base_10_précision_cent_millionième` — `rustala! {` |
| `droit_successions/droit_successions.catala_fr` | 1 | 163 | compiles |  |  |  |
| `droit_successions/tests/tests_droit_succession.catala_fr` | 2 | 283 | compiles | 4 pass |  |  |
| `impot_revenu/impot_revenu.catala_fr` | 9 | 8863 | compile error |  | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
| `impot_revenu/oracles.catala_fr` | 1 | 152 | compiles |  | `external-module` |  |
| `impot_revenu/tests/benefices_industriels_commerciaux.catala_fr` | 11 | 10340 | compile error | 3 not run | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
| `impot_revenu/tests/benefices_non_commerciaux.catala_fr` | 11 | 10261 | compile error | 4 not run | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
| `impot_revenu/tests/deficits_anterieurs.catala_fr` | 10 | 8919 | compile error | 1 not run | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
| `impot_revenu/tests/interface.catala_fr` | 10 | 9437 | compile error |  | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
| `impot_revenu/tests/nombre_de_parts.catala_fr` | 11 | 10327 | compile error | 5 not run | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
| `impot_revenu/tests/prorata.catala_fr` | 2 | 274 | compile error | 3 not run | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
| `impot_revenu/tests/traitements_salaires.catala_fr` | 11 | 12310 | compile error | 11 not run | `external-module` | line 9: unresolved import `super::oracles::imputation_aux_déficits_les_plus_anciens` — `rustala! {` |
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
| `us_tax_code/tests/test_section_121.catala_en` | 5 | 884 | compile error | 6 not run |  | line 9: Catala cannot order values of type `rustala::rustala_runtime::stdlib::period::Period` — `rustala! {` |
| `us_tax_code/tests/test_section_132.catala_en` | 5 | 736 | compile error | 3 not run |  | line 9: Catala cannot order values of type `rustala::rustala_runtime::stdlib::period::Period` — `rustala! {` |
| `us_tax_code/us_tax_code.catala_en` | 4 | 651 | compile error |  |  | line 9: Catala cannot order values of type `rustala::rustala_runtime::stdlib::period::Period` — `rustala! {` |
