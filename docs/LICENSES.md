# Etapa 09.2 — Licenças, atribuições e evidências

## Escopo e estado

O ArkhMD 0.1.0 mantém Apache-2.0 para seu código próprio. O LICENSE existente
foi comparado byte a byte com o texto Apache-2.0 instalado no ambiente de revisão.
NOTICE preserva o titular Arkh-Tech e aponta para o índice preliminar
[THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md). Não substitui os textos de
terceiros. Referência: [Apache-2.0, seção 4](https://apache.org/licenses/LICENSE-2.0.html).
As obrigações dependem dos termos de cada componente, da opção escolhida quando
há alternativa e do que é efetivamente redistribuído. Não é parecer jurídico.

O lock V58 contém 494 registros Rust externos e dois npm externos. A revisão
inclui ferramentas de build e componentes multiplataforma como candidatos, não
como afirmação de inclusão no binário. Não há fontes de crates nem node_modules
na exportação. O responsável forneceu a coleta real em ZIP separado, revisada
na seção abaixo. O índice distingue fontes públicas da evidência local.

## Coleta local (Python 3.11+, Cargo e dependências instaladas)

Execute na raiz. Se o cache Cargo e npm já estiver completo, não há necessidade
de recompilar ou instalar nada:

```bash
license_dir=$(mktemp -d)
npm run licenses:collect -- "$license_dir/evidence"
```

O script chama `cargo metadata --manifest-path src-tauri/Cargo.toml
--format-version 1 --locked --offline --features custom-protocol`, sem filtro de
plataforma. Confere identidade nome/versão/origem com o inventário do lock;
registra entradas não retornadas. Consulta os manifestos npm instalados e confere
nome, versão e licença com o package-lock. Não executa build scripts nem atualiza
os locks. Referência: [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).

Caso falte cache e o responsável autorize o acesso aos registros, executar
explicitamente `cargo fetch --manifest-path src-tauri/Cargo.toml --locked` e,
se necessário, `npm ci --ignore-scripts` (reinstala node_modules, sem atualizar o
lock). Repetir a coleta em diretório novo. Não usar `cargo update`, `npm update`,
`cargo install` nem correção automática de auditoria para completar licenças.

O diretório novo contém `report.json`, `rust/` e `npm/` conforme a evidência
existente. O relatório inclui hashes dos dois lockfiles, registros de todos os
pacotes externos, expressões declaradas sem normalização, arquivos candidatos
com SHA-256 e tamanho, lacunas e revisões manuais obrigatórias. Copia textos
originais, sem substituir por modelos genéricos. Procura nomes convencionais de
licença/aviso/autoria, diretórios legais e license-file declarado, e README do
Syntect para procedência. Não segue links simbólicos dentro do pacote nem
license-file fora dele. Não coleta caminhos absolutos no JSON; revisar os textos
originais e o relatório antes de compartilhar. O script pressupõe cache local
confiável, não é verificador de integridade de tarballs ou sandbox.

- Código 0: coleta sem lacunas detectadas pelo script, **não aprovação legal**.
- Código 2: relatório produzido, com fontes/metadados/textos faltantes ou divergências.
- Código 1: falha; não usar saída parcial como relatório (novo diretório para retry).

O script não detecta todos os avisos em comentários, arquivos de nome incomum,
licenças aninhadas em dados binários, nem interpreta expressões SPDX. Não infere
licença ou compatibilidade pela ausência de um arquivo. Examine `report.json`
e os textos; se necessário, compacte apenas o diretório de evidência revisado:

```bash
python3 -m zipfile -c "$license_dir/arkhmd-license-evidence.zip" "$license_dir/evidence"
echo "$license_dir/arkhmd-license-evidence.zip"
```

Não incorporar esse ZIP ao aplicativo, ao Git ou à exportação dos fontes.

## Revisão manual e critérios da distribuição

1. Confirmar hashes vigentes e versões de todos os registros; resolver lacunas
   com fontes oficiais da versão exata. Identificar expressões OR/AND/WITH,
   exceções, licenças customizadas e avisos. Não escolher automaticamente MIT
   nem Apache-2.0 para pacotes duplamente licenciados.
2. Revisar o conjunto de features por plataforma com `cargo tree --locked
   --manifest-path src-tauri/Cargo.toml --features custom-protocol -e normal,build`;
   verificar alvos efetivos, ferramentas, código vendorizado e componentes
   realmente distribuídos, incluindo bibliotecas nativas/instaladores.
3. Syntect: verificar a origem do dump `default_newlines.packdump` contra a tag
   v5.3.0 e seu submódulo Packages fixado (ver índice). A licença raiz do
   submódulo prevê exceções por arquivo; coletar os avisos específicos e
   verificar o conteúdo efetivo antes de fechar a lista. Não assumir que
   default-themes, arquivos de testes ou toda a árvore upstream são distribuídos.
4. Conferir a cópia de módulos Tauri, inclusive helpers incorporados não visíveis
   no lock; manter avisos relevantes da distribuição original. TypeScript é
   ferramenta de desenvolvimento, não prova que todos os helpers estejam ausentes.
5. Confirmar procedência de recursos próprios/terceiros e revisar licenças de
   componentes nativos por plataforma. Identificar obrigações de atribuição,
   distribuição de fontes ou ofertas quando aplicáveis; encaminhar dúvidas
   jurídicas para avaliação específica. Não presumir compatibilidade integral.
6. Fechar inventário e textos antes da primeira publicação; incluir LICENSE,
   NOTICE e conjunto completo de atribuições aplicáveis no pacote final e
   confirmar acesso após instalação. Bundle permanece desativado nesta etapa.

O relatório é evidência de coleta, não SBOM completo, auditoria jurídica ou
certificação de segurança. Os resultados de 09.1.1 (zero vulnerabilidades
reportadas e cinco avisos de manutenção) não resolvem obrigações de licenças.
A aprovação da etapa 09.2 não autoriza publicar nem alterar a licença do produto.


## Evidência local recebida e conferida na 09.3

ZIP `arkhmd-license-evidence(1).zip`, recebido em 2026-12-07: 496/496 registros
externos (494 Rust, 2 npm), 462 com candidatos a licença e 34 com
`no_candidate_files`; 862 arquivos de evidência com tamanho e SHA-256 conferidos.
Os hashes de ambos os lockfiles coincidem com a V58/V59; as identidades Rust
(nome, versão, origem e checksum) coincidem com o lock. Todas as entradas declaram
licença (31 expressões distintas). Presença de texto candidato não equivale a
atribuição suficiente nem seleção de licença alternativa. O ZIP fica fora dos
fontes e do pacote; conservar como evidência para revisão posterior.

Pendências de coleta, com versão conforme o relatório:

| Grupo | Pacotes sem candidatos |
|---|---|
| Apple (19) | block2 0.6.2; dispatch2 0.3.1; objc2 0.6.5; objc2-app-kit, objc2-cloud-kit, objc2-core-data, objc2-core-foundation, objc2-core-graphics, objc2-core-image, objc2-core-location, objc2-core-text, objc2-io-surface, objc2-quartz-core, objc2-ui-kit, objc2-uniform-type-identifiers, objc2-user-notifications, objc2-web-kit (todos 0.3.2); objc2-encode 4.1.0; objc2-exception-helper 0.1.1 |
| Windows (5) | webview2-com 0.39.1; webview2-com-macros 0.8.1; webview2-com-sys 0.39.1; winapi-i686-pc-windows-gnu e winapi-x86_64-pc-windows-gnu (0.4.0) |
| Android (4) | jni-sys-macros 0.4.1; ndk 0.9.0; ndk-context 0.1.1; ndk-sys 0.6.0+11769913 |
| Gerais (6) | alloc-stdlib 0.3.0; dlopen2 0.8.2; dlopen2_derive 0.4.3; libappindicator-sys 0.10.0; selectors 0.41.0; tauri-plugin 2.8.0 |

Triagem de obrigações a revisar antes de distribuir: cinco registros MPL-2.0
(cssparser, cssparser-macros, dtoa-short, option-ext, selectors), incluindo
acesso ao código-fonte coberto e avisos quando aplicável; r-efi 5.3.0/6.0.0
com alternativas MIT/Apache-2.0/LGPL-2.1-or-later (seleção formal não efetuada);
Unicode-3.0, webpki-roots/CDLA-Permissive-2.0, ring e expressões compostas
ou antigas com `/`; conferir adicionalmente os arquivos de r-efi e cesu8.
Não interpretar o inventário como composição efetiva por plataforma. Revisar
fontes exatas, gramáticas Syntect, helpers vendorizados e componentes nativos.
Nenhuma aprovação de distribuição ou escolha automática de licença nesta etapa.
