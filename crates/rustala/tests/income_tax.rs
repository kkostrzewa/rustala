//! First example: the income tax from Catala's tutorial.
//!
//! The `rustala!` block is the source. `expected_expansion` is the code the
//! macro should generate for it, written by hand until the macro exists.
//! The tests run against that hand-written code.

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

mod expected_expansion {
    use rustala::runtime::{resolve, Decimal, Definition, Error, Group, Integer, Money, SourceInfo};

    const ARTICLE_2: &str = "## Article 2\nThe income tax for an individual is defined as a fixed\npercentage of the individual's income.";
    const ARTICLE_3: &str = "## Article 3\nIf the individual is in charge of 2 or more children, then the\nfixed percentage mentioned at article 2 is equal to 20%.";

    #[derive(Clone, Debug)]
    pub struct Individual {
        pub income: Money,
        pub number_of_children: Integer,
    }

    #[derive(Clone, Debug)]
    pub struct IncomeTaxComputationIn {
        pub individual: Individual,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct IncomeTaxComputationOut {
        pub income_tax: Money,
    }

    pub fn income_tax_computation(input: &IncomeTaxComputationIn) -> Result<IncomeTaxComputationOut, Error> {
        let individual = &input.individual;

        let fixed_percentage: Decimal = resolve(
            "fixed_percentage",
            &Group::new(vec![Definition::always(
                SourceInfo { label: Some("article_2"), law: ARTICLE_2, file: file!(), line: 27 },
                || Ok(Decimal::percent(30)),
            )])
            .with_exceptions(vec![Group::new(vec![Definition::new(
                SourceInfo { label: None, law: ARTICLE_3, file: file!(), line: 36 },
                || Ok(individual.number_of_children >= Integer::from(2)),
                || Ok(Decimal::percent(20)),
            )])]),
        )?;

        let income_tax: Money = resolve(
            "income_tax",
            &Group::new(vec![Definition::always(
                SourceInfo { label: None, law: ARTICLE_2, file: file!(), line: 28 },
                || Ok(&individual.income * &fixed_percentage),
            )]),
        )?;

        Ok(IncomeTaxComputationOut { income_tax })
    }
}

use expected_expansion::*;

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
