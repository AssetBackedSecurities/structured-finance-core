# open-rmbs-ledger

`open-rmbs-ledger` is an open-source Rust prototype for off-chain RMBS/ABS pool modeling, waterfall calculation, reporting, and audit hashing.

The current Cargo workspace lives in [`open-rmbs-ledger/`](open-rmbs-ledger/).

## What This Is

This project explores a hybrid structured finance architecture:

- Off-chain: pool data, deal terms, waterfall calculations, JSON reports, and audit artifacts.
- On-chain later: note registry metadata and anchoring of report hashes.

The prototype keeps borrower-level and pool-level data off-chain. Reports can be serialized and hashed, and the resulting hash can later be anchored on-chain as a tamper-evident audit reference.

```mermaid
flowchart LR
    Inputs["Synthetic deal and pool inputs"]
    Core["Domain models"]
    Waterfall["Waterfall engine"]
    Report["JSON report"]
    Hash["SHA-256 audit hash"]
    Chain["Future on-chain anchor"]

    Inputs --> Core --> Waterfall --> Report --> Hash
    Hash -. later .-> Chain
```

## What This Is Not

This is not a regulated securities platform, trustee system, servicer system, calculation agent, trading venue, rating model, investor disclosure product, or production financial infrastructure.

It is research software only.

## Workspace

The Rust workspace contains:

- `crates/core`: domain models for loans, pools, tranches, deals, periods, and currencies.
- `crates/waterfall`: deterministic seniority-based waterfall logic.
- `crates/reporting`: JSON report generation.
- `crates/audit`: SHA-256 report hashing.
- `examples/basic_rmbs.json`: synthetic dummy RMBS example data.

## Development

```bash
cd open-rmbs-ledger
cargo test
```

The implementation uses `rust_decimal::Decimal` for money, rates, coupons, and payments. It intentionally avoids `f64` for financial amounts.

## Legal Disclaimer

This is research software only and not financial, legal, investment, accounting, tax, or regulatory advice. It must not be used to issue, offer, sell, trade, service, administer, value, rate, or report regulated securities or financial products.
