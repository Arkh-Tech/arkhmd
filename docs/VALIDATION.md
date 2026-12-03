# Validação da entrega — Etapa 01

Ambiente de geração: Linux, Node 22.16.0, npm 10.9.2, TypeScript 5.8.3 já instalado. Sem rustc, cargo, WebKitGTK 4.1 ou GTK 3 disponíveis.

- `npm run check`: aprovado.
- `npm run build`: aprovado usando o TypeScript 5.8.3 existente, disponibilizado temporariamente no diretório node_modules.
- `npm test`: 2 testes aprovados (temas válidos e inválidos).
- `npm install --package-lock-only`: não concluído; DNS do registry indisponível e cache insuficiente. `package-lock.json` não gerado. `Cargo.lock` não gerado por ausência do Cargo. Ambos devem ser gerados e revisados localmente.
- Teste visual automatizado no Chromium: não concluído. O executável padrão do Playwright está ausente; o Chromium do sistema bloqueou a navegação local por política administrativa. Não há captura validada nem aprovação de interface visual.
- Compilação Rust, fmt, Clippy, testes nativos e execução Tauri: não executados. Linux/Windows/macOS não homologados.
- O identificador, ícone provisório, dimensões de janela, TypeScript e CLI fixados são decisões iniciais sujeitas à revisão. Nenhum repositório remoto criado, nenhum binário publicado.

A primeira validação local deve conferir a janela nativa, quatro temas, sidebar, links de âncora, rolagem, foco e redimensionamento. O botão Abrir deve permanecer desabilitado, e nenhum documento externo deve ser carregado nesta etapa.


## Etapa 02 — Entrega para homologação

Base: ZIP original da Etapa 01, não a árvore local posterior à homologação. Captura do responsável confirma lançamento da janela na Etapa 01; não confirma todos os testes. Lockfiles locais não foram enviados, portanto não estão no patch. Atualizar apenas a resolução necessária, preservando os arquivos existentes. Não executar `cargo update` nem apagar lockfiles. O npm precisa instalar a API 2.13.0.

Ambiente de geração: Node 22.16.0, TypeScript 5.8.3; sem Cargo/rustc/WebKitGTK e sem DNS para o registry npm. `npm run check` aprovado; compilação TypeScript isolada aprovada; `npm test` 4/4 após compilação TS. Build completo não executado com sucesso porque o módulo Tauri JS não está instalado. Testes Rust, fmt, check, Clippy e execução nativa pendentes. Nenhuma certificação de segurança ou compatibilidade multiplataforma.

Após aplicar o patch, executar `npm install`, `npm run check`, `npm run build`, `npm test` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` (sem `--locked` apenas na primeira resolução das novas dependências). Revisar ambos os lockfiles; executar as verificações com `--locked` depois. Executar `cargo fmt --manifest-path src-tauri/Cargo.toml --all`, revisar o diff e `npm run dev`.

Checklist manual: exemplo convertido aparece, cabeçalhos e sumário correspondem, navegação e sidebar funcionam, os quatro temas propagam ao iframe, tabelas estreitas e código rolam, detalhes expandem, símbolos de tarefas não são editáveis, texto pode ser selecionado, botão Abrir segue desabilitado, não há mensagens de erro IPC/CSP na inicialização. Rodar testes Rust e revisar seus resultados antes de importar arquivos externos. Na próxima etapa, exportar fontes e lockfiles reais após fmt.


## Etapa 03 — Entrega para homologação

Base reconstruída: ZIP original da Etapa 01 + patch original da Etapa 02, aplicado sem conflitos. Não foram fornecidos os lockfiles nem correções locais posteriores. Não há alteração de Rust, dependências, permissões, CSP, ícones ou versão. O patch não deve alterar os lockfiles.

Ambiente: Linux, Node 22.16.0, npm 10.9.2, TypeScript 5.8.3 global. `npm run check` aprovado; `tsc -p tsconfig.json` aprovado; `npm test` 8/8 aprovados (4 existentes e 4 novos). `npm run build` bloqueado por dependências npm locais ausentes; compilação Rust e execução nativa não realizadas (sem Cargo). Os testes unitários não validam layout, scroll, integração DOM ou WebKitGTK.

Checklist local: executar `npm ci` caso necessário, `npm run check`, `npm run build`, `npm test`, `npm run dev`; conferir os quatro temas, sumário aberto/fechado, seção atual durante rolagem, navegação para títulos dentro de detalhes, contagem, Escape e retorno de foco, redimensionamento para 740px ou menos, rolagem horizontal por teclado nas tabelas e blocos de código, seleção de texto e status de carregamento. Manter o botão Abrir indisponível; nenhuma importação externa. Conferir console e executar os testes Rust pendentes da etapa anterior antes de habilitar documentos externos.


## Etapa 03.1 — Correção e diagnóstico

A captura do responsável confirma que `WEBKIT_DISABLE_COMPOSITING_MODE=1 npm run dev` permite exibir a interface no seu ambiente, mas o documento não carrega. A mensagem anterior agrupava erros IPC e erros do iframe. O build também copiava somente core.js, sem preservar seus possíveis imports relativos. Esta atualização preserva a árvore JavaScript do pacote instalado, sem mudar versões, permissões ou CSP; a causa específica do erro Markdown ainda não foi confirmada.

Executar `npm run build`, `npm test` e `npm run dev:linux:compat`. O comando de compatibilidade é opcional e destinado ao Linux; pode reduzir desempenho gráfico. Conferir se o exemplo e o sumário aparecem. Se não, registrar a nova mensagem e o console da WebView. A distribuição não é alterada.

Base: ZIP Etapa 01 + patches 02 e 03. Lockfiles e alterações locais não fornecidos. Testes locais do TypeScript e da cópia de módulos com fixture sintético; pacote npm real e janela nativa não disponíveis neste ambiente.


## Etapa 03.2 — Alternativa de inicialização

Capturas do responsável: no Arch Linux com KDE/Wayland, AMDGPU (RX 6700) e WebKitGTK 2.54.3-1, o modo convencional apresentou tela branca intermitente mesmo com variáveis de composição/DMA-BUF e X11. `--no-dev-server` sem a feature necessária apresentou `asset not found: index.html`. `npm run desktop:build` seguido do executável release e `npm run build` seguido de `cargo run --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol` exibiram a interface e o exemplo Markdown em testes individuais. Não há confirmação de estabilidade em cinco execuções nem diagnóstico definitivo.

`npm run dev:local` encadeia exatamente os comandos debug testados, sem alterar dependências, lockfiles, permissões ou configurações gráficas. O segundo comando não roda se o build falhar. Sem hot reload: fechar a janela e executar novamente depois de alterações. Validar cinco aberturas independentes, repetir após modificar um recurso do frontend e confirmar que a alteração aparece; revisar também release, temas, sumário, HTML e testes Rust pendentes.

Base reconstruída a partir do ZIP 01 e patches 02, 03 e 03.1; sem lockfiles ou correções locais posteriores. Neste ambiente não há Cargo/WebKitGTK nem pacote Tauri JS instalado; não houve compilação ou execução nativa. Validação do encadeamento com comandos simulados e do patch não substitui testes reais.

Verificações executadas para 03.2: `npm run check`, `tsc -p tsconfig.json` (5.8.3), `npm test` (9/9), encadeamento npm com build/Cargo simulados (sucesso e falha do build, sem chamar Cargo após falha), `git diff --check` e aplicação/reversão do patch em cópia limpa. Build completo e execução nativa não realizados neste ambiente.


## Etapa 04.1 — Validação local pendente

- `npm run check`, `npm run build`, `npm test`; executar formatação e check/test/clippy Rust com os lockfiles existentes conforme AGENTS.md.
- `npm run dev:local`: abrir `README.pt-BR.md` e `AGENTS.md`, conferir títulos, tabelas, HTML permitido, nome do arquivo, sumário e os quatro temas.
- Testar Ctrl+O com foco na toolbar, sumário e no documento; Cmd+O no macOS. Cancelar o seletor sem perder conteúdo. Arrastar um arquivo no cabeçalho e na área do iframe, inclusive após abrir outro arquivo. Drop de URL/texto não deve navegar; múltiplos arquivos devem ser rejeitados.
- Abrir arquivo vazio, com BOM, Unicode, extensão em maiúsculas; rejeitar extensão inválida, conteúdo UTF-8 inválido, NUL e entrada acima de 2 MiB, preservando documento anterior.
- Abrir `src-tauri/examples/security-check.md`: verificar formatação segura, ausência de scripts, imagens, links navegáveis, popups e requisições remotas. Testar clique e teclado nos elementos visíveis. Não considerar isso uma auditoria de segurança completa.
- Conferir que o arquivo original não foi alterado, comparando SHA-256 antes/depois. Repetir inicializações conforme Etapa 03.2. Validar o seletor e drag and drop no Linux, Windows e macOS separadamente.

## Script de validação (V5)

- `bash scripts/validate.sh --no-run`: verifica versões, dependências locais, rustfmt, TypeScript, build, testes frontend, Cargo check/test e Clippy com warnings como erros. Para aplicar rustfmt explicitamente, acrescente `--fix-format`. Sem `--no-run`, inicia o debug local após os testes, reutilizando dist.
- A primeira falha interrompe o fluxo e retorna código diferente de zero. Sem instalação automática, sem alterações de permissões ou flags gráficas. A homologação manual da Etapa 04.1 permanece necessária.

## Etapa 04.1.1 — Regressões de teclado e arraste

O responsável confirmou que Abrir funciona, mas Ctrl+O não abre o seletor e o drop substitui a janela por Markdown bruto com caracteres incorretos. Testar novamente com `bash scripts/validate.sh --fix-format`, sem atualizar dependências. Testar Ctrl+O logo ao iniciar e com foco na toolbar, sumário e texto selecionado no iframe; Cmd+O no macOS. Cancelar sem perder o documento. Soltar Markdown UTF-8 com acentos sobre a toolbar e o iframe, conferir o sumário e a janela íntegra; repetir após abrir outro documento. Soltar diretório, link simbólico, arquivos múltiplos, extensão inválida, URL/texto e arquivo acima do limite; a janela não deve navegar. Repetir o fixture de segurança. Se o seletor por teclado não abrir, registrar foco e plataforma; se o drop não abrir, registrar se a janela foi preservada. Não confundir aprovação de testes unitários com homologação nativa.

Base: exportação 03.2 com patches V3, 04.1 e validação V5. TypeScript e testes frontend executados; Cargo e janela nativa indisponíveis neste ambiente.

## Etapa 04.1.2 — Diagnóstico e correção do arraste nativo

- O responsável confirmou Ctrl+O nas barras, mas não no iframe, e ausência de ação ao soltar arquivos. WebKit bug 218086 documenta bloqueio de listeners registrados pelo pai em iframe sem scripts; não habilitar scripts. Proposta pendente de autorização: diálogo nativo e atalho de janela, sem depender do iframe.
- Tratar drop de WebviewWindow pelo evento WindowEvent::DragDrop, mantendo a leitura limitada e o bloqueio de navegação. Registrar somente número de arquivos e estado do encaminhamento no terminal, sem caminhos/conteúdo. Testar drop sobre toolbar e leitor, arquivo inválido e múltiplos; se não abrir, registrar se aparece `native window drop` e `native drop delivery scheduled`. A entrega não comprova a correção nativa nem corrige Ctrl+O no iframe.
- Gerar patch sobre a árvore local formatada. Não forçar patches nem descartar alterações. Se houver divergência além da formatação no trecho esperado, interromper e exportar a base atual.

## Etapa 04.1.3 — Validação nativa

- Conferir Rust >= 1.94, resolver apenas a nova dependência com Cargo sem `--locked` após `npm run build`, revisar Cargo.lock e executar `bash scripts/validate.sh --fix-format`. Não atualizar npm nem apagar lockfiles.
- Testar botão Abrir, menu Arquivo > Abrir, Ctrl+O (Cmd+O no macOS) com foco nas barras, texto selecionado e blocos de código, cancelamento, repetição rápida, arquivo UTF-8 e extensão inválida. Confirmar que somente uma janela de seleção aparece e o documento anterior é preservado em caso de erro.
- Testar arraste na toolbar e leitor, arquivos inválidos e múltiplos; conferir diagnósticos da etapa 04.1.2. Registrar falhas separadamente.
- Confirmar CSP e permissões: somente comandos próprios na janela main; nenhum caminho recebido do frontend, nenhum script no leitor. Testes estáticos de integração não substituem homologação nativa.

## Etapa 04.2.1 — Âncoras internas

O responsável confirmou Ctrl+O e arraste após 04.1.3 no Arch Linux. Executar `bash scripts/validate.sh --fix-format` com os lockfiles locais já resolvidos. Abrir `src-tauri/examples/anchors-check.md` e testar links para títulos com acentos, percent-encoding, títulos repetidos, ID HTML e retorno ao início. Confirmar que a janela não recarrega nem perde o sumário; repetir nos quatro temas e verificar foco de teclado. Links externos, caminhos relativos, `javascript:`, URLs relativas ao protocolo e fragmentos inválidos devem permanecer texto não navegável. Repetir o fixture de segurança e a abertura via botão, menu, Ctrl+O e arraste. Navegação para seção em details fechado depende do comportamento da WebView e deve ser verificada separadamente.

Base reconstruída a partir da exportação 03.2 e patches até V8. O lockfile exportado é anterior ao plugin dialog; preserve a resolução local do usuário. Testes Rust e execução nativa não disponíveis no ambiente de entrega.

## Etapa 04.2.2a — Destinos externos

Base: exportação real com AGENTS V9 e lockfile do diálogo, mais hotfix 04.2.1 confirmado. O responsável confirmou build e âncoras. Executar `bash scripts/validate.sh --fix-format`, abrir `src-tauri/examples/external-links-check.md`, clicar nos links Markdown e HTML, confirmar que os duplicados levam ao mesmo destino e que os endereços podem ser copiados. URLs proibidas não devem ter href; nenhuma conexão ou abertura de navegador. Repetir os fixtures anteriores (HTTP/HTTPS agora têm catálogo local), os quatro temas, Ctrl+O e drop. Testes Rust cobrem validação, limites, escaping e namespaces; não afirmar que passaram antes de executá-los.

## Etapa 04.2.2b — Opener oficial

Base: ZIP com 04.2.1/V9 e Cargo.lock do Dialog, hotfix 04.2.1 e patch 04.2.2a/V10 aplicados em cópia. O responsável autorizou Opener; homologação 04.2.2a não confirmada. Resolver a nova dependência uma vez sem `--locked`, revisar o diff do Cargo.lock, manter package-lock.json e executar `bash scripts/validate.sh --fix-format`. A permissão `allow-open-external-link` será gerada pelo build Rust (revisar arquivo gerado). Testes automatizados frontend verificam formato da resposta e integração estática, não a abertura real.

- Abrir `src-tauri/examples/external-links-check.md`; conferir duas opções únicas, links Markdown/HTML fragmentários, texto copiável e destinos proibidos ausentes da lista. Nenhum navegador deve abrir ao carregar, trocar documento ou clicar no link dentro do iframe.
- Selecionar HTTPS e clicar Abrir no navegador; o diálogo deve mostrar a URL completa. Cancelar e conferir que nada abriu. Repetir, confirmar e verificar que o navegador padrão recebe a URL, sem substituir a janela ArkhMD. Repetir HTTP.
- Conferir mensagens de cancelamento/erro, impedir confirmações concorrentes, trocar para documento sem links (barra desaparece), voltar para documento com links e testar nos quatro temas. Cancelar seletor de arquivos e testar abertura inválida (documento anterior e catálogo preservados).
- Repetir âncoras, Ctrl+O dentro do documento, arraste, fixture de segurança e inicialização dev:local. Verificar ausência de permissões `opener:*`, de JS injetado pelo plugin e de novas requisições WebView. Avaliar Linux, Windows e macOS separadamente. Não afirmar homologação de segurança, Rust ou nativa sem executar os testes correspondentes.


## Etapa 04.2.2c — Confirmação por link

Após confirmação do funcionamento da 04.2.2b pelo responsável, aplicar o patch e preservar ambos os lockfiles. Executar `bash scripts/validate.sh --fix-format`. Abrir `src-tauri/examples/external-links-check.md`: não deve existir barra permanente; clicar e pressionar Enter sobre cada link, conferir URL no diálogo, cancelar, repetir o mesmo link e confirmar. Testar âncoras, posição da rolagem, documento sem links, troca de documento, foco, Ctrl+O e arraste. Conferir que não há diálogo ao carregar ou trocar o documento e que links proibidos não provocam solicitação. Se a restauração do fragmento não funcionar na WebView, o catálogo deve ficar copiável; repetir o link após navegar para outra âncora. O teste automatizado de roteamento não equivale à homologação nativa.


## Etapa 04.2.3 — Imagens locais

Base: exportação real `arkhmd-source.zip` (69 arquivos) com AGENTS V12 e ambos os lockfiles atualizados; o responsável confirmou 04.2.2c. Aplicar patch sem resolver novas dependências, preservar lockfiles e executar `bash scripts/validate.sh --fix-format`. Abrir `src-tauri/examples/local-images-check.md` por Abrir, Ctrl+O e arraste. Cancelar a autorização: texto, sumário e links permanecem disponíveis, nenhuma imagem local carregada. Reabrir e confirmar: PNG, JPEG, GIF, WebP estático, nome com espaço e acento, imagem HTML reduzida e imagem em details aparecem. Conferir tamanho responsivo e quatro temas. Testar arquivo sem imagem (sem confirmação), imagem ausente, extensão/tipo incompatíveis, limites, SVG, caminhos absolutos e travessia, symlink/Windows junction, data URL de entrada, srcset remoto e eventos; nenhuma imagem remota ou recurso não autorizado pode carregar. Testar também âncoras, abertura externa, cancelamento de diálogo e troca de documento. A autorização vale somente para a abertura corrente e não persiste.

Rust: testes novos de decodificação de caminho, cabeçalhos, base64, limites, autorização, symlinks e sanitização com escopo. Frontend: testes estáticos do novo fluxo nativo, isolamento e CSP; não equivalem a testes de imagem ou segurança nativos. Neste ambiente TypeScript 5.8.3 e 22 testes frontend executados com transpile local; Cargo/rustfmt/Clippy e WebView nativa indisponíveis. A política de imagens precisa de homologação; cabeçalhos não validam a imagem inteira ou todos os frames. Testar também documentos maiores e a capacidade do evento nativo com data URLs.

## Etapa 04.2.4 — Imagens remotas

Base: ZIP V12 e patch 04.2.3/V13 aplicado conforme confirmação do responsável; rustfmt local pode exigir gerador. Resolver Cargo.lock uma vez com `npm run build` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol`; revisar os novos pacotes (reqwest série 0.12 e transitivas) e pins preservados. Executar `bash scripts/validate.sh --fix-format`. Abrir `examples/remote-images-check.md`: cancelar e confirmar separadamente rede/local; conferir que não há DNS ou HTTP antes da aprovação, somente domínios listados e dados raster, repetir a abertura, negar novamente, testar offline, imagens Markdown/HTML e locais, sumário, Ctrl+O, arraste e Opener. As URLs públicas do exemplo dependem de disponibilidade e respostas diretas. Testar em ambiente de rede controlado respostas 3xx, DNS misto/privado, certificado inválido, tamanho excessivo, resposta lenta, SVG com MIME disfarçado, IPv6, proxy de ambiente e porta alternativa; não usar endpoints privados reais como teste fora de ambiente autorizado. Confirmar que nenhuma requisição segue redirecionamentos, nenhum endereço privado é conectado e nenhum dado de credenciais é enviado. A verificação estática e os testes Rust sem rede não comprovam o comportamento de conexão.

Não declarar homologação de segurança ou multiplataforma antes dos testes nativos. O ambiente de geração do patch não possui Cargo/rustfmt nem dependências npm completas; resolução, compilação, Clippy, testes Rust e rede real continuam pendentes.

## Etapa 04.3.1 — Entrega para homologação

Base: ZIP real V14 com 80 arquivos, lockfile HTTP resolvido; responsável confirmou 04.2.4 no Arch. Ambos os lockfiles, dependências e capabilities preservados. TypeScript 5.8.3: check e compilação isolada aprovados; 26 testes Node aprovados (incluem verificações estáticas). Quatro testes Python de registro Linux aprovados em diretórios temporários, sem alterar o menu real. `desktop-file-validate` não está disponível no ambiente; teste do registro com KDE real pendente. Build completo depende do pacote npm Tauri ausente; Rust/Cargo/rustfmt/Clippy e janela nativa não disponíveis aqui. Testes Rust de argumentos e consumo único adicionados, não executados.

Homologar: validar e compilar; abrir binário sem argumento, com caminho absoluto/relativo, acentos/espaços, `--`, arquivo inexistente/errado/múltiplo, confirmar fallback e preservação das autorizações de imagens. Registrar por usuário Linux e testar menu/Dolphin Abrir com, conferindo que o leitor padrão não mudou. Verificar Ctrl+O, drop, âncoras e links após abertura inicial, bem como iniciar novamente após fechamento. Não afirmar estabilidade de ações simultâneas, Windows/macOS, associação do instalador ou instância única.

## Etapa 04.3.1b — Ícone

Base: exportação real de 84 arquivos com AGENTS V16. Layout e modal Sobre aprovados pelo responsável; conceito 01 do ícone aprovado. SVG próprio redesenhado com geometria vetorial, sem fontes ou recursos externos; PNG RGBA, ICO de 16 a 256 px e ICNS de 16 a 1024 px gerados a partir do SVG. Conferir o cabeçalho, modal Sobre, menu de aplicativos e barra de tarefas com `npm run dev:local` e `npm run desktop:build`; o registro Linux existente aponta para o mesmo arquivo PNG e não precisa ser alterado. Se o KDE exibir o ícone antigo, atualizar o cache local com `kbuildsycoca6` quando disponível e reabrir a aplicação. Validar Windows e macOS posteriormente. O desenho e a leitura dos arquivos de ícone não equivalem à homologação nativa. Sem alteração de dependências, lockfiles, permissões ou código de runtime.

## Etapa 04.3.2a

Após aplicar o patch, resolver Cargo.lock conforme README e executar `bash scripts/validate.sh --fix-format --no-run`. Fechar todos os processos ArkhMD antes de iniciar; debug/release compartilham identificador. Recompilar release. Testar:

- Abrir sem argumentos; abrir novamente sem arquivo e conferir que não há nova janela nem troca do documento.
- Abrir README.md e CHANGELOG.md sequencialmente pelo Dolphin e por terminal; confirmar mesma janela, restauração ao minimizar e foco quando permitido pelo compositor.
- Executar o binário absoluto a partir de outro diretório com um caminho relativo Markdown; testar espaços e acentos, `--`, extensão inválida, inexistente, symlink, URL e múltiplos argumentos. Verificar preservação do documento.
- Abrir outro arquivo enquanto a primeira inicialização ou a apresentação está pendente; testar pedidos simultâneos durante consentimento de imagens e repetir após concluir. O último pedido pendente pode substituir outro e uma leitura ocupada pode rejeitar o encaminhamento.
- Confirmar Ctrl+O, arraste, imagens locais/remotas e links externos, inclusive cancelamento; não deve haver abertura automática de recursos.
- Confirmar ícone no menu KDE, barra de título, Alt+Tab e gerenciador de tarefas. Validar associação ao arquivo `.desktop`, sem alteração do leitor padrão.
- Fechar e abrir novamente; testar debug e release separadamente. Windows/macOS, D-Bus indisponível e eventos Finder permanecem pendentes.

Testes executados no ambiente de entrega: TypeScript 5.8.3 (compilação direta) e Node 22.16.0, testes estáticos/unitários frontend e Python de registro. Build completo com API npm local, Rust, rustfmt, Cargo.lock e janela nativa não verificados.

## Hotfix 04.3.2a.1 — Ícone KDE

Executar `python3 -m unittest discover -s tests -p 'test_linux_registration.py'` (7 testes isolados aprovados na entrega). Fechar ArkhMD, executar `python3 scripts/register-linux.py --wayland-compat`, `kbuildsycoca6` e reabrir pelo menu. Conferir ícone na decoração e barra de tarefas, ausência de duplicata no menu, abertura repetida e leitor padrão preservado. Verificar que `arkhmd.desktop` é oculto e não anuncia MimeType, e que o registro original permanece igual. Reversão: revisar e remover apenas o alias criado e atualizar cache. Não exige build. Testes KDE e desktop-file-validate pendentes.

Confirmação posterior do responsável: ícone da barra de título correto após 04.3.2a.1 no KDE/Wayland. Não extrapolar para Alt+Tab, barra de tarefas ou outras plataformas sem testes.

## Etapa 04.3.2b — Homologação por plataforma

Em cada plataforma com toolchain e pré-requisitos Tauri já instalados, executar `npm ci` (se necessário), `npm run check`, `npm run build`, `npm test`, e os comandos abaixo. Não resolver novamente dependências nem executar cargo update.

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --manifest-path src-tauri/Cargo.toml --locked --all-targets --features custom-protocol
cargo test --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets --features custom-protocol -- -D warnings
```

- Linux: repetir checklist 04.3.2a/a.1, incluindo abertura inicial, encaminhamento, foco/minimização, ícone e consentimentos. Não registrar novamente se caminhos permanecem iguais.
- Windows (PowerShell, na raiz, após `npm run desktop:build`): executar `& .\src-tauri\target\release\arkhmd.exe (Resolve-Path .\README.md).Path`; em outra execução, abrir CHANGELOG.md na mesma janela. Repetir com arquivo de nome acentuado/espaços, caminho relativo a outro cwd e absoluto; recusar `C:manual.md`, `\manual.md`, URL, múltiplos argumentos, extensão inválida, diretório e symlink. Testar foco, Ctrl+O, drop, ícones e consentimentos. O registro Abrir com do Explorer via instalador ainda não foi implementado.
- macOS: validar argv pelo binário local e Cmd+O/drop. O teste Launch Services requer um `.app` local registrado; após preparar o bundle de teste autorizado na etapa 10, testar `open -a /caminho/ArkhMD.app "$PWD/README.md"` com o processo fechado e novamente aberto (CHANGELOG.md); verificar a mesma janela, foco permitido, espaços, acentos, `%` e `#` no nome, múltiplos arquivos, inválidos e consentimentos. Testar Finder > Abrir com após configuração de associação. Não afirmar suporte a Finder apenas pelo teste do binário CLI.
- Todos: preservar documento exibido se o novo pedido falhar; testar pedidos enquanto inicializando e enquanto a guarda de leitura está ocupada, repetir após erro, fechar/reabrir. Verificar que nenhum caminho é enviado ao IPC e nenhuma imagem é carregada antes da autorização.

Testes adicionados: análise de URLs locais no Rust (Unix), caminhos ambíguos no Windows e verificações estáticas Node. Testes estáticos não executam Launch Services nem transportes IPC. Registrar versões e resultados reais; não anunciar homologação de plataformas sem teste nativo.


## Etapa 04.3.2c — Associação declarativa

O responsável confirmou os dez itens de regressão 04.3.2b no Arch Linux. Para esta etapa, executar `npm test` (inclui testes de metadados, extensão aceita pelo Rust, bundle desativado e ícones) e `python3 -m unittest discover -s tests -p 'test_linux_registration.py'`. Executar `bash scripts/validate.sh --no-run` no ambiente local, com as dependências já instaladas; não alterar os lockfiles. Repetir abertura de um `.md` e um `.markdown` pelo terminal e diálogo nativo, e, se já registrado, pelo Dolphin, com instância aberta e fechada. Confirmar que o documento anterior permanece diante de erro e que a associação padrão não mudou. Não é necessário registrar novamente nem gerar instaladores. Para os testes de pacotes futuros, seguir `docs/FILE-ASSOCIATIONS.md`. Os testes de configuração não provam o funcionamento dos instaladores, do Finder ou do Explorer.
