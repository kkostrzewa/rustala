//! First example: the income tax from Catala's tutorial.
//!
//! The `rustala!` block generates `Individual`, `IncomeTaxComputationIn`,
//! `IncomeTaxComputationOut` and `income_tax_computation`.

use rustala::rustala;

rustala! {
  //! # Income tax code
  //! The individual's tax is computed as follows.

  declaration structure Individual:
    data income content money
    data number_of_children content integer

  declaration scope IncomeTaxComputation:
    input individual content Individual
    internal fixed_percentage content decimal
    output income_tax content money

  /// ## Article 2
  /// The income tax for an individual is defined as a fixed
  /// percentage of the individual's income.
  scope IncomeTaxComputation:
    label article_2
    definition fixed_percentage equals 30%
    definition income_tax equals
      individual.income * fixed_percentage

  /// ## Article 3
  /// If the individual is in charge of 2 or more children, then the
  /// fixed percentage mentioned at article 2 is equal to 20%.
  scope IncomeTaxComputation:
    exception article_2
    definition fixed_percentage
      under condition individual.number_of_children >= 2
      consequence equals 20%
}


fn compute(income: &str, children: i64) -> rustala::Money {
    let input = IncomeTaxComputationIn {
        individual: Individual {
            income: income.parse().unwrap(),
            number_of_children: children.into(),
        },
    };
    income_tax_computation(&input).unwrap().income_tax
}

#[test]
fn article_2_applies_without_children() {
    assert_eq!(compute("$50,000", 0).to_string(), "$15,000.00");
}

#[test]
fn article_3_overrides_article_2_with_two_children() {
    assert_eq!(compute("$50,000", 2).to_string(), "$10,000.00");
}

#[test]
fn tax_is_rounded_to_the_cent() {
    assert_eq!(compute("$100.01", 0).to_string(), "$30.00");
}
