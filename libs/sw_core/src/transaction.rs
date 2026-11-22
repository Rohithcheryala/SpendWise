use jiff::civil::DateTime;
use uuid::Uuid;

pub struct Transaction {
    pub id: Uuid,
    pub kind: TransactionKind,
    pub occurred_at: DateTime,
    pub description: Option<String>,
}

pub struct TransactionEntry {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub account_id: Uuid,
    pub amount_paise: i64,
}

pub enum TransactionKind {
    Expense,
    Income,
    Transfer,
    Loan,
    LoanRepayment,
    Split,
    Investment,
    Opening,
    Reconciliation,
}

pub enum TransactionStatus {
    Buffer,
    Confirmed,
}

pub enum TransactionSource {
    Sms,
    QrScan,
    Manual,
    Split,
    Notification,
    Statement,
}
