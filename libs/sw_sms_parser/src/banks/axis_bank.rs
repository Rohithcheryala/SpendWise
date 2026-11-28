use std::sync::LazyLock;

use regex::Regex;

use crate::{
    bank::{
        Bank, Decimal,
        TxnType::{self, Credit},
        account_last4_rules_default, amount_rules_default, available_limit_rules_default,
        balance_rules_default, clean_merchant_default, extract_last4_digits_default,
        is_investment_transaction_default, is_transaction_default, is_valid_merchant_name,
        merchant_rules_default, reference_rules_default, txn_type_rules_default,
    },
    rule::Rule,
};

pub const AXIS_SENDERS: [&str; 4] = ["AXIS BANK", "AXISBANK", "AXISBK", "AXISB"];
pub static DLT_REGEX_PATTERNS: LazyLock<[Regex; 5]> = LazyLock::new(|| {
    [
        Regex::new("^[A-Z]{2}-AXISBK-S$").unwrap(),
        Regex::new("^[A-Z]{2}-AXISBANK-S$").unwrap(),
        Regex::new("^[A-Z]{2}-AXIS-S$").unwrap(),
        Regex::new("^[A-Z]{2}-AXISBK$").unwrap(),
        Regex::new("^[A-Z]{2}-AXIS$").unwrap(),
        // Regex::new(r"^[A-Z]{2}-AXISBK.*$").unwrap(),
        // Regex::new(r"^[A-Z]{2}-AXIS.*$").unwrap(),
        // Regex::new(r"^AXIS-[A-Z]+$").unwrap(),
        // Regex::new(r"^[A-Z]{2}-AXISB.*$").unwrap(),
    ]
});

fn axis_can_handle(sender: &str) -> bool {
    let sender = sender.to_ascii_uppercase();

    AXIS_SENDERS.contains(&sender.as_str())
        || DLT_REGEX_PATTERNS.iter().any(|re| re.is_match(&sender))
}

fn axis_amount_rules() -> Vec<Rule<Decimal>> {
    Vec::from([
        Rule::pattern(
            r"(?i)INR\s+([0-9,]+(?:\.\d{2})?)\s+debited",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)INR\s+([0-9,]+(?:\.\d{2})?)\s+credited",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)Payment\s+of\s+INR\s+([0-9,]+(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
    ])
    .into_iter()
    .chain(amount_rules_default())
    .collect()
}

fn axis_merchant_rules() -> Vec<Rule<String>> {
    Vec::from([
        // ATM withdrawal detection
        // Pattern: "debited from A/c no. XX589034 on AXIS BANK L" or similar
        Rule::when(
            |m| m.contains("debited from a/c no.") && m.contains(" on axis bank"),
            "ATM".to_string(),
        ),
        // Also check for explicit ATM mentions
        Rule::when(
            |m| (m.contains("atm") || m.contains("cash withdrawal")) && m.contains("debited"),
            "ATM".to_string(),
        ),
        // Debit card transaction pattern (Issue #120)
        // Pattern: "debited from A/c no. XXxxxxy on BURGRILL 04-12-2025 13:13:27 IST"
        // Extract merchant name between "on" and the date pattern
        Rule::pattern(
            r"(?i)debited from A/c no\. [^\s]+ on ([^0-9]+?)(?:\d{2}-\d{2}-\d{4})",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m)) //
                    .filter(|m| is_valid_merchant_name(m))
            },
        ),
        // Credit card "Spent" transactions with merchant on separate line
        // Format 1: "Spent INR 131\nAxis Bank Card no. XX0818\n05-10-25 09:43:27 IST\nSwiggy Limi\nAvl Limit:"
        // Format 2: "Spent\nCard no. XX7441\nINR 562\n01-09-25 12:04:18\nAVENUE SUPE\nAvl Lmt"
        Rule::pattern(
            r"(?i)Spent[\s\S]*?IST\s*\n\s*([^\n]+?)(?:\s*\n|\s*Avl Limit:|\s*Avl Lmt|\s*Not you?)",
            "-1",
            |m, _| {
                // strip truncated suffixes: "Swiggy Limi", "Amazon Pay", "AVENUE SUPE"
                static TRUNCATED: LazyLock<Regex> =
                    LazyLock::new(|| Regex::new(r"\s+(?:Limi|Pay|SUPE)$").unwrap());

                let trimmed = TRUNCATED.replace(m, "");
                let cleaned = clean_merchant_default(&trimmed);
                if is_valid_merchant_name(&cleaned) {
                    Some(cleaned)
                } else {
                    None
                }
            },
        ),
        // Alternative pattern without IST (for formats that use different time formats)
        Rule::pattern(
            r"(?i)Spent[\s\S]*?\d{2}-\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\s*\n\s*([^\n]+?)(?:\s*\n|\s*Avl Limit:|\s*Avl Lmt|\s*Not you?)",
            "-1",
            |m, _| {
                // strip truncated suffixes: "Swiggy Limi", "Amazon Pay", "AVENUE SUPE"
                static TRUNCATED: LazyLock<Regex> =
                    LazyLock::new(|| Regex::new(r"\s+(?:Limi|Pay|SUPE)$").unwrap());

                let trimmed = TRUNCATED.replace(m, "");
                let cleaned = clean_merchant_default(&trimmed);
                if is_valid_merchant_name(&cleaned) {
                    Some(cleaned)
                } else {
                    None
                }
            },
        ),
        Rule::pattern(
            r"(?i)UPI/[^/]+/[^/]+/([^\n]+?)(?:\s*Not you|\s*$)",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m))
                    .filter(|m| is_valid_merchant_name(m))
            },
        ),
        Rule::pattern(
            r"(?i)UPI/P2A/[^/]+/([^\n]+?)(?:\s*Not you|\s*$)",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m))
                    .filter(|m| is_valid_merchant_name(m))
            },
        ),
        Rule::pattern(
            r"(?i)Info\s*[-–]\s*([^.\n]+?)(?:\.\s*Chk|\s*$)",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m))
                    .filter(|m| is_valid_merchant_name(m))
            },
        ),
    ])
    .into_iter()
    .chain(merchant_rules_default())
    .collect()
}

fn axis_account_last4_rules() -> Vec<Rule<String>> {
    Vec::from([
        // Pattern 1: "A/c no. XXNNNN" or "A/c no. XXxxxxy"
        Rule::pattern(r"(?i)A/c\s+no\.\s+([X*xX\d]+)", "-1", |s, _| {
            extract_last4_digits_default(s)
        }),
        // Pattern 2: "Card no. XXNNNN"
        Rule::pattern(r"(?i)Card\s+no\.\s+([X*\d]+)", "-1", |s, _| {
            extract_last4_digits_default(s)
        }),
        // Pattern 3: "Credit Card XXNNNN"
        Rule::pattern(r"(?i)Credit\s+Card\s+([X*\d]+)", "-1", |s, _| {
            extract_last4_digits_default(s)
        }),
    ])
    .into_iter()
    .chain(account_last4_rules_default())
    .collect()
}

fn axis_reference_rules() -> Vec<Rule<String>> {
    Vec::from([Rule::pattern(r"(?i)UPI/[^/]+/([0-9]+)", "-1", |s, _| {
        Some(s.to_string())
    })])
    .into_iter()
    .chain(reference_rules_default())
    .collect()
}
// fn hdfc_is_investment_transaction(lower_message: &str) -> bool {}

fn axis_is_transaction_message(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();

    // Skip OTP messages
    // Skip Axis-specific payment confirmation messages (payment TO card, not spending)
    if (lower.contains("payment")
        && lower.contains("has been received")
        && lower.contains("towards your axis bank"))
    {
        return false;
    }

    is_transaction_default(message)
}

#[rustfmt::skip]
fn axis_txn_type_rules() -> Vec<Rule<TxnType>> {
    let when = Rule::when;

    Vec::from([
        when(|m| m.contains("avl limit") || m.contains("avl lmt"),              Credit),
        when(|m| (m.contains("credit card") || m.contains(" cc "))
                             && (m.contains("debited") || m.contains("spent")),             Credit),
    ])
    .into_iter()
    .chain(txn_type_rules_default())
    .collect()
}

fn axis_available_limit_rules() -> Vec<Rule<Decimal>> {
    // Axis Bank specific patterns using "INR" instead of "Rs"

    Vec::from([
        // "Avl Limit: INR 217162.72"
        Rule::pattern(
            r"(?i)Avl\s+Limit:?\s*INR\s+([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
        // "Avl Lmt INR 4632.87"
        Rule::pattern(
            r"(?i)Avl\s+Lmt\s+INR\s+([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
        // "Available limit INR 111,111.89"
        Rule::pattern(
            r"(?i)Available\s+limit:?\s*INR\s+([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
    ])
    .into_iter()
    .chain(available_limit_rules_default())
    .collect()
}

pub fn bank() -> Bank {
    Bank {
        name: "Axis Bank",
        currency: "INR",
        is_mobile_wallet: false,
        can_handle: axis_can_handle,
        txn_type_rules: axis_txn_type_rules(),
        merchant_rules: axis_merchant_rules(),
        amount_rules: axis_amount_rules(),
        reference_rules: axis_reference_rules(),
        account_last4_rules: axis_account_last4_rules(),
        balance_rules: balance_rules_default(),
        is_txn: axis_is_transaction_message,
        is_investment_txn: is_investment_transaction_default,
        avalable_limit_rules: axis_available_limit_rules(),
    }
}
