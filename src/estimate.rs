//! Advance estimates from the 2027 individual ordinary-income rate schedules.

use crate::types::{FilingStatus, TaxError};

/// Estimate 2027 federal ordinary income tax from taxable income in whole dollars.
///
/// Uses the rate schedules in [IRS Revenue Procedure 2026-35, section 3.01](https://www.irs.gov/irb/2026-48_irb).
/// This is a planning estimate for tax year 2027 (generally filed in 2028).
/// The final Form 1040 tax table may produce a different result, particularly
/// for taxable incomes below $100,000. Special tax rates, credits, deductions,
/// and other taxes are outside this calculation. The caller supplies taxable
/// ordinary income after applicable deductions.
///
/// The result is rounded to whole dollars, with half dollars rounded up.
///
/// # Errors
///
/// Returns [`TaxError::NegativeIncome`] if taxable income is negative.
///
/// # Examples
///
/// ```
/// use us_tax_brackets::{estimate_tax_2027, FilingStatus};
///
/// let tax = estimate_tax_2027(FilingStatus::Single, 75_000).unwrap();
/// assert_eq!(tax, 11_042);
/// ```
pub fn estimate_tax_2027(status: FilingStatus, taxable_income: i64) -> Result<i64, TaxError> {
    if taxable_income < 0 {
        return Err(TaxError::NegativeIncome);
    }

    // Finite upper bounds, in whole dollars, from tables 1–4 of section 3.01.
    let bounds = match status {
        FilingStatus::Single => [12_800, 52_025, 109_125, 208_325, 264_550, 661_375],
        FilingStatus::MarriedFilingJointly | FilingStatus::QualifyingSurvivingSpouse => {
            [25_600, 104_050, 218_250, 416_650, 529_100, 793_650]
        }
        FilingStatus::MarriedFilingSeparately => {
            [12_800, 52_025, 109_125, 208_325, 264_550, 396_825]
        }
        FilingStatus::HeadOfHousehold => [18_250, 69_650, 109_100, 208_300, 264_550, 661_350],
    };
    const RATES: [i128; 7] = [10, 12, 22, 24, 32, 35, 37];

    // Accumulate cents exactly and round only the final total. Wider
    // intermediates prevent overflow even for i64::MAX dollars of income.
    let income = i128::from(taxable_income);
    let mut lower = 0;
    let mut tax_cents = 0;
    for (index, rate) in RATES.into_iter().enumerate() {
        let upper = bounds.get(index).map_or(income, |&bound| i128::from(bound));
        let amount = (income.min(upper) - lower).max(0);
        tax_cents += amount * rate;
        if income <= upper {
            break;
        }
        lower = upper;
    }

    Ok(((tax_cents + 50) / 100) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use FilingStatus::*;

    #[test]
    fn matches_irs_bracket_boundaries() {
        // Each tuple contains an official upper bound and the cumulative tax
        // at that point, in cents, from Rev. Proc. 2026-35 section 3.01.
        let cases = [
            (
                Single,
                [
                    (12_800, 128_000),
                    (52_025, 598_700),
                    (109_125, 1_854_900),
                    (208_325, 4_235_700),
                    (264_550, 6_034_900),
                    (661_375, 19_923_775),
                ],
            ),
            (
                MarriedFilingJointly,
                [
                    (25_600, 256_000),
                    (104_050, 1_197_400),
                    (218_250, 3_709_800),
                    (416_650, 8_471_400),
                    (529_100, 12_069_800),
                    (793_650, 21_329_050),
                ],
            ),
            (
                MarriedFilingSeparately,
                [
                    (12_800, 128_000),
                    (52_025, 598_700),
                    (109_125, 1_854_900),
                    (208_325, 4_235_700),
                    (264_550, 6_034_900),
                    (396_825, 10_664_525),
                ],
            ),
            (
                HeadOfHousehold,
                [
                    (18_250, 182_500),
                    (69_650, 799_300),
                    (109_100, 1_667_200),
                    (208_300, 4_048_000),
                    (264_550, 5_848_000),
                    (661_350, 19_736_000),
                ],
            ),
        ];
        let rates = [10, 12, 22, 24, 32, 35, 37];
        for (status, brackets) in cases {
            for (index, (bound, cents)) in brackets.into_iter().enumerate() {
                assert_eq!(
                    estimate_tax_2027(status, bound - 100),
                    Ok((cents + 50) / 100 - rates[index])
                );
                assert_eq!(estimate_tax_2027(status, bound), Ok((cents + 50) / 100));
                assert_eq!(
                    estimate_tax_2027(status, bound + 100),
                    Ok((cents + 50) / 100 + rates[index + 1])
                );
            }
        }
    }

    #[test]
    fn whole_dollar_rounding_and_input_validation() {
        assert_eq!(estimate_tax_2027(Single, -1), Err(TaxError::NegativeIncome));
        assert_eq!(estimate_tax_2027(Single, 0), Ok(0));
        assert_eq!(estimate_tax_2027(Single, 4), Ok(0));
        assert_eq!(estimate_tax_2027(Single, 5), Ok(1));
        assert_eq!(estimate_tax_2027(Single, 75_000), Ok(11_042));
        let tax = estimate_tax_2027(Single, i64::MAX).unwrap();
        assert!(tax > 0 && tax < i64::MAX);
    }

    #[test]
    fn surviving_spouse_uses_joint_rates() {
        for income in [0, 25_600, 75_000, 104_050, 218_250, 793_650, 1_000_000] {
            assert_eq!(
                estimate_tax_2027(QualifyingSurvivingSpouse, income),
                estimate_tax_2027(MarriedFilingJointly, income)
            );
        }
    }
}
