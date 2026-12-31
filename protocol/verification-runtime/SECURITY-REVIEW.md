# Build 004 security review · December 31, 2026

**Decision: DO NOT PROMOTE.** Contract candidate passes the production audit and expanded behavioral review; the replacement runtime tooling is functionally validated but its full strict dependency audit is not clean. This is an internal engineering review, not an independent third-party audit or a claim of exploit-free code.

## Worker: migration and validation

- Replaced solana-program-test 2.3.13, the monolithic legacy SDK and native-program fallback in the proposed harness with solana-program-test 4.5.2 and version-locked modular types.
- No changes to program bytes, claim policy, PDA layout, instruction ABI, proof model, main or website.
- Ten real SBF transaction tests passed on Rust 1.101.0, using the hash-verified artifact from GitHub run 53026114603. The 24 Lean-generated vectors were executed and checked. Rustfmt and Clippy with `-D warnings` passed.
- The new suite tests initialization and reinitialization, concurrent final claims, duplicate receipts, preopening and cap error codes, prefunding including partial prefunding, atomic rollback, incorrect payer/wallet privileges, wrong state/receipt PDA or owner, wrong system program, malformed instruction data/account lists, deficient payer funds, and a corrupted count above the cap.
- Errors for security cases are checked as typed instruction failures rather than allowing arbitrary transaction failure. State and receipt contents or nonexistence are checked after rejection.

## Manager: security invariants and limits

| Property | Evidence / result |
| --- | --- |
| Canonical state PDA and canonical per-wallet receipt | Source review and malformed-address runtime cases pass |
| Wallet must sign; payer must sign and be writable | Runtime rejection tests pass; wallet and sponsor can differ |
| State and receipt ownership and lengths checked | Negative cases pass; receipt is 32-byte wallet plus little-endian u16 index |
| Opening boundary and cap | Lean covers transition and failure invariants; 24 runtime vectors pass; count 65535 rejected |
| One receipt per wallet | Duplicate test passes with fresh blockhash; wallet creation is not Sybil resistance |
| Rent top-up, allocation and assign | Fresh, prefunded and partially prefunded paths pass; insufficient funding and transaction rollback tests pass |
| Concurrent final claims | Two distinct signed transactions submitted concurrently; exactly one claims the remaining slot |
| No direct withdrawal or purchase function | Source review: only rent top-up through the verified system program CPI; no trading or token transfer feature |
| Reproducibility | Prior GitHub run built identical SBF samples twice; exact binary hash was verified locally |
| Safe deployment / upgrade authority | Not verified: no deployment, key custody, funding or upgrade-authority review performed |

The Lean theorem is a transition/cap proof, not a formal proof of the full runtime, CPI semantics, network or cryptography. The runtime tests are finite and use ephemeral local accounts, including deliberately constructed fixture states. The opening date is an inclusive lower bound, not a year-end expiration. Permissionless initialization is consistent with the existing design and does not reserve a privileged administrator. One wallet is not one human; no eligibility or bot-resistance policy is implemented. Claims do require network transaction fees and account rent unless sponsored; no purchase requirement does not imply a free on-chain transaction. No real funds were used.

## Manager: dependency audit (fail-closed)

Using cargo-audit 0.23.0 (RustSec DB commit 2c08579b19db877c22036ec4984dbabc8351daa2, 1,720 advisories):

- Production clean-room: 7 lockfile entries including the application; zero reported vulnerabilities and zero denied warnings, exit 0.
- Legacy runtime graph recorded earlier: 11 known vulnerabilities and 18 denied warnings, failed.
- Modern Agave graph: 708 lockfile entries including the application; zero reported vulnerabilities and six denied warnings, exit 1. This materially reduces known vulnerabilities but **does not clear the strict full graph**.

| Finding | Direct dependency paths to review | Gate |
| --- | --- | --- |
| RUSTSEC-2025-0141, bincode 1.3.3 (unmaintained) | solana-zk-sdk 8.1.0 | Block |
| RUSTSEC-2026-0543, chrono 0.4.46 (unmaintained) | chrono-humanize and solana-genesis-config | Block |
| RUSTSEC-2026-0542, humantime 2.4.0 (unmaintained) | tarpc | Block |
| RUSTSEC-2025-0161, libsecp256k1 0.7.2 (unmaintained) | agave-precompiles and solana-syscalls | Block |
| RUSTSEC-2024-0436, paste 1.0.15 (unmaintained) | ark-ff | Block |
| RUSTSEC-2026-0186, memmap2 0.5.10 (unsound) | solana-genesis-config 5.0.2; patched upstream version requires dependency uplift | Block |

These are development-only runtime dependencies and are not linked into the clean-room SBF. Nevertheless the project requires the whole verification stack to pass, so no warning was ignored, disabled, scoped away, or converted into a success. The candidate lock and review evidence are committed separately. The legacy audit is unchanged.

A LiteSVM 0.18.6 comparison resolved 365 lockfile entries and zero vulnerabilities, but five denied unmaintained warnings (ansi_term, bincode, derivative, libsecp256k1, paste). It also does not offer the same concurrent bank-client test, so it was not selected as a substitute.

The upstream ZK SDK has a narrowly scoped Wincode migration ([commit be683a465b6cd97b4984a2eb5e08b717a09b3678](https://github.com/solana-program/zk-elgamal-proof/commit/be683a465b6cd97b4984a2eb5e08b717a09b3678)), not included in the current 8.1.0 release. Do not blindly vendor cryptographic changes or relabel Bincode just to quiet the scanner. The remaining advisories require compatible upstream dependency revisions or narrowly reviewed backports with distinct regression evidence. The latest published genesis-config still requires memmap2 0.5.10. An approved independent dependency review is required before any fork becomes part of the security boundary.

## Head: release decision

- Production replacement contract: verified candidate, unchanged from the previous green run.
- Modern runtime replacement: implementation and local behavior validated, not yet promoted. GitHub's full modern-runtime gate is prepared, but it is deliberately not rerun on research pushes while the known strict audit failure remains. A future integration pull request must run it without exceptions.
- Remaining: resolve the six transitive runtime findings, rerun the strict gate, independently review the proposed release plus deployment configuration. No merge to main or launch. Build 005 stays locked.

No funds, tokens, or production services were touched.
