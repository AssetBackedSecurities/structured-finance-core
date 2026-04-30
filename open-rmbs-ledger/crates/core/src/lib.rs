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
