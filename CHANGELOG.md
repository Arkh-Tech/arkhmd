# Changelog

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
