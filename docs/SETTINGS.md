# ArkhMD — Preferências locais (Etapas 07.1–07.6b)

## Escopo

A etapa 07.1 estabelece o armazenamento local em Rust; 07.2 acrescenta a interface de configurações; 07.3 integra leitura e gravação automáticas de tema/zoom por IPC específico. A etapa 07.4 integra a escolha gráfica Linux à interface e ao início do processo, mantendo os scripts de registro como fallback.

## Local e formato

Tauri 2.13.0 resolve `app.path().app_config_dir()` com o identificador `br.com.arkhtech.arkhmd`. Em Linux, normalmente `$XDG_CONFIG_HOME/br.com.arkhtech.arkhmd`, ou `~/.config/br.com.arkhtech.arkhmd`. Windows e macOS usam os diretórios nativos resolvidos pelo Tauri, não caminhos hardcoded. O nome de arquivo é sempre `settings.conf`:

```ini
version=1
theme=arkh-dark
zoom=100
```

O formato próprio é propositalmente restrito (não é um parser INI genérico). UTF-8, máximo de 4096 bytes, três linhas ordenadas, LF/CRLF, sem comentários, duplicatas ou campos extras. Tema: `arkh-dark`, `arkh-light`, `charm-dark`, `charm-light`. Zoom: 80–160 em passos de 10. Defaults: Arkh Dark, 100%. Versões diferentes de 1 não são migradas automaticamente. Alterações futuras do esquema exigem migração explícita e revisão de compatibilidade.

## Leitura e gravação

- `SettingsStore::load` retorna defaults se não há arquivo. Erros de formato, versão, tamanho, caminho e I/O são distinguíveis. O setup registra o store sem I/O; a interface solicita a leitura antes do primeiro documento, sem criar arquivos. Falha não impede a inicialização. A mensagem não inclui caminho nem conteúdo.
- `SettingsStore::save` recebe `Settings` validado por tipo, não uma estrutura livre ou caminho de entrada. O acesso é serializado no store. Não sobrescreve configuração inválida ou de versão desconhecida. Cria o diretório somente na primeira gravação explícita de preferência, reserva temporário com `create_new`, usa permissões 0600 em Unix, escreve e sincroniza o arquivo, fecha e substitui por `rename` no mesmo diretório. Se a substituição falhar, não apaga o destino como alternativa; tenta remover somente o temporário próprio. Temporários deixados após interrupção abrupta não são apagados automaticamente.
- A verificação de tipo/links usa metadados de caminho para o diretório final e arquivo (inclui reparse points Windows). Não é um sandbox contra processos locais concorrentes, ancestrais simbólicos, hardlinks ou montagens. O mutex não coordena outros processos; a instância única existente reduz concorrência normal. Não há garantia universal de atomicidade/durabilidade em todos os sistemas de arquivos ou após perda de energia; não é feito fsync do diretório. Homologar Windows/macOS antes da distribuição.

## Privacidade e continuidade

`settings.conf` não armazena caminhos, histórico, HTML, texto Markdown, conteúdo de pesquisa, área de transferência, consentimentos de recursos ou dados de rede. Não há telemetria, localStorage, banco de dados, plugin ou comando genérico de disco. Apenas o núcleo Rust acessa arquivos; a janela principal pode solicitar leitura e gravação de tema/zoom pelos dois comandos específicos da 07.3; 07.4 trata a escolha de perfil gráfico antes da inicialização; 07.5 trata históricos em arquivo separado; 07.6–07.7 tratarão recarga e sessão com política de privacidade própria. Não reutilizar o arquivo de preferências como armazenamento irrestrito de conteúdo.

Referências: https://docs.rs/tauri/2.13.0/tauri/path/struct.PathResolver.html ; https://doc.rust-lang.org/std/fs/fn.rename.html .

## Interface (07.2, atualizada na 07.3)

A engrenagem na barra superior abre o modal. Aparência contém quatro rádios com prévias dos temas; Leitura contém controle de 80–160% e restauração para 100%. Ambos usam os controladores existentes, sem duplicar o estado. Os valores da barra inferior são refletidos ao reabrir o modal; alterar as opções atualiza imediatamente o leitor. Fechar não desfaz alterações. Reiniciar restaura os valores válidos salvos; se o arquivo ainda não existe, usa os defaults. Geral apresenta informações; Documentos apresenta os controles de histórico desde 07.5. Desde 07.4, Desempenho permite salvar o perfil Linux para a próxima inicialização.

Fundo inert, foco inicial no X, Tab/Shift+Tab contidos no modal e retorno de foco ao fechar. Escape, X, Fechar e clique no fundo fecham. Ações de busca, zoom nativo e cópia são protegidas durante modais; a sincronização de documentos recebidos pelo sistema é retomada ao fechar. O diálogo nativo de abertura continua independente. Não introduz scripts no iframe. Os novos comandos são restritos à configuração local.

## Integração 07.3

- `get_settings()` retorna `[theme, zoom]`; `save_settings(theme, zoom)` aceita somente os dois valores finitos validados por `Theme::from_id` e `Settings::new`. O diretório continua resolvido pelo Tauri, nunca fornecido no IPC. Ambos executam o I/O em `spawn_blocking`; mensagens não incluem caminho/conteúdo. A capability `main` acrescenta somente `allow-get-settings` e `allow-save-settings`, declaradas em `build.rs` e nos manifests gerados. Sem permissões genéricas, novos plugins ou dependências.
- A interface restaura antes de renderizar o primeiro documento e bloqueia controles de preferência durante a leitura. O coordenador `preferences.ts` não grava ao restaurar; defaults de arquivo ausente só são gravados depois de mudança efetiva. Tema/zoom continuam aplicados imediatamente pelo modal, rodapé e aceleradores nativos.
- Uma gravação por vez; mudanças intermediárias são agregadas à última escolha enquanto há I/O pendente. Não há debounce temporal. A indicação de sucesso só aparece após confirmação de gravação do snapshot mais recente. Erro de leitura deixa o padrão em memória e desabilita persistência até reiniciar; não sobrescreve arquivo inválido. Erro de escrita preserva a apresentação, informa falha e oferece Tentar novamente no modal.
- Aguardar “Preferências salvas” antes de fechar imediatamente após alterar um valor. Não há bloqueio de encerramento nem garantia de gravação em saída abrupta; o último snapshot confirmado é o esperado na próxima execução. Não há escrita de sessão, histórico ou perfil gráfico nesta entrega.

## Integração 07.4

O perfil gráfico Linux usa `graphics.conf` separado de `settings.conf`:

```ini
version=1
mode=dmabuf
```

Mesmo diretório nativo, limite de 4096 bytes, dois campos ordenados, valores finitos e política de leitura/gravação do store. Nenhuma migração do tema/zoom. A preferência ausente mantém ambiente herdado; inválida ou de versão futura não é sobrescrita. `get_graphics` retorna suporte, classificação do ambiente atual, perfil salvo opcional e indicador de recuperação; `save_graphics(mode)` recebe somente ID validado. Em Windows/macOS a opção é desativada, sem persistência gráfica. O perfil não muda em tempo real. Ver `docs/LINUX-GRAPHICS.md` para precedência, reexecução antes do Tauri e modo de recuperação. A aplicação não encerra/reinicia automaticamente.

## Integração 07.5 — Histórico de documentos

`recent.conf`, no mesmo diretório nativo, guarda apenas o esquema, o estado ativo e os caminhos canônicos UTF-8 dos últimos 20 documentos abertos com sucesso. Formato texto com `version=1`, `enabled=true` ou `enabled=false`, e uma linha por caminho (sem caracteres de controle). A ausência do arquivo significa histórico ativo e vazio. Não guardar Markdown, HTML, consentimentos, pesquisa, posições ou horários. Não ler os arquivos listados até reabertura explícita. Caminhos não representáveis ou excessivos são omitidos. O limite de leitura é 128 KiB; arquivo inválido/futuro não é sobrescrito.

A tela de boas-vindas mostra nome e pasta, com botão de remover e limpar; Configurações > Documentos permite limpar ou desativar. Desativação esvazia a lista e é persistente; reativação começa vazia. Isso não elimina documentos, snapshots já abertos ou cópias/backups do histórico. Não há apagamento forense garantido. Gravação por temporário exclusivo e rename; falha mantém última lista salva e sinaliza erro. Para arquivo inválido, fechar o aplicativo e arquivar/remover conscientemente apenas `recent.conf` antes de reiniciar, se quiser redefinir o histórico. Não editar durante execução.

## Integração 07.6a — Recarga manual

Configurações > Documentos explica o monitoramento heurístico do documento ativo e a recarga manual pelo cabeçalho. Não há nova preferência persistente, acesso automático a imagens ou alteração de settings.conf, graphics.conf ou recent.conf. A opção automática será revisada separadamente na 07.6b.


## Integração 07.6b — Recarga automática opcional

Em Configurações > Documentos, ativar `Recarregar automaticamente`. O padrão é manual, inclusive se `reload.conf` não existir. O arquivo separado é salvo somente por alteração explícita, com limite de 4096 bytes, versão 1 e valor booleano finito:

```ini
version=1
automatic=true
```

Os comandos específicos `get_auto_reload` e `set_auto_reload` usam SettingsStore. Se a leitura falhar, permanece manual; se a escrita falhar, permanece o último valor confirmado. A recarga automática não abre imagens nem HTML incorporado, não pede consentimento e não acessa a rede: nesses casos mantém o leitor anterior e oferece recarga manual com consentimentos existentes. Nenhum caminho, conteúdo ou autorização é armazenado nessa preferência.

## Integração 07.7 — Sessão de leitura opcional

Em Configurações > Documentos, ative Restaurar documentos ao iniciar (padrão false). `session.conf`, separado do histórico, guarda ordem, caminho canônico UTF-8, índice do ativo e progresso relativo (0–1000). Formato: `version=1`, `enabled=true`, `active=0` (ou `none`), depois uma linha por arquivo no formato `progresso<TAB>caminho`. Limites de 64 entradas e 512 KiB. Desativar limpa a sessão persistida, não o histórico nem os arquivos originais; para privacidade completa desative ambos. Não guarda texto Markdown, pesquisas, detalhes expansíveis, HTML, URLs ou consentimentos.

A sessão restaura somente em abertura sem argumento. Abertura explícita a frio prioriza o arquivo solicitado e inicia nova sessão. Arquivos inexistentes, movidos, inválidos ou fora dos limites são ignorados com aviso; os omitidos não integram o próximo checkpoint parcial. Se toda abertura inicial falhar e não houver documento, preservar a sessão salva até nova abertura válida ou escolha explícita da opção. Imagens ficam bloqueadas até recarga manual e nova autorização. Não registrar reaberturas automáticas no histórico. Posição aproximada; o frontend envia apenas IDs e progressos a cada dois segundos enquanto disponível e após transições; Rust salva ordem/seleção e a última posição recebida na tentativa de fechamento normal. Aguardar Sessão salva, sobretudo após mudar a opção. Falhas não impedem fechar; não há garantia de gravação em saída abrupta. Formato inválido/futuro é preservado; não editar a configuração durante execução. Mesmas limitações de disco e links descritas acima.

## Revisão 07.8 — Erros de alteração de sessão

Falha ao ativar/desativar a sessão é distinta de falha ao gravar posição. A interface mantém a última escolha confirmada, pausa os checkpoints periódicos e o botão de nova tentativa repete a escolha solicitada, mesmo se o checkbox ainda estiver desmarcado. A confirmação deve ser aguardada; falha de transporte pode deixar o estado em disco desconhecido. O fechamento nativo continua usando a política em disco, portanto uma desativação não confirmada não garante que caminhos foram removidos. A limpeza do histórico e da sessão é independente; para remover ambos, confirmar as duas operações.
