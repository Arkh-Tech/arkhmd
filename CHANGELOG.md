# Changelog

## 0.1.0 — Stage 09.6 / Unreleased

- Add GitHub Actions validation matrix for Ubuntu, Windows and macOS, separate RustSec/npm audits, explicit numbered Rust toolchain selection, read-only token permissions, SHA-pinned official actions and tracked manifest/lockfile checks. Run Python regression tools on Linux. Workflows await first hosted execution; no runtime, dependency, lockfile, bundle or version changes, no automatic release.

## 0.1.0 — Stage 09.5 / Unreleased

- Replace historical README feeds with bilingual product presentations, local version/technology/license badges, existing logo, one clearly labeled historical native screenshot and a checklist for current four-theme captures. Preserve V61 README history separately and link current guides, architecture, validation, licenses and changelog. No runtime, dependencies, bundle, lockfile or version changes; no release or cross-platform qualification implied.

## 0.1.0 — Stage 09.4 / Unreleased

- Add Brazilian Portuguese and English user guides with current interface labels, keyboard shortcuts, reading examples, privacy and consent, local history/session/reload behavior, limits and Linux graphics recovery. Link both guides from the READMEs and add documentation consistency checks. No production, translation, dependency, permission, lockfile or version changes. Public release and full native qualification remain pending.

## 0.1.0 — Stage 09.3 / Unreleased

- Consolidate current architecture, module responsibilities, native opening and reader lifecycle; retain historical descriptions explicitly marked as such. Add the 24-command IPC contract, contribution guide and documentation consistency tests. Record reviewed license evidence and outstanding distribution gates. No production, dependency, lockfile, capability or version changes.

## 0.1.0 — Stage 09.2 / Unreleased

- Preserve Apache-2.0 and document preliminary third-party license/provenance review. Add an offline evidence collector for exact locked packages, preserve upstream text candidates and report gaps. Record Syntect embedded grammar and vendored JS/native attribution gates. Full local collection and distribution license review pending; no runtime, dependency, version or lockfile changes.

## 0.1.0 — Stage 09.1.1 / Unreleased

- Record the maintainer-resolved security updates: Ammonia 4.2.5, Pulldown-cmark 0.13.6 and transitive serde_json 1.0.157. Document the cssparser-macros dependency-edge change, updated lockfile hash, local audit results (zero vulnerabilities reported, five Rust maintenance warnings), and pending post-update native qualification. Documentation-only patch on the already updated export; no additional dependency or runtime changes.

## 0.1.0 — Stage 09.1 / Unreleased

- Add offline dependency inventory, explicit audit and local disk-maintenance commands, and preliminary public advisory triage. Full scanner reports and dependency remediation decisions remain pending. No runtime, dependency or lockfile changes.

## 0.1.0 — Stage 08.8 / Unreleased

- Record the five successful native release stress tests and two V55 desktop samples. Consolidate qualification evidence, remaining security risks, and release gates. Documentation only; no runtime, dependency, permission, or version changes. Full native qualification and dependency audit remain pending.

## 0.1.0 — Stage 08.7 / Unreleased

- Add offline stress fixtures, native read boundary tests and opt-in rendering/session stress tests, including repeated logical-budget recovery. Document desktop failure recovery and repeated PSS/CPU measurements. No production runtime, dependency or permission changes; native qualification pending.

## 0.1.0 — Stage 08.6 / Unreleased

- Recheck native file metadata around opening, reject Windows reparse points and Unix multi-link local images. Bound PNG/GIF/WebP structure and reject animations, strengthen remote endpoint and header validation. Add offline fixture and regression tests. No dependency, permission, CSP or configuration format changes; native qualification pending.

## 0.1.0 — Stage 08.5 / Unreleased

- Remove unused legacy Markdown IPC and its permission; retain internal renderer and benchmark. Bound retained finite CSS declarations to one per property. Add security fixture, regression tests, command inventory and native validation plan. Record V52 desktop measurements. No dependency, CSP or sandbox changes; runtime security qualification pending.

## 0.1.0 — Stage 08.4 / Unreleased

- Replace the continuous copy-overlay animation loop with coalesced event updates, a 150 ms scriptless-reader fallback and short motion tracking. Avoid redundant CSSOM writes, stop scheduling while hidden and clean up on replacement. Stop external file checks without an active document or when hidden. Record V51 benchmarks; native CPU/memory qualification pending. No security, Rust or dependency changes.

## 0.1.0 — Stage 08.3 / Unreleased

- Move session payloads on insertion and return only selection success for native openings. Send only a nullable startup warning from the existing initial command; use the existing session snapshot to deliver HTML once during ordinary startup. Preserve limits, consent, resource isolation and the snapshot wire format. Add session-only diagnostics and record V50 benchmark results. Native validation pending.

## 0.1.0 — Stage 08.2 / Unreleased

- Consume Markdown events without a second full event vector, preserve original events on highlighting fallback, and cache only fixed Syntect scope rules. Keep all rendering limits and sanitization unchanged. Record native V49 baseline and add two Rust regression tests; V50 benchmark and native validation pending.

## 0.1.0 — Stage 08.1 / Unreleased

- Add an explicit ignored release-mode Rust renderer benchmark, synthetic fixtures, Linux process-tree RSS/PSS/CPU sampling and manual startup timing. Document reproducible baseline scenarios and limitations. No production behavior, dependencies, permissions or lockfile changes. Native measurements pending.

## 0.1.0 — Stage 07.8 / Unreleased

- Distinguish failed session-policy changes from position checkpoint failures. Retry the requested policy, including opt-in, and pause periodic frontend checkpoints until the policy change is confirmed. Preserve the last confirmed choice; the native close path still follows the on-disk policy. Add regression tests and integrated native qualification checklist. No Rust, IPC, configuration format, dependencies or lockfile changes. Native qualification pending.

## 0.1.0 — Stage 07.7 / Unreleased

- Add opt-in local native reading session checkpoints and startup restoration. Preserve order, active selection and proportional scroll; skip unavailable files with a warning and render without image scopes. Separate session privacy from recent history, save only paths and bounded positions, add three narrow IPC commands. Native qualification pending.

## 0.1.0 — Stage 07.6b / Unreleased

- Add opt-in automatic reload of the active changed Markdown document, persisted in `reload.conf`. Automatic updates are offline and conservatively require manual reload for Markdown images or raw HTML. No repeated attempts after refusal/error for the same detected state. Manual consent and session limits remain intact; native qualification pending.

## 0.1.0 — Stage 07.6a / Unreleased

- Track metadata for native open documents, poll only the active document while available, show a trusted change/missing-file notice and reload explicitly by active ID. Reuse validation and resource consent, keep session identity and budget, restore search and approximate reading position. Automatic reload is deferred to 07.6b; no new dependencies. Native qualification pending.

## 0.1.0 — Stage 07.5 / Unreleased

- Add a bounded local recent-document history in Rust, a trusted welcome panel, reopen by opaque ID, individual removal, clear and persistent opt-out. Preserve native file validation, resource consent, settings, graphics and lockfiles. Five narrow history commands, no new dependencies. Native qualification pending.

## 0.1.0 — Stage 07.4 / Unreleased

- Owner confirmed 07.3 on Arch Linux. Add Linux graphics preferences to Settings > Performance, with explicit save, separate versioned profile, current environment vs saved mode, restart notice and recovery override. Rust applies the selected environment before Tauri via bounded self-exec only when required. Preserve existing desktop registration, theme/zoom, reader isolation and lockfiles. Two finite graphics IPC commands; no new dependencies. Native startup qualification pending.

## 0.1.0 — Stage 07.3 / Unreleased

- Owner confirmed 07.2. Restore and save finite theme/zoom preferences via two narrow Rust IPC commands, serialize writes and coalesce pending changes, report read/write failures and permit retry of writes. Preserve reader isolation, both lockfiles and Linux graphics profiles. Native persistence qualification pending.

## 0.1.0 — Stage 07.2 / Unreleased

- Add a trusted-parent settings dialog with five categories, four theme previews, and a reader zoom slider/reset. Reuse existing session-only presentation controllers and footer state, manage modal focus and defer native document synchronization while a modal is open. No persistence, IPC, Rust changes, dependency changes or graphics profile changes. Owner confirmed 07.1 compilation; native UI qualification pending.

## 0.1.0 — Stage 07.1 / Unreleased

- Add a Rust-only versioned local preferences store for finite theme and zoom values, with bounded reads, typed validation, non-destructive handling of invalid/future schemas and temporary-file replacement. Register the store at Tauri setup; no UI persistence or IPC yet. Preserve lockfiles and graphics profiles. Include the 06.5.1 raw-string syntax hotfix in the required base; native qualification pending.

## 0.1.0 — Stage 06.5 / Unreleased

- Owner confirmed 06.4 on Arch Linux. Improve reader green text and Arkh Light link, list, disclosure and copy-button contrast without changing global theme colors. Add a combined Markdown review fixture, contrast and security configuration checks, and Rust renderer regression tests. Preserve runtime logic, dependencies, lockfiles, permissions and reader isolation. Native validation and full security/performance audit remain pending.

## 0.1.0 — Stage 06.4 / Unreleased

- Owner confirmed GitHub-style alerts after the corrected 06.3 patch. Refine table headers/footers, captions, locally scrollable wide tables, native lists and task glyph spacing, ordinary quotations and allowed semantic HTML across four themes. Scope reader layout to its root article. Preserve alignment, code-copy slots, alert colors, native disclosure, security policy, dependencies and both lockfiles. Native visual qualification pending.

## 0.1.0 — Stage 06.3 / Unreleased

- Render five GitHub-style alert types using typed pulldown-cmark events, finite sanitized classes and local theme-aware CSS. Preserve normal blockquotes, literal code and the reader security boundary. Owner confirmed the 06.2.1 copy hotfix on Arch Linux; native alert qualification pending. No dependency changes.

## 0.1.0 — Hotfix 06.2.1 / Unreleased

- Route code-copy gestures through trusted parent controls aligned to inert reader slots, preserving language labels, selection, search and scriptless isolation. Reject stale clicks, report copy failures and clean up on reader replacement. No new permissions or dependencies. Native clipboard qualification pending.

## 0.1.0 — Stage 06.2 / Unreleased

- Add canonical declared-language labels in the existing code-copy header, including plain fallback. Restrict code classes to finite language metadata, keep labels outside searchable/copied content, and preserve syntax colors, security boundaries, dependencies and lockfiles. Native qualification pending.

## 0.1.0 — Stage 06.1 / Unreleased

- Add authorized pinned Syntect 5.3.0 with bundled syntaxes and fancy-regex, bounded offline coloring of fenced code, and finite syntax classes sanitized by Ammonia. Plain-text fallback preserves code. Add four color palettes, tests and a syntax fixture; no new IPC, reader scripts or changes to graphics profiles. Cargo resolution and native qualification pending.

## 0.1.0 — Stage 05.5 / Unreleased

- Record owner confirmation of stages 05.3c, 05.3c.1 and 05.4 on Arch Linux. Disable the WebView inspector explicitly through the main window configuration, leaving the native context menu and clipboard behavior intact by design.
- Restore keyboard focus to the selected outline entry after switching documents; announce the document count and improve focus visibility and shortcut labels. Preserve native accelerators, reader isolation, graphics profiles, dependencies and lockfiles. Native validation remains pending.

## 0.1.0 — Hotfix 05.3c.1 / Unreleased

- Add opt-in Linux launch profiles for WebKitGTK DMA-BUF and compositing workarounds, with safe explicit migration of generated local desktop entries and their KDE alias. Keep system defaults, native startup arguments, dependencies and renderer unchanged. Owner confirmed both manual workarounds; registered launch and native stability remain to be qualified.

## 0.1.0 — Stage 05.4 / Unreleased

- Add trusted-parent Copy buttons for rendered code blocks, with plain-text copying, success/failure feedback, bounded controls and cleanup on document switch. Preserve native text selection, search highlights and scriptless reader; no new Rust, IPC, permissions or dependencies. Actual native clipboard behavior remains to be qualified.

## 0.1.0 — Stage 05.3c / Unreleased

- Record owner approval of scrollbar refinement 05.3b.1. Preserve per-document scroll, disclosure state and search term, visibility and selected occurrence when switching. Recompute search highlights without automatic scrolling on restoration; explicit heading navigation takes precedence. Remove state on close. Global zoom/theme unchanged; no Rust, IPC, permission or dependency changes. Native qualification pending.

## 0.1.0 — Hotfix 05.3b.1 / Unreleased

- Record owner approval of the document session and panel on Arch Linux. Align the document panel scrollbar with the right divider while retaining the document controls and content insets at both layout widths. CSS-only runtime change; native visual confirmation pending.

## 0.1.0 — Stage 05.3b / Unreleased

- Add Documents sidebar with expandable outlines, active selection, duplicate-name identifiers and per-document Close action; use one active reader, return to welcome when empty.
- Add three explicitly authorized session-only IPC commands and stable non-reused IDs, release stored payload on closing, and synchronize native notifications with an authoritative Rust snapshot. Preserve sandbox, CSP, dependencies and lockfiles.
- Per-document reading position and search state remain Stage 05.3c. Native qualification pending.

## 0.1.0 — Stage 05.3a / Unreleased

- Record owner confirmation of native zoom shortcuts on Arch Linux after the local patch generator.
- Add a bounded in-memory Rust session of native file snapshots, keyed by validated canonical path; reuse existing native open and startup flows to select an already opened document without re-reading or fetching resources. Preserve each document’s HTML and link catalog independently.
- Keep the current single-reader UI, existing IPC and both lockfiles. The document panel and closing controls remain Stage 05.3b; per-document scroll restoration remains 05.3c. Provisional limits and native qualification are documented.

## 0.1.0 — Hotfix 05.2.2 / Unreleased

- Route reader zoom through native View menu accelerators instead of DOM keydown, addressing shortcuts lost when the reader has focus. Keep existing zoom controls and security boundaries; native qualification pending.

## 0.1.0 — Hotfix 05.2.1 / Unreleased

- Harden repeated text zoom using explicit CSS font sizes and synchronization with the active iframe document. Extend regression coverage for repeated changes and reader replacement. Native failure reported by owner has not been reproduced in this environment; qualification pending.

## 0.1.0 — Stage 05.2 / Unreleased

- Record owner confirmation of 05.1.1 on Arch Linux. Add reader-only text scaling (80–160%, steps of 10%, reset to 100%) via status bar controls and Ctrl/Cmd shortcuts delivered by the WebView. Retain scale during the session, approximate scroll progress, search marks and themes. No Rust, IPC, dependency or lockfile changes; native qualification pending.

## 0.1.0 — Hotfix 05.1.1 / Unreleased

- Record owner confirmation of Stage 05.1 on Arch Linux. Toggle the search bar with the toolbar button or native Find shortcut; reuse existing close/reset behavior and preserve the query in the session. Add simulated-event regression coverage; native hotfix qualification pending.

## 0.1.0 — Stage 05.1 / Unreleased

- Record owner confirmation of Stage 04.3.2c on Arch Linux; resume development with document search.
- Add Rust literal Unicode lowercase matching over rendered text blocks and bounded UTF-16 ranges; one specific search command, no filesystem/network access or dependencies.
- Add native Find accelerator, search bar, match counter, next/previous navigation, highlighting and stale-result invalidation in the trusted parent. Retain scriptless reader and both lockfiles.
- Add search fixture and regression tests. Native compilation and qualification pending. Document panel replaces horizontal tabs in the Stage 05.3 plan.

## 0.1.0 — Stage 04.3.2c / Unreleased

- Record owner confirmation of the Stage 04.3.2b Arch Linux regression checklist. Windows/macOS native qualification remains pending.
- Declare future bundle associations for `.md` and `.markdown` only, with MIME `text/markdown` and macOS alternate viewer role. Reference existing Markdown UTIs without exporting a new type. Keep bundling disabled and the existing Linux registration untouched.
- Add configuration regression checks and a package-association qualification plan. No installer, publication, changes to defaults, dependency updates, or runtime changes in this stage. Review generated desktop entries, Windows association ownership and macOS document types before enabling bundling in Stage 10.

## 0.1.0 — Stage 04.3.2b / Unreleased

- Record owner confirmation of the KDE title-bar icon after the compatibility alias. Use the latest 85-file export with the resolved Single Instance lockfile.
- Route macOS Launch Services file URLs through `RunEvent::Opened` and the existing bounded native launch flow; accept a single local file URL, reject remote URLs and ambiguous requests. Reject drive-relative and root-relative Windows launch arguments consistently on first and subsequent launches.
- Preserve both lockfiles, frontend, Linux registration, icon assets, permissions and bundle configuration. Add Rust parser tests, static integration checks and native platform validation procedures. Rust compilation and Windows/macOS native validation remain pending; file associations for packages are deferred to 04.3.2c.

## 0.1.0 — Stage 04.3.2a.1 / Unreleased

- Record owner confirmation of single-instance behavior on Arch Linux. Add opt-in hidden Linux desktop alias matching the KWin-reported `arkhmd` identity without changing the existing launcher, MIME associations, application code or dependencies. Native icon validation pending.

## 0.1.0 — Stage 04.3.2a / Unreleased

- Add the approved Rust-only Single Instance plugin pinned to 2.5.4 on Linux, Windows and macOS. Reuse the native reader and image consent for a forwarded document; resolve relative paths against the sender cwd and restore/focus the existing window when supported. Bound startup and display deferral, reject concurrent native reads with an error.
- Enable GTK application ID to match the existing Linux desktop entry and correct the native window icon association. Icon artwork, permissions, CSP, package-lock.json and previous dependency pins unchanged. Cargo.lock resolution, native validation and Windows/macOS integration remain pending.

## 0.1.0 — Stage 04.3.1b / Unreleased

- Record owner approval of the 04.3.1a layout and About modal, and the first icon concept: green document, folded corner and white Markdown M/down-arrow on a dark-green rounded square. Replace the SVG and regenerate PNG, ICO and ICNS assets; no application code, dependencies or configuration changed. Native icon validation pending.

## 0.1.0 — Stage 04.3.1a / Unreleased

- Move theme selection to the status bar and add an information modal with Powered by Arkh-Tech branding and the existing confirmed institutional link. Refresh the application icon assets.
- Preserve the Stage 04.3.1 startup path, all native code, permissions, dependencies and lockfiles. Owner confirmed Stage 04.3.1 on Arch; visual/native validation pending.

## 0.1.0 — Stage 04.3.1 / Unreleased

- Record owner confirmation of remote raster image support on Arch Linux.
- Accept one explicit process launch path in Rust; reuse native validation, rendering and image consent. Return the initial document directly through the existing pathless IPC, with welcome and an error on failure.
- Add an opt-in per-user Linux desktop registration script using the locally built release binary, with no default association changes. Add launch parsing, response and registration tests. No new dependencies or capabilities. Native validation and other platform integrations remain pending.

## 0.1.0 — Stage 04.2.4 / Unreleased

- Record owner confirmation of local image behavior on Arch Linux. Add authorized HTTP 2.10.0 Rust re-export with TLS/blocking features only, no plugin IPC registration.
- Discover remote image domains without network, require native consent per opening, pin checked public IPv4 addresses, disallow redirects and proxies, bound raster responses and embed only generated data URLs. Preserve local scope, UI, CSP and capabilities.
- Add offline policy tests and a remote image fixture. Cargo.lock resolution, Rust/native and live network validation pending.

## 0.1.0 — Stage 04.2.3 / Unreleased

- Record owner confirmation of the direct external-link confirmation in 04.2.2c on Arch Linux.
- Render native selections and drops entirely in Rust before delivering escaped HTML and the URL catalog to the trusted frontend. The pathless IPC remains available without a local resource scope.
- Resolve explicitly authorized relative PNG, JPEG, GIF and static WebP images under the selected document directory. Check path components, canonical containment, raster headers and byte/pixel/reference budgets. Preserve alternative text and bounded HTML dimensions; remote images, SVG and arbitrary input data URLs stay blocked.
- Permit generated data images in the scriptless reader CSP only; keep plugin capabilities, dependency pins and both lockfiles unchanged. Add local image fixtures and regression tests. Native build and image rendering require validation.

## 0.1.0 — Stage 04.2.2c / Unreleased

- Remove the persistent external links toolbar. Route the current reader fragment to the existing Rust confirmation using the trusted parent; preserve the scriptless iframe and all capabilities.
- Keep the copyable catalog as a fallback if fragment rearming fails; no new dependencies. Owner confirmed Stage 04.2.2b on Arch; the new interaction requires native validation.

## 0.1.0 — Stage 04.2.2b / Unreleased

- Add authorized official Rust Opener 2.7.3 with automatic JavaScript injection disabled; no generic plugin capabilities or npm bindings.
- Return sanitized HTML and the validated URL catalog together; add a trusted destination selector with explicit native confirmation and a narrow Rust IPC command. Keep fragment links, scriptless reader and navigation guard.
- Cargo.lock resolution, Rust tests and native browser launch pending.

## 0.1.0 — Stage 04.2.2a / Unreleased

- Record owner confirmation of build and internal anchors after the 04.2.1 iterator hotfix.
- Validate absolute HTTP/HTTPS destinations in Rust, rewrite links to local fragments and provide a bounded, deduplicated, escaped catalog of copyable addresses. No browser opening, network, new runtime scripts, permissions or dependencies. Native validation pending.

## 0.1.0 — Stage 04.2.1 / Unreleased

- Generate Markdown heading IDs and validate same-document fragment links in Rust, including percent-encoded Unicode and repeated Markdown headings. Prefix allowed HTML anchor IDs. No scripts, new IPC, permissions or dependencies.
- Style internal links with CSS and add an anchor fixture. External links and images remain blocked. Native navigation and Rust tests pending.
- Record owner confirmation of Ctrl+O and native drop after 04.1.3; retain other validation caveats.

## 0.1.0 — Stage 04.1.3 / Unreleased

- Add official pinned Rust dialog plugin 2.9.0; use a native File menu accelerator and the same picker from the toolbar. No global shortcut or plugin filesystem permission. Native validation pending.
- Retain the Stage 04.1.2 window drop handler and scriptless reader. Update development standard and local patch formatting guidance. Cargo.lock resolution pending.

## 0.1.0 — Stage 04.1.1 / Unreleased

- Attempt to fix native file drop navigation and the open keyboard shortcut; use native drop events, bounded UTF-8 reads and a navigation guard. No new dependencies or IPC permissions.
- Capture the shortcut in the focused document, use a local file picker with fallback, preserve the scriptless reader and existing Markdown pipeline. Native regression testing pending.

## 0.1.0 — Stage 04.1 / Unreleased

- Add a fail-fast Bash validation helper for frontend, locked Rust checks, formatting, tests, Clippy and optional embedded debug startup; no dependency or application changes.

- Open explicitly selected Markdown files through the WebView file picker, keyboard shortcut or HTML file drop; validate UTF-8, extension and byte limits.
- Render selected text through the existing sanitizer and scriptless reader; preserve the current document on read/render errors.
- Add only the `allow-render-document` application command permission, with no path or filesystem API; both lockfiles and all pins unchanged.
- Update welcome document and development standard; native validation pending. Images, navigable links and OS integration deferred to subsequent Stage 04 increments.

## 0.1.0 — Stage 03.2 / Unreleased

- Add `npm run dev:local` for embedded-assets debug startup, using the existing locked Cargo resolution. No HTTP development server or forced graphics flags.
- Preserve conventional development, optional Linux compatibility and release build commands. No dependency or security changes.
- Record more than five successful debug-local starts on the owner’s Arch Linux; repeated release starts and root cause remain unverified.

## 0.1.0 — Stage 03.1 / Unreleased

- Preserve the Tauri JavaScript module tree during frontend builds instead of copying only core.js.
- Add an opt-in Linux development command disabling WebKitGTK compositing; no global or release settings changed.
- Distinguish Markdown IPC errors from reader frame errors in the startup message. Native verification pending.

## 0.1.0 — Stage 03 / Unreleased

- Dedicated document header, refined toolbar and consistent reading-only status.
- Responsive outline with section count, active section indicator and accessible close control; Escape closes the outline while focused inside it.
- Refined reader typography, striped table rows and keyboard-focusable scrollable code and tables.
- Four existing themes and provisional icon retained. No changes to dependency pins, permissions, native code or document security policy.
- Four additional outline logic tests; native and visual validation pending.

## 0.1.0 — Stage 02 / Unreleased

- Rust Markdown renderer with pinned pulldown-cmark and Ammonia; selected GFM extensions, safe HTML and restricted presentation styles.
- Bundled Markdown example, generated outline and theme-aware scriptless frame.
- Narrow example-only IPC command; no filesystem, network or editing capabilities.
- Rust security regression tests and frontend presentation tests. Native validation and lockfile resolution pending.

## 0.1.0 — Stage 01 / Unreleased

- Initial independent Rust/Tauri project with pinned direct dependencies.
- Static read-only UI demonstration with four themes, sidebar, sample navigation and HTML details.
- Original provisional icon, restrictive initial CSP and empty capability; no external content loading or file access.
- Bilingual documentation, development standard, roadmap and frontend tests.
- Pending: real lockfiles, native compilation, platform validation, Markdown rendering and file opening.
