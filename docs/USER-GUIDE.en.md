# ArkhMD — User guide

Version 0.1.0 · Arkh-Tech · Development edition (09.4)

[Brazilian Portuguese (in the repository)](USER-GUIDE.pt-BR.md)

ArkhMD is a desktop Markdown viewer. It displays formatted documents with an outline, search, themes and syntax highlighting without modifying the original files. No account or backend server is required. The current interface is in Brazilian Portuguese; this guide explains the actual labels in English, rather than implying that the application is translated.

> [!NOTE]
> There is no qualified public release yet. This guide describes implemented features; full Linux testing and Windows/macOS qualification remain pending. There is no official installer at this stage.

## Getting started

1. Launch ArkhMD from a local build prepared by the project maintainer.
2. On the welcome screen, select **Abrir** (Open) or press `Ctrl+O` (`Cmd+O` on macOS).
3. Select a UTF-8 `.md` or `.markdown` file of up to 2 MiB. You can also drag one file at a time into the window.
4. If images are present, read the consent dialogs. You may deny access and continue reading the text.
5. Use **Documentos** (Documents) to navigate the outline and **Pesquisar** (Find) to locate text.

To try the features, open this very file (`docs/USER-GUIDE.en.md`) in the picker. The link to the Portuguese edition above works in repository viewers; in ArkhMD, open the other file manually because relative links to other documents are not navigable.

On an existing Linux development build, optional desktop registration may allow opening files from the file manager. It does not automatically change the default viewer. Native argument opening and single-instance support exist, but integration of future installers has not been qualified.

## The interface

| Area | Purpose |
|---|---|
| Top toolbar | Toggle Documentos, open files, search and access Configurações (Settings) or About. |
| Documents panel | List open documents and their expandable outlines. |
| Reader header | Identify the document, indicate Somente leitura (Read-only) and offer reload when applicable. |
| Reader | Display formatted Markdown, tables, code and authorized images. |
| Bottom bar | Adjust text size and switch among the four themes. |

On narrow windows, collapse the panel to make more reading space. Select **Documentos** again to show it.

## Documents and outline

Open files one after another to keep multiple documents available. Select a name in the panel to switch documents; selecting the already active name toggles its outline. The arrow next to the name expands or collapses its outline; select a heading to jump to that section. The outline may highlight the current section while you read.

The three-dot menu for each document contains **Fechar documento** (Close document). Closing removes it from the session, not from disk. Closing the last document returns to the welcome screen.

Opening an already open path selects the existing document rather than duplicating it or reading it again. Use the reload button in the header to retrieve changes. Switching documents restores the approximate reading position and search within the session; zoom and theme are global.

The session is limited to 64 documents and 64 MiB of aggregate logical content in memory. These limits do not represent total RAM usage. If a new opening exceeds capacity, close documents and try again.

## Search and copy

Select **Pesquisar** or press `Ctrl+F` / `Cmd+F` to toggle search. Type a term to highlight matches in the active document. Use the arrows, Enter or Shift+Enter in the search field to navigate; Esc or the close button closes search.

Search is literal and case-insensitive, but accents matter. Regular expressions and searching closed files are not supported. Search can match formatted text in a single logical text run and expand collapsed details when navigating. It does not cross blocks or explicit line breaks. Results are limited to 1000 matches, with truncation indicated when applicable.

Select text and copy with your system's usual shortcut. In code blocks, **Copiar** (Copy) copies rendered text without labels or search marks. Wait for confirmation; if it fails, select and copy manually. Copying code does not execute it.

## Appearance and text size

Choose a theme in the bottom bar or **Configurações > Aparência** (Settings > Appearance).

| Theme | Style |
|---|---|
| Arkh Dark | Dark with green accents (default). |
| Arkh Light | Light with green accents. |
| Charm Dark | Dark with pink accents. |
| Charm Light | Light with pink accents. |

The `−` and `+` buttons in the bottom bar adjust text size from 80% to 160% in 10% steps. Select the percentage to reset to 100%, or use **Configurações > Leitura** (Settings > Reading). Scaling affects content, not the entire window. Reading position may shift slightly as text reflows.

Theme and zoom take effect immediately and are saved locally. Wait for success before exiting. On error, use **Tentar novamente** (Try again) when available.

## Keyboard shortcuts

| Action | Linux / Windows | macOS |
|---|---|---|
| Open file | `Ctrl+O` | `Cmd+O` |
| Toggle search | `Ctrl+F` | `Cmd+F` |
| Next match (search field) | `Enter` | `Enter` |
| Previous match (search field) | `Shift+Enter` | `Shift+Enter` |
| Close search or dialog | `Esc` | `Esc` |
| Increase text size | `Ctrl+=` or `Ctrl++` | `Cmd+=` or `Cmd++` |
| Decrease text size | `Ctrl+-` | `Cmd+-` |
| Reset to 100% | `Ctrl+0` | `Cmd+0` |
| Copy selection | `Ctrl+C` | `Cmd+C` |

The **Arquivo**, **Editar** and **Exibir** menus (File, Edit and View) provide native open, search and zoom actions. Numeric keypad variants are registered for zoom; behavior depends on keyboard, focus and platform. If a shortcut fails, use the equivalent buttons. Windows/macOS combinations are intended behavior, not fully qualified.

## History, reload and session

Open **Configurações > Documentos** (Settings > Documents). The three options are independent.

| Option (actual label) | Default | Behavior |
|---|---|---|
| Manter documentos recentes | On | Save up to 20 paths from successful openings. |
| Recarregar automaticamente | Off | Attempt to refresh active document text when external changes are detected. |
| Restaurar documentos ao iniciar | Off | Save paths, order, active document and approximate reading position. |

### Recent documents

On the welcome screen, select a recent document to reopen it. Use its remove button or **Limpar histórico** (Clear history) to remove references. Turning off history clears the saved list. None of these actions deletes original files.

### External changes

The reader checks active document metadata roughly every three seconds while available. Detection is not instant or guaranteed for every edit. Use **Recarregar** (Reload) in the notice or the reload button in the header. **Ignorar** (Ignore) dismisses the current notice until the status changes, the document switches or reloads. A failed read retains the previous content.

Manual reload asks for image consent again. Optional automatic reload does not prompt for consent or fetch resources: when the new Markdown contains images or embedded HTML, reload manually instead. Search and reading position are retained approximately; expandable details return to the state declared in the file.

### Restoring a session

Enable **Restaurar documentos ao iniciar** (Restore documents on startup), wait for confirmation and close normally. At the next launch without a file argument, ArkhMD attempts to restore available files, order, active document and approximate position. Opening a file directly when the application is closed takes precedence over the saved session.

Missing or invalid files may be skipped with a warning. Images stay blocked until manual reload with fresh consent. Search terms and consent are not persisted. Turning off session restore clears the saved session, not history. Wait for success; on failure, use **Tentar salvar a sessão novamente** (Try saving the session again). A failed write does not guarantee that paths were removed.

## Security, privacy and images

Markdown reading is local. There is no account or telemetry. Content is sanitized and displayed without executing document scripts. This reduces risk but does not make every document or link trustworthy.

| Resource | Policy |
|---|---|
| Internal anchor | Navigate within the document. |
| HTTP/HTTPS link | Ask for confirmation before opening the default browser. |
| Local image | Requires consent for the document directory and subdirectories; valid relative references only. |
| Remote image | Separate consent; HTTPS with domain and default port only, subject to limits and network filters. |
| SVG, animated images, scripts, active forms | Blocked. |

Static PNG, JPEG, GIF and WebP images are accepted subject to limits and checks; some valid files may be refused. Local consent does not authorize network access, and remote consent does not authorize reading other files. Canceling does not prevent reading text. Consent is not saved. Denied or unavailable images may be absent.

> [!IMPORTANT]
> When you allow remote images, servers may receive your IP address and the requested path. When you confirm a link, you leave the reader for the browser. Only approve resources from trustworthy origins. ArkhMD cannot guarantee the destination's safety.

Preferences and, when enabled, history and session are stored in the local configuration directory. To remove persisted lists through the interface, disable history and session restore independently and confirm both succeeded. This is not forensic erasure of copies or backups.

## Markdown compatibility

ArkhMD supports headings, paragraphs, emphasis, quotes, ordered and unordered lists, static task lists, tables, internal links, strikethrough, inline code, fenced code blocks and five GitHub-style alerts (NOTE, TIP, IMPORTANT, WARNING, CAUTION). Selected HTML, such as expandable details and tables, is allowed after sanitization. Arbitrary CSS, JavaScript, SVG and MathML are not executed or displayed as active content.

Mermaid, rendered math, printing and PDF export are not implemented. Wikilinks and navigation between files through relative links are not supported. Appearance may differ from other renderers. Highlighting depends on the declared language and internal limits; unknown or large blocks may be displayed without colors.

### Reading demonstration

**Bold**, *italic*, ~~strikethrough~~ and `inline code`.

- [x] Completed task (read-only).
- [ ] Pending task (read-only).

> [!TIP]
> Search for the word demonstration to try highlighting. Use the outline to return to [getting started](#getting-started).

```rust
fn main() {
    println!("Hello, ArkhMD!");
}
```

<details>
<summary>Expand example</summary>
<p>This content can be expanded and collapsed while reading.</p>
</details>

## Limits and troubleshooting

| Problem | What to check |
|---|---|
| File will not open | .md/.markdown, UTF-8, regular file (not a symbolic link), read access and up to 2 MiB. |
| Very complex document | Formatted output is capped at 16 MiB. Split the document into smaller parts outside ArkhMD. |
| Too many open documents | Close documents and try again. Open one file at a time. |
| Missing images | Check consent, references, format and limits. Reload manually if needed. |
| Large images | Up to 2 MiB and 8192 pixels per side, at most 16 million pixels per image; aggregate limits also apply. |
| Search misses text | Check accents, active document, limits and actually rendered text. |
| Copy fails | Wait for button feedback, try manual selection and check focus. |
| Preference is not saved | Read the notice and retry; do not edit configuration files while the application is running. |

### Blank window or graphics issues on Linux

In **Configurações > Desempenho** (Settings > Performance), explicitly saving **Padrão do sistema** (System default) clears both WebKitGTK workarounds. If needed, try **Compatibilidade DMA-BUF** or **Compatibilidade avançada** (Advanced compatibility, disabling accelerated compositing). Select **Salvar perfil gráfico** (Save graphics profile), wait for confirmation, and close the application completely before reopening. This does not change the driver or system-wide settings.

If the window is unusable and you have a local build, close all instances, go to the project root, and run:

```sh
ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd
```

This temporary workaround does not alter the saved preference. If it works, save the profile in Settings and restart without the variable. If it fails, try `compositing` in the same command on a new launch, or return to `system`. Do not use sudo or change drivers just because of this symptom. The root cause of graphics issues has not been established. Graphics profile controls are Linux-only.

### Help and information

Open **Sobre o ArkhMD** (About ArkhMD) from the information button in the toolbar to check the version and Arkh-Tech identity. To report problems during development, tell the maintainer the application version, operating system, graphics environment, expected behavior and reproduction steps. Avoid sharing private documents or sensitive paths; prefer synthetic examples.

Additional repository documentation: [preferences](SETTINGS.md), [graphics compatibility](LINUX-GRAPHICS.md), [security](SECURITY.md) and [qualification](QUALIFICATION.md). To read them in ArkhMD, open each file separately. The main license is `LICENSE` in the project root.
