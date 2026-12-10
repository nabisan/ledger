mod atomic;
mod balance;
mod common;
mod equity;
mod idempotent;
mod position;
mod postings;
mod queries;
mod settlement;
mod statement;

use atomic::every_error_leaves_the_books_unchanged;
use balance::{
    every_value_call_is_within_half_a_unit, random_streams_always_balance,
    round_trip_realized_is_minus_sum_of_values,
};
use equity::{equity_values_holdings_and_upl_per_asset, missing_mark_is_refused};
use idempotent::{
    duplicate_account_event_books_nothing, duplicate_fill_books_nothing,
    entries_before_the_opening_statement_are_stale,
};
use position::{
    closing_to_flat_releases_all_basis, extend_averages_inverse_harmonically,
    flip_closes_then_opens_the_rest, reduce_releases_a_share_of_basis, share_rounds_half_to_even,
    zero_qty_trade_changes_nothing,
};
use postings::{
    flip_one_fill, funding_then_settlement_sweep, maker_rebate, option_delivery_itm_and_otm,
    premium_open_close_with_fees, transfer_in, variation_open_close,
};
use queries::{
    avg_after_open_needs_instrument, avg_entry_and_basis_after_settlement,
    avg_of_flat_or_unknown_is_none, balances_of_one_book_by_asset, spec_of_known_instrument,
};
use settlement::{
    future_delivery_then_settlement, missing_price_is_refused, open_past_expiry_is_refused,
    other_asset_is_untouched, settlement_keeps_total_and_empties_unsettled,
};
use statement::{encode_decode_roundtrip, open_from_statement_equals_one_run};

expect_test::main!(
    extend_averages_inverse_harmonically,
    reduce_releases_a_share_of_basis,
    closing_to_flat_releases_all_basis,
    flip_closes_then_opens_the_rest,
    share_rounds_half_to_even,
    zero_qty_trade_changes_nothing,
    premium_open_close_with_fees,
    variation_open_close,
    maker_rebate,
    funding_then_settlement_sweep,
    option_delivery_itm_and_otm,
    flip_one_fill,
    transfer_in,
    random_streams_always_balance,
    round_trip_realized_is_minus_sum_of_values,
    every_value_call_is_within_half_a_unit,
    settlement_keeps_total_and_empties_unsettled,
    missing_price_is_refused,
    other_asset_is_untouched,
    open_past_expiry_is_refused,
    future_delivery_then_settlement,
    duplicate_fill_books_nothing,
    duplicate_account_event_books_nothing,
    entries_before_the_opening_statement_are_stale,
    every_error_leaves_the_books_unchanged,
    encode_decode_roundtrip,
    open_from_statement_equals_one_run,
    equity_values_holdings_and_upl_per_asset,
    missing_mark_is_refused,
    avg_entry_and_basis_after_settlement,
    avg_after_open_needs_instrument,
    avg_of_flat_or_unknown_is_none,
    balances_of_one_book_by_asset,
    spec_of_known_instrument,
);
