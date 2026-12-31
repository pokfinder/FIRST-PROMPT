# Clean-room candidate: Build 004 remediation

This is an isolated candidate, not an approved release or deployment. The previous implementation, full legacy security gate, and website are preserved. The legacy workflow remains available by workflow dispatch and on pull requests, and still runs on all other branches. This dedicated branch's push workflow is a candidate gate, not a substitute for release approval.

## Why change architecture

Run 53024701195 passed six of eight checks, including reproducible SBF and runtime parity; both dependency audits failed. Instead of repeatedly changing the old SDK graph, the candidate uses Pinocchio 0.9.3 and pinocchio-system 0.4.0. A checked-in lockfile identifies all six external packages. No advisory exclusions or warning suppression are permitted. Local locked cargo check, Clippy with -D warnings, and cargo-audit 0.23.0 with --deny warnings passed on 2026-12-31. The candidate SBF has not yet been verified.

## Compatibility

Retain instruction bytes 0/1, account order, canonical distribution and wallet receipt PDAs, opening timestamp, 2027 cap, state and receipt serialization, custom claim error codes, signed system CPI, and rent top-up for prefunded accounts. The candidate uses explicit fallible PDA derivation. The proof model is unchanged.

The legacy runtime harness is isolated from the candidate production dependency graph. Its lockfile is reconstructed from successful lock job 164186200035 (run 53024701195) and verified against that job's SHA-256. Using it only demonstrates compatibility; it does not cleanse the legacy graph or qualify it as a secure long-term test dependency.

## Promotion gates

1. Locked local compile, format, lint and strict production dependency audit.
2. Twice-clean SBF builds from the identical checked-in lock, byte-for-byte comparison.
3. Existing runtime tests and all 24 Lean vectors executed against the candidate SBF, including cap, duplicate, prefunding and atomic rollback.
4. Independent runtime/security review, including initialization and malformed/unauthorized account cases not fully covered by baseline tests.
5. Replace or remediate the legacy runtime harness and pass its strict full dependency audit. A preliminary LiteSVM 0.18.6 lock still contains bincode 1.3.3, so it has not been adopted.
6. Only after all release gates pass can Build 005 be considered. No deployment or main branch change is authorized by this candidate.

This branch's gate cannot certify the full protocol release. No automatic merge or deployment.
