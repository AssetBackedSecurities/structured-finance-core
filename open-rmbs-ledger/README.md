# open-rmbs-ledger

`open-rmbs-ledger` is an open-source Rust prototype for exploring off-chain RMBS/ABS pool modeling, deterministic waterfall calculations, reporting, and audit hashing.

This repository is intended for research, education, and software design experiments. It is not a regulated securities platform, servicing system, trustee system, calculation agent, trading venue, or investor disclosure product.

## Architecture

The prototype uses a hybrid architecture:

- Off-chain: loan and pool data, tranche definitions, waterfall calculation, JSON reporting, and reproducible audit artifacts.
- On-chain later: note registry metadata and anchoring of report hashes for timestamped audit trails.

The first version deliberately keeps all financial logic off-chain. Reports can be hashed with SHA-256, and those hashes may later be anchored on-chain without putting borrower-level or pool-level data on-chain.

## Workspace

The Cargo workspace contains four crates:

- `open-rmbs-core`: domain models such as `Loan`, `Pool`, `Tranche`, `Deal`, and `CashflowPeriod`.
- `open-rmbs-waterfall`: deterministic interest-then-principal waterfall logic.
- `open-rmbs-reporting`: pretty JSON report generation from waterfall results.
- `open-rmbs-audit`: SHA-256 hashing utilities for report audit artifacts.

An example synthetic deal is available at `examples/basic_rmbs.json`.

## Financial Model

This prototype avoids floating point arithmetic for money. Balances, rates, coupons, and payments use `rust_decimal::Decimal`.

The initial waterfall is intentionally simple:

1. Sort tranches by seniority, with lower seniority numbers paid first.
2. Pay each tranche's periodic interest before principal.
3. Pay principal in the same seniority order.
4. Record unpaid interest and unpaid principal when cash is insufficient.

The model is minimal by design and should be extended carefully for real-world concepts such as day-count conventions, servicing advances, trigger tests, reserve accounts, losses, delinquency status, prepayments, fees, and deal-specific priority-of-payments rules.

## Running Tests

```bash
cargo test
```

## Legal Disclaimer

This is research software only and not financial, legal, investment, accounting, tax, or regulatory advice. It must not be used to issue, offer, sell, trade, service, administer, value, rate, or report regulated securities or financial products.
