/*
 * Not using this Trait system. Currently building Bank Struct in bank.rs
 */
use crate::{
    bank::{Decimal, TxnType},
    regex_patterns::{self, merchant},
    rule::{Ctx, Rule},
};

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

pub type BankParser = Box<dyn BankParserTrait>;

pub fn first<T: Clone>(rules: &[Rule<T>], ctx: &Ctx) -> Option<T> {
    rules.iter().find_map(|r| r.extract(ctx))
}

pub trait BankParserTrait: Sync {
    // --- Required ---
    fn bank_name(&self) -> &str;
    fn can_handle(&self, sender: &str) -> bool;

    // --- Config ---
    fn currency(&self) -> &str {
        "INR"
    }
    fn is_mobile_wallet(&self) -> bool {
        false
    }

    // --- Guards ---
    fn is_transaction_message(&self, message: &str) -> bool {
        default_is_transaction(message)
    }
    fn is_investment_transaction(&self, lower_message: &str) -> bool {
        default_is_investment(lower_message)
    }

    // --- Extractors (custom first, default fallback via Option) ---
    fn extract_amount(&self, message: &str) -> Option<Decimal> {
        None
    }
    fn extract_amount_with_fallback(&self, message: &str) -> Option<f64> {
        Some(
            self.extract_amount(message)
                .or_else(|| default_extract_amount(message))?,
        )
    }

    fn extract_txn_type(&self, message: &str) -> Option<TxnType> {
        None
    }

    fn extract_merchant(&self, message: &str, sender: &str) -> Option<String> {
        None
    }
    fn extract_merchant_with_fallback(&self, message: &str, sender: &str) -> Option<String> {
        if !self.is_transaction_message(message) {
            return None;
        }
        self.extract_merchant(message, sender)
            .or_else(|| default_merchant(message))
    }

    fn extract_reference(&self, message: &str) -> Option<String> {
        None
    }

    fn extract_account_last4(&self, message: &str) -> Option<String> {
        None
    }
    fn extract_account_last4_with_fallback(&self, message: &str) -> Option<String> {
        default_account_last4(message).or_else(|| self.extract_account_last4(message))
    }

    /**
     * Extracts last 4 digits from a raw captured string.
     * Filters to digits only, takes last 4. Returns null if fewer than 3 digits.
     */
    fn extract_last4_digits(&self, raw: &str) -> Option<String> {
        let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
        let last4 = &digits[digits.len().saturating_sub(4)..];

        if last4.len() >= 3 {
            Some(last4.to_string())
        } else {
            None
        }
    }

    fn extract_balance(&self, message: &str) -> Option<Decimal> {
        None
    }
    fn extract_available_limit(&self, message: &str) -> Option<Decimal> {
        None
    }
    fn extract_currency(&self, message: &str) -> Option<String> {
        None
    }

    // --- Derived ---
    fn is_from_card(&self, message: &str) -> bool {
        default_is_from_card(message)
    }
    fn clean_merchant_name(&self, merchant: &str) -> String {
        default_clean_merchant(merchant)
    }
    fn is_valid_merchant_name(&self, name: &str) -> bool {
        default_valid_merchant(name)
    }

    // --- Fixed pipeline (not meant to be overridden) ---
    fn parse(&self, message: &str, sender: &str, timestamp: i64) -> Option<ParsedTransaction> {
        if !self.is_transaction_message(message) {
            return None;
        }

        let amount = self.extract_amount_with_fallback(message)?;
        let txn_type = self
            .extract_txn_type(message)
            .or_else(|| default_txn_type(message))?;
        let merchant = self.extract_merchant_with_fallback(message, sender);
        let reference = self
            .extract_reference(message)
            .or_else(|| default_reference(message));
        let account_last4 = self.extract_account_last4_with_fallback(message);
        let balance = self
            .extract_balance(message)
            .or_else(|| default_balance(message));
        let limit = self
            .extract_available_limit(message)
            .or_else(|| default_limit(message));

        Some(ParsedTransaction {
            amount,
            txn_type,
            merchant,
            reference,
            account_last4,
            balance,
            available_limit: limit,
            message_body: message.to_string(),
            sender: sender.to_string(),
            timestamp,
            bank_name: self.bank_name().to_string(),
            currency: self.currency().to_string(),
            is_from_card: self.is_from_card(message),
            is_mobile_wallet: self.is_mobile_wallet(),
        })
    }
}

pub trait BankParserTrait2 {
    fn bank_name(&self) -> &str;
    fn can_handle(&self, sender: &str) -> bool;

    // --- Config ---
    fn currency(&self) -> &str {
        "INR"
    }
    fn is_mobile_wallet(&self) -> bool {
        false
    }

    // --- Guards ---
    fn is_transaction_message(&self, message: &str) -> bool {
        default_is_transaction(message)
    }
    fn is_investment_transaction_rules(&self, lower_message: &str) -> bool {
        default_is_investment(lower_message)
    }

    fn is_from_card(&self, message: &str) -> bool {
        default_is_from_card(message)
    }

    fn extract_merchant_rules(&self) -> Vec<Rule<String>>;
    fn extract_amount_rules(&self) -> Vec<Rule<Decimal>>;
    fn extract_txn_type_rules(&self) -> Vec<Rule<TxnType>>;
    fn extract_reference_rules(&self) -> Vec<Rule<String>>;
    fn extract_account_last4_rules(&self) -> Vec<Rule<String>>;
    fn extract_balance_rules(&self) -> Vec<Rule<Decimal>>;
    fn extract_currency_rules(&self) -> Vec<Rule<String>>;
    fn extract_available_limit_rules(&self) -> Vec<Rule<Decimal>>;

    fn parse(&self, message: &str, sender: &str, timestamp: i64) -> Option<ParsedTransaction> {
        if !self.is_transaction_message(message) {
            return None;
        }
        let amount = first(self.extract_amount_rules().as_slice(), message)?;
        let txn_type = first(&self.extract_txn_type_rules().as_slice(), message)?;

        let merchant = first(self.extract_merchant_rules().as_slice(), message);
        let reference = first(self.extract_reference_rules().as_slice(), message);
        let account_last4 = first(self.extract_account_last4_rules().as_slice(), message);
        let balance = first(self.extract_balance_rules().as_slice(), message);
        let available_limit = first(self.extract_available_limit_rules().as_slice(), message);

        Some(ParsedTransaction {
            amount,
            txn_type,
            merchant,
            reference,
            account_last4,
            balance,
            available_limit: available_limit,
            message_body: message.to_string(),
            sender: sender.to_string(),
            timestamp,
            bank_name: self.bank_name().to_string(),
            currency: self.currency().to_string(),
            is_from_card: self.is_from_card(message),
            is_mobile_wallet: self.is_mobile_wallet(),
        })
    }
}

fn extract_amount_with_fallback(this: &impl BankParserTrait, message: &str) -> Option<f64> {
    Some(
        this.extract_amount(message)
            .or_else(|| default_extract_amount(message))?,
    )
}

fn default_extract_amount(message: &str) -> Option<Decimal> {
    for regex in regex_patterns::amount::all().iter() {
        if let Some(captures) = regex.captures(message) {
            if let Some(amount) = captures.get(1) {
                let amount = amount.as_str().trim().replace(",", "");

                return Some(amount.parse::<Decimal>().ok()?);
            }
        }
    }
    None
}
fn default_txn_type(message: &str) -> Option<TxnType> {
    /* keyword logic */
    None
}
fn default_merchant(message: &str) -> Option<String> {
    for regex in regex_patterns::merchant::all().iter() {
        if let Some(captures) = regex.captures(message) {
            if let Some(merchant) = captures.get(1) {
                let merchant = merchant.as_str().trim();

                if !merchant.is_empty() {
                    return Some(default_clean_merchant(merchant));
                }
            }
        }
    }
    None
}

fn default_merchant_rules() -> Vec<Rule<String>> {
    Vec::from([
        Rule::pattern(
            r"(?i)to\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)",
            "-1",
            default_clean_merchant2,
        ),
        Rule::pattern(
            r"(?i)from\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)",
            "-1",
            default_clean_merchant2,
        ),
        Rule::pattern(
            r"(?i)at\s+([^\.\n]+?)(?:\s+on|\s+Ref)",
            "-1",
            default_clean_merchant2,
        ),
        Rule::pattern(
            r"(?i)for\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref)",
            "-1",
            default_clean_merchant2,
        ),
    ])
}
fn default_reference(message: &str) -> Option<String> {
    None
}
fn default_account_last4(message: &str) -> Option<String> {
    None
}
fn default_balance(message: &str) -> Option<Decimal> {
    None
}
fn default_limit(message: &str) -> Option<Decimal> {
    None
}
fn default_is_transaction(message: &str) -> bool {
    /* OTP/promo filters */
    true
}
fn default_is_from_card(message: &str) -> bool {
    /* card patterns */
    false
}
pub fn default_clean_merchant(merchant: &str) -> String {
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
fn default_valid_merchant(name: &str) -> bool {
    /* length + letter checks */
    true
}
pub fn default_is_investment(lower: &str) -> bool {
    /* investment keywords */
    false
}

pub fn is_transaction_message(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();

    // Skip E-Mandate notifications
    if lower.contains("e-mandate")
        || lower.contains("upi-mandate")
        || (lower.contains("mandate") && lower.contains("successfully created"))
    {
        return false;
    }

    // Skip future debit notifications
    if lower.contains("will be debited")
        || lower.contains("mandate set for")
        || (lower.contains("upcoming") && lower.contains("mandate"))
    {
        return false;
    }

    // Skip NACH mandate processing notifications
    if lower.contains("nach mandate")
        && lower.contains("received")
        && lower.contains("for processing")
    {
        return false;
    }

    // Skip bill alert notifications
    if lower.contains("bill alert") || (lower.contains("bill") && lower.contains("is due on")) {
        return false;
    }

    // Check for payment alerts (current transactions)
    if lower.contains("payment alert") && !lower.contains("will be") {
        return true;
    }

    // Skip payment request messages
    if lower.contains("has requested")
        || lower.contains("payment request")
        || lower.contains("to pay, download")
        || lower.contains("collect request")
        || lower.contains("ignore if already paid")
    {
        return false;
    }

    // Skip credit card payment confirmations
    if lower.contains("received towards your credit card") {
        return false;
    }

    // Skip credit card payment credited notifications
    if lower.contains("payment") && lower.contains("credited to your card") {
        return false;
    }

    // Skip OTP and promotional messages
    if lower.contains("otp")
        || lower.contains("one time password")
        || lower.contains("verification code")
        || lower.contains("offer")
        || lower.contains("discount")
        || lower.contains("cashback offer")
        || lower.contains("win ")
    {
        return false;
    }

    // HDFC specific transaction keywords
    lower.contains("debited")
        || lower.contains("credited")
        || lower.contains("withdrawn")
        || lower.contains("deposited")
        || lower.contains("spent")
        || lower.contains("received")
        || lower.contains("transferred")
        || lower.contains("paid")
        || lower.contains("sent")
        || lower.contains("deducted")
        || lower.contains("txn")
        || lower.contains("refund")
}

pub trait BankParserTrait3: Clone {
    const MERCHANT_RULES: &[Rule<String>];
    const APPLY_CUSTOM_MERCHANT_RULES_FIRST: bool;
    const APPLY_DEFAULT_MERCHANT_RULES: bool;

    fn extract_merchant_rules(&self) -> Vec<Rule<String>> {
        let mut rules = Vec::new();

        if Self::APPLY_CUSTOM_MERCHANT_RULES_FIRST {
            rules.extend_from_slice(Self::MERCHANT_RULES);
        }

        if Self::APPLY_DEFAULT_MERCHANT_RULES {
            rules.extend_from_slice(&default_merchant_rules());
        }

        if !Self::APPLY_CUSTOM_MERCHANT_RULES_FIRST && Self::APPLY_DEFAULT_MERCHANT_RULES {
            rules.extend_from_slice(Self::MERCHANT_RULES);
        }

        rules
    }
}
