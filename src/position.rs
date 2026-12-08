use bin_prot::BinIo;
use venue::{Amount, Px, Qty, Value};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, BinIo)]
pub struct Position {
    pub qty: Qty,
    pub basis: Amount,
    pub entry: Amount,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trade {
    pub closed: Qty,
    pub released: Amount,
    pub proceeds: Amount,
    pub opened: Amount,
}

impl Trade {
    pub fn realized(&self) -> Option<Amount> {
        self.proceeds.checked_sub(self.released)
    }
}

fn share(amount: Amount, part: Qty, whole: Qty) -> Option<Amount> {
    let num = i128::from(amount.raw()) * i128::from(part.raw());
    let den = i128::from(whole.raw());
    let (quot, rem) = (num / den, num % den);
    let (twice, full) = (rem.abs() * 2, den.abs());
    let away = twice > full || (twice == full && quot % 2 != 0);
    let quot = if away {
        quot + num.signum() * den.signum()
    } else {
        quot
    };
    i64::try_from(quot).ok().map(Amount::from_raw)
}

impl Position {
    pub fn is_flat(&self) -> bool {
        self.qty.is_zero()
    }

    pub fn trade(&mut self, value: Value, delta: Qty, px: Px) -> Option<Trade> {
        let mut t = Trade::default();
        let mut open = delta;
        if !self.qty.is_zero() && self.qty.signum() != delta.signum() && !delta.is_zero() {
            let closed = if delta.checked_abs()? >= self.qty.checked_abs()? {
                self.qty
            } else {
                delta.checked_neg()?
            };
            let (released, entry) = if closed == self.qty {
                (self.basis, self.entry)
            } else {
                (
                    share(self.basis, closed, self.qty)?,
                    share(self.entry, closed, self.qty)?,
                )
            };
            t.closed = closed;
            t.released = released;
            t.proceeds = value.value(closed, px)?;
            self.qty = self.qty.checked_sub(closed)?;
            self.basis = self.basis.checked_sub(released)?;
            self.entry = self.entry.checked_sub(entry)?;
            open = delta.checked_add(closed)?;
        }
        if !open.is_zero() {
            let v = value.value(open, px)?;
            t.opened = v;
            self.qty = self.qty.checked_add(open)?;
            self.basis = self.basis.checked_add(v)?;
            self.entry = self.entry.checked_add(v)?;
        }
        Some(t)
    }

    pub fn rebase(&mut self, value: Value, px: Px) -> Option<Amount> {
        let v = value.value(self.qty, px)?;
        let moved = v.checked_sub(self.basis)?;
        self.basis = v;
        Some(moved)
    }
}
