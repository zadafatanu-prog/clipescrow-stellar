#!/bin/bash
set -u
export PATH=$HOME/.local/bin:$PATH no_proxy=localhost,127.0.0.1 NO_PROXY=localhost,127.0.0.1
CID=CCFEJ4XLNUL6ATH5XDTWLZTSAS6NGTA4N7WEFUQ7FTOSSV26ZGUP2C4W
TOKEN=CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
BRAND=$(stellar keys public-key clip-brand)
CREATOR=$(stellar keys public-key clip-creator)
VERIFIER=$(stellar keys public-key clip-verifier)
BRIEF=f1332d20ce94bcedc913d352a7a172b007b60f32f1dcec2c57518c818939700e
CAP_PASS=c40dd93c9d18e968b6f81b4b20e3028b08fd79bbd3a7959f7e60854cd256527f
EV_PASS=bb1a922240e72f3ca444db683e0f7b4eb1cb43f0ee69c5b4d7d5eb9523d661ed
CAP_FAIL=d61f631f0ce79490513d87be73c882db20cd128859c2fd37e696c17ae9233b1b
EV_FAIL=29535d67f8359ffaef597308e874dfcc2a36464194bd1515bb55abe30dfc5fad
NOW=$(date +%s)
inv(){ echo "== $1"; local src=$2; shift 2; stellar contract invoke --contract-id $CID --source "$src" --network clip-testnet -- "$@" 2>&1; echo "exit:$?"; }
# Campaign 1 pass
inv create1 clip-brand create_campaign --id 1 --brand $BRAND --creator $CREATOR --verifier $VERIFIER --token $TOKEN --amount 10000000 --brief_hash $BRIEF --deadline $((NOW+86400))
inv submit1 clip-creator submit --id 1 --creator $CREATOR --clip_url https://example.com/clip-pass --caption_hash $CAP_PASS
inv verify1 clip-verifier verify --id 1 --verifier $VERIFIER --passed true --evidence_hash $EV_PASS
inv get1 clip-brand get_campaign --id 1
# Campaign 2 fail resubmit pass
inv create2 clip-brand create_campaign --id 2 --brand $BRAND --creator $CREATOR --verifier $VERIFIER --token $TOKEN --amount 10000000 --brief_hash $BRIEF --deadline $((NOW+86400))
inv submit2 clip-creator submit --id 2 --creator $CREATOR --clip_url https://example.com/clip-fail --caption_hash $CAP_FAIL
inv verify2fail clip-verifier verify --id 2 --verifier $VERIFIER --passed false --evidence_hash $EV_FAIL
inv resubmit2 clip-creator submit --id 2 --creator $CREATOR --clip_url https://example.com/clip-fixed --caption_hash $CAP_PASS
inv verify2pass clip-verifier verify --id 2 --verifier $VERIFIER --passed true --evidence_hash $EV_PASS
inv get2 clip-brand get_campaign --id 2
# Campaign 3 expire refund, deadline +90s
NOW=$(date +%s)
inv create3 clip-brand create_campaign --id 3 --brand $BRAND --creator $CREATOR --verifier $VERIFIER --token $TOKEN --amount 10000000 --brief_hash $BRIEF --deadline $((NOW+90))
echo "waiting 100s for expiry"; sleep 100
inv refund3 clip-verifier refund_expired --id 3
inv get3 clip-brand get_campaign --id 3
