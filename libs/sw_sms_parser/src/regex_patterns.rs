/*
 * This is supposed to hold minimal regexes which are not good when converted to `Rule`s.
 * Check banks/hdfc_bank.rs
 */
use regex::Regex;
use std::sync::LazyLock;

// macro_rules! lazy_regex {
//     ($pattern:literal) => {
//         LazyLock::new(|| Regex::new($pattern).unwrap())
//     };
// }

// pub mod amount {
//     use super::*;
//
//     pub static RS: LazyLock<Regex> = lazy_regex!(r"(?i)Rs\.?\s*([0-9,]+(?:\.\d{2})?)");
//     pub static INR: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)INR\s*([0-9,]+(?:\.\d{2})?)").unwrap());
//     pub static RUPEE: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"₹\s*([0-9,]+(?:\.\d{2})?)").unwrap());
//
//     pub fn all() -> [&'static Regex; 3] {
//         [&RS, &INR, &RUPEE]
//     }
// }

// pub mod reference {
//     use super::*;
//
//     pub static GENERIC: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)(?:Ref|Reference|Txn|Transaction)(?:\s+No)?[:]\s+([A-Z0-9]+)").unwrap()
//     });
//     pub static UPI: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)UPI[:]\s+([0-9]+)").unwrap());
//     pub static NUMBER: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"Reference\s+Number[:\s]+([A-Z0-9]+)").unwrap());
//
//     pub fn all() -> [&'static Regex; 3] {
//         [&GENERIC, &UPI, &NUMBER]
//     }
// }

// pub mod merchant {
//     use super::*;
//
//     pub static TO_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)to\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)").unwrap());
//     pub static FROM_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)from\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref|\s+UPI)").unwrap()
//     });
//     pub static AT_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)at\s+([^\.\n]+?)(?:\s+on|\s+Ref)").unwrap());
//     pub static FOR_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)for\s+([^\.\n]+?)(?:\s+on|\s+at|\s+Ref)").unwrap());
//
//     pub fn all() -> [&'static Regex; 4] {
//         [&TO_PATTERN, &FROM_PATTERN, &AT_PATTERN, &FOR_PATTERN]
//     }
// }

pub mod cleaning {
    use super::*;

    pub static TRAILING_PARENTHESES: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\s*\(.*?\)\s*$").unwrap());
    pub static REF_NUMBER_SUFFIX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\s+Ref\s+No.*").unwrap());
    pub static DATE_SUFFIX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\s+on\s+\d{2}.*").unwrap());
    pub static UPI_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+UPI.*").unwrap());
    pub static TIME_SUFFIX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\s+at\s+\d{2}:\d{2}.*").unwrap());
    pub static TRAILING_DASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*-\s*$").unwrap());
    pub static PVT_LTD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)(\s+PVT\.?\s*LTD\.?|\s+PRIVATE\s+LIMITED)$").unwrap());
    pub static LTD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)(\s+LTD\.?|\s+LIMITED)$").unwrap());

    pub fn all() -> [&'static Regex; 8] {
        [
            &TRAILING_PARENTHESES,
            &REF_NUMBER_SUFFIX,
            &DATE_SUFFIX,
            &UPI_SUFFIX,
            &TIME_SUFFIX,
            &TRAILING_DASH,
            &PVT_LTD,
            &LTD,
        ]
    }
}

// TODO: Remove these unused regexes which are obselete.
// pub mod HDFC {
//     use super::*;

// pub const HDFC_SENDERS: [&str; 4] = ["HDFCBK", "HDFCBANK", "HDFC", "HDFCB"];
// pub static DLT_REGEX_PATTERNS: LazyLock<[Regex; 4]> = LazyLock::new(|| {
//     [
//         Regex::new(r"^[A-Z]{2}-HDFCBK.*$").unwrap(),
//         Regex::new(r"^[A-Z]{2}-HDFC.*$").unwrap(),
//         Regex::new(r"^HDFC-[A-Z]+$").unwrap(),
//         Regex::new(r"^[A-Z]{2}-HDFCB.*$").unwrap(),
//     ]
// });
//     pub static TXN_AT_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?is)At\s+(?P<merchant>.+?)\s*(?:by\s+UPI|on\s+\d|$)").unwrap()
//     });
//     pub static AT_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)at\s+([^@\s]+(?:@[^\s]+)?(?:\s+[^\s]+)?)(?:\s+by\s+|\s+on\s+|$)").unwrap()
//     });
//     pub static NEFT_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)(?:NEFT|RTGS)\s+Cr-[A-Z]{4}0[A-Z0-9]{6}-([^-]+)").unwrap()
//     });
//     pub static SALARY_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)for\s+[^-]+-[^-]+-[^-]+\s+[A-Z]+\s+SALARY-([^\.\n]+)").unwrap()
//     });
//     pub static SIMPLE_SALARY_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)SALARY[- ]([^\.\n]+?)(?:\s+Info|$)").unwrap());
//     pub static INFO_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)Info:\s*(?:UPI/)?([^/\.\n]+?)(?:/|$)").unwrap());
//     pub static FROM_VPA_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)from\s+VPA\s*([^@\s]+)@[^\s]+\s*\(UPI\s+\d+\)").unwrap());
//     pub static AT_LOCATION_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)At\s+\+?(?P<location>[^O]+?)\s+On").unwrap());
//     pub static VPA_WITH_NAME: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)VPA\s+[^@\s]+@[^\s]+\s*\(([^)]+)\)").unwrap());
//     pub static VPA_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)VPA\s+([^@\s]+)@").unwrap());
//     pub static SPENT_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)at\s+([^\.\n]+?)\s+on\s+\d{2}").unwrap());
//     pub static DEBIT_FOR_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)debited\s+for\s+([^\.\n]+?)\s+on\s+\d{2}").unwrap());
//     pub static TOWARDS_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)towards\s+([^\n]+?)(?:\s+UMRN|\s+ID:|\s+Alert:|$)").unwrap()
//     });
//
//     pub static FOR_COLON_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)For:\s+([^\n]+?)(?:\s+From|\s+Via|$)").unwrap());
//     pub static FOR_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)for\s+([^\n]+?)(?:\s+mandate|\s+will\s+be|\s+ID:|\s+Act:|$)").unwrap()
//     });
//     pub static MANDATE_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)To\s+([^\n]+?)\s*(?:\n|\d{2}/\d{2})").unwrap());
//     pub static TO_MERCHANT_ON_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)to\s+([^\.\n]+?)\s+on\s+\d{2}").unwrap());
//
//     pub mod reference {
//         use super::*;
//         pub static REF_SIMPLE: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)Ref\s+(\d{9,12})").unwrap());
//         pub static UPI_REF_NO: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)UPI\s+Ref\s+No\s+(\d{12})").unwrap());
//         pub static REF_NO: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)Ref\s+No\.?\s+([A-Z0-9]+)").unwrap());
//         pub static REF_END: LazyLock<Regex> = LazyLock::new(|| {
//             Regex::new(r"(?:)(Ref|Reference)[:.\s]+([A-Z0-9]{6,})(?:\s*$|\s*Not\s+You)").unwrap()
//         });
//
//         pub fn all() -> [&'static Regex; 4] {
//             [&REF_SIMPLE, &UPI_REF_NO, &REF_NO, &REF_END]
//         }
//     }

//     pub mod account_last4 {
//         use super::*;
//         pub static CARD_PATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)Card\s+x(\d{4})").unwrap());
//         pub static PLAIN_CARD_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
//             Regex::new(r"(?i)HDFC\s+Bank\s+(?:Credit|Debit)\s+Card\s+(\d{4})\b").unwrap()
//         });
//         pub static BLOCK_DCPATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)BLOCK\s+DC\s+(\d{4})").unwrap());
//         pub static HDFC_BANK_PATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)HDFC\s+Bank\s+([X\*]+\d{3,6})").unwrap());
//
//         pub fn all() -> [&'static Regex; 4] {
//             [
//                 &CARD_PATTERN,
//                 &PLAIN_CARD_PATTERN,
//                 &BLOCK_DCPATTERN,
//                 &HDFC_BANK_PATTERN,
//             ]
//         }
//     }
//
//     pub mod balance {
//         use super::*;
//         pub static AVL_BAL_INRPATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"Avl\s+bal:?\s*INR\s*([0-9,]+(?:\.\d{2})?)").unwrap());
//         pub static AVAILABLE_BAL_INRPATTERN: LazyLock<Regex> = LazyLock::new(|| {
//             Regex::new(r"Available\s+Balance:?\s*INR\s*([0-9,]+(?:\.\d{2})?)").unwrap()
//         });
//         pub static BAL_RS_PATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"Bal\s+Rs\.?\s*([0-9,]+(?:\.\d{2})?)").unwrap());
//     }
//
//     pub static ACCOUNT_DEPOSITED: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)deposited\s+in\s+(?:HDFC\s+Bank\s+)?A/c\s+(?:XX+)?(\d{3,6})").unwrap()
//     });
//     pub static ACCOUNT_FROM: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)from\s+(?:HDFC\s+Bank\s+)?A/c\s+(?:XX+)?(\d{3,6})").unwrap()
//     });
//     pub static ACCOUNT_SIMPLE: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)HDFC\s+Bank\s+A/c\s+(\d{3,6})").unwrap());
//     pub static ACCOUNT_GENERIC: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)A/c\s+(?:XX+)(\d{3,4})").unwrap());
//     pub static AMOUNT_WILL_DEDUCT: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)Rs\.?\s*([0-9,]+(?:\.\d{2})?)\s+will\s+be\s+deducted").unwrap()
//     });
//     pub static DEDUCTION_DATE: LazyLock<Regex> = LazyLock::new(|| {
//         Regex::new(r"(?i)deducted\s+on\s+(\d{2}/\d{2}/\d{2}),?\s*\d{2}:\d{2}:\d{2}").unwrap()
//     });
//     pub static MANDATE_MERCHANT: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)For\s+([^\n]+?)\s+mandate").unwrap());
//     pub static UMN_PATTERN: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"(?i)UMN\s+([a-zA-Z0-9@]+)").unwrap());
// }

// pub mod AXIS {
//     use super::*;
//
//     pub mod account_last4 {
//         use super::*;
//         pub static AC_NO_PATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)A/c\s+no\.\s+([X*xX\d]+)").unwrap());
//         pub static CARD_NO_PATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)Card\s+no\.\s+([X*\d]+)").unwrap());
//         pub static CREDIT_CARD_PATTERN: LazyLock<Regex> =
//             LazyLock::new(|| Regex::new(r"(?i)Credit\s+Card\s+([X*\d]+)").unwrap());
//
//         pub fn all() -> [&'static Regex; 3] {
//             [&AC_NO_PATTERN, &CARD_NO_PATTERN, &CREDIT_CARD_PATTERN]
//         }
//     }
// }
