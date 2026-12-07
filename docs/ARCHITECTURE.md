# Arquitetura do ArkhMD — referência vigente

**Produto 0.1.0 · etapa 09.3 · padrão V60.** Esta primeira parte descreve o código atual. O histórico ao final preserva as decisões de cada incremento; onde houver divergência, prevalecem o código, os manifestos e as regras vigentes de `AGENTS.md`. Não confundir uma implementação descrita com homologação nativa ou certificação de segurança.

## 1. Visão geral e fronteiras

O ArkhMD é um leitor desktop somente leitura, sem contas, servidor próprio, editor, banco de dados ou telemetria. Rust controla arquivos, recursos, políticas, estado e persistência. Tauri integra o sistema operacional e fornece a WebView; TypeScript confiável coordena IPC e apresentação. A área de leitura é HTML sanitizado em um iframe **sem scripts**. Não há framework JavaScript.

```text
Sistema operacional ──► Entrada e validação Rust ──► Renderer + sanitização
                              │                           │
                              └── Consentimentos ────────┘
                                                          │
                                                          ▼
Interface confiável ◄── IPC específico main ◄────── Sessão Rust
        │                        │
        ▼                        ▼
Iframe HTML sem scripts    Stores locais Rust
```

As setas representam fluxos lógicos, não permissões gerais. Não existe acesso IPC autorizado ao conteúdo Markdown; a janela principal usa módulos ESM da API Tauri. A configuração mantém `withGlobalTauri: false`, `devtools: false` e capability `main` com 24 comandos específicos. O iframe tem `sandbox="allow-same-origin"` para permitir ao pai confiável operar o DOM; não acrescentar `allow-scripts`. A CSP do leitor bloqueia rede e scripts, permitindo apenas imagens `data:` produzidas pelo Rust e estilos locais. A CSP da janela principal e os hooks Rust de navegação complementam o isolamento. Ver [SECURITY.md](SECURITY.md) e [IPC.md](IPC.md).

## 2. Mapa de módulos

Caminhos Rust relativos a `src-tauri/src/`:

| Módulo | Responsabilidade |
|---|---|
| `main.rs`, `lib.rs` | Perfil gráfico antes da inicialização, builder Tauri, estado gerenciado, menus, plugins, eventos e handlers |
| `startup.rs`, `native_open.rs`, `drop_file.rs` | Entrada inicial, instância única, Finder, menu/seletor, drop, leitura e consentimentos, abertura/recarga em sessão |
| `file_guard.rs`, `file_stamp.rs`, `document.rs` | Validação de arquivos, identidade/metadata, extensão, UTF-8, limites e entrada do renderer |
| `renderer/mod.rs`, `renderer/alerts.rs`, `renderer/anchors.rs` | Parser, checklists estáticos, alertas, IDs de títulos e produção de HTML |
| `renderer/highlight.rs`, `renderer/security.rs` | Realce limitado Syntect, sanitização Ammonia, atributos e estilos finitos |
| `renderer/local_images.rs`, `renderer/remote_images.rs` | Escopos locais, raster, DNS/HTTP controlado e conversão de imagens autorizadas |
| `renderer/external_links.rs`, `native_links.rs`, `navigation.rs` | Validação/normalização, catálogo de links, confirmação de abertura e bloqueio de navegação indevida |
| `session.rs`, `session_commands.rs` | Documentos em memória, IDs, ordem, seleção, orçamento e snapshots |
| `search.rs` | Pesquisa literal em blocos, offsets UTF-16 e limite de resultados |
| `settings.rs`, `settings/graphics.rs`, `settings_commands.rs` | Store, preferências finitas e compatibilidade gráfica Linux |
| `settings/recent.rs`, `recent_commands.rs` | Histórico MRU, IDs e abertura por ID |
| `settings/reload.rs`, `reload_commands.rs`, `auto_reload_commands.rs` | Preferência opt-in, detecção heurística, recarga manual/automática |
| `settings/reading_session.rs`, `reading_session_commands.rs` | Sessão persistente opcional e checkpoints validados |
| `document/performance.rs`, `document/stress.rs`, `session/performance.rs`, `session/stress.rs` | Ensaios Rust opt-in, não lógica de produção |

Caminhos frontend relativos a `src/`:

| Módulo | Responsabilidade |
|---|---|
| `main.ts` | Orquestra inicialização, busy/modal, commit do leitor, sincronização de snapshots e descarte de controladores |
| `index.html`, `styles.css`, `viewer.html`, `viewer.css`, `themes/`, `assets/` | Estrutura confiável, template scriptless, estilos e recursos locais |
| `components/document.ts`, `components/outline.ts` | Validação de respostas, template inerte, estilos finitos, tabelas roláveis, sumário e geometria |
| `components/documents.ts`, `components/reading-state.ts` | Sidebar, IDs, estado visual temporário de rolagem/details/pesquisa |
| `components/search.ts`, `components/code-copy.ts`, `components/external-links.ts` | Destaque DOM, overlay de cópia e observação de fragmentos; sem executar conteúdo |
| `components/themes.ts`, `components/zoom.ts`, `components/settings-ui.ts` | Temas, escala tipográfica, modal e foco |
| `components/preferences.ts`, `components/graphics.ts`, `components/recent.ts` | Transporte tipado/validação de respostas e feedback |
| `components/reload.ts`, `components/reload-preference.ts`, `components/session-restore.ts` | Agendamento, feedback de recarga e checkpoints |
| `components/files.ts` | Helpers legados de leitura/validação frontend, cobertos por testes; não usados no fluxo nativo atual |

`src-tauri/build.rs` declara os comandos; `src-tauri/capabilities/main.json` e `src-tauri/permissions/autogenerated/` definem a superfície declarada. Não usar `components/files.ts` para reintroduzir uma rota de abertura via texto. `scripts/build.mjs` compila com TypeScript local, copia os assets e usa `scripts/vendor-tauri.mjs` para preparar módulos oficiais da API em `dist/vendor/tauri/`. `dist/` é gerado, não fonte editável.

## 3. Fluxo de abertura e renderização

1. `startup.rs` interpreta um único caminho explícito (ou restauração opcional sem argumento); `native_open.rs` recebe a escolha pelo diálogo, e `drop_file.rs` recebe caminhos dos eventos nativos. A instância secundária encaminha o pedido à primeira. Nenhum caminho de abertura é aceito do frontend.
2. `drop_file.rs` serializa operações e lê um arquivo regular com tamanho limitado, verificando metadados do caminho e do handle, extensão, UTF-8 e NUL. A identidade canônica é usada para selecionar entradas existentes; não é garantia contra corridas de filesystem. Seleção de snapshot existente não refaz a leitura.
3. Uma abertura nova ou recarga manual usa `render_native`: descoberta inerte de imagens remotas com o mesmo sanitizer, sem DNS/HTTP/leitura de imagens locais; consentimento remoto separado, eventual download Rust, depois renderização final com escopos autorizados. O consentimento local é solicitado sob demanda na resolução de imagens. Negar recursos não impede a leitura textual. A restauração automática não usa esses escopos; recarga automática recusa imagens e HTML bruto.
4. `document::render_selected_with_resources` valida texto, retira BOM inicial e chama `renderer::render_with_resources`. Pulldown-cmark habilita tabelas, tachado, checklists e GFM; não habilita wikilinks. Eventos de checklist viram símbolos, alertas recebem HTML constante, âncoras recebem IDs finitos. O iterador de realce Syntect evita um segundo vetor integral e preserva o fallback. `html::push_html` gera HTML intermediário, e `security::sanitize` aplica Ammonia, filtro de CSS/URLs e escopos de imagens. A saída é `(HTML sanitizado, catálogo de URLs)`; `document.rs` limita o HTML final a 16 MiB, não o pico de memória durante o processamento.
5. O Rust insere ou substitui um snapshot sob guarda, sem clonar o conteúdo apenas para confirmar sucesso. O evento `arkhmd-native-drop` envia sinal de mudança ou erro escapado; o frontend busca a sessão. Em startup, `render_example` retorna somente aviso opcional e `list_documents` fornece o HTML ativo (ou boas-vindas), evitando transferência redundante.
6. `main.ts` prepara um iframe oculto apontando a `viewer.html`; `document.ts` insere somente o HTML sanitizado em template inerte dentro do iframe e troca estilos permitidos por classes locais. O pai constrói sumário por textContent e envolve tabelas em contêineres roláveis. Após preparação bem-sucedida, descarta o leitor anterior, liga pesquisa/zoom/cópia/links e restaura estado visual aproximado. Em falha de preparação, preserva a apresentação anterior; commit Rust e commit DOM não são uma transação única.

## 4. Estado, concorrência e ciclo de vida

`Session` (mutex sobre `Documents`) é autoridade de identidade, ordem e ativo. Cada entrada guarda caminho canônico, nome, HTML, catálogo, metadata e progresso. IDs u32 não são caminhos e não se reutilizam durante a instância; snapshot transmite apenas a lista de ID/nome e o conteúdo ativo. Seleção aceita no Rust não prova que a WebView já exibiu o documento. A sessão limita 64 entradas e 64 MiB lógicos (caminhos, nomes, HTML e URLs); não é limite de RSS. Fechar libera o orçamento lógico, não garante devolução imediata de memória ao SO. Boas-vindas não ocupam a sessão.

O frontend mantém apenas estados de apresentação por ID, não uma segunda sessão de HTML: rolagem, pesquisa e details. Ao mudar de documento, invalida trabalho antigo, remove observadores e timers, restaura estado proporcionalmente quando necessário. Os controles de cópia ficam no pai confiável, até 1000 blocos, com atualização adaptativa (fallback 150 ms) e checagem de clique/slot ativo. Links externos usam fragmentos e catálogo Rust, observados a cada 120 ms quando há links; confirmar cada destino em diálogo nativo. A pesquisa Rust recebe blocos de texto do DOM, retorna posições UTF-16 e truncamento; marcação e rolagem são apresentação. Monitoramento por metadata roda a cada 3 s com documento ativo/visível, sem leitura de conteúdo nessa consulta; recarga automática tenta uma vez por transição/reset. Checkpoints de sessão usam progresso inteiro 0–1000, em transições e a cada 2 s quando disponível. A guarda Rust evita mutações concorrentes; as guardas do frontend não substituem validação nativa.

## 5. Persistência e privacidade

Arquivos versionados no diretório `app_config_dir` do identificador `br.com.arkhtech.arkhmd` (Linux normalmente `~/.config/br.com.arkhtech.arkhmd/`). Nenhum caminho de configuração é recebido por IPC.

| Arquivo | Conteúdo e padrão |
|---|---|
| `settings.conf` | Tema Arkh Dark, zoom 100% (80–160 em passos de 10) |
| `graphics.conf` | Linux: perfil salvo opcional, ambiente herdado sem preferência |
| `recent.conf` | Histórico MRU até 20 caminhos, inicialmente ativo; limpar/desativar remove registros |
| `reload.conf` | Recarga automática, padrão false |
| `session.conf` | Restauração opt-in, ordem, caminhos, ativo e progresso aproximado; padrão false |

A gravação usa temporário exclusivo, sincronização e rename, com validação e recusa de versões inválidas/futuras; não é garantia contra corrida local ou perda de energia. Não persistir HTML, pesquisas, details ou autorizações de imagens. Histórico e sessão são independentes; a lista de recentes transmite nome e pasta para exibição, mas abrir exige ID. Desativar restauração requer confirmação de gravação; em erro o disco pode permanecer com a política anterior. Abertura explícita a frio tem precedência sobre restauração; recuperação parcial omite arquivos indisponíveis. Ver [SETTINGS.md](SETTINGS.md) e [LINUX-GRAPHICS.md](LINUX-GRAPHICS.md).

## 6. Limites e responsabilidades de segurança

| Área | Limite/controle vigente |
|---|---|
| Markdown | 2 MiB UTF-8; NUL recusado; BOM opcional |
| HTML final | 16 MiB após sanitização |
| Sessão | 64 documentos; 64 MiB lógicos |
| Pesquisa | 4 MiB de texto Rust, 100 mil blocos, 256 escalares de consulta, 1000 resultados |
| Imagem individual | 2 MiB; lado até 8192; 16 milhões de pixels declarados |
| Imagens locais | 32 referências, 6 MiB agregados, 40 milhões de pixels |
| Imagens remotas | 8 referências/URLs distintas, 3 MiB recebidos e 3 MiB incorporados, 20 milhões de pixels incorporados |
| Rede de imagens | HTTPS/443, DNS após consentimento, IPv4 verificado e fixado, TLS, sem proxy/redirecionamentos; orçamento de download 20 s |
| Links externos | HTTP/HTTPS validado, catálogo de até 128 destinos; confirmação nativa |

Raster permitido: PNG, JPEG, GIF e WebP estáticos, com pré-filtros estruturais/dimensões. Animações, SVG e data URLs fornecidas pelo documento são recusados. O sanitizer mantém somente propriedades CSS finitas e remove scripts, handlers, navegação ativa e atributos não autorizados. O leitor não é uma sandbox de filesystem; corridas, montagens, roteamento atípico, falhas de decodificador e entradas patológicas continuam riscos. Os limites não garantem tempo rígido, PSS/RSS ou ausência de DoS. Consulte [SECURITY.md](SECURITY.md), [STRESS.md](STRESS.md) e [QUALIFICATION.md](QUALIFICATION.md).

## 7. Build e validação

Versões efetivas em `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `package.json`, `package-lock.json` e `AGENTS.md`: Rust edition 2024; Tauri 2.13.0; Pulldown-cmark 0.13.6; Ammonia 4.2.5; Syntect 5.3.0; serde_json transitivo 1.0.157; TypeScript 5.8.3. Não atualizar dependências ou toolchain sem autorização. O bundle continua desativado. Linux KDE/Wayland tem contornos gráficos opt-in, não uma configuração obrigatória para todas as máquinas; Windows/macOS ainda exigem homologação. Consulte [CONTRIBUTING.md](../CONTRIBUTING.md), [VALIDATION.md](VALIDATION.md), [PERFORMANCE.md](PERFORMANCE.md), [DEPENDENCIES.md](DEPENDENCIES.md) e [LICENSES.md](LICENSES.md). Não publicar antes dos critérios de qualificação.

---

## Histórico de arquitetura (etapas 01–08.6)

**Registro histórico, não referência de API vigente.** Os comandos, versões e comportamentos abaixo são os de cada entrega. Em especial, `render_document` foi removido em 08.5; `render_example` retorna aviso, não HTML, desde 08.3; as versões do parser e sanitizer mudaram em 09.1.1. Use a seção vigente e [IPC.md](IPC.md) para implementar alterações novas.

### Arquitetura inicial

Etapa 01: `src/index.html` apresenta apenas conteúdo estático confiável; `src/main.ts` controla temas e navegação. `src/components/themes.ts` valida temas permitidos. `scripts/build.mjs` compila TypeScript e copia recursos locais para `dist/`. O Tauri carrega a interface; `src-tauri/src/main.rs` chama `lib.rs`, que inicializa a aplicação. Não existem comandos customizados, leitura de documentos, plugin de filesystem ou acesso à rede de documentos. As permissões de frontend estão vazias.

Etapas seguintes: documento selecionado explicitamente -> leitura Rust -> parser Markdown -> HTML sanitizado -> camada de leitura isolada. A solução de isolamento, política de estilos e recursos, tratamento de links e testes de segurança devem ser definidos antes de qualquer HTML não confiável ser exibido. O conteúdo não pode acessar a API do aplicativo. Abertura, persistência e renderização não são implementadas nesta base.

Referências: https://docs.rs/tauri/2.13.0/tauri/ ; https://docs.rs/tauri-build/2.8.0/tauri_build/ ; https://tauri.app/release/ ; https://v2.tauri.app/reference/config/ ; https://v2.tauri.app/start/prerequisites/ .


## Etapa 02 — Motor e isolamento

Fluxo: `examples/welcome.md` (incorporado na compilação) → comando Rust `render_example` sem argumentos → `renderer::render` → pulldown-cmark → Ammonia com allowlist explícita → fragmento HTML → IPC → template inerte dentro de `viewer.html` → classes de apresentação finitas → iframe com `sandbox="allow-same-origin"` (sem scripts, formulários, popups ou navegação do topo). O domínio compartilhado permite ao frontend confiável atualizar tema e sumário. Não combinar com `allow-scripts`. CSP do filho bloqueia scripts, rede, imagens, frames e formulários; estilos somente locais. O frontend não injeta HTML de documentos na janela principal. A capability autoriza somente a renderização do exemplo; `withGlobalTauri` permanece false. Sem comandos de caminhos, leitura de disco ou importação de conteúdo externo.

Lista de tarefas renderizada com símbolos estáticos. URLs e imagens removidas, inclusive âncoras de documentos; navegação pelo sumário gerado de h1–h6 (referências DOM, não IDs fornecidos por documentos). Estilos: cores nomeadas green/red/blue/gray/grey, alinhamento, peso, itálico e decoração do texto. Não preservar cores arbitrárias nem aceitar funções, CSS remoto, posicionamento, estilos globais ou classes do documento. Tabelas usam rolagem horizontal quando necessário. Alertas GFM, notas de rodapé, links, imagens, realce de código e abertura de arquivos não fazem parte deste incremento.

Versões consultadas: https://docs.rs/pulldown-cmark/0.13.4/pulldown_cmark/struct.Options.html ; https://docs.rs/ammonia/4.2.4/ammonia/struct.Builder.html ; https://docs.rs/tauri-build/2.8.0/tauri_build/struct.AppManifest.html ; https://v2.tauri.app/security/capabilities/ ; https://tauri.app/security/csp/ ; https://www.npmjs.com/package/@tauri-apps/api . Revisar licenças das dependências resolvidas antes de distribuição. Nenhuma garantia de segurança integral sem testes nativos, sobretudo antes da Etapa 04.


## Etapa 03 — Interface de leitura

A janela principal mantém toolbar, cabeçalho do documento, status e sumário fora do iframe. `outline.ts` concentra a seleção da seção atual e a contagem de títulos, enquanto `document.ts` usa eventos de rolagem e expansão, ResizeObserver e atualização agrupada por requestAnimationFrame no frontend confiável. Títulos dentro de details fechados não participam da seleção automática. A seleção no final do documento aponta para a última seção visível. O iframe continua sem scripts, com a mesma CSP e a mesma allowlist Rust; nenhum novo IPC. Abaixo de 740px o sumário ocupa um painel superior de altura limitada, sem sobrepor o texto. O botão Abrir, imagens, links navegáveis e edição continuam indisponíveis. Não foram introduzidos menus nativos, zoom, busca, preferências persistentes ou ícones novos.


## Etapa 04.1 — Seleção explícita de documentos

O seletor HTML `input[type=file]` delega a seleção à WebView. `dragDropEnabled: false` é mantido para drag and drop HTML. A janela principal e o documento scriptless recebem listeners instalados pelo frontend confiável para interceptar drops (sem navegação padrão) e Ctrl+O/Cmd+O. Apenas um arquivo por vez é aceito. `components/files.ts` verifica o nome, extensão e tamanho antes de ler os bytes; `TextDecoder` UTF-8 fatal rejeita encoding inválido, aceita BOM e rejeita NUL. Não usa MIME como critério de segurança.

IPC `render_document(name, markdown)` recebe texto, não caminhos. Rust valida novamente nome, extensão, tamanho de texto e NUL e chama o mesmo renderer com Ammonia. Limites iniciais: 2 MiB de entrada, 16 MiB de HTML sanitizado de saída (verificado após renderizar). `allow-render-document` é a única nova permissão, somente na capability main. A API não pode resolver caminhos, seguir symlinks por conta própria, acessar outros arquivos ou rede. A seleção pode seguir links simbólicos conforme o seletor do sistema; a aplicação não obtém o caminho real, nem estende a autorização a arquivos vizinhos.

A nova área de leitura e sumário são montados antes de substituir os atuais. Cancelar, rejeitar arquivo ou falhar na leitura/renderização não remove o documento anterior. Nomes são atribuídos com textContent. O iframe mantém sandbox sem scripts e CSP existente; não se acrescentam permissões de rede, filesystem ou shell. Imagens e links (inclusive âncoras) continuam bloqueados; sua liberação e integração de arquivos pelo SO exigem incrementos separados e revisão de segurança. Testes de UI nativos e resistência a documentos patológicos ainda são necessários.

## Etapa 04.1.1 — Entrada por arraste e teclado

O seletor existente permanece. Cada documento possui seletor de arquivo na própria área confiável do DOM, com captura de teclado síncrona; scripts continuam bloqueados no iframe. O Tauri intercepta o drop nativo e lê apenas o arquivo indicado pelo evento, limitando bytes e rejeitando arquivo não regular. A entrega de dados ao frontend usa um evento DOM com literais escapados; nenhum caminho é fornecido por IPC. A interface reutiliza `openFile` e `render_document`. O hook nativo rejeita navegação fora das páginas do aplicativo e origem de desenvolvimento configurada. A política CSP e o sanitizador não mudam.

## Etapa 04.1.3 — Seletor nativo

O menu Arquivo e o comando `open_document_dialog` sem caminho usam `tauri-plugin-dialog = "=2.9.0"` diretamente em Rust. O callback de seleção encaminha somente o caminho escolhido pelo usuário à leitura limitada existente; o frontend recebe nome e texto e chama o mesmo renderizador. Sem permissões `dialog:*` ou `fs:*`, sem bindings JS do plugin, sem scripts no iframe. O menu usa acelerador da janela, não atalho global. O evento de arraste da etapa 04.1.2 é preservado.

## Etapa 04.2.1 — Âncoras internas

O Rust gera IDs dos títulos Markdown pelos eventos do parser, com sufixos para colisões. O sanitizador permite ID explícito apenas em títulos e `a`, com caracteres restritos e prefixo próprio. Href apenas fragmentário é decodificado e validado em Rust; esquemas externos, caminhos, recursos e scripts continuam bloqueados. O CSS apresenta links e foco; a navegação é declarativa no iframe sem scripts. Nenhum novo comando IPC, plugin ou código TypeScript. A compatibilidade integral com slugs GitHub e IDs HTML duplicados não é garantida.

## Etapa 04.2.2a — Destinos externos sem navegação

O módulo `renderer/external_links.rs` valida e normaliza URLs HTTP/HTTPS via `tauri::Url`, limita tamanho e quantidade, e gera referências fragmentárias para um catálogo local. Ammonia reescreve cada href aceito para um fragmento interno ou o elimina; o catálogo gerado em Rust usa somente texto escapado e IDs próprios. O CSS indica o destino selecionado. O navegador não é aberto, e URLs nunca são usadas como recursos de rede. CSP, sandbox, IPC, dependências e frontend TypeScript permanecem inalterados. O plugin oficial Opener é candidato a 04.2.2b mediante autorização.

## Etapa 04.2.2b — Abertura externa explícita

O renderizador em Rust devolve `(String, Vec<String>)` com HTML sanitizado e catálogo normalizado e deduplicado. O frontend confiável recebe ambos e, ao concluir a troca do documento, popula a barra Links externos com opções numeradas usando dados textuais. O catálogo interno mantém os hrefs fragmentários. Nenhum listener de abertura é instalado dentro do iframe, nem o Opener injeta seu listener JavaScript.

O comando específico `open_external_link(url)` valida novamente o destino com a mesma função Rust, solicita confirmação usando Dialog e só então usa `OpenerExt::opener().open_url(url, None::<&str>)`. A confirmação bloqueante roda em worker e a guarda atômica evita confirmações paralelas. O comando não recebe caminhos nem programa; não existe permissão `opener:*` nem binding npm. O comando não verifica associação por índice ao documento ativo: o limite de segurança é a validação da URL e a confirmação nativa, mesmo se a chamada IPC for feita diretamente. A ação positiva significa que o sistema recebeu a solicitação; não certifica carregamento do site. A janela permanece no documento, com sandbox, CSP e bloqueio de navegação preservados. Imagens seguem bloqueadas.


## Etapa 04.2.2c — Confirmação por link

A barra de seleção foi removida. O frontend confiável observa a mudança de fragmento do iframe ativo a cada 120 ms quando há destinos, associa o índice ao catálogo tipado do Rust e usa o comando existente. A restauração do fragmento anterior via History.replaceState permite repetir o link sem recarregar a página; o catálogo fica oculto, com fallback copiável caso a restauração falhe. A observação não prova gesto físico e pode também detectar histórico. Não há execução de scripts no leitor, novo IPC, permissão ou mudança no Rust. Validação e confirmação nativa permanecem obrigatórias.


## Etapa 04.2.3 — Imagens locais com autorização

A seleção e o arraste nativos agora leem, validam e renderizam o Markdown integralmente em Rust, no worker de `drop_file.rs`, sem enviar o texto bruto para ser remontado como `File` no frontend. O escopo `renderer/local_images.rs` é construído somente a partir da pasta canônica do documento selecionado. O primeiro `img[src]` relativo sintaticamente válido solicita confirmação nativa (Dialog 2.9.0 já autorizado), uma vez por abertura. Cancelar não cancela a leitura do Markdown; apenas bloqueia as imagens. Não se lê o conteúdo de imagens antes da confirmação. O comando histórico pathless `render_document` e o exemplo incorporado não recebem escopo de imagens. Não há novo comando de caminhos ou capacidade IPC.

O escopo aceita somente PNG, JPEG, GIF e WebP estático, referências relativas (inclusive espaços percent-encoded e Unicode) em arquivos regulares da pasta autorizada e subpastas não ocultas. Decodificar uma vez, rejeitar travessia, esquemas, absolutos, separadores codificados, dispositivos, links simbólicos e reparse points Windows; conferir contenção canônica e tipo regular. Leitura limitada a 2 MiB por imagem, 6 MiB de bytes por documento, 32 referências, até 8192 por lado e 16 milhões de pixels declarados por imagem/40 milhões agregados; repetições contam. Limite HTML continua 16 MiB. Cabeçalhos e dimensões são pré-filtros, não decodificação integral, controle de todos os frames ou defesa contra TOCTOU, hardlinks, montagens ou bugs do decodificador nativo. Não afirmar sandbox de filesystem à prova de adversário local.

Ammonia aceita `img` somente com escopo, remove `srcset` e eventos e reescreve `src` exclusivamente para `data:image/...;base64,...` gerado pelo Rust, ou elimina o atributo. O filtro preserva `alt`, largura/altura numéricas limitadas, título e estilos finitos já aceitos. `data:` não entra na allowlist de esquemas do documento. A CSP do leitor passa de `img-src 'none'` para `img-src data:`; a CSP principal já admite data. Sem scripts, rede, URLs de filesystem ou protocolos de assets novos. HTML sanitizado e catálogo retornam como dados escapados pelo evento nativo já existente; o TypeScript apenas monta a área de leitura e o CSS limita a largura e preserva a proporção. O caminho não é entregue ao frontend. Renderização do documento anterior é preservada em erro. O transporte via eval e as imagens grandes ainda exigem testes de capacidade e desempenho na WebView real.

## Etapa 04.2.4 — Imagens remotas

O worker de abertura executa uma renderização de descoberta com `RemoteImages` sem autorização (nenhuma consulta DNS ou HTTP). Ammonia identifica `img[src]` elegíveis. Dialog exibe domínios e pede consentimento independente da pasta local. Após aprovação, `remote_images.rs` usa a API Rust reexportada pelo plugin HTTP 2.10.0, sem registrar comandos do plugin. Cada destino aprovado recebe resolução DNS limitada, validação IPv4, conexão TLS com endereços fixados, sem proxy ou redirecionamento. Respostas raster limitadas são convertidas em data URLs em memória; repetição usa cache da renderização e limites de saída. O segundo passe combina escopos local e remoto. Cancelamento, respostas inválidas ou falha de rede removem src; texto e links continuam disponíveis. CSP, sandbox, capabilities, TypeScript de runtime e IPC de abertura permanecem iguais. Exemplo e IPC sem caminho nunca têm escopo de rede. IPv6 e SVG não são suportados neste incremento. A política não constitui sandbox de rede ou decodificador integral de imagens.

## Etapa 04.3.1 — Inicialização pelo sistema operacional

`startup.rs` coleta os argumentos nativos sem converter o caminho inteiro para UTF-8 ou separar por espaços. O estado gerenciado pelo Tauri consome o pedido uma vez no comando inicial existente `render_example`, agora assíncrono. A leitura fica em worker bloqueante, com a mesma guarda de leitura, validação e renderização de `drop_file.rs`. O frontend recebe nome opcional, HTML/catálogo e erro opcional; mostra boas-vindas em falha. Não há caminho vindo do IPC nem evento de entrega inicial sujeito a perda antes do listener. Não modificar capabilities, CSP ou sandbox. A leitura e autorizações continuam Rust-first; o TypeScript apenas interpreta a resposta e apresenta o documento.

`register-linux.py` gera um desktop entry local opcional, com `%f` para um arquivo local (`text/markdown`), usando executável release e ícone da fonte. Não altera leitor padrão, não instala pacotes nem implementa instância única. Referência: https://specifications.freedesktop.org/desktop-entry/latest-single/ . Integração nativa Windows/macOS, concorrência durante carregamento e empacotamento exigem etapas e validações próprias.

## Etapa 04.3.2a — Instância única

O plugin oficial Single Instance 2.5.4 é registrado antes dos outros plugins nos três alvos desktop. A callback Rust recebe argv e cwd, valida um único caminho e resolve relativo ao segundo processo. `ForwardedLaunches` guarda um pedido antes da conclusão do carregamento inicial; o thread principal restaura a janela e encaminha ao leitor nativo após a inicialização. `READING` continua serializando leitura e consentimentos, com erro para encaminhamento concorrente. A apresentação confiável retém um documento e um erro enquanto ocupada; iframe e IPC permanecem inalterados. Sem fila ilimitada, sem nova API de caminho, sem JS do plugin. O transporte pode ser acionado por processos locais da sessão e não comprova gesto físico; caminhos são validados e imagens continuam dependentes de consentimento. `enableGTKAppId` associa a janela ao `.desktop` existente no KDE/Wayland, com homologação pendente. Não há integração Finder nem associação automática de instaladores nesta etapa.

## Etapa 04.3.2b — Entrada nativa Windows/macOS

`Builder::build` seguido de `App::run` (Tauri 2.13.0) permite interceptar `RunEvent::Opened` somente no macOS. `startup::opened_request` converte uma única URL `file:` local em caminho absoluto por `Url::to_file_path`, sem decodificação manual. Rejeita autoridade remota, query, fragmento, NUL, outros esquemas ou múltiplos arquivos. `submit_launch` é compartilhada com a callback do Single Instance: mantém o slot único durante startup, restauração/foco no thread principal e leitor nativo serializado. Um evento de abertura a frio pode apresentar boas-vindas antes do arquivo; a abertura inicial por argv continua inalterada. O evento não comprova gesto físico, nem garante foco ou entrega sob concorrência. Nenhum IPC, JS, permissão ou política de consentimento novo. No Windows, a análise de argv rejeita caminhos relativos com prefixo de unidade ou raiz sem unidade tanto na primeira quanto na segunda execução. Linux mantém o fluxo anterior e o alias opcional. O arquivo `.app`, Launch Services, registro de associações e instaladores exigem testes reais; configuração de associação fica para 04.3.2c, empacotamento oficial para 10.


## Etapa 04.3.2c — Metadados de associação de pacotes

`bundle.fileAssociations` declara os dois sufixos já aceitos pelo leitor Rust, MIME `text/markdown`, nome específico `ArkhMD.Markdown` e, no macOS, papel `Viewer`, prioridade `Alternate` e UTIs Markdown existentes. Não exporta tipo novo nem adiciona esquema de URL. A configuração é declarativa e não concede acesso a disco; todo pedido continua passando pelo fluxo nativo validado. O registro local Linux, inclusive o alias KDE, permanece inalterado. `bundle.active` continua falso; o comportamento real dos instaladores (incluindo manutenção da preferência do usuário e passagem de apenas um caminho) exige inspeção e homologação na etapa 10. Ver `docs/FILE-ASSOCIATIONS.md`.


## Etapa 05.1 — Pesquisa no documento

O frontend confiável extrai texto do artigo sanitizado em blocos delimitados por elementos estruturais, quebras explícitas e imagens. O catálogo gerado de links não é pesquisado. O comando puro `search_document(blocks, query)` em Rust compara literais por minúsculas Unicode por escalar, sem normalização ou regex, retorna intervalos não sobrepostos em UTF-16 (compatíveis com Text.splitText) e flag de truncamento. Não recebe caminhos nem acessa disco/rede. Worker serializado; limites de 4 MiB UTF-8, 100 mil blocos, 256 escalares e 1000 resultados, aplicados após desserialização. A permissão específica `allow-search-document` pertence somente à janela main. O menu nativo usa evento constante para ativar a busca.

O frontend apresenta barra, contador, navegação e destaques temporários com nós DOM, sem interpolar HTML. Debounce 180 ms, uma busca pendente e revisão para descartar respostas antigas na troca de documento, edição do termo ou fechamento. O botão Pesquisar e o evento nativo Find compartilham a alternância da barra; o fechamento reutiliza a invalidação existente e devolve o foco ao botão. Mantém a consulta na sessão; não persiste. Pesquisa literal do texto dos nós (não reproduz todo espaçamento visual, não inclui atributos ou texto alternativo); detalhes recolhidos são pesquisáveis e abertos ao navegar. CSP, sandbox, allowlist, catálogos, consentimento e abertura nativa preservados. A barra de pesquisa integra-se ao painel de documentos futuro na etapa 05.3.

## Etapa 05.2 — Escala tipográfica

`components/zoom.ts` mantém somente o estado visual da sessão no frontend confiável. Aplica um atributo finito à raiz do iframe e atualiza os controles da barra de status; `viewer.css` define tamanhos explícitos para cada escala e tipografia relativa, sem variável de zoom no shorthand font. Não recria o DOM do leitor nem altera a pesquisa, CSP e sandbox. Preserva aproximadamente o progresso vertical após reflow e solicita atualização do sumário. O controlador sincroniza o Document do iframe ativo no load e antes das ações; ao detectar substituição, reaplica a escala. Hotfix 05.2.2: menu nativo Exibir usa aceleradores da janela e encaminha três eventos constantes ao frontend confiável, sem listeners keydown de zoom ou IPC novo; persistência futura pertence ao núcleo Rust (etapa 07).


## Etapa 05.3a — Sessão de documentos

`session.rs` concentra a coleção ordenada de snapshots nativos e o último índice selecionado no Rust. A identidade é um `PathBuf` canônico, obtido somente após as validações nativas iniciais; nunca é enviada à WebView. `drop_file::open_in_session` é usado tanto por `render_startup` quanto pelo fluxo de abertura posterior. A guarda de leitura existente impede operações nativas concorrentes; a sessão não permanece bloqueada durante leitura, sanitização ou diálogos. Uma entrada conhecida devolve somente seu próprio HTML sanitizado e catálogo de links, sem nova leitura de conteúdo ou requisição de imagens. Uma entrada nova é incluída apenas após renderização bem-sucedida e verificação do orçamento. A identidade por caminho tem limitações (hardlinks, diferenças de caixa conforme plataforma, substituição concorrente); não é uma garantia de identidade física ou isolamento do SO.

O frontend e os formatos de IPC permanecem os mesmos: um leitor ativo, catálogos e observadores substituídos pela rotina existente, reaplicação da busca e zoom. A seleção Rust representa o último pedido aceito, não confirmação de commit no leitor; o slot de entrega existente pode descartar apresentações intermediárias em concorrência. A sessão não contém a página incorporada de boas-vindas. Sem persistência, nova permissão, leitura genérica, servidor ou outra WebView. Limites temporários de 64 entradas e 64 MiB de conteúdo lógico, não RSS; erros não expulsam snapshots. A lista/fechamento e seleção explícita por identificador opaco ficam para 05.3b; posição de leitura por arquivo, integração e confirmação de apresentação devem ser revisadas em 05.3c. Reabrir um arquivo existente seleciona o snapshot; reiniciar é a forma temporária de limpar todos, até os controles de fechamento. Recarga de arquivo alterado fica para a etapa 07.


## Etapa 05.3b — Painel de documentos

O Rust atribui IDs u32 monotônicos, não reutilizados durante a sessão, às entradas. `session_commands.rs` expõe apenas três comandos: `list_documents` (sem parâmetros), `select_document` e `close_document` (ID). Cada resposta contém a lista ordenada de pares ID/nome, ID ativo ou nulo e somente o snapshot renderizado ativo (boas-vindas quando vazio). Não expor caminhos ou operações de disco. Fechar remove o snapshot e desconta seu custo lógico; preserva a seleção ao fechar outro arquivo, escolhe o próximo ou anterior ao fechar o ativo. Seleção/fechamento usam a guarda da leitura nativa e são recusados durante leitura em curso. A lista é uma leitura do mutex da sessão. A resposta pode incluir o HTML ativo mesmo quando ele não mudou; revisar custo de IPC e memória na etapa 08.

A abertura posterior passa a emitir notificação fixa `changed:true`, sem HTML interpolado; o frontend confiável consulta a sessão. O slot pendente contém apenas um booleano; apresentações intermediárias podem ser coalescidas, mas entradas Rust não desaparecem por isso. O painel mantém somente metadados de apresentação e textos dos sumários já exibidos; se uma entrada ainda não foi apresentada por coalescência, expandi-la primeiro seleciona o documento para obter seu sumário. Um único iframe visível e seu sumário vivo reutilizam o fluxo de renderização, com substituição transacional da apresentação na medida suportada pela rotina existente. O Rust registra seleção antes da confirmação visual; falha do iframe pode deixar uma seleção pendente de reconciliação até nova ação/abertura. Sem persistência, mudança de CSP, sandbox, consentimentos ou dependências. Pesquisa é reaplicada ao documento ativo; rolagem e estado individual da pesquisa permanecem 05.3c.


## Etapa 05.3c — Estado visual por documento

`reading-state.ts` guarda somente dados de apresentação no frontend confiável, por ID não reutilizado da sessão Rust. Captura a rolagem do leitor anterior no commit do novo iframe, restaura details, aplica zoom global, recupera pesquisa e restaura rolagem após atualizar painel. O sumário recalcula a seção ativa pela geometria. Mesmo layout: offset em pixels limitado à extensão; largura/zoom diferente: progresso proporcional. Mudanças de layout tardias podem alterar a posição. O estado não contém conteúdo, caminhos ou permissões; detalhes limitados a 4096 por documento. IDs fechados são descartados, boas-vindas nunca é registrada.

`search.ts` mantém termo, visibilidade e índice selecionado por documento através de snapshots visuais. Recalcula via IPC existente, descarta respostas obsoletas por revisão, restaura marca ativa sem scroll ou abertura de details. Busca nova/navegação explícita mantêm scroll existente; clique em tópico tem precedência sobre a restauração assíncrona de destaques. Não persistir, alterar Rust, IPC, CSP, sandbox ou lockfiles.

## Etapa 05.4 — Cópia de código

O frontend confiável acrescenta controles de cópia a `pre > code` depois da apresentação sanitizada. O botão usa o `textContent` do código (inclusive texto dentro de marcas de pesquisa), com gesto confiável e guarda do leitor ativo. A transferência é somente de texto plano; não usa HTML, caminhos, IPC ou rede. A seleção temporária de um textarea no pai confiável permite tentar o comando síncrono de cópia; se falhar, tentar a API Clipboard moderna quando disponível. Remover o campo e restaurar foco, apresentar resultado informado pela API, descartar feedback e timers de leitores substituídos. A pesquisa ignora a barra de cópia; CSS impede sua seleção direta. Limites de 1000 controles e 4 Mi unidades UTF-16 por cópia. Não interceptar a seleção normal, nem ampliar CSP/sandbox. A compatibilidade do clipboard precisa ser medida na WebView nativa; se bloqueado, informar falha e manter seleção manual.

## Etapa 06.1 — Realce sintático

Pulldown-cmark → IDs de títulos → `highlight::color_blocks` → HTML → `security::sanitize` → leitor existente. Somente blocos cercados com linguagem explícita reconhecida; SyntaxSet incorporado compartilhado, estado de parsing local por bloco. Escapar o texto original e gerar spans com classes de cor finitas; Ammonia permite apenas os valores exatos dessas classes em span. A entrada HTML pode usar as mesmas classes inertes, sem acesso a controles. CSS escopado a `pre > code`, quatro paletas, sem novos scripts, IPC, permissões ou acesso a recursos. Limites e fallback em AGENTS V34. O frontend continua responsável pela apresentação, pesquisa no DOM e cópia de textContent. Rótulo de linguagem integrado na 06.2.

## Etapa 06.2 — Metadados de linguagem

`highlight::language_class` normaliza o primeiro token declarado da cerca para uma classe literal de lista finita, sem depender do resultado do realce. O HTML colorido inclui essa classe em code; no fallback, Ammonia normaliza a classe de linguagem produzida pelo pulldown-cmark. A política de code aceita somente um valor canônico ou alias conhecido; span mantém a política anterior de cores. O frontend confiável lê a classe sanitizada, cria rótulo via textContent na barra de cópia e usa Código na ausência de metadados. O rótulo não é evidência de gramática disponível ou tipo real do conteúdo; HTML permitido pode fornecer as mesmas classes inertes. A pesquisa ignora a barra inteira e a cópia usa apenas code.textContent. Sem mudança de dependências, IPC, isolamento ou orçamento de realce.


## Hotfix 06.2.1 — Controles de cópia no pai confiável

A disposição visual dos cabeçalhos permanece dentro do leitor, com rótulo de linguagem e slot inerte. Os botões reais ficam em uma camada recortada da interface confiável, acima do iframe. A geometria é medida no DOM e sincronizada no pai, sem depender de entrega de eventos pelo frame scriptless; a camada ignora interações fora dos botões. Slots ocultos ou parcialmente recortados não recebem botão visível. O clique exige gesto confiável, leitor ativo, slot visível e coordenadas coerentes. Texto, buffer temporário, tentativa síncrona e fallback de clipboard mantêm os limites anteriores. A camada, animação, listeners e timers são descartados ao substituir o leitor. Sem mudanças de isolamento, IPC ou Rust; custo de sincronização e clipboard real pendentes de avaliação. Hipótese de compatibilidade: https://bugs.webkit.org/show_bug.cgi?id=218086 .

## Etapa 06.3 — Alertas Markdown

A opção `ENABLE_GFM` do pulldown-cmark 0.13.4 reconhece blockquotes tipados. `alerts::decorate` substitui apenas a abertura e o fechamento desses eventos por HTML constante, incluindo rótulo textual; o conteúdo interno continua no pipeline de IDs, realce sintático e sanitização. A política Ammonia aceita cinco classes de apresentação em blockquote e uma em p, por igualdade exata. HTML permitido pode usar os mesmos estilos, que não representam mensagens confiáveis do aplicativo. CSS local fornece cor, borda e símbolos decorativos, sem SVG ou novos recursos. Os rótulos fazem parte do texto pesquisável e selecionável do documento; a cópia de código continua restrita ao código. Sem mudança no frontend confiável, IPC, CSP, sandbox, permissões ou dependências. O reconhecimento segue a extensão do parser; não promete equivalência integral com a renderização GitHub.

## Etapa 06.4 — Apresentação de conteúdo rico

Somente `viewer.css` muda em runtime. A tabela continua sendo uma tabela nativa dentro do wrapper `.table-scroll` focável criado pelo frontend confiável; células com largura mínima relativa e alinhamento preservado pelas classes finitas já existentes. Listas mantêm marcadores e numeração nativos; checklists são texto gerado em Rust, não inputs. Citações comuns são diferenciadas de alertas sem modificar classes semânticas. Details usa comportamento nativo, sem eventos novos. A tipografia de HTML permitido é refinada sem ampliar a allowlist ou modificar o sanitizador. O layout geral aplica-se apenas a `#markdown-content`, evitando padding duplicado em article incorporado. Não alterar cópia, busca, estado de leitura, IPC, isolamento ou perfil gráfico.

## Etapa 06.5 — Revisão integrada

Apenas CSS muda em runtime: token de acento textual do leitor e texto do botão Copiar no Arkh Light, além da cor verde dos estilos HTML finitos em temas claros. O acento global e o pipeline Rust permanecem intactos. A fixture integrada e os testes de regressão exercitam composição de alertas, realce, tabelas, details, pesquisa e cópia; os testes Rust acrescentados usam o renderizador existente e não alteram a allowlist. A revisão não comprova segurança integral, limites de tempo do Syntect ou estabilidade nativa. Medir o custo da camada de cópia e revisar entradas adversariais na etapa 08; auditoria de licenças e distribuição nas etapas 09/10.

## Etapa 07.1 — Preferências locais

`settings.rs` é um módulo Rust sem dependências adicionais. No setup do processo principal, Tauri resolve seu diretório de configurações e registra `SettingsStore`. A leitura inicial é limitada e não escreve; qualquer erro é reportado por categoria sem caminhos ou conteúdo e não interrompe o aplicativo. O store disponibiliza `load` e `save` somente para Rust, não como comandos. O arquivo tem esquema versionado e valores finitos, sem caminhos de documentos ou consentimentos. A gravação é preparada para uso explícito futuro, serializada por store e baseada em arquivo temporário exclusivo seguido de rename. Não é uma garantia contra corridas entre processos ou falta de energia. Ver `docs/SETTINGS.md`. Nenhuma mudança em UI, CSP, sandbox, capability, perfis de registro ou lockfiles; a aplicação efetiva das preferências fica para 07.3 após a interface 07.2.

## Etapa 07.2 — Interface de configurações

`settings-ui.ts` implementa somente apresentação na janela confiável. A seleção de tema passa pela mesma função usada pela barra inferior; o controlador de zoom expõe leitura e ajuste finito, mantendo escala do leitor e progresso aproximado. A interface usa controles HTML nativos e CSS com prévias estáticas das quatro paletas. Modais tornam o fundo inert, protegem ações do leitor e adiam sincronização de documentos nativos até fechamento, sem alterar o menu Rust. Não há acesso ao store ou novo IPC nesta etapa. O arquivo `settings.conf`, CSP, sandbox, capabilities, perfis de registro e lockfiles ficam intactos.

## Etapa 07.3 — Integração persistente

`settings_commands.rs` expõe apenas `get_settings()` e `save_settings(theme, zoom)` na capability main; parâmetros finitos e validados no Rust, sem paths. O I/O continua em `SettingsStore` e roda em worker bloqueante, não na thread da interface. O setup registra o store sem leitura duplicada. O coordenador confiável `preferences.ts` valida a resposta, restaura tema/zoom antes do primeiro documento sem gravação, serializa IPC de escrita, retém o último snapshot desejado e reporta sucesso somente quando confirmado. Erro de leitura desabilita persistência até reinício; erro de escrita permite retry sem perder a preferência visual. Não bloquear encerramento: aguardar confirmação antes de fechar. Não há storage no iframe/WebView, nova biblioteca, comando de disco genérico ou mudanças nos perfis gráficos.

## Etapa 07.4 — Perfil gráfico Linux

`main.rs` prepara o ambiente antes de executar o núcleo Tauri apenas em Linux. O perfil finito salvo em `graphics.conf` é lido com limite de tamanho e validado; `ARKHMD_GRAPHICS_OVERRIDE` finito tem precedência para recuperação, seguido do perfil salvo, depois ambiente herdado. Quando necessário, `CommandExt::exec` reexecuta o caminho absoluto do próprio binário com argv, cwd e PID preservados e marcador de PID para impedir repetição. Não altera o ambiente global do processo em execução nem executa shell; falha de reexec preserva o ambiente original. `SettingsStore` reutiliza o mutex e a validação de disco; a UI salva somente o perfil escolhido, nunca caminhos. IPC `get_graphics`/`save_graphics` específicos e sem reinício programático. Ver `docs/LINUX-GRAPHICS.md`; comportamento em pacotes e WebKitGTK ainda depende de homologação.

## Etapa 07.5 — Histórico local

`RecentStore` em Rust carrega metadados de `recent.conf` e registra apenas aberturas nativas bem-sucedidas. Mutex e gravação por substituição preservam a última lista confirmada. `open_recent` resolve ID em Rust sob a guarda serializada de abertura e reutiliza `open_in_session`; não recebe caminho. Cinco comandos específicos (listar, abrir, remover, limpar, ativar/desativar) não dão acesso genérico ao disco. O pai confiável mostra nome/pasta como texto, fora do iframe; histórico não participa da pesquisa/cópia. Não restaura automaticamente documentos ou autorizações.

## Etapa 07.6a — Alterações externas e recarga manual

O estado Rust guarda um fingerprint de metadados por snapshot nativo. `check_document_change(id)` resolve apenas o ID ativo e consulta metadados em worker, sem ler Markdown ou recursos; o frontend confiável agenda uma consulta por vez, a cada três segundos, e descarta respostas antigas. `reload_document(id)` reutiliza a guarda e o leitor nativo, incluindo todas as autorizações de imagens, verifica identidade e metadados antes/depois e substitui somente o snapshot ativo se couber no orçamento. Não adiciona histórico, não altera o arquivo original. A detecção é heurística e não garante consistência contra corridas locais ou metadados de baixa resolução. O pai confiável recria o leitor isolado, preserva pesquisa e posição aproximada, e atualiza sumário; details retornam ao estado do novo documento. Recarga automática fica para 07.6b.


## Etapa 07.6b — Recarga automática opt-in

`settings/reload.rs` armazena a preferência finita em arquivo separado. `auto_reload_commands.rs` expõe somente consulta, gravação booleana e recarga automática por ID ativo. O worker Rust verifica a preferência persistida, guarda de sessão, identidade e metadados, lê o Markdown limitado e recusa eventos de imagem ou HTML bruto do parser. A recarga automática usa o renderer sanitizado sem recursos (`None, None`), sem consentimentos ou rede, e mantém o orçamento da sessão. `reload-preference.ts` apresenta a escolha confirmada; `reload.ts` agenda apenas uma tentativa por transição para changed e mantém aviso manual se recusada/falhar. Reutiliza recarga/estado de leitura da 07.6a; sem foco programático no botão após recarga automática. A detecção continua heurística.

## Etapa 07.7 — Sessão persistente

`settings/reading_session.rs` usa SettingsStore e o arquivo fixo session.conf. `session.rs` é autoridade dos caminhos, ordem, ativo e posições associadas a IDs vivos; `reading_session_commands.rs` valida a lista inteira de IDs/progressos antes de salvar. A apresentação confiável usa `session-restore.ts` para serialização de IPC e progresso proporcional; estados de pesquisa/details continuam exclusivamente em memória. O fluxo inicial sem argumento restaura os documentos em worker, sob a guarda nativa, revalidando arquivos e executando o renderer sem escopos de recursos. Nenhuma abertura de URL, diálogo de consentimento ou registro de recente nessa via; recarga manual preserva as autorizações existentes. Abertura explícita tem precedência. Capabilities ampliadas apenas pelos três comandos de sessão específicos. O fechamento normal faz uma última tentativa de gravar o estado Rust, sem esperar nova medição DOM nem impedir saída; I/O final é síncrono e pode atrasar o fechamento. Não relaxar CSP ou sandbox. Preservar limites de sessão e auditoria futura de desempenho.

## Etapa 07.8 — Revisão integrada

O coordenador confiável `session-restore.ts` distingue falha de política de falha de posição. Mantém a última escolha confirmada e o valor solicitado pendente de retry explícito, suspendendo checkpoints periódicos até a confirmação da política. Nenhum novo IPC, formato, Rust ou permissão. O fechamento Rust continua usando a política persistida; erro de transporte pode deixar disco desconhecido. O roteiro integrado de homologação está em `docs/VALIDATION.md`.


## Etapa 08.3 — Propriedade do snapshot e inicialização

As descrições históricas de retorno de HTML em 04.3.1/05.3a são substituídas: `Documents::insert` recebe o payload owned e retorna sucesso sem clone; `select` muda o índice e devolve bool. A cópia owned de `snapshot()` permanece na fronteira do IPC, mantendo formato da lista de documentos e dos retornos de seleção/recarga/fechamento. `render_example` continua sem argumentos, mas agora devolve apenas aviso opcional. `list_documents` fornece o HTML inicial depois de carregar a sessão e as posições; a página de boas-vindas é renderizada nessa resposta, não antes. A recuperação não cria snapshots intermediários e não lê imagens. Os limites lógicos, identificadores, permissões e persistência permanecem. Não há garantia de RSS menor após liberar entradas; a WebView, o alocador e respostas em trânsito podem reter memória.

## Etapa 08.5 — Revisão da superfície de segurança (V53)

As descrições históricas de `render_document` nas etapas 04.x não se aplicam mais ao runtime: removido o comando legado e sua permissão; abertura exclusivamente pelos fluxos nativos já existentes. O helper pathless é somente de teste/benchmark. CSS finito passa a reter no máximo uma declaração válida por propriedade (última válida), mantendo a apresentação anterior. CSP, sandbox, hooks de navegação e consentimentos permanecem inalterados. Inventário atualizado dos 24 comandos, fronteiras e pendências em `docs/SECURITY.md`.


## Etapa 08.6 — Proteção adicional de recursos (V54)

`file_guard.rs` compartilha verificação de tipo e metadados entre leituras de documento, imagens e configurações. O escopo de imagens locais mantém a contenção e rejeita múltiplos hardlinks Unix. Filtros raster comuns locais/remotos percorrem estruturas PNG, GIF e WebP e recusam animação; JPEG mantém o filtro de dimensões. A política remota rejeita também home.arpa, portas DNS divergentes e cabeçalhos ambíguos. Sem mudanças de IPC, CSP, sandbox, formato de preferências ou frontend. Limitações de corridas, decodificação e rede em docs/SECURITY.md.
