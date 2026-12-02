#!/usr/bin/env bash
set -euo pipefail
mkdir -p .vscode/generated .qa-runtime/data .qa-runtime/config .qa-runtime/cache
exec > >(tee .vscode/generated/prepare.log) 2>&1
python3 - <<'PY'
import os,pathlib,json
keys=['PATH','LD_LIBRARY_PATH','RUST_SRC_PATH','GIO_EXTRA_MODULES','XDG_DATA_DIRS']
p=pathlib.Path('.vscode/generated/debug.env')
p.write_text(''.join(k+'='+json.dumps(os.environ[k])+'\n' for k in keys if k in os.environ))
PY
pnpm install --frozen-lockfile
pnpm --dir apps/app-frontend build
export TAURI_CONFIG="$(python3 - <<'CONFIG'
import json
c=json.load(open('apps/app/tauri.conf.json'))['app']['security']['csp']
print(json.dumps({'app':{'security':{'csp':c.replace("script-src 'self'", "script-src 'self' 'unsafe-eval'")}}}))
CONFIG
)"
cargo rustc --locked -p urod-launcher --bin urod-launcher -- -C debuginfo=2 -C strip=none
