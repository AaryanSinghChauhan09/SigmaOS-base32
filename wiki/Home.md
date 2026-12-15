# SigmaOS-base32

`SigmaOS-base32` is a byte-faithful Rust port of the `base32(1)`
command from GNU coreutils 9.4: it encodes and decodes binary data
in the RFC 4648 base32 alphabet (and `-d`/`-i`/`-w` options).

## What it does

`base32 [OPTION]... [FILE]` — encode or decode FILE (or standard
input) to standard output.

Supported surface:

- **RFC 4648 base32** — `A–Z2–7` with `=` padding; the shared
  basenc-family engine (`base32_decode_ctx` port) provides
  stateful 8-char group decoding across block boundaries.
- **Partial final groups** — truncated input emits floor bits
  before `invalid input`.
- **`-i`/`--ignore-garbage`** — drops non-alphabet bytes per block.
- **`-w`/`--wrap`** — column wrapping, default 76, `0` disables;
  `invalid wrap size: ‘x’` diagnostics via `xstrtoimax`.
- **Standalone block size** — `DEC_BLOCKSIZE` 5120 (the base32.c
  `BASE_TYPE=32` value, distinct from basenc's unified 4200).
- **CLI** — getopt_long(`"diw:"`) emulation, GNU 9.4 `--help` /
  `--version` text, `Try '… --help'` usage diagnostics.

## Verification

Differential-tested byte-identical (modulo argv[0] identity) vs GNU
base32 9.4 across ~1,000 cases: option matrix, `-w` columns,
block-boundary sizes, RFC 4648 vectors, and randomized decode
mutation fuzzing.

## Build

```sh
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```
