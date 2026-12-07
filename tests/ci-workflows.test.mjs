import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const root = new URL('../', import.meta.url);
const read = path => readFileSync(new URL(path, root), 'utf8');
const validation = read('.github/workflows/validation.yml');
const audit = read('.github/workflows/dependency-audit.yml');
const guard = 'git diff --exit-code HEAD -- package.json package-lock.json src-tauri/Cargo.toml src-tauri/Cargo.lock';

test('CI uses read-only official pinned Actions and no release or dependency update steps', () => {
  const approved = new Map([
    ['actions/checkout', '3d3c42e5aac5ba805825da76410c181273ba90b1'],
    ['actions/setup-node', '8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce'],
    ['actions/setup-python', '6d4fd22b20465ccc0f7354476588e8df7c9ca0e0'],
  ]);
  for (const workflow of [validation, audit]) {
    assert.match(workflow, /^permissions:\n  contents: read$/m);
    assert.match(workflow, /^  pull_request:$/m);
    assert.match(workflow, /^  workflow_dispatch:$/m);
    assert.match(workflow, /timeout-minutes: \d+/);
    assert.doesNotMatch(workflow, /pull_request_target|write-all|:\s+write\b|continue-on-error|cargo update|npm audit fix|--fix-format|tauri build|gh release|secrets\./);
    const uses = [...workflow.matchAll(/^\s+uses: (\S+)@(\S+)/gm)];
    assert.ok(uses.length > 0);
    for (const [, action, sha] of uses) assert.equal(sha, approved.get(action), action);
    const checkouts = uses.filter(m => m[1] === 'actions/checkout').length;
    assert.equal(workflow.match(/persist-credentials: false/g)?.length, checkouts);
    assert.equal(workflow.split(guard).length - 1, checkouts);
    assert.equal(workflow.match(/if: always\(\)/g)?.length, checkouts);
  }
});

test('validation and audits preserve the local checks and run independently', () => {
  assert.match(validation, /os: \[ubuntu-24\.04, windows-2025, macos-15\]/);
  assert.match(validation, /fail-fast: false/);
  assert.match(validation, /npm ci --ignore-scripts --no-audit --no-fund/);
  assert.match(validation, /bash scripts\/validate\.sh --no-run/);
  assert.match(validation, /python3 -m unittest discover -s tests -p 'test_\*\.py'/);
  assert.match(validation, /python3 scripts\/dependency_inventory\.py --summary/);
  assert.match(validation, /node-version: '22\.16\.0'/);
  assert.match(validation, /ARKHMD_CI_RUST_TOOLCHAIN: \$\{\{ vars\.ARKHMD_CI_RUST_TOOLCHAIN \}\}/);
  assert.match(audit, /^  rustsec:\n/m);
  assert.match(audit, /^  npm:\n/m);
  assert.doesNotMatch(audit, /\bneeds:|--ignore\b|--fix\b/);
  assert.match(audit, /cargo install cargo-audit --version '=0\.23\.0' --locked/);
  assert.match(audit, /cargo audit --file src-tauri\/Cargo.lock/);
  assert.match(audit, /npm run audit:npm/);
  assert.match(audit, /cron: '23 7 \* \* 1'/);
  const local = read('scripts/validate.sh');
  for (const cmd of ['cargo check', 'cargo test', 'cargo clippy']) {
    assert.ok(local.split('\n').some(line => line.includes(cmd) && line.includes('--locked') && line.includes('--features custom-protocol')), cmd);
  }
  for (const path of ['README.md', 'README.pt-BR.md', 'CONTRIBUTING.md']) assert.match(read(path), /\]\(docs\/CI\.md\)/);
});
