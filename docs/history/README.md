> **Historical archive / Arquivo histórico — V61 (09.4).** Commands and status below describe earlier stages; do not use them as current setup instructions. See [current README](../../README.md) / [README vigente](../../README.pt-BR.md).

# ArkhMD

[Português brasileiro](README.pt-BR.md)

A desktop Markdown viewer by Arkh-Tech. Read-only by design, with support for selected embedded, sanitized HTML. No account, database, backend server, or editing features.

**0.1.0 — Stage 09.4 (unreleased; Windows/macOS validation pending).** Native Markdown viewer, read-only UTF-8 up to 2 MiB, scriptless sanitized reader, four themes, outline and confirmed external links. Local and remote HTTPS raster images require separate one-time consent. Process argument opening and optional Linux registration; no generic network/filesystem IPC. SVG and arbitrary CSS remain unsupported.

## User guide

Read the [English user guide](../../docs/USER-GUIDE.en.md) or [Brazilian Portuguese guide](../../docs/USER-GUIDE.pt-BR.md). Open either Markdown file directly in ArkhMD to try the reading examples. Stage 09.4 adds documentation only; the interface is currently in Portuguese, and public distribution remains pending.

## Updating to Stage 09.3

Current [architecture](../../docs/ARCHITECTURE.md), [IPC reference](../../docs/IPC.md) and [contribution guide](../../CONTRIBUTING.md). The license evidence was collected and triaged; remaining gaps and artifact review are tracked in [docs/LICENSES.md](../../docs/LICENSES.md). Documentation and documentation-consistency tests only; no runtime or dependency changes.

## Updating to Stage 09.2

Preliminary third-party license index and offline evidence collection: `npm run licenses:collect -- /path/to/new-directory`. See [THIRD_PARTY_LICENSES.md](../../THIRD_PARTY_LICENSES.md) and [docs/LICENSES.md](../../docs/LICENSES.md). Complete collection and artifact-specific review remain required before distribution. No runtime or dependency changes.

## Updating to Stage 09.1.1

The maintainer updated Ammonia to 4.2.5, Pulldown-cmark to 0.13.6 and transitive serde_json to 1.0.157. The local audit reported no vulnerabilities and five Rust maintenance warnings on 2026-12-07. See `docs/DEPENDENCIES.md` for the resolved lockfile, full findings and required post-update tests. Native qualification remains pending; no release.

## Updating to Stage 09.1

Offline locked dependency inventory, preliminary advisory triage and explicit development disk maintenance commands. See `docs/DEPENDENCIES.md`. This was the initial inventory-only delivery; see Stage 09.1.1 for later audit results and security updates.

## Updating to Stage 08.8

Consolidate the five successful native release stress tests and desktop measurements, with an integrated qualification and release-readiness checklist in `docs/QUALIFICATION.md`. Documentation only; full native qualification, dependency audit and cross-platform validation remain pending. No release or runtime changes.

## Updating to Stage 08.7

Generate offline stress fixtures and exercise existing file, renderer and session limits. See `docs/STRESS.md` for the opt-in release tests and repeated desktop memory measurements. No production runtime changes; native qualification pending.

## Updating to Stage 08.6

Native file reads recheck metadata and reject unsafe file types. PNG, GIF and WebP structural prefilters reject animation; Unix local images with multiple hard links are refused. Remote image consent, HTTPS pinning and limits remain, with stricter endpoint/header checks. See `docs/SECURITY.md` and `src-tauri/examples/resources-review.md`. No new dependencies or permissions; native qualification pending.

## Updating to Stage 08.5

Remove unused legacy `render_document` IPC and its permission. Keep the native opening pipeline, renderer and benchmark; retain only the last valid finite CSS declaration per property. See `docs/SECURITY.md` for the command inventory, fixture and native validation plan. No new dependencies or CSP/sandbox changes. Runtime qualification pending.

## Updating to Stage 08.4

The trusted copy overlay now coalesces layout events, retains a 150 ms fallback for scriptless WebKit frames and follows movement in a short animation burst. External change polling stops without an active document or while the parent document is hidden. No native code, dependencies, permissions or lockfile changes. See `docs/PERFORMANCE.md` for the V51 results and comparable V52 CPU measurements. Native qualification pending.

## Updating to Stage 08.3

Session mutations no longer clone the active HTML solely to report success. The initial command returns only a warning or null; the existing session list delivers the reader payload. See `docs/PERFORMANCE.md` for the new session benchmark and memory sampling. No new dependencies or permissions; native qualification pending.

## Updating to Stage 08.2

The Rust renderer now consumes the existing event buffer directly and caches fixed Syntect scope rules. Fallback, sanitization and resource policies remain unchanged. See `docs/PERFORMANCE.md` for the native V49 baseline and repeated V50 comparison. V50 benchmark results are recorded in the performance guide; full qualification remains pending.

## Updating to Stage 08.1

Opt-in developer diagnostics only: offline release-mode Rust rendering benchmark, synthetic fixtures, Linux process-tree CPU/RSS/PSS and manual startup timing. See `docs/PERFORMANCE.md` for reproducible measurements with isolated preferences. No application behavior, dependencies or lockfile changes. Native baseline pending.

## Updating to Stage 07.8

Session-policy failures now keep their own error and retry the requested opt-in/opt-out, rather than a position checkpoint. Periodic frontend checkpoints pause until confirmation; the native close path still follows the on-disk policy. See the integrated native qualification checklist in `docs/VALIDATION.md`. No dependency or configuration format changes.

## Updating to Stage 07.7

Enable Settings > Documents > Restore documents on startup to save the native document order, active selection and approximate scroll positions. Off by default, independent of recent history. Explicit cold file launch takes precedence; restored documents are revalidated, images remain blocked until manual reload, and unavailable files are skipped with a warning. Search text and resource grants are not saved. No new dependencies; see `docs/SETTINGS.md` and `docs/VALIDATION.md`.

## Updating to Stage 07.6b

The active document is checked for metadata changes approximately every three seconds while available. Reload from the reader header or change notice; Ignore dismisses the current status until it changes or the document is switched/reloaded. Reload uses the native reader and asks again for resource consent. A failed read keeps the previous document. Search and approximate reading position are retained; enable automatic reload in Settings > Documents; it is off by default. Automatic reload is offline and falls back to manual reload if the new source contains Markdown images or raw HTML. See `docs/VALIDATION.md`. No new dependencies.

## Updating to Stage 07.5

The welcome screen lists up to 20 recent native Markdown openings. Settings > Documents can disable and clear the local history; individual entries can be removed without deleting files. Reopening uses opaque IDs and the existing native reader and consent policy. See `docs/SETTINGS.md` and `docs/VALIDATION.md`. No new dependencies.

## Updating to Stage 07.4

Linux: Settings > Performance offers the three graphics profiles. Save explicitly and restart completely. The current environment and saved mode are shown separately; before the first save, existing desktop registration still supplies the environment. A saved mode takes precedence over those launcher flags, and an explicit `system` clears both workarounds. For recovery, close all instances and run `ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd`. The override is temporary. No re-registration is required after rebuilding. See `docs/LINUX-GRAPHICS.md` for precedence and native checks. Windows/macOS controls are unavailable; no dependency changes.

## Updating to Stage 07.3

Theme and zoom are restored from the Rust local preferences store before the first document. The settings dialog, footer and native zoom shortcuts save changes automatically through two narrowly scoped application commands. Wait for the saved indicator before exiting immediately after a change; errors keep the session usable. No dependency or graphics profile changes. See `docs/SETTINGS.md` and `docs/VALIDATION.md`.

## Updating to Stage 07.1

The Rust-only preference store uses Tauri’s application configuration directory and a small versioned `settings.conf` file. It validates theme and zoom, preserves malformed or newer files, and provides an explicit save API with temporary-file replacement. Startup only reads; the UI does not apply or save preferences yet. No additional dependency, IPC, capability, or changes to Linux graphics registration. See `docs/SETTINGS.md` and `docs/VALIDATION.md`. The 06.5.1 raw string test hotfix is included in the required base.

## Updating to Stage 06.5

The owner confirmed 06.4 on Arch Linux. The review improves green text contrast on light reader surfaces, including Arkh Light links, list markers, disclosure labels and Copy buttons. The combined fixture `src-tauri/examples/rendering-review.md` covers rendering, search, copy, tables, alerts, details and blocked markup. Security boundary and runtime logic remain unchanged; see `docs/VALIDATION.md` for qualification. A full security/performance audit is still pending.

## Updating to Stage 06.4

Tables have clearer headers, footers and captions, with local horizontal scrolling for wide content. Nested lists and read-only task markers retain native text and numbering. Ordinary quotations, disclosures, definition lists and keyboard labels receive theme-aware presentation. No new HTML allowances, dependencies, IPC or lockfile changes. The owner confirmed alerts after the corrected 06.3 patch; see `src-tauri/examples/rich-content-check.md` and `docs/VALIDATION.md` for the new visual checks.

## Updating to Stage 06.3

Five GitHub-style alerts (NOTE, TIP, IMPORTANT, WARNING and CAUTION) are rendered by the existing Rust parser and styled locally for all themes. Use `> [!NOTE]` on its own line followed by quoted Markdown. Regular quotations and literal code retain their existing meaning. Alert styles are document content, not trusted application warnings; nested behavior follows the parser. No new dependency or permission. The owner confirmed the copy hotfix; see `src-tauri/examples/alerts-check.md` and `docs/VALIDATION.md` for native qualification.

## Updating to Hotfix 06.2.1

Copy buttons now receive gestures in the trusted parent while staying aligned with their code headers. The reader remains scriptless; normal selection and manual copying are unchanged. The owner confirmed copy functionality on Arch Linux; the complete alignment checklist remains pending. Rebuild the frontend/application and keep the existing Linux graphics profile. No dependency or lockfile change.

## Updating to Stage 06.2

Declared language names appear next to Copy, including when syntax coloring falls back to plain code. Common aliases are normalized in Rust; unknown or absent declarations show Código (Code), and explicit plain-text declarations show Texto simples (Plain text). No automatic detection or guarantee of grammar support. Labels are not part of copied or searchable code. No new dependencies or lockfile changes.

## Updating to Stage 06.1

Fenced code with a recognized language is colored offline by Rust (Syntect 5.3.0); all output remains sanitized. Four theme palettes, unchanged copy/search/zoom controls, plain-text fallback for unrecognized languages or processing limits. No new IPC or scripts in the reader. Language labels are now provided by 06.2. Resolve the authorized Cargo dependency once with `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol`, review the lockfile and feature tree, then run the locked validation. Native build and syntax qualification remain pending; see `docs/VALIDATION.md` and `src-tauri/examples/syntax-check.md`.

## Updating to Stage 05.5

The main window explicitly disables the WebView inspector, including debug builds. The native context menu is not blocked, so normal selection and copy remain available according to the platform. Keyboard focus returns to the selected outline entry when jumping across documents; document count and zoom shortcut labels improve accessibility. The owner confirmed 05.3c, 05.3c.1 and 05.4 on Arch Linux. Rebuild with `npm run desktop:build` to apply the configuration; see `docs/VALIDATION.md` for native checks. Keep the selected Linux graphics profile and both lockfiles.

## Updating to Stage 05.4

Use Copy above a code block to copy its rendered plain text, preserving indentation and line breaks. Normal selection and Ctrl/Cmd+C remain the WebView’s native behavior. Copy feedback reflects the clipboard API result; if unavailable, select the code manually. The scriptless reader and permissions are unchanged. Native clipboard validation is pending; see `docs/VALIDATION.md`.

## Updating to Stage 05.3c

Switch between open documents to restore their reading position and individual search term, visibility and selected match. Restored search results do not automatically scroll; explicit heading navigation takes precedence. The active section is recalculated from the reader position. Scroll is approximate after width/zoom changes or late image layout; zoom and theme remain session-wide. Closing a document discards its presentation state; nothing is persisted. No new dependencies or IPC. Native verification pending; see `docs/VALIDATION.md`.

## Updating to Stage 05.3b (historical)

Open Markdown files normally; they appear in opening order in the Documents sidebar. Select a filename to switch readers and expand/collapse its outline, use the chevron to toggle a known outline without changing the active reader, and select a heading to navigate. The three-dot action Close document removes the in-memory snapshot only; closing the active entry selects its next neighbor or previous entry, and closing the last one returns to welcome. Identical display names get session ID suffixes. Native opening notifications refresh an authoritative Rust snapshot via three narrow commands (`list_documents`, `select_document`, `close_document`); no path, new dependency or lockfile change. Scroll restoration and per-document search state remain Stage 05.3c. Native verification pending; see `docs/VALIDATION.md`.

## Updating to Stage 05.3a (historical)

The Rust session keeps native document snapshots in opening order and identifies them by canonical path. Temporarily, use Open (Ctrl/Cmd+O), drag and drop or the existing single-instance flow to select a file opened earlier; this reuses its snapshot, without re-reading its content or loading images again. The reader still shows only one document; the expandable document panel and Close controls are planned for 05.3b, and per-document scroll restoration for 05.3c. Provisional safety ceilings: 64 documents and 64 MiB of logical stored payload (not measured process memory). Restart to clear the session in this increment. No new dependencies, permissions or lockfile changes. Native verification pending; see `docs/VALIDATION.md`.

## Updating to Stage 05.2

Use the status bar minus/plus buttons or Ctrl/Cmd+- and Ctrl/Cmd++ (also =); click the percentage or press Ctrl/Cmd+0 to reset to 100%. The text scale ranges from 80% to 160% and stays selected during the session. Only reader typography changes; scroll position is approximate after reflow. No new dependencies or permissions. Hotfix 05.2.2 moves zoom shortcuts to the native View menu so they do not depend on reader DOM focus. The owner confirmed native zoom shortcuts on Arch Linux; other platforms remain pending. See `docs/VALIDATION.md`.

## Updating to Stage 05.1

Use Find (Ctrl+F / Cmd+F), type a literal query, navigate with Enter / Shift+Enter or the arrows, and toggle the bar with Find (button or shortcut). Escape and the close button also close it. Rust matches rendered text blocks ignoring case (accent-sensitive; no regex or full Unicode normalization), with up to 1,000 displayed matches. The trusted parent highlights text in the scriptless reader; the search command cannot read files or access the network. Keep both lockfiles, run `bash scripts/validate.sh --fix-format --no-run`, then `npm run desktop:build`. Native qualification is pending; see `docs/VALIDATION.md`.

## Updating to Stage 04.3.2c

Future bundles declare `.md` and `.markdown` (`text/markdown`); on macOS ArkhMD is an alternate viewer, not an editor or type owner. Bundling remains disabled and `npm run desktop:build` still produces only an executable. No changes to the local Linux launcher or default associations. Package inspection and native association tests are deferred to Stage 10; see `docs/FILE-ASSOCIATIONS.md`. The owner confirmed the 04.3.2b regression checklist on Arch Linux; Windows/macOS are not yet qualified. Run `bash scripts/validate.sh --no-run` and rebuild if needed, without resolving either lockfile.

## Updating to Stage 04.3.2b (historical)

Apply to the validated export after 04.3.2a.1. Keep both lockfiles; there are no new dependencies. Run `bash scripts/validate.sh --fix-format --no-run` on Linux and rebuild with `npm run desktop:build`. Finder/Launch Services opening uses native Tauri events on macOS; a single local file is accepted through the existing bounded launch flow and reader consent. Windows continues to use process arguments, rejecting ambiguous drive-relative and root-relative paths. See `docs/VALIDATION.md` for platform-specific checks. Package associations and native qualification remain pending; no installer is provided at this stage.

## Updating to Stage 04.3.2a (historical)

Apply after 04.3.1b. The approved Rust-only Single Instance plugin is pinned to 2.5.4. Run `npm run build`, then `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` once to resolve the new Cargo.lock entry and any required transitive dependencies. Review the diff, keep package-lock.json unchanged, then run `bash scripts/validate.sh --fix-format --no-run`. Rebuild with `npm run desktop:build` and test repeated launch from Dolphin, relative paths from a different directory, invalid files, focus/minimization, the icon in the title bar and task manager, and native consent. `enableGTKAppId` matches the existing desktop entry; keep the registered binary and icon paths. Debug and release share the identifier; close the other version before testing. Linux requires a session D-Bus for single-instance transport. Requests during a native read can be rejected; retry after completion. Native verification and Windows/macOS platform integration remain pending.

## Linux graphics compatibility (05.3c.1, updated in 07.4)

The following legacy registration commands define the inherited environment; a saved profile takes precedence as described above.

On Linux, close all ArkhMD windows before switching profiles. Use `python3 scripts/linux_graphics.py --graphics-mode dmabuf` for a local release launch, or `python3 scripts/register-linux.py --wayland-compat --graphics-mode dmabuf --update-graphics-mode` to update recognized local desktop entries (including the KDE alias). Refresh the KDE cache with `kbuildsycoca6`. The optional `compositing` profile is an alternative; `system` restores the original inherited environment. No rebuild is needed for this hotfix. See `docs/LINUX-GRAPHICS.md` for qualification and rollback. These workarounds do not fix the underlying WebKitGTK issue.

## KDE window icon compatibility (04.3.2a.1)

If KWin reports `desktopFile: arkhmd` and the registered application is `br.com.arkhtech.arkhmd.desktop`, close ArkhMD, run `python3 scripts/register-linux.py --wayland-compat` and `kbuildsycoca6`, then reopen. This opt-in development workaround adds a hidden `arkhmd.desktop` alias with the same icon and executable, without changing the original entry or advertising a second MIME handler. No rebuild is required. Inspect and remove only the alias to undo; refresh the cache again. Single-instance behavior and the title-bar icon were confirmed by the owner on Arch Linux; other checks and platforms remain pending.

## Visual refinement (04.3.1a)

The four themes are selected from the bottom status bar. Use the circular information button to view the app details and Powered by Arkh-Tech signature. The icon assets are updated without changing native opening or permissions. Run `bash scripts/validate.sh --fix-format` and rebuild release to update the registered executable. The layout and About modal were approved by the owner. Stage 04.3.1b uses the approved green document and white Markdown symbol concept in all icon assets. Native icon validation is pending.

## Updating to Stage 04.3.1

Keep both lockfiles and run `bash scripts/validate.sh --fix-format --no-run`. Build locally with `npm run desktop:build`. Open `./src-tauri/target/release/arkhmd "$PWD/README.md"`; no argument opens the welcome document. Invalid files show an error and the welcome document. The native reader and existing image consent rules are reused.

On Linux, optionally run `python3 scripts/register-linux.py` to register the local binary in the application menu and Dolphin's **Open With**. No sudo, default reader changes or packaging. The `br.com.arkhtech.arkhmd.desktop` file is placed in the `applications` folder under `$XDG_DATA_HOME` or, by default, `~/.local/share`. To remove the registration, inspect and remove only this development entry; do not delete other associations. Keep the binary and icon at the registered paths. Script tests: `python3 -m unittest discover -s tests -p 'test_linux_registration.py'`. At that stage, Windows/macOS integration and single-instance support were future work. See 04.3.2a above for the new behavior.


## Updating to Stage 04.2.4

Apply after 04.2.3. The official HTTP plugin is pinned to 2.10.0, Rust-only. Run `npm run build`, then `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` once to resolve the authorized Cargo.lock change. Review it; run `bash scripts/validate.sh --fix-format`. Test `src-tauri/examples/remote-images-check.md`. HTTPS/443, checked public IPv4, no redirects/proxies, bounded raster downloads, no persistent consent or cache. Cancel or network failure preserves text; remote SVG remains blocked.

## Updating to Stage 04.2.2c

Apply after 04.2.2b and keep both lockfiles. Run `bash scripts/validate.sh --fix-format`. Open `src-tauri/examples/external-links-check.md` and test direct activation, cancel, repeated activation, confirmation, anchors and document switching. The new interaction requires native validation; the reader remains scriptless.

## Updating to Stage 04.2.2b (historical)

Apply after 04.2.2a. Run `npm run build`, then `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` once without `--locked` to resolve the authorized Opener 2.7.3 dependency. Review the Cargo.lock diff; preserve package-lock.json. Run `bash scripts/validate.sh --fix-format`. Open `src-tauri/examples/external-links-check.md`, select a destination in the External links bar, click Open in browser and confirm or cancel the native dialog. Links within the scriptless document still navigate to the copyable catalog, not directly to a browser. No external navigation or automatic requests in the WebView.

## Updating to Stage 04.2.2a (historical)

Apply after the 04.2.1 hotfix. Preserve both lockfiles and run `bash scripts/validate.sh --fix-format`. Open `src-tauri/examples/external-links-check.md`; web links point to copyable destinations in the document without network or browser launch. At that stage, the official Opener plugin had not yet been authorized.

## Updating to Stage 04.2.1

Internal fragment links and heading IDs are processed by Rust. No new dependencies or permissions. Apply the patch, preserve both lockfiles and run `bash scripts/validate.sh --fix-format`. Open `src-tauri/examples/anchors-check.md` to verify native anchor navigation. The owner confirmed Ctrl+O and drop on Arch Linux after Stage 04.1.3.

## Updating to Stage 04.1.3

After applying the patch, run `npm run build` then `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` once without `--locked` to resolve the authorized dialog dependency. Review Cargo.lock changes and run `bash scripts/validate.sh --fix-format`. Keep package-lock.json unchanged. Rust 1.94 or newer is required by the plugin. Native picker and accelerator require manual verification.

## Updating from Stage 03.2

Apply the incremental patch, retain both lockfiles, run the validation commands below and `npm run dev:local`. The new main-window command `render_document` accepts only a name and text, never a filesystem path. Native file-picker and drop behavior must be verified on each platform.

## Updating from Stage 02

No dependency or permission changes in Stage 03. Preserve both lockfiles; run `npm ci` if dependencies are not installed, then the validation commands below and `npm run dev`.

## Updating from Stage 01

Run `npm install` and `cargo check --manifest-path src-tauri/Cargo.toml --all-targets --features custom-protocol` once without `--locked` to resolve the newly pinned dependencies. Review both lockfile diffs; do not delete existing lockfiles or run `cargo update`. Then use the locked validation commands below.

## Development setup

- Rust with Cargo, edition 2024 support, rustfmt and Clippy; the exact validated compiler version is pending.
- Node.js 22.16.0 and npm 10.9.2 (frontend reference versions).
- Tauri CLI 2.13.0; [system prerequisites](https://v2.tauri.app/start/prerequisites/).

For Arch Linux, review the official prerequisites and install the missing packages on a fully updated system:

```sh
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg xdotool
```

First setup only: resolve the lockfiles, review them and add them to Git. The latest source export includes both real lockfiles; if already present, use them unchanged.

```sh
npm install
cargo install tauri-cli --version '=2.13.0' --locked
cargo generate-lockfile --manifest-path src-tauri/Cargo.toml
npm run dev:local
```

## Development startup

Prefer `npm run dev:local` to build the frontend and start a debug window with embedded assets and the existing Cargo lockfile. Close the app and rerun after changes; this mode has no automatic reload. `npm run dev` remains available for conventional development, and `npm run dev:linux:compat` is an optional Linux workaround. `npm run desktop:build` builds the release executable without an installer. No graphics settings are forced. The owner observed successful embedded debug and release startups on Arch Linux; more than five consecutive debug-local launches succeeded. Release repeatability and the root cause remain unverified.

```sh
npm run dev:local
```

Run the complete local validation with `bash scripts/validate.sh --no-run`. Without `--no-run`, the script launches the embedded-assets debug window after all checks pass. Add `--fix-format` only when you explicitly want rustfmt to modify Rust sources. Dependencies must already be installed; the script does not install or update them.

For subsequent installations, use `npm ci` and preserve both lockfiles. See [AGENTS.md](../../AGENTS.md) and [validation notes](../../docs/VALIDATION.md).

```sh
npm run check
npm run build
npm test
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --manifest-path src-tauri/Cargo.toml --locked --all-targets --features custom-protocol
cargo test --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets --features custom-protocol -- -D warnings
```

Browser-only shell preview (native Markdown IPC unavailable): after `npm run build`, run `python3 -m http.server 8080 --bind 127.0.0.1 --directory dist` and open `http://127.0.0.1:8080`. This is a development tool, not an application server requirement.

Stage 04.1.1 revises the open shortcut and native drag-and-drop to keep the viewer on its own pages. Native testing remains pending.

[Roadmap](../../ROADMAP.md) · [Architecture](../../docs/ARCHITECTURE.md) · [License](../../LICENSE)
