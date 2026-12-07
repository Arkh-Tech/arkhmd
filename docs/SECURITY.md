# ArkhMD — revisão de segurança 08.5 / V53

Escopo: revisão estática da exportação V52, HTML/CSS, navegação, IPC e fronteira leitor/pai. Não é pentest, certificação, auditoria de dependências ou homologação de WebKitGTK. Arquivos/imagens e ameaças de filesystem/rede ficam para 08.6; entradas extremas e testes prolongados para 08.7; auditoria de licenças/dependências para 09.

## Correções

- Retirar `render_document(name, markdown)` do handler, manifesto, capability, arquivo TOML gerado e wrapper TS. O fluxo nativo de abertura já não o utilizava. O helper pathless permanece somente para testes/benchmark (`cfg(test)`); boas-vindas e renderização nativa não dependem desse comando. Superfície declarada: 25 → 24 comandos. Não é evidência de exploração anterior.
- `safe_style` conserva somente a última declaração válida de cada uma das cinco propriedades permitidas, na ordem de sua primeira ocorrência válida. Valores inválidos posteriores não anulam valores válidos. A apresentação do pai confiável já aplicava essa regra. O vetor deixa de crescer com repetições, mas parsing e entrada ainda têm custo proporcional; não é limite geral de CPU ou memória. Não ampliar classes, tags, esquemas ou CSP.
- Testes estáticos com conjunto explícito de comandos, manifesto, handler e permissões geradas, política principal e fronteira do iframe. Fixture e dois testes Rust novos para política CSS e sanitização combinada. Esses testes não simulam ACL efetiva do runtime nem comprovam ausência de XSS.

## Inventário dos comandos remanescentes (24)

| Grupo | Comandos | Fronteira revisada |
|---|---|---|
| Inicialização e abertura | `render_example`, `open_document_dialog` | Sem caminho do frontend; startup consome pedido nativo; seletor explícito |
| Links | `open_external_link` | URL HTTP(S) textual validada novamente e confirmação nativa; não prova gesto físico ou pertencimento ao documento |
| Pesquisa | `search_document` | Texto e consulta limitados após desserialização; worker serializado, sem filesystem/rede |
| Sessão | `list_documents`, `select_document`, `close_document` | IDs opacos e guarda de mutações; snapshots limitados pelo orçamento lógico; seleção e apresentação não são transação única |
| Preferências | `get_settings`, `save_settings`, `get_graphics`, `save_graphics` | IDs de tema/perfil e zoom finitos; diretório controlado pelo Rust, não pelo frontend |
| Recentes | `get_recent`, `open_recent`, `remove_recent`, `clear_recent`, `set_recent_enabled` | IDs e bool; reabertura resolve caminho no Rust; caminhos exibidos como texto, não argumentos |
| Alterações | `check_document_change`, `reload_document`, `get_auto_reload`, `set_auto_reload`, `auto_reload_document` | ID ativo e bool; recarga manual repete consentimento; recarga automática sem escopo de recursos |
| Restauração | `get_session_restore`, `set_session_restore`, `checkpoint_session` | IDs e progressos validados contra sessão; política de persistência no Rust |

A capability `main` é a única configurada, sem `remote`, sem permissões de plugins/core genéricas. `withGlobalTauri=false` reduz conveniência de acesso, não constitui isolamento sozinho. Os plugins nativos existentes e seus caminhos de execução não foram alterados. A análise é do conjunto declarado no repositório, não dos comandos efetivamente acessíveis de todas as origens no runtime. A remoção do TOML legado faz parte do patch; conferir que a geração Tauri não o recria.

## Fronteiras revisadas

- Pulldown-cmark → Ammonia com allowlist; CSS finito normalizado em Rust e convertido em classes pelo pai. IDs e href internos recebem prefixo próprio; catálogo externo é produzido com tags fixas, IDs numéricos e URLs escapadas como texto. Não confundir classes visuais inertes com avisos confiáveis.
- O pai cria iframe `viewer.html` com `sandbox=allow-same-origin`, `referrerpolicy=no-referrer`; sem scripts, forms, popups ou navegação do topo. O HTML sanitizado é interpretado em template no documento filho, não na janela privilegiada. CSP do leitor proíbe scripts, conexões, frames, objetos, base e forms; estilo local, raster data autorizado. CSP do pai permanece idêntica, inclusive transporte IPC. Não acrescentar `allow-scripts` ao sandbox. A origem compartilhada é necessária para apresentação DOM; uma falha de isolamento seria relevante.
- Hook `navigation::allowed` restringe caminhos a `/`, `/index.html` e `/viewer.html` na origem incorporada ou dev configurada; não é uma prova independente de bloqueio de cada frame, popup ou navegação em todos os runtimes. Destinos externos passam pelo Opener Rust após confirmação, não por href externo no leitor. A observação de fragmento não garante gesto físico; diálogo permanece obrigatório.
- `eval` nativo: menus emitem eventos constantes; abertura entrega `changed:true` ou erro escapado por `js_string`; não inserir dados de documento em código executável. Nomes, sumário, caminhos de recentes e feedback são apresentados como texto. Nenhum novo eval.
- Limites de entrada/saída são aplicados na lógica Rust, não constituem limites de transporte IPC ou tempo de execução rígido. O sanitizador continua recebendo HTML intermediário antes de verificar o limite final de 16 MiB. Não alterar os orçamentos nesta revisão.

## Homologação local

1. `bash scripts/validate.sh --fix-format --no-run`; conferir que Cargo.lock e package-lock.json não mudaram. Os testes novos são `renderer::security::tests::repeated_style_properties_have_bounded_output_and_last_safe_value` e `renderer::security::security_review_tests::review_fixture_keeps_only_inert_markup_and_scoped_destinations`. Não executar somente o benchmark ignorado como substituto da suíte normal.
2. Compilar release (`npm run desktop:build`), fechar instâncias e abrir `src-tauri/examples/security-review.md` pelo seletor nativo. O documento é sintético e usa `example.invalid`; não autorizar nenhuma abertura externa. Deve preservar texto, details, cor final verde, alinhamento, âncoras e código literal; não criar scripts/frames/forms ou classes de controles oriundas do conteúdo.
3. Ativar o destino de teste HTTP(S): deve solicitar confirmação nativa; cancelar, sem abrir navegador. O link JavaScript não deve executar ação; o fragmento que imita ID reservado não deve solicitar abertura externa. Verificar nenhuma navegação da janela privilegiada. Repetir com teclado e quatro temas.
4. Testar Ctrl+O, Dolphin, drop, histórico, recarga e restauração; abertura nativa e consentimentos de imagens continuam iguais. Confirmar pesquisa, sumário, cópia e zoom. Conferir ausência de inspetor e de mensagens inesperadas.
5. Na auditoria nativa controlada (não habilitar devtools ou permissões adicionais no produto), verificar bloqueio efetivo de scripts e recursos, navegação do topo/popup, invocação IPC de origem não autorizada, ausência do comando legado e rejeição de IDs inválidos. Testes estáticos não comprovam esses comportamentos. Não executar payloads em documentos pessoais nem autorizar rede para testar bloqueio; registrar ambiente e resultados. Windows/macOS pendentes.

## Pendências e escopo

Os 24 comandos ainda representam capacidade da janela confiável; não são uma sandbox contra código privilegiado comprometido. Nenhuma auditoria de vulnerabilidades transitivas foi executada. A proteção de imagens, DNS, caminhos, symlinks, corridas locais, decodificadores e arquivos de configuração exige revisão 08.6. A segurança da renderização em entradas patológicas e o custo do parser/regex dependem da 08.7. Não declarar proteção absoluta ou produto pronto para distribuição a partir desta revisão.


## Etapa 08.6 — Arquivos e recursos (V54)

A captura do responsável mostra a fixture 08.5 com estilos inertes, código literal e cancelamento do link externo. Isso não comprova ausência de XSS. Nova base real V53 de 172 arquivos.

### Revisão e mudanças

- `file_guard` compara tipo e metadados do caminho antes de abrir, do handle aberto e do caminho após abrir. Em Unix, compara também dispositivo, inode e ctime; Windows rejeita reparse points detectáveis. Utilizado por leitura Markdown, imagens e configurações, e a regra de tipo também no monitoramento. Não é garantia de identidade Windows por inode nem proteção contra corrida adversarial. Em especial, `File::open` pode bloquear se houver substituição concorrente por FIFO; não há openat/O_NOFOLLOW/O_NONBLOCK, isolamento de montagens ou garantia contra ancestral trocado. Nenhuma alteração nos esquemas ou na gravação por temporário e rename.
- Imagens locais: revalidar raiz e contenção canônicas, rejeitar symlinks/reparse points dos componentes relativos e múltiplos hardlinks Unix antes/depois da abertura. Hardlinks Windows, montagens e corridas continuam limitações. O consentimento continua autorizando a pasta canônica e subpastas, não todos os arquivos vizinhos sem referência. Não ler conteúdo antes do consentimento. Contabilizar bytes parciais mesmo em falha de leitura. Limites existentes preservados.
- PNG: percorrer chunks completos, exigir IDAT não vazio e IEND final, recusar acTL/fcTL/fdAT. GIF: percorrer blocos e tabelas, exigir uma imagem dentro da tela lógica, recusar plain text e imagens adicionais. WebP: percorrer chunks RIFF incluindo padding; rejeitar ANIM/ANMF e flag animada, exigir um frame e canvas coerente. JPEG mantém prefilter anterior. Formatos estáticos incomuns podem ser recusados; animações não são mais aceitas em PNG/GIF e continuam proibidas em WebP. Sem validação de CRC, descompressão integral, tamanho de metadados descomprimidos, perfil de cor ou segurança do decoder. Referências: [PNG](https://www.w3.org/TR/png/), [GIF89a](https://giflib.sourceforge.net/gifstandard/GIF89a.html), [WebP](https://developers.google.com/speed/webp/docs/riff_container).
- Remoto: bloquear também home.arpa exato; exigir porta 443 em cada resposta DNS e um único Content-Type, no máximo um Content-Encoding identity. Preservar HTTPS, pin de IPv4, rejeição de IPs especiais, ausência de proxy/redirect e comparação de endereço remoto. Não garante ausência de SSRF em rede roteada de modo não convencional; não executamos teste real de DNS, TLS ou redirecionamento nesta entrega. Nenhum acesso HTTP antes do consentimento; a recarga automática e a sessão restaurada continuam sem recursos.

### Homologação 08.6

1. Rodar `bash scripts/validate.sh --fix-format --no-run` e `npm run desktop:build`. Conferir lockfiles e capability inalterados. Os quatro novos testes Rust cobrem mudança de arquivo, recusa de animação/truncamento, dimensão inconsistente e fixture offline. Os testes existentes de links e DNS foram ampliados.
2. Abrir `src-tauri/examples/resources-review.md`. Negar autorização local: nenhum raster deve aparecer. Recarregar manualmente e autorizar apenas a pasta examples: cinco imagens estáticas devem aparecer; as três animadas devem ser recusadas. Nenhum diálogo remoto deve aparecer; não conceder rede se aparecer. Texto e alt devem continuar disponíveis conforme o leitor.
3. Em pasta temporária com cópias sintéticas, testar link simbólico de arquivo/pasta e hardlink Unix, caminhos com espaços/acentos, configuração inválida ou symlink, documento removido e recarga manual. Não usar arquivos pessoais nem trocar caminhos durante leitura de produção. Repetir abertura, recarga, histórico, restauração e quatro temas. Testar também as fixtures originais `local-images-check.md` e `remote-images-check.md` (remota somente em ambiente controlado, com consentimento).
4. Auditoria de rede separada: com infraestrutura controlada, conferir ausência de DNS/HTTP antes de consentimento, rejeição de respostas DNS privadas/mistas, portas não autorizadas, redirects, TLS inválido, MIME/encoding múltiplos, timeout e excesso de bytes. Não alterar a política para permitir testes em rede privada. Registrar o que realmente foi testado. Windows/macOS e decodificadores continuam pendentes.

TypeScript 5.8.3, 108 testes Node e 16 Python passaram; Pillow confirmou as três fixtures animadas de dois quadros. Não houve compilação Rust, teste de renderização nativa, DNS ou HTTP neste ambiente. A revisão não constitui pentest ou certificação. Próxima 08.7: entradas extremas, limites e ciclos de uso prolongado.

## Etapa 08.8 — Revisão consolidada (V56)

A suíte stress Rust release V55 do responsável passou nos cinco testes explícitos. A revisão estática V56 conferiu a correspondência entre os 24 comandos declarados, handlers e permissões, CSP principal e do leitor, sandbox sem scripts e limites existentes; os testes Node passaram. Nenhuma mudança de runtime, permissões, dependências ou política de recursos. O teto de HTML não foi saturado, nem foram executados novos testes de DNS/HTTP, corridas de arquivos ou decodificação integral. Permanecem os riscos e restrições da seção 08.6, incluindo bloqueio de animações e hardlinks Unix, e a necessidade de auditoria das dependências e homologação efetiva do runtime. Consultar `docs/QUALIFICATION.md` para evidências, critérios e pendências. Não declarar ausência de vulnerabilidades ou certificação.
