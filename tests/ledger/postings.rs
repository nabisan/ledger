use expect_test::expect;
use ledger::{Book, Ledger, Posting};
use venue::Side;

use crate::common::{
    book, buy, delivery, fill, funding, linear, num, option, perp, sell, settlement, transfer,
};

fn show(out: &[Posting]) {
    for p in out {
        let b = match p.book {
            Book::Cash => "cash".to_owned(),
            Book::Unsettled => "unsettled".to_owned(),
            Book::Holding(i) => format!("holding {}", i.symbol),
            Book::Realized(i) => format!("realized {}", i.symbol),
            Book::Funding(i) => format!("funding {}", i.symbol),
            Book::Fees => "fees".to_owned(),
            Book::Capital => "capital".to_owned(),
        };
        println!("  {b:<14} {:<5} {}", p.asset, num(p.amount));
    }
}

fn step(l: &mut Ledger, label: &str, e: &ledger::Entry) {
    println!("{label}");
    show(&book(l, e));
}

pub(crate) fn premium_open_close_with_fees() {
    let mut l = Ledger::new();
    book(&mut l, &option(30));
    step(
        &mut l,
        "buy 0.1 OPT @ 0.0405 fee 0.00003",
        &fill("e1", "OPT", Side::Buy, "0.1", "0.0405", "0.00003", 0),
    );
    step(
        &mut l,
        "sell 0.1 OPT @ 0.05 fee 0.00003",
        &fill("e2", "OPT", Side::Sell, "0.1", "0.05", "0.00003", 0),
    );
    expect!(
        r"
        buy 0.1 OPT @ 0.0405 fee 0.00003
          cash           BTC -0.00405
          holding OPT    BTC 0.00405
          fees           BTC 0.00003
          cash           BTC -0.00003
        sell 0.1 OPT @ 0.05 fee 0.00003
          cash           BTC 0.005
          holding OPT    BTC -0.00405
          realized OPT   BTC -0.00095
          fees           BTC 0.00003
          cash           BTC -0.00003
        "
    );
}

pub(crate) fn variation_open_close() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    step(
        &mut l,
        "buy 10 PERP @ 47589 fee 0.00000011",
        &fill("e1", "PERP", Side::Buy, "10", "47589", "0.00000011", 0),
    );
    step(
        &mut l,
        "sell 10 PERP @ 48000",
        &sell("e2", "PERP", "10", "48000"),
    );
    expect!(
        r"
        buy 10 PERP @ 47589 fee 0.00000011
          fees           BTC 0.00000011
          cash           BTC -0.00000011
        sell 10 PERP @ 48000
          unsettled      BTC 0.0000018
          realized PERP  BTC -0.0000018
        "
    );
}

pub(crate) fn maker_rebate() {
    let mut l = Ledger::new();
    book(&mut l, &linear());
    step(
        &mut l,
        "buy 0.5 LIN @ 3000 fee -0.15",
        &fill("e1", "LIN", Side::Buy, "0.5", "3000", "-0.15", 0),
    );
    expect!(
        r"
        buy 0.5 LIN @ 3000 fee -0.15
          fees           USDC -0.15
          cash           USDC 0.15
        "
    );
}

pub(crate) fn funding_then_settlement_sweep() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    step(
        &mut l,
        "buy 10 PERP @ 47589",
        &buy("e1", "PERP", "10", "47589"),
    );
    step(
        &mut l,
        "funding PERP -0.0000001",
        &funding("f1", "PERP", "-0.0000001", 0),
    );
    step(
        &mut l,
        "settlement BTC PERP @ 47836",
        &settlement("s1", "BTC", &[("PERP", "47836")], 1),
    );
    expect!(
        r"
        buy 10 PERP @ 47589
        funding PERP -0.0000001
          unsettled      BTC -0.0000001
          funding PERP   BTC 0.0000001
        settlement BTC PERP @ 47836
          unsettled      BTC 0.000001085
          realized PERP  BTC -0.000001085
          cash           BTC 0.000000985
          unsettled      BTC -0.000000985
        "
    );
}

pub(crate) fn option_delivery_itm_and_otm() {
    let mut l = Ledger::new();
    book(&mut l, &option(1));
    step(
        &mut l,
        "buy 0.1 OPT @ 0.0405",
        &buy("e1", "OPT", "0.1", "0.0405"),
    );
    step(
        &mut l,
        "delivery OPT @ 0.03 fee 0.00003",
        &delivery("d1", "OPT", "0.03", "0.00003", 1),
    );
    let mut l = Ledger::new();
    book(&mut l, &option(1));
    step(
        &mut l,
        "buy 0.1 OPT @ 0.0016",
        &buy("e1", "OPT", "0.1", "0.0016"),
    );
    step(
        &mut l,
        "delivery OPT @ 0",
        &delivery("d1", "OPT", "0", "0", 1),
    );
    expect!(
        r"
        buy 0.1 OPT @ 0.0405
          cash           BTC -0.00405
          holding OPT    BTC 0.00405
        delivery OPT @ 0.03 fee 0.00003
          cash           BTC 0.003
          holding OPT    BTC -0.00405
          realized OPT   BTC 0.00105
          fees           BTC 0.00003
          cash           BTC -0.00003
        buy 0.1 OPT @ 0.0016
          cash           BTC -0.00016
          holding OPT    BTC 0.00016
        delivery OPT @ 0
          holding OPT    BTC -0.00016
          realized OPT   BTC 0.00016
        "
    );
}

pub(crate) fn flip_one_fill() {
    let mut l = Ledger::new();
    book(&mut l, &linear());
    step(&mut l, "buy 1 LIN @ 100", &buy("e1", "LIN", "1", "100"));
    step(&mut l, "sell 3 LIN @ 110", &sell("e2", "LIN", "3", "110"));
    expect!(
        r"
        buy 1 LIN @ 100
        sell 3 LIN @ 110
          unsettled      USDC 10
          realized LIN   USDC -10
        "
    );
}

pub(crate) fn transfer_in() {
    let mut l = Ledger::new();
    step(&mut l, "transfer BTC 100", &transfer("x1", "BTC", "100", 0));
    expect!(
        r"
        transfer BTC 100
          cash           BTC 100
          capital        BTC -100
        "
    );
}
