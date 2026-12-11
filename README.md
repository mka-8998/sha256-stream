# sha256-stream

A streaming SHA-256 tool written against the Rust standard library only. It
hashes large files without loading them into memory, and it exists mainly so I
could trace the compression function line by line while learning Rust.

## What it does

- Reads one file argument, or `-` for stdin, and hashes it in fixed chunks.
- `--chunk` sets the read buffer in bytes; the default is 65536.
- Prints the lowercase hex digest followed by the input path.
- Keeps a single 64-byte block buffer, so memory stays flat as input grows.
- Rejects a chunk size of zero before touching the input.

## Usage

```
cargo run --quiet -- file.bin --chunk 65536
cargo run --quiet -- - < file.bin
```

Sample output for a tiny input:

```
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  notes.txt
```

## Edge cases

- Empty input still produces the digest of the empty message.
- A chunk larger than the file is fine; the reader just returns a short read.
- Unknown flags, a missing path, or a second path exit with a short error.
- Two reads of the same file produce identical output.

## Caveats

- No HMAC, no keyed mode, no hex input parsing.
- Not constant time; do not compare secrets with the printed digest.
- Only checked against the published FIPS 180-4 test vectors.

## Tests

```
cargo test
```

The suite covers the standard vectors, chunk-boundary streaming, and argument
parsing.
