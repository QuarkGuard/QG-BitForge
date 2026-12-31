# Contributing

1. Keep source code, comments, identifiers, and project documentation in English.
2. Keep changes focused and avoid unnecessary dependencies.
3. Do not implement a custom random-number generator. Use the operating system random source.
4. Add tests for behavior changes and edge cases.
5. Run formatting, linting, and tests before submitting a pull request.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```
