use std::sync::LazyLock;

use regex::Regex;

use crate::{
    regex_patterns,
    rule::{Ctx, Rule},
    utils::StringExt,
};

pub struct Bank {
    pub name: &'static str,
    pub can_handle: fn(&str) -> bool,
    pub is_txn: fn(&str) -> bool,
    pub is_investment_txn: fn(&str) -> bool,
    pub amount_rules: Vec<Rule<f64>>,
    pub txn_type_rules: Vec<Rule<TxnType>>,
    pub merchant_rules: Vec<Rule<String>>,
    pub account_last4_rules: Vec<Rule<String>>,
    pub reference_rules: Vec<Rule<String>>,
    pub balance_rules: Vec<Rule<f64>>,
}

pub type Decimal = f64;
#[derive(Clone)]
pub enum TxnType {
    Debit,
    Credit,
    Investment,
    Expense,
    Income,
}

pub fn amount_rules_default() -> Vec<Rule<Decimal>> {
    // TODO: fix duplication
    Vec::from([
        Rule::pattern(r"(?i)Rs\.?\s*([0-9,]+(?:\.\d{2})?)", "-1", |s, _| {
            s.trim().replace(",", "").parse::<Decimal>().ok()
        }),
        Rule::pattern(r"(?i)INR\s*([0-9,]+(?:\.\d{2})?)", "-1", |s, _| {
            s.trim().replace(",", "").parse::<Decimal>().ok()
        }),
        Rule::pattern(r"₹\s*([0-9,]+(?:\.\d{2})?)", "-1", |s, _| {
            s.trim().replace(",", "").parse::<Decimal>().ok()
        }),
    ])
}

pub fn merchant_rules_default() -> Vec<Rule<String>> {
    Vec::from([
        Rule::pattern(
            r"(?i)to\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)",
            "-1",
            |m, _| Some(clean_merchant_default(m)).filter(|m| !str::is_empty(m)),
        ),
        Rule::pattern(
            r"(?i)from\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)",
            "-1",
            |m, _| Some(clean_merchant_default(m)).filter(|m| !str::is_empty(m)),
        ),
        Rule::pattern(r"(?i)at\s+([^\.\n]+?)(?:\s+on|\s+Ref)", "-1", |m, _| {
            Some(clean_merchant_default(m)).filter(|m| !str::is_empty(m))
        }),
        Rule::pattern(
            r"(?i)for\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref)",
            "-1",
            |m, _| Some(clean_merchant_default(m)).filter(|m| !str::is_empty(m)),
        ),
    ])
}

pub fn clean_merchant_default(merchant: &str) -> String {
    let mut result = merchant.to_string();

    for re in regex_patterns::cleaning::all().iter() {
        result = re.replace_all(&result, "").into_owned();
    }

    result.trim().to_string()
}

pub fn default_clean_merchant2(merchant: &str) -> Option<String> {
    if merchant.is_empty() {
        return None;
    }
    let mut result = merchant.to_string();

    for re in regex_patterns::cleaning::all().iter() {
        result = re.replace_all(&result, "").into_owned();
    }

    Some(result.trim().to_string())
}

#[rustfmt::skip]
pub fn txn_type_rules_default(message: &str) -> Vec<Rule<TxnType>> {
    let when = Rule::when;

    Vec::from([
        Rule::Custom(|m| is_investment_transaction_default(m).then_some(TxnType::Investment)),
        when(|m| m.contains("debited"),                                   TxnType::Expense),
        when(|m| m.contains("withdrawn"),                                 TxnType::Expense),
        when(|m| m.contains("spent"),                                     TxnType::Expense),
        when(|m| m.contains("charged"),                                   TxnType::Expense),
        when(|m| m.contains("paid"),                                      TxnType::Expense),
        when(|m| m.contains("purchase"),                                  TxnType::Expense),
        when(|m| m.contains("deducted"),                                  TxnType::Expense),

        when(|m| m.contains("credited"),                                  TxnType::Income),
        when(|m| m.contains("deposited"),                                 TxnType::Income),
        when(|m| m.contains("received"),                                  TxnType::Income),
        when(|m| m.contains("refund"),                                    TxnType::Income),
        when(|m| m.contains("cashback") && !m.contains("earn cashback"),  TxnType::Income),
    ])
}

static INVESTMENT_KEYWORDS: [&'static str; 42] = [
    // Clearing corporations
    "iccl", // Indian Clearing Corporation Limited
    "indian clearing corporation",
    "nsccl", // NSE Clearing Corporation
    "nse clearing",
    "clearing corporation",
    // Auto-pay indicators (excluding mandate/UMRN to avoid subscription false positives)
    "nach", // National Automated Clearing House
    "ach",  // Automated Clearing House
    "ecs",  // Electronic Clearing Service
    // Investment platforms
    "groww",
    "zerodha",
    "upstox",
    "kite",
    "kuvera",
    "paytm money",
    "etmoney",
    "coin by zerodha",
    "smallcase",
    "angel one",
    "angel broking",
    "5paisa",
    "icici securities",
    "icici direct",
    "hdfc securities",
    "kotak securities",
    "motilal oswal",
    "sharekhan",
    "edelweiss",
    "axis direct",
    "sbi securities",
    // Investment types
    "mutual fund",
    "sip",   // Systematic Investment Plan
    "elss",  // Tax saving funds
    "ipo",   // Initial Public Offering
    "folio", // Mutual fund folio
    "demat",
    "stockbroker",
    "digital gold",   // Digital Gold investments
    "sovereign gold", // Sovereign Gold Bonds
    // Stock exchanges
    "nse",  // National Stock Exchange
    "bse",  // Bombay Stock Exchange
    "cdsl", // Central Depository Services
    "nsdl", // National Securities Depository
];

pub fn is_investment_transaction_default(message: &str) -> bool {
    return message
        .to_lowercase()
        .contains_any_ignore_case(&INVESTMENT_KEYWORDS);
}

pub fn is_transaction_default(message: &str) -> bool {
    unimplemented!("From kotlin");
}

pub fn reference_rules_default(message: &str) -> Vec<Rule<String>> {
    Vec::from([
        Rule::pattern(
            (r"(?i)(?:Ref|Reference|Txn|Transaction)(?:\s+No)?[:]\s+([A-Z0-9]+)"),
            "-1",
            |r, _| Some(r.to_string()),
        ),
        Rule::pattern((r"(?i)UPI[:]\s+([0-9]+)"), "-1", |r, _| Some(r.to_string())),
        Rule::pattern((r"Reference\s+Number[:\s]+([A-Z0-9]+)"), "-1", |r, _| {
            Some(r.to_string())
        }),
    ])
}

// extractLast4Digits
pub fn last4_digits(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    let last4 = &digits[digits.len().saturating_sub(4)..];
    (last4.len() >= 3).then(|| last4.to_string())
}

static DATE_DMY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d{1,2}[/-]\d{1,2}[/-](\d{4})").unwrap());
static DATE_YMD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{4})[/-]\d{1,2}[/-]\d{1,2}").unwrap());
static DATED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bdated\s+(.*)").unwrap());
static LABEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)A/c|Account|Acct").unwrap());

pub fn is_valid_account_last4(l: &str, msg: &str) -> bool {
    // 1. part of a date (04/11/2025, 2025-02-05)? reject
    if [&*DATE_DMY, &*DATE_YMD]
        .iter()
        .any(|re| re.captures_iter(msg).any(|c| &c[1] == l))
    {
        return false;
    }

    // 2. not year-like (2000..=2099)? then it's fine
    if !l.parse::<u32>().is_ok_and(|n| (2000..=2099).contains(&n)) {
        return true;
    }

    // 3. year-like, but does it appear as a year in the text?
    //    ("dated ... 2025", or 2025 followed by whitespace / end of message)
    let as_year = DATED.captures_iter(msg).any(|c| c[1].contains(l))
        || msg.match_indices(l).any(|(i, _)| {
            msg[i + l.len()..]
                .chars()
                .next()
                .map_or(true, char::is_whitespace)
        });
    if !as_year {
        return true;
    }

    // 4. looks like a year: keep only if A/c, Account or Acct sits within 25 chars before it
    LABEL.find_iter(msg).any(|m| {
        msg[m.end()..].match_indices(l).any(|(i, _)| {
            let gap = &msg[m.end()..m.end() + i];
            gap.chars().count() <= 25 && !gap.contains('\n')
        })
    })
}
pub fn account_last4_rules_default(message: &str) -> Vec<Rule<String>> {
    fn process(c: &str, ctx: &Ctx) -> Option<String> {
        let last4_num = last4_digits(c)?;

        if is_valid_account_last4(&last4_num, ctx.msg) {
            return Some(last4_num);
        }
        None
    }
    Vec::from([
        Rule::pattern(r"(?:A/c|Account|Acct)(?:\s+No)?\.?\s+(\S+)", "-1", process),
        Rule::pattern(r"(?:ending|ends with|ending with)\s+(\d{4})", "-1", process),
        Rule::pattern(r"(?<![/])AC\s+(\S+)", "-1", process),
        Rule::pattern(r"(?:debit|credit)\s+card\s+(\S+)", "-1", process),
        Rule::pattern(r"Your\s+(?:a/c|account|acct|card|#)\s*(\S+)", "-1", process),
        Rule::pattern(r"linked\s+(?:a/c|account|acct)\s+(\S+)", "-1", process),
    ])
}
