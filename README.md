# fxview

A Rust app for watching and, later, controlling [fxDayTradingBot](https://github.com/Frammyyy/fxDayTradingBot), a Python forex bot that trades an **OANDA practice (paper) account**.

> **Status: experimental, early stage.** Nothing is built yet. This README describes the plan.
> This is an educational project. It is not financial advice, and it is not meant for real-money trading.

## Why a separate app?

The bot changes quickly. fxview doesn't import or depend on the bot's Python code. It only reads the files the bot writes, such as `trade_log.csv`. As long as those file formats (the "contract") stay the same, the bot can change underneath without breaking fxview.

## Roadmap

### v0.1: view activity (first milestone)
A command-line tool that reads the bot's `trade_log.csv` and prints:
- closed trades (entry, exit, side, profit before costs)
- open positions
- a profit summary (number of trades, wins and losses, total)

It's read-only: no credentials, no connection to OANDA.

### Toward v1.0: one window for everything
- **Activity view:** trades, open positions and the summary, in a graphical window instead of terminal output.
- **Built-in terminal:** start, watch and stop the bot (`python live.py`) from inside fxview, so you don't need a separate terminal open.
- **Trade management (later):** for example, closing a position from the UI.

Activity viewing comes first. Trade management comes last, because it is the first feature that needs OANDA credentials and can change the account. Before it's built, decide:
- where credentials live (environment variables or `.env`, never in code or the repo)
- whether actions go through the bot or straight to OANDA, so the two never disagree about a position
- confirmation prompts, and practice-account-only safeguards

### Open decisions
- GUI approach: a terminal UI, a native Rust GUI, or a desktop web-view app. To be decided before the v1.0 work starts.

## Data contract v0: `trade_log.csv`

Written by the bot's `live.py`, one row per order, with one header row. This format hasn't changed from bot v0.2.1 through v0.3.2.

| Column | Format | Notes |
|---|---|---|
| `timestamp` | `YYYY-MM-DD HH:MM:SS`, UTC, no zone suffix | when the bot logged the order |
| `trade_type` | `ENTRY` or `EXIT` | |
| `symbol` | OANDA name, e.g. `EUR_USD` | |
| `quantity` | signed integer | ENTRY: + long / − short. EXIT: the opposite sign of the position it closes |
| `price` | decimal | the candle close the bot decided at, not the real fill |
| `reason` | text | ENTRY: `Long Entry Signal` / `Short Entry Signal`. EXIT: `RSI Reversal`, `Stop Loss`, `Take Profit` or `Trailing TP hit (locked X.XX%)`, followed by ` (closing LONG)` / ` (closing SHORT)` |

Things fxview has to handle:
- There is at most one open position per symbol.
- An `EXIT` can appear with no matching `ENTRY`, when the bot restarted while a position was open.
- Prices don't include costs, so profit figures are before spread and slippage.
- The file may be missing or empty if the bot hasn't run yet.

If the bot ever changes this format, its release notes will say so, and fxview will move to a new contract version when it's ready.

## Build and run

You need Rust installed (https://rustup.rs). The repo pins the exact Rust version in `rust-toolchain.toml`; rustup installs it automatically the first time you run `cargo` in this folder.

```sh
cargo run      # build and run; prints "fxview 0.1.0"
cargo test     # run the tests
```

## Development

Every change gets its own branch and pull request, and must pass CI (on Ubuntu and Windows):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Every change comes with tests, including the edge cases listed above.

## Security

- Never commit API tokens, account IDs or `.env` files.
- v0.1 needs no credentials. Anyone who runs the bot uses their own OANDA practice account.
