# QG-BitForge

A small Rust library and command-line utility for generating random bit strings using the operating system's random source.

## Security model

- Random bytes come directly from the operating system through `getrandom`.
- No custom pseudo-random number generator is implemented.
- Entropy-source failures are returned as errors; the program does not silently fall back to a weaker source.
- Requested lengths are validated before memory allocation.
- The final partial byte has all unused low-order bits cleared.
- Debug formatting does not print generated random material.
- The library zeroizes its owned byte buffer when `BitString` is dropped.

Zeroization is best-effort at the application boundary: formatted output creates a separate `String`, and callers may copy or persist generated material. Applications handling secrets should minimize copies and use an appropriate secret-management design.

QG-BitForge is a bit-string generator, not a password policy engine or a complete key-management system. Applications remain responsible for secure storage, transport, rotation, and handling of generated secrets.

## Requirements

- Rust 1.85 or newer
- Cargo

## Build

```sh
cargo build --release
```

## Usage

```sh
qg-bitforge --bits 256
qg-bitforge --bits 128 --format hex
qg-bitforge --bits 256 --format base64
qg-bitforge --bits 13 --format binary
```

Supported formats:

- `hex`: lowercase hexadecimal encoding of the padded byte sequence.
- `base64`: standard Base64 encoding of the padded byte sequence.
- `binary`: exactly the requested number of bits, without byte padding.

The maximum accepted length is 1,048,576 bits.

## Library

```toml
[dependencies]
qg-bitforge = { git = "https://github.com/QuarkGuard/QG-BitForge" }
```

```rust
use qg_bitforge::{generate, OutputFormat};

let value = generate(256)?;
println!("{}", value.format(OutputFormat::Hex));
```

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

## License

MIT. See [LICENSE](LICENSE).
