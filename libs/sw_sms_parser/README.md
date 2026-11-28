# SMS Parser

This crate is responsible for parsing SMS messages and extracting relevant transaction fields into a structured `struct`.

## Folder Structure

```text
src/
├── lib.rs                  # Entry point
├── banks/                  # Individual parser implementations for each bank
├── bank_parser.rs          # BankParserTrait definition and extraction pipeline
├── regex_patterns.rs       # Commonly used regex patterns
├── utils.rs                # Parsing utilities and extension functions
└── tests/                  # Tests
```

## `BankParserTrait` Design

`BankParserTrait.parse()` provides the default extraction pipeline, which extracts all supported fields and returns a structured result.

Since Rust does not support inheritance, `BankParserTrait` uses a combination of default trait methods and bank-specific overrides:

- **Custom extraction:** Methods such as `extract_amount()` serve as extension points for bank-specific implementations. Their default implementations are placeholders.
- **Default extraction:** Corresponding methods such as `default_extract_amount()` provide generic extraction logic shared across banks.
- **Fallback mechanism:** The parse pipeline first attempts bank-specific extraction and falls back to the generic implementation if the custom implementation returns `None`. See `BankParserTrait.extract_amount_with_fallback()`.

All bank parsers are expected to implement `BankParserTrait`.

## TODO missing from kotlin implementation

- [ ] `/Users/rohithcheryala/code/active/Spendwise-backup/app/src/main/java/com/example/spendwise/core/parser_pw/bank/BaseIndianBankParser.kt` This is not ported, not part of architecture. How to do it?
- [x] **Investment transaction `isInvestmentTransaction` logic difference**
  - Kotlin: Explicitly returns `false` if message contains "credited" or "deposited" (these are income, not investments)
  - Rust: `is_investment_transaction_default()` only checks for investment keywords (mutual fund, sip, ipo, etc.) without the "credited"/"deposited" exclusion
  - **Impact**: Minimal — the existing tests (`test_mercant_extract_axis`, `test_mercant_extract_hdfc`) pass because test messages don't contain investment keywords combined with "credited"/"deposited"
  - **Status**: Documented as known difference; can be fixed by adding the exclusion to `libs/sw_sms_parser/src/bank.rs`

## Current Status

| Bank | Amount | Merchant | Txn Type | Reference | Account | Balance | Available Limit | Currency | Tests |
|---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| **Default** | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| **HDFC** | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| **AXIS** | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| **SBI** CC not done  | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |

**Legend:** ✅ Completed · 🔄 In progress · ⬜ Pending