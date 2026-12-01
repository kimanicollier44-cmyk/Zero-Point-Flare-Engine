#!/usr/bin/env bash
set -euo pipefail

mkdir -p zero-point-flare-engine/{contracts,src/{six,google_flow},flows,libs}
cd zero-point-flare-engine

git init
git submodule add https://github.com/kimanicollier44-cmyk/SIx.git libs/SIx || true

cat << 'EOF' > .env.example
MONAD_RPC_URL=https://rpc-mainnet.monadinfra.com
MONAD_CHAIN_ID=143
ZERO_POINT_ANCHOR_ADDRESS=0x0000000000000000000000000000000000000000
PRIVATE_KEY=0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80
GOOGLE_FLOW_WEBHOOK_URL=https://script.google.com/macros/s/YOUR_FLOW_ID/exec
FLARE_ENTROPY_THRESHOLD=0.85
POLL_INTERVAL_MS=300
EOF

cp .env.example .env
echo "Repo scaffolded. Populate .env and run: cargo run --release"
