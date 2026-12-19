# ClipEscrow

Brief-gated creator campaign escrow on Stellar.

A brand locks payment in a Soroban escrow with the campaign brief committed
on-chain as a hash: required caption line, hashtag, asset tag, deadline.
A creator submits a clip URL and the hash of the exact caption posted.
A named verifier runs deterministic brief checks and records pass or fail
with an evidence hash. Pass releases payment to the creator. Fail allows
resubmission before the deadline. Expiry refunds the brand.

Built for Stellar Hacks: Full Orbit. Testnet only. No mainnet funds.

## Why this exists

Clipping campaigns reject work for one missed caption line or hashtag,
and payout decisions are opaque. ClipEscrow makes the brief, the
submission, the check transcript, and the money movement all commit to
the same public record. Brand and creator can both verify what happened.

## What is real, what is roadmap

Real in this repo:
- Soroban contract `contracts/clip_escrow` with campaign funding,
  submission, verifier release or reject, resubmission, expiry refund.
- Funds move exactly once per campaign, enforced by status transitions
  and covered by tests.
- Deterministic verifier `scripts/verify_brief.py` producing the exact
  brief, caption, and evidence hashes the contract stores.

Roadmap, not claimed as built:
- Fetching the live TikTok post automatically. Today the verifier
  checks caption text handed to it.
- Threshold or multi-verifier release.
- Mainnet deployment and real campaign onboarding.

Trust model: the verifier is a named address chosen by the brand at
campaign creation. The contract enforces who may release, single
payout, deadlines, and hash-committed evidence. It does not fetch
social platforms itself.

## Run it

Prerequisites: Rust stable, Stellar CLI for testnet steps.

```bash
# Contract tests: pass release, fail then resubmit, expiry refund,
# authorization boundaries, invalid inputs.
cargo test

# Verifier demo: one PASS caption, one FAIL caption missing the
# required line, with all three hashes printed.
python3 scripts/verify_brief.py --demo

# Verifier on your own brief and caption:
python3 scripts/verify_brief.py scripts/brief.example.json caption.txt
```

## Testnet demo, completed

Full steps in `TESTNET.md`. Short version:

1. Create and fund three testnet identities: brand, creator, verifier.
2. Build and deploy the contract to testnet, record the contract ID.
3. Brand creates campaign 1 locking testnet XLM through the native
   Stellar Asset Contract, brief hash from `verify_brief.py`.
4. Creator submits clip URL and caption hash.
5. Verifier runs the checks and calls `verify` pass. Record the
   release transaction hash here.
6. Repeat campaign 2 with a failing caption, then resubmit and pass.
7. Campaign 3 with a short deadline, let it expire, refund the brand.

Deployed on Stellar testnet 19 Dec 2026 with Stellar CLI 30.1.0,
soroban-sdk 30.0.0. Three demo campaigns of 1 XLM each completed:

- Contract ID: `CCFEJ4XLNUL6ATH5XDTWLZTSAS6NGTA4N7WEFUQ7FTOSSV26ZGUP2C4W`
  https://lab.stellar.org/r/testnet/contract/CCFEJ4XLNUL6ATH5XDTWLZTSAS6NGTA4N7WEFUQ7FTOSSV26ZGUP2C4W
- Deploy tx: `ccc060433ed18ac39b78210923e53b0e0cb6b327a0ad19c269b6c30e3bffb223`
- Campaign 1 pass release tx: `1dbb2ffc38b9610b81cc48255cc80335c05cc857f93fe2d30bc0d3409336e6e9`
  Final status Released, submissions 1.
- Campaign 2 fail tx: `cb2b554dd1e949bf1cda3f630685004b8710a206a6e6395d84865b93df4079c4`,
  resubmit then pass release tx: `5620dd90013760c48c8a1389d4f15e0d8c6eabf192454d5aac0bf9e0d264cc11`
  Final status Released, submissions 2.
- Campaign 3 expiry refund tx: `14fcd1749420004c14a881ea0d760d8a32951e705b16adc9886e1a88e2fd1d13`
  Final status Refunded.

Explorer: https://stellar.expert/explorer/testnet/tx/<tx-hash>
Full demo script: `demo.sh`, log: `demo.log`.

## Contract interface

- `create_campaign(id, brand, creator, verifier, token, amount, brief_hash, deadline)`
  Brand authorizes, token moves brand to contract, status `Funded`.
- `submit(id, creator, clip_url, caption_hash)`
  Named creator only, before deadline, from `Funded` or `Rejected`.
- `verify(id, verifier, passed, evidence_hash)`
  Named verifier only. Pass releases to creator, status `Released`.
  Fail sets `Rejected`, resubmission allowed.
- `refund_expired(id)`
  Anyone, after deadline, funds return to brand, status `Refunded`.
- `get_campaign(id)`, `get_clip_url(id)` read state.

Events: `created`, `submit`, `released`, `rejected`, `refunded`.

## Judging map

- Working product: contract plus verifier plus three demo cases
  pass, fail-resubmit, expire-refund, with testnet tx hashes.
- Innovation: brief-gated payout release for creator campaigns,
  not another agent spending-cap escrow.
- Market fit: built from real clipping campaign rejection pain,
  missed caption line and hashtag, opaque payout.
- Code quality: small single contract, status machine, tests for
  money movement and authorization, honest roadmap labels.

## License

MIT. Add `LICENSE` before public repo push.
