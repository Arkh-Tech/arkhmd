# ArkhMD — Manual do usuário

Versão 0.1.0 · Arkh-Tech · Edição de desenvolvimento (09.4)

[English (no repositório)](USER-GUIDE.en.md)

O ArkhMD é um leitor desktop de arquivos Markdown. Ele apresenta documentos formatados, com sumário, pesquisa, temas e realce de código, sem modificar os arquivos originais. Não exige conta nem servidor. A interface atual está em português brasileiro.

> [!NOTE]
> O aplicativo ainda não possui release público homologado. Este manual descreve as funcionalidades implementadas; os testes integrais no Linux e a homologação no Windows e macOS continuam pendentes. Não há instalador oficial nesta etapa.

## Primeiros passos

1. Inicie o ArkhMD a partir de uma compilação local preparada pelo responsável pelo projeto.
2. Na tela de boas-vindas, clique em **Abrir** ou pressione `Ctrl+O` (`Cmd+O` no macOS).
3. Escolha um arquivo `.md` ou `.markdown` em UTF-8, de até 2 MiB. Também é possível arrastar um arquivo por vez para a janela.
4. Se houver imagens, leia os diálogos de autorização. Você pode negar o acesso e continuar a leitura textual.
5. Use **Documentos** para navegar pelo sumário e **Pesquisar** para localizar texto.

Para experimentar os recursos, abra este próprio arquivo (`docs/USER-GUIDE.pt-BR.md`) no seletor. O link para a versão inglesa acima funciona em leitores de repositório; no ArkhMD, abra o outro arquivo manualmente, pois links relativos para outros documentos não são navegáveis.

Em uma compilação Linux já preparada, o registro de desenvolvimento pode permitir abrir um arquivo pelo gerenciador de arquivos. Não muda automaticamente o leitor padrão. O suporte nativo a abertura por argumento e instância única existe, mas a integração dos futuros instaladores ainda não foi homologada.

## Conhecendo a interface

| Região | O que faz |
|---|---|
| Barra superior | Alterna Documentos, abre arquivos, pesquisa e acessa Configurações ou Sobre. |
| Painel Documentos | Lista documentos abertos e seus sumários expansíveis. |
| Cabeçalho de leitura | Identifica o documento, indica Somente leitura e oferece recarga quando aplicável. |
| Área de leitura | Apresenta Markdown formatado, tabelas, código e imagens autorizadas. |
| Barra inferior | Ajusta o tamanho do texto e alterna os quatro temas. |

Em janelas estreitas, o painel pode ser recolhido para liberar a área de leitura. Use o botão **Documentos** para mostrá-lo novamente.

## Documentos e sumário

Abra arquivos sucessivamente para manter vários documentos disponíveis. Clique no nome no painel para selecionar um documento; clicar no nome já ativo alterna seu sumário. A seta ao lado do nome expande ou recolhe seu sumário; clique em um título para navegar até a seção correspondente. O sumário pode destacar a seção atual durante a leitura.

O menu de três pontos de cada documento contém **Fechar documento**. Fechar apenas remove o documento da sessão; não exclui o arquivo do disco. Ao fechar o último, a tela de boas-vindas retorna.

Abrir novamente um caminho já aberto seleciona o documento existente, em vez de duplicá-lo ou reler o arquivo. Use o botão de recarga do cabeçalho para buscar alterações. Ao alternar documentos, a posição de leitura e a pesquisa são recuperadas aproximadamente durante a sessão; zoom e tema são globais.

Há um limite de 64 documentos e 64 MiB de conteúdo lógico agregado em memória. Esses limites não correspondem ao consumo total de RAM. Se uma abertura for recusada por excesso de capacidade, feche documentos e tente novamente.

## Pesquisa e cópia

Clique em **Pesquisar** ou use `Ctrl+F` / `Cmd+F` para abrir ou fechar a pesquisa. Digite um termo para realçar ocorrências no documento ativo. Use as setas, Enter ou Shift+Enter no campo para navegar; Esc ou o botão de fechar encerra a pesquisa.

A busca é literal, não diferencia maiúsculas e minúsculas, mas distingue acentos. Não oferece expressões regulares nem pesquisa em arquivos fechados. Pode encontrar texto formatado em uma mesma linha lógica e abrir seções recolhidas ao navegar. Não atravessa blocos ou quebras explícitas. O resultado é limitado a 1000 ocorrências, com indicação de truncamento quando aplicável.

Selecione texto e copie pelo atalho habitual do sistema. Nos blocos de código, o botão **Copiar** copia o texto renderizado, sem os rótulos ou marcas de pesquisa. Aguarde a confirmação; se falhar, use seleção manual. Copiar código não o executa.

## Aparência e tamanho do texto

Escolha o tema na barra inferior ou em **Configurações > Aparência**.

| Tema | Estilo |
|---|---|
| Arkh Dark | Escuro com acento verde (padrão). |
| Arkh Light | Claro com acento verde. |
| Charm Dark | Escuro com acento rosado. |
| Charm Light | Claro com acento rosado. |

Os botões `−` e `+` na barra inferior ajustam a escala de texto de 80% a 160%, em passos de 10%. Clique no percentual para restaurar 100%, ou acesse **Configurações > Leitura**. A escala afeta o conteúdo, não o tamanho da janela inteira. A posição de leitura pode mudar um pouco com a reorganização do texto.

Tema e zoom são aplicados imediatamente e salvos localmente. Aguarde a indicação de sucesso antes de sair. Se houver erro, use **Tentar novamente** quando disponível.

## Atalhos de teclado

| Ação | Linux / Windows | macOS |
|---|---|---|
| Abrir arquivo | `Ctrl+O` | `Cmd+O` |
| Alternar pesquisa | `Ctrl+F` | `Cmd+F` |
| Próximo resultado (campo de busca) | `Enter` | `Enter` |
| Resultado anterior (campo de busca) | `Shift+Enter` | `Shift+Enter` |
| Fechar pesquisa ou modal | `Esc` | `Esc` |
| Aumentar texto | `Ctrl+=` ou `Ctrl++` | `Cmd+=` ou `Cmd++` |
| Reduzir texto | `Ctrl+-` | `Cmd+-` |
| Restaurar 100% | `Ctrl+0` | `Cmd+0` |
| Copiar seleção | `Ctrl+C` | `Cmd+C` |

O menu **Arquivo**, **Editar** e **Exibir** oferece comandos nativos de abertura, pesquisa e zoom. Variações de teclado numérico foram declaradas para o zoom; o funcionamento depende do teclado, foco e plataforma. Se um atalho falhar, use os botões equivalentes. As combinações Windows/macOS são previstas, não homologadas integralmente.

## Histórico, recarga e sessão

Abra **Configurações > Documentos**. As três opções são independentes.

| Opção | Padrão | Comportamento |
|---|---|---|
| Manter documentos recentes | Ativado | Guarda até 20 caminhos de aberturas bem-sucedidas. |
| Recarregar automaticamente | Desativado | Tenta atualizar texto do documento ativo quando detecta mudança externa. |
| Restaurar documentos ao iniciar | Desativado | Guarda caminhos, ordem, documento ativo e posição aproximada. |

### Documentos recentes

Na tela de boas-vindas, clique no nome de um documento recente para reabri-lo. Use o botão de remoção da entrada ou **Limpar histórico** para retirar referências. Desativar a opção de histórico limpa a lista salva. Nenhuma dessas ações apaga os arquivos originais.

### Alterações externas

O leitor verifica os metadados do documento ativo aproximadamente a cada três segundos enquanto disponível. A detecção não é instantânea nem garantida para toda alteração. Use **Recarregar** no aviso ou o botão de recarga no cabeçalho. **Ignorar** dispensa o aviso atual até mudança de estado, troca de documento ou recarga. Uma leitura que falhar preserva o conteúdo anterior.

A recarga manual repete as autorizações de imagens. A recarga automática é opcional, não pede consentimento nem busca recursos: se o novo Markdown contiver imagens ou HTML incorporado, a atualização deve ser manual. A pesquisa e a posição são preservadas aproximadamente; detalhes expansíveis retornam ao estado definido pelo arquivo.

### Restaurar uma sessão

Ative **Restaurar documentos ao iniciar**, aguarde a confirmação e feche normalmente. Na próxima abertura sem argumento, o ArkhMD tenta restaurar os arquivos disponíveis, a ordem, o documento ativo e a posição aproximada. Abrir diretamente um arquivo com o aplicativo fechado tem precedência sobre a sessão salva.

Arquivos removidos ou inválidos podem ser omitidos com aviso. Imagens ficam bloqueadas até recarga manual com nova autorização. Termos de pesquisa e autorizações não são persistidos. Desativar a opção limpa a sessão salva, não o histórico. Aguarde a mensagem de sucesso; se a alteração falhar, use **Tentar salvar a sessão novamente**. Uma falha de gravação não garante que os caminhos tenham sido removidos.

## Segurança, privacidade e imagens

A leitura de Markdown ocorre localmente. Não há telemetria ou conta. O conteúdo é sanitizado e apresentado sem execução de scripts do documento. Isso reduz riscos, mas não torna todo documento ou link confiável.

| Recurso | Política |
|---|---|
| Âncora interna | Navega dentro do documento. |
| Link HTTP/HTTPS | Pede confirmação antes de abrir o navegador padrão. |
| Imagem local | Exige autorização para a pasta do documento e subpastas; apenas referências relativas válidas. |
| Imagem remota | Exige confirmação separada; somente HTTPS com domínio e porta padrão, sob limites e filtros de rede. |
| SVG, imagens animadas, scripts, formulários ativos | Bloqueados. |

Imagens PNG, JPEG, GIF e WebP estáticas são aceitas sob limites e verificações; certos arquivos válidos podem ser recusados. A autorização local não autoriza rede, e a remota não autoriza leitura de outros arquivos. Cancelar não impede a leitura textual. Autorizações não são gravadas. Imagens negadas ou indisponíveis podem ficar ausentes.

> [!IMPORTANT]
> Ao permitir imagens remotas, os servidores podem receber seu endereço IP e o caminho solicitado. Ao confirmar um link, você sai do ambiente de leitura para o navegador. Só autorize recursos de origem confiável. O ArkhMD não garante a segurança do destino.

As preferências e, quando habilitados, histórico e sessão são armazenados no diretório de configuração local. Para remover as listas persistidas pela interface, desative histórico e restauração de sessão separadamente e confirme o sucesso de ambos. Isso não é apagamento forense de cópias ou backups.

## Compatibilidade Markdown

O ArkhMD suporta títulos, parágrafos, ênfase, citações, listas numeradas e não numeradas, listas de tarefas estáticas, tabelas, links internos, texto riscado, código inline, blocos de código e os cinco alertas estilo GitHub (NOTE, TIP, IMPORTANT, WARNING, CAUTION). HTML selecionado, como detalhes expansíveis e tabelas, é permitido após sanitização. CSS arbitrário, JavaScript, SVG e MathML não são executados ou apresentados como conteúdo ativo.

Mermaid, fórmulas matemáticas renderizadas, impressão e exportação PDF não são recursos implementados. Wikilinks e navegação entre arquivos via links relativos não são oferecidos. A aparência pode diferir de outros renderizadores. O realce depende da linguagem declarada e dos limites internos; blocos desconhecidos ou grandes podem aparecer sem cores.

### Demonstração de leitura

**Negrito**, *itálico*, ~~riscado~~ e `código inline`.

- [x] Tarefa concluída (somente leitura).
- [ ] Tarefa pendente (somente leitura).

> [!TIP]
> Pesquise a palavra demonstração para experimentar os realces. Use o sumário para voltar aos [primeiros passos](#primeiros-passos).

```rust
fn main() {
    println!("Olá, ArkhMD!");
}
```

<details>
<summary>Expandir exemplo</summary>
<p>Este conteúdo pode ser expandido e recolhido durante a leitura.</p>
</details>

## Limites e solução de problemas

| Problema | O que verificar |
|---|---|
| Arquivo não abre | Extensão .md/.markdown, UTF-8, arquivo regular (não link simbólico), acesso de leitura e até 2 MiB. |
| Documento muito complexo | A saída formatada tem teto de 16 MiB. Divida o documento em partes menores fora do ArkhMD. |
| Muitas aberturas | Feche documentos e tente novamente. Abra somente um arquivo por vez. |
| Imagens ausentes | Confira autorização, referências, formato e limites. Recarregue manualmente se necessário. |
| Imagens grandes | Até 2 MiB e 8192 pixels por lado, máximo de 16 milhões de pixels por imagem; limites agregados também se aplicam. |
| Pesquisa não encontra texto | Confira acentos, documento ativo, limites e texto realmente renderizado. |
| Cópia não funciona | Aguarde retorno do botão, tente seleção manual e verifique o foco. |
| Preferência não salva | Leia o aviso e tente novamente; não edite arquivos de configuração enquanto o aplicativo estiver aberto. |

### Tela branca ou falhas gráficas no Linux

Em **Configurações > Desempenho**, a opção **Padrão do sistema** remove os dois contornos gráficos do WebKitGTK quando explicitamente salva. Se necessário, teste **Compatibilidade DMA-BUF** ou **Compatibilidade avançada** (desativa a composição acelerada). Clique em **Salvar perfil gráfico**, aguarde confirmação e feche completamente o aplicativo antes de reabri-lo. A escolha não altera o driver nem o sistema inteiro.

Se a janela estiver inutilizável e você possuir a compilação local, feche todas as instâncias, acesse a raiz do projeto e execute:

```sh
ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd
```

Esse contorno temporário não altera a preferência salva. Se funcionar, salve o perfil pela interface e reinicie sem a variável. Caso falhe, teste `compositing` no mesmo comando em uma nova execução ou retorne ao modo `system`. Não use sudo nem altere drivers apenas por causa desse sintoma. A causa raiz das falhas gráficas ainda não foi estabelecida. Os controles de perfil gráfico são exclusivos do Linux.

### Ajuda e informações

Abra **Sobre o ArkhMD** pelo botão de informações na barra superior para conferir a versão e a identificação da Arkh-Tech. Para relatar problemas nesta fase de desenvolvimento, informe ao responsável a versão do aplicativo, sistema, ambiente gráfico, comportamento esperado e passos para reproduzir. Evite compartilhar documentos particulares ou caminhos sensíveis; prefira exemplos sintéticos.

Documentação complementar no repositório: [preferências](SETTINGS.md), [compatibilidade gráfica](LINUX-GRAPHICS.md), [segurança](SECURITY.md) e [homologação](QUALIFICATION.md). Para lê-las no ArkhMD, abra os arquivos individualmente. A licença principal está em `LICENSE` na raiz do projeto.
