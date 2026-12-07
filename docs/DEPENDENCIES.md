# ArkhMD — Inventário e auditoria de dependências (09.1–09.1.1 / V58)

Data da revisão: 2026-12-07. Produto 0.1.0, não publicado. A seção vigente 09.1.1 registra os resultados da auditoria local e a resolução entregue pelo responsável. As seções de V56/V57 abaixo são históricas, não constituem a lista atual de pins. Esta revisão documental não altera os lockfiles recebidos.

## Resultado vigente — 09.1.1 (V58)

O responsável executou a auditoria em Arch Linux. O relatório inicial RustSec (1627 avisos carregados, 495 registros examinados) identificou cinco vulnerabilidades; a captura posterior apresenta apenas cinco avisos de manutenção e nenhuma vulnerabilidade reportada. `npm audit` reportou zero vulnerabilidades antes e depois. Os resultados referem-se às bases consultadas em 2026-12-07; não certificam segurança, alcance das vulnerabilidades ou bibliotecas do SO.

| Pacote | V57 | V58 (lock real) | Avisos anteriores ausentes na nova auditoria |
|---|---|---|---|
| ammonia | 4.2.4 | 4.2.5 | [RUSTSEC-2026-0533](https://rustsec.org/advisories/RUSTSEC-2026-0533) |
| pulldown-cmark | 0.13.4 | 0.13.6 | [RUSTSEC-2026-0414](https://rustsec.org/advisories/RUSTSEC-2026-0414), [RUSTSEC-2026-0433](https://rustsec.org/advisories/RUSTSEC-2026-0433) |
| serde_json (transitiva) | 1.0.154 | 1.0.157 | [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649) (validação RawValue), [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) (stack overflow) |

A comparação estrutural com o Cargo.lock original confirma exatamente três mudanças de versão e uma mudança de referência de dependência sem alteração de versão/checksum de `cssparser-macros 0.7.1`: `syn 3.0.10` → `syn 2.0.119`. Ambas as versões de syn continuam presentes no lock. Não há evidência suficiente para determinar a causa da mudança de referência; a resolução é a exportada pelo responsável, não regenerada neste ambiente. As outras atualizações do `cargo update` geral não permaneceram como versões no lock vigente. O manifesto alterou somente os dois pins diretos. O backup de Cargo.lock presente no ZIP não integra o inventário; guardar fora do repositório e excluir das próximas exportações.

- Cargo.lock vigente SHA-256: `bb2396730c9f1537ccc3658e8ec3294a86ee4a58926748ee16d5a0639aa8972c`.
- package-lock.json SHA-256: `2d157ca8d5b516e55c125d086c0ffd1f55c439c371ec9703f2b8b1b3dc300a55` (inalterado).
- 495 registros Rust, 494 externos, 459 nomes externos distintos, 9 dependências diretas; 2 npm. Demais pins continuam iguais à tabela histórica.

| Aviso de manutenção remanescente | Versão | Decisão proposta |
|---|---|---|
| [RUSTSEC-2025-0141](https://rustsec.org/advisories/RUSTSEC-2025-0141) bincode | 1.3.3 | acompanhar Syntect |
| [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543) chrono | 0.4.45 | acompanhar serde_with e cadeia dependente |
| [RUSTSEC-2026-0371](https://rustsec.org/advisories/RUSTSEC-2026-0371) zbus_names | 4.3.5 | acompanhar zbus |
| [RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370) zvariant | 5.15.1 | acompanhar zbus |
| [RUSTSEC-2026-0372](https://rustsec.org/advisories/RUSTSEC-2026-0372) zvariant_derive | 5.15.1 | acompanhar zvariant/zbus |

Não há atualização corretiva indicada no relatório para esses avisos. Manter visíveis, não criar ignores automáticos; reavaliar antes da distribuição. A revisão não executou novamente os scanners (evidência é do responsável); não possui versão da base/commit nem relatório JSON posterior.

### Validação pós-atualização necessária

Nesta base: inventário offline, TypeScript global 5.8.3 e 108 testes Node/21 Python aprovados. Ainda não há confirmação dos testes Rust integrais, Clippy, benchmark, stress e release com os novos pins. Executar na raiz:

```bash
bash scripts/validate.sh --fix-format --no-run
cargo test --manifest-path src-tauri/Cargo.toml --locked --release \
  --features custom-protocol --lib document::performance::offline_render_baseline \
  -- --exact --ignored --nocapture --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --locked --release \
  --features custom-protocol --lib stress -- --ignored --nocapture --test-threads=1
npm run audit:rust
npm run audit:npm
npm run desktop:build
```

Conferir especialmente os testes de equivalência e tamanho de HTML do renderer, sanitização, imagens e fixtures de segurança. Se a saída legítima mudar com as versões corrigidas, investigar antes de atualizar os testes/expectativas. Não restaurar bibliotecas vulneráveis nem afrouxar as políticas apenas para passar nos testes. Comparar benchmarks com V50; registrar resultados, ambiente e lockfiles. Não declarar a homologação concluída somente pela auditoria.


## Inventário da base V56

- Cargo.lock: 495 registros incluindo o próprio ArkhMD; 494 externos, 459 nomes externos distintos, 9 dependências diretas (8 de runtime, incluindo uma condicional, e 1 de build). Todos os externos têm fonte registry crates.io. Contagem não equivale a crates compilados/incorporados em uma plataforma.
- package-lock.json: 2 registros externos, ambos diretos. `@tauri-apps/api` 2.13.0 (`Apache-2.0 OR MIT`) e TypeScript 5.8.3 (`Apache-2.0`, dev). Licenças declaradas no lockfile, não auditoria de arquivos de licença. Verificar ESM vendorizado no build e licenças transitivas/gramáticas na 09.2.
- SHA-256 Cargo.lock: `18510ed905e775bf19f3922bec1e87707eb50dd7ed21f8d0ef96189113f92f5c`.
- SHA-256 package-lock.json: `2d157ca8d5b516e55c125d086c0ffd1f55c439c371ec9703f2b8b1b3dc300a55`.

| Crate | Pin exato | Papel |
|---|---|---|
| tauri | 2.13.0 | desktop |
| tauri-build | 2.8.0 | build |
| pulldown-cmark | 0.13.4 | Markdown |
| ammonia | 4.2.4 | sanitização |
| syntect | 5.3.0 | realce |
| tauri-plugin-dialog | 2.9.0 | diálogo |
| tauri-plugin-opener | 2.7.3 | links |
| tauri-plugin-http | 2.10.0 | HTTP Rust |
| tauri-plugin-single-instance | 2.5.4 | instância única Linux/Windows/macOS |

## Triagem pública direcionada anterior às correções (V57, 2026-12-07)

Os avisos abaixo foram consultados individualmente; não representam todos os avisos da base RustSec. Uma versão afetada não implica que o caminho vulnerável seja alcançável no ArkhMD. Não criar exceções automáticas ou ignorar alertas na configuração do auditor.

| Aviso oficial | Versão no lockfile | Triagem / encaminhamento |
|---|---|---|
| [RUSTSEC-2026-0533](https://rustsec.org/advisories/RUSTSEC-2026-0533) | ammonia 4.2.4 | mXSS em certas allowlists SVG/MathML; correção na série atual >=4.2.5. A allowlist em `renderer/security.rs` exclui as tags necessárias descritas no aviso, e svg/math estão em clean_content_tags. Exposição reduzida pelo código e iframe sem scripts, não comprovada nativamente. Priorizar atualização autorizada e regressões. |
| [RUSTSEC-2026-0373](https://rustsec.org/advisories/RUSTSEC-2026-0373) | ammonia 4.2.4 | Corrigido nesta versão segundo o intervalo publicado. O filtro local de CSS também não admite funções/URLs. |
| [RUSTSEC-2026-0414](https://rustsec.org/advisories/RUSTSEC-2026-0414), [RUSTSEC-2026-0433](https://rustsec.org/advisories/RUSTSEC-2026-0433) | pulldown-cmark 0.13.4 | DoS dependente de ENABLE_WIKILINKS; correções >=0.13.5 e >=0.13.6, respectivamente. `renderer/mod.rs` e `drop_file.rs` usam quatro flags explícitas, sem ENABLE_WIKILINKS ou Options::all(). Caminho descrito não habilitado. Avaliar atualização autorizada antes da release. |
| [RUSTSEC-2025-0141](https://rustsec.org/advisories/RUSTSEC-2025-0141) | bincode 1.3.3 | INFO de manutenção encerrada, sem versão corrigida indicada; dependência de Syntect. Não equivale a vulnerabilidade explorável. Acompanhar upstream. |
| [RUSTSEC-2026-0371](https://rustsec.org/advisories/RUSTSEC-2026-0371), [RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370), [RUSTSEC-2026-0372](https://rustsec.org/advisories/RUSTSEC-2026-0372) | zbus_names 4.3.5; zvariant e zvariant_derive 5.15.1 | INFO: crates independentes incorporados ao zbus 6. Revisar cadeia e compatibilidade com Tauri/instância única; não forçar major transitiva. |

Na revisão V57, Cargo/cargo-audit estavam ausentes no ambiente de revisão e npm audit falhou por DNS (EAI_AGAIN). As auditorias locais posteriores estão registradas na seção V58 acima. Dependências do sistema (WebKitGTK, GTK, bibliotecas nativas, Node/Rust/CLI) não são integralmente auditadas pelos lockfiles.

## Procedimento reproduzível (Arch, raiz do projeto)

`python3` >= 3.11 (tomllib da biblioteca padrão). Inventário não usa rede, não instala bibliotecas, não compila e não resolve dependências. Confere pins diretos do projeto e gera JSON com hashes, versões, fontes, checksums e referências de dependências do Cargo.lock, além de licenças declaradas npm. Não é SBOM de binário, resolvedor de features nem scanner.

```bash
npm run deps:inventory -- --summary
python3 scripts/dependency_inventory.py > /tmp/arkhmd-inventory.json
cargo audit --version
npm --version
npm run audit:rust
npm run audit:npm
```

`cargo-audit` é ferramenta externa de desenvolvimento, não dependência do aplicativo; se ausente, solicitar autorização para instalação/versionamento separado. Não usar `cargo audit fix`, `cargo update`, `npm audit fix` ou `npm update`. A auditoria Rust lê o lockfile e consulta/atualiza sua base de avisos; npm envia metadados das dependências ao registry configurado. Rodar somente com consentimento e rede confiável, não transmitir documentos/preferências. Referências: https://github.com/rustsec/rustsec/tree/main/cargo-audit e https://docs.npmjs.com/cli/v10/commands/npm-audit/ .

Para guardar relatórios JSON completos (diretório privado novo, fora do repositório):

```bash
audit_dir=$(mktemp -d)
python3 scripts/dependency_inventory.py > "$audit_dir/inventory.json"
cargo audit --file src-tauri/Cargo.lock --json > "$audit_dir/rust.json"
echo "cargo audit exit=$?"
npm audit --package-lock-only --ignore-scripts --include=dev --json > "$audit_dir/npm.json"
echo "npm audit exit=$?"
printf '%s\n' "$audit_dir"
sha256sum src-tauri/Cargo.lock package-lock.json
```

Executar sem `set -e` para registrar os dois resultados; código não zero pode indicar achados ou falha de execução. Revisar JSON e stderr, data/versão da ferramenta e base de avisos. Relatório ausente, erro de rede ou erro de schema não é resultado limpo. Revisar antes de compartilhar, não versionar relatórios brutos automaticamente. Para confirmar caminhos/features no alvo Linux real:

```bash
cargo tree --manifest-path src-tauri/Cargo.toml --locked --target x86_64-unknown-linux-gnu -e normal,build --features custom-protocol
cargo tree --manifest-path src-tauri/Cargo.toml --locked --target x86_64-unknown-linux-gnu -i bincode@1.3.3 --features custom-protocol
cargo tree --manifest-path src-tauri/Cargo.toml --locked --target x86_64-unknown-linux-gnu -i zbus_names@4.3.5 --features custom-protocol
cargo tree --manifest-path src-tauri/Cargo.toml --locked --target x86_64-unknown-linux-gnu -e features -i pulldown-cmark --features custom-protocol
pacman -Q webkit2gtk-4.1 gtk3
```

Ajustar target ao host quando necessário. Repetir a análise para os alvos de distribuição. Separar vulnerabilidades, avisos de manutenção, yanked, unsound e dependências de build. Registrar decisão individual, alcance, mitigação, versão corrigida, testes e responsável; corrigir impeditivos antes da release. As três atualizações específicas registradas em V58 já foram realizadas pelo responsável; qualquer atualização adicional exige autorização. Homologação pós-atualização, revisão de avisos remanescentes e dependências do SO continuam pendentes; atribuições/licenças integrais ficam para 09.2.

## Manutenção de espaço em disco

Após relato de 25 GiB no projeto e limpeza local bem-sucedida, acrescentar atalhos explícitos de desenvolvimento:

```bash
npm run size
npm run clean:debug
# ou, somente se desejar remover também o release:
npm run clean:all
npm run desktop:build
```

Fechar ArkhMD e builds antes de limpar. `size` usa Bash/du, inclui diretórios ocultos e mostra subtotais sobrepostos no target local padrão. Não mede target externo nem segue configuração customizada. Os dois comandos clean fixam `--target-dir src-tauri/target` para não limpar inadvertidamente um cache compartilhado configurado; conferir se a pasta não foi redirecionada por link/montagem. Se usar target customizado, verificar separadamente. `clean:debug` limpa o perfil dev, não o release; `clean:all` remove artefatos do target local, inclusive o binário apontado pelo registro KDE. Recompilar antes de abrir pelo menu. Não remove fontes, lockfiles, node_modules, cache global de crates, preferências ou documentos. Sem limpeza automática e sem mudança de perfil de compilação. Referência: https://doc.rust-lang.org/cargo/commands/cargo-clean.html .

## Continuidade 09.2

A coleta de licenças e avisos dos pacotes locais está documentada em [LICENSES.md](LICENSES.md). O índice [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md) é preliminar; os lockfiles e os resultados de segurança V58 permanecem inalterados.
