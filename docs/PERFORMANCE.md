# Etapa 08.1 — Linha de base de desempenho

Objetivo: medir antes de otimizar. Nenhuma meta de latência ou RAM é estabelecida sem dados; nenhuma mudança no comportamento do aplicativo. Ferramentas locais e opt-in, sem telemetria, rede, IPC adicional ou dados de documentos nos relatórios. A medição externa é Linux; o benchmark Rust é portátil, sujeito ao build da plataforma.

## Preparação

Feche **todas** as instâncias do ArkhMD (debug e release). Use o mesmo computador, versão de WebKitGTK, resolução de janela, tema/zoom, perfil de energia e carga de fundo em cada comparação. Não limpe caches do sistema nem altere drivers. Registre versões de `rustc`, `cargo`, `node`, `uname -r`, `pacman -Q webkit2gtk-4.1` (Arch, se instalado), modelo geral de CPU/RAM/GPU e commit (`git rev-parse --short HEAD`); não envie hostname, usuário ou caminhos particulares.

```bash
bash scripts/validate.sh --fix-format --no-run
npm run desktop:build
python3 -m unittest discover -s tests -p 'test_*.py'
```

## 1. Pipeline Rust, sem WebView

```bash
cargo test --manifest-path src-tauri/Cargo.toml --locked --release \
  --features custom-protocol --lib document::performance::offline_render_baseline \
  -- --exact --ignored --nocapture --test-threads=1
```

Apenas um teste ignorado é executado; não roda em cada `cargo test` normal. Medição inclui validação, parser, IDs, realce, geração HTML, sanitização e limite de saída pelo caminho offline real; exclui disco de entrada, rede, consentimentos, IPC, DOM e build. Sem limiar de tempo que cause falhas aleatórias. A primeira execução do caso `rust-first` inclui inicialização/cache do Syntect no processo novo (não é cache de disco frio garantido). `plain-code` e `rust` usam o mesmo conteúdo, com declaração diferente; o delta é uma aproximação do custo total de realce, não tempo isolado da biblioteca. A quantidade de spans confirma que o realce ocorreu. Casos de prosa incluem tabelas, listas, alertas e Unicode. `first_ms`, mediana, máximo, número de iterações e tamanhos em bytes; copie as linhas BENCH. Repita o comando três vezes em condições equivalentes; não compare debug com release.

## 2. Processo real e startup (Linux)

O script Python não requer bibliotecas adicionais. Use uma área temporária de configuração **separada** para não alterar o histórico real; não exporte `XDG_CONFIG_HOME` na sua sessão gráfica. Gere arquivos sintéticos em pasta nova, sem sobrescrever:

```bash
bench_dir=$(mktemp -d)
mkdir "$bench_dir/config"
python3 scripts/performance.py fixtures "$bench_dir/docs"
```

Inicie o release com o perfil explícito, ignorando temporariamente o perfil salvo. O script imprime uma instrução no terminal; pressione Enter apenas quando o documento estiver visível e utilizável. O programa imprime o PID para as medições e sai, deixando o ArkhMD aberto para você fechar normalmente. Se a tela ficar vazia, não confirme a prontidão: interrompa o script com Ctrl+C e feche a janela manualmente. Não há timeout de prontidão nem detecção automática da pintura. A medida inclui tempo de reação humano; faça pelo menos cinco repetições e anote falhas, não apenas sucessos. Não use perfis que prejudiquem a estabilidade do seu trabalho.

```bash
XDG_CONFIG_HOME="$bench_dir/config" python3 scripts/performance.py startup \
  --graphics-mode dmabuf > "$bench_dir/startup-dmabuf-1.json"
```

Repita para `system` e `compositing` somente se desejar; feche completamente entre rodadas. Para startup com arquivo explícito, acrescente `--document "$bench_dir/docs/prose-256k.md"`. Para medir restauração, ative a opção na configuração temporária, prepare os documentos e feche normalmente antes de repetir startup **sem** argumento. Não abra por Dolphin durante a medição isolada, pois ele usa o ambiente normal do desktop.

Com o PID exibido, execute em outro terminal (substitua 12345 pelo PID real):

```bash
python3 scripts/performance.py sample --pid 12345 --seconds 30 --label welcome
```

A amostragem usa `/proc` para o processo principal e descendentes presentes, inclusive subprocessos WebKit que estejam nessa árvore. RSS somado em KiB pode contar memória compartilhada mais de uma vez; PSS proporcional é preferível quando todos os processos permitem `smaps_rollup`. Métrica indisponível é `null`, nunca zero inventado. CPU 100% equivale a um núcleo ocupado; pode ultrapassar 100%. Intervalos com mudança detectada na árvore são excluídos da síntese CPU, mas aparecem nas amostras; processos muito breves, reparentados ou fora da árvore podem não ser contabilizados. Medidas são aproximadas e o próprio coletor introduz custo (especialmente PSS); não são pico contínuo, nem memória de GPU. O script não lê argv, conteúdo de documentos ou preferências. JSON só é gerado por comando explícito; não há envio automático.

## 3. Matriz de cenários

Execute cada janela de amostragem por 30 s após estabilizar por alguns segundos. Repita em condições comparáveis e salve stdout em JSON com nomes distintos, por exemplo `> "$bench_dir/idle-dmabuf.json"`. Use os rótulos aceitos pelo comando `sample`:

| Rótulo | Cenário |
|---|---|
| welcome | Boas-vindas sem documentos, sessão desativada |
| prose | Abrir prosa 16/256/1024 KiB separadamente |
| code | Comparar code-text.md e code-rust.md separadamente |
| many-blocks | 300 blocos; medir repouso e depois rolagem separadamente |
| multiple | Abrir 6 fixtures, alternar documentos; repetir em repouso |
| closed-documents | Fechar todos os documentos, esperar estabilizar e medir novamente |
| reload | Ativar recarga automática; editar apenas uma cópia sintética enquanto mede |
| session | Comparar repouso/checkpoints com restauração desativada e ativada; testar startup restaurado |

Para cenários com interação, registre o roteiro exato (número de alternâncias, rolagens, edições, pesquisa), distinguindo repouso de interação. A ferramenta mede o custo agregado; não atribui CPU individual a timer, cópia, checkpoint ou renderizador. O detalhamento interno e otimizações serão avaliados em 08.2–08.4. Não abrir imagens ou HTML de terceiros nesta linha de base.

## 4. Entrega e interpretação

Enviar as linhas BENCH, JSONs selecionados e contexto das condições, inclusive falhas de prontidão. Não enviar configurações, documentos pessoais, logs brutos ou diretório temporário. Revise os resultados antes de compartilhar. Feche o aplicativo de teste antes de remover a pasta temporária criada por você. Os arquivos sintéticos não são benchmarks adversariais e não certificam segurança. Nenhuma meta de redução, perfil vencedor ou homologação pode ser concluída sem medidas reais. Windows/macOS, memória de GPU e latência precisa de primeira pintura ficam pendentes.


## 5. Referência real V49 e comparação V50 (08.2)

Dados fornecidos pelo responsável em 2026-12-07, Arch Linux, benchmark release isolado. Uma rodada; não há mediana entre processos independentes. O benchmark original permanece idêntico (mesma ordem, fixtures e contagem de iterações).

| Cenário | Entrada (bytes) | HTML (bytes) | Spans | n | Primeiro (ms) | Mediana (ms) | Máximo (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|
| rust-first | 1008 | 5700 | 120 | 1 | 23.861 | 23.861 | 23.861 |
| plain-code | 1008 | 1476 | 0 | 9 | 0.065 | 0.047 | 0.065 |
| rust | 1008 | 5700 | 120 | 9 | 2.479 | 2.344 | 2.509 |
| prose-16k | 16320 | 40596 | 0 | 9 | 2.440 | 2.162 | 2.440 |
| prose-256k | 262140 | 654238 | 0 | 9 | 42.836 | 33.811 | 42.836 |
| prose-1m | 1048560 | 2620288 | 0 | 5 | 169.570 | 159.850 | 169.570 |

Startup manual DMA-BUF: 3.869 s (uma execução válida; tentativa anterior descartada por saída do processo). Amostra boas-vindas: 30.055 s, 30 amostras, três processos nas amostras legíveis; RSS mediana 491400 KiB / máximo 492008 KiB, PSS mediana 265470 KiB / máximo 266441 KiB, CPU mediana 3.932% de um núcleo / máximo 47.533%. Pico nos primeiros segundos; condições de aquecimento e atribuição por processo não determinadas. Não é uma prova de vazamento ou gargalo específico. Perfil efetivo da amostragem deve ser reconfirmado nas próximas rodadas.

V50 elimina a segunda coleção completa de eventos e reutiliza as dez regras constantes de scope. Nenhum resultado V50 foi medido nesta entrega. O primeiro vetor, a saída HTML e a sanitização integral permanecem. Para comparação, execute o benchmark da seção 1 três vezes em novos processos e envie apenas as linhas BENCH:

```bash
for rodada in 1 2 3; do
  printf '\nRodada %s\n' "$rodada"
  cargo test --manifest-path src-tauri/Cargo.toml --locked --release \
    --features custom-protocol --lib document::performance::offline_render_baseline \
    -- --exact --ignored --nocapture --test-threads=1 || break
done
```

Compare a mediana das medianas por cenário, mantendo primeiro uso e execuções quentes separados. Variação de tempo entre rodadas não é regressão por si só; para comparação rigorosa, repita também V49 em uma árvore separada validada, com mesma toolchain e condições. Não reverter trabalho local para medir. Redução percentual = (mediana anterior - mediana nova) / mediana anterior × 100. Se a saída ou spans diferirem, investigar antes de aceitar a otimização; tamanho igual sozinho não prova equivalência de conteúdo. Não reduzir sanitização, gramáticas ou limites para alcançar uma meta. CPU/RAM do desktop e tempo de startup não são inferíveis do benchmark Rust; serão tratados nas etapas 08.3 e 08.4.


## 6. Resultados V50 recebidos e diagnóstico da sessão (08.3 / V51)

Captura fornecida pelo responsável, Arch Linux, 2026-12-07. As três rodadas mostram os primeiros três casos; os últimos três casos da terceira rodada ficaram fora da captura. As duas primeiras rodadas terminaram com sucesso e 78 testes filtrados; isso não comprova execução dos outros testes. Todos os tamanhos/contagens visíveis correspondem à V49.

| Cenário | V49 (ms) | V50 #1 (ms) | V50 #2 (ms) | V50 #3 (ms) | Mediana disponível (ms) |
|---|---:|---:|---:|---:|---:|
| rust-first | 23.861 | 23.073 | 22.731 | 21.453 | 22.731 |
| plain-code | 0.047 | 0.041 | 0.043 | 0.040 | 0.041 |
| rust | 2.344 | 2.155 | 2.333 | 2.160 | 2.160 |
| prose-16k | 2.162 | 1.958 | 2.106 | — | 2.032 |
| prose-256k | 33.811 | 33.320 | 32.985 | — | 33.1525 |
| prose-1m | 159.850 | 155.885 | 157.135 | — | 156.510 |

Manter V50 como base do renderer; diferenças pequenas podem ser ruído. Sem alteração do benchmark original. Em V51, execute também:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --locked --release \
  --features custom-protocol --lib session::performance::session_memory_baseline \
  -- --exact --ignored --nocapture --test-threads=1
```

As linhas `SESSION` medem operações reais do store Rust com seis payloads HTML sintéticos de 2.620.288 bytes cada, fora do parser. `insert` move os buffers previamente construídos, `select_path` muda a seleção (60 operações), `select_id_snapshot` inclui a criação e descarte de resposta owned (60 operações), `close` remove as seis entradas sem serializar resposta. `legacy_discarded_html_bytes` é o volume cumulativo teórico de HTML que seria clonado apenas para retorno descartado na V50 (não uma execução V50, não RSS e não pico simultâneo); `response_html_bytes` é volume lógico cumulativo de HTML das respostas, não tráfego real. O orçamento final deve ser zero. Tempos não incluem renderização, Tauri, serialização, DOM ou armazenamento. O teste não mede a memória alocada pelo SO.

### Comparação desktop, com o mesmo release e perfil

Se a V50 estiver disponível em uma árvore separada validada, repita o roteiro nela e depois na V51; não reverta a árvore de trabalho para isso. Sem V50, os resultados novos serão a referência para 08.4, não prova de redução relativa V50. Use `fixtures` e `startup` da seção 2 com diretório de configuração temporário e restauração desativada. Feche toda instância antes de iniciar; mantenha janela, tema, zoom e perfil DMA-BUF iguais e aguarde 10 s de estabilização antes de cada coleta. Em cada fase execute, com o PID real e exatamente um processo principal:

```bash
pid=$(pgrep -x arkhmd)
python3 scripts/performance.py sample --pid "$pid" --seconds 30 --label welcome > "$bench_dir/welcome.json"
```

Depois abra `prose-1024k.md` e repita com `--label prose` e `prose.json`; abra os outros cinco fixtures (seis ao todo), deixe `prose-1024k.md` ativo e repita com `--label multiple` e `multiple.json`. Feche todos pela sidebar (não encerre o processo), aguarde e repita com `--label closed-documents` e `closed-documents.json`. Faça três rodadas independentes com mesma sequência. Use mediana PSS de cada fase, diferenças múltiplos menos boas-vindas e após fechamento menos boas-vindas. RSS pode duplicar memória compartilhada; caches do alocador/WebKit podem reter memória depois do fechamento sem vazamento. O custo de CPU em repouso deve ser investigado separadamente na 08.4. Envie os quatro resumos JSON e linhas SESSION, não configurações nem documentos pessoais. Nenhuma medição nativa V51 executada nesta entrega.


## 7. Resultados V51 e medição de repouso (08.4 / V52)

Capturas do responsável no Arch Linux, 2026-12-07. O benchmark de sessão V51 terminou com sucesso (80 testes filtrados, não executados). Os seis payloads de 2.620.288 bytes estavam preparados previamente.

| Operação | n | Tempo total (ms) | Indicador |
|---|---:|---:|---|
| insert | 6 | 0.009 | logical_bytes=15721872; legacy_discarded_html_bytes=15721728 |
| select_path | 60 | 0.007 | legacy_discarded_html_bytes=157217280 |
| select_id_snapshot | 60 | 7.561 | response_html_bytes=157217280 |
| close | 6 | 0.382 | logical_bytes=0 |

Startup DMA-BUF sem argumento: 0,925 s em uma execução manual V51 (V49: 3,869 s). A primeira tentativa foi recusada por instância existente. Diferença não atribuível isoladamente ao código: cache, ambiente e tempo de reação influenciam. O orçamento lógico zero não comprova devolução imediata de RSS/PSS. Não recebemos as quatro medições desktop V51.

Na V52, o overlay de cópia deixa de ler a geometria global a cada frame em repouso. Eventos agrupados e fallback de 150 ms mantêm a atualização; após detectar movimento, segue a geometria por 180 ms desde a última mudança. O fallback é necessário porque o WebKit pode suprimir eventos registrados no iframe sem scripts. Em Chromium isolado, com controlador real, três blocos de código, CSS real e iframe sandbox sem scripts, uma janela de 1,5 s após estabilização mostrou 90 callbacks/consultas de geometria na V51 e 10 na V52 (aprox. 89% menos chamadas nesse ensaio). Sem Tauri/WebKitGTK, sem CSP integral e com clipboard simulado; não é medida de CPU, RAM, desempenho nativo ou fluidez em todos os layouts. Não extrapolar para o processo completo.

Para a comparação nativa, após validar e reconstruir o release, use os mesmos fixtures, perfil DMA-BUF, tema, zoom, dimensões, foco/visibilidade, preferências temporárias e tempo de estabilização. Se houver release V51 guardado, use `startup --binary /caminho/arkhmd` e repita as mesmas fases em cada versão, fechando completamente a anterior. Não reverter fontes locais. Priorize `welcome`, `many-blocks`, `prose`, `multiple` e `closed-documents` com janela visível, sem interação, 30 s por fase, 3 rodadas se possível. Aguarde pelo menos 10 s antes de cada medição. Mantenha a restauração desativada e não inclua arquivos privados. Exemplo (exatamente um processo arkhmd):

```bash
python3 scripts/performance.py sample --pid "$(pgrep -x arkhmd)" \
  --seconds 30 --label welcome | \
  python3 -c 'import json,sys; d=json.load(sys.stdin); d.pop("samples",None); print(json.dumps(d,indent=2))'
```

Compare mediana CPU por núcleo e PSS. A referência V49 de boas-vindas foi CPU 3,932% e PSS 265470 KiB (259,25 MiB), com picos durante os primeiros segundos; não havia estabilização rigorosamente comprovada. Sem V51 pareada, a comparação é indicativa, não isola o efeito de 08.4. Meta exploratória <=1% de um núcleo em repouso, não requisito confirmado ou promessa. Também testar rolagem contínua com 300 blocos, rolagem aninhada, details, zoom, pesquisa, mudanças de tamanho, ocultação/restauração da janela, modais e troca de documentos. Confirmar alinhamento/cópia no WebKitGTK; atrasos do primeiro scroll sem evento podem durar até o próximo fallback e frame, e a visibilidade DOM depende do runtime. Não desativar a proteção scriptless para obter desempenho. A investigação de segurança fica para 08.5/08.6.

### Resultados nativos V52 recebidos (08.5)

Cinco resumos enviados pelo responsável em 2026-12-07, 30 amostras por cenário, aproximadamente 30 s. Valores originais em KiB e CPU equivalente a um núcleo lógico:

| Cenário | RSS mediana | PSS mediana | CPU mediana (%) | CPU máxima (%) |
|---|---:|---:|---:|---:|
| welcome | 494896 | 267655 | 1.959 | 3.925 |
| prose | 497376 | 270162 | 1.961 | 2.943 |
| many-blocks | 499940 | 261489 | 1.963 | 3.926 |
| multiple | 486396 | 255543 | 1.440 | 2.952 |
| closed-documents | 491808 | 269159 | 1.963 | 44.617 |

V49 → V52 em boas-vindas: CPU mediana 3,932% → 1,959% (redução observada 50,18%); PSS 265470 → 267655 KiB (+0,82%). Após fechamento, diferença de PSS contra boas-vindas V52: 1504 KiB (+1,47 MiB). Não há evidência clara de crescimento persistente neste ciclo; sem garantia de ausência de vazamento. Não temos V51 desktop pareada, nem várias rodadas independentes; pico após fechamento sem causa identificada. A etapa 08.5 não altera o agendamento da WebView.


## 8. Ensaios de estabilidade (08.7 / V55)

Seguir `docs/STRESS.md` para a suíte opt-in de renderização e sessão e a série desktop de cinco ciclos. Manter os benchmarks e referências V49/V50/V51/V52 acima inalterados. O orçamento lógico de 64 MiB é contabilização do payload e não RSS/PSS; medir tendência de PSS com a mesma instância após fechamento, sem concluir vazamento por uma única amostra. Nesta entrega não há novas medições nativas nem otimizações de runtime.

## 9. Medições V55 recebidas (08.8 / V56)

Capturas do responsável no Arch Linux, 2026-12-07. Startup sem argumento, DMA-BUF solicitado: 1,466 s (confirmação manual). Não há confirmação do uso de `XDG_CONFIG_HOME` temporário nessa rodada, da visibilidade/foco e do perfil efetivo durante amostragem. Cada cenário teve 30 amostras.

| Cenário | Duração (s) | RSS mediana (KiB) | RSS máx. (KiB) | PSS mediana (KiB) | PSS máx. (KiB) | CPU mediana (%) | CPU máx. (%) |
|---|---:|---:|---:|---:|---:|---:|---:|
| welcome | 30.018 | 459348 | 459508 | 222518 | 222678 | 0.000 | 1.963 |
| closed-documents | 30.045 | 484586 | 485152 | 244100 | 244666 | 0.984 | 2.954 |

Boas-vindas: V49 PSS 259,25 MiB, V52 261,38 MiB, V55 217,30 MiB (−16,18% contra V49); CPU mediana 3,932%, 1,959%, 0%. As metas exploratórias de 220 MiB e 1% foram atingidas nessa amostragem de boas-vindas. Mediana CPU zero não significa uso nulo contínuo. Após fechamento V55: PSS 238,38 MiB, +21582 KiB (+21,08 MiB, +9,70%) contra boas-vindas V55. Não há série dos cinco ciclos desktop nem evidência suficiente para atribuir a diferença a vazamento. A V55 não mudou runtime; comparação entre rodadas não isola efeito de código, cache, configuração, foco ou processos compartilhados. Startup V49/V51/V55: 3,869/0,925/1,466 s; não usar esses valores como garantia de latência.

Stress Rust release: cinco testes aprovados, 88 filtrados, 0,06 s total; detalhes em `docs/STRESS.md`. Os ensaios de parser e sessão não incluem IPC, WebView ou memória física. Preservar todos os benchmarks e dados anteriores. V56 é exclusivamente documental; nenhuma nova medição do aplicativo foi realizada neste ambiente.
