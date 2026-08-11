# ulid-shell-gen

I kept needing ULIDs in shell scripts and did not want to pull in a crate
with a build script, so this is a small std-only tool that prints them and
reads them back.

## What it does

- prints one ULID per line; `--count N` prints N of them
- each ULID is 26 Crockford base32 characters: 48-bit millisecond timestamp plus 80 random bits
- `--parse` takes a ULID and prints the timestamp it carries, in milliseconds
- input is case-insensitive; the letters I, L, O and U are not valid
- bad input exits with code 2 and a one-line message on stderr
- randomness comes from the clock mixed through a small xorshift generator, which is fine for ids but not for secrets

## Usage

```
cargo run -- --count 3
```

```
01J8ZQ4T7R6M2K9V3X5B8N0C1D
01J8ZQ4T7R6M2K9V3X5B8N0C2E
01J8ZQ4T7R6M2K9V3X5B8N0C3F
```

Reading one back:

```
cargo run -- --parse 01J8ZQ4T7R6M2K9V3X5B8N0C1D
```

```
timestamp_ms=1723512345678
```

## Caveats

- two ULIDs created in the same millisecond can sort in either order; there is no monotonic counter yet
- the random source is not cryptographic
- timestamps before the unix epoch are rejected

## Tests

```
cargo test
```
