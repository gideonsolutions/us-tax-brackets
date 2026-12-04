## ADDED Requirements

### Requirement: 2027 ordinary income tax estimates

The crate SHALL expose an ordinary-income rate-schedule estimate for tax year
2027 using IRS Revenue Procedure 2026-35 section 3.01.

#### Scenario: Nonnegative taxable income

- **WHEN** a caller provides an individual filing status and nonnegative taxable income in whole dollars
- **THEN** the estimate applies the corresponding progressive rate schedule and rounds the final result to the nearest whole dollar, with half dollars rounded up

#### Scenario: Negative income

- **WHEN** the caller provides negative income
- **THEN** the estimate returns the existing NegativeIncome error

#### Scenario: Qualifying surviving spouse

- **WHEN** the filing status is qualifying surviving spouse
- **THEN** the estimate uses the joint-return schedule

### Requirement: Historical filing API compatibility

The existing compute_tax API SHALL continue to use the published Form 1040
Tax Table or Tax Computation Worksheet for existing supported years.

#### Scenario: Planning estimate

- **WHEN** a caller needs a tax year 2027 calculation
- **THEN** the separate estimate API is available and documented as a rate-schedule estimate

#### Scenario: Historical computation

- **WHEN** the caller invokes compute_tax for an existing supported year
- **THEN** its behavior and existing public enum variants remain unchanged
