use std::{env, fs};
use sw_sms_parser::banks::hdfc_bank::HDFCBank;

fn main() {}
/*
fn main() {
    let args: Vec<String> = env::args().collect();

    let bank = args.iter().nth(1).map_or("hdfc", |x| x.as_str());
    let idx = args
        .iter()
        .nth(2)
        .map_or(None, |x| Some(x.parse::<usize>().unwrap()));

    let contents = fs::read_to_string(
        "/Users/rohithcheryala/code/active/spendwise/libs/sw_sms_parser/samples/hdfc_res.json",
    )
    .unwrap();

    let messages: Vec<serde_json::Value> = serde_json::from_str(&contents).unwrap();

    let p = HDFCBank;

    let msg_iter = messages
        .iter()
        .enumerate()
        .filter(|(i, _)| idx.is_none_or(|idx| *i == idx));

    for (idx, message) in msg_iter {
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
            println!(
                "idx: {} sms: {} ",
                idx,
                message.get("body").unwrap().as_str().unwrap()
            );
            assert_eq!(merch_got, merch_expected);
        }
    }

    println!("DONE");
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
*/
