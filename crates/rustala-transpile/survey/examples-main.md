# catala-examples on main (39006e6364b0cfa7f8754e57415e809deec621eb)

59 programs: 5 compile, 54 fail to compile, 0 fail to transpile.

## Blocking features

Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. "Only blocker": failing programs for which it is the only such feature.

| Feature | Programs | Projects | Only blocker | What |
|---|---|---|---|---|
| `assertion` | 46 | 12 | 16 | `assertion e` |
| `list-type` | 29 | 6 | 0 | `list of t` types and `[a; b]` literals |
| `list-comprehension` | 27 | 6 | 0 | `map each x among l to e`, `list of x among l such that c`, `exists`, `for all`, `combine`, `sort` |
| `Money.sum` | 23 | 4 | 0 | standard library: `Money.sum` |
| `scope-condition` | 23 | 4 | 0 | a scope block that applies under a condition (`scope S under condition c:`) |
| `state` | 23 | 3 | 0 | variable states (`state s`, `definition x state s`) |
| `list-aggregate` | 22 | 4 | 0 | `sum t of l`, `number of l`, `l contains x`, `++`, `maximum of l` / `minimum of l` |
| `conversions` | 17 | 2 | 0 | `round of`, `integer of`, `money of` |
| `external-module` | 16 | 3 | 2 | a module implemented outside Catala (`> Module M external`) |
| `Decimal.sum` | 15 | 3 | 0 | standard library: `Decimal.sum` |
| `list-arg-extremum` | 13 | 2 | 0 | `content of x among l such that e is maximum` (argmax/argmin, find) |
| `optional` | 10 | 2 | 0 | `optional of t`, `Present`, `Absent` |
| `Decimal.round_by_default` | 10 | 1 | 0 | standard library: `Decimal.round_by_default` |
| `topdef-signature` | 3 | 3 | 0 | a top-level declaration without `equals` (a module interface's signature, or an external function) |
| `Duration.sum` | 3 | 1 | 0 | standard library: `Duration.sum` |
| `Money.max` | 3 | 1 | 0 | standard library: `Money.max` |
| `List.first_element` | 2 | 1 | 0 | standard library: `List.first_element` |
| `Period.Period` | 2 | 1 | 0 | standard library: `Period.Period` |
| `Period.intersection` | 2 | 1 | 0 | standard library: `Period.intersection` |
| `Period.is_contained` | 2 | 1 | 0 | standard library: `Period.is_contained` |
| `struct-replace` | 2 | 1 | 0 | `s but replace { -- f: e }` |

An order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):

1. `assertion`: 16 more (16 in all)
2. `external-module`: 3 more (19 in all)
3. `state`: 2 more (21 in all)
4. `topdef-signature`: 2 more (23 in all)
5. `struct-replace`: 2 more (25 in all)
6. `Money.sum`: 1 more (26 in all)
7. `optional`: 1 more (27 in all)
8. `list-aggregate`: 2 more (29 in all)
9. `conversions`: 7 more (36 in all)
10. `list-arg-extremum`: 3 more (39 in all)
11. `Decimal.round_by_default`: 10 more (49 in all)
12. `Money.max`: 3 more (52 in all)
13. `Period.is_contained`: 2 more (54 in all)

0 failing programs use none of these features; see their first errors below.

## Programs

| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |
|---|---|---|---|---|---|---|
| `aides_logement/Aides_logement.catala_fr` | 23 | 28312 | compile error |  | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_calcul_al_accession_propriete.catala_fr` | 24 | 28419 | compile error | 2 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_calcul_al_locatif.catala_fr` | 24 | 28504 | compile error | 4 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_calcul_al_logement_foyer.catala_fr` | 24 | 28367 | compile error | 1 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_calcul_apl_accession_propriete.catala_fr` | 24 | 28506 | compile error | 4 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_calcul_apl_locatif.catala_fr` | 24 | 28702 | compile error | 9 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_calcul_apl_logement_foyer.catala_fr` | 24 | 28506 | compile error | 5 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_calculette_globale.catala_fr` | 24 | 28528 | compile error | 2 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `aides_logement/tests/tests_couverture_temporelle.catala_fr` | 24 | 28437 | compile error | 3 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `aides_logement/tests/tests_eligibilite_apl.catala_fr` | 24 | 28614 | compile error | 3 not run | `Decimal.round_by_default`, `Decimal.sum`, `Money.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition`, `state` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `allocations_familiales/Allocations_familiales.catala_fr` | 15 | 2852 | compile error |  | `Decimal.sum`, `Money.sum`, `assertion`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `allocations_familiales/tests/tests_allocations_familiales.catala_fr` | 16 | 3411 | compile error | 14 not run | `Decimal.sum`, `Money.sum`, `assertion`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition` | line 58: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `allocations_familiales/tests/tests_ouverture_droits.catala_fr` | 16 | 2931 | compile error | 1 not run | `Decimal.sum`, `Money.sum`, `assertion`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type`, `scope-condition` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `asp/aide_fibre/Aide_travaux_raccordement_fibre_optique.catala_fr` | 1 | 668 | compile error |  | `external-module`, `state` | line 49: expected `declaration` or `scope` — `state article_3_I_1` |
| `asp/aide_fibre/Eligibilite_commune.catala_fr` | 1 | 18 | compile error |  | `external-module`, `topdef-signature` | line 6: unexpected end of input, expected `equals` — `rustala! {` |
| `asp/aide_fibre/tests/test_aide_fibre.catala_fr` | 2 | 704 | compile error | 1 not run | `assertion`, `external-module`, `state` | line 49: expected `declaration` or `scope` — `state article_3_I_1` |
| `asp/bcae7/arrêts_cjue.catala_fr` | 1 | 28 | compiles |  |  |  |
| `asp/bcae7/BCAE7.catala_fr` | 3 | 2503 | compile error |  | `Decimal.sum`, `List.first_element`, `Period.Period`, `Period.intersection`, `Period.is_contained`, `list-comprehension`, `list-type`, `optional`, `state` | line 21: expected `declaration` or `scope` — `data période content Period.Period` |
| `asp/bcae7/plan_national_stratégique.catala_fr` | 1 | 252 | compiles |  |  |  |
| `asp/bcae7/tests/tests_bcae7.catala_fr` | 4 | 3251 | compile error | 5 not run | `Decimal.sum`, `List.first_element`, `Period.Period`, `Period.intersection`, `Period.is_contained`, `assertion`, `list-comprehension`, `list-type`, `optional`, `state` | line 21: expected `declaration` or `scope` — `data période content Period.Period` |
| `asp/fonpeps/fonpeps.catala_fr` | 3 | 1052 | compile error |  | `assertion`, `state`, `struct-replace` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `asp/fonpeps/tests/test_fonseps.catala_fr` | 4 | 1078 | compile error | 1 not run | `assertion`, `state`, `struct-replace` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `base_mensuelle_allocations_familiales/Bmaf.catala_fr` | 1 | 119 | compile error |  | `assertion` | line 18: `assertion` is not supported yet — `assertion date_courante >= \|2019-04-01\|` |
| `dotation_globale_fonctionnement/fpic_instruction.catala_fr` | 1 | 94 | compile error |  | `external-module` | line 56: unknown variable `base_10_précision_cent_millionième` — `base_10_précision_cent_millionième of` |
| `dotation_globale_fonctionnement/fpic_loi.catala_fr` | 1 | 327 | compile error |  | `external-module` | line 286: unknown variable `base_10_précision_cent_millionième` — `base_10_précision_cent_millionième of` |
| `dotation_globale_fonctionnement/logarithme.catala_fr` | 1 | 18 | compile error |  | `external-module`, `topdef-signature` | line 6: unexpected end of input, expected `equals` — `rustala! {` |
| `dotation_globale_fonctionnement/tests/tests_fpic.catala_fr` | 2 | 347 | compile error | 1 not run | `assertion`, `external-module` | line 337: `assertion` is not supported yet — `assertion calcul.potentiel_financier_agrégé_par_habitant_L2336_2_III = $32.36` |
| `droit_successions/droit_successions.catala_fr` | 1 | 156 | compile error |  | `Money.sum`, `list-aggregate`, `list-comprehension`, `list-type` | line 42: expected `declaration` or `scope` — `input enfants content list of Enfant` |
| `droit_successions/tests/tests_droit_succession.catala_fr` | 2 | 268 | compile error | 4 not run | `Money.sum`, `assertion`, `list-aggregate`, `list-comprehension`, `list-type` | line 42: expected `declaration` or `scope` — `input enfants content list of Enfant` |
| `impot_revenu/impot_revenu.catala_fr` | 8 | 8695 | compile error |  | `Money.sum`, `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-comprehension`, `list-type`, `optional`, `scope-condition`, `state` | line 203: expected `declaration` or `scope` — `content list of RevenuExceptionnelOuDifféré` |
| `impot_revenu/oracles.catala_fr` | 1 | 139 | compile error |  | `external-module`, `list-type`, `optional`, `topdef-signature` | line 18: expected `declaration` or `scope` — `data déficits_antérieurs_restants content list of DéficitAntérieur` |
| `impot_revenu/tests/benefices_industriels_commerciaux.catala_fr` | 10 | 10139 | compile error | 3 not run | `Money.sum`, `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-comprehension`, `list-type`, `optional`, `scope-condition`, `state` | line 203: expected `declaration` or `scope` — `content list of RevenuExceptionnelOuDifféré` |
| `impot_revenu/tests/benefices_non_commerciaux.catala_fr` | 10 | 10060 | compile error | 4 not run | `Money.sum`, `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-comprehension`, `list-type`, `optional`, `scope-condition`, `state` | line 203: expected `declaration` or `scope` — `content list of RevenuExceptionnelOuDifféré` |
| `impot_revenu/tests/deficits_anterieurs.catala_fr` | 9 | 8742 | compile error | 1 not run | `Money.sum`, `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-comprehension`, `list-type`, `optional`, `scope-condition`, `state` | line 203: expected `declaration` or `scope` — `content list of RevenuExceptionnelOuDifféré` |
| `impot_revenu/tests/interface.catala_fr` | 9 | 9246 | compile error |  | `Money.sum`, `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-comprehension`, `list-type`, `optional`, `scope-condition`, `state` | line 203: expected `declaration` or `scope` — `content list of RevenuExceptionnelOuDifféré` |
| `impot_revenu/tests/nombre_de_parts.catala_fr` | 10 | 10127 | compile error | 5 not run | `Money.sum`, `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-comprehension`, `list-type`, `optional`, `scope-condition`, `state` | line 203: expected `declaration` or `scope` — `content list of RevenuExceptionnelOuDifféré` |
| `impot_revenu/tests/prorata.catala_fr` | 1 | 125 | compile error | 3 not run | `Money.sum`, `assertion`, `external-module`, `list-type` | line 14: expected `declaration` or `scope` — `input bases_prorata content list of money` |
| `impot_revenu/tests/traitements_salaires.catala_fr` | 10 | 12110 | compile error | 11 not run | `Money.sum`, `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-comprehension`, `list-type`, `optional`, `scope-condition`, `state` | line 203: expected `declaration` or `scope` — `content list of RevenuExceptionnelOuDifféré` |
| `NSW_community_gaming/nsw_social_housie.catala_en` | 1 | 75 | compiles |  |  |  |
| `NSW_community_gaming/tests/test_nsw_art_union.catala_en` | 2 | 202 | compile error | 4 not run | `assertion` | line 92: `assertion` is not supported yet — `assertion my_gaming.authorized = true` |
| `NSW_community_gaming/tests/test_nsw_charity_housie.catala_en` | 2 | 200 | compile error | 4 not run | `assertion` | line 89: `assertion` is not supported yet — `assertion my_gaming.authorized = true` |
| `NSW_community_gaming/tests/test_nsw_club_bingo.catala_en` | 2 | 214 | compile error | 5 not run | `assertion` | line 73: `assertion` is not supported yet — `assertion my_gaming.authorized = false` |
| `NSW_community_gaming/tests/test_nsw_draw_lottery.catala_en` | 2 | 178 | compile error | 4 not run | `assertion` | line 74: `assertion` is not supported yet — `assertion my_gaming.authorized = true` |
| `NSW_community_gaming/tests/test_nsw_no_draw_lottery.catala_en` | 2 | 189 | compile error | 4 not run | `assertion` | line 82: `assertion` is not supported yet — `assertion my_gaming.authorized = true` |
| `NSW_community_gaming/tests/test_nsw_progressive_lottery.catala_en` | 2 | 165 | compile error | 4 not run | `assertion` | line 65: `assertion` is not supported yet — `assertion my_gaming.authorized = true` |
| `polish_taxes/polish_taxes.catala_pl` | 3 | 159 | compiles |  |  |  |
| `polish_taxes/tests/test_a7_u1_p1.catala_pl` | 2 | 198 | compile error | 2 not run | `assertion` | line 160: `assertion` is not supported yet — `assertion sprzedaż.podatek = $2.00` |
| `polish_taxes/tests/test_a7_u1_p2.catala_pl` | 2 | 198 | compile error | 2 not run | `assertion` | line 160: `assertion` is not supported yet — `assertion sprzedaż.podatek = $2.00` |
| `polish_taxes/tests/test_a7_u1_p3.catala_pl` | 2 | 176 | compile error | 1 not run | `assertion` | line 160: `assertion` is not supported yet — `assertion sprzedaż.podatek = $1.00` |
| `polish_taxes/tests/test_a7_u1_p4.catala_pl` | 2 | 176 | compile error | 1 not run | `assertion` | line 160: `assertion` is not supported yet — `assertion sprzedaż.podatek = $1.00` |
| `polish_taxes/tests/test_a7_u1_p7.catala_pl` | 2 | 176 | compile error | 1 not run | `assertion` | line 160: `assertion` is not supported yet — `assertion sprzedaż.podatek = $1.00` |
| `polish_taxes/tests/test_a7_u1_p9.catala_pl` | 2 | 176 | compile error | 1 not run | `assertion` | line 160: `assertion` is not supported yet — `assertion sprzedaż.podatek = $5.00` |
| `prestations_familiales/Prestations_familiales.catala_fr` | 6 | 767 | compile error |  | `assertion` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `prestations_familiales/tests/tests_ouverture_droits.catala_fr` | 7 | 837 | compile error | 1 not run | `assertion` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `prologue_france/France.catala_fr` | 1 | 51 | compiles |  |  |  |
| `smic/Smic.catala_fr` | 2 | 518 | compile error |  | `assertion` | line 64: `assertion` is not supported yet — `assertion date_courante >= \|2019-01-01\|` |
| `us_tax_code/tests/test_section_121.catala_en` | 5 | 865 | compile error | 6 not run | `Duration.sum`, `Money.max`, `assertion`, `list-comprehension`, `list-type`, `scope-condition` | line 29: expected `declaration` or `scope` — `context periods1 content list of Period` |
| `us_tax_code/tests/test_section_132.catala_en` | 5 | 717 | compile error | 3 not run | `Duration.sum`, `Money.max`, `assertion`, `list-comprehension`, `list-type`, `scope-condition` | line 29: expected `declaration` or `scope` — `context periods1 content list of Period` |
| `us_tax_code/us_tax_code.catala_en` | 4 | 640 | compile error |  | `Duration.sum`, `Money.max`, `assertion`, `list-comprehension`, `list-type`, `scope-condition` | line 29: expected `declaration` or `scope` — `context periods1 content list of Period` |
