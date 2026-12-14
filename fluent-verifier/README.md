# Fluent Verifier

Verifies Rust/Wasm contracts by fetching deployed Fluent bytecode, extracting its
Wasm hint, compiling the submitted source in a Fluent SDK container and comparing
SHA-256 hashes. Source can be a Git repository or a tar.gz/zip archive.

## Patched branch

`feat/fluent-verified` starts at the synced upstream `main` commit
`843bafc41584f2d212f4cd5153438f4eb660eff7`. The cumulative Fluent patch and
Node security pins from `feat/fluent-verifier` at
`5ecc4d67ca61465602eaae482898c04e63a0323b` are carried in one Conventional Commit.
Upstream's retired multichain-search frontend remains removed; current Visualizer
behavior and pinned sol2uml are retained alongside the Node security update.

The Rust dependency lockfile and HTTP/protobuf payloads remain compatible with
the backend adapter. Malformed deployed bytecode now returns HTTP 400 through
checked rWasm decoding instead of panicking. API type generation has a committed
npm lockfile and compatible TypeScript/Node typings pins.

## Run and validate

Use Rust, Docker, `protoc` and `protoc-gen-openapiv2`. The server requires access
to the Docker daemon at startup. PostgreSQL is not a dependency of this service.

From `fluent-verifier/`:

```sh
cargo run --locked --bin fluent-verifier-server
cargo test --locked --workspace --all-features --lib --bins
cargo test --locked --workspace --all-features --doc
cargo test --locked --workspace --all-features --test '*' -- --include-ignored
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check --config imports_granularity=Crate
```

The ignored integration tests are included explicitly in CI. They require Docker;
the compilation smoke test uses `ghcr.io/fluentlabs-xyz/fluentbase-build:v1.5.1`
and Rust `1.93.1`. It compiles an archive fixture and checks success and mismatch
responses, returned source files and compiler settings. The HTTP regression tests
also check empty/malformed/EVM bytecode, invalid request fields and server health.

For API types, use Node 24.22.1 and run `npm ci && npm run build` in `types/`.

## HTTP API

- `GET /health`
- `GET /api/v1/fluent/available-versions`
- `POST /api/v1/fluent/verify-wasm`

Generated schema: `fluent-verifier-proto/swagger/v1/fluent-verifier.swagger.yaml`.
The `compile_settings.rust_toolchain` field is a scalar string. An empty value
inherits the selected SDK image's compiler. An explicit value selects that
installed toolchain. The response records the actual compiler release and host
reported inside the build container.

## Publication

The root `.github/workflows/fluent-verifier.yml` runs for the patched branch and
Fluent verifier tags. Docker images publish after tests and lint pass; pull
requests build without publishing. Manual dispatch is supported once the updated
workflow is present on the repository's default branch. The image build uses the
committed Cargo lockfile. Upstream services keep their independent release tags.

## Local validation boundary

The port passes 9 unit tests and 4 Docker-backed HTTP/startup integration tests,
Rust documentation tests, formatting and Clippy with warnings denied. The native
build, a clean npm API types build and the changed GitHub workflows also pass.
Local Rust is 1.96.0; the SDK compilation fixture uses Rust 1.93.1. A read-only testnet sample from
`0xe2ea9775f027ed0a69d8dca2dd548cbea0f96704` decoded successfully: 126,131 bytes of
rWasm with a 34,202-byte Wasm hint. The existing rWasm 0.4.3 dependency is retained.
The container smoke fixture is synthetic and documented in
`fluent-verifier-server/tests/fixtures/README.md`. Image publication, deployment
and live on-chain verification are separate steps.
