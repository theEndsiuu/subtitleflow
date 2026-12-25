#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"

for c in git cargo ffmpeg curl; do
    command -v "$c" >/dev/null || { echo "Avval o‘rnating: $c"; exit 1; }
done

if [ ! -f ../tinyasr-engine/Cargo.toml ]; then
    git init -q ../tinyasr-engine
    (
        cd ../tinyasr-engine
        git remote add origin https://github.com/start-life/tinyasr 2>/dev/null || true
        git config remote.origin.promisor true
        git config remote.origin.partialclonefilter blob:none
        git sparse-checkout set --no-cone '/*' '!/models/' '!/checkpoints/'
        git fetch --depth 1 --filter=blob:none origin 27a9038d667b49350b529dfcadb45c210f98be75
        git checkout -q FETCH_HEAD
    )
fi

if [ ! -f ../tinyasr-cli/Cargo.toml ]; then
    git clone https://github.com/start-life/tinyasr-cli.git ../tinyasr-cli
    git -C ../tinyasr-cli checkout -q 05b15c79d4d9e4a8e9802ae4af145cb8b3159087
fi
sed -i '' 's|^tinyasr = .*|tinyasr = { path = "../tinyasr-engine" }|' ../tinyasr-cli/Cargo.toml
cargo build --release --manifest-path ../tinyasr-cli/Cargo.toml

if [ ! -f uz.tzf ]; then
    curl -L --fail -o uz.tzf.gz https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/uz.tzf.gz
    gzip -df uz.tzf.gz
fi

cargo build --release
echo "Tayyor!"
