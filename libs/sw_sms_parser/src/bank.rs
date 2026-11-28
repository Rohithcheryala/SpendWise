use std::sync::LazyLock;

use regex::Regex;

use crate::{
    bank::TxnType::Credit,
    regex_patterns,
    rule::{Ctx, Rule, first},
    utils::{StringExt, timei64},
};

pub struct Bank {
    pub name: &'static str,
    pub currency: &'static str,
    pub is_mobile_wallet: bool,
    pub can_handle: fn(&str) -> bool,
    pub is_txn: fn(&str) -> bool,
    pub is_investment_txn: fn(&str) -> bool,
    pub amount_rules: Vec<Rule<f64>>,
    pub txn_type_rules: Vec<Rule<TxnType>>,
    pub merchant_rules: Vec<Rule<String>>,
    pub account_last4_rules: Vec<Rule<String>>,
    pub reference_rules: Vec<Rule<String>>,
    pub balance_rules: Vec<Rule<f64>>,
    pub avalable_limit_rules: Vec<Rule<f64>>,
}

pub struct ParsedTransaction {
    pub amount: Decimal,
    pub txn_type: TxnType,
    pub merchant: Option<String>,
    pub reference: Option<String>,
    pub account_last4: Option<String>,
    pub balance: Option<Decimal>,
    pub available_limit: Option<Decimal>,
    pub message_body: String,
    pub sender: String,
    pub timestamp: i64,
    pub bank_name: String,
    pub currency: String,
    pub is_from_card: bool,
    pub is_mobile_wallet: bool,
}

pub type Decimal = f64;
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TxnType {
    Debit,
    Credit,
    Investment,
    Expense,
    Income,
}

pub fn parse_default(
    bank: &Bank,
    message: &str,
    sender: &str,
    ts: &str,
) -> Option<ParsedTransaction> {
    let msg_ctx = Ctx {
        msg: message,
        lower: &message.to_lowercase(),
        sender,
        ts: timei64(ts).unwrap(),
    };

    if !(bank.is_txn)(message) {
        return None;
    }

    // MUST HAVE FIELDS
    let amount = first(&bank.amount_rules, &msg_ctx)?;
    let txn_type = first(&bank.txn_type_rules, &msg_ctx)?;

    // OPTIONAL FIELDS
    let available_limit = if txn_type == Credit {
        first(&bank.avalable_limit_rules, &msg_ctx)
    } else {
        None
    };

    let raw_account_last4 = first(&bank.account_last4_rules, &msg_ctx);
    let safe_account_last4 = raw_account_last4.map(|raw| last4_digits(&raw).unwrap_or(raw));

    let merchant = first(&bank.merchant_rules, &msg_ctx);
    let reference = first(&bank.reference_rules, &msg_ctx);
    let balance = first(&bank.balance_rules, &msg_ctx);

    Some(ParsedTransaction {
        amount,
        txn_type,
        merchant,
        reference,
        account_last4: safe_account_last4,
        balance,
        available_limit,
        message_body: message.to_string(),
        sender: sender.to_string(),
        timestamp: msg_ctx.ts,
        bank_name: bank.name.to_string(),
        currency: bank.currency.to_string(),
        is_from_card: detect_is_card(&msg_ctx),
        is_mobile_wallet: bank.is_mobile_wallet,
    })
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
        Rule::pattern(r"(?i)₹\s*([0-9,]+(?:\.\d{2})?)", "-1", |s, _| {
            s.trim().replace(",", "").parse::<Decimal>().ok()
        }),
    ])
}

pub fn merchant_rules_default() -> Vec<Rule<String>> {
    // TODO: remove duplication in map
    Vec::from([
        Rule::pattern(
            r"(?i)to\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m))
                    .filter(|m| !str::is_empty(m))
                    .filter(|m| is_valid_merchant_name(m))
            },
        ),
        Rule::pattern(
            r"(?i)from\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m))
                    .filter(|m| !str::is_empty(m))
                    .filter(|m| is_valid_merchant_name(m))
            },
        ),
        Rule::pattern(r"(?i)at\s+([^\.\n]+?)(?:\s+on|\s+Ref)", "-1", |m, _| {
            Some(clean_merchant_default(m))
                .filter(|m| !str::is_empty(m))
                .filter(|m| is_valid_merchant_name(m))
        }),
        Rule::pattern(
            r"(?i)for\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref)",
            "-1",
            |m, _| {
                Some(clean_merchant_default(m))
                    .filter(|m| !str::is_empty(m))
                    .filter(|m| is_valid_merchant_name(m))
            },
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

/// Checks empty case also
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

pub fn is_valid_merchant_name(name: &str) -> bool {
    let common_words = [
        "USING", "VIA", "THROUGH", "BY", "WITH", "FOR", "TO", "FROM", "AT", "THE",
    ];

    name.len() >= 3
        && name.chars().any(|c| c.is_ascii_alphabetic())
        && !common_words.contains(&name.to_uppercase().as_str())
        && !name.chars().all(|c| c.is_ascii_digit())
        && !name.contains('@')
}

pub fn extract_currency(message: &str) -> Option<String> {
    let re = regex::Regex::new(r"(?i)([A-Z]{3})\s*[0-9,]+(?:\.\d{2})?").ok()?;
    re.captures(message)?
        .get(1)
        .map(|m| m.as_str().to_uppercase())
}

#[rustfmt::skip]
pub fn txn_type_rules_default() -> Vec<Rule<TxnType>> {
    let when = Rule::when;

    Vec::from([
        Rule::Custom(|m| is_investment_transaction_default(m).then_some(TxnType::Investment)),
        when(|m| m.to_ascii_lowercase().contains("debited"),                                   TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("withdrawn"),                                 TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("spent"),                                     TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("charged"),                                   TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("paid"),                                      TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("purchase"),                                  TxnType::Expense),
        when(|m| m.to_ascii_lowercase().contains("deducted"),                                  TxnType::Expense),

        when(|m| m.to_ascii_lowercase().contains("credited"),                                  TxnType::Income),
        when(|m| m.to_ascii_lowercase().contains("deposited"),                                 TxnType::Income),
        when(|m| m.to_ascii_lowercase().contains("received"),                                  TxnType::Income),
        when(|m| m.to_ascii_lowercase().contains("refund"),                                    TxnType::Income),
        when(|m| {
            let l = m.to_ascii_lowercase();
            l.contains("cashback") && !l.contains("earn cashback")
        }, TxnType::Income),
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
    let lower = message.to_ascii_lowercase();

    // Skip OTP messages
    if lower.contains("otp")
        || lower.contains("one time password")
        || lower.contains("verification code")
    {
        return false;
    }

    // Skip promotional messages
    if lower.contains("offer")
        || lower.contains("discount")
        || lower.contains("cashback offer")
        || lower.contains("win ")
    {
        return false;
    }

    // Skip payment request messages
    if lower.contains("has requested")
        || lower.contains("payment request")
        || lower.contains("collect request")
        || lower.contains("requesting payment")
        || lower.contains("requests rs")
        || lower.contains("ignore if already paid")
    {
        return false;
    }

    // Skip merchant payment acknowledgments
    if lower.contains("have received payment") {
        return false;
    }

    // Skip payment reminder/due messages
    if lower.contains("is due")
        || lower.contains("min amount due")
        || lower.contains("minimum amount due")
        || lower.contains("in arrears")
        || lower.contains("is overdue")
        || lower.contains("ignore if paid")
        || (lower.contains("pls pay") && lower.contains("min of"))
    {
        return false;
    }

    // Must contain transaction keywords
    lower.contains("debited")
        || lower.contains("credited")
        || lower.contains("withdrawn")
        || lower.contains("deposited")
        || lower.contains("spent")
        || lower.contains("received")
        || lower.contains("transferred")
        || lower.contains("paid")
}

pub fn reference_rules_default() -> Vec<Rule<String>> {
    Vec::from([
        Rule::pattern(
            (r"(?i)(?:Ref|Reference|Txn|Transaction)(?:\s+No)?[:]\s+([A-Z0-9]+)"),
            "-1",
            |r, _| Some(r.to_string()),
        ),
        Rule::pattern((r"(?i)UPI[:\s]+([0-9]+)"), "-1", |r, _| Some(r.to_string())),
        Rule::pattern(
            (r"(?i)Reference\s+Number[:\s]+([A-Z0-9]+)"),
            "-1",
            |r, _| Some(r.to_string()),
        ),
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

pub fn extract_last4_digits_default(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    let last4 = &digits[digits.len().saturating_sub(4)..];

    if last4.len() >= 3 {
        Some(last4.to_string())
    } else {
        None
    }
}

pub fn account_last4_rules_default() -> Vec<Rule<String>> {
    fn process(c: &str, ctx: &Ctx) -> Option<String> {
        let last4_num = last4_digits(c)?;

        if is_valid_account_last4(&last4_num, ctx.msg) {
            return Some(last4_num);
        }
        None
    }
    Vec::from([
        Rule::pattern(
            r"(?i)(?:A/c|Account|Acct)(?:\s+No)?\.?\s+(\S+)",
            "-1",
            process,
        ),
        Rule::pattern(r"(?i)Card\s+(\S+)", "-1", process),
        Rule::pattern(
            r"(?i)(?:ending|ends with|ending with)\s+(\d{4})",
            "-1",
            process,
        ),
        Rule::pattern(r"(?i)(?:^|[^/])AC\s+(\S+)", "-1", process),
        Rule::pattern(r"(?i)(?:debit|credit)\s+card\s+(\S+)", "-1", process),
        Rule::pattern(
            r"(?i)Your\s+(?:a/c|account|acct|card|#)\s*(\S+)",
            "-1",
            process,
        ),
        Rule::pattern(r"(?i)linked\s+(?:a/c|account|acct)\s+(\S+)", "-1", process),
    ])
}

pub fn balance_rules_default() -> Vec<Rule<Decimal>> {
    Vec::from([
        Rule::pattern(
            r"(?i)(?:Bal|Balance|Avl Bal|Available Balance)[:\s]+Rs\.?\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)(?:Bal|Balance|Avl Bal|Available Balance)[:\s]+INR\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)(?:Bal|Balance|Avl Bal|Available Balance)[:\s]+₹\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)(?:Bal|Balance|Avl Bal|Available Balance)[:\s]+([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)(?:Updated Balance|Remaining Balance)[:\s]+Rs\.?\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
        Rule::pattern(
            r"(?i)(?:Updated Balance|Remaining Balance)[:\s]+INR\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.replace(",", "").parse::<Decimal>().ok(),
        ),
    ])
}

pub fn available_limit_rules_default() -> Vec<Rule<Decimal>> {
    Vec::from([
        // "Available limit Rs.111,111.89" / "Available limit INR 111,111.89"
        Rule::pattern(
            r"(?i)Available\s+limit\s+(?:Rs\.?|INR|₹)\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
        // "Available limit: Rs 111,111.89"
        Rule::pattern(
            r"(?i)Available\s+limit:?\s*(?:Rs\.?|INR|₹)\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
        // "Avl Lmt: Rs 111,111.89" / "Avl Lmt: INR 111,111.89" (ICICI, IndusInd, others)
        Rule::pattern(
            r"(?i)Avl\s+Lmt:?\s*(?:Rs\.?|INR|₹)\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
        // "Avail Limit Rs.111,111.89"
        Rule::pattern(
            r"(?i)Avail\s+Limit:?\s*(?:Rs\.?|INR|₹)\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
        // "Available Credit Limit: Rs.111,111.89"
        Rule::pattern(
            r"(?i)Available\s+Credit\s+Limit:?\s*(?:Rs\.?|INR|₹)\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
        // "Limit: Rs.111,111.89" (generic, but only for credit card messages)
        Rule::pattern(
            r"(?i)(?:^|\s)Limit:?\s*(?:Rs\.?|INR|₹)\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |a, _| a.parse::<Decimal>().ok(),
        ),
    ])
}

pub fn detect_is_card(ctx: &Ctx) -> bool {
    // FIRST: Explicitly exclude account-related patterns - these are NOT cards
    let account_patterns = [
        "a/c",     // Account abbreviation (e.g., "from HDFC Bank A/c 120092")
        "account", // Full word account (e.g., "from HDFC Bank Account XX0093")
        "ac ",     // Account abbreviation with space
        "acc ",    // Account abbreviation
        "saving account",
        "current account",
        "savings a/c",
        "current a/c",
    ];

    // If message contains account patterns, it's NOT a card transaction
    if ctx.lower.contains_any_ignore_case(&account_patterns) {
        return false;
    }

    // SECOND: Check for actual card-specific patterns
    let card_patterns = [
        "card ending",
        "card xx",
        "debit card",
        "credit card",
        "card no.",
        "card number",
        "card *",
        "card x",
    ];
    if ctx.lower.contains_any_ignore_case(&card_patterns) {
        return true;
    }

    // Check for masked card number patterns (e.g., "XXXX1234", "*1234", "ending 1234")
    // BUT only if we haven't already excluded it as an account transaction
    let masked_card_regex = Regex::new(r"(?i)(?:xx|\*{2,})?\d{4}").unwrap();
    return ctx.lower.contains("ending") && masked_card_regex.captures(ctx.lower).is_some();
}
