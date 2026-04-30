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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use open_rmbs_core::CashflowPeriod;
    use open_rmbs_waterfall::TranchePayment;
    use rust_decimal_macros::dec;

    #[test]
    fn report_summary_uses_waterfall_totals() {
        let result = test_result();
        let report = build_waterfall_report(&result);

        assert_eq!(report.deal_id, "DEAL-1");
        assert_eq!(report.period_id, "2026-01");
        assert_eq!(report.totals.cash_available, dec!(1000));
        assert_eq!(report.totals.interest_paid, dec!(50));
        assert_eq!(report.totals.principal_paid, dec!(900));
        assert_eq!(report.totals.remaining_cash, dec!(50));
        assert_eq!(report.payments.len(), 1);
    }

    #[test]
    fn pretty_json_contains_expected_report_fields() {
        let result = test_result();
        let json = waterfall_result_to_pretty_json(&result).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert!(json.contains('\n'));
        assert_eq!(value["deal_id"], "DEAL-1");
        assert_eq!(value["period_id"], "2026-01");
        assert_eq!(value["payment_date"], "2026-02-15");
        assert_eq!(value["payments"][0]["tranche_name"], "Senior A");
        assert_eq!(value["totals"]["remaining_cash"], "50");
    }

    fn test_result() -> WaterfallResult {
        WaterfallResult {
            deal_id: "DEAL-1".to_string(),
            period: CashflowPeriod {
                id: "2026-01".to_string(),
                start_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                end_date: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
                payment_date: NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(),
            },
            cash_available: dec!(1000),
            total_interest_paid: dec!(50),
            total_principal_paid: dec!(900),
            remaining_cash: dec!(50),
            payments: vec![TranchePayment {
                tranche_id: "A".to_string(),
                tranche_name: "Senior A".to_string(),
                seniority: 1,
                interest_due: dec!(50),
                interest_paid: dec!(50),
                unpaid_interest: dec!(0),
                principal_due: dec!(1000),
                principal_paid: dec!(900),
                unpaid_principal: dec!(100),
            }],
        }
    }
}
