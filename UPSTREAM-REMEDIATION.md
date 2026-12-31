# Build 004: upstream remediation evidence

Status: **HOLD**. These are independent experiments, not release-approved dependencies.

Baseline: [strict verification run 53030029548](https://github.com/pokfinder/FIRST-PROMPT/actions/runs/53030029548). Production audit, strict lint, reproducible SBF, ten runtime tests and 24 Lean vectors passed. Runtime audit and final gate failed. No deployment or release is authorized.

## Combined candidate results

Commit `24cd5470ea270de19b745ff2cf67c0a644e6308d` passed [combined verification](https://github.com/pokfinder/FIRST-PROMPT/actions/runs/53038614465). Production and runtime dependency audits passed with warnings denied. Strict lint passed. Ten upstream secp256k1 compatibility tests and ten SBF runtime tests passed. The Lean toolchain generated 24 vectors. The rebuilt contract matched the baseline SHA-256 `c44ed2ff83b25f064ffdca0ef5e61bcfcfe8a151b0f48801ff187081bb3b516b`.

The [audit tool verification](https://github.com/pokfinder/FIRST-PROMPT/actions/runs/53036855406) passed a separate strict scan of its refreshed 363-package lockfile, then rebuilt the scanner and repeated that scan. The [standalone compatibility job](https://github.com/pokfinder/FIRST-PROMPT/actions/runs/53038614626) also ran ten upstream tests. The complete suite requires a nonzero compatibility test count.

These results verify the branch candidate. Release promotion still requires the repository's release gate, review of the pinned dependency sources and lockfiles, and release approval.

## Candidate changes

- Bincode: exact serialization diff from [Solana ZK SDK commit be683a465b6cd97b4984a2eb5e08b717a09b3678](https://github.com/solana-program/zk-elgamal-proof/commit/be683a465b6cd97b4984a2eb5e08b717a09b3678), applied to registry SDK 8.1.0 with zero fuzz. Preserve registry proof-interface 1.0.0 and POD 0.1.2 identities. The earlier full Git replacement removed the advisory but failed compilation with 12 incompatible trait errors. Do not promote that earlier candidate.
- Memmap2: pin 0.9.12 in genesis-config 5.0.2, keeping original source and package identity. Earlier experiment removed the unsoundness advisory but did not finish compilation.
- Paste: [pastey](https://github.com/AS1100K/pastey) documents a Cargo dependency alias for its replacement macro. Test exact 0.2.4 in ark-ff 0.5.0. Do not merely rename the vulnerable package.
- Chrono and humantime: remove their diagnostic-only usages in program-test, genesis-config and tarpc. Diagnostic formatting changes to Rust debug or explicit Unix seconds. Preserve original time values, deadlines and transaction logic. Verify actual dependency absence.
- Libsecp256k1: [Agave commit 3e2d2a39374b71f33cffdc3f4217edda50b5e43a](https://github.com/anza-xyz/agave/tree/3e2d2a39374b71f33cffdc3f4217edda50b5e43a) contains k256 precompile and recovery changes. Test a narrow backport into the released 4.5.2 crates without adopting unrelated runtime ABI changes. Upstream precompile known-answer tests are required. This is consensus-sensitive and needs additional independent review and syscall equivalence testing.
- Auditor: test exact non-yanked serde family 1.0.230 and pin-project-lite 0.2.19 in cargo-audit 0.23.0. Audit the auditor's own resolved lockfile. Do not ignore yanked packages.

## Promotion criteria

1. Verify each independent candidate's actual source changes, dependency identity, compiler output, lint and advisory report.
2. Combine only successful candidates. Commit the complete reviewed source patches, licenses, checksums, exact locks and toolchain versions. Do not rely on transient CI patches for release reproducibility.
3. Run relevant upstream regression tests (serialization, field arithmetic, cryptographic known-answer and syscall error ordering), strict production and complete runtime dependency audits, auditor audit, reproducible SBF, ten runtime tests and all 24 Lean vectors on the combined locked graph.
4. No ignored warnings, skipped gates, substituted model-only tests or unsupported proof claims. An independent security review and public devnet/upgrade authority evidence remain separate requirements.
5. Keep main and the existing website unchanged until the mandatory release gates have evidence.

The internal engineering review is not an independent audit. No funds, keys, deployment or real-money actions are authorized by these experiments.
