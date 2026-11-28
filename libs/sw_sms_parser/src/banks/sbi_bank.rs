use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::{
    bank::{
        Bank, Decimal, TxnType, account_last4_rules_default, amount_rules_default,
        available_limit_rules_default, balance_rules_default, clean_merchant_default,
        is_investment_transaction_default, is_transaction_default, is_valid_account_last4,
        is_valid_merchant_name, last4_digits, merchant_rules_default, reference_rules_default,
        txn_type_rules_default,
    },
    rule::{Ctx, Rule},
};

pub const SBI_SENDERS: [&str; 6] = ["SBI", "SBIINB", "SBIUPI", "SBICRD", "ATMSBI", "SBI CARDS"];
pub static DLT_REGEX_PATTERNS: LazyLock<[Regex; 4]> = LazyLock::new(|| {
    [
        Regex::new(r"^[A-Z]{2}-SBIBK-S$").unwrap(),
        Regex::new(r"^[A-Z]{2}-SBIBK-[TPG]$").unwrap(),
        Regex::new(r"^[A-Z]{2}-SBIBK$").unwrap(),
        Regex::new(r"^[A-Z]{2}-SBI$").unwrap(),
    ]
});

fn sbi_can_handle(sender: &str) -> bool {
    let sender = sender.to_ascii_uppercase();

    SBI_SENDERS.contains(&sender.as_str())
        || DLT_REGEX_PATTERNS.iter().any(|re| re.is_match(&sender))
}

pub fn sbi_available_limit_rules() -> Vec<Rule<Decimal>> {
    // Pattern: "available limit is Rs.1,235.00"
    Vec::from([
        Rule::pattern(
            r"(?i)available\s+limit\s+is\s+Rs\.?\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)Your\s+available\s+limit\s+is\s+Rs\.?\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
    ])
    .into_iter()
    .chain(available_limit_rules_default())
    .collect()
}

pub fn sbi_amount_rules() -> Vec<Rule<Decimal>> {
    Vec::from([
        // Pattern for transaction number format: "transaction number 1234 for Rs.383.00"
        Rule::pattern(
            r"(?i)transaction\s+number\s+\d+\s+for\s+Rs\.?\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern for credit card payment: "payment of Rs.1,644.55"
        Rule::pattern(
            r"(?i)payment\s+of\s+Rs\.?\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern for credit card spending: "Rs.259.00 spent"
        Rule::pattern(
            r"(?i)Rs\.?\s*([0-9,]+(?:\.\d{2})?)\s+spent",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 0: A/C debited by 20.0 (UPI format)
        Rule::pattern(
            r"(?i)debited\s+by\s+(\d+(?:,\d{3})*(?:\.\d{1,2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 0a: A/c credited by Rs.500 (UPI format)
        Rule::pattern(
            r"(?i)credited\s+by\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{1,2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 1: Rs 500 debited
        Rule::pattern(
            r"(?i)Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)\s+(?:has\s+been\s+)?debited",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 2: INR 500 debited
        Rule::pattern(
            r"(?i)INR\s*(\d+(?:,\d{3})*(?:\.\d{2})?)\s+(?:has\s+been\s+)?debited",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 3: Rs 500 credited
        Rule::pattern(
            r"(?i)Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)\s+(?:has\s+been\s+)?credited",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 4: INR 500 credited
        Rule::pattern(
            r"(?i)INR\s*(\d+(?:,\d{3})*(?:\.\d{2})?)\s+(?:has\s+been\s+)?credited",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 5: withdrawn Rs 500
        Rule::pattern(
            r"(?i)withdrawn\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 6: transferred Rs 500
        Rule::pattern(
            r"(?i)transferred\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 7: UPI patterns - "paid to MERCHANT@upi Rs 500"
        Rule::pattern(
            r"(?i)paid\s+to\s+[\w.-]+@[\w]+\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 8: ATM withdrawal - "ATM withdrawal of Rs 500"
        Rule::pattern(
            r"(?i)ATM\s+withdrawal\s+of\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 9: YONO Cash withdrawal - "Yono Cash Rs 3000 w/d@SBI ATM"
        Rule::pattern(
            r"(?i)Yono\s+Cash\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
    ])
    .into_iter()
    .chain(amount_rules_default())
    .collect()
}

#[rustfmt::skip]
pub fn sbi_txn_type_rules() -> Vec<Rule<TxnType>> {
    let when = Rule::when;

    Vec::from([
        when(|m| m.to_ascii_lowercase().contains("withdrawn"),                                   TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("transferred"),                                 TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("paid to"),                                     TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("atm withdrawal"),                              TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("by sbi debit card"),                           TxnType::Expense),
    ])
    .into_iter()
    .chain(txn_type_rules_default())
    .collect()
}

pub fn sbi_merchant_rules() -> Vec<Rule<String>> {
    Vec::from([
        // Pattern for "done at <location>": "done at -string of number redacted- on"
        Rule::pattern(r"(?i)done\s+at\s+([^.\n]+?)(?:\s+on\s+|$)", "-1", |m, _| {
            Some(clean_merchant_default(m)).filter(|m| is_valid_merchant_name(m))
        }),
        // Pattern 0: trf to Merchant (UPI format)
        Rule::pattern(
            r"(?i)trf\s+to\s+([^.\n]+?)(?:\s+Ref|\s+ref|$)",
            "-1",
            |m, _| Some(clean_merchant_default(m)).filter(|m| is_valid_merchant_name(m)),
        ),
        // Pattern 0a: transfer from Sender (credit format)
        Rule::pattern(
            r"(?i)transfer\s+from\s+([^.\n]+?)(?:\s+Ref|\s+ref|$)",
            "-1",
            |m, _| Some(clean_merchant_default(m)).filter(|m| is_valid_merchant_name(m)),
        ),
        // Pattern 1: paid to MERCHANT@upi
        Rule::pattern(r"(?i)paid\s+to\s+([\w.-]+)@[\w]+", "-1", |m, _| {
            Some(clean_merchant_default(m)).filter(|m| is_valid_merchant_name(m))
        }),
        // Pattern 2: YONO Cash ATM - "w/d@SBI ATM S1NW000093009"
        Rule::pattern(r"(?i)w/d@SBI\s+ATM\s+([A-Z0-9]+)", "-1", |m, _| {
            Some(clean_merchant_default(m))
                .filter(|m| is_valid_merchant_name(m))
                .and_then(|n| Some(format!("YONO Cash ATM - {}", n)))
        }),
        // Pattern 2a: Regular ATM location
        Rule::pattern(
            r"(?i)ATM\s+(?:withdrawal\s+)?(?:at\s+)?([^.\n]+?)(?:\s+on|\s+Avl)",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m))
                    .filter(|m| is_valid_merchant_name(m))
                    .and_then(|n| Some(format!("ATM - {}", n)))
            },
        ),
        // Pattern 3: NEFT/IMPS/RTGS with beneficiary
        Rule::pattern(
            r"(?i)(?:NEFT|IMPS|RTGS)[^:]*:\s*([^.\n]+?)(?:\s+Ref|\s+on|$)",
            "-1",
            |m, _| Some(clean_merchant_default(m)).filter(|m| is_valid_merchant_name(m)),
        ),
    ])
    .into_iter()
    .chain(merchant_rules_default())
    .collect()
}

pub fn sbi_account_last4_rules() -> Vec<Rule<String>> {
    fn process(c: &str, ctx: &Ctx) -> Option<String> {
        let last4_num = last4_digits(c)?;

        if is_valid_account_last4(&last4_num, ctx.msg) {
            return Some(last4_num);
        }
        None
    }
    Vec::from([
        // Pattern for debit card: "by SBI Debit Card <last4>"
        Rule::pattern(r"(?i)by\s+SBI\s+Debit\s+Card\s+([\w\-]+)", "-1", process),
        // Pattern 1: A/c XNNNN or A/c XXNNNN
        Rule::pattern(r"(?i)A/c\s+([X*\d]+)", "-1", process),
        // Pattern 2: from A/c ending 1234
        Rule::pattern(r"(?i)A/c\s+ending\s+(\d{4})", "-1", process),
        // Pattern 3: a/c no. XX1234
        Rule::pattern(r"(?i)a/c\s+no\.?\s+([X*\d]+)", "-1", process),
    ])
    .into_iter()
    .chain(account_last4_rules_default())
    .collect()
}

pub fn sbi_balance_rules() -> Vec<Rule<Decimal>> {
    Vec::from([
        // Pattern for updated balance: "Your updated available balance is Rs.999999999"
        Rule::pattern(
            r"(?i)Your\s+updated\s+available\s+balance\s+is\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 1: Avl Bal Rs 1000.00
        Rule::pattern(
            r"(?i)Avl\s+Bal\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 2: Available Balance: Rs 1000
        Rule::pattern(
            r"(?i)Available\s+Balance:?\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern 3: Bal: Rs 1000
        Rule::pattern(
            r"(?i)Bal:?\s+Rs\.?\s*(\d+(?:,\d{3})*(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
    ])
    .into_iter()
    .chain(balance_rules_default())
    .collect()
}

pub fn sbi_reference_rules() -> Vec<Rule<String>> {
    Vec::from([
        // Pattern for transaction number: "transaction number <alphanumeric>"
        Rule::pattern((r"(?i)transaction\s+number\s+([\w\-]+)"), "-1", |r, _| {
            Some(r.to_string())
        }),
        // Pattern 1: Ref No 123456789
        Rule::pattern((r"(?i)Ref\s+No\.?\s*(\w+)"), "-1", |r, _| {
            Some(r.to_string())
        }),
        // Pattern 2: Txn# 123456
        Rule::pattern((r"(?i)Txn#\s*(\w+)"), "-1", |r, _| Some(r.to_string())),
        // Pattern 3: transaction ID 123456
        Rule::pattern((r"(?i)transaction\s+ID:?\s*(\w+)"), "-1", |r, _| {
            Some(r.to_string())
        }),
    ])
    .into_iter()
    .chain(reference_rules_default())
    .collect()
}

pub fn sbi_is_transaction_message(message: &str) -> bool {
    // Normalize Unicode first (SBI Card uses Math Sans-Serif characters)
    let normalized_message = normalize_unicode_text(message);
    let lower_message = normalized_message.to_lowercase();
    // Skip e-statement notifications
    if (lower_message.contains("e-statement of sbi credit card")) {
        return false;
    }

    // Skip future/pending transactions
    if (lower_message.contains("is due for")) {
        return false;
    }

    // Skip credit card application status messages
    if (lower_message.contains("sbi card application")
        || lower_message.contains("process your app.no")
        || lower_message.contains("track your application status"))
    {
        return false;
    }

    // Skip UPI-Mandate creation notifications
    // if (isEMandateNotification(normalizedMessage) || isUPIMandateNotification(normalizedMessage)) {
    //     return false;
    // }

    // SBI Debit Card transactions
    if (lower_message.contains("by sbi debit card")) {
        return true;
    }

    // SBI Credit Card spending
    if (lower_message.contains("spent") && lower_message.contains("credit card")) {
        return true;
    }

    // Fall back to base class for other checks
    is_transaction_default(&lower_message)
}

fn normalize_unicode_text(message: &str) -> String {
    message.nfkd().filter(|c| c.is_ascii()).collect()
}

pub fn bank() -> Bank {
    Bank {
        name: "State Bank of India",
        currency: "INR",
        is_mobile_wallet: false,
        can_handle: sbi_can_handle,
        txn_type_rules: sbi_txn_type_rules(),
        merchant_rules: sbi_merchant_rules(),
        amount_rules: sbi_amount_rules(),
        reference_rules: sbi_reference_rules(),
        account_last4_rules: sbi_account_last4_rules(),
        balance_rules: sbi_balance_rules(),
        is_txn: sbi_is_transaction_message,
        is_investment_txn: is_investment_transaction_default,
        avalable_limit_rules: sbi_available_limit_rules(),
    }
}
