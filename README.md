<p align="center">
  <img src="src-tauri/icons/icon.png" alt="ArkhMD logo" width="96">
</p>

<h1 align="center">ArkhMD</h1>

<p align="center"><strong>Your documents. Without distractions.</strong></p>

<p align="center">A read-only desktop Markdown reader by Arkh-Tech.</p>

![Version 0.1.0](docs/media/badges/version.svg) ![Rust edition 2024](docs/media/badges/rust.svg) ![Tauri 2.13.0](docs/media/badges/tauri.svg) ![Apache-2.0 license](docs/media/badges/license.svg)

[Português brasileiro](README.pt-BR.md) · [User guide](docs/USER-GUIDE.en.md) · [Architecture](docs/ARCHITECTURE.md) · [Roadmap](ROADMAP.md)

ArkhMD is designed for reading technical documentation, project READMEs and personal Markdown notes without opening an editor or running a server. Open a local document, navigate its outline and focus on the content. The original file stays untouched.

> [!NOTE]
> **Development preview — 0.1.0, not publicly released.** Individual features have been exercised on Arch Linux (KDE/Wayland); full native qualification and Windows/macOS validation remain pending. No official installers are available. The interface is currently in Brazilian Portuguese; the documentation is bilingual.

## A look at ArkhMD

![Arkh Dark: document sidebar, outline, formatted content and code-copy control](docs/media/screenshots/arkh-dark-08.5.png)

*Actual Arch Linux capture supplied by the maintainer during stage 08.5, cropped to the visible application area. It illustrates the reader, not a current release or a security certification.*

## Features

| Read | Navigate | Personalize |
| --- | --- | --- |
| Markdown tables, lists, alerts and selected sanitized HTML | Expandable document outlines and multiple open documents | Four light/dark themes |
| Rust-based syntax highlighting and language labels | Literal search with highlighted results | Reading zoom from 80% to 160% |
| Text selection and code copying | Recent documents, reload and optional session restoration | Local preferences and Linux graphics profiles |

- Open `.md` and `.markdown` files via the native dialog, single-file drag and drop, or process argument. Native file associations are intended for future packages.
- Work with up to 64 open documents, subject to a 64 MiB logical session budget. Input is limited to 2 MiB of UTF-8 Markdown per file; sanitized HTML is capped at 16 MiB. These are defensive limits, not RAM requirements.
- Detect changes to the active file and reload manually. Optional automatic reload is conservative: images and embedded HTML require manual reload.
- View authorized static PNG, JPEG, GIF and WebP images. Local and remote resources require separate consent; external web links require confirmation before opening in the system browser.

## Four themes

| Theme | Background | Accent | Style |
| --- | --- | --- | --- |
| Arkh Dark (default) | `#101010` | `#22C55E` | Dark / green |
| Arkh Light | `#FFFFFF` | `#15803D` | Light / green |
| Charm Dark | `#19151B` | `#D99AB9` | Dark / rose |
| Charm Light | `#FFF9FA` | `#82445F` | Light / rose |

The complete gallery of current native screenshots is pending; see the [capture checklist](docs/media/README.md).

## Local-first by design

No account, application server, database or application telemetry is required or implemented. Rust owns file access, Markdown parsing, sanitization, search, session state and local persistence. The trusted HTML/CSS/TypeScript interface presents data through narrowly scoped Tauri IPC; document HTML is sanitized and displayed in a scriptless sandboxed iframe with its own CSP.

Recent history is local and can be cleared or disabled. Session restoration and automatic reload are opt-in. Image consent is not persisted. Remote images and external links can involve network access after explicit approval; this is not an absolute offline or security guarantee. SVG, animated images, arbitrary CSS, executable HTML and relative cross-document navigation are not supported.

For limits, residual risks and measured performance (not marketing estimates), see [Security](docs/SECURITY.md), [Settings](docs/SETTINGS.md) and [Performance](docs/PERFORMANCE.md).

## Build locally

Use the existing source checkout and both committed lockfiles. Requirements: Rust edition 2024 support, Cargo, rustfmt and Clippy (exact compiler qualification pending); Tauri CLI 2.13.0; Node 22.16.0/npm 10.9.2 reference versions; Python 3.11+ for developer tools. Install native [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform separately.

```bash
npm ci
# Only if the required Tauri CLI is not already installed:
cargo install tauri-cli --version '=2.13.0' --locked
npm run dev:local
```

`dev:local` builds embedded frontend assets and starts the debug application without an HTTP development server. Close the app and rerun after changes. For local release and validation:

```bash
bash scripts/validate.sh --no-run
python3 -m unittest discover -s tests -p 'test_*.py'
npm run desktop:build
```

The release build does not create an installer. Keep `Cargo.lock` and `package-lock.json` unchanged unless dependency updates are specifically authorized. For graphics recovery on Linux, see [Linux graphics](docs/LINUX-GRAPHICS.md); for optional local desktop registration, see [File associations](docs/FILE-ASSOCIATIONS.md).

## Documentation

| For readers | For developers |
| --- | --- |
| [User guide (EN)](docs/USER-GUIDE.en.md) | [Architecture](docs/ARCHITECTURE.md) · [IPC](docs/IPC.md) |
| [Manual (PT-BR)](docs/USER-GUIDE.pt-BR.md) | [Contributing](CONTRIBUTING.md) · [Development standard](AGENTS.md) |
| [Settings](docs/SETTINGS.md) | [Validation](docs/VALIDATION.md) · [Qualification](docs/QUALIFICATION.md) · [CI](docs/CI.md) |
| [Linux graphics](docs/LINUX-GRAPHICS.md) | [Dependencies](docs/DEPENDENCIES.md) · [Licenses](docs/LICENSES.md) |

[Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [Previous README (historical V61)](docs/history/README.md)

## License and project status

ArkhMD's own code is licensed under [Apache-2.0](LICENSE). See [NOTICE](NOTICE) and [third-party licenses](THIRD_PARTY_LICENSES.md) for attribution and the ongoing review. Distribution-specific licensing and native qualification are required before public release. This documentation does not authorize publication.

Developed by **Arkh-Tech** · [arkhtech.com.br](https://arkhtech.com.br/)
