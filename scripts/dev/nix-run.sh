#!/usr/bin/env bash
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"
printf -v command '%q ' "$@"
exec "$root/../Skills and Readme/tools/enter.sh" --run "exec $command"
