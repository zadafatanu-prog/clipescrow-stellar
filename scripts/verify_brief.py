#!/usr/bin/env python3
"""Deterministic ClipEscrow brief verifier.

Checks a submitted caption against the campaign brief exactly the way a
clipping campaign manager would, and prints the hashes the Soroban
contract expects:

  brief_hash    SHA-256 of canonical brief JSON
  caption_hash  SHA-256 of exact caption text
  evidence_hash SHA-256 of canonical check transcript JSON

Usage:
  python3 scripts/verify_brief.py brief.json caption.txt
  python3 scripts/verify_brief.py --demo

Exit code 0 = pass, 1 = fail. No network, no platform API. Honest scope:
this verifies the caption text handed to it. Fetching the live post is a
roadmap attestation step, labelled as such in the README.
"""
import hashlib
import json
import sys


def sha256_hex(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def canonical(obj) -> str:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def verify(brief: dict, caption: str) -> dict:
    checks = []
    required_line = brief.get("required_caption_line", "")
    hashtag = brief.get("hashtag", "")
    asset_tag = brief.get("asset_tag", "")

    checks.append({
        "check": "required_caption_line_present",
        "pass": bool(required_line) and required_line in caption,
        "expected": required_line,
    })
    checks.append({
        "check": "hashtag_present",
        "pass": bool(hashtag) and hashtag in caption,
        "expected": hashtag,
    })
    if asset_tag:
        checks.append({
            "check": "asset_tag_present",
            "pass": asset_tag in caption,
            "expected": asset_tag,
        })
    passed = all(c["pass"] for c in checks)
    transcript = {"brief": brief, "caption": caption, "checks": checks, "passed": passed}
    return {
        "passed": passed,
        "checks": checks,
        "brief_hash": sha256_hex(canonical(brief)),
        "caption_hash": sha256_hex(caption),
        "evidence_hash": sha256_hex(canonical(transcript)),
    }


DEMO_BRIEF = {
    "campaign": "Girlies Cup clips",
    "required_caption_line": "Modo Rips",
    "hashtag": "#GirliesCup",
    "asset_tag": "",
}
DEMO_PASS = "Modo Rips this round #GirliesCup"
DEMO_FAIL = "great clip everyone #GirliesCup"


def main() -> int:
    if len(sys.argv) == 2 and sys.argv[1] == "--demo":
        for label, caption in [("PASS case", DEMO_PASS), ("FAIL case", DEMO_FAIL)]:
            result = verify(DEMO_BRIEF, caption)
            print(label, json.dumps(result, indent=2))
        return 0
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    with open(sys.argv[1], encoding="utf-8") as f:
        brief = json.load(f)
    with open(sys.argv[2], encoding="utf-8") as f:
        caption = f.read().strip()
    result = verify(brief, caption)
    print(json.dumps(result, indent=2))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
