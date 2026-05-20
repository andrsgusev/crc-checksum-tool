# crc-checksum-tool

A small command line tool that prints a CRC-32 or Adler-32 checksum for a
file. Everything is written against the Rust standard library, so the only
requirement is a recent Rust toolchain.

## Quick start

```console
$ cargo build --release
$ ./target/release/crc sample.bin
crc32   4f9d1c2a  sample.bin
$ ./target/release/crc sample.bin --algo adler32
adler32 1f0a04c3  sample.bin
```

The first column is the algorithm name, the second is the checksum in lower
case hexadecimal, and the third is the path exactly as you typed it.

## How it works

The file is read in 64 KiB chunks, so a 4 GiB disk image never has to fit in
memory. Both accumulators are updated for every chunk and only the one you
asked for is printed at the end.

- CRC-32 uses the IEEE 802.3 polynomial `0xEDB88320` with a 256 entry lookup
  table that is built by a `const fn` at compile time.
- Adler-32 keeps two running sums modulo 65521 and folds them into one `u32`.
- The reference vectors in the tests are `123456789` for CRC-32 and
  `Wikipedia` for Adler-32, which is a good habit to copy when adding cases.

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--algo <name>` | `crc32` | Pick `crc32` or `adler32`. |
| `--algo=<name>` | | Same flag written with an equals sign. |
| `--help`, `-h` | | Print the usage line and exit with status 0. |

Algorithm names are matched without regard to case, and `adler` is accepted
as a short form of `adler32`.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Checksum printed. |
| 2 | The file could not be opened or read. |
| 3 | The algorithm name is not supported. |
| 4 | A required argument is missing. |
| 5 | An option or extra path was not understood. |

## Project layout

```
src/main.rs      argument parsing, file streaming, exit codes
src/checksum.rs  CRC-32 table and both incremental accumulators
src/error.rs     ChecksumError enum and its Display implementation
tests/cli.rs     end to end runs of the compiled binary
```

## Development and tests

```console
$ cargo check --all-targets
$ cargo test
```

The suite builds the binary once and runs it against small fixture files in
the system temp directory. When a test fails, read the exit code first: it
usually points at the branch of the argument parser that was hit.

## Limitations

Adler-32 is a fast integrity check, not a hash for security decisions. Reach
for a real digest when you need to detect deliberate tampering.

Released under the MIT license. Source: https://github.com/andrsgusev/crc-checksum-tool
