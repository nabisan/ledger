use ledger::{Applied, Entry, Error, Ledger, Posting};
use time_ns::Time;
use venue::{
    AccountEvent, Amount, ExecId, Fill, Instrument, InstrumentId, InstrumentKind, Liquidity,
    Margin, Px, Qty, Right, Side, Symbol, Text, Ts, Value, VenueId,
};

pub(crate) const DAY: i64 = 86_400_000_000_000;

pub(crate) fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("symbol")
}

pub(crate) fn id(s: &str) -> InstrumentId {
    InstrumentId {
        venue: VenueId(1),
        symbol: sym(s),
    }
}

pub(crate) fn t(day: i64) -> Ts {
    let at = Time::from_unix_ns(1_800_000_000_000_000_000 + day * DAY);
    Ts {
        venue: Some(at),
        recv: at,
    }
}

pub(crate) fn amt(s: &str) -> Amount {
    Amount::lit(s)
}

fn instrument(
    name: &str,
    value: Value,
    margin: Margin,
    settle: &str,
    expiry: Option<i64>,
) -> Entry {
    let kind = match margin {
        Margin::Variation => InstrumentKind::Perp,
        Margin::Premium => InstrumentKind::Option {
            strike: Px::lit("50000"),
            right: Right::Call,
        },
    };
    Entry::Instrument(Instrument {
        id: id(name),
        kind,
        tick: Px::lit("0.0001"),
        lot: Qty::lit("0.1"),
        min_qty: Qty::lit("0.1"),
        value,
        margin,
        base: sym("BTC"),
        quote: sym("USD"),
        settle: sym(settle),
        expiry: expiry.map(|d| t(d).recv),
    })
}

pub(crate) fn perp() -> Entry {
    instrument(
        "PERP",
        Value::Inverse(amt("1")),
        Margin::Variation,
        "BTC",
        None,
    )
}

pub(crate) fn linear() -> Entry {
    instrument(
        "LIN",
        Value::Linear(amt("1")),
        Margin::Variation,
        "USDC",
        None,
    )
}

pub(crate) fn future(expiry: i64) -> Entry {
    instrument(
        "FUT",
        Value::Inverse(amt("1")),
        Margin::Variation,
        "BTC",
        Some(expiry),
    )
}

pub(crate) fn option(expiry: i64) -> Entry {
    instrument(
        "OPT",
        Value::Linear(amt("1")),
        Margin::Premium,
        "BTC",
        Some(expiry),
    )
}

pub(crate) fn fill(
    exec: &str,
    name: &str,
    side: Side,
    qty: &str,
    px: &str,
    fee: &str,
    day: i64,
) -> Entry {
    let settle = if name == "LIN" { "USDC" } else { "BTC" };
    Entry::Fill(Fill {
        instrument: id(name),
        side,
        voi: None,
        exec: ExecId::new(exec).expect("exec id"),
        px: Px::lit(px),
        qty: Qty::lit(qty),
        fee: amt(fee),
        fee_asset: sym(settle),
        liquidity: Liquidity::Taker,
        ts: t(day),
    })
}

pub(crate) fn buy(exec: &str, name: &str, qty: &str, px: &str) -> Entry {
    fill(exec, name, Side::Buy, qty, px, "0", 0)
}

pub(crate) fn sell(exec: &str, name: &str, qty: &str, px: &str) -> Entry {
    fill(exec, name, Side::Sell, qty, px, "0", 0)
}

pub(crate) fn text(s: &str) -> Text {
    Text::new(s).expect("text")
}

pub(crate) fn settlement(ev: &str, asset: &str, prices: &[(&str, &str)], day: i64) -> Entry {
    Entry::Account(AccountEvent::Settlement {
        id: text(ev),
        asset: sym(asset),
        prices: prices.iter().map(|(n, p)| (id(n), Px::lit(p))).collect(),
        ts: t(day),
    })
}

pub(crate) fn delivery(ev: &str, name: &str, px: &str, fee: &str, day: i64) -> Entry {
    Entry::Account(AccountEvent::Delivery {
        id: text(ev),
        instrument: id(name),
        px: Px::lit(px),
        fee: amt(fee),
        fee_asset: sym("BTC"),
        ts: t(day),
    })
}

pub(crate) fn funding(ev: &str, name: &str, amount: &str, day: i64) -> Entry {
    Entry::Account(AccountEvent::Funding {
        id: text(ev),
        instrument: id(name),
        amount: amt(amount),
        asset: sym("BTC"),
        ts: t(day),
    })
}

pub(crate) fn transfer(ev: &str, asset: &str, amount: &str, day: i64) -> Entry {
    Entry::Account(AccountEvent::Transfer {
        id: text(ev),
        asset: sym(asset),
        amount: amt(amount),
        ts: t(day),
    })
}

pub(crate) fn apply(l: &mut Ledger, e: &Entry) -> Result<Applied, Error> {
    let mut out = Vec::new();
    l.apply(e, &mut out)
}

pub(crate) fn book(l: &mut Ledger, e: &Entry) -> Vec<Posting> {
    let mut out = Vec::new();
    assert_eq!(l.apply(e, &mut out), Ok(Applied::Booked), "{e:?}");
    out
}

pub(crate) fn num(x: Amount) -> String {
    let s = x.to_string();
    let s = s.trim_end_matches('0');
    s.strip_suffix('.').unwrap_or(s).to_owned()
}
