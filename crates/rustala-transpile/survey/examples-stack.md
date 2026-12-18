# catala-examples on the PR 10–12 stack (39006e6364b0cfa7f8754e57415e809deec621eb)

59 programs: 23 compile, 36 fail to compile, 0 fail to transpile.

Of the programs that compile, 14 have `#[test]` scopes that need no inputs; running their 38 test scopes, 38 pass and 0 fail (an assertion that does not hold, or another error).

Counted as supported: Decimal.sum, Duration.sum, Integer.sum, List.remove_first_element, List.remove_last_element, List.remove_nth_element, List.reverse, List.sequence, Money.sum, assertion, conversions, list-aggregate, list-arg-extremum, list-comprehension, list-type, typed-operators.

## Blocking features

Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. "Only blocker": failing programs for which it is the only such feature.

| Feature | Programs | Projects | Only blocker | What |
|---|---|---|---|---|
| `scope-condition` | 23 | 4 | 3 | a scope block that applies under a condition (`scope S under condition c:`) |
| `state` | 23 | 3 | 0 | variable states (`state s`, `definition x state s`) |
| `external-module` | 16 | 3 | 4 | a module implemented outside Catala (`> Module M external`) |
| `optional` | 10 | 2 | 0 | `optional of t`, `Present`, `Absent` |
| `Decimal.round_by_default` | 10 | 1 | 0 | standard library: `Decimal.round_by_default` |
| `topdef-signature` | 3 | 3 | 0 | a top-level declaration without `equals` (a module interface's signature, or an external function) |
| `Money.max` | 3 | 1 | 0 | standard library: `Money.max` |
| `List.first_element` | 2 | 1 | 0 | standard library: `List.first_element` |
| `Period.Period` | 2 | 1 | 0 | standard library: `Period.Period` |
| `Period.intersection` | 2 | 1 | 0 | standard library: `Period.intersection` |
| `Period.is_contained` | 2 | 1 | 0 | standard library: `Period.is_contained` |
| `struct-replace` | 2 | 1 | 0 | `s but replace { -- f: e }` |

An order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):

1. `external-module`: 4 more (4 in all)
2. `scope-condition`: 3 more (7 in all)
3. `Money.max`: 3 more (10 in all)
4. `state`: 2 more (12 in all)
5. `Decimal.round_by_default`: 10 more (22 in all)
6. `optional`: 7 more (29 in all)
7. `topdef-signature`: 3 more (32 in all)
8. `struct-replace`: 2 more (34 in all)
9. `Period.is_contained`: 2 more (36 in all)

0 failing programs use none of these features; see their first errors below.

## Programs

| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |
|---|---|---|---|---|---|---|
| `aides_logement/Aides_logement.catala_fr` | 23 | 28312 | compile error |  | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_calcul_al_accession_propriete.catala_fr` | 24 | 28419 | compile error | 2 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_calcul_al_locatif.catala_fr` | 24 | 28504 | compile error | 4 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_calcul_al_logement_foyer.catala_fr` | 24 | 28367 | compile error | 1 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_calcul_apl_accession_propriete.catala_fr` | 24 | 28506 | compile error | 4 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_calcul_apl_locatif.catala_fr` | 24 | 28702 | compile error | 9 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_calcul_apl_logement_foyer.catala_fr` | 24 | 28506 | compile error | 5 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_calculette_globale.catala_fr` | 24 | 28528 | compile error | 2 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_couverture_temporelle.catala_fr` | 24 | 28437 | compile error | 3 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `aides_logement/tests/tests_eligibilite_apl.catala_fr` | 24 | 28614 | compile error | 3 not run | `Decimal.round_by_default`, `scope-condition`, `state` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `allocations_familiales/Allocations_familiales.catala_fr` | 15 | 2852 | compile error |  | `scope-condition` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `allocations_familiales/tests/tests_allocations_familiales.catala_fr` | 16 | 3411 | compile error | 14 not run | `scope-condition` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `allocations_familiales/tests/tests_ouverture_droits.catala_fr` | 16 | 2931 | compile error | 1 not run | `scope-condition` | line 1750: expected `:` — `under condition ressources_ménage <= plafond_I_d521_3:` |
| `asp/aide_fibre/Aide_travaux_raccordement_fibre_optique.catala_fr` | 1 | 668 | compile error |  | `external-module`, `state` | line 49: expected `declaration` or `scope` — `state article_3_I_1` |
| `asp/aide_fibre/Eligibilite_commune.catala_fr` | 1 | 18 | compile error |  | `external-module`, `topdef-signature` | line 6: unexpected end of input, expected `equals` — `rustala! {` |
| `asp/aide_fibre/tests/test_aide_fibre.catala_fr` | 2 | 704 | compile error | 1 not run | `external-module`, `state` | line 49: expected `declaration` or `scope` — `state article_3_I_1` |
| `asp/bcae7/arrêts_cjue.catala_fr` | 1 | 28 | compiles |  |  |  |
| `asp/bcae7/BCAE7.catala_fr` | 3 | 2503 | compile error |  | `List.first_element`, `Period.Period`, `Period.intersection`, `Period.is_contained`, `optional`, `state` | line 21: expected `declaration` or `scope` — `data période content Period.Period` |
| `asp/bcae7/plan_national_stratégique.catala_fr` | 1 | 252 | compiles |  |  |  |
| `asp/bcae7/tests/tests_bcae7.catala_fr` | 4 | 3251 | compile error | 5 not run | `List.first_element`, `Period.Period`, `Period.intersection`, `Period.is_contained`, `optional`, `state` | line 21: expected `declaration` or `scope` — `data période content Period.Period` |
| `asp/fonpeps/fonpeps.catala_fr` | 3 | 1052 | compile error |  | `state`, `struct-replace` | line 566: expected `declaration` or `scope` — `state article_1_nature_contrat` |
| `asp/fonpeps/tests/test_fonseps.catala_fr` | 4 | 1078 | compile error | 1 not run | `state`, `struct-replace` | line 566: expected `declaration` or `scope` — `state article_1_nature_contrat` |
| `base_mensuelle_allocations_familiales/Bmaf.catala_fr` | 1 | 119 | compiles |  |  |  |
| `dotation_globale_fonctionnement/fpic_instruction.catala_fr` | 1 | 94 | compile error |  | `external-module` | line 56: unknown variable `base_10_précision_cent_millionième` — `base_10_précision_cent_millionième of` |
| `dotation_globale_fonctionnement/fpic_loi.catala_fr` | 1 | 327 | compile error |  | `external-module` | line 286: unknown variable `base_10_précision_cent_millionième` — `base_10_précision_cent_millionième of` |
| `dotation_globale_fonctionnement/logarithme.catala_fr` | 1 | 18 | compile error |  | `external-module`, `topdef-signature` | line 6: unexpected end of input, expected `equals` — `rustala! {` |
| `dotation_globale_fonctionnement/tests/tests_fpic.catala_fr` | 2 | 347 | compile error | 1 not run | `external-module` | line 286: unknown variable `base_10_précision_cent_millionième` — `base_10_précision_cent_millionième of` |
| `droit_successions/droit_successions.catala_fr` | 1 | 156 | compiles |  |  |  |
| `droit_successions/tests/tests_droit_succession.catala_fr` | 2 | 268 | compiles | 4 pass |  |  |
| `impot_revenu/impot_revenu.catala_fr` | 8 | 8695 | compile error |  | `external-module`, `optional`, `scope-condition`, `state` | line 277: expected `declaration` or `scope` — `state art79` |
| `impot_revenu/oracles.catala_fr` | 1 | 139 | compile error |  | `external-module`, `optional`, `topdef-signature` | line 40: expected `equals` — `///` |
| `impot_revenu/tests/benefices_industriels_commerciaux.catala_fr` | 10 | 10139 | compile error | 3 not run | `external-module`, `optional`, `scope-condition`, `state` | line 277: expected `declaration` or `scope` — `state art79` |
| `impot_revenu/tests/benefices_non_commerciaux.catala_fr` | 10 | 10060 | compile error | 4 not run | `external-module`, `optional`, `scope-condition`, `state` | line 277: expected `declaration` or `scope` — `state art79` |
| `impot_revenu/tests/deficits_anterieurs.catala_fr` | 9 | 8742 | compile error | 1 not run | `external-module`, `optional`, `scope-condition`, `state` | line 277: expected `declaration` or `scope` — `state art79` |
| `impot_revenu/tests/interface.catala_fr` | 9 | 9246 | compile error |  | `external-module`, `optional`, `scope-condition`, `state` | line 277: expected `declaration` or `scope` — `state art79` |
| `impot_revenu/tests/nombre_de_parts.catala_fr` | 10 | 10127 | compile error | 5 not run | `external-module`, `optional`, `scope-condition`, `state` | line 277: expected `declaration` or `scope` — `state art79` |
| `impot_revenu/tests/prorata.catala_fr` | 1 | 125 | compile error | 3 not run | `external-module` | line 20: unknown variable `prorata_arrondi_euro` — `prorata_arrondi_euro of montant_à_distribuer, bases_prorata` |
| `impot_revenu/tests/traitements_salaires.catala_fr` | 10 | 12110 | compile error | 11 not run | `external-module`, `optional`, `scope-condition`, `state` | line 277: expected `declaration` or `scope` — `state art79` |
| `NSW_community_gaming/nsw_social_housie.catala_en` | 1 | 75 | compiles |  |  |  |
| `NSW_community_gaming/tests/test_nsw_art_union.catala_en` | 2 | 202 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_charity_housie.catala_en` | 2 | 200 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_club_bingo.catala_en` | 2 | 214 | compiles | 5 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_draw_lottery.catala_en` | 2 | 178 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_no_draw_lottery.catala_en` | 2 | 189 | compiles | 4 pass |  |  |
| `NSW_community_gaming/tests/test_nsw_progressive_lottery.catala_en` | 2 | 165 | compiles | 4 pass |  |  |
| `polish_taxes/polish_taxes.catala_pl` | 3 | 159 | compiles |  |  |  |
| `polish_taxes/tests/test_a7_u1_p1.catala_pl` | 2 | 198 | compiles | 2 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p2.catala_pl` | 2 | 198 | compiles | 2 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p3.catala_pl` | 2 | 176 | compiles | 1 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p4.catala_pl` | 2 | 176 | compiles | 1 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p7.catala_pl` | 2 | 176 | compiles | 1 pass |  |  |
| `polish_taxes/tests/test_a7_u1_p9.catala_pl` | 2 | 176 | compiles | 1 pass |  |  |
| `prestations_familiales/Prestations_familiales.catala_fr` | 6 | 767 | compiles |  |  |  |
| `prestations_familiales/tests/tests_ouverture_droits.catala_fr` | 7 | 837 | compiles | 1 pass |  |  |
| `prologue_france/France.catala_fr` | 1 | 51 | compiles |  |  |  |
| `smic/Smic.catala_fr` | 2 | 518 | compiles |  |  |  |
| `us_tax_code/tests/test_section_121.catala_en` | 5 | 865 | compile error | 6 not run | `Money.max`, `scope-condition` | line 340: expected `:` — `under condition` |
| `us_tax_code/tests/test_section_132.catala_en` | 5 | 717 | compile error | 3 not run | `Money.max`, `scope-condition` | line 340: expected `:` — `under condition` |
| `us_tax_code/us_tax_code.catala_en` | 4 | 640 | compile error |  | `Money.max`, `scope-condition` | line 340: expected `:` — `under condition` |
