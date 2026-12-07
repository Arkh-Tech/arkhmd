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


## Etapa 05.1 — Pesquisa (checklist aprovado pelo responsável no Arch)

Base: exportação real de 87 arquivos, AGENTS V21. Sem mudança de dependências/lockfiles. TypeScript global 5.8.3: checagem e compilação diretas aprovadas; 36/36 Node, 7/7 Python. Teste isolado Chromium com IPC simulado: coleta de texto, deslocamentos UTF-16, destaque atravessando formatação, limpeza, descarte de consulta antiga, expansão de details e fechamento aprovados. Não comprova Rust, Tauri ou WebKitGTK. Módulos npm locais e Cargo/rustfmt ausentes; build completo, testes Rust novos, Clippy e janela nativa não executados.

Executar `bash scripts/validate.sh --fix-format --no-run` e `npm run desktop:build`. Abrir `src-tauri/examples/search-check.md` e verificar:

- Botão Pesquisar e menu Editar; Ctrl+F/Cmd+F com foco no texto, no sumário e na barra de ferramentas. Escape fecha a busca e limpa destaques; não fecha Sobre indevidamente.
- Buscar árvore: resultados com maiúsculas e minúsculas, acentos preservados e posição correta após emoji; Enter/Shift+Enter e setas navegam circularmente. Buscar ArkhMD atravessando formatação; testar tabela, código, details recolhido, `[x]`, aaaa com aa e termo inexistente. Busca literal (sem regex, sem normalização Unicode completa), sem pesquisa de atributos/URLs do catálogo.
- Trocar rapidamente termo e documento durante busca, abrir via Dolphin/instância única e verificar que resultados antigos não aparecem; fechar busca enquanto worker está ativo; limpar campo, usar IME e texto colado. Confirmar rolagem/sumário, seleção/cópia, link interno/externo, imagens e quatro temas.
- Janela mínima (480 px) e ampla; confirmar que toolbar e barra de busca não extrapolam. Abrir arquivo sintético com mais de 1000 ocorrências, conferir indicação + e navegação nas primeiras 1000; observar desempenho com arquivo próximo de 2 MiB. Nenhum benchmark ou homologação multiplataforma foi concluído nesta entrega.

## Hotfix 05.1.1 — Alternância da barra de pesquisa

O responsável confirmou todos os itens da etapa 05.1 no Arch Linux. Validar a alternância com dois cliques, dois Ctrl+F/Cmd+F, abertura pelo botão e fechamento pelo atalho (e vice-versa); confirmar limpeza de destaques, descarte de pesquisa pendente, preservação do termo e foco. Testar também Esc, botão Fechar e modal Sobre.

Nesta entrega: TypeScript global 5.8.3, 37/37 testes Node (controle simulado) e 7/7 Python. Cargo/rustfmt e módulos npm locais indisponíveis; build completo e homologação nativa do hotfix pendentes.

## Etapa 05.2 — Zoom e tamanho do texto

Hotfix 05.1.1 confirmado pelo responsável no Arch Linux. Executar `bash scripts/validate.sh --no-run` e `npm run dev:local`. Usar o exemplo incorporado e `src-tauri/examples/search-check.md`.

- Confirmar 100% inicial; clicar em − e +, testar limites de 80%/160% e desabilitação dos respectivos botões; clicar no percentual para restaurar.
- Validar Ctrl/Cmd+mais/igual, menos e zero com foco na toolbar, no texto dentro do iframe e na pesquisa. Conferir teclados/layouts locais, modal Sobre e operação de abertura; não interferir com Ctrl+F/Cmd+F e Ctrl+O/Cmd+O. Atalhos são DOM e podem ser interceptados por WebView/OS.
- Conferir títulos, parágrafos, tabelas, código, legendas, conteúdo longo, sumário, rolagem, imagens e quatro temas. Verificar que toolbar, sidebar e modal não escalam; testar largura mínima da janela.
- Pesquisar um termo, navegar resultados e alterar escala sem perder destaques e contador; conferir âncoras e links. Fechar pesquisa pelo botão e Ctrl+F.
- Abrir outro documento por botão, drop e instância única; escala mantém-se na sessão, erro não substitui leitor, reinício restaura 100%. Testar Windows/macOS separadamente.

Nesta entrega: TypeScript global 5.8.3, 41 testes Node e 7 Python aprovados. Chromium isolado validou CSS computado, destaque existente e atalho no iframe; navegação HTTP local para teste completo bloqueada pelo ambiente. Não houve validação nativa, build Tauri ou teste Rust (toolchain/módulos locais ausentes).

### Hotfix 05.2.1 — Regressão de zoom

- Fechar a instância anterior e executar `npm run dev:local` para incorporar o frontend atualizado. Realizar três ciclos completos 100% → 160% → 80% → 100%, conferindo o percentual e o tamanho efetivo a cada clique. Repetir com atalhos, após alternar tema, durante busca, após abrir outro arquivo e após reiniciar.
- Se falhar novamente, registrar se percentual muda sem alteração do texto, se percentual também fica parado, se afeta botões/atalhos e qual ação precedeu a falha. Causa nativa ainda não confirmada.
- Testes desta revisão: TypeScript 5.8.3 global, 41 Node e 7 Python aprovados; Chromium com iframe isolado e sem scripts verificou três ciclos completos, tamanhos computados de raiz, parágrafo, código e tabela, marca existente, recarga e atalho. Teste de interface completa bloqueado; sem homologação WebKitGTK/Tauri.

### Hotfix 05.2.2 — Atalhos nativos de zoom

- Fechar todas as instâncias, recompilar com `npm run dev:local` e clicar no texto do iframe. Testar Ctrl/Cmd+=, Shift+= (+), menos e zero; repetir com teclado numérico +/−, seleção de texto, foco no campo de busca, sidebar e toolbar. Cada acionamento deve alterar exatamente 10 pontos percentuais (ou restaurar 100%); nenhum zoom da janela inteira.
- Conferir menu Exibir, limites, três ciclos consecutivos, troca de documento e temas. Confirmar Ctrl+O, Ctrl+F, destaque e seleção de texto. Com modal Sobre aberto ou leitor ocupado, comandos de zoom devem ser ignorados.
- TypeScript 5.8.3 global, 41 testes Node (eventos simulados e inspeção estática de menu), 7 testes Python; sem compilação Rust, rustfmt, build completo Tauri ou homologação WebKitGTK. Atalhos podem variar com layout de teclado e plataforma.


## Etapa 05.3a — Sessão nativa de documentos

Atalhos de zoom nativos confirmados pelo responsável no Arch Linux. Fechar todas as instâncias, executar `bash scripts/validate.sh --fix-format --no-run` e iniciar `npm run dev:local`.

- Abrir A e B, voltar a A pelo seletor, arraste ou instância única. Conferir nomes, conteúdo, sumário, links, zoom e pesquisa. Usar dois arquivos com o mesmo nome em pastas diferentes: ambos devem conservar seu próprio conteúdo e catálogo de links.
- Abrir o mesmo caminho por grafias equivalentes, como caminho absoluto e relativo via processo secundário. Selecionar o snapshot anterior não deve reler conteúdo, pedir consentimento ou baixar novamente imagens. Testar alterações externas em fixture: abrir novamente na mesma sessão mostra o snapshot, reiniciar permite leitura atualizada. Não testar com dados pessoais.
- Abrir arquivo novo com imagem local/remota e autorizar ou negar; alternar entre documentos e verificar que os recursos e destinos não se misturam. A confirmação de links externos continua obrigatória.
- Tentar arquivo inválido, diretório, link simbólico final (onde suportado), arquivo acima dos limites e abertura concorrente. Confirmar que o documento visível anterior não é removido por erros; o leitor nativo continua serializado e o slot de apresentação continua limitado.
- Testar limite de quantidade com 65 Markdown pequenos em diretório temporário: 64 snapshots no máximo; o 65º é recusado, um existente continua selecionável. O limite de payload é independente e pode ser atingido antes; testar com fixtures sintéticos controlados, não confundir com RSS. Não há fechamento nesta subetapa, reiniciar limpa a sessão. Boas-vindas não é uma entrada da sessão.
- Conferir abertura inicial por argumento, Ctrl+O, Ctrl+F, atalhos nativos de zoom com foco no texto, quatro temas, links e imagens. Sidebar ainda é o sumário existente. A posição de leitura individual e a lista expansível são pendências das próximas subetapas.

Nesta entrega: TypeScript 5.8.3 global (check e compilação direta), 43 testes Node e 7 testes Python passaram. Os dois testes Node novos são inspeções estáticas de integração; não validam a execução Rust. Quatro testes Rust novos (identidade de caminho, ordem/isolamento de catálogos, quantidade e orçamento) aguardam toolchain. Cargo/rustfmt/Clippy, build completo Tauri e WebView nativa não disponíveis neste ambiente. Validar aplicação sobre a árvore real e exportar a base formatada antes de 05.3b.


## Etapa 05.3b — Painel de documentos

- Fechar todas as instâncias, executar `bash scripts/validate.sh --fix-format --no-run` e `npm run dev:local`. Abrir A, B e C por seletor, arraste e instância única; confirmar ordem, contador, apenas um leitor ativo e seleção pelo nome, setas e tópicos (inclusive de documento inativo). Reabrir A por caminho equivalente sem duplicar ou solicitar recursos novamente.
- Conferir dois arquivos de mesmo nome e diferentes conteúdos; IDs devem distingui-los sem expor caminhos. Abrir e fechar menu por clique, Escape, clique fora; validar teclado, foco, quatro temas e janela estreita.
- Fechar entrada inativa (leitor não muda), ativa intermediária (seleciona próxima), ativa última (seleciona anterior), e última da sessão (boas-vindas). Verificar no disco que arquivos continuam intactos. Reabrir documento fechado e confirmar nova autorização de imagens quando aplicável; testar erro de ID e limite com fixtures, incluindo liberação de orçamento ao fechar.
- Conferir Ctrl+O, Ctrl+F, atalhos nativos de zoom com foco no leitor, pesquisa durante alternância, links e imagens de documentos distintos, abertura inválida e concorrência com leitura/consentimento. Testar também a abertura inicial pelo argumento. A pesquisa continua global na sessão; a restauração da posição de leitura fica para 05.3c.
- Nesta entrega: TypeScript global 5.8.3, 45 testes Node e 7 Python aprovados. Teste isolado do DOM em Chromium com sessão simulada verificou seleção, sumário expansível, tópico inativo, nomes iguais e fechamento ativo/inativo/último; não testa IPC real. Teste da aplicação completa foi bloqueado por `ERR_BLOCKED_BY_ADMINISTRATOR`. Cargo, rustfmt, Clippy e módulos npm locais indisponíveis; dois novos testes Rust aguardam execução, homologação conjunta 05.3a/b pendente.

## Hotfix 05.3b.1 — Barra de rolagem do painel

- O responsável confirmou o checklist de 05.3a/b no Arch. Abrir um documento com sumário longo; conferir que a barra de rolagem encosta na divisória direita, sem sobrepor o menu de três pontos, preservando o recuo do conteúdo. Repetir com poucos documentos, quatro temas, teclado e janela abaixo de 740 px. Não alterar a rolagem do leitor.


## Etapa 05.3c — Estado individual

- Abrir dois Markdown longos (por exemplo `docs/VALIDATION.md` e `docs/ARCHITECTURE.md`); em cada um, pesquisar termos distintos, selecionar ocorrências diferentes, rolar e alternar pelo painel. Conferir termo, contador, marca ativa, posição e seção ativa; não deve saltar para primeira ocorrência após a resposta da busca.
- Repetir com pesquisa fechada em um documento e aberta no outro; documento novo deve começar sem pesquisa. Fechar/reabrir arquivo: estado descartado. Fechar último: boas-vindas sem estado. Reiniciar: nenhum estado persistido.
- Abrir details em um arquivo, recolher em outro, alternar. Clicar diretamente em tópico inativo durante restauração: navegação explícita prevalece. Alternar rapidamente durante debounce/IPC, editar consulta e fechar durante busca; resposta antiga não deve aparecer no outro documento.
- Testar zoom global, mudanças de tamanho da janela, quatro temas, links e imagens independentes, abertura inválida e abertura de arquivo já existente via Ctrl+O, drop e instância única. Rolagem proporcional após reflow; imagens tardias podem deslocar a posição.
- Nesta entrega: TypeScript 5.8.3 global, 49 testes Node, 7 Python. Chromium isolado com transporte simulado: dois estados de busca, ocorrência ativa, rolagem, details, resposta atrasada e navegação/rolagem explícita sem salto posterior. Teste completo bloqueado por ERR_BLOCKED_BY_ADMINISTRATOR. Cargo, rustfmt e módulos npm locais indisponíveis; build completo e validação nativa pendentes.

## Etapa 05.4 — Seleção e cópia

Abra `src-tauri/examples/copy-check.md` e valide:

- Selecione texto normal, títulos e células; copie com Ctrl+C/Cmd+C com foco no leitor e cole em editor local. Confira seleção no campo de pesquisa também.
- Clique em Copiar em cada bloco; confira feedback e cole em editor local. Compare acentos, Unicode, caracteres HTML literais, espaços, tabulações e quebra final. Não execute o código de teste.
- Pesquise um termo dentro do código e copie com destaque ativo; o texto não deve incluir HTML das marcas ou rótulo do botão. Pesquise “Copiar” e confira que o rótulo do controle não conta como ocorrência.
- Teste bloco dentro de details, bloco longo com rolagem horizontal, código inline sem botão, teclado Tab/Enter, quatro temas e escalas 80%/160%, janela estreita.
- Alterne/feche documentos durante feedback; confirme que a cópia usa o bloco correto e não altera pesquisa, rolagem ou permissões. Verifique falha real de clipboard se a WebView bloquear ambas as APIs; não confundir feedback de erro com sucesso.
- Verifique Ctrl+O/F, zoom, links, imagens, instância única e restauração 05.3c.

Nesta entrega: TypeScript global 5.8.3 (`tsc --noEmit`, `tsc -p tsconfig.json`), 53 testes Node e 7 Python aprovados; Chromium isolado com clipboard simulado verificou clique confiável, conteúdo com destaque, exclusão da busca e descarte. Sem toolchain Rust/módulos npm locais; não executados build completo nem clipboard real em WebKitGTK. Aplique `bash scripts/validate.sh --no-run` e teste na janela nativa.


## Hotfix 05.3c.1 — Perfis gráficos Linux

Executar `python3 -m unittest discover -s tests -p 'test_linux_registration.py'`. Testes isolados usam executável substituto e diretórios XDG temporários; não comprovam renderização nem expansão pelo KDE. Seguir `docs/LINUX-GRAPHICS.md` para comparar perfis em processos novos, conferir abertura pelo menu e Dolphin, ícone KDE, instância única e repetição de troca de documentos com pesquisa e zoom. Não considerar o contorno como correção da causa raiz ou melhoria de desempenho medida. A etapa 05.4 permanece aguardando teste de clipboard.


## Etapa 05.5 — Usabilidade, foco e inspetor

O responsável confirmou o funcionamento das etapas 05.3c, 05.3c.1 e 05.4 no Arch Linux; não equivale a homologação de outros sistemas nem a correção da causa raiz gráfica. Fechar todas as instâncias antes de testar cada build.

- Executar `bash scripts/validate.sh --no-run`, `npm run dev:local` e `npm run desktop:build`. Testar debug e release em processos separados; manter o perfil gráfico homologado (por exemplo, `python3 scripts/linux_graphics.py --graphics-mode dmabuf` para release).
- Clicar com botão direito sobre a toolbar, sidebar, texto, seleção, código e campo de pesquisa. Conferir ausência de Inspecionar/Inspect Element; confirmar que copiar texto e demais ações nativas de contexto disponíveis continuam funcionais. Testar também atalhos de DevTools; a configuração não constitui barreira de segurança.
- Abrir documentos A e B com sumários, expandir A enquanto B está ativo, chegar por Tab a um tópico de A e pressionar Enter. Confirmar documento e seção corretos, foco no tópico visível e navegação com Tab/Shift+Tab. Em caso de tópico indisponível, foco no cabeçalho.
- Conferir contraste e foco nos quatro temas, menu de três pontos, Escape (fecha ações antes da sidebar), foco no modal Sobre e retorno ao botão, contador após abrir/fechar, janela mínima e área de leitura.
- Testar Ctrl/Cmd+O, Ctrl/Cmd+F, Ctrl/Cmd+=/+/-, Ctrl/Cmd+0 com foco dentro e fora do leitor; Enter/Shift+Enter na pesquisa; seleção e Ctrl/Cmd+C; ausência de ações duplicadas. Repetir alternância de documentos, pesquisa, zoom, cópia, links e imagens no perfil gráfico aprovado.

Os testes Node desta etapa verificam configuração e integração estática, não o menu nativo nem a entrega real do foco. A homologação do inspetor, do teclado e da acessibilidade exige WebView nativa em cada plataforma.

## Etapa 06.1 — Realce sintático (V34)

Base real V33 (110 arquivos); 05.5 não possui checklist completo registrado. Nova dependência autorizada, sem lockfile fabricado. Após aplicar o patch, `npm run build` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` (sem --locked somente para a nova resolução). Revisar `git diff -- src-tauri/Cargo.lock`, `cargo tree --manifest-path src-tauri/Cargo.toml --locked -e features -i syntect` e confirmar ausência de regex-onig. Se outros pins/versões existentes mudarem inesperadamente, revisar antes de prosseguir. Executar `bash scripts/validate.sh --fix-format --no-run`, depois `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local` no ambiente do responsável e `npm run desktop:build` para testar o release com perfil registrado.

Abrir `src-tauri/examples/syntax-check.md`: conferir Rust, demais linguagens reconhecidas pelas gramáticas, fallback desconhecido/sem linguagem, código inline, HTML/script e URLs literais sem recursos ativos. Testar quatro temas, busca atravessando spans, seleção/cópia exata, zoom, múltiplos documentos, sumário, links/imagens e scroll. Testar linha acima de 2048 bytes, bloco acima de 16 KiB, muitos blocos e fallback integral, sem perda de texto. Medir custos na etapa 08; não prometer timeout rígido. Registrar a cobertura real de gramáticas e revisar licenças da biblioteca MIT, gramáticas incorporadas e transitivas antes da distribuição.

Entrega: TypeScript global 5.8.3 (`tsc --noEmit`, `tsc -p tsconfig.json`), 58/58 Node, 11/11 Python. Testes Node adicionais verificam configuração estática e contraste das seis cores sobre as quatro superfícies. Não houve teste visual da WebView nem execução do realce Rust; Cargo/rustfmt/módulos npm locais indisponíveis. Testes Rust novos, resolução, fmt, Clippy, build e homologação pendentes. Ambos os lockfiles originais preservados no patch.

## Etapa 06.2 — Identificação visual de linguagens (V35)

Aplicar após a 06.1; preservar Cargo.lock já resolvido localmente, sem cargo update. Se ainda não resolvido, seguir apenas a resolução autorizada da 06.1. Executar `bash scripts/validate.sh --fix-format --no-run` e `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local`. Rebuild release com `npm run desktop:build`; manter perfil gráfico existente.

Abrir `src-tauri/examples/syntax-check.md`. Conferir rótulos Rust, TypeScript, JavaScript, C++, C#, Texto simples e Código, aliases em caixa alta e metadados extras não exibidos; testar linguagem declarada conhecida em bloco acima de 16 KiB ou linha acima de 2048 bytes, com texto preservado mesmo sem realce. Verificar quatro temas, largura mínima, rolagem horizontal, zoom, cópia exata, pesquisa sem contar rótulos, alternância de documentos, seleção, conteúdo inline e HTML com classes arbitrárias/compostas. Rótulos não garantem reconhecimento pelo Syntect.

Entrega: TypeScript 5.8.3 check/emissão diretos; 61/61 Node e 11/11 Python; DOM simulado para o cabeçalho. Cargo/rustfmt e módulos npm locais indisponíveis; Rust, build e homologação gráfica pendentes. Base V33 + patch 06.1 aplicado em cópia, sem resolução local do Syntect; nenhum lockfile alterado.


## Hotfix 06.2.1 — Botão Copiar (V36)

Responsável confirmou os rótulos da 06.2 no Arch, mas relatou ausência de reação ao clicar em Copiar. A hipótese de supressão dos listeners no iframe scriptless ainda não foi reproduzida na WebView nativa. Aplicar sobre 06.2, fechar todas as instâncias, executar `npm run check`, `npm run build`, `npm test` e `bash scripts/validate.sh --no-run`. Testar com `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local`, depois `npm run desktop:build` e abrir o release com o perfil DMA-BUF já registrado. Não resolver lockfiles nem registrar novamente se os caminhos permanecerem iguais.

- Abrir `src-tauri/examples/syntax-check.md` e `src-tauri/examples/copy-check.md`; clicar em vários blocos com e sem realce/rótulo. Conferir Copiado e colar em editor externo para verificar texto real, acentos, tabs e LF; se Falhou, confirmar seleção manual e Ctrl+C, registrar mensagem. Testar repetição e ativação por Tab/Enter/Espaço.
- Rolar o leitor rapidamente, inclusive com o cursor sobre o botão, navegar por sumário, expandir details, redimensionar, mudar tema/zoom, abrir pesquisa e alternar/fechar documentos. Conferir que botões acompanham o cabeçalho, não cobrem outros trechos e nunca copiam outro bloco; rótulos/feedback não aparecem na pesquisa/cópia. Testar janelas estreitas, rolagem horizontal de blocos, modal Sobre e menu de contexto. Se um botão estiver parcialmente fora da área rolável, deve desaparecer até ficar integralmente visível.
- TypeScript 5.8.3 global (checagem/emissão), 62 testes Node e 11 Python aprovados. Chromium isolado com clipboard simulado verificou clique/Enter no pai, texto exato com destaque, erro, rolagem, details e descarte. Sem build completo, clipboard real ou WebKitGTK nativo; não homologar o hotfix até testes do responsável. A resolução do Cargo.lock da 06.1 não foi fornecida e permanece fora do patch. Medir custo de geometria na etapa 08.

## Etapa 06.3 — Alertas Markdown (V37)

Responsável confirmou que a cópia voltou a funcionar no Arch. Aplicar após o hotfix 06.2.1, preservar Cargo.lock local já resolvido e package-lock.json. Executar `bash scripts/validate.sh --fix-format --no-run`, `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local` e `npm run desktop:build`. Manter o registro DMA-BUF existente.

Abrir `src-tauri/examples/alerts-check.md`: conferir os cinco rótulos e cores em quatro temas; citações comuns, marcadores desconhecidos, inline e cercados; parágrafos, lista, link interno e código dentro de alerta. Conferir pesquisa (inclusive rótulos), zoom, seleção, cópia de código sem cabeçalho, alternância de documentos e janela estreita. Verificar remoção de scripts e classes de controles, ausência de rede não autorizada e preservação dos diálogos de links/imagens. A extensão segue o parser, não garante compatibilidade total de aninhamento com GitHub.

Entrega: TypeScript 5.8.3 check/emissão diretos, 64 testes Node (incluindo contraste de cinco cores nas quatro superfícies) e 11 Python aprovados. Testes Rust novos e build completo pendentes por ausência de Cargo/rustfmt e módulos npm locais. Chromium isolado verificou CSS computado, símbolos, bordas e ausência de overflow horizontal a 360 px nos quatro temas, usando HTML representativo (não saída do Rust). Isso não equivale à homologação nativa. Base reconstruída V33 + 06.1/06.2/06.2.1; sem modificar lockfiles.

## Etapa 06.4 — Tabelas, listas e HTML permitido (V38)

Responsável confirmou os alertas após o patch corrigido 06.3. Aplicar 06.4 sobre esse estado, executar `bash scripts/validate.sh --no-run`, `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local` e `npm run desktop:build`. Não resolver dependências nem registrar novamente se o caminho e o perfil existentes permanecerem iguais.

- Abrir `src-tauri/examples/rich-content-check.md`. Conferir tabela simples e larga, alinhamentos, legenda, cabeçalho, rodapé, células mescladas, texto e código inline. Rolar horizontalmente com mouse/trackpad e teclado após focar a região; nenhuma coluna deve sumir nem alargar a janela.
- Verificar listas ordenadas a partir de 3, níveis aninhados, parágrafos e checklists textuais, que não devem permitir edição. Conferir citações, alertas, details abertos/recolhidos, listas de definição, kbd, abbr, sub/sup, small e figcaption. Artigo incorporado não deve receber o padding do leitor.
- Testar quatro temas, zoom 80/100/160%, janela estreita e larga, seleção/cópia de texto, busca inclusive em details, alternância de documentos, sumário e cópia de código dentro do alerta. Verificar que estilos arbitrários, scripts e rede não autorizada continuam bloqueados.

Entrega: base real V36 de 114 arquivos mais patch corrigido 06.3 aplicado em cópia; lockfile do Syntect presente e preservado. TypeScript 5.8.3 global, 67/67 Node, 11/11 Python. Chromium isolado com CSS real e HTML representativo em 24 combinações (4 temas, 360/900 px, zoom 80/100/160%) verificou rolagem local, ausência de overflow horizontal global, alinhamento, cabeçalho/rodapé, legenda, artigo interno, distinção de alertas, slot de cópia e details nativo. Não houve execução do renderizador Rust, clipboard real, build Tauri ou homologação WebKitGTK; Cargo/rustfmt e módulos npm locais indisponíveis.

## Etapa 06.5 — Revisão de renderização (V39)

Responsável confirmou 06.4 no Arch. Aplicar sobre 06.4; executar `bash scripts/validate.sh --fix-format --no-run` (inclui os novos testes Rust), depois `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local` e `npm run desktop:build`. Não resolver novamente os lockfiles; preservar registro DMA-BUF existente.

- Abrir `src-tauri/examples/rendering-review.md`; conferir os cinco alertas, rótulo de linguagem, realce Rust e fallback. Pesquisar `café 🐈` e `let mensagem` dentro de código colorido e details; copiar código e verificar texto, espaços, indentação, Unicode e LF, sem rótulos ou destaques. Conferir limpeza da pesquisa e estado ao alternar documentos.
- Conferir os quatro temas, sobretudo verde e links em células/cabeçalhos de tabelas, botão Copiar no Arkh Light e hover; testar zoom 80/100/160%, janela reduzida, rolagem local e navegação por sumário.
- Confirmar que scripts não executam, classes de controle não criam botões, link javascript não navega e CSS arbitrário não é aplicado. Repetir fixtures de imagens locais/remotas com cancelamento e consentimento conforme as etapas anteriores; não abrir URLs apenas para verificar aparência. Validar menu nativo, ausência de Inspecionar, atalhos, seleção/cópia e abertura pelo Dolphin em release.
- Entrega: base real V36 de 114 arquivos + 06.3 corrigido + 06.4 em cópia, 119 arquivos V38; lockfiles preservados. TypeScript 5.8.3 global, 70/70 Node, 11/11 Python; Chromium isolado (HTML representativo, clipboard simulado) em 16 combinações de tema/largura/zoom, verificando contraste real de texto verde/link sobre cabeçalho, tabela rolável, conversão de estilos, pesquisa entre spans, cópia exata, descarte e details restaurado. Sem Cargo/rustfmt, módulos npm locais, build completo, execução do renderer Rust ou WebKitGTK. Os dois novos testes Rust aguardam execução real. Não declarar conformidade WCAG integral, auditoria de segurança ou homologação multiplataforma. Revisar desempenho de regex/cópia, consumo de memória e segurança de recursos nas etapas 08/09.

## Etapa 07.1 — Base de preferências em Rust (V40)

Aplicar após 06.5.1. Executar `bash scripts/validate.sh --fix-format --no-run`; para verificar apenas o núcleo novo após gerar dist: `cargo test --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol settings::tests`. Os testes usam diretórios temporários próprios, nunca as preferências reais. Cobrem defaults, todos os valores, formato/versão, leitura sem criação, gravação e substituição, preservação de arquivo inválido, tamanho, caminhos não regulares e symlinks Unix. Confirmar Clippy e rustfmt locais.

- Iniciar com `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local`; confirmar o comportamento existente de abertura, pesquisa, tema, zoom, alertas e cópia. A tela permanece igual; tema/zoom ainda não persistem. Não é esperado que `settings.conf` seja criado nesta subetapa. Não alterar manualmente preferências reais para rodar os testes automatizados.
- Conferir que `npm run desktop:build` e abertura pelo KDE/Dolphin continuam funcionando com o registro DMA-BUF já existente. Não reexecutar registro desnecessariamente. Windows/macOS e comportamento em sistemas de arquivos diferentes continuam pendentes.
- Entrega: base reconstruída V36 + 06.3 corrigido + 06.4 + 06.5 + 06.5.1, 121 arquivos V39. TypeScript 5.8.3 global, 72/72 Node e 11/11 Python. Os testes Node verificam integração estática, não execução do armazenamento. Cargo/rustfmt/módulos npm locais ausentes; testes Rust, compilação, Clippy e homologação nativa pendentes. Preservados manifests, lockfiles, segurança e frontend.

## Etapa 07.2 — Configurações (homologação)

Responsável confirmou compilação 07.1. Aplicar sobre V40 e executar `bash scripts/validate.sh --no-run`, `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local` e `npm run desktop:build`. Preservar o registro Linux existente.

- Abrir configurações pela engrenagem; conferir as cinco categorias, tema selecionado, rádio por teclado e alteração imediata da interface e do documento. Alterar tema pela barra inferior e reabrir; conferir sincronização.
- Em Leitura, testar todos os nove níveis, reset, prévia e barra inferior; trocar documento após fechar e conferir escala. Fechar por Escape/X/Fechar/clique no fundo; conferir foco, Tab e Shift+Tab, fundo inerte, ausência de sobreposição com Sobre.
- Com modal aberto, verificar Ctrl+F, zoom nativo, cópia e abertura nativa; documentos recebidos devem aparecer após fechamento. O diálogo nativo Ctrl+O continua independente. Testar janelas estreitas/baixas, quatro temas e release DMA-BUF.
- Reiniciar: tema e zoom ainda retornam ao padrão; nenhum settings.conf novo deve ser criado ou alterado pela interface. Categorias futuras não possuem controles ativos.

Nesta entrega: TypeScript 5.8.3 global, 74 testes Node e 11 Python aprovados. Chromium isolado, com HTML/CSS reais e controladores de apresentação, iframe sem scripts de teste e callbacks de integração simulados: 4 temas × 3 dimensões (1000×700, 360×640 e 480×360), foco, sincronização, reset e categorias aprovados. Não equivale à WebView nativa nem a aplicação completa Tauri. Cargo/rustfmt/módulos npm locais indisponíveis.

## Etapa 07.3 — Preferências persistentes

Aplicar sobre 07.2 aprovada. Executar `bash scripts/validate.sh --fix-format --no-run`. Testar tema pelo modal e rodapé, zoom pelo modal, rodapé e atalhos, reset para 100%; aguardar “Preferências salvas”, fechar completamente e reabrir pelo menu e Dolphin. Conferir que tema/zoom restaurados correspondem ao último valor, incluindo primeiro documento. Em perfil de teste isolado, conferir ausência de arquivo antes da primeira mudança, arquivo inválido/versão futura preservado, falha de escrita e tentativa novamente. Não alterar preferências reais para testes destrutivos. Validar `cargo test --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol settings` e Clippy. O novo IPC não aceita caminhos ou valores fora da allowlist. O perfil DMA-BUF continua registrado externamente.

Nesta entrega: TypeScript global 5.8.3, 81/81 Node e 11/11 Python aprovados. Testes Node incluem transporte simulado, restauração sem escrita, serialização, coalescência, falha, retry e retorno ao valor inicial. Chromium isolado com HTML/CSS e controladores reais, transporte simulado: restauração sem gravação, alteração pelo modal/rodapé/atalhos, erro e retry, três dimensões de janela; não comprova IPC ou disco real. Cargo/rustfmt, módulos npm locais e WebKitGTK nativo indisponíveis; novo teste Rust e build completo não executados. Fechar antes da confirmação ou encerramento abrupto pode perder mudanças pendentes.

## Etapa 07.4 — Compatibilidade gráfica pela interface

Aplicar sobre 07.3 aprovada. Executar `bash scripts/validate.sh --fix-format --no-run`, incluindo `cargo test --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol settings::graphics`. Compilar release com `npm run desktop:build` e manter o registro KDE atual. Antes da primeira gravação, confirmar DMA-BUF herdado e ausência de graphics.conf. Salvar DMA-BUF, aguardar confirmação, fechar todas as instâncias e reabrir pelo menu, Dolphin e binário direto; verificar perfil atual/salvo, abertura de arquivo e ícone. Testar mudança para compositing e system separadamente somente se houver modo de recuperação disponível. Em tela vazia, fechar e executar `ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd`; confirmar recuperação, salvar modo desejado e reabrir sem override. Conferir tema/zoom, quatro temas, foco, Esc, pesquisa, alternância de documentos, instância única e ausência de modificações nos registros desktop. Testar arquivos inválidos e futuros apenas em XDG_CONFIG_HOME isolado, sem sobrescrever preferências reais. Windows/macOS: controles desativados, sem alteração de comportamento. Não confundir ambiente classificado com desempenho medido.

Nesta entrega: TypeScript 5.8.3, 84/84 Node e 11/11 Python aprovados. Chromium isolado com DOM, CSS e controladores reais/IPC simulado verificou perfil herdado, gravação, falha e retry, estados ativo/salvo, override, plataformas não Linux, resposta inválida, foco e 12 combinações tema/dimensão. Cargo/rustfmt, módulos npm locais e WebKitGTK indisponíveis; novos testes Rust (incluindo subprocessos de reexecução), Clippy, build completo e execução nativa pendentes. Nenhuma dependência, lockfile ou registro Linux alterado. Base real V41 (126 arquivos) mais 07.3 aplicada em cópia (131 arquivos V42).

## Etapa 07.5 — Documentos recentes

- Abrir arquivos por seletor, argumento e Dolphin/arraste; fechar todos os documentos e confirmar ordem, deduplicação, nomes iguais em pastas diferentes e limite de 20. Seleção na sidebar não reordena.
- Reiniciar e conferir histórico; abrir por ID clicando na entrada, inclusive arquivos com espaços/acentos. Mover um arquivo e verificar erro sem apagar a entrada nem fechar documento anterior. Confirmar os consentimentos de recursos para nova renderização.
- Remover uma entrada, limpar e desativar pelo modal; verificar que arquivos originais continuam intactos, reabrir aplicativo e confirmar que a desativação persiste. Reativar, abrir novo documento e confirmar lista iniciada vazia.
- Testar os quatro temas, janelas estreitas, teclado e Escape. Conferir tema/zoom persistentes, DMA-BUF e instância única. Testar arquivo de histórico inválido em ambiente de teste (não sobrescrever), falha de gravação, e restauração da configuração original.
- `cargo test --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol settings::recent::tests`; validação completa pelo script existente. Testes Rust e disco real não executados no ambiente de entrega.

## Etapa 07.6a — Alterações externas e recarga manual

1. Executar validação completa com rustfmt; conferir 91 testes Node, testes Python e os testes Rust `file_stamp::tests` e `session::tests` (novos casos de metadados e orçamento).
2. Abrir uma cópia descartável de Markdown, rolar, pesquisar, mudar zoom. Editar/salvar por outro aplicativo; aguardar aproximadamente três segundos com ArkhMD visível e livre. Conferir que o conteúdo anterior permanece até Recarregar.
3. Recarregar; confirmar ID/ordem da sidebar, sumário atualizado, texto, pesquisa, posição aproximada e tema/zoom. Details devem seguir o documento novo. Verificar também substituição atômica do arquivo por um editor.
4. Ignorar o aviso; conferir que recarga continua disponível no cabeçalho. Trocar documento e voltar; conferir novo aviso. O estado ignorado não é persistido.
5. Renomear/remover a cópia; conferir aviso e falha de recarga sem perda do leitor anterior. Restaurar arquivo, recarregar. Testar UTF-8 inválido, arquivo acima de 2 MiB, symlink final, limite de sessão e tentativa de recarregar ID fechado/inativo.
6. Testar documento com imagens locais/remotas e conferir que apenas o gesto de recarga solicita os consentimentos existentes; nenhuma leitura de recursos ocorre no monitoramento. Negar consentimento e confirmar resultado. Testar pesquisa, código/cópia, troca rápida de documentos, modal e quatro temas, janela estreita e release com DMA-BUF.
7. Conferir que não houve escrita no Markdown nem alteração de histórico apenas pela recarga. Registrar latência/limitações de detecção; alterações com metadados indistinguíveis exigem recarga manual. Recarga automática não faz parte da entrega.


## Etapa 07.6b — Recarga automática opcional

1. Executar `bash scripts/validate.sh --fix-format --no-run`. Esperar 95 testes Node; verificar testes Rust `settings::reload::tests` e `automatic_reload_rejects_images_and_raw_html_but_not_literal_code`.
2. Em ambiente de teste, iniciar sem reload.conf. Conferir checkbox desmarcado; modificar Markdown simples e verificar aviso manual. Ativar opção em Configurações > Documentos, aguardar confirmação e reiniciar; conferir `reload.conf` e checkbox.
3. Editar Markdown simples no editor externo. Com leitor visível e livre, aguardar consulta (~3 s); conferir novo conteúdo, sumário, pesquisa, zoom, posição aproximada, ordem/ID e ausência de foco programático no botão. Repetir edições e troca de documentos; verificar que modais suspendem a operação.
4. Adicionar imagem local ou remota ou HTML incorporado; conferir aviso manual, conteúdo anterior preservado, ausência de diálogos, leitura de imagens ou downloads na recarga automática. Confirmar que recarga manual mantém consentimentos. Código literal com sintaxe de imagem continua permitido.
5. Remover arquivo ou usar UTF-8 inválido/excesso de tamanho; manter leitor anterior sem loop de recarga. Recuperar e usar recarga manual. Desativar opção, reiniciar, confirmar modo manual. Testar erro de leitura/gravação da preferência em diretório de teste, sem substituir arquivo inválido.
6. Conferir quatro temas, janela reduzida, perfil DMA-BUF, cópia e histórico intactos. Não presumir homologação nativa por testes simulados.

## Etapa 07.7 — Sessão de leitura opcional

1. Com restauração desativada, abrir e fechar documentos e reiniciar sem argumentos: boas-vindas. Ativar em Configurações > Documentos; conferir confirmação e session.conf.
2. Abrir três documentos em ordem conhecida, posicionar cada um em pontos diferentes, selecionar o primeiro ou segundo e esperar pelo checkpoint (dois segundos) e confirmação. Fechar normalmente e abrir sem argumentos. Conferir ordem, ativo, posições aproximadas ao alternar, tema, zoom e sumário. Pesquisa/details não persistem.
3. Testar arquivo com imagens locais e remotas: consentir na abertura manual, reiniciar, confirmar que a restauração não pede consentimento e não carrega imagens nem efetua solicitações de recursos. Recarregar manualmente, conferir consentimentos independentes. Testar que histórico não muda apenas pela restauração.
4. Renomear/remover cópia de teste de um dos arquivos antes de reiniciar; confirmar aviso, outros documentos preservados e fallback de ativo. Se todos falharem, fechar sem nova abertura e verificar que o checkpoint anterior foi preservado. Testar documento inválido, limites e abertura explícita via Dolphin a frio (inicia outra sessão), encaminhamento à instância já aberta.
5. Desativar restauração, aguardar confirmação, verificar sessão sem caminhos, reiniciar: boas-vindas. Verificar histórico independente, arquivos originais intactos e arquivo de configuração inválido/futuro não sobrescrito. Testar falhas de gravação/retry com ambiente de teste isolado. Não editar configurações durante execução.
6. Executar `bash scripts/validate.sh --fix-format --no-run`; validar release com DMA-BUF, quatro temas e janelas reduzidas. Rust e WebKitGTK nativos não foram executados na entrega; Chromium usa transporte simulado. Medir custos de startup e fechamento com muitos documentos na etapa 08.

## Etapa 07.8 — Homologação integrada (V48)

Executar `bash scripts/validate.sh --fix-format --no-run` (101 testes Node e 11 Python esperados, além da validação Rust/Clippy) e `npm run desktop:build`. Registrar versões das ferramentas, resultado e plataforma. Fechar todas as instâncias antes de alternar debug/release. Não usar dados de trabalho para testes destrutivos.

Para testar configurações inválidas, falhas e restauração inicial sem tocar nas preferências reais, criar um diretório temporário isolado no Linux, com todas as instâncias fechadas:

```bash
TEST_CONFIG=$(mktemp -d)
XDG_CONFIG_HOME="$TEST_CONFIG" ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd
```

Reusar esse mesmo diretório nas reaberturas de teste; conferir que os arquivos de configuração estão sob `$TEST_CONFIG/br.com.arkhtech.arkhmd/`. O override serve somente para recuperação/isolamento e não comprova aplicação do perfil salvo; para testar o perfil salvo, reabrir sem override. Não modificar a configuração real nem remover arquivos originais.

| Grupo | Cenários e critérios de aprovação |
|---|---|
| 07.1–07.3 | Iniciar sem arquivos de configuração; conferir defaults, quatro temas, zoom por modal/rodapé/atalho, alterações rápidas e gravação confirmada. Reiniciar e verificar valores. |
| 07.4 | Testar perfil salvo DMA-BUF, fechar completamente, iniciar pelo KDE/Dolphin; conferir perfil atual. Testar recuperação via override e confirmar que não modifica a preferência salva. |
| 07.5 | Abrir cópias em pastas distintas, deduplicar, reabrir, remover individualmente, limpar e desativar; reiniciar e confirmar a política. Arquivos originais intactos. |
| 07.6a/b | Editar cópia de Markdown simples; aviso manual/ignorar/recarregar, recarga automática opt-in, remoção/renomeação, erro, preservação de pesquisa e posição. Imagem/HTML novo exige recarga manual, sem acesso de recursos automático. |
| 07.7 | Ativar, abrir três documentos, rolar e selecionar o intermediário; aguardar gravação, fechar/reabrir e conferir ordem/ativo/posição. Repetir com arquivo indisponível e com argumento explícito. Nenhuma autorização de imagem persistida. |
| 07.8 | Simular falha ao ativar e ao desativar em ambiente isolado, confirmar erro específico, opção anterior e ausência de checkpoint periódico; remover condição de falha e clicar Tentar novamente. Conferir política confirmada e ausência de caminhos após desativar. Falha de checkpoint comum deve repetir só a posição. |
| Privacidade | Desativar sessão e histórico independentemente, aguardar confirmações e reiniciar. Conferir arquivos de configuração sem caminhos correspondentes. Testar configuração inválida/futura sem sobrescrita. Não considerar backups apagados. |
| Regressão visual/nativa | Quatro temas, janelas estreitas, foco/Tab/Esc, pesquisa/cópia, alternância e recarga, instância única, menu de contexto e release DMA-BUF. |

Para testar uma falha de gravação da política sem invalidar o formato, usar ambiente de teste com arquivo válido e diretório de configuração final temporariamente sem permissão de escrita (usuário não privilegiado); restaurar a permissão antes de tentar novamente. Para configuração inválida/futura, fechar o aplicativo antes de modificar somente cópia de configuração do ambiente isolado. Confirmar que nenhum teste altera os documentos originais. Não presumir resultado se a falha não puder ser reproduzida.

Nesta entrega: TypeScript 5.8.3, 101 testes Node, 11 Python, Chromium com IPC simulado em 12 combinações de tema/dimensão. Cargo/rustfmt, build completo, disco nativo, WebKitGTK e demais plataformas pendentes. A homologação integrada somente pode ser encerrada após resultados nativos; auditoria de segurança/desempenho permanece na etapa 08.

## Etapa 08.1 — Diagnóstico e linha de base

- Executar validação normal e `python3 -m unittest discover -s tests -p 'test_*.py'` (inclui cinco testes do diagnóstico). Benchmark Rust ignorado não deve rodar automaticamente na validação normal.
- Seguir `docs/PERFORMANCE.md` para o benchmark release offline, fixtures, startup manual e amostragem Linux, com configuração isolada e sem arquivos particulares. Conferir que a ferramenta não sobrescreve fixtures e que o relatório não contém caminhos/conteúdo.
- Registrar resultados BENCH e JSON de repouso, código, prosa, múltiplos documentos, fechamento, recarga e sessão. Comparar perfis gráficos somente quando seguro. Não confundir RSS com PSS, CPU agregada com custo de função, tempo manual com primeira pintura ou processo substituto com WebKitGTK real.
- Nesta entrega: base V48 real, TypeScript 5.8.3, 101 Node e 16 Python aprovados; Cargo/rustfmt e ambiente nativo indisponíveis. Medidas reais e benchmark Rust pendentes; sem mudança de runtime ou limites.


## Etapa 08.2 — Renderer Markdown e Syntect

- Executar `bash scripts/validate.sh --fix-format --no-run` e `python3 -m unittest discover -s tests -p 'test_*.py'`. Os novos testes `streamed_events_match_v49_buffered_events` e `baseline_fixture_output_shape_is_preserved` devem passar, além das regressões já existentes. Nenhum teste exige tempo mínimo.
- Executar benchmark release offline original três vezes conforme docs/PERFORMANCE.md; conferir tamanhos, spans e tempos com a referência V49. Não concluir ganho por uma única medição, nem comparar com debug.
- No release DMA-BUF, verificar `src-tauri/examples/rendering-review.md`, `syntax-check.md` e fixtures gerados por `scripts/performance.py fixtures`: rótulos, cores, fallback de blocos grandes/desconhecidos, cópia sem perda de Unicode/whitespace, alertas, IDs/links, pesquisa e abertura de imagens somente após autorização. Testar alternância e recarga. CSP e consentimentos não devem mudar.
- TypeScript global 5.8.3 e 101 Node aprovados; testes Rust e benchmark V50 dependem de execução local. Não presumir homologação nativa ou melhoria quantitativa. Próxima etapa 08.3 somente após revisão dos resultados.


## Etapa 08.3 — Regressões de sessão e startup

- Executar `bash scripts/validate.sh --fix-format --no-run` e o benchmark `session::performance::session_memory_baseline` conforme `docs/PERFORMANCE.md`. Verificar também o benchmark 08.1 inalterado. Não interpretar volume de cópias como RSS.
- Inicialização sem argumentos com restauração desligada: boas-vindas; arquivo explícito válido (inclusive via Dolphin): documento selecionado; arquivo inválido: aviso e boas-vindas; sem regressão de instância única e encaminhamento durante startup. Reabrir com restauração ativada, ordem, ativo, posições, arquivos ausentes e recuperação parcial; imagens continuam exigindo recarga manual. Conferir também erro de restauração total e política de preservar checkpoint.
- Abrir seis fixtures, alternar por sidebar e reabrir caminho existente; conferir ausência de duplicatas, sumários, pesquisa, zoom e posição; fechar documento inativo, ativo e último; reabrir e testar recarga manual/automática. Medir PSS/RSS/CPU com as quatro fases documentadas no guia. Validar release DMA-BUF e ausência de mudanças em histórico, configuração, consentimento ou registro KDE. Homologação nativa pendente.


## Etapa 08.4 — Agendamento do leitor e repouso

- Executar `bash scripts/validate.sh --fix-format --no-run`, testes Python e `npm run desktop:build`. Sem alteração de Rust nesta etapa, mas manter a validação integral. Usar o perfil DMA-BUF já homologado.
- Em boas-vindas, `copy-check.md` e fixture `many-blocks.md`, verificar alinhamento dos botões Copiar ao rolar rapidamente, parar, abrir/fechar details, redimensionar, alterar zoom/tema e usar pesquisa/sumário. Testar mouse, teclado, rolagem sobre o botão, blocos fora da tela/recortados, texto copiado, feedback, modais, minimizar/restaurar e troca/fechamento de documento. Confirmar que posição obsoleta não copia outro bloco e que controles não aparecem em locais errados após estabilizar.
- Com arquivo ativo, testar edição externa, recarga manual/automática, ignorar e arquivo indisponível. Fechar último documento, reabrir e repetir; minimizar/restaurar e confirmar retomada de verificação. Confirmar links externos com consentimento, pesquisa e checkpoint de sessão sem regressão. CSP/sandbox não mudam.
- Medir CPU/PSS conforme docs/PERFORMANCE.md seção 7, em release e condições comparáveis. TypeScript global 5.8.3, 104 Node e 16 Python passaram neste ambiente; Chromium isolado aprovou o ensaio do overlay. Cargo/rustfmt e WebView nativa não executados; não declarar ganho nativo com base na contagem de callbacks. Próxima etapa 08.5 após avaliação.

## Etapa 08.5 — Segurança HTML/CSS/IPC

Base real ZIP V52 (170 arquivos), sem reconstrução. TypeScript global 5.8.3 (checagem e compilação direta), 106 testes Node e 16 Python aprovados. Sem Cargo/rustfmt, módulos npm locais ou WebKitGTK; dois novos testes Rust, build completo e homologação nativa pendentes. Aplicar roteiro `docs/SECURITY.md`, incluindo `src-tauri/examples/security-review.md`, sem conceder rede para os destinos de teste. Repetir abertura nativa, links, imagens, busca/cópia, recentes, recarga e restauração. Confirmar que o TOML do comando removido não reaparece após build; preservar lockfiles. A inspeção estática não confirma ACL efetiva, isolamento do runtime ou ausência de XSS. 08.6 somente após autorização.


## Etapa 08.6 — Segurança de arquivos e imagens

Base real V53 de 172 arquivos. TypeScript 5.8.3, 108 Node e 16 Python aprovados; Cargo/rustfmt/WebKitGTK indisponíveis. Executar a suíte integral, `resources-review.md` com consentimento local negado/permitido e os demais testes de `docs/SECURITY.md` seção 08.6. Os filtros de animação e metadados ainda não foram executados pelo Rust neste ambiente. Não autorizar rede para a fixture offline; homologação de rede controlada e Windows/macOS pendentes.


## Etapa 08.7 — Limites e recuperação

Executar validação comum e os cinco testes Rust ignorados com filtro `stress` conforme `docs/STRESS.md`. Gerar fixtures em diretório novo, testar limites de arquivo, pesquisa, código, sumário e recuperação após recusa/recarga. Validar 64 entradas e recusa da 65ª, abrir após liberar espaço, e realizar cinco ciclos desktop com medições PSS/CPU. TypeScript 5.8.3, 108 Node e 18 Python aprovados neste ambiente; seis novos testes Rust, build completo e ensaios nativos pendentes. Não presumir ausência de vazamentos, tempo máximo de processamento ou homologação multiplataforma.

## Etapa 08.8 — Revisão consolidada

O responsável confirmou por captura os cinco testes stress release V55 e duas amostragens desktop. A revisão V56 é documental, com 108 Node e 18 Python aprovados e TypeScript global 5.8.3; sem Cargo/rustfmt/WebKitGTK disponíveis. O roteiro integrado `docs/QUALIFICATION.md` separa confirmação por evidência de validações ainda necessárias. Executar a suíte integral, teste opt-in, build release e homologação nativa antes de declarar o produto pronto. Não presumir que os 88 testes filtrados pelo comando stress passaram.

## Etapa 09.6 — Integração contínua

A configuração e os limites do CI estão em [CI.md](CI.md). Conferir os três jobs de validação e os dois de auditoria após definir `ARKHMD_CI_RUST_TOOLCHAIN` no repositório. A validação local permanece `bash scripts/validate.sh --no-run`, mais a suíte Python no Linux. Não considerar execução estática dos workflows como evidência de build hospedado.
