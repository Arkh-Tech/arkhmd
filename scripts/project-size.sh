#!/usr/bin/env bash
# Read-only disk usage report, for the default local Cargo target directory.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
cd -- "$root"
printf 'ArkhMD — espaço em disco (diretório local)\n'
du -sh -- .
for path in .git node_modules dist src-tauri/target src-tauri/target/debug src-tauri/target/release src-tauri/target/release/arkhmd; do
    if [[ -e "$path" || -L "$path" ]]; then
        du -sh -- "$path"
    else
        printf 'ausente\t%s\n' "$path"
    fi
done
printf 'Os subtotais se sobrepõem; não somar. Targets externos/configurados não são medidos.\n'
