/*
 *
 */
use crate::{bank::merchant_rules_default, rule::Rule};

pub trait MerchantExtractor {
    fn merchant_rules_default() -> Vec<Rule<String>> {
        merchant_rules_default()
    }
}
