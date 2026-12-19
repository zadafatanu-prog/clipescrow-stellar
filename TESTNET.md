# ClipEscrow testnet plan

Status: deployed on testnet 19 Dec 2026, three demo campaigns
completed. No mainnet. Submit needs Dzaki approval.
Contract: CCFEJ4XLNUL6ATH5XDTWLZTSAS6NGTA4N7WEFUQ7FTOSSV26ZGUP2C4W
Release tx campaign 1: 1dbb2ffc38b9610b81cc48255cc80335c05cc857f93fe2d30bc0d3409336e6e9
Release tx campaign 2: 5620dd90013760c48c8a1389d4f15e0d8c6eabf192454d5aac0bf9e0d264cc11
Refund tx campaign 3: 14fcd1749420004c14a881ea0d760d8a32951e705b16adc9886e1a88e2fd1d13

## Prerequisites

- Stellar CLI installed (`stellar --version`).
- Rust wasm target for contract build. Stellar CLI build handles the
  target used by the installed SDK version; verify with
  `stellar contract build --help` on the build machine.
- Three testnet identities, funded by Friendbot, keys never in chat
  or repo: brand, creator, verifier.

## Steps

1. Identities:
   `stellar keys generate brand --network testnet --fund`
   Same for `creator` and `verifier`.
2. Build:
   `stellar contract build`
   Wasm lands under `target/wasm32v1-none/release/` or
   `target/wasm32-unknown-unknown/release/` depending on CLI version.
   Confirm the exact path from build output, do not guess.
3. Deploy:
   `stellar contract deploy --wasm <path> --source brand --network testnet`
   Record contract ID in README.
4. Native XLM token contract ID on testnet: resolve live with
   `stellar contract id asset --asset native --network testnet`.
   Do not hardcode from memory; testnet resets change IDs.
5. Brief hash:
   `python3 scripts/verify_brief.py --demo`
   Use printed `brief_hash` for the demo brief, or hash a real brief
   JSON the same way.
6. Campaign 1, pass case: brand `create_campaign` amount
   10000000 stroops (1 XLM), deadline now plus 3600. Creator
   `submit` clip URL and `caption_hash`. Verifier `verify` passed
   true with `evidence_hash`. Record release tx hash, check creator
   balance moved.
7. Campaign 2, fail then resubmit: caption missing required line,
   verifier fail, creator resubmits fixed caption, verifier pass.
   Record both tx hashes.
8. Campaign 3, expiry: deadline now plus 120, wait, anyone calls
   `refund_expired`. Record refund tx hash, brand balance restored.
9. Paste contract ID and three tx hashes into README, screenshot the
   three outcomes for the DoraHacks submission, record demo video
   under five minutes: problem, brief, submit, verify, release.

## Risks and checks

- SDK and CLI version drift: pin `soroban-sdk` in Cargo.toml, record
  CLI version used for deploy in README.
- Testnet reset can wipe the contract before judging. Redeploy and
  refresh IDs close to submission, keep this plan scriptable.
- Verifier honesty: named verifier trust model stated in README,
  never claim platform fetching that is not built.
