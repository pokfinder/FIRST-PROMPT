# $2027 | FIRST PROMPT

**THE YEAR WE BUILD: 365 days. 2,027 opportunities. One community.**

January 1 marks community genesis, not a claim launch. Distribution is planned throughout 2027 after security, funding and deployment approval. The existing protocol timestamp remains an earliest eligibility bound, not a guarantee of availability.

Open-source infrastructure for community-sponsored AI access, Solana distribution and Lean 4 formal verification.

[Launch prototype](https://pokfinder.github.io/FIRST-PROMPT/) · [Community website](https://2027fun.lol/) · [Verification runs](https://github.com/pokfinder/FIRST-PROMPT/actions)

[![Verification gates](https://github.com/pokfinder/FIRST-PROMPT/actions/workflows/verification.yml/badge.svg)](https://github.com/pokfinder/FIRST-PROMPT/actions/workflows/verification.yml)

## Genesis allocation

| Parameter | Proposed rule |
|---|---|
| Earliest protocol eligibility | January 1, 2027, 00:00 EST (05:00 UTC); actual claims disabled pending approval |
| Passes | 2,027 |
| Output tokens per pass | 2,027 |
| Total output tokens | 4,108,729 |
| Eligibility | One claim per wallet; no purchase required |
| Providers | Claude and OpenAI GPT, planned |

Token mint: `8LfGm2V7n27JRxdNuJsWoWJxHCwtDGZUxU3SU1wpump`

## Experience

Genesis 001 is a standalone responsive prototype with a countdown, illustrative pass lights, DexScreener market polling, observed price chart, read-only Phantom connection, local planning template and serialized claim demonstration. It does not distribute real passes or call AI providers. Browser time is illustrative; the proposed protocol uses Solana Clock.

## 2027 community roadmap

- Q1 Foundation: verification, devnet and sponsorship infrastructure.
- Q2 Creation: target verified AI distributions and creation records.
- Q3 Expansion: open-source integrations and sponsorship opportunities.
- Q4 Legacy: publish verified achievements and the roadmap beyond 2027.

These are targets, not guaranteed dates. The frontend includes a year progress indicator and local salted SHA-256 creation commitments with JSON export. These are not signed, timestamp-attested or registered on-chain. The private payload is included in the export; keep it private. No treasury or provider integration is live.

## Architecture

- [Solana program](protocol/src/lib.rs): canonical distribution and wallet receipt PDAs, fixed opening and cap, signer validation, atomic receipt creation, prefunded PDA initialization. No admin mint instruction in current source.
- [Quota ledger](gateway/quota.sql): experimental PostgreSQL reservation and settlement functions. Authentication, finalized receipt ingestion, provider adapters, spend caps and restricted DB permissions are not implemented.
- [Lean model](proofs/Cap.lean): cap preservation, early rejection and duplicate rejection.
- [Model tests](tests/model_test.py): early, duplicate, exhausted supply and two-thread final-pass cases.
- [Architecture](ARCHITECTURE.md): design and release gates. Older status notes are historical; this README records newer CI evidence.
- [Legacy specification](Verification.lean): earlier model, not covered by current CI.

## Verification evidence

Later main-branch [run 53018194195](https://github.com/pokfinder/FIRST-PROMPT/actions/runs/53018194195) passed repeated SBF binary comparison and four SBF runtime tests including 24 Lean-generated reference cases, but failed the dependency audit. This is finite conformance testing, not a full executable refinement proof. Security remediation is isolated on `build004/security-remediation`; no production release is approved. The historical table below describes the earlier run only.

GitHub Actions [run 53011554110](https://github.com/pokfinder/FIRST-PROMPT/actions/runs/53011554110) completed successfully for commit `20357f376cb35a4ac9f3113c227b5e39a689accc`.

| Check | Result | Scope |
|---|---|---|
| cargo check | PASS | Host Rust type/compilation check, not SBF build |
| lean Cap.lean | PASS | Three model theorems, not executable refinement |
| Python unittest | PASS | Four local model tests, not Solana runtime |
| SBF reproducible build | Pending | No binary or program address |
| Solana validator and devnet | Pending | No transaction evidence |
| SQL integration and concurrency | Pending | Not covered by CI |
| Formal executable refinement | Pending | No proof linking Rust/SBF to Lean |
| Upgrade authority and audit | Pending | No deployed program |

The passing checks do not establish production security. One wallet is not one human. An upgrade authority could change program behavior until appropriately restricted. The final-pass model uses a lock and is not proof of actual runtime behavior.

## Reproduce

Serve the frontend with `python3 -m http.server 8000` from the repository root.
Run:
```sh
python3 tests/model_test.py
cargo check --manifest-path protocol/Cargo.toml
cd proofs
lean Cap.lean
```
Lean toolchain: v4.19.0 via elan. Rust dependency versions are not yet fully locked. CI is defined in .github/workflows/verification.yml.

## Roadmap

1. Genesis 001: frontend prototype published.
2. Foundation 002: program, quota ledger and Lean source committed.
3. Verification 003: prefunding patch and initial CI checks passed.
4. Devnet 004: SBF build, local validator tests, competing real transactions, public devnet deployment.
5. Intelligence 005: authenticated sponsored AI gateway, quota tests, privacy controls, opt-in time capsule.
6. Production 006: executable refinement, reproducible builds, audit, authority policy and funded launch approval.

Long term: reusable verifiable resource distribution for other Solana communities. Review and pin upstream percolator-lean and lean-svm before claiming any integration.

## Costs and safety

Illustrative inference budget: $67.71 at $15/M output and $3/M input with 1,000 input tokens per pass, excluding retries, reasoning usage, hosting, fees and rent. No funding committed. No real claims enabled. Existing community website unchanged. Never put provider keys in the frontend or private prompts on-chain.
