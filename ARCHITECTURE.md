# Genesis 001
Serve index.html with a static HTTP server. Market polling uses DexScreener, no synthetic data. Wallet connection is read-only. Planning is a local template, race is a sequential simulation. No live claims.
## Protocol
Singleton distribution PDA, immutable cap 2027, opening 2027-01-01 05:00 UTC, signer-bound receipt PDA, atomic increment and receipt creation. No close or transfer instruction. Audit and reproducible build before freezing upgrade authority. One wallet is not one human.
## AI
Nonce-based wallet authentication, finalized receipt verification, atomic quota reservation, idempotency, provider output caps, reconciliation and global spend limit. Keep keys server-side and prompts off-chain. Time capsule opt-in only.
## Verification
Verification.lean contains experimental model lemmas, not compiled or linked to deployed code. Review and pin upstream percolator-lean and lean-svm; establish refinement relation; compile proofs; implement program; run local validator concurrency tests; deploy devnet and publish receipts; audit before production.
## Costs
4.108729 million output tokens. Illustrative $15/M output and $3/M input with 1000 input tokens per pass gives $67.71 before fees, rent, retries and hosting. No funds committed.
## Missing
Candlesticks, holder count, transaction stream, livestream, actual AI, devnet program, verified proofs and permanent chart marker. Existing website untouched.
