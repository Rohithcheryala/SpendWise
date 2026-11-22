use std::{error::Error, fs};

use crate::{bank_parser::BankParserTrait, banks::hdfc_bank::HDFCBank};

fn merchank_check() {}

fn timei64(input: &str) -> Result<i64, Box<dyn Error>> {
    let timestamp: i64 = jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M:%S", input)?
        .to_zoned(jiff::tz::TimeZone::UTC)?
        .timestamp()
        .as_second();
    Ok(timestamp)
}

#[test]
fn test_mercant_extract_hdfc() {
    let contents = fs::read_to_string(
        "/Users/rohithcheryala/code/active/spendwise/libs/sw_sms_parser/samples/hdfc_res.json",
    )
    .unwrap();

    let messages: Vec<serde_json::Value> = serde_json::from_str(&contents).unwrap();

    let p = HDFCBank;

    for message in &messages {
        // let res = p.parse(
        //     message.get("body").unwrap().as_str().unwrap(),
        //     message.get("sender").unwrap().as_str().unwrap(),
        //     timei64(message.get("timestamp").unwrap().as_str().unwrap()).unwrap(),
        // );
        // let merch_got = res.map_or(None, |p| p.merchant).map_or(None, |q| Some(q));
        let res = p.extract_merchant_with_fallback(
            message.get("body").unwrap().as_str().unwrap(),
            message.get("sender").unwrap().as_str().unwrap(),
        );
        let merch_got = res;
        let merch_expected = message["kt_result"]["merchant"]
            .as_str()
            .map(str::to_string);

        if merch_got != merch_expected {
            println!("sms: {}", message.get("body").unwrap().as_str().unwrap());
            assert_eq!(merch_got, merch_expected);
        }
    }
}
