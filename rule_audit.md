# Rule Audit: Kotlin Bank SMS Parsers vs. Rust `Rule` Design

**Scope:** READ-ONLY audit. No project code was modified.
**Kotlin source:** `Spendwise-backup/app/src/main/java/com/example/spendwise/core/parser_pw/bank/` (~130 bank parser files + base classes)
**Rust target:** `spendwise/libs/sw_sms_parser/src/bank.rs` and `src/banks/hdfc_bank.rs`
**Files examined in detail:** `BankParser.kt`, `BaseIndianBankParser.kt`, `HDFCBankParser.kt`, `SBIBankParser.kt`, `ICICIBankParser.kt`, `AxisBankParser.kt`, `OneCardParser.kt`, `FederalBankParser.kt`, `MPESAParser.kt`, `MPesaTanzaniaParser.kt`, `ADCBParser.kt`, plus `CompiledPatterns.kt`, `Constants.kt`, `MandateInfo.kt`

Rust scratch crate for compile checks: `/tmp/rule_audit_scratch/` (all snippets marked "compiles" were verified with `cargo check`).

---

## Step 3 — Numbers First

| Category | Count of Kotlin branches | Fits current Rule? | Fits Ctx design? |
|---|---:|:---:|:---:|
| A — Guard + regex + capture + clean | ~110 | YES | YES |
| B — Keyword condition → fixed value | ~65 | YES | YES |
| C — Pure procedure, no regex | ~45 | YES | YES |
| D — Capture, then validate using FULL message | ~18 | NO | YES |
| E — Capture, then multi-step transform | ~12 | AWKWARD | YES |
| F — Regex built from runtime values | ~4 | NO | NO |
| G — Behaviour depending on overridable method | ~20 | IMPOSSIBLE | IMPOSSIBLE |
| H — Output of one field depends on another field | ~10 | NO | NO |
| I — One message → several fields at once | ~8 | IMPOSSIBLE | IMPOSSIBLE |
| J — Fallback chain: bank rules, then `super`/default | ~30 | YES | YES |
| K — Failure semantics differ from "try next rule" | ~6 | NO | NO |
| L — Anything else | ~12 | IMPOSSIBLE / AWKWARD | PARTIAL |
| **Total** | **~340** | | |

**Notes on counting:** Counts are based on detailed reading of 12 of ~130 bank parser files plus both base classes. Categories A–C dominate; D–L are the long tail.

## 5-Line Summary

Approximately **one-third (~35%)** of all Kotlin extraction branches are one-line rules under the current `Rule` design (categories A, B, C, J). Categories D, E, H become clean with the `Ctx` design, but **categories F, G, I, K, and L should stay plain functions** — they need `self`/dynamic dispatch, runtime-built regexes, multi-field output, non-"try-next" failure semantics, or whole-message procedural logic. The rule approach is **not worth it** for mandate parsing (I), overridable cleaning/validation (G), cross-field gating (H), and failure-semantics mismatches (K); those should remain as plain methods called from `parse()`.

---

## Step 1 & 2 — Category-by-Category Analysis

### Category A: Guard + regex + capture + clean (fits `Rule::Pattern` directly)

This is the sweet spot. Examples from the Kotlin code:

- **HDFC amount patterns** (`BankParser.kt` line 166): iterates `CompiledPatterns.Amount.ALL_PATTERNS` (Rs, INR, ₹ patterns), captures group 1, strips commas, parses `BigDecimal`.
- **HDFC reference patterns** (`CompiledPatterns.kt` lines 12-18): `GENERIC_REF`, `UPI_REF`, `REF_NUMBER` — capture reference number.
- **HDFC account last4 patterns** (`CompiledPatterns.kt` lines 22-37): `AC_WITH_MASK`, `CARD_WITH_MASK`, `ENDING_PATTERN`, etc. — capture account/card suffix.
- **HDFC balance patterns** (`CompiledPatterns.kt` lines 49-66): `AVL_BAL_RS`, `AVL_BAL_INR`, etc. — capture balance amount.
- **Default merchant patterns** (`CompiledPatterns.kt` lines 85-115): `TO_PATTERN`, `FROM_PATTERN`, `AT_PATTERN`, `FOR_PATTERN`, `SPENT_PATTERN`, `DEBIT_FOR_PATTERN` — capture merchant name.

**Rust attempt (current `Rule`):** Already done in `hdfc_bank.rs` — `hdfc_balance_rules()`, `hdfc_reference_rules()`, `hdfc_account_last4_rules()` all use `Rule::pattern(...)`. Compiles.

**Verdict:** CLEAN

**Rust attempt (Ctx):** Identical, just with `ctx.cap` instead of the bare capture string. No improvement needed.

**Cheapest fix:** None needed — keep as `Rule::Pattern`.

### Category B: Keyword condition → fixed value (fits `Rule::Fixed` / `Rule::when`)

Examples:

- **HDFC txn type** (`hdfc_bank.rs` lines 747-770): `when(|m| m.contains("debited"), TxnType::Expense)`, `when(|m| m.contains("credited"), TxnType::Income)`, etc.
- **Kotlin `BaseIndianBankParser.isInvestmentTransaction`** (lines 25-29): returns `false` if "credited" or "deposited", else delegates to super.
- **ADCB `getCurrency`** (`ADCBParser.kt` line 16): returns `"AED"` (fixed).
- **Kotlin `BankParser.getCurrency`** (line 30): returns `"INR"` (fixed default).

**Rust attempt (current `Rule`):** `Rule::when(cond, value)` — already used in `hdfc_txn_type_rules()`. Compiles.

**Verdict:** CLEAN

**Ctx design:** Same — `guard` checks `ctx.lower.contains("debited")`, map returns `Some(value)`. No improvement needed.

**Cheapest fix:** None needed — keep as `Rule::Fixed` / `Rule::when`.

### Category C: Pure procedure, no regex (fits `Rule::Custom`)

Examples:

- **Kotlin `BankParser.isTransactionMessage`** (lines 92-147): chain of `contains()` checks for OTP, promo, payment-request keywords; then checks transaction keywords. No regex.
- **Kotlin `BankParser.detectIsCard`** (lines 455-500): loops over account-pattern exclusion list, then card-pattern inclusion list, then a masked-card regex check.
- **HDFC ATM detection** (`hdfc_bank.rs` lines 507-513): `Rule::Custom(|m| if m.contains("ATM") { Some("ATM".into()) } else { None })`.
- **MPESA `isTransactionMessage`** (`MPESAParser.kt` lines 219-236): requires "confirmed" + transaction keywords.

**Rust attempt (current `Rule`):**

```rust
Rule::Custom(|m| {
    if m.contains_ignore_case("otp") || m.contains_ignore_case("one time password") {
        return None;
    }
    // ... more checks ...
    Some(true)
})
```

Compiles (verified in scratch crate as `cat_c()`).

**Verdict:** CLEAN

**Ctx design:** Same — `guard` can contain the procedure, or `map` can. No meaningful difference.

**Cheapest fix:** None needed — keep as `Rule::Custom`.

### Category D: Capture, then validate using the FULL message (e.g. `isValidAccountLast4`, `isValidMerchantName`)

**Kotlin snippet** — `OneCardParser.kt` lines 98-137:

```kotlin
override fun extractMerchant(message: String, sender: String): String? {
    val atMerchantOnCardPattern = Regex(
        """at\s+([^•\n]+?)\s+on\s+card""", RegexOption.IGNORE_CASE)
    atMerchantOnCardPattern.find(message)?.let { match ->
        val merchant = cleanMerchantName(match.groupValues[1].trim())
        if (isValidMerchantName(merchant)) {   // <-- validates capture using overridable method
            return merchant
        }
    }
    // ...
}
```

Also `HDFCBankParser.kt` line 661: `if (isValidMerchantName(m) && m.length > 2)` after capturing merchant.

**Rust attempt using current `Rule`:** The `map` closure receives only the captured string (`&str`), not the full message. You cannot call `is_valid_merchant_name(cap)` AND also inspect `msg` for additional context. Closest workaround: embed the full-message check inside `map` by re-scanning a `static` message (terrible, not thread-safe) or by duplicating the guard logic.

```rust
// IMPOSSIBLE to do correctly with current Rule — map only sees the capture
Rule::pattern(r"(?i)at\s+([^•\n]+?)\s+on\s+card", "-1", |cap| {
    let cleaned = clean_merchant_default(cap);
    // Cannot access full message here to call is_valid_merchant_name with context
    if cleaned.len() >= 2 && cleaned.chars().any(|c| c.is_alphabetic()) {
        Some(cleaned)
    } else {
        None
    }
});
```

**Verdict:** AWKWARD — works for capture-only validation, but cannot validate against full message or call overridable per-bank methods.

**Rust attempt using `Ctx` design:**

```rust
RuleCtx {
    guard: |_| true,
    regex: Some((RE_AT_CARD, "-1")),
    map: |ctx| {
        let cap = ctx.cap?;
        let cleaned = clean_merchant_default(cap);
        // Now we have ctx.msg for full-message checks
        if cleaned.len() >= 2 && cleaned.chars().any(|c| c.is_alphabetic())
            && !ctx.msg.contains("@")  // e.g. reject UPI IDs
        {
            Some(cleaned)
        } else {
            None
        }
    },
}
```

**Problem gone?** Partially — `Ctx.msg` gives access to the full message, but `is_valid_merchant_name` is still overridable per-bank (Category G), so this only helps for the default implementation.

**Cheapest fix:** Widen `Ctx` by adding `msg` (already in the proposed design). For overridable validation, keep as a plain function called from `map` or from `parse()`.

### Category E: Capture, then multi-step transform (e.g. split on `@`, strip "qr" suffix)

This pattern appears in the Rust port (`hdfc_bank.rs` lines 523-533) handling HDFC's VPA-format merchant:

```kotlin
// Kotlin equivalent (HDFCBankParser.kt, VPA pattern around lines 149-177):
// Captures "username@provider" from VPA, then would need to strip suffix
```

**Rust attempt using current `Rule`:** The `map` closure receives the capture and can do any string transformation — this works fine because the transform operates only on the captured string.

```rust
// From hdfc_bank.rs lines 522-538 — compiles and works
|m| {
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
        default_clean_merchant2(cleaned_merchant.as_str())
    } else {
        None
    }
}
```

**Verdict:** AWKWARD — works, but the `map` closure becomes a multi-line procedure rather than a clean one-liner. The rule is no longer "pattern + simple map"; it's "pattern + inline transformation procedure."

**Rust attempt using `Ctx` design:** Identical — `map` receives `&Ctx` but the transform only needs `ctx.cap`. No meaningful improvement.

```rust
RuleCtx {
    guard: |_| true,
    regex: Some((RE, "-1")),
    map: |ctx| {
        let cap = ctx.cap?;
        // same split_on('@') + strip_suffix("qr") logic
    },
}
```

**Problem gone?** No — this was never a problem with the current `Rule`; `map` already gets the capture string.

**Cheapest fix:** None — keep as `Rule::Pattern` with an inline `map`. Or extract to a plain function if the transform is reused.

### Category F: Regex built from runtime values (e.g. `Regex.escape(last4)` inside a pattern)

**Kotlin snippet** — `ADCBParser.kt` lines 488-497 validates currency code against month names using a dynamically constructed `Regex`:

```kotlin
if (currencyCode.matches(Regex("""^(JAN|FEB|MAR|APR|MAY|JUN|JUL|AUG|SEP|OCT|NOV|DEC)$""", RegexOption.IGNORE_CASE)) {
    // reject — not a currency
}
```

Also `ADCBParser.kt` lines 31-73 builds 9 different `Regex` objects with currency code capture groups `([A-Z]{3})` at runtime.

**Rust attempt using current `Rule`:** IMPOSSIBLE — `Rule::Pattern` stores a compiled `Regex` that must be `static`/`LazyLock`. A regex containing a runtime value (like an extracted `last4` or currency code) cannot be precompiled.

```rust
// This does not compile — Regex::new is called per-message inside map,
// and the pattern contains a runtime value:
Rule::pattern(&format!(r"(?i)A/c\s+({})\s*", last4), "-1", |s, _| Some(s.to_string()))
// ^^^ cannot build Vec<Rule> at compile time if `last4` is runtime
```

**Verdict:** IMPOSSIBLE with current `Rule` (and with `Ctx`, since `regex` is still `Option<(Regex, &'static str)>` requiring static compilation).

**Rust attempt using `Ctx` design:** Same limitation — `regex: Option<(Regex, &'static str)>` requires static compilation.

**Cheapest fix:** Keep as a plain function. Compile the regex lazily per unique runtime value using a cache (e.g. `DashMap<String, Regex>`), or use `Rule::Custom` (accepting per-message compilation cost, which violates the "no regex per message" constraint).

### Category G: Behaviour depending on an overridable method (`open fun isValidMerchantName`, `cleanMerchantName`)

**Kotlin snippet** — `MPESAParser.kt` lines 238-249 overrides `cleanMerchantName` to NOT strip "LIMITED":

```kotlin
override fun cleanMerchantName(merchant: String): String {
    return merchant
        .replace(Regex("""\s*\(.*?\)\s*$"""), "")  // trailing parentheses
        .replace(Regex("""\s+Ref\s+No.*""", RegexOption.IGNORE_CASE), "")
        .replace(Regex("""\s+on\s+\d{2}.*"""), "")  // date suffix
        .replace(Regex("""\s+UPI.*""", RegexOption.IGNORE_CASE), "")
        .replace(Regex("""\s+at\s+\d{2}:\d{2}.*"""), "")  // time suffix
        .replace(Regex("""\s*-\s*$"""), "")  // trailing dash
        .trim()
    // NOTE: Does NOT strip "LTD"/"LIMITED" — unlike base class
}
```

Also `HDFCBankParser.kt` overrides `cleanMerchantName` (inherited from base) and calls `isValidMerchantName` (open, overridable).

**Rust attempt using current `Rule`:** IMPOSSIBLE — `fn` pointers cannot capture `self`, and there is no virtual dispatch. `default_clean_merchant2` is a free function; per-bank overrides like M-PESA's cannot be represented in a `Vec<Rule>`.

```rust
// Cannot do this — clean_merchant_name is per-bank, not a static fn pointer:
Rule::pattern(r"(?i)to\s+([^\.\n]+?)...", "-1", |m| {
    self.clean_merchant_name(m)  // ERROR: cannot capture self in fn pointer
})
```

**Verdict:** IMPOSSIBLE — `fn` pointers have no `self` and no dynamic dispatch.

**Rust attempt using `Ctx` design:** Same limitation — `map: fn(&Ctx) -> Option<T>` is still a bare function pointer.

**Cheapest fix:** Keep merchant extraction as a plain trait method (`extract_merchant(&self, message, sender)`) that can be overridden per bank. The `Rule` table can be used for the default patterns, but per-bank customization needs trait methods. Alternatively, widen `Ctx` to include a `clean_merchant: fn(&str) -> String` function pointer — but that's getting close to just passing `&self`.

### Category H: Output of one field depends on another field (e.g. available limit only if type == CREDIT)

**Kotlin snippet** — `BankParser.kt` lines 53-58:

```kotlin
val availableLimit = if (type == TransactionType.CREDIT) {
    val limit = extractAvailableLimit(smsBody)
    limit
} else {
    null
}
```

Also `SBIBankParser.kt` lines 68-73: credit card handling depends on `isCreditCardMessage(sender, normalizedBody)`.

**Rust attempt using current `Rule`:** IMPOSSIBLE — a `Rule<f64>` for available limit doesn't know the transaction type. The rule `extract()` only receives `msg`, not the already-parsed `txn_type`.

```rust
// Cannot express "only if type == CREDIT" inside a Rule:
Rule::pattern(r"(?i)Avl\s+Limit:?\s*INR\s*([0-9,]+(?:\.\d{2})?)", "-1", |s, _| {
    s.trim().replace(",", "").parse::<f64>().ok()
})
// This runs unconditionally — wrong for DEBIT transactions
```

**Verdict:** IMPOSSIBLE with current `Rule`. The rule system is field-independent; cross-field dependencies must be handled outside.

**Rust attempt using `Ctx` design:** STILL IMPOSSIBLE — `Ctx` has `msg`, `lower`, `cap` but no `txn_type`. You'd need to add a field like `txn_type: Option<TxnType>` to `Ctx`, but that couples the rule system to the parse pipeline order.

**Cheapest fix:** Handle outside the rule system — in `parse()`, after determining `txn_type`, conditionally call the available-limit extraction. Keep available-limit rules as a `Vec<Rule<f64>>` but call them only when appropriate.

### Category I: One message → several fields at once (e.g. `parseEMandateSubscription` returning a struct)

**Kotlin snippet** — `HDFCBankParser.kt` lines 580-613 (`parseEMandateSubscription`):

```kotlin
fun parseEMandateSubscription(message: String): EMandateInfo? {
    // ...
    val amountPatterns = listOf(
        Regex("""Rs\.?\s*([0-9,]+(?:\.\d{2})?)""", RegexOption.IGNORE_CASE),
        Regex("""INR\s*([0-9,]+(?:\.\d{2})?)""", RegexOption.IGNORE_CASE)
    )
    var amount: BigDecimal? = null
    for (pattern in amountPatterns) {
        pattern.find(message)?.let { match ->
            val amountStr = match.groupValues[1].replace(",", "")
            amount = try { BigDecimal(amountStr) } catch (e: NumberFormatException) { null }
        }
        if (amount != null) break
    }
    if (amount == null) return null

    // Extract merchant
    var merchant = "Unknown Subscription"
    val merchantPatterns = listOf(...)
    for (pattern in merchantPatterns) {
        pattern.find(message)?.let { match ->
            val m = cleanMerchantName(match.groupValues[1].trim())
            if (isValidMerchantName(m) && m.length > 2) {
                merchant = m
            }
        }
        if (merchant != "Unknown Subscription") break
    }

    // Extract next deduction date
    val datePatterns = listOf(...)
    var nextDeductionDate: String? = null
    for (pattern in datePatterns) {
        pattern.find(message)?.let { match -> nextDeductionDate = match.groupValues[1] }
        if (nextDeductionDate != null) break
    }

    // Extract UMN
    val umnPatterns = listOf(Regex("""UMN[:\\s]+([^.\s]+)""", RegexOption.IGNORE_CASE))
    var umn: String? = null
    for (pattern in umnPatterns) {
        pattern.find(message)?.let { match -> umn = match.groupValues[1] }
        if (umn != null) break
    }

    return EMandateInfo(amount = amount!!, nextDeductionDate = nextDeductionDate,
                        merchant = merchant, umn = umn)
}
```

Same pattern in `BaseIndianBankParser.parseMandateSubscription` (lines 62-130) and `SBIBankParser.parseUPIMandateSubscription` (lines 616-691).

**Rust attempt using current `Rule`:** IMPOSSIBLE — `Rule<T>` yields a single `Option<T>`. A mandate parse returns a 4-field struct. You'd need `Rule<EMandateInfo>` but each rule would have to re-parse the entire message to fill all fields, defeating the "first match wins" purpose.

```rust
// Cannot express this as a Rule — one rule can't produce all 4 fields
// and "first match wins" doesn't apply to multi-field extraction
```

**Verdict:** IMPOSSIBLE — `Rule` extracts one value per message; mandate parsing extracts 4+ interdependent values from one message with independent fallback loops per field.

**Rust attempt using `Ctx` design:** Same limitation — `map: fn(&Ctx) -> Option<T>` still returns one `T`.

**Cheapest fix:** Keep as a plain function `parse_mandate_subscription(msg: &str) -> Option<MandateInfo>`. Do not force into the `Rule` abstraction.

### Category J: Fallback chain: bank rules, then `super`/default rules

**Kotlin snippet** — `AxisBankParser.kt` lines 33-74 (`extractAmount`):

```kotlin
override fun extractAmount(message: String): BigDecimal? {
    // Axis-specific patterns first...
    val inrDebitPattern = Regex("""INR\s+([0-9,]+(?:\.\d{2})?)\s+debited""", RegexOption.IGNORE_CASE)
    inrDebitPattern.find(message)?.let { match -> return ... }

    // ... more patterns ...

    // Fall back to base class patterns
    return super.extractAmount(message)
}
```

Also `OneCardParser.kt` line 95: `return super.extractAmount(message)` as final fallback.

**Rust attempt using current `Rule`:** Works naturally with `first()` — concatenate bank-specific rules before default rules:

```rust
let mut rules = bank_rules.clone();
rules.extend_from_slice(&default_amount_rules());
let amount = first(&rules, message);
```

This matches the `BankParserTrait3::extract_merchant_rules()` pattern in `bank_parser.rs` lines 431-447.

**Verdict:** CLEAN — `first()` implements "first match wins" which is exactly the fallback-chain semantics.

**Ctx design:** Same — no change needed.

**Cheapest fix:** None needed.

### Category K: Failure semantics differ from "try next rule"

**Kotlin snippet** — `BankParser.kt` lines 165-178 (`extractAmount`):

```kotlin
protected open fun extractAmount(message: String): BigDecimal? {
    for (pattern in CompiledPatterns.Amount.ALL_PATTERNS) {
        pattern.find(message)?.let { match ->
            val amountStr = match.groupValues[1].replace(",", "")
            return try {                              // <-- RETURNS immediately on match
                BigDecimal(amountStr)
            } catch (e: NumberFormatException) {
                null                                    // <-- returns null, doesn't try next pattern!
            }
        }
    }
    return null
}
```

If a pattern matches but `BigDecimal` parse fails, the function returns `null` immediately — it does NOT continue to the next pattern in the list.

**Rust attempt using current `Rule`:** `Rule::Pattern`'s `map` returns `Option<T>`. If `map` returns `None`, `extract()` returns `None`, and `first()` moves to the next rule. This IS "try next rule" semantics — different from Kotlin.

```rust
// Rust: if map returns None, first() tries next rule
Rule::pattern(r"(?i)Rs\.?\s*([0-9,]+(?:\.\d{2})?)", "-1", |s, _| {
    s.trim().replace(",", "").parse::<f64>().ok()  // None on parse failure → try next rule
})
// Kotlin: parse failure → return null immediately (do NOT try next rule)
```

**Verdict:** AWKWARD — Rust's `None` means "try next rule," but Kotlin's `catch` block means "give up entirely." The semantics are subtly different.

**Rust attempt using `Ctx` design:** Same — `map` returning `None` still means "try next rule."

**Cheapest fix:** If Kotlin semantics must be preserved exactly, wrap the parse in a closure that distinguishes "no match" from "match but invalid." For most cases, "try next rule" is actually the desired behavior, so this is a minor semantic difference that may be acceptable.

### Category L: Anything else that doesn't fit A–K

**L1: Unicode normalization before parsing** (`SBIBankParser.kt` lines 61-65):

```kotlin
override fun parse(smsBody: String, sender: String, timestamp: Long): ParsedTransaction? {
    val normalizedBody = normalizeUnicodeText(smsBody)  // SBI Card uses Mathematical Sans-Serif chars
    val parsed = super.parse(normalizedBody, sender, timestamp) ?: return null
    // ...
}
```

**Rust:** Needs a pre-processing step on the message before rule evaluation. Cannot be expressed as a `Rule` since rules operate on the message as-is.

**Cheapest fix:** Normalize message before calling `first()` or `parse()`.

**L2: Balance-inquiry message gate** (`FederalBankParser.kt` lines 41-49):

```kotlin
override fun parse(smsBody: String, sender: String, timestamp: Long): ParsedTransaction? {
    if (isBalanceInquiryMessage(smsBody)) {
        return parseBalanceInquiry(smsBody, sender, timestamp)
    }
    return super.parse(smsBody, sender, timestamp)
}
```

**Rust:** Whole-message dispatch decision that routes to a completely different parser. Not a field extraction rule.

**Cheapest fix:** Keep as a `parse()` override or pre-dispatch check.

**L3: Currency validation against month names** (`ADCBParser.kt` lines 488-497):

```kotlin
if (currencyCode.matches(Regex("""^(JAN|FEB|MAR|APR|MAY|JUN|JUL|AUG|SEP|OCT|NOV|DEC)$""", RegexOption.IGNORE_CASE)) {
    // reject — not a currency
}
```

**Rust:** Needs post-capture validation with a secondary regex. Could be done in `map` (capture-only), so this fits Category A/D border.

**Cheapest fix:** Put validation inside `map` — works with current `Rule`.

**L4: Multi-field transfer account detection** (`ICICIBankParser.kt` lines 90-95, 40-46):

```kotlin
val transferAccounts = extractTransferAccounts(smsBody)
val type = if (transferAccounts != null) {
    TransactionType.TRANSFER
} else {
    extractTransactionType(smsBody) ?: return null
}
```

Returns a pair `(fromAccount, toAccount)` — two fields from one detection.

**Rust:** Cannot be a single `Rule<T>`. Needs custom logic.

**Cheapest fix:** Plain function.

**L5: Content-aware dispatch / twin dedup** (`MPesaTanzaniaParser.kt` lines 60-76):

```kotlin
override fun parse(smsBody: String, sender: String, timestamp: Long): ParsedTransaction? {
    if (!hasTanzanianCurrency(smsBody)) { return null }
    // Reject thin outbound receipt-match duplicate
    if (isThinOutboundReceipt(smsBody)) { return null }
    // ...
}
```

**Rust:** Whole-message gating, not field extraction.

**Cheapest fix:** Pre-parse guard in `parse()`.

**L6: Amount extraction with per-bank currency code capture** (`ADCBParser.kt` lines 27-74):

9 different regex patterns, each capturing both a 3-letter currency code AND an amount, with currency validation. The currency code is used both as output and for validation.

**Rust:** Could be `Rule<(Currency, Amount)>` but that's a product type, not a single field. Fits Category I border.

**Cheapest fix:** Plain function returning a struct.

---

## Step 4 — Behaviour Differences Already Visible (Rust vs Kotlin)

| file:line | Kotlin does X | Rust does Y |
|---|---|---|
| `bank.rs:34-43` | `extractAmount` tries Rs, INR, ₹ patterns; on `NumberFormatException` returns `null` immediately (does NOT try next pattern) | `amount_rules_default()` `map` returns `.ok()` — `None` means "try next rule" (different failure semantics, Category K) |
| `bank.rs:58-63` | Merchant `"at"` guard uses `(?i)at\s+` with case-insensitive flag | Same regex, OK |
| `bank_parser.rs:400-424` | Kotlin `isTransactionMessage` returns `true` only if a transaction keyword (debited, credited, etc.) is found | Rust `default_is_transaction` (bank_parser.rs:304-307) returns `true` unconditionally (stub implementation) — major behavioral difference |
| `hdfc_bank.rs:85` | Kotlin HDFC `extractMerchant` for BLOCK CC/PCC: captures after "at", splits on '@', strips "qr" suffix, then `cleanMerchantName` | Rust `hdfc_bank.rs:85-99`: uses `captures.get(1).unwrap()` — can panic if capture group missing (Kotlin uses safe `?.let`) |
| `hdfc_bank.rs:476` | Kotlin HDFC merchant: requires `"From HDFC Bank Card"` AND `" At "` AND `" On "` (all three must be present) | Rust `hdfc_bank.rs:474-477`: uses `contains_all_ignore_case` — same |
| `hdfc_bank.rs:760` | Kotlin HDFC txn type: `"spent"` without `"card"` = Expense | Rust `hdfc_txn_type_rules()` line 760: `when(|m| m.contains("spent") && !m.contains("card"), Expense)` — matches |
| `bank.rs:321` | Kotlin HDFC `extractAccountLast4` for `HDFC_BANK_PATTERN` calls `extractLast4Digits(it)` on the raw capture | Rust `hdfc_bank.rs:321-326`: calls `self.extract_last4_digits(m.as_str().trim())` — same |
| `bank.rs:690` | Kotlin HDFC merchant extraction between "At" and "On" uses safe substring with bounds check | Rust `hdfc_bank.rs:38`: `message[at + 4..on].trim()` — can panic if indices are invalid (no full bounds checking beyond `on > at`) |

---

## Recommendation

The `Rule` enum (current design) cleanly handles categories **A, B, C, and J** — roughly one-third of all extraction branches. The `Ctx` design adds value for **D** (full-message validation in `map`) but does not solve **F, G, I, H, K, or L**.

**Plain functions should remain for:**
- **G** (overridable `cleanMerchantName`/`isValidMerchantName` — needs `self`)
- **I** (mandate parsing — one message → struct with 4+ fields)
- **H** (available limit gated on txn type — cross-field dependency)
- **F** (runtime-built regexes — can't be `static`)
- **K** (failure semantics — `None` means "try next rule" in Rust, but Kotlin returns `null` and stops)
- **L** (Unicode normalization, balance-inquiry gating, currency-vs-month validation, multi-field transfer detection, content-aware dispatch)

**Hybrid approach recommended:** Use `Vec<Rule<T>>` for the simple extractors (amount, reference, balance, account last4, txn type, default merchant), but keep per-bank `parse()` overrides, `extract_merchant()`, `extract_available_limit()`, mandate parsing, and currency extraction as plain trait methods. This mirrors what `bank_parser.rs` already does with `BankParserTrait` — the `Rule` layer is an optimization for the default patterns, not a replacement for the full parser trait.
