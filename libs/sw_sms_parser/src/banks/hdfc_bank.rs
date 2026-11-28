use crate::{
    bank::{
        Bank, Decimal, TxnType, account_last4_rules_default, amount_rules_default,
        available_limit_rules_default, balance_rules_default, default_clean_merchant2,
        extract_last4_digits_default, is_investment_transaction_default, is_transaction_default,
        merchant_rules_default, reference_rules_default,
    },
    rule::Rule,
    utils::{StringExt, contains_ignore_ascii_case, find_ignore_ascii_case},
};
use regex::Regex;
use std::sync::LazyLock;
pub struct HDFCBank;
// use crate::regex_patterns::HDFC;

/*
impl BankParserTrait for HDFCBank {
    fn bank_name(&self) -> &str {
        "HDFC"
    }

    fn can_handle(&self, sender: &str) -> bool {
        let sender = sender.to_ascii_uppercase();

        HDFC::HDFC_SENDERS.contains(&sender.as_str())
            || HDFC::DLT_REGEX_PATTERNS
                .iter()
                .any(|re| re.is_match(&sender))
    }

    fn extract_merchant(&self, message: &str, sender: &str) -> Option<String> {
        // Check for HDFC Bank Card debit transactions
        // message - "Spent Rs.xxx From HDFC Bank Card xxxx At [MERCHANT] On xxx"
        if message.contains_all_ignore_case(&["From HDFC Bank Card", " At ", " On "]) // contains all
            && let Some(at) = find_ignore_ascii_case(message, " At ")
            && let Some(on) = find_ignore_ascii_case(message, " On ")
            && on > at
        // "on" is after "at" in message
        {
            let merchant = message[at + 4..on].trim();

            if !merchant.is_empty() {
                return Some(self.clean_merchant_name(merchant));
            }
        }

        // Check for "Txn Rs.X On HDFC Bank Card At [MERCHANT] by UPI" format
        // message - "Txn Rs.X On HDFC Bank Card At [MERCHANT] by UPI" format
        if message.contains_all_ignore_case(&["Txn", "Card", "At"]) {
            if let Some(captures) = HDFC::TXN_AT_PATTERN.captures(message) {
                if let Some(merchant) = captures.name("merchant") {
                    let merchant = merchant.as_str().trim();

                    if !merchant.is_empty() {
                        return Some(self.clean_merchant_name(merchant));
                    }
                }
            }
        }

        // Check for ATM withdrawals - extract location
        if find_ignore_ascii_case(message, "withdrawn").is_some() {
            // Pattern: "At +18 Random Location" or "At ATM Location On"
            if let Some(captures) = HDFC::AT_LOCATION_PATTERN.captures(message) {
                if let Some(location) = captures.name("location") {
                    let location = location.as_str().trim();

                    return if !location.is_empty() {
                        Some(format!("ATM at {}", self.clean_merchant_name(location)))
                    } else {
                        Some("ATM".into())
                    };
                }
            }
        }

        // Check for generic ATM mentions (without "withdrawn")
        if contains_ignore_ascii_case(message, "ATM") {
            return Some("ATM".into());
        }

        // For credit card transactions (with BLOCK CC/PCC instruction), extract merchant after "At"
        if message.contains_all_ignore_case(&["card", "at"])
            && message.contains_any_ignore_case(&["block cc", "block pcc"])
        {
            if let Some(captures) = HDFC::AT_PATTERN.captures(message) {
                let merchant = captures.get(1).unwrap().as_str().trim();
                let cleaned_merchant = if let Some((vpa_name, _)) = merchant.split_once('@') {
                    let name = vpa_name.trim();

                    name.strip_suffix("qr")
                        .or_else(|| name.strip_suffix("QR"))
                        .unwrap_or(name)
                        .trim()
                        .to_string()
                } else {
                    merchant.to_string()
                };
                if !cleaned_merchant.is_empty() {
                    return Some(self.clean_merchant_name(cleaned_merchant.as_str()));
                }
            }
        }

        // Try HDFC specific patterns

        // Pattern 0: NEFT/RTGS credit - "for NEFT Cr-IFSCCODE-COMPANY NAME-BENEFICIARY-REF"
        if message.contains_any_ignore_case(&["NEFT", "RTGS"]) {
            if let Some(captures) = HDFC::NEFT_PATTERN.captures(message) {
                let merchant = captures.get(1).unwrap().as_str().trim();
                if !merchant.is_empty() && !merchant.chars().all(|c| c.is_ascii_digit()) {
                    return Some(self.clean_merchant_name(merchant));
                }
            }
        }

        // Pattern 1: Salary credit - "for XXXXX-ABC-XYZ MONTH SALARY-COMPANY NAME"
        if message.contains_any_ignore_case(&["SALARY", "deposited"]) {
            if let Some(captures) = HDFC::SALARY_PATTERN.captures(message) {
                let merchant = captures.get(1);
                if let Some(m) = merchant {
                    return Some(self.clean_merchant_name(m.as_str().trim()));
                }
            }

            if let Some(captures) = HDFC::SIMPLE_SALARY_PATTERN.captures(message) {
                let merchant = captures.get(1);
                if let Some(m) = merchant {
                    let merchant = m.as_str();
                    if !merchant.is_empty() && !merchant.chars().all(|c| c.is_ascii_digit()) {
                        return Some(self.clean_merchant_name(merchant.trim()));
                    }
                }
            }
        }

        // Pattern 2: "Info: UPI/merchant/category" format
        if message.contains_ignore_case("INFO:") {
            if let Some(captures) = HDFC::INFO_PATTERN.captures(message) {
                if let Some(x7) = captures.get(1) {
                    let merchant = x7.as_str().trim();

                    if !merchant.is_empty() && !merchant.eq_ignore_ascii_case("UPI") {
                        return Some(self.clean_merchant_name(merchant));
                    }
                }
            }
        }

        // Pattern 3: "VPA merchant@bank (Merchant Name)" format
        if message.contains_ignore_case("VPA") {
            // Special case for UPI credit: "from VPA username@provider (UPI reference)" or "from VPA username@provider (UPI reference)"
            if message.contains_all_ignore_case(&["VPA", "credited"]) {
                if let Some(captures) = HDFC::FROM_VPA_PATTERN.captures(message) {
                    if let Some(merchant) = captures.get(1) {
                        let merchant = merchant.as_str().trim();

                        if !merchant.is_empty() {
                            return Some(self.clean_merchant_name(merchant));
                        }
                    }
                }
            }

            if let Some(captures) = HDFC::VPA_WITH_NAME.captures(message) {
                if let Some(merchant) = captures.get(1) {
                    let merchant = merchant.as_str().trim();
                    return Some(self.clean_merchant_name(merchant));
                }
            }

            if let Some(captures) = HDFC::VPA_PATTERN.captures(message) {
                if let Some(merchant) = captures.get(1) {
                    let merchant = merchant.as_str().trim();
                    if merchant.len() > 3 && !merchant.chars().all(|ch| ch.is_digit(10)) {
                        return Some(self.clean_merchant_name(merchant));
                    }
                }
            }
        }

        // Pattern 4: "spent on Card XX1234 at merchant on date"
        if message.contains_ignore_case("spent on Card") {
            if let Some(captures) = HDFC::SPENT_PATTERN.captures(message) {
                if let Some(merchant) = captures.get(1) {
                    let merchant = merchant.as_str().trim();
                    return Some(self.clean_merchant_name(merchant));
                }
            }
        }

        // Pattern 5: "debited for merchant on date"
        if message.contains_ignore_case("debited for") {
            if let Some(captures) = HDFC::DEBIT_FOR_PATTERN.captures(message) {
                if let Some(merchant) = captures.get(1) {
                    let merchant = merchant.as_str().trim();
                    return Some(self.clean_merchant_name(merchant));
                }
            }
        }

        // Pattern 6: "To merchant name" (for UPI mandate)
        if message.contains_ignore_case("UPI Mandate") {
            if let Some(captures) = HDFC::MANDATE_PATTERN.captures(message) {
                if let Some(merchant) = captures.get(1) {
                    let merchant = merchant.as_str().trim();
                    return Some(self.clean_merchant_name(merchant));
                }
            }
        }

        // Pattern 7: "towards [Merchant Name]" (for payment alerts)
        if message.contains_ignore_case("towards") {
            if let Some(captures) = HDFC::TOWARDS_PATTERN.captures(message) {
                if let Some(x7) = captures.get(1) {
                    let merchant = x7.as_str().trim();

                    if !merchant.is_empty() {
                        return Some(self.clean_merchant_name(merchant));
                    }
                }
            }
        }

        // Pattern 8: "For: [Description]" (for payment alerts)
        if message.contains_ignore_case("For:") {
            if let Some(captures) = HDFC::FOR_COLON_PATTERN.captures(message) {
                if let Some(x7) = captures.get(1) {
                    let merchant = x7.as_str().trim();

                    if !merchant.is_empty() {
                        return Some(self.clean_merchant_name(merchant));
                    }
                }
            }
        }

        // Pattern 9: "for [Merchant Name]" (for future debit notifications)
        if message.contains_all_ignore_case(&["for ", "will be debited"]) {
            if let Some(captures) = HDFC::FOR_PATTERN.captures(message) {
                let merchant = captures.get(1);
                if let Some(m) = merchant {
                    return Some(self.clean_merchant_name(m.as_str().trim()));
                }
            }
        }

        None
    }

    #[rustfmt::skip]
    fn extract_txn_type(&self, message: &str) -> Option<TxnType> {
        let message = message.to_lowercase();

        if self.is_investment_transaction(&message) {
            return Some(TxnType::Investment);
        }
        // Credit card transactions - ONLY if message contains CC or PCC indicators
        // Any transaction with BLOCK CC or BLOCK PCC is a credit card transaction
        if message.contains("block cc") || message.contains("block pcc")             { Some(TxnType::Credit)  }
        // Legacy pattern for older format that explicitly says "spent on card"
        else if message.contains("spent on card") && !message.contains("block dc")   { Some(TxnType::Credit)  }
        // Credit card bill payments (these are regular expenses from bank account)
        else if message.contains("payment") && message.contains("credit card")       { Some(TxnType::Expense) }
        else if message.contains("towards") && message.contains("credit card")       { Some(TxnType::Expense) }
        // HDFC specific: "Sent Rs.X From HDFC Bank"
        else if message.contains("sent") && message.contains("from hdfc")            { Some(TxnType::Expense) }
        // HDFC specific: "Spent Rs.X From HDFC Bank Card" (debit card transactions)
        else if message.contains("spent") && message.contains("from hdfc bank card") { Some(TxnType::Expense) }
        // Standard Expense keywords
        else if message.contains("debited")                                          { Some(TxnType::Expense) }
        else if message.contains("withdrawn") && !message.contains("block cc")       { Some(TxnType::Expense) }
        else if message.contains("spent") && !message.contains("card")               { Some(TxnType::Expense) }
        else if message.contains("charged")                                          { Some(TxnType::Expense) }
        else if message.contains("paid")                                             { Some(TxnType::Expense) }
        else if message.contains("purchase")                                         { Some(TxnType::Expense) }
        // INCOME keywords
        else if message.contains("credited")                                         { Some(TxnType::Income)  }
        else if message.contains("deposited")                                        { Some(TxnType::Income)  }
        else if message.contains("received")                                         { Some(TxnType::Income)  }
        else if message.contains("refund")                                           { Some(TxnType::Income)  }
        else if message.contains("cashback") && !message.contains("earn cashback")   { Some(TxnType::Income)  }
        else                                                                           { None }
    }

    fn extract_reference(&self, message: &str) -> Option<String> {
        // HDFC specific reference patterns
        for regex in HDFC::reference::all().iter() {
            if let Some(captures) = regex.captures(message) {
                if let Some(x7) = captures.get(1) {
                    let reference = x7.as_str().trim();

                    return Some(reference.to_string());
                }
            }
        }

        None
    }

    fn extract_account_last4(&self, message: &str) -> Option<String> {
        // Pattern for "Card x####" format in withdrawals — already exactly 4 digits
        if let Some(captures) = HDFC::account_last4::CARD_PATTERN.captures(message) {
            let merchant = captures.get(1);
            if let Some(m) = merchant {
                return Some((m.as_str().trim().to_string()));
            }
        }

        // Pattern for "HDFC Bank Credit Card ####" / "HDFC Bank Debit Card ####"
        // (refund SMS uses this format without the `x` mask prefix). The `\b`
        // after the capture group prevents us from greedily grabbing the
        // first 4 of a longer digit run, which would return the wrong
        // last-4 if HDFC ever uses 5+ digits.
        if let Some(captures) = HDFC::account_last4::PLAIN_CARD_PATTERN.captures(message) {
            let merchant = captures.get(1);
            if let Some(m) = merchant {
                return Some((m.as_str().trim().to_string()));
            }
        }

        // Pattern for "BLOCK DC ####" format — already exactly 4 digits
        if let Some(captures) = HDFC::account_last4::HDFC_BANK_PATTERN.captures(message) {
            let merchant = captures.get(1);
            if let Some(m) = merchant {
                return self.extract_last4_digits(m.as_str().trim());
            }
        }

        // HDFC specific patterns from CompiledPatterns
        let hdfc_patterns = [
            &HDFC::ACCOUNT_DEPOSITED,
            &HDFC::ACCOUNT_FROM,
            &HDFC::ACCOUNT_SIMPLE,
            &HDFC::ACCOUNT_GENERIC,
        ];

        for regex in hdfc_patterns.iter() {
            if let Some(captures) = regex.captures(message) {
                let merchant = captures.get(1);
                if let Some(m) = merchant {
                    return self.extract_last4_digits(m.as_str().trim());
                }
            }
        }

        None
    }

    fn extract_balance(&self, message: &str) -> Option<Decimal> {
        // HDFC specific pattern for "Avl bal:INR NNNN.NN"
        if let Some(captures) = HDFC::balance::AVL_BAL_INRPATTERN.captures(message) {
            let balance = captures.get(1);
            if let Some(m) = balance {
                return m.as_str().trim().replace(",", "").parse::<Decimal>().ok();
            }
        }

        // Pattern for "Available Balance: INR NNNN.NN"
        if let Some(captures) = HDFC::balance::AVAILABLE_BAL_INRPATTERN.captures(message) {
            let balance = captures.get(1);
            if let Some(m) = balance {
                return m.as_str().trim().replace(",", "").parse::<Decimal>().ok();
            }
        }

        // Pattern for "Bal Rs.NNNN.NN" or "Bal Rs NNNN.NN"
        if let Some(captures) = HDFC::balance::BAL_RS_PATTERN.captures(message) {
            let balance = captures.get(1);
            if let Some(m) = balance {
                return m.as_str().trim().replace(",", "").parse::<Decimal>().ok();
            }
        }

        None
    }

    fn is_transaction_message(&self, message: &str) -> bool {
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
}
*/

pub const HDFC_SENDERS: [&str; 4] = ["HDFCBK", "HDFCBANK", "HDFC", "HDFCB"];
pub static DLT_REGEX_PATTERNS: LazyLock<[Regex; 4]> = LazyLock::new(|| {
    [
        Regex::new(r"^[A-Z]{2}-HDFCBK.*$").unwrap(),
        Regex::new(r"^[A-Z]{2}-HDFC.*$").unwrap(),
        Regex::new(r"^HDFC-[A-Z]+$").unwrap(),
        Regex::new(r"^[A-Z]{2}-HDFCB.*$").unwrap(),
    ]
});

fn hdfc_can_handle(sender: &str) -> bool {
    let sender = sender.to_ascii_uppercase();

    HDFC_SENDERS.contains(&sender.as_str())
        || DLT_REGEX_PATTERNS.iter().any(|re| re.is_match(&sender))
}

fn hdfc_merchant_rules() -> Vec<Rule<String>> {
    Vec::from([
        // Check for HDFC Bank Card debit transactions
        // message - "Spent Rs.xxx From HDFC Bank Card xxxx At [MERCHANT] On xxx"
        Rule::Custom(|msg| {
            if !msg.contains_all_ignore_case(&["From HDFC Bank Card", " At ", " On "]) {
                return None;
            }
            let at = find_ignore_ascii_case(msg, " At ")?;
            let on = find_ignore_ascii_case(msg, " On ")?;
            if on <= at {
                return None;
            }
            default_clean_merchant2(msg[at + 4..on].trim())
        }),
        // Check for "Txn Rs.X On HDFC Bank Card At [MERCHANT] by UPI" format
        // message - "Txn Rs.X On HDFC Bank Card At [MERCHANT] by UPI" format
        Rule::pattern_if(
            |m| m.msg.contains_all_ignore_case(&["Txn", "Card", "At"]),
            r"(?is)At\s+(?P<merchant>.+?)\s*(?:by\s+UPI|on\s+\d|$)",
            "merchant",
            |s, _| default_clean_merchant2(s),
        ),
        // Check for ATM withdrawals - extract location
        Rule::pattern_if(
            |m| m.msg.contains_any_ignore_case(&["withdrawn"]),
            r"(?i)At\s+\+?(?P<location>[^O]+?)\s+On",
            "location",
            |m, _| {
                if !m.is_empty() {
                    Some(format!("ATM at {}", default_clean_merchant2(m).unwrap()))
                } else {
                    Some("ATM".into())
                }
            },
        ),
        // Check for generic ATM mentions (without "withdrawn")
        Rule::Custom(|m| {
            if m.contains_any_ignore_case(&["ATM"]) {
                Some("ATM".into())
            } else {
                None
            }
        }),
        // For credit card transactions (with BLOCK CC/PCC instruction), extract merchant after "At"
        Rule::pattern_if(
            |m| {
                m.msg.contains_all_ignore_case(&["card", "at"])
                    && m.msg.contains_any_ignore_case(&["block cc", "block pcc"])
            },
            r"(?i)at\s+([^@\s]+(?:@[^\s]+)?(?:\s+[^\s]+)?)(?:\s+by\s+|\s+on\s+|$)",
            "-1",
            |m, _| {
                let cleaned_merchant = if let Some((vpa_name, _)) = m.split_once('@') {
                    let name = vpa_name.trim();

                    name.strip_suffix("qr")
                        .or_else(|| name.strip_suffix("QR"))
                        .unwrap_or(name)
                        .trim()
                        .to_string()
                } else {
                    m.to_string()
                };
                if !cleaned_merchant.is_empty() {
                    return default_clean_merchant2(cleaned_merchant.as_str());
                }
                None
            },
        ),
        // Pattern 0: NEFT/RTGS credit - "for NEFT Cr-IFSCCODE-COMPANY NAME-BENEFICIARY-REF"
        Rule::pattern_if(
            |m| m.msg.contains_any_ignore_case(&["NEFT", "RTGS"]),
            r"(?i)(?:NEFT|RTGS)\s+Cr-[A-Z]{4}0[A-Z0-9]{6}-([^-]+)",
            "-1",
            |s, _| {
                default_clean_merchant2(s).and_then(|s| {
                    if s.chars().all(|c| c.is_ascii_digit()) {
                        None
                    } else {
                        Some(s)
                    }
                })
            },
        ),
        // Pattern 1: Salary credit - "for XXXXX-ABC-XYZ MONTH SALARY-COMPANY NAME"
        Rule::pattern_if(
            |m| m.msg.contains_any_ignore_case(&["SALARY", "deposited"]),
            r"(?i)for\s+[^-]+-[^-]+-[^-]+\s+[A-Z]+\s+SALARY-([^\.\n]+)",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        Rule::pattern_if(
            |m| m.msg.contains_any_ignore_case(&["SALARY", "deposited"]),
            r"(?i)SALARY[- ]([^\.\n]+?)(?:\s+Info|$)",
            "-1",
            // TODO: Make a chain of clean_mercant.then_check(not_all_digits)
            |s, _| {
                default_clean_merchant2(s).and_then(|s| {
                    if s.chars().all(|c| c.is_ascii_digit()) {
                        None
                    } else {
                        Some(s)
                    }
                })
            },
        ),
        // Pattern 2: "Info: UPI/merchant/category" format
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("INFO:"),
            r"(?i)Info:\s*(?:UPI/)?([^/\.\n]+?)(?:/|$)",
            "-1",
            |s, _| {
                default_clean_merchant2(s).and_then(|s| {
                    if s.chars().all(|c| c.is_ascii_digit()) {
                        None
                    } else {
                        Some(s)
                    }
                })
            },
        ),
        // Pattern 3: "VPA merchant@bank (Merchant Name)" format
        Rule::pattern_if(
            |m| {
                m.msg.contains_ignore_case("VPA")
                    && m.msg.contains_all_ignore_case(&["VPA", "credited"])
            },
            r"(?i)from\s+VPA\s*([^@\s]+)@[^\s]+\s*\(UPI\s+\d+\)",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("VPA"),
            r"(?i)VPA\s+[^@\s]+@[^\s]+\s*\(([^)]+)\)",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("VPA"),
            r"(?i)VPA\s+([^@\s]+)@",
            "-1",
            |s, _| {
                default_clean_merchant2(s).and_then(|s| {
                    if s.chars().all(|c| c.is_ascii_digit()) {
                        None
                    } else {
                        Some(s)
                    }
                })
            },
        ),
        // Pattern 4: "spent on Card XX1234 at merchant on date"
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("spent on Card"),
            r"(?i)at\s+([^\.\n]+?)\s+on\s+\d{2}",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        // Pattern 5: "debited for merchant on date"
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("debited for"),
            r"(?i)debited\s+for\s+([^\.\n]+?)\s+on\s+\d{2}",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        // Pattern 6: "To merchant name" (for UPI mandate)
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("UPI Mandate"),
            r"(?i)To\s+([^\n]+?)\s*(?:\n|\d{2}/\d{2})",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        // Pattern 7: "towards [Merchant Name]" (for payment alerts)
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("towards"),
            r"(?i)towards\s+([^\n]+?)(?:\s+UMRN|\s+ID:|\s+Alert:|$)",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        // Pattern 8: "For: [Description]" (for payment alerts)
        Rule::pattern_if(
            |m| m.msg.contains_ignore_case("For: "),
            r"(?i)For:\s+([^\n]+?)(?:\s+From|\s+Via|$)",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
        // Pattern 9: "for [Merchant Name]" (for future debit notifications)
        Rule::pattern_if(
            |m| m.msg.contains_all_ignore_case(&["for ", "will be debited"]),
            r"(?i)for\s+([^\n]+?)(?:\s+mandate|\s+will\s+be|\s+ID:|\s+Act:|$)",
            "-1",
            |s, _| default_clean_merchant2(s),
        ),
    ])
    .into_iter()
    .chain(merchant_rules_default())
    .collect()
}

fn hdfc_reference_rules() -> Vec<Rule<String>> {
    // TODO: add comments for patterns
    Vec::from([
        Rule::pattern(r"(?i)Ref\s+(\d{9,12})", "-1", |s, _| Some(s.to_string())),
        Rule::pattern(r"(?i)UPI\s+Ref\s+No\s+(\d{12})", "-1", |s, _| {
            Some(s.to_string())
        }),
        Rule::pattern(r"(?i)Ref\s+No\.?\s+([A-Z0-9]+)", "-1", |s, _| {
            Some(s.to_string())
        }),
        Rule::pattern(
            r"(?:)(Ref|Reference)[:.\s]+([A-Z0-9]{6,})(?:\s*$|\s*Not\s+You)",
            "-1",
            |s, _| Some(s.to_string()),
        ),
    ])
    .into_iter()
    .chain(reference_rules_default())
    .collect()
}

fn hdfc_account_last4_rules() -> Vec<Rule<String>> {
    // TODO: add comments for patterns
    Vec::from([
        // Pattern for "Card x####" format in withdrawals — already exactly 4 digits
        Rule::pattern(r"(?i)Card\s+x(\d{4})", "-1", |s, _| Some(s.to_string())),
        // Pattern for "HDFC Bank Credit Card ####" / "HDFC Bank Debit Card ####"
        Rule::pattern(
            r"(?i)HDFC\s+Bank\s+(?:Credit|Debit)\s+Card\s+(\d{4})\b",
            "-1",
            |s, _| Some(s.to_string()),
        ),
        // Pattern for "BLOCK DC ####" format — already exactly 4 digits
        Rule::pattern(r"(?i)HDFC\s+Bank\s+([X\*]+\d{3,6})", "-1", |s, _| {
            extract_last4_digits_default(s)
        }),
        // TODO: add samples
        Rule::pattern(
            r"(?i)deposited\s+in\s+(?:HDFC\s+Bank\s+)?A/c\s+(?:XX+)?(\d{3,6})",
            "-1",
            |s, _| extract_last4_digits_default(s),
        ),
        Rule::pattern(
            r"(?i)from\s+(?:HDFC\s+Bank\s+)?A/c\s+(?:XX+)?(\d{3,6})",
            "-1",
            |s, _| extract_last4_digits_default(s),
        ),
        Rule::pattern(r"(?i)HDFC\s+Bank\s+A/c\s+(\d{3,6})", "-1", |s, _| {
            extract_last4_digits_default(s)
        }),
        Rule::pattern(r"(?i)A/c\s+(?:XX+)(\d{3,4})", "-1", |s, _| {
            extract_last4_digits_default(s)
        }),
    ])
    .into_iter()
    .chain(account_last4_rules_default())
    .collect()
}

fn hdfc_balance_rules() -> Vec<Rule<Decimal>> {
    // TODO: add comments for patterns
    // TODO: extract the processor in map arg
    Vec::from([
        // HDFC specific pattern for "Avl bal:INR NNNN.NN"
        Rule::pattern(
            r"Avl\s+bal:?\s*INR\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern for "Available Balance: INR NNNN.NN"
        Rule::pattern(
            r"Available\s+Balance:?\s*INR\s*([0-9,]+(?:\.\d{2})?)",
            "-1",
            |s, _| s.trim().replace(",", "").parse::<Decimal>().ok(),
        ),
        // Pattern for "Bal Rs.NNNN.NN" or "Bal Rs NNNN.NN"
        Rule::pattern(r"Bal\s+Rs\.?\s*([0-9,]+(?:\.\d{2})?)", "-1", |s, _| {
            s.trim().replace(",", "").parse::<Decimal>().ok()
        }),
    ])
    .into_iter()
    .chain(balance_rules_default())
    .collect()
}

fn hdfc_is_investment_transaction(lower_message: &str) -> bool {
    is_investment_transaction_default(lower_message)
}

pub fn hdfc_is_transaction_message(message: &str) -> bool {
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

#[rustfmt::skip]
fn hdfc_txn_type_rules() -> Vec<Rule<TxnType>> {
    // let message = message.to_lowercase();
    let when = Rule::when;

    Vec::from([
        Rule::Custom(|m| hdfc_is_investment_transaction(m).then_some(TxnType::Investment)),
        // Credit card transactions - ONLY if message contains CC or PCC indicators
        // Any transaction with BLOCK CC or BLOCK PCC is a credit card transaction
        when(|m| m.contains("block cc") || m.contains("block pcc")        , (TxnType::Credit)),
        // Legacy pattern for older format that explicitly says "spent on card"
        when(|m| m.contains("spent on card") && !m.contains("block dc")   , (TxnType::Credit)),
        // Credit card bill payments (these are regular expenses from bank account)
        when(|m| m.contains("payment") && m.contains("credit card")       , (TxnType::Expense)),
        when(|m| m.contains("towards") && m.contains("credit card")       , (TxnType::Expense)),
        // HDFC specific: "Sent Rs.X From HDFC Bank"
        when(|m| m.contains("sent") && m.contains("from hdfc")            , (TxnType::Expense)),
        // HDFC specific: "Spent Rs.X From HDFC Bank Card" (debit card transactions)
        when(|m| m.contains("spent") && m.contains("from hdfc bank card") , (TxnType::Expense)),
        // Standard Expense keywords
        when(|m| m.contains("debited")                                    , (TxnType::Expense)),
        when(|m| m.contains("withdrawn") && !m.contains("block cc")       , (TxnType::Expense)),
        when(|m| m.contains("spent") && !m.contains("card")               , (TxnType::Expense)),
        when(|m| m.contains("charged")                                    , (TxnType::Expense)),
        when(|m| m.contains("paid")                                       , (TxnType::Expense)),
        when(|m| m.contains("purchase")                                   , (TxnType::Expense)),
        // INCOME keywords
        when(|m| m.contains("credited")                                   , (TxnType::Income)),
        when(|m| m.contains("deposited")                                  , (TxnType::Income)),
        when(|m| m.contains("received")                                   , (TxnType::Income)),
        when(|m| m.contains("refund")                                     , (TxnType::Income)),
        when(|m| m.contains("cashback") && !m.contains("earn cashback")   , (TxnType::Income)),
    ])
}

pub fn bank() -> Bank {
    Bank {
        name: "HDFC Bank",
        currency: "INR",
        is_mobile_wallet: false,
        can_handle: hdfc_can_handle,
        txn_type_rules: hdfc_txn_type_rules(),
        merchant_rules: hdfc_merchant_rules(),
        amount_rules: amount_rules_default(),
        reference_rules: hdfc_reference_rules(),
        account_last4_rules: hdfc_account_last4_rules(),
        balance_rules: hdfc_balance_rules(),
        is_txn: hdfc_is_transaction_message,
        is_investment_txn: hdfc_is_investment_transaction,
        avalable_limit_rules: available_limit_rules_default(),
    }
}
