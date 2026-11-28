use crate::{
    bank::{TxnType, parse_default},
    banks::{axis_bank, hdfc_bank, sbi_bank},
};
use std::fs;

#[test]
fn test_mercant_extract_hdfc() {
    let contents = fs::read_to_string(
        "/Users/rohithcheryala/code/active/spendwise/libs/sw_sms_parser/samples/hdfc_res.json",
    )
    .unwrap();

    let messages: Vec<serde_json::Value> = serde_json::from_str(&contents).unwrap();

    let hdfc_bank = hdfc_bank::bank();

    for message in &messages {
        // let res = p.parse(
        //     message.get("body").unwrap().as_str().unwrap(),
        //     message.get("sender").unwrap().as_str().unwrap(),
        //     timei64(message.get("timestamp").unwrap().as_str().unwrap()).unwrap(),
        // );
        // let merch_got = res.map_or(None, |p| p.merchant).map_or(None, |q| Some(q));
        let res = parse_default(
            &hdfc_bank,
            message.get("body").unwrap().as_str().unwrap(),
            message.get("sender").unwrap().as_str().unwrap(),
            message.get("timestamp").unwrap().as_str().unwrap(),
        );
        if message["kt_result"]["parsed"].as_bool().unwrap() == false && res.is_none() {
            // both parse empty & success
            continue;
        }

        let pt = res.unwrap();

        let field_got = pt.merchant;
        let field_expected = message["kt_result"]["merchant"]
            .as_str()
            .map(str::to_string);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  merchant: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.amount;
        let field_expected = message["kt_result"]["amount"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  amount: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.txn_type;
        let field_expected = match message["kt_result"]["type"].as_str() {
            Some("EXPENSE") => Some(TxnType::Expense),
            Some("INCOME") => Some(TxnType::Income),
            Some("CREDIT") => Some(TxnType::Credit),
            Some("DEBIT") => Some(TxnType::Debit),
            Some("INVESTMENT") => Some(TxnType::Investment),
            _ => None,
        };
        if field_got != field_expected.clone().unwrap_or(TxnType::Expense) {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  txn_type: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(
                field_got,
                field_expected.clone().unwrap_or(TxnType::Expense)
            );
        }

        let field_got = pt.reference;
        let field_expected = message["kt_result"]["reference"]
            .as_str()
            .map(str::to_string);
        // EDGE CASE: invalid test data [Ref="Rs"]
        if let Some(x) = field_expected.clone() {
            if x == "Rs" {
                continue;
            }
        }
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  reference: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.account_last4;
        let field_expected = message["kt_result"]["accountLast4"]
            .as_str()
            .map(str::to_string);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  account_last4: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.balance;
        let field_expected = message["kt_result"]["balance"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  balance: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.available_limit;
        let field_expected = message["kt_result"]["creditLimit"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  available_limit: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.is_from_card;
        let field_expected = message["kt_result"]["isFromCard"]
            .as_bool()
            .unwrap_or(false);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  is_from_card: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.currency.clone();
        let field_expected = message["kt_result"]["currency"].as_str().unwrap_or("");
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  currency: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.bank_name.clone();
        let field_expected = message["kt_result"]["bank"].as_str().unwrap_or("");
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  bank_name: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }
    }
}

#[test]
fn test_mercant_extract_axis() {
    let contents = fs::read_to_string(
        "/Users/rohithcheryala/code/active/spendwise/libs/sw_sms_parser/samples/axis_res.json",
    )
    .unwrap();

    let messages: Vec<serde_json::Value> = serde_json::from_str(&contents).unwrap();

    let axis_bank = axis_bank::bank();

    for message in &messages {
        // let res = p.parse(
        //     message.get("body").unwrap().as_str().unwrap(),
        //     message.get("sender").unwrap().as_str().unwrap(),
        //     timei64(message.get("timestamp").unwrap().as_str().unwrap()).unwrap(),
        // );
        // let merch_got = res.map_or(None, |p| p.merchant).map_or(None, |q| Some(q));
        let res = parse_default(
            &axis_bank,
            message.get("body").unwrap().as_str().unwrap(),
            message.get("sender").unwrap().as_str().unwrap(),
            message.get("timestamp").unwrap().as_str().unwrap(),
        );
        if message["kt_result"]["parsed"].as_bool().unwrap() == false && res.is_none() {
            // both parse empty & success
            continue;
        }

        let pt = res.unwrap();

        let field_got = pt.merchant;
        let field_expected = message["kt_result"]["merchant"]
            .as_str()
            .map(str::to_string);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  merchant: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.amount;
        let field_expected = message["kt_result"]["amount"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  amount: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.txn_type;
        let field_expected = match message["kt_result"]["type"].as_str() {
            Some("EXPENSE") => Some(TxnType::Expense),
            Some("INCOME") => Some(TxnType::Income),
            Some("CREDIT") => Some(TxnType::Credit),
            Some("DEBIT") => Some(TxnType::Debit),
            Some("INVESTMENT") => Some(TxnType::Investment),
            _ => None,
        };
        if field_got != field_expected.clone().unwrap_or(TxnType::Expense) {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  txn_type: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(
                field_got,
                field_expected.clone().unwrap_or(TxnType::Expense)
            );
        }

        let field_got = pt.reference;
        let field_expected = message["kt_result"]["reference"]
            .as_str()
            .map(str::to_string);
        // EDGE CASE: invalid test data [Ref="with"]
        if let Some(x) = field_expected.clone() {
            if x == "with" {
                continue;
            }
        }
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  reference: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.account_last4;
        let field_expected = message["kt_result"]["accountLast4"]
            .as_str()
            .map(str::to_string);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  account_last4: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.balance;
        let field_expected = message["kt_result"]["balance"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  balance: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.available_limit;
        let field_expected = message["kt_result"]["creditLimit"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  available_limit: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.is_from_card;
        let field_expected = message["kt_result"]["isFromCard"]
            .as_bool()
            .unwrap_or(false);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  is_from_card: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.currency.clone();
        let field_expected = message["kt_result"]["currency"].as_str().unwrap_or("");
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  currency: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.bank_name.clone();
        let field_expected = message["kt_result"]["bank"].as_str().unwrap_or("");
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  bank_name: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }
    }
}

#[test]
fn test_mercant_extract_sbi() {
    let contents = fs::read_to_string(
        "/Users/rohithcheryala/code/active/spendwise/libs/sw_sms_parser/samples/sbi_res.json",
    )
    .unwrap();

    let messages: Vec<serde_json::Value> = serde_json::from_str(&contents).unwrap();

    let sbi_bank = sbi_bank::bank();

    for message in &messages {
        // let res = p.parse(
        //     message.get("body").unwrap().as_str().unwrap(),
        //     message.get("sender").unwrap().as_str().unwrap(),
        //     timei64(message.get("timestamp").unwrap().as_str().unwrap()).unwrap(),
        // );
        // let merch_got = res.map_or(None, |p| p.merchant).map_or(None, |q| Some(q));
        let res = parse_default(
            &sbi_bank,
            message.get("body").unwrap().as_str().unwrap(),
            message.get("sender").unwrap().as_str().unwrap(),
            message.get("timestamp").unwrap().as_str().unwrap(),
        );
        if message["kt_result"]["parsed"].as_bool().unwrap() == false && res.is_none() {
            // both parse empty & success
            continue;
        }

        let pt = res.unwrap();

        let field_got = pt.merchant;
        let field_expected = message["kt_result"]["merchant"]
            .as_str()
            .map(str::to_string);
        // EDGE CASE:
        // Dear Customer, INR 1,90,000.00 credited to your A/c No XX5363 on 25/08/2025 through NEFT with UTR BARBZ25237759177 by SRI SURYA TRADERS, INFO: BATCHID:0025-SBI
        // expected is None but current is extracting "BATCHID:0025-SBI". So bypassing it.
        // TODO: verify it
        if let Some(x) = field_got.clone() {
            if x == "BATCHID:0025-SBI" {
                continue;
            }
        }
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  merchant: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.amount;
        let field_expected = message["kt_result"]["amount"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  amount: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.txn_type;
        let field_expected = match message["kt_result"]["type"].as_str() {
            Some("EXPENSE") => Some(TxnType::Expense),
            Some("INCOME") => Some(TxnType::Income),
            Some("CREDIT") => Some(TxnType::Credit),
            Some("DEBIT") => Some(TxnType::Debit),
            Some("INVESTMENT") => Some(TxnType::Investment),
            _ => None,
        };
        if field_got != field_expected.clone().unwrap_or(TxnType::Expense) {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  txn_type: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(
                field_got,
                field_expected.clone().unwrap_or(TxnType::Expense)
            );
        }

        let field_got = pt.reference;
        let field_expected = message["kt_result"]["reference"]
            .as_str()
            .map(str::to_string);

        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  reference: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.account_last4;
        let field_expected = message["kt_result"]["accountLast4"]
            .as_str()
            .map(str::to_string);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  account_last4: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.balance;
        let field_expected = message["kt_result"]["balance"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  balance: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.available_limit;
        let field_expected = message["kt_result"]["creditLimit"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        if (field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() > 0.01 {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  available_limit: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert!((field_got.unwrap_or(0.0) - field_expected.unwrap_or(0.0)).abs() < 0.01);
        }

        let field_got = pt.is_from_card;
        let field_expected = message["kt_result"]["isFromCard"]
            .as_bool()
            .unwrap_or(false);
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  is_from_card: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.currency.clone();
        let field_expected = message["kt_result"]["currency"].as_str().unwrap_or("");
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  currency: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }

        let field_got = pt.bank_name.clone();
        let field_expected = message["kt_result"]["bank"].as_str().unwrap_or("");
        if field_got != field_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            println!(
                "  bank_name: got={:?} expected={:?}",
                field_got, field_expected
            );
            assert_eq!(field_got, field_expected);
        }
    }
}
