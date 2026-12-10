## Unreleased

- `avg_entry` and `avg_basis` return `Result<Option<Px>, Error>`: `Ok(None)`
  when flat, `Err(UnknownInstrument)` for a held position whose instrument
  is not booked yet (after `open`), `Err(Overflow)` when the average does
  not fit.
- `venue` v0.3.1.

## Release v0.1.0

- Initial release: `Ledger` with atomic `apply` over `Entry` (instrument,
  fill, account event), books `Cash`, `Unsettled`, `Holding`, `Realized`,
  `Funding`, `Fees`, `Capital` per asset, average-cost `Position` with
  basis rebased at settlement and entry kept, idempotence on exec and
  event ids, `Stale` before the opening statement, `equity` over marks,
  and `Statement` encode and decode with bin_prot. Queries
  `balances(book)` by asset, `avg_entry` / `avg_basis` per position and
  `spec(id)`.
