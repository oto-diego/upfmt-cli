# upfmt-cli

`upfmt-cli` turns a raw uptime value in seconds into days, hours, and minutes. It is a small Rust CLI for quick status checks, log annotations, or CSV exports.

## Behavior

- `upfmt 93784` prints `1d 2h 3m`.
- Minutes are the smallest displayed unit; remaining seconds are dropped from compact and verbose output.
- `--verbose` prints pluralized words: `1 day, 2 hours, 3 minutes`.
- `--csv` prints a header followed by `seconds,days,hours,minutes` rows.
- With no positional argument, values are read one per line from stdin using a buffered reader.
- Empty stdin lines are skipped; malformed or overflowing values exit with status 2.

## Usage

```sh
upfmt 93784
# 1d 2h 3m

printf '93784\n3600\n0\n' | upfmt --csv
# seconds,days,hours,minutes
# 93784,1,2,3
# 3600,0,1,0
# 0,0,0,0
```

## Limits

- Input is decimal `u64` seconds only; signs, decimals, and unit suffixes are rejected.
- Output is elapsed time, not calendar-aware.
- The CSV mode is line-oriented and intended for small exports.

## Tests

```sh
cargo test
```
