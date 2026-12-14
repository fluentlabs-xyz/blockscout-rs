# Compilation smoke fixture

`source/` is the complete dependency-free Rust cdylib; `source.tar.gz` contains
its Cargo.toml, Cargo.lock and src/lib.rs. The test uploads the archive through
the same HTTP/protobuf format used by the backend.

The reference Wasm was built in
`ghcr.io/fluentlabs-xyz/fluentbase-build:v1.5.1`, with `RUSTUP_TOOLCHAIN=1.93.1`,
no extra RUSTFLAGS, and:

```sh
cargo build --target wasm32-unknown-unknown --release --locked
```

Its SHA-256 is `df9518b3a71faa4bb618abc118aecc4bf5b75ce3c8c724e8f13548c4233a290d`.

`compiled.rwasm` is a synthetic rWasm 0.4.3 module created from
`RwasmModuleInner { hint_section: reference_wasm, ..Default::default() }` and
serialized with `RwasmModule::serialize`. Its empty instruction section is
sufficient for this test: the verifier compares the original Wasm hint, and no
contract is deployed or executed. The second request changes compilation flags
to exercise the bytecode-mismatch response using the same deployed-code fixture.
