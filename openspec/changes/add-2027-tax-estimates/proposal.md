## Why

The IRS has published the 2027 rate schedules in Revenue Procedure 2026-35.
Consumers need early planning estimates for taxable ordinary income before the
final 2027 Form 1040 Tax Table and Tax Computation Worksheet are available.

## What Changes

- Add a separate whole-dollar estimate API for tax year 2027.
- Support all individual filing statuses with the published rate schedules.
- Keep the existing Form 1040 compute_tax contract and supported TaxYear values.

## Impact

Additive Rust API with no new dependencies or changes to historical data.
