use std::collections::{BTreeMap, HashMap, HashSet};

use time_ns::Time;
use venue::{
    AccountEvent, Amount, ExecId, Fill, Instrument, InstrumentId, Margin, Px, Side, Symbol, Text,
    Ts, Value,
};

use crate::book::{Balance, Book, Posting};
use crate::entry::{Applied, Entry};
use crate::equity::Equity;
use crate::error::Error;
use crate::position::{Position, Trade};
use crate::statement::{Held, Statement};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub value: Value,
    pub margin: Margin,
    pub settle: Symbol,
    pub expiry: Option<Time>,
}

#[derive(Debug, Default)]
pub struct Ledger {
    specs: HashMap<InstrumentId, Spec>,
    positions: BTreeMap<InstrumentId, Position>,
    books: BTreeMap<(Book, Symbol), Amount>,
    fills: HashSet<ExecId>,
    events: HashSet<Text>,
    opened: Option<Time>,
}

fn ov<T>(x: Option<T>) -> Result<T, Error> {
    x.ok_or(Error::Overflow)
}

fn at(ts: Ts) -> Time {
    ts.venue.unwrap_or(ts.recv)
}

fn post(out: &mut Vec<Posting>, book: Book, asset: Symbol, amount: Amount) {
    if !amount.is_zero() {
        out.push(Posting {
            book,
            asset,
            amount,
        });
    }
}

fn neg(a: Amount) -> Result<Amount, Error> {
    ov(a.checked_neg())
}

fn trade_lines(
    out: &mut Vec<Posting>,
    id: InstrumentId,
    spec: Spec,
    t: &Trade,
) -> Result<(), Error> {
    let a = spec.settle;
    let realized = ov(t.realized())?;
    match spec.margin {
        Margin::Premium => {
            post(out, Book::Cash, a, ov(t.proceeds.checked_sub(t.opened))?);
            post(
                out,
                Book::Holding(id),
                a,
                ov(t.opened.checked_sub(t.released))?,
            );
            post(out, Book::Realized(id), a, neg(realized)?);
        }
        Margin::Variation => {
            post(out, Book::Unsettled, a, realized);
            post(out, Book::Realized(id), a, neg(realized)?);
        }
    }
    Ok(())
}

fn fee_lines(out: &mut Vec<Posting>, fee: Amount, asset: Symbol) -> Result<(), Error> {
    post(out, Book::Fees, asset, fee);
    post(out, Book::Cash, asset, neg(fee)?);
    Ok(())
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger::default()
    }

    pub fn open(s: &Statement, at: Time) -> Ledger {
        Ledger {
            positions: s
                .positions
                .iter()
                .map(|h| (h.instrument, h.position))
                .collect(),
            books: s
                .books
                .iter()
                .map(|b| ((b.book, b.asset), b.amount))
                .collect(),
            opened: Some(at),
            ..Ledger::default()
        }
    }

    pub fn statement(&self) -> Statement {
        Statement {
            books: self
                .books
                .iter()
                .map(|(&(book, asset), &amount)| Balance {
                    book,
                    asset,
                    amount,
                })
                .collect(),
            positions: self
                .positions
                .iter()
                .map(|(&instrument, &position)| Held {
                    instrument,
                    position,
                })
                .collect(),
        }
    }

    pub fn position(&self, id: InstrumentId) -> Position {
        self.positions.get(&id).copied().unwrap_or_default()
    }

    pub fn positions(&self) -> impl Iterator<Item = (InstrumentId, Position)> + '_ {
        self.positions.iter().map(|(&i, &p)| (i, p))
    }

    pub fn balances(&self, book: Book) -> impl Iterator<Item = (Symbol, Amount)> + '_ {
        self.books
            .iter()
            .skip_while(move |((b, _), _)| *b < book)
            .take_while(move |((b, _), _)| *b == book)
            .map(|(&(_, asset), &amount)| (asset, amount))
    }

    pub fn spec(&self, id: InstrumentId) -> Option<Spec> {
        self.specs.get(&id).copied()
    }

    pub fn avg_entry(&self, id: InstrumentId) -> Result<Option<Px>, Error> {
        self.avg(id, |p| p.entry)
    }

    pub fn avg_basis(&self, id: InstrumentId) -> Result<Option<Px>, Error> {
        self.avg(id, |p| p.basis)
    }

    fn avg(&self, id: InstrumentId, of: fn(&Position) -> Amount) -> Result<Option<Px>, Error> {
        let Some(p) = self.positions.get(&id).filter(|p| !p.is_flat()) else {
            return Ok(None);
        };
        let spec = self.known(id)?;
        ov(spec.value.price(p.qty, of(p))).map(Some)
    }

    pub fn balance(&self, book: Book, asset: Symbol) -> Amount {
        self.books
            .get(&(book, asset))
            .copied()
            .unwrap_or(Amount::from_raw(0))
    }

    pub fn apply(&mut self, e: &Entry, out: &mut Vec<Posting>) -> Result<Applied, Error> {
        out.clear();
        let r = match e {
            Entry::Instrument(i) => self.instrument(i),
            Entry::Fill(f) => self.fill(f, out),
            Entry::Account(a) => self.account(a, out),
        };
        if r.is_err() {
            out.clear();
        }
        r
    }

    fn stale(&self, ts: Ts) -> bool {
        self.opened.is_some_and(|o| at(ts) < o)
    }

    fn known(&self, id: InstrumentId) -> Result<Spec, Error> {
        self.spec(id).ok_or(Error::UnknownInstrument(id))
    }

    fn instrument(&mut self, i: &Instrument) -> Result<Applied, Error> {
        if matches!((i.value, i.margin), (Value::Inverse(_), Margin::Premium)) {
            return Err(Error::InversePremium(i.id));
        }
        let spec = Spec {
            value: i.value,
            margin: i.margin,
            settle: i.settle,
            expiry: i.expiry,
        };
        if let Some(old) = self.specs.get(&i.id)
            && (old.value, old.margin, old.settle) != (spec.value, spec.margin, spec.settle)
            && !self.position(i.id).is_flat()
        {
            return Err(Error::SpecChanged(i.id));
        }
        self.specs.insert(i.id, spec);
        Ok(Applied::Booked)
    }

    fn fill(&mut self, f: &Fill, out: &mut Vec<Posting>) -> Result<Applied, Error> {
        let spec = self.known(f.instrument)?;
        if self.fills.contains(&f.exec) {
            return Ok(Applied::Duplicate);
        }
        if self.stale(f.ts) {
            return Ok(Applied::Stale);
        }
        let delta = match f.side {
            Side::Buy => f.qty,
            Side::Sell => neg(f.qty)?,
        };
        let mut p = self.position(f.instrument);
        let t = ov(p.trade(spec.value, delta, f.px))?;
        trade_lines(out, f.instrument, spec, &t)?;
        fee_lines(out, f.fee, f.fee_asset)?;
        self.commit(out, &[(f.instrument, p)])?;
        self.fills.insert(f.exec);
        Ok(Applied::Booked)
    }

    fn account(&mut self, a: &AccountEvent, out: &mut Vec<Posting>) -> Result<Applied, Error> {
        let (id, ts) = match a {
            AccountEvent::Funding { id, ts, .. }
            | AccountEvent::Settlement { id, ts, .. }
            | AccountEvent::Delivery { id, ts, .. }
            | AccountEvent::Transfer { id, ts, .. } => (*id, *ts),
        };
        if self.events.contains(&id) {
            return Ok(Applied::Duplicate);
        }
        if self.stale(ts) {
            return Ok(Applied::Stale);
        }
        let moved = match a {
            AccountEvent::Funding {
                instrument,
                amount,
                asset,
                ..
            } => {
                post(out, Book::Unsettled, *asset, *amount);
                post(out, Book::Funding(*instrument), *asset, neg(*amount)?);
                Vec::new()
            }
            AccountEvent::Transfer { asset, amount, .. } => {
                post(out, Book::Cash, *asset, *amount);
                post(out, Book::Capital, *asset, neg(*amount)?);
                Vec::new()
            }
            AccountEvent::Delivery {
                instrument,
                px,
                fee,
                fee_asset,
                ..
            } => {
                let spec = self.known(*instrument)?;
                let mut p = self.position(*instrument);
                let t = ov(p.trade(spec.value, neg(p.qty)?, *px))?;
                trade_lines(out, *instrument, spec, &t)?;
                fee_lines(out, *fee, *fee_asset)?;
                vec![(*instrument, p)]
            }
            AccountEvent::Settlement { asset, prices, .. } => {
                self.settle(*asset, prices, at(ts), out)?
            }
        };
        self.commit(out, &moved)?;
        self.events.insert(id);
        Ok(Applied::Booked)
    }

    fn settle(
        &self,
        asset: Symbol,
        prices: &[(InstrumentId, Px)],
        now: Time,
        out: &mut Vec<Posting>,
    ) -> Result<Vec<(InstrumentId, Position)>, Error> {
        let mut moved = Vec::new();
        let mut missing = Vec::new();
        for (&id, &p) in &self.positions {
            if p.is_flat() {
                continue;
            }
            let spec = self.known(id)?;
            if spec.settle != asset {
                continue;
            }
            if spec.expiry.is_some_and(|e| e <= now) {
                return Err(Error::Expired(id));
            }
            if spec.margin != Margin::Variation {
                continue;
            }
            let Some(&(_, px)) = prices.iter().find(|(i, _)| *i == id) else {
                missing.push(id);
                continue;
            };
            let mut p = p;
            let m = ov(p.rebase(spec.value, px))?;
            post(out, Book::Unsettled, asset, m);
            post(out, Book::Realized(id), asset, neg(m)?);
            moved.push((id, p));
        }
        if !missing.is_empty() {
            return Err(Error::NoPrice(missing));
        }
        let mut u = self.balance(Book::Unsettled, asset);
        for p in out.iter() {
            if p.book == Book::Unsettled && p.asset == asset {
                u = ov(u.checked_add(p.amount))?;
            }
        }
        post(out, Book::Cash, asset, u);
        post(out, Book::Unsettled, asset, neg(u)?);
        Ok(moved)
    }

    fn commit(&mut self, out: &[Posting], moved: &[(InstrumentId, Position)]) -> Result<(), Error> {
        let mut sums: BTreeMap<Symbol, Amount> = BTreeMap::new();
        let mut next: BTreeMap<(Book, Symbol), Amount> = BTreeMap::new();
        for p in out {
            let s = sums.entry(p.asset).or_insert(Amount::from_raw(0));
            *s = ov(s.checked_add(p.amount))?;
            let key = (p.book, p.asset);
            let cur = next
                .get(&key)
                .copied()
                .unwrap_or_else(|| self.balance(p.book, p.asset));
            next.insert(key, ov(cur.checked_add(p.amount))?);
        }
        assert!(
            sums.values().all(|s| s.is_zero()),
            "postings do not balance: {sums:?} {out:?}"
        );
        for (key, amount) in next {
            if amount.is_zero() {
                self.books.remove(&key);
            } else {
                self.books.insert(key, amount);
            }
        }
        for &(id, p) in moved {
            if p == Position::default() {
                self.positions.remove(&id);
            } else {
                self.positions.insert(id, p);
            }
        }
        Ok(())
    }

    pub fn equity(&self, mark: impl Fn(InstrumentId) -> Option<Px>) -> Result<Vec<Equity>, Error> {
        let zero = Amount::from_raw(0);
        let mut by: BTreeMap<Symbol, Equity> = BTreeMap::new();
        let row = |by: &mut BTreeMap<Symbol, Equity>, asset| {
            *by.entry(asset).or_insert(Equity {
                asset,
                cash: zero,
                unsettled: zero,
                holdings: zero,
                upl: zero,
                total: zero,
            })
        };
        for (&(book, asset), &amount) in &self.books {
            let mut e = row(&mut by, asset);
            match book {
                Book::Cash => e.cash = amount,
                Book::Unsettled => e.unsettled = amount,
                _ => {}
            }
            by.insert(asset, e);
        }
        let mut missing = Vec::new();
        for (&id, p) in &self.positions {
            if p.is_flat() {
                continue;
            }
            let spec = self.known(id)?;
            let Some(m) = mark(id) else {
                missing.push(id);
                continue;
            };
            let v = ov(spec.value.value(p.qty, m))?;
            let mut e = row(&mut by, spec.settle);
            match spec.margin {
                Margin::Premium => e.holdings = ov(e.holdings.checked_add(v))?,
                Margin::Variation => {
                    e.upl = ov(e.upl.checked_add(ov(v.checked_sub(p.basis))?))?;
                }
            }
            by.insert(spec.settle, e);
        }
        if !missing.is_empty() {
            return Err(Error::NoMark(missing));
        }
        by.into_values()
            .map(|mut e| {
                e.total = ov(e
                    .cash
                    .checked_add(e.unsettled)
                    .and_then(|x| x.checked_add(e.holdings))
                    .and_then(|x| x.checked_add(e.upl)))?;
                Ok(e)
            })
            .collect()
    }
}
