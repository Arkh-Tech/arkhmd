# Etapa 08.7 — Documentos grandes e situações extremas

Objetivo: exercitar limites existentes e recuperação de erros, sem ampliar a superfície de IPC ou mudar o runtime. As fixtures são sintéticas, offline e sem imagens. Não usar documentos pessoais nem autorizar rede. Não interpretar aprovação de testes como garantia de latência, ausência de vazamento ou segurança integral.

## 1. Verificações automatizadas

Na raiz do projeto:

```bash
bash scripts/validate.sh --fix-format --no-run
python3 -m unittest discover -s tests -p 'test_*.py'
```

O teste normal `drop_file::tests::stress_native_read_boundary_and_invalid_bytes` exercita a leitura Rust real em pasta temporária exclusiva: 2 MiB exatos, 2 MiB + 1 byte, UTF-8 inválido, NUL e BOM. Os testes de pesquisa existentes já cobrem limite de 1000 resultados, 4 MiB de texto, 100 mil blocos e 256 escalares de consulta.

Os cinco testes maiores são ignorados na suíte comum e devem ser executados explicitamente em release (sem outros benchmarks concorrentes):

```bash
cargo test --manifest-path src-tauri/Cargo.toml \
  --locked --release --features custom-protocol \
  --lib stress -- --ignored --nocapture --test-threads=1
```

Esperado: cinco testes aprovados. Linhas `STRESS` indicam tamanho, tempo e resultado de operações, sem assert de velocidade:

- `document::stress`: entrada exata de 2 MiB, recusa do excesso, NUL/extensão, BOM; 4096 títulos iguais com IDs únicos, tabela de 2000 linhas de dados, 24 itens aninhados, 1101 blocos de código com fallback de realce e conteúdo final preservado. A saída dos casos aceitos não deve exceder 16 MiB; não é um teste de saturação do limite HTML de 16 MiB.
- `session::stress`: 64 documentos, rejeição do 65º, 64 MiB lógicos exatos com payloads sintéticos, rejeição de inserção e recarga acima do orçamento sem modificar a sessão, 20 ciclos de seis documentos (120 aberturas), IDs não reutilizados e `logical_bytes=0` após fechar cada ciclo. Não mede IPC, DOM, RSS/PSS, nem comprova devolução imediata de RAM pelo alocador. Ensaio pode alocar mais de 64 MiB de memória física temporariamente.

Não alterar o benchmark 08.1/08.3 para melhorar resultados. Se algum caso falhar, preservar a saída de erro e o estado do projeto; não aumentar limites ou desabilitar sanitização para passar. Caso um teste muito pesado não termine, interromper manualmente e registrar o cenário; não interpretar o ensaio como timeout de produção.

## 2. Fixtures nativas

Fechar todas as instâncias. Gerar um diretório descartável:

```bash
stress_dir=$(mktemp -d)
mkdir "$stress_dir/config"
python3 scripts/stress_fixtures.py "$stress_dir/docs"
python3 scripts/performance.py fixtures "$stress_dir/perf"
echo "$stress_dir/docs"
```

O gerador de stress cria 76 arquivos em uma pasta nova, sem sobrescrever. Relatório JSON de nomes sintéticos, tamanhos e comportamento esperado (`open`, `reject`, `session`); não contém caminho absoluto, conteúdo ou dados privados. Se falhar no meio, use outra pasta; não apaga arquivos. Os seis fixtures de desempenho existentes ficam em `perf`.

```bash
npm run desktop:build
XDG_CONFIG_HOME="$stress_dir/config" \
python3 scripts/performance.py startup --graphics-mode dmabuf
```

Pressionar Enter quando visível. Configuração isolada Linux; manter restauração desligada, sem autorizar rede, mesmo perfil, tema, zoom e tamanho de janela. O procedimento não mede Windows/macOS.

| Arquivo | Esperado |
|---|---|
| `boundary-2m.md` | Abre; texto final `END_BOUNDARY` presente, código sem realce. Rolagem horizontal longa pode exigir cuidado. |
| `over-limit.md` | Recusa 2.097.153 bytes; leitor anterior preservado. |
| `invalid-utf8.md`, `nul.md` | Recusa por codificação/dados binários. |
| `wrong-extension.txt` | Recusa (se o seletor filtrar o nome, usar arraste). |
| `bom.md` | Abre como UTF-8; `END_BOM` presente. |
| `headings.md` | Abre 4096 títulos; conferir navegação, sumário e final `END_HEADINGS`. A UI pode aplicar seus limites próprios. |
| `table.md` | 2000 linhas de dados, rolagem, `END_TABLE`. |
| `nested.md` | 24 itens aninhados, `END_NESTED`. |
| `code-limits.md` | 1101 blocos; o grande e os que excederem orçamento ficam sem realce; texto continua íntegro. No máximo 1000 controles Copiar; seleção manual nos demais. Conferir final `END_CODE`. |
| `search-limits.md` | Buscar `needle`, verificar truncamento (1000 resultados, indicação `+`), navegar e limpar. |
| `session-01.md` a `session-65.md` | Abrir um por vez, com sessão inicialmente vazia. O 65º deve ser recusado. Selecionar um existente, fechar um e abrir o 65º; manter os outros. |

Para cada recusa, confirmar que o documento anterior continua legível, sem alteração indevida de ordem/seleção, e abrir um arquivo válido em seguida. Recarregar uma **cópia descartável** de `bom.md` após substituí-la por conteúdo inválido/maior que 2 MiB: a versão anterior deve permanecer; restaurar a cópia e recarregar. Nunca editar seus documentos reais para este ensaio. Os testes de 64 MiB são realizados em Rust com payloads sintéticos; não é necessário forçar saturação da WebView.

## 3. Ciclos de memória no desktop

Fechar todos os documentos, sem fechar a janela. Medir a linha de base após 10 s de estabilização. Em seguida realizar cinco ciclos: abrir os seis arquivos de `perf`, alternar entre eles, fechar todos, aguardar 10 s, medir novamente. Manter o mesmo PID, perfil, foco/visibilidade, tema e zoom; se reiniciar, começar uma nova série. Em outro terminal, na raiz do projeto, guardar a saída completa (não só o resumo):

```bash
# Confirmar exatamente um processo antes de copiar o PID.
pgrep -x arkhmd
# No mesmo terminal que contém a variável stress_dir:
mkdir "$stress_dir/reports"
python3 scripts/performance.py sample --pid "$(pgrep -x arkhmd)" \
  --seconds 30 --label welcome > "$stress_dir/reports/welcome.json"
# Após cada ciclo, trocar 01 por 02, 03, 04 e 05; não repetir o mesmo nome.
python3 scripts/performance.py sample --pid "$(pgrep -x arkhmd)" \
  --seconds 30 --label closed-documents > "$stress_dir/reports/cycle-01.json"
```

Consultar os valores após coletar os seis relatórios:

```bash
python3 - "$stress_dir/reports" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
for path in [root / 'welcome.json', *sorted(root.glob('cycle-*.json'))]:
    d = json.loads(path.read_text())
    pss = d['pss_kib_sum']
    cpu = d['cpu_percent_one_core_stable_tree']
    print(path.name, 'PSS KiB:', pss['median'] if pss else None,
          'CPU %:', cpu['median'] if cpu else None)
PY
```

Usar PSS mediana como referência, comparar tendências entre ciclos. Um aumento inicial pode refletir caches; crescimento persistente merece investigação, mas não prova vazamento. Valores ausentes ou mudança de processos devem ser registrados, não substituídos por zero. Fechar a instância de teste antes de voltar à configuração real; remover a pasta temporária somente após guardar relatórios desejados.

## 4. Registro da entrega

Base V54 reconstruída da exportação V53 + patch 08.6, sem alterações de produção nesta etapa. Novos testes Rust ainda não executados neste ambiente. Os testes Python verificam geração offline e proteção contra sobrescrita, não a renderização dos fixtures pelo aplicativo. Resultados nativos, limites efetivos e série de memória devem ser registrados na 08.8; não presumir homologação de 08.6 por autorização de avanço.

## Resultados recebidos — V55 (revisão 08.8)

Captura do responsável, Arch Linux, 2026-12-07: `cargo test ... --lib stress -- --ignored --nocapture --test-threads=1` terminou com 5 aprovados, 0 falhas, 88 filtrados, 0,06 s. A suíte comum não foi comprovada por esse comando.

| Caso | Entrada (bytes) | HTML (bytes) | Tempo (ms) |
|---|---:|---:|---:|
| code-limits | 45895 | 95323 | 23.525 |
| boundary | 2097152 | 2097232 | 2.965 |
| bom | 18 | 51 | 0.029 |
| headings | 81933 | 261052 | 13.848 |
| table | 42048 | 94143 | 6.940 |
| nested | 747 | 693 | 0.092 |

Foram preservados 1101 blocos e produzidos 192 spans. O limite exato de entrada foi aceito; excesso, NUL e extensão inválida recusados. Os testes de 64 documentos e 67108864 bytes lógicos rejeitaram a entrada excedente/inserção ou recarga fora do orçamento e terminaram em zero bytes. Os 20 ciclos com 120 aberturas também terminaram em zero bytes, em 1,786 ms. O documento de fronteira usa um grande bloco texto simples, não comparável diretamente ao benchmark prose-1m. O limite de HTML 16 MiB não foi saturado. O teste regular de leitura real UTF-8 inválido e a série de cinco ciclos desktop permanecem sem confirmação. As duas novas coletas desktop constam em `docs/PERFORMANCE.md` seção 9. Não inferir ausência de vazamento nem homologação integral a partir destes dados.
