# Compatibilidade gráfica Linux — 05.3c.1 e 07.4

No Arch Linux/KDE/Wayland com AMDGPU, o responsável relatou área de leitura vazia em trocas de documento após o build release 05.3c. Os dois testes manuais, isoladamente, resolveram o sintoma; o primeiro pareceu mais fluido. Não há reprodução nativa nesta entrega, diagnóstico definitivo ou medição de desempenho. Referência: [Tauri — Linux Graphics Issues](https://tauri.app/develop/debug/linux-graphics/).

| Perfil | Ambiente do processo lançado |
| --- | --- |
| `system` | Herdado, sem overrides (padrão) |
| `dmabuf` | `WEBKIT_DISABLE_DMABUF_RENDERER=1`; remove `WEBKIT_DISABLE_COMPOSITING_MODE` |
| `compositing` | `WEBKIT_DISABLE_COMPOSITING_MODE=1`; remove `WEBKIT_DISABLE_DMABUF_RENDERER` |

Não há detecção automática nem alteração de drivers, sessão gráfica, SO, WebView, CSP ou sandbox. Os modos de compatibilidade são alternativas, não cumulativos. As variáveis afetam apenas o processo iniciado e seus descendentes. A configuração visual foi integrada na 07.4; instalação oficial fica para 10.

## Preferência pela interface (07.4)

Configurações > Desempenho mostra a classificação do ambiente atual (não é detecção de driver ou garantia de aceleração) e o perfil salvo. Escolha o modo, clique em Salvar perfil gráfico e aguarde confirmação antes de fechar. Nenhuma gravação automática ao carregar. `graphics.conf` é separado de `settings.conf` e fica no diretório do identificador do aplicativo. Ausência ou erro de leitura preserva o ambiente herdado, sem sobrescrever arquivo inválido.

Precedência: `ARKHMD_GRAPHICS_OVERRIDE` válido > `graphics.conf` válido > ambiente do launcher (inclusive scripts e registros antigos). A opção `system` **explicitamente salva** remove as duas variáveis do WebKitGTK, ao contrário do modo `system` histórico dos scripts, que apenas herda o ambiente. Os scripts e alias KDE não são reescritos. O Rust só reexecuta o próprio binário antes de Tauri quando necessário, preservando argumentos e diretório; limita a uma reexecução. Se não conseguir, mantém o ambiente anterior e registra categoria de erro. Sem alteração global ou shell.

Em caso de tela vazia, feche completamente a instância anterior e execute o release a partir da raiz:

```sh
ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd
```

Ou, para debug local:

```sh
ARKHMD_GRAPHICS_OVERRIDE=dmabuf npm run dev:local
```

O override temporário não sobrescreve a preferência. Salve DMA-BUF pela interface se desejar mantê-lo e reinicie sem o override. Não é necessário alterar o registro do KDE para trocar perfil pela UI. Os comandos históricos seguintes continuam disponíveis para definir o ambiente herdado (não sobrepõem um perfil salvo).

## Execução direta

Fechar completamente a instância anterior (inclusive debug) antes de trocar perfil: uma segunda execução pode apenas encaminhar o arquivo à instância anterior.

```sh
python3 scripts/linux_graphics.py --graphics-mode dmabuf
python3 scripts/linux_graphics.py --graphics-mode compositing -- "README.pt-BR.md"
python3 scripts/linux_graphics.py --graphics-mode system
```

Cada comando deve ser executado separadamente, fechando o aplicativo entre eles. O script usa o release já compilado por padrão; `--binary` permite indicar outro executável local. Não compila nem altera variáveis do terminal. Para debug incorporado, pode-se executar `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run dev:local` (em terminal sem a outra variável definida). A execução direta do binário sem wrapper não aplica o modo gravado no registro.

## Menu KDE e Dolphin

```sh
python3 scripts/register-linux.py --wayland-compat --graphics-mode dmabuf --update-graphics-mode
kbuildsycoca6
```

A entrada principal e o alias oculto recebem o mesmo prefixo `env`, preservando `%f`, caminhos, ícone e MIME. `--update-graphics-mode` é autorização explícita para trocar o perfil somente em entradas reconhecidas byte a byte, com mesmos caminhos de executável e ícone. Se houver personalização ou conflito, o script recusa; não remova arquivos arbitrariamente. Faça uma revisão manual. O cache KDE é atualizado pelo usuário; não muda leitor padrão. Não é necessário recompilar o binário para este hotfix, desde que a versão anterior já esteja compilada. Se 05.4 ainda não foi compilada, seu build continua necessário para usar a cópia de código.

Para voltar ao modo padrão, fechar ArkhMD e executar:

```sh
python3 scripts/register-linux.py --wayland-compat --graphics-mode system --update-graphics-mode
kbuildsycoca6
```

Isso retira os overrides adicionados pelo script; não apaga o alias nem muda variáveis que já existam no ambiente do usuário.

## Homologação

- Repetir pelo menos cinco ciclos de abertura/fechamento por perfil; alternar documentos longos, restaurar posições, usar pesquisa, zoom e cópia (se 05.4 instalada).
- Conferir menu, Dolphin, instância única, caminhos com espaços/acentos, ícone na decoração e barra de tarefas. Confirmar ausência de duplicatas e leitor padrão inalterado.
- Conferir as linhas Exec dos dois registros; verificar se o processo novo usa o perfil desejado, sem reaproveitar a instância anterior.
- Comparar comportamento e registrar versão de WebKitGTK, Mesa, compositor, sessão e build. Se o modo escolhido falhar, testar o alternativo ou restaurar `system`. Se ambos falharem, investigar o ciclo de renderização; não impor opções a todos os usuários.
- Testes automatizados isolados: `python3 -m unittest discover -s tests -p 'test_linux_registration.py'`. Testes de processo substituto não simulam o driver ou a WebView. `desktop-file-validate` será chamado quando estiver disponível. Não anunciar homologação de outros ambientes.
