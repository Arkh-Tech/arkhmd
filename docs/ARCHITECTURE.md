# Arquitetura inicial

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
