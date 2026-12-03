# Associação de arquivos — Etapa 04.3.2c

## Escopo atual

O leitor aceita `.md` e `.markdown` em Rust, independentemente da caixa da extensão. `src-tauri/tauri.conf.json` declara os dois sufixos para futuros pacotes e o MIME `text/markdown` (RFC 7763). O nome `ArkhMD.Markdown` distingue a associação de outros leitores. No macOS, `Viewer` e `Alternate` identificam um visualizador secundário; são referenciados os UTIs Markdown existentes `net.daringfireball.markdown` e `public.markdown`, sem exportar tipo próprio. A correspondência de UTIs depende do Launch Services e pode abranger outros sufixos; o leitor continua rejeitando extensões não suportadas.

O bundle está desativado. Nenhum registro ou instalador é executado por esta configuração. O `register-linux.py` e o alias opcional `arkhmd.desktop` continuam funcionando como antes. Não executar comandos para mudar aplicativos padrão nem alterar o registro local para testar este incremento. A declaração de associação não altera consentimentos, limites, permissões ou a regra de um documento por solicitação.

## Homologação de pacotes — etapa 10, somente após autorização

Usar máquinas de teste ou VMs descartáveis com outro editor Markdown já configurado como padrão. Anotar plataforma, versão da CLI Tauri e tipo de pacote; testar instalação, atualização e remoção. Se alguma associação substituir indevidamente a preferência existente, não publicar esse pacote antes de corrigir o empacotamento. A configuração comum não garante por si só que o instalador preserve o padrão.

| Plataforma | Inspeção do artefato | Testes nativos |
| --- | --- | --- |
| Linux (DEB/RPM/AppImage e integração AUR quando aplicável) | `.desktop` com `MimeType=text/markdown;`, `Exec` que encaminhe um único caminho local (`%f`), ícone válido e identificador coerente com a janela. Verificar a entrada gerada por cada empacotador; não presumir que os templates padrão atendam à regra de um arquivo. | `desktop-file-validate`, `xdg-mime query default text/markdown` antes/depois, Dolphin > Abrir com, KDE/Wayland (ícone/agrupamento). Não distribuir o alias local de desenvolvimento indiscriminadamente; resolver conflitos com a identidade do pacote. |
| Windows (NSIS/MSI, se selecionados na etapa 10) | Inspecionar as associações das duas extensões, ProgID próprio, ícone e comando de abertura com executável e argumento de arquivo corretamente citados. Revisar ações de instalação, atualização e desinstalação, inclusive a propriedade das associações existentes. | Explorer > Abrir com, Aplicativos padrão, instalação em caminho com espaços, abrir documento com app fechado e aberto. Confirmar que a preferência anterior não é substituída sem consentimento e que a remoção não afeta outros leitores. |
| macOS (.app/DMG) | `plutil -p /caminho/ArkhMD.app/Contents/Info.plist`: conferir `CFBundleDocumentTypes`, `CFBundleTypeRole=Viewer`, `LSHandlerRank=Alternate`, extensões e `LSItemContentTypes`. Não exportar tipo Markdown próprio. | Finder > Abrir com e Obter Informações, `mdls -name kMDItemContentType arquivo.md`, `open -a /caminho/ArkhMD.app arquivo.md`, testar com outro leitor padrão. Confirmar encaminhamento via Launch Services a frio e com a janela aberta. |

Em todos os alvos: abrir arquivos `.md` e `.markdown` com espaços e acentos, reabrir na mesma janela, testar erro de extensão, arquivo inexistente, autorização de imagens e preservação do documento atual. Testar seleção múltipla: não ampliar o contrato de uma solicitação/um documento; documentar como cada launcher divide pedidos. Verificar que a desinstalação limpa apenas registros do próprio pacote. Testes estáticos nesta etapa não validam geração de instalador, registro real ou comportamento de foco.

## Referências verificadas

- Tauri 2.13.0, configuração versionada: https://github.com/tauri-apps/tauri/blob/tauri-v2.13.0/crates/tauri-utils/src/config.rs
- Configuração `FileAssociation`: https://v2.tauri.app/reference/config/#fileassociation
- MIME e extensões Markdown: https://www.rfc-editor.org/rfc/rfc7763.html
- Desktop Entry: https://specifications.freedesktop.org/desktop-entry/latest-single/
