# Modern runtime verification (candidate only)

This standalone harness uses pinned Agave solana-program-test 4.5.2, current modular Solana crates, and a committed independent lockfile. It never uses a native substitute for the program; an actual verified SBF executable and a freshly generated Lean vector file are mandatory. No production program source, ABI, chain state, or website has been modified by this migration.

## Local evidence (December 31, 2026)

- SBF artifact 18353909412 from [run 53026114603](https://github.com/pokfinder/FIRST-PROMPT/actions/runs/53026114603) was retrieved and matched SHA-256 `c44ed2ff83b25f064ffdca0ef5e61bcfcfe8a151b0f48801ff187081bb3b516b`.
- Generated all 24 vectors using Lean 4.19.0 from the repository's Executable.lean. SHA-256 `f44e293aecd8c114d5c792edb2488735c96fd61b343825a446ff13c687a21a6f`.
- Rust 1.101.0, formatting, locked compile and Clippy with warnings denied succeeded. All ten transaction tests passed, including all 24 proof vectors. Tarpc emitted transport-shutdown notices on fixture teardown; the tests completed successfully.
- Candidate production lock passed the strict current RustSec audit. Modern runtime lock reports zero known vulnerabilities but six denied warnings. The strict full-runtime gate is **blocked**, not waived.

## Run

From the repository root, use the trusted build tools specified in the existing clean-room workflow to produce an SBF binary, and generate Lean vectors using the repository's pinned Lean toolchain:

```sh
cargo fmt --manifest-path protocol/verification-runtime/Cargo.toml --check
cargo clippy --locked --manifest-path protocol/verification-runtime/Cargo.toml --tests -- -D warnings
(cd proofs && lean --run Executable.lean) > /tmp/first-prompt-vectors.csv
BPF_OUT_DIR="$PWD/sbf-output" FIRST_PROMPT_VECTORS=/tmp/first-prompt-vectors.csv cargo test --locked --manifest-path protocol/verification-runtime/Cargo.toml --test runtime -- --test-threads=1
```

A behavioral run is not a release security approval. The mandatory promotion checks are:

```sh
cargo audit --file protocol/cleanroom/Cargo.lock --deny warnings
cargo audit --file protocol/verification-runtime/Cargo.lock --deny warnings
```

The included modern-runtime GitHub workflow performs both audits before executing the program. It is defined for integration pull requests and manual dispatch once available, not automatic pushes to this isolated research branch, to avoid repeating a failure already demonstrated locally. The previous clean-room branch and legacy full gate are intact. No warning exclusions are authorized. Build 005 remains locked until the modern strict graph and review gate are actually green.

See [security review](SECURITY-REVIEW.md) and [local audit findings](audit-evidence.json).
