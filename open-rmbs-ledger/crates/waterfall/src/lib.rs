use open_rmbs_core::{CashflowPeriod, Deal, Tranche};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const MONTHS_PER_YEAR: Decimal = Decimal::from_parts(12, 0, 0, false, 0);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WaterfallError {
    #[error("cash available cannot be negative")]
    NegativeCashAvailable,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranchePayment {
    pub tranche_id: String,
    pub tranche_name: String,
    pub seniority: u32,
    pub interest_due: Decimal,
    pub interest_paid: Decimal,
    pub unpaid_interest: Decimal,
    pub principal_due: Decimal,
    pub principal_paid: Decimal,
    pub unpaid_principal: Decimal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaterfallResult {
    pub deal_id: String,
    pub period: CashflowPeriod,
    pub cash_available: Decimal,
    pub total_interest_paid: Decimal,
    pub total_principal_paid: Decimal,
    pub remaining_cash: Decimal,
    pub payments: Vec<TranchePayment>,
}

pub fn run_waterfall(
    deal: &Deal,
    period: CashflowPeriod,
    cash_available: Decimal,
) -> Result<WaterfallResult, WaterfallError> {
    if cash_available < Decimal::ZERO {
        return Err(WaterfallError::NegativeCashAvailable);
    }

    let mut remaining_cash = cash_available;
    let mut ordered_tranches: Vec<&Tranche> = deal.tranches.iter().collect();
    ordered_tranches.sort_by_key(|tranche| tranche.seniority);

    let mut payments = Vec::with_capacity(ordered_tranches.len());

    for tranche in ordered_tranches {
        let interest_due = monthly_interest_due(tranche);
        let interest_paid = pay_from_available(&mut remaining_cash, interest_due);

        // This prototype treats scheduled principal as the full outstanding
        // tranche balance after interest has been handled, in seniority order.
        let principal_due = tranche.current_balance;
        let principal_paid = pay_from_available(&mut remaining_cash, principal_due);

        payments.push(TranchePayment {
            tranche_id: tranche.id.clone(),
            tranche_name: tranche.name.clone(),
            seniority: tranche.seniority,
            interest_due,
            interest_paid,
            unpaid_interest: interest_due - interest_paid,
            principal_due,
            principal_paid,
            unpaid_principal: principal_due - principal_paid,
        });
    }

    let total_interest_paid = payments
        .iter()
        .map(|payment| payment.interest_paid)
        .sum::<Decimal>();
    let total_principal_paid = payments
        .iter()
        .map(|payment| payment.principal_paid)
        .sum::<Decimal>();

    Ok(WaterfallResult {
        deal_id: deal.id.clone(),
        period,
        cash_available,
        total_interest_paid,
        total_principal_paid,
        remaining_cash,
        payments,
    })
}

fn monthly_interest_due(tranche: &Tranche) -> Decimal {
    tranche.current_balance * tranche.coupon_rate / MONTHS_PER_YEAR
}

fn pay_from_available(remaining_cash: &mut Decimal, amount_due: Decimal) -> Decimal {
    let amount_paid = (*remaining_cash).min(amount_due);
    *remaining_cash -= amount_paid;
    amount_paid
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use open_rmbs_core::{Currency, Pool};
    use rust_decimal_macros::dec;

    #[test]
    fn waterfall_pays_senior_tranche_before_mezzanine() {
        let deal = test_deal();
        let result = run_waterfall(&deal, test_period(), dec!(100.00)).unwrap();

        let senior = &result.payments[0];
        let mezz = &result.payments[1];

        assert_eq!(senior.tranche_name, "Senior A");
        assert_eq!(senior.interest_paid, dec!(50.0000));
        assert_eq!(senior.principal_paid, dec!(50.0000));
        assert_eq!(mezz.interest_paid, dec!(0));
        assert_eq!(mezz.principal_paid, dec!(0));
    }

    #[test]
    fn insufficient_cash_creates_unpaid_interest_and_principal() {
        let deal = test_deal();
        let result = run_waterfall(&deal, test_period(), dec!(25.00)).unwrap();

        let senior = &result.payments[0];

        assert_eq!(senior.interest_due, dec!(50.0000));
        assert_eq!(senior.interest_paid, dec!(25.00));
        assert_eq!(senior.unpaid_interest, dec!(25.0000));
        assert_eq!(senior.principal_due, dec!(10000));
        assert_eq!(senior.principal_paid, dec!(0));
        assert_eq!(senior.unpaid_principal, dec!(10000));
    }

    #[test]
    fn excess_cash_is_reported_as_remaining_cash() {
        let deal = test_deal();
        let result = run_waterfall(&deal, test_period(), dec!(20000)).unwrap();

        assert_eq!(result.total_interest_paid, dec!(100.0000));
        assert_eq!(result.total_principal_paid, dec!(15000));
        assert_eq!(result.remaining_cash, dec!(4900.0000));
    }

    #[test]
    fn negative_cash_available_is_rejected() {
        let deal = test_deal();
        let error = run_waterfall(&deal, test_period(), dec!(-1)).unwrap_err();

        assert_eq!(error, WaterfallError::NegativeCashAvailable);
    }

    #[test]
    fn zero_cash_records_all_amounts_as_unpaid() {
        let deal = test_deal();
        let result = run_waterfall(&deal, test_period(), Decimal::ZERO).unwrap();

        assert_eq!(result.total_interest_paid, Decimal::ZERO);
        assert_eq!(result.total_principal_paid, Decimal::ZERO);
        assert_eq!(result.remaining_cash, Decimal::ZERO);
        assert!(result
            .payments
            .iter()
            .all(|payment| payment.interest_paid == Decimal::ZERO
                && payment.principal_paid == Decimal::ZERO
                && payment.unpaid_interest == payment.interest_due
                && payment.unpaid_principal == payment.principal_due));
    }

    fn test_deal() -> Deal {
        Deal {
            id: "DEAL-1".to_string(),
            name: "Test RMBS".to_string(),
            pool: Pool {
                id: "POOL-1".to_string(),
                name: "Test Pool".to_string(),
                loans: vec![],
                currency: Currency::USD,
            },
            tranches: vec![
                Tranche {
                    id: "B".to_string(),
                    name: "Mezz B".to_string(),
                    seniority: 2,
                    original_balance: dec!(5000),
                    current_balance: dec!(5000),
                    coupon_rate: dec!(0.12),
                    currency: Currency::USD,
                },
                Tranche {
                    id: "A".to_string(),
                    name: "Senior A".to_string(),
                    seniority: 1,
                    original_balance: dec!(10000),
                    current_balance: dec!(10000),
                    coupon_rate: dec!(0.06),
                    currency: Currency::USD,
                },
            ],
            currency: Currency::USD,
        }
    }

    fn test_period() -> CashflowPeriod {
        CashflowPeriod {
            id: "2026-01".to_string(),
            start_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
            payment_date: NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(),
        }
    }
}
