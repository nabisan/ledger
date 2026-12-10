# avg_entry and avg_basis after open

- STATUS: OPEN
- PRIORITY: 80

After `open` a held position has no spec until its instrument is booked,
and both queries returned the same `None` as a flat position. They now
return `Err(UnknownInstrument)` in that case. Close when pushed, then move
recon, risk and strategy to the new rev.
