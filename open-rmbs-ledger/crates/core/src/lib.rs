use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Currency {
    USD,
    EUR,
    GBP,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Loan {
    pub id: String,
    pub borrower_id: String,
    pub original_balance: Decimal,
    pub current_balance: Decimal,
    pub annual_rate: Decimal,
    pub maturity_date: NaiveDate,
    pub currency: Currency,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pool {
    pub id: String,
    pub name: String,
    pub loans: Vec<Loan>,
    pub currency: Currency,
}

impl Pool {
    pub fn current_balance(&self) -> Decimal {
        self.loans
            .iter()
            .map(|loan| loan.current_balance)
            .sum::<Decimal>()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tranche {
    pub id: String,
    pub name: String,
    /// Lower numbers are paid first in the waterfall.
    pub seniority: u32,
    pub original_balance: Decimal,
    pub current_balance: Decimal,
    pub coupon_rate: Decimal,
    pub currency: Currency,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CashflowPeriod {
    pub id: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub payment_date: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Deal {
    pub id: String,
    pub name: String,
    pub pool: Pool,
    pub tranches: Vec<Tranche>,
    pub currency: Currency,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    #[test]
    fn pool_current_balance_sums_loan_balances() {
        let pool = Pool {
            id: "POOL-1".to_string(),
            name: "Test Pool".to_string(),
            loans: vec![
                test_loan("LN-1", dec!(100000.25)),
                test_loan("LN-2", dec!(250000.75)),
                test_loan("LN-3", dec!(0)),
            ],
            currency: Currency::USD,
        };

        assert_eq!(pool.current_balance(), dec!(350001.00));
    }

    #[test]
    fn deal_serializes_decimal_amounts_as_json_strings() {
        let deal = Deal {
            id: "DEAL-1".to_string(),
            name: "Serializable Deal".to_string(),
            pool: Pool {
                id: "POOL-1".to_string(),
                name: "Serializable Pool".to_string(),
                loans: vec![test_loan("LN-1", dec!(123456.78))],
                currency: Currency::USD,
            },
            tranches: vec![Tranche {
                id: "A".to_string(),
                name: "Senior A".to_string(),
                seniority: 1,
                original_balance: dec!(100000),
                current_balance: dec!(98765.43),
                coupon_rate: dec!(0.045),
                currency: Currency::USD,
            }],
            currency: Currency::USD,
        };

        let json = serde_json::to_value(&deal).unwrap();

        assert_eq!(json["pool"]["loans"][0]["current_balance"], "123456.78");
        assert_eq!(json["tranches"][0]["coupon_rate"], "0.045");
    }

    fn test_loan(id: &str, current_balance: Decimal) -> Loan {
        Loan {
            id: id.to_string(),
            borrower_id: format!("BORROWER-{id}"),
            original_balance: current_balance,
            current_balance,
            annual_rate: dec!(0.05),
            maturity_date: NaiveDate::from_ymd_opt(2056, 1, 1).unwrap(),
            currency: Currency::USD,
        }
    }
}
