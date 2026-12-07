<p align="center">
  <img src="src-tauri/icons/icon.png" alt="Logotipo do ArkhMD" width="96">
</p>

<h1 align="center">ArkhMD</h1>

<p align="center"><strong>Seus documentos. Sem distrações.</strong></p>

<p align="center">Leitor Markdown desktop, somente leitura, desenvolvido pela Arkh-Tech.</p>

![Versão 0.1.0](docs/media/badges/version.svg) ![Rust edition 2024](docs/media/badges/rust.svg) ![Tauri 2.13.0](docs/media/badges/tauri.svg) ![Licença Apache-2.0](docs/media/badges/license.svg)

[English](README.md) · [Manual do usuário](docs/USER-GUIDE.pt-BR.md) · [Arquitetura](docs/ARCHITECTURE.md) · [Roadmap](ROADMAP.md)

O ArkhMD foi desenvolvido para ler documentação técnica, READMEs de projetos e anotações Markdown sem abrir um editor ou iniciar um servidor. Abra um documento local, navegue pelo sumário e concentre-se no conteúdo. O arquivo original permanece intacto.

> [!NOTE]
> **Versão de desenvolvimento — 0.1.0, ainda não publicada.** Recursos individuais foram testados no Arch Linux (KDE/Wayland); a homologação nativa integral e a validação Windows/macOS continuam pendentes. Não há instaladores oficiais. A interface está em português brasileiro e a documentação é bilíngue.

## Conheça o ArkhMD

![Arkh Dark: painel de documentos, sumário, conteúdo formatado e controle de cópia de código](docs/media/screenshots/arkh-dark-08.5.png)

*Captura real do Arch Linux fornecida pelo responsável durante a etapa 08.5, recortada para a área visível do aplicativo. Ilustra o leitor, não uma versão de distribuição atual ou certificação de segurança.*

## Funcionalidades

| Leitura | Navegação | Personalização |
| --- | --- | --- |
| Tabelas, listas, alertas Markdown e HTML permitido sanitizado | Sumários expansíveis e vários documentos abertos | Quatro temas claros e escuros |
| Realce sintático em Rust e rótulos de linguagem | Pesquisa literal com ocorrências destacadas | Zoom de leitura de 80% a 160% |
| Seleção de texto e cópia de código | Histórico, recarga e restauração opcional de sessão | Preferências locais e perfis gráficos Linux |

- Abra arquivos `.md` e `.markdown` pelo diálogo nativo, arraste individual ou argumento de processo. As associações nativas de arquivos são previstas para os futuros pacotes.
- Trabalhe com até 64 documentos abertos, respeitando o orçamento lógico de 64 MiB da sessão. Cada Markdown UTF-8 tem limite de 2 MiB de entrada e 16 MiB de HTML sanitizado. São limites defensivos, não requisitos de RAM.
- Detecte alterações no arquivo ativo e recarregue manualmente. A recarga automática opcional é conservadora: imagens e HTML incorporado exigem recarga manual.
- Visualize imagens estáticas PNG, JPEG, GIF e WebP autorizadas. Recursos locais e remotos exigem consentimentos separados; links web externos exigem confirmação para abrir no navegador do sistema.

## Quatro temas

| Tema | Fundo | Acento | Estilo |
| --- | --- | --- | --- |
| Arkh Dark (padrão) | `#101010` | `#22C55E` | Escuro / verde |
| Arkh Light | `#FFFFFF` | `#15803D` | Claro / verde |
| Charm Dark | `#19151B` | `#D99AB9` | Escuro / rosado |
| Charm Light | `#FFF9FA` | `#82445F` | Claro / rosado |

A galeria completa de capturas nativas atuais está pendente; consulte o [roteiro de capturas](docs/media/README.md).

## Privacidade e arquitetura local-first

Não exige nem implementa conta, servidor de aplicação, banco de dados ou telemetria do aplicativo. O Rust controla acesso a arquivos, parsing Markdown, sanitização, pesquisa, sessão e persistência local. A interface confiável em HTML/CSS/TypeScript apresenta os dados por IPC restrito do Tauri; o HTML do documento é sanitizado e exibido em iframe isolado, sem scripts e com CSP própria.

O histórico é local e pode ser limpo ou desativado. Restauração de sessão e recarga automática são opcionais. Autorizações de imagens não são persistidas. Imagens remotas e links externos podem envolver acesso à rede após autorização explícita; não é uma garantia absoluta de isolamento ou segurança. SVG, imagens animadas, CSS arbitrário, HTML executável e navegação relativa entre documentos não são suportados.

Para limites, riscos residuais e desempenho medido (sem estimativas publicitárias), consulte [Segurança](docs/SECURITY.md), [Configurações](docs/SETTINGS.md) e [Desempenho](docs/PERFORMANCE.md).

## Compilar localmente

Utilize os fontes existentes e os dois lockfiles versionados. Requisitos: Rust com suporte à edition 2024, Cargo, rustfmt e Clippy (versão exata do compilador ainda em homologação); Tauri CLI 2.13.0; Node 22.16.0/npm 10.9.2 como referência; Python 3.11+ para ferramentas de desenvolvimento. Instale separadamente os [pré-requisitos nativos do Tauri 2](https://v2.tauri.app/start/prerequisites/) para sua plataforma.

```bash
npm ci
# Somente se o Tauri CLI exigido ainda não estiver instalado:
cargo install tauri-cli --version '=2.13.0' --locked
npm run dev:local
```

`dev:local` compila os recursos frontend incorporados e inicia o aplicativo debug sem servidor HTTP de desenvolvimento. Feche o app e repita após alterações. Para release local e validação:

```bash
bash scripts/validate.sh --no-run
python3 -m unittest discover -s tests -p 'test_*.py'
npm run desktop:build
```

A compilação release não gera instalador. Preserve `Cargo.lock` e `package-lock.json` salvo atualizações de dependências expressamente autorizadas. Para recuperação gráfica no Linux, veja [Compatibilidade gráfica](docs/LINUX-GRAPHICS.md); para registro desktop local opcional, veja [Associação de arquivos](docs/FILE-ASSOCIATIONS.md).

## Documentação

| Para usuários | Para desenvolvedores |
| --- | --- |
| [Manual (PT-BR)](docs/USER-GUIDE.pt-BR.md) | [Arquitetura](docs/ARCHITECTURE.md) · [IPC](docs/IPC.md) |
| [User guide (EN)](docs/USER-GUIDE.en.md) | [Contribuição](CONTRIBUTING.md) · [Padrão de desenvolvimento](AGENTS.md) |
| [Configurações](docs/SETTINGS.md) | [Validação](docs/VALIDATION.md) · [Homologação](docs/QUALIFICATION.md) · [CI](docs/CI.md) |
| [Compatibilidade gráfica Linux](docs/LINUX-GRAPHICS.md) | [Dependências](docs/DEPENDENCIES.md) · [Licenças](docs/LICENSES.md) |

[Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [README anterior (histórico V61)](docs/history/README.pt-BR.md)

## Licença e situação do projeto

O código próprio do ArkhMD é licenciado sob [Apache-2.0](LICENSE). Consulte [NOTICE](NOTICE) e [licenças de terceiros](THIRD_PARTY_LICENSES.md) para atribuições e revisão em andamento. A revisão de licenças dos artefatos e a homologação nativa são necessárias antes da distribuição pública. Esta documentação não autoriza publicação.

Desenvolvido pela **Arkh-Tech** · [arkhtech.com.br](https://arkhtech.com.br/)
