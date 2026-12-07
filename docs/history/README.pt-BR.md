> **Historical archive / Arquivo histórico — V61 (09.4).** Commands and status below describe earlier stages; do not use them as current setup instructions. See [current README](../../README.md) / [README vigente](../../README.pt-BR.md).

# ArkhMD

[English](README.md)

Visualizador desktop de Markdown da Arkh-Tech. Somente leitura por definição, com suporte a elementos selecionados de HTML incorporado e sanitizado. Sem conta, banco de dados, servidor externo ou edição.

**0.1.0 — Etapa 09.4 (sem release; Windows/macOS pendentes).** Visualizador Markdown nativo, somente leitura UTF-8 até 2 MiB, leitor sanitizado sem scripts, quatro temas, sumário e confirmação de links externos. Imagens raster locais e remotas HTTPS exigem autorizações separadas por abertura. Abertura por argumento e registro Linux opcional; sem IPC genérico de rede/disco. SVG e CSS arbitrário permanecem indisponíveis.

## Manual do usuário

Consulte o [manual em português](../../docs/USER-GUIDE.pt-BR.md) ou [em inglês](../../docs/USER-GUIDE.en.md). Abra qualquer um dos arquivos Markdown diretamente no ArkhMD para experimentar os exemplos de leitura. A etapa 09.4 acrescenta apenas documentação; a interface atual está em português e a distribuição pública continua pendente.

## Atualizando para a Etapa 09.3

[Arquitetura vigente](../../docs/ARCHITECTURE.md), [contrato IPC](../../docs/IPC.md) e [guia de contribuição](../../CONTRIBUTING.md). Evidências de licenças coletadas e triadas; lacunas e revisão dos artefatos em [docs/LICENSES.md](../../docs/LICENSES.md). Somente documentação e testes de consistência documental; sem alterações de runtime ou dependências.

## Atualizando para a Etapa 09.2

Índice preliminar de licenças e coleta offline de evidências: `npm run licenses:collect -- /caminho/para/diretorio-novo`. Consulte [THIRD_PARTY_LICENSES.md](../../THIRD_PARTY_LICENSES.md) e [docs/LICENSES.md](../../docs/LICENSES.md). Coleta integral e revisão dos artefatos permanecem requisitos antes da distribuição. Sem mudanças de runtime ou dependências.

## Atualizando para a Etapa 09.1.1

O responsável atualizou Ammonia para 4.2.5, Pulldown-cmark para 0.13.6 e serde_json transitiva para 1.0.157. A auditoria local de 2026-12-07 não reportou vulnerabilidades e manteve cinco avisos de manutenção Rust. Consulte `docs/DEPENDENCIES.md` para a resolução efetiva, os achados e os testes necessários após a atualização. Homologação nativa pendente; sem release.

## Atualizando para a Etapa 09.1

Inventário offline dos lockfiles, triagem preliminar de avisos e comandos explícitos de manutenção do espaço em disco. Consulte `docs/DEPENDENCIES.md`. Entrega inicial somente de inventário; consulte 09.1.1 para auditorias e atualizações de segurança posteriores.

## Atualizando para a Etapa 08.8

Consolidação dos cinco testes stress release aprovados no Arch e das medições desktop, com roteiro integrado em `docs/QUALIFICATION.md`. Alterações exclusivamente documentais; homologação integral, auditoria de dependências e validação multiplataforma pendentes. Sem release ou mudanças de runtime.

## Atualizando para a Etapa 08.7

Gerador offline de documentos e testes dos limites existentes de arquivo, renderizador e sessão. Consulte `docs/STRESS.md` para os ensaios release explícitos e medições de memória em ciclos no desktop. Sem alterações no runtime de produção; homologação nativa pendente.

## Atualizando para a Etapa 08.6

Leituras nativas conferem metadados e tipos novamente. Filtros estruturais PNG, GIF e WebP recusam animações; imagens locais com múltiplos hardlinks no Unix são recusadas. Consentimento remoto, HTTPS e limites preservados, com verificações adicionais de endpoint e cabeçalhos. Consulte `docs/SECURITY.md` e `src-tauri/examples/resources-review.md`. Sem novas dependências ou permissões; homologação nativa pendente.

## Atualizando para a Etapa 08.5

Removido IPC legado `render_document` sem uso e sua permissão. Mantidos abertura nativa, renderizador e benchmark; estilos finitos retêm apenas a última declaração válida por propriedade. Consulte `docs/SECURITY.md` para inventário, fixture e roteiro de validação nativa. Sem novas dependências ou mudanças de CSP/sandbox. Homologação nativa pendente.

## Atualizando para a Etapa 08.4

O overlay confiável de cópia agrupa eventos de layout, mantém fallback de 150 ms para o WebKit sem scripts e acompanha movimento em uma sequência curta de frames. A verificação de alterações externas para sem documento ativo ou enquanto o documento pai estiver oculto. Sem mudanças nativas, dependências, permissões ou lockfiles. Consulte `docs/PERFORMANCE.md` para os resultados V51 e medições comparáveis de CPU V52. Homologação nativa pendente.

## Atualizando para a Etapa 08.3

Mutações da sessão não clonam mais o HTML ativo apenas para sinalizar sucesso. O comando inicial retorna somente aviso ou nulo; a lista de sessão existente entrega o conteúdo do leitor. Consulte `docs/PERFORMANCE.md` para o benchmark de sessão e amostragem de memória. Sem novas dependências ou permissões; homologação nativa pendente.

## Atualizando para a Etapa 08.2

O renderer Rust consome o vetor de eventos existente diretamente e reutiliza as regras constantes do Syntect. Fallback, sanitização e políticas de recursos permanecem intactos. Consulte `docs/PERFORMANCE.md` para a referência nativa V49 e comparação repetida V50. Resultados V50 registrados no guia de desempenho; homologação integral pendente.

## Atualizando para a Etapa 08.1

Diagnóstico de desenvolvimento opcional: benchmark Rust offline em release, documentos sintéticos, CPU/RSS/PSS da árvore de processos Linux e tempo de inicialização manual. Veja `docs/PERFORMANCE.md` para medições reproduzíveis com preferências isoladas. Sem alterações no funcionamento, dependências ou lockfiles. Linha de base nativa pendente.

## Atualizando para a Etapa 07.8

Falhas ao alterar a política de restauração da sessão mantêm erro próprio e permitem repetir a escolha, em vez de salvar apenas a posição. Checkpoints periódicos do frontend ficam pausados até confirmação; o fechamento nativo continua seguindo a política em disco. Consulte o roteiro integrado em `docs/VALIDATION.md`. Sem alteração de dependências ou formato de configuração.

## Atualizando para a Etapa 07.7

Ative Configurações > Documentos > Restaurar documentos ao iniciar para manter a ordem, seleção e posição aproximada dos documentos. Desativado por padrão, independente do histórico. Abertura explícita a frio tem precedência; documentos restaurados são revalidados, imagens ficam bloqueadas até recarga manual e arquivos indisponíveis são ignorados com aviso. Pesquisa e autorizações não são persistidas. Sem novas dependências; veja `docs/SETTINGS.md` e `docs/VALIDATION.md`.

## Atualizando para a Etapa 07.6b

O documento ativo é verificado por metadados aproximadamente a cada três segundos enquanto disponível. Recarregue pelo cabeçalho do leitor ou pelo aviso; Ignorar oculta o estado atual até ele mudar ou haver troca/recarga. A recarga usa o leitor nativo e solicita novamente consentimentos de recursos. Falha de leitura preserva o documento anterior. Pesquisa e posição aproximada são mantidas; ative a recarga automática em Configurações > Documentos (desativada por padrão). A recarga automática é offline e usa o modo manual se o novo conteúdo tiver imagens Markdown ou HTML incorporado. Consulte `docs/VALIDATION.md`. Sem dependências novas.

## Atualizando para a Etapa 07.5

A tela de boas-vindas apresenta até 20 documentos recentes. Configurações > Documentos permite desativar e limpar o histórico local; também é possível remover entradas individualmente sem excluir arquivos. A reabertura usa IDs opacos e o leitor nativo, com as autorizações existentes. Consulte `docs/SETTINGS.md` e `docs/VALIDATION.md`. Sem dependências novas.

## Atualizando para a Etapa 07.4

Linux: Configurações > Desempenho permite escolher os três perfis. Salvar explicitamente e reiniciar completamente. O ambiente atual e o perfil salvo aparecem separados; antes da primeira gravação, o registro desktop continua fornecendo o ambiente. O perfil salvo prevalece sobre essas variáveis e `system` explícito remove ambos os contornos. Para recuperação, fechar todas as instâncias e executar `ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd`. O override é temporário. Não é necessário registrar novamente após recompilar. Veja `docs/LINUX-GRAPHICS.md` para precedência e homologação. Windows/macOS sem controles ativos; sem dependências novas.

## Atualizando para a Etapa 07.3

Tema e zoom são restaurados pelo armazenamento Rust antes do primeiro documento. Modal, rodapé e atalhos nativos de zoom salvam alterações automaticamente por dois comandos de aplicação específicos. Aguarde a indicação de gravação concluída antes de fechar imediatamente após uma alteração; falhas mantêm a sessão utilizável. Sem alteração de dependências ou perfil gráfico. Consulte `docs/SETTINGS.md` e `docs/VALIDATION.md`.

## Atualizando para a Etapa 07.1

O armazenamento de preferências em Rust utiliza o diretório de configuração do aplicativo fornecido pelo Tauri e o arquivo versionado `settings.conf`. Valida tema e zoom, preserva arquivos inválidos ou de versões futuras e disponibiliza gravação explícita por arquivo temporário. A inicialização somente lê; a interface ainda não aplica ou salva preferências. Sem novas dependências, IPC, permissões ou mudanças no registro gráfico Linux. Consulte `docs/SETTINGS.md` e `docs/VALIDATION.md`. O hotfix 06.5.1 de sintaxe do teste Rust integra a base necessária.

## Atualizando para a Etapa 06.5

O responsável confirmou a etapa 06.4 no Arch Linux. A revisão melhora o contraste do texto verde nas superfícies claras do leitor, incluindo links, marcadores, títulos de detalhes e botões Copiar no Arkh Light. A fixture integrada `src-tauri/examples/rendering-review.md` reúne renderização, pesquisa, cópia, tabelas, alertas, details e marcação bloqueada. Isolamento e lógica de execução preservados; consultar `docs/VALIDATION.md` para homologação. Auditoria integral de segurança e desempenho ainda pendente.

## Atualizando para a Etapa 06.4

Tabelas possuem cabeçalhos, rodapés e legendas mais definidos, com rolagem horizontal local para conteúdo largo. Listas aninhadas e checklists somente leitura preservam texto e numeração. Citações comuns, detalhes expansíveis, listas de definição e teclas recebem apresentação integrada aos temas. Sem novas permissões de HTML, dependências, IPC ou alterações nos lockfiles. O responsável confirmou os alertas após o patch corrigido 06.3; veja `src-tauri/examples/rich-content-check.md` e `docs/VALIDATION.md` para os testes visuais.

## Atualizando para a Etapa 06.3

Os cinco alertas Markdown no padrão GitHub (NOTE, TIP, IMPORTANT, WARNING e CAUTION) são reconhecidos pelo parser Rust existente e estilizados localmente nos quatro temas. Use `> [!NOTE]` em uma linha própria, seguido de Markdown em citação. Citações comuns e código literal permanecem preservados. Alertas são conteúdo do documento, não avisos confiáveis do aplicativo; aninhamento segue o parser. Sem nova dependência ou permissão. O responsável confirmou o hotfix de cópia; consultar `src-tauri/examples/alerts-check.md` e `docs/VALIDATION.md` para homologação nativa.

## Atualizando para o Hotfix 06.2.1

Os botões Copiar recebem gestos no pai confiável, alinhados ao cabeçalho dos blocos. O leitor continua sem scripts; seleção normal e cópia manual permanecem inalteradas. O responsável confirmou o funcionamento da cópia no Arch Linux; checklist completo de alinhamento permanece pendente. Recompilar frontend/aplicativo e manter o perfil gráfico Linux existente. Sem dependências ou lockfiles novos.

## Atualizando para a Etapa 06.2

O nome da linguagem declarada aparece ao lado de Copiar, inclusive quando o realce usa fallback de texto simples. Aliases comuns são normalizados em Rust; declaração ausente ou fora da lista exibe Código, e texto simples explícito exibe Texto simples. Sem detecção automática ou garantia de gramática. Rótulos não fazem parte da cópia ou da pesquisa. Nenhuma nova dependência ou alteração dos lockfiles.

## Atualizando para a Etapa 06.1

Blocos cercados com linguagem reconhecida recebem realce offline em Rust (Syntect 5.3.0); toda saída permanece sanitizada. Paletas nos quatro temas, controles de cópia/pesquisa/zoom preservados e fallback de texto simples para linguagens desconhecidas ou limites de processamento. Sem novo IPC ou scripts no leitor. Rótulos de linguagem são fornecidos pela 06.2. Resolver a dependência Cargo autorizada uma vez com `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol`, revisar lockfile e árvore de features, depois executar validação travada. Build e homologação nativa do realce pendentes; consultar `docs/VALIDATION.md` e `src-tauri/examples/syntax-check.md`.

## Atualizando para a Etapa 05.5

A janela principal desativa explicitamente o inspetor da WebView, inclusive em debug. O menu de contexto nativo não é bloqueado, preservando seleção e cópia conforme a plataforma. Ao navegar para um tópico de outro documento, o foco retorna ao tópico escolhido; o contador de documentos e as indicações de atalhos de zoom melhoram a acessibilidade. O responsável confirmou 05.3c, 05.3c.1 e 05.4 no Arch Linux. Recompile com `npm run desktop:build` para aplicar a configuração; consulte `docs/VALIDATION.md` para testes nativos. Preserve o perfil gráfico Linux selecionado e os dois lockfiles.

## Atualizando para a Etapa 05.4

Use Copiar acima de um bloco de código para copiar seu texto renderizado, preservando indentação e quebras de linha. A seleção normal e Ctrl/Cmd+C continuam sendo o comportamento nativo da WebView. O feedback reflete o resultado da API de clipboard; se indisponível, selecione o código manualmente. O leitor sem scripts e as permissões permanecem inalterados. Validação nativa da área de transferência pendente; veja `docs/VALIDATION.md`.

## Atualizando para a Etapa 05.3c

Alterne entre documentos abertos para restaurar a posição de leitura e o termo, visibilidade e ocorrência selecionada da pesquisa individual. A restauração não rola até o resultado automaticamente; a navegação explícita por tópico tem precedência. A seção ativa é recalculada pela posição de leitura. A rolagem é aproximada após mudança de largura/zoom ou carregamento tardio de imagens; tema e zoom continuam globais na sessão. Fechar um documento descarta seu estado visual; nada é persistido. Sem nova dependência ou IPC. Homologação nativa pendente; consulte `docs/VALIDATION.md`.

## Atualizando para a Etapa 05.3b (histórico)

Abra arquivos Markdown normalmente: eles aparecem em ordem de abertura na sidebar Documentos. Selecione o nome para alternar o leitor e expandir/recolher seu sumário, use a seta para alternar um sumário já conhecido sem trocar o leitor e selecione um tópico para navegar. A opção Fechar documento no menu de três pontos remove somente o snapshot em memória; fechar o ativo seleciona o próximo ou anterior e fechar o último retorna às boas-vindas. Nomes iguais recebem sufixos com IDs da sessão. Notificações de abertura nativa atualizam um snapshot autoritativo Rust por três comandos específicos (`list_documents`, `select_document`, `close_document`); nenhum caminho, dependência nova ou alteração de lockfiles. Restauração da rolagem e estado de busca por documento ficam na 05.3c. Homologação nativa pendente; consulte `docs/VALIDATION.md`.

## Atualizando para a Etapa 05.3a (histórico)

A sessão Rust mantém snapshots dos documentos nativos em ordem de abertura, identificados pelo caminho canônico. Temporariamente, use Abrir (Ctrl/Cmd+O), arraste ou o fluxo existente de instância única para selecionar um arquivo aberto anteriormente; isso reutiliza o snapshot, sem reler o conteúdo ou carregar imagens novamente. O leitor continua exibindo um documento; o painel expansível e os controles de fechamento ficam para 05.3b, e a restauração da rolagem por documento para 05.3c. Limites defensivos provisórios: 64 documentos e 64 MiB de payload lógico armazenado (não memória medida do processo). Reinicie para limpar a sessão neste incremento. Sem novas dependências, permissões ou alterações de lockfiles. Homologação nativa pendente; veja `docs/VALIDATION.md`.

## Atualizando para a Etapa 05.2

Use os botões menos/mais na barra inferior ou Ctrl/Cmd+- e Ctrl/Cmd++ (também =); clique no percentual ou pressione Ctrl/Cmd+0 para restaurar 100%. A escala de texto varia de 80% a 160% e é mantida durante a sessão. Apenas a tipografia do leitor muda; a posição de rolagem após reflow é aproximada. Sem novas dependências ou permissões. O hotfix 05.2.2 migra os atalhos de zoom para o menu nativo Exibir, sem depender do foco no DOM do leitor. O responsável confirmou os atalhos nativos no Arch Linux; demais plataformas permanecem pendentes. Veja `docs/VALIDATION.md`.

## Atualizando para a Etapa 05.1

Use Pesquisar (Ctrl+F / Cmd+F), digite um termo literal, navegue com Enter / Shift+Enter ou as setas e alterne a barra pelo botão Pesquisar ou atalho. Escape e o botão Fechar também fecham a barra. Rust pesquisa blocos do texto renderizado sem distinguir maiúsculas/minúsculas (preserva acentos; sem regex ou normalização Unicode completa), com até 1.000 resultados exibidos. O frontend confiável destaca texto no leitor sem scripts; o comando de busca não lê arquivos nem acessa a rede. Preserve os dois lockfiles, execute `bash scripts/validate.sh --fix-format --no-run` e `npm run desktop:build`. Homologação nativa pendente; veja `docs/VALIDATION.md`.

## Atualizando para a Etapa 04.3.2c

Os futuros pacotes declaram `.md` e `.markdown` (`text/markdown`); no macOS, ArkhMD é visualizador alternativo, não editor ou proprietário do tipo. O empacotamento permanece desativado e `npm run desktop:build` continua gerando somente o executável. Sem alteração do registro Linux local ou das associações padrão. Inspeção de pacotes e testes de associação nativa ficam para a etapa 10; consulte `docs/FILE-ASSOCIATIONS.md`. O responsável confirmou o checklist de regressão 04.3.2b no Arch Linux; Windows/macOS ainda não homologados. Execute `bash scripts/validate.sh --no-run` e recompile se necessário, sem resolver novamente os lockfiles.

## Atualizando para a Etapa 04.3.2b (histórico)

Aplique sobre a exportação validada após 04.3.2a.1. Preserve os dois lockfiles; não há dependências novas. Execute `bash scripts/validate.sh --fix-format --no-run` no Linux e recompile com `npm run desktop:build`. A abertura pelo Finder/Launch Services usa eventos nativos do Tauri no macOS; aceita um único arquivo local e reutiliza a fila limitada e as autorizações do leitor. No Windows, os argumentos de processo continuam sendo usados, com rejeição de caminhos relativos ambíguos a uma unidade ou raiz. Veja `docs/VALIDATION.md` para testes por plataforma. As associações de pacotes e homologação nativa permanecem pendentes; não há instalador nesta etapa.

## Atualizando para a Etapa 04.3.2a (histórico)

Aplique após 04.3.1b. Plugin oficial Single Instance autorizado, fixado em 2.5.4 e somente Rust. Execute `npm run build` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` uma vez para resolver a nova entrada do Cargo.lock e dependências transitivas necessárias. Revise o diff, preserve package-lock.json e execute `bash scripts/validate.sh --fix-format --no-run`. Recompile com `npm run desktop:build` e teste abertura repetida pelo Dolphin, caminhos relativos de outro diretório, arquivos inválidos, foco/minimização, ícone na barra de título e gerenciador de tarefas e consentimentos nativos. `enableGTKAppId` corresponde à entrada desktop existente; preserve caminhos do binário e ícone registrados. Debug e release compartilham identificador; feche a outra versão antes de testar. Linux exige D-Bus de sessão para o transporte de instância única. Pedidos durante leitura nativa podem ser recusados; tente novamente após concluir. Homologação nativa e integração Windows/macOS pendentes.

## Compatibilidade gráfica Linux (05.3c.1)

Os comandos antigos abaixo definem o ambiente herdado; o perfil salvo pela interface tem precedência desde a 07.4. No Linux, feche completamente o ArkhMD antes de trocar de perfil. Use `python3 scripts/linux_graphics.py --graphics-mode dmabuf` para iniciar o release local, ou `python3 scripts/register-linux.py --wayland-compat --graphics-mode dmabuf --update-graphics-mode` para atualizar registros locais reconhecidos (incluindo o alias KDE). Atualize o cache KDE com `kbuildsycoca6`. O perfil opcional `compositing` é uma alternativa; `system` retorna ao ambiente herdado original. Este hotfix não exige recompilação. Veja `docs/LINUX-GRAPHICS.md` para homologação e reversão. Esses contornos não corrigem a causa raiz no WebKitGTK.

## Compatibilidade do ícone no KDE (04.3.2a.1)

Se o KWin informar `desktopFile: arkhmd` e o registro for `br.com.arkhtech.arkhmd.desktop`, feche o ArkhMD, execute `python3 scripts/register-linux.py --wayland-compat` e `kbuildsycoca6`, então reabra. O contorno de desenvolvimento opcional cria um alias oculto `arkhmd.desktop` com o mesmo ícone e executável, sem modificar o registro original nem anunciar outro manipulador MIME. Não exige recompilação. Para reverter, confira e remova somente o alias e atualize o cache. Instância única e ícone na barra de título confirmados pelo responsável no Arch Linux; demais verificações e plataformas pendentes.

## Refinamento visual (04.3.1a)

Os quatro temas são selecionados na barra inferior. Use o botão circular de informações para consultar os dados do aplicativo e a assinatura Powered by Arkh-Tech. Os ícones foram atualizados sem alterar abertura nativa ou permissões. Execute `bash scripts/validate.sh --fix-format` e recompile o release para atualizar o executável registrado. Layout e modal Sobre aprovados pelo responsável. A etapa 04.3.1b aplica o conceito aprovado de documento verde com símbolo Markdown branco a todos os ícones. Homologação do ícone nativo pendente.

## Atualizando para a Etapa 04.3.1

Preserve os dois lockfiles e execute `bash scripts/validate.sh --fix-format --no-run`. Compile localmente com `npm run desktop:build`. Abra `./src-tauri/target/release/arkhmd "$PWD/README.pt-BR.md"`; sem argumento, abre boas-vindas. Arquivos inválidos exibem erro e boas-vindas. O documento passa pelo leitor nativo e pelas mesmas autorizações de imagens.

No Linux, execute opcionalmente `python3 scripts/register-linux.py` para registrar o binário local no menu de aplicativos e em **Abrir com** do Dolphin. Sem sudo, sem alteração do leitor padrão, sem empacotamento. O arquivo `br.com.arkhtech.arkhmd.desktop` fica no diretório `applications` de `$XDG_DATA_HOME` ou, por padrão, `~/.local/share`. Para retirar o registro, confira e remova somente essa entrada de desenvolvimento; não apague outras associações. Mantenha o binário e o ícone no caminho registrado. Testes do script: `python3 -m unittest discover -s tests -p 'test_linux_registration.py'`. Naquela etapa, integração Windows/macOS e instância única ainda estavam planejadas. Consulte 04.3.2a acima para o novo comportamento.


## Atualizando para a Etapa 04.2.4

Aplique após 04.2.3. Plugin HTTP oficial 2.10.0 fixado, somente Rust. Execute `npm run build` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` uma vez para resolver a mudança autorizada no Cargo.lock. Revise o diff; execute `bash scripts/validate.sh --fix-format`. Teste `src-tauri/examples/remote-images-check.md`. HTTPS/443, IPv4 público verificado, sem redirecionamentos/proxies, downloads raster limitados, sem autorização ou cache persistente. Cancelar ou falhar a rede preserva texto; SVG remoto permanece bloqueado.

## Atualizando para a Etapa 04.2.2c

Aplique após 04.2.2b e preserve os dois lockfiles. Execute `bash scripts/validate.sh --fix-format`. Abra `src-tauri/examples/external-links-check.md` e teste ativação direta, cancelamento, repetição, confirmação, âncoras e troca de documento. A nova interação exige validação nativa; o leitor permanece sem scripts.

## Atualizando para a Etapa 04.2.2b (histórico)

Aplique após 04.2.2a. Execute `npm run build` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` uma vez sem `--locked` para resolver a dependência autorizada Opener 2.7.3. Revise o diff do Cargo.lock; preserve package-lock.json. Execute `bash scripts/validate.sh --fix-format`. Abra `src-tauri/examples/external-links-check.md`, selecione um destino na barra Links externos, clique em Abrir no navegador e confirme ou cancele no diálogo nativo. Links no documento sem scripts ainda levam ao catálogo copiável, não diretamente ao navegador. Sem navegação externa ou requisições automáticas na WebView.

## Atualizando para a Etapa 04.2.2a (histórico)

Aplique após o hotfix 04.2.1. Preserve ambos os lockfiles e execute `bash scripts/validate.sh --fix-format`. Abra `src-tauri/examples/external-links-check.md`; links web apontam para endereços copiáveis no documento, sem conexão ou abertura de navegador. Naquela etapa, o Opener oficial ainda aguardava autorização.

## Atualizando para a Etapa 04.2.1

Links fragmentários internos e IDs de títulos são processados em Rust. Sem novas dependências ou permissões. Aplique o patch, preserve ambos os lockfiles e execute `bash scripts/validate.sh --fix-format`. Abra `src-tauri/examples/anchors-check.md` para verificar a navegação nativa. O responsável confirmou Ctrl+O e arraste no Arch Linux após a Etapa 04.1.3.

## Atualizando para a Etapa 04.1.3

Após aplicar o patch, execute `npm run build` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` uma vez sem `--locked` para resolver a dependência de diálogo autorizada. Revise o diff do Cargo.lock e execute `bash scripts/validate.sh --fix-format`. Preserve package-lock.json. O plugin exige Rust 1.94 ou superior. Valide seletor e acelerador manualmente.

## Atualizando da Etapa 03.2

Aplique o patch incremental, preserve os dois lockfiles, execute as validações abaixo e `npm run dev:local`. O novo comando `render_document`, limitado à janela main, recebe somente nome e texto, nunca um caminho no disco. O seletor e o arrastar e soltar precisam de testes nativos em cada plataforma.

## Atualizando da Etapa 02

Nenhuma mudança de dependências ou permissões na Etapa 03. Preserve ambos os lockfiles; execute `npm ci` se as dependências não estiverem instaladas e depois os comandos de validação abaixo e `npm run dev`.

## Atualizando da Etapa 01

Execute `npm install` e `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` uma vez sem `--locked` para resolver as novas dependências fixadas. Revise os diffs dos dois lockfiles; não apague os arquivos existentes nem execute `cargo update`. Depois use as verificações com `--locked` abaixo.

## Ambiente de desenvolvimento

- Rust com Cargo, suporte à edition 2024, rustfmt e Clippy; versão exata do compilador homologado ainda pendente.
- Node.js 22.16.0 e npm 10.9.2 (referência do frontend).
- Tauri CLI 2.13.0; [pré-requisitos oficiais](https://v2.tauri.app/start/prerequisites/).

No Arch Linux, confira os pré-requisitos oficiais e instale os pacotes ausentes em um sistema totalmente atualizado:

```sh
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg xdotool
```

Somente na configuração inicial: resolva os lockfiles, revise-os e adicione-os ao Git. A exportação mais recente inclui os dois lockfiles reais; se já existirem, preserve-os.

```sh
npm install
cargo install tauri-cli --version '=2.13.0' --locked
cargo generate-lockfile --manifest-path src-tauri/Cargo.toml
npm run dev:local
```

## Inicialização no desenvolvimento

Prefira `npm run dev:local` para compilar o frontend e iniciar uma janela debug com recursos incorporados e o Cargo.lock existente. Feche o aplicativo e repita o comando após alterações; esse modo não possui recarregamento automático. `npm run dev` permanece disponível para desenvolvimento convencional, e `npm run dev:linux:compat` é uma alternativa opcional no Linux. `npm run desktop:build` compila o executável release sem instalador. Nenhuma configuração gráfica é imposta. O responsável observou inicializações bem-sucedidas em debug incorporado e release no Arch Linux; mais de cinco inicializações consecutivas em debug local funcionaram. A estabilidade do release em múltiplas inicializações e a causa raiz permanecem não confirmadas.

```sh
npm run dev:local
```

Execute a validação local completa com `bash scripts/validate.sh --no-run`. Sem `--no-run`, o script abre a janela debug com recursos incorporados após todas as verificações passarem. Use `--fix-format` somente quando quiser aplicar rustfmt ao código Rust. As dependências devem estar instaladas; o script não as instala nem atualiza.

Nas instalações posteriores, utilize `npm ci` e preserve os dois lockfiles. Consulte [AGENTS.md](../../AGENTS.md) e [validação](../../docs/VALIDATION.md).

```sh
npm run check
npm run build
npm test
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --manifest-path src-tauri/Cargo.toml --locked --all-targets --features custom-protocol
cargo test --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets --features custom-protocol -- -D warnings
```

Prévia somente da interface no navegador (IPC nativo do motor indisponível): após `npm run build`, execute `python3 -m http.server 8080 --bind 127.0.0.1 --directory dist` e abra `http://127.0.0.1:8080`. É apenas um recurso de desenvolvimento, não um requisito de servidor do aplicativo.

A Etapa 04.1.1 revisa o atalho Abrir e o arraste nativo para manter a janela nas páginas do aplicativo. A homologação nativa permanece pendente.

[Roadmap](../../ROADMAP.md) · [Arquitetura](../../docs/ARCHITECTURE.md) · [Licença](../../LICENSE)
