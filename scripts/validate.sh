#!/usr/bin/env bash
# ArkhMD development validation; run with Bash on a configured desktop host.
set -euo pipefail

usage() {
    cat <<'HELP'
Uso: bash scripts/validate.sh [--no-run] [--fix-format]
  (sem opções)   Valida e, se tudo passar, abre o ArkhMD em debug local.
  --no-run       Executa as verificações sem abrir a janela.
  --fix-format   Aplica rustfmt antes de conferir a formatação.
  -h, --help     Mostra esta ajuda.
Não instala dependências, não atualiza lockfiles e não altera drivers.
HELP
}

launch=1
fix_format=0
for arg in "$@"; do
    case "$arg" in
        --no-run) launch=0 ;;
        --fix-format) fix_format=1 ;;
        -h|--help) usage; exit 0 ;;
        *) printf 'Opção inválida: %s\n' "$arg" >&2; usage >&2; exit 2 ;;
    esac
done

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
cd -- "$root"
manifest=src-tauri/Cargo.toml
step='Pré-requisitos'
fail() { printf 'ERRO: %s\n' "$*" >&2; exit 1; }
run() {
    step=$1
    shift
    printf '\n==> %s\n' "$step"
    printf '    '; printf '%q ' "$@"; printf '\n'
    local rc=0
    "$@" || rc=$?
    if (( rc != 0 )); then
        printf 'FALHOU: %s (código %s). Próximas etapas não executadas.\n' "$step" "$rc" >&2
        return "$rc"
    fi
    printf 'OK: %s\n' "$step"
}

for file in package.json package-lock.json "$manifest" src-tauri/Cargo.lock; do
    [[ -s "$file" ]] || fail "Arquivo obrigatório ausente ou vazio: $file. Preserve os lockfiles reais."
done
for tool in node npm rustc cargo rustfmt; do
    command -v "$tool" >/dev/null 2>&1 || fail "Ferramenta ausente: $tool. Configure o ambiente antes de validar."
done

printf 'ArkhMD — validação de desenvolvimento\nRaiz: %s\n' "$root"
if ! node --input-type=commonjs <<'NODE'
const fs = require('node:fs');
const read = path => JSON.parse(fs.readFileSync(path, 'utf8'));
try {
  const project = read('package.json');
  const lock = read('package-lock.json');
  if (project.name !== 'arkhmd' || lock.name !== 'arkhmd') throw Error('Projeto não é ArkhMD.');
  for (const name of ['typescript', '@tauri-apps/api']) {
    const expected = lock.packages?.[`node_modules/${name}`]?.version;
    const declared = project.dependencies?.[name] ?? project.devDependencies?.[name];
    const installed = read(`node_modules/${name}/package.json`).version;
    if (!expected || expected !== declared || installed !== expected) {
      throw Error(`${name}: declarado=${declared}, lock=${expected}, instalado=${installed}`);
    }
    console.log(`${name}: ${installed}`);
  }
  if (!fs.existsSync('node_modules/typescript/bin/tsc')) throw Error('Compilador TypeScript local ausente.');
  if (!fs.existsSync('node_modules/@tauri-apps/api/core.js')) throw Error('API Tauri local incompleta.');
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
NODE
then
    fail 'Dependências frontend ausentes ou divergentes. Revise os manifests/lockfiles; use npm ci quando apropriado.'
fi

run 'Versão Node.js' node --version
run 'Versão npm' npm --version
run 'Versão Rust' rustc --version
run 'Versão Cargo' cargo --version
run 'Versão rustfmt' rustfmt --version
run 'Versão Clippy' cargo clippy --version

if (( fix_format )); then
    run 'Aplicar formatação Rust (solicitado)' cargo fmt --manifest-path "$manifest" --all
fi
run 'Conferir formatação Rust' cargo fmt --manifest-path "$manifest" --all -- --check
run 'TypeScript: checagem de tipos' npm run check
# Build before the tests and Cargo: tests consume dist and custom-protocol embeds it.
run 'Build do frontend' npm run build
[[ -s dist/index.html && -s dist/viewer.html ]] || fail 'Build não gerou os arquivos HTML esperados em dist/.'
run 'Testes frontend' npm test
run 'Cargo check' cargo check --manifest-path "$manifest" --locked --all-targets --features custom-protocol
run 'Testes Rust' cargo test --manifest-path "$manifest" --locked --features custom-protocol
run 'Clippy (warnings como erros)' cargo clippy --manifest-path "$manifest" --locked --all-targets --features custom-protocol -- -D warnings

printf '\nTodas as verificações automatizadas passaram.\n'
printf 'A homologação visual, drag and drop e estabilidade da janela continuam manuais.\n'
if (( launch )); then
    # The validated frontend is already built; reuse it rather than rebuilding.
    run 'Abrir ArkhMD (debug local; teste manual)' cargo run --manifest-path "$manifest" --locked --features custom-protocol
else
    printf 'Janela não iniciada (--no-run).\n'
fi
