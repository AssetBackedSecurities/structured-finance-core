use open_rmbs_waterfall::WaterfallResult;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReportingError {
    #[error("failed to serialize JSON report: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaterfallReport {
    pub deal_id: String,
    pub period_id: String,
    pub payment_date: chrono::NaiveDate,
    pub payments: Vec<open_rmbs_waterfall::TranchePayment>,
    pub totals: WaterfallTotals,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaterfallTotals {
    pub cash_available: Decimal,
    pub interest_paid: Decimal,
    pub principal_paid: Decimal,
    pub remaining_cash: Decimal,
}

pub fn build_waterfall_report(result: &WaterfallResult) -> WaterfallReport {
    WaterfallReport {
        deal_id: result.deal_id.clone(),
        period_id: result.period.id.clone(),
        payment_date: result.period.payment_date,
        payments: result.payments.clone(),
        totals: WaterfallTotals {
            cash_available: result.cash_available,
            interest_paid: result.total_interest_paid,
            principal_paid: result.total_principal_paid,
            remaining_cash: result.remaining_cash,
        },
    }
}

pub fn waterfall_result_to_pretty_json(result: &WaterfallResult) -> Result<String, ReportingError> {
    let report = build_waterfall_report(result);
    Ok(serde_json::to_string_pretty(&report)?)
}
