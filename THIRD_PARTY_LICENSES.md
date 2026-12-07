# ArkhMD — Third-party license review / Revisão de licenças

Status: **evidence collected and triaged, not a completed distribution notice** (0.1.0, stage 09.3).

The ArkhMD project's own code is Apache-2.0; see [LICENSE](LICENSE) and
[NOTICE](NOTICE). Third-party components remain under their own terms. This
index records declared licenses and provenance, not a relicensing of dependencies,
a complete legal review, or an authorization to distribute.

## Initial verified declarations

| Component | Locked version | Declared license | Evidence |
|---|---|---|---|
| Tauri | 2.13.0 | Apache-2.0 OR MIT | [manifest](https://docs.rs/crate/tauri/2.13.0/source/Cargo.toml) |
| Tauri Dialog | 2.9.0 | Apache-2.0 OR MIT | [manifest](https://docs.rs/crate/tauri-plugin-dialog/2.9.0/source/Cargo.toml) |
| Ammonia | 4.2.5 | Apache-2.0 OR MIT | [release documentation](https://docs.rs/crate/ammonia/4.2.5) |
| Pulldown-cmark | 0.13.6 | MIT | [release documentation](https://docs.rs/crate/pulldown-cmark/0.13.6) |
| Syntect (code) | 5.3.0 | MIT | [manifest and acknowledgements](https://docs.rs/crate/syntect/5.3.0) |
| @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT | package-lock.json; build copies ESM modules |
| TypeScript | 5.8.3 | Apache-2.0 | package-lock.json; development compiler |

These are preliminary metadata/documentation checks, not copies of the original
license texts or a choice of alternative license on behalf of the distributor.
Tauri Build, Opener, HTTP, Single Instance and all other Rust packages must be
checked from their exact locally resolved sources, using the procedure in
[docs/LICENSES.md](docs/LICENSES.md). `serde_json` 1.0.157 is included in that
transitive review, not a new direct dependency.

## Embedded assets requiring separate review

- **Syntect 5.3.0 default syntaxes:** the upstream Rust source embeds the
  `default_newlines.packdump` used by ArkhMD. The tag references Sublime Text's
  open-source Packages at commit
  `fa6b8629c95041bf262d4c1dab95c456a0530122`. Its root license grants broad
  permission but explicitly excepts files with their own terms or accompanying
  `-license` files. Review those terms for the actual grammars in the dump;
  do not assume the crate's MIT license covers all of them. See
  [Syntect tag/testdata](https://github.com/trishume/syntect/tree/v5.3.0/testdata),
  [dump loader](https://docs.rs/crate/syntect/5.3.0/source/src/dumps.rs) and
  [pinned Packages license](https://github.com/sublimehq/Packages/blob/fa6b8629c95041bf262d4c1dab95c456a0530122/LICENSE).
  `default-themes` is not requested by ArkhMD; verify feature resolution and
  actual artifacts before excluding assets from the attribution set.
- **Tauri JavaScript:** the build copies ESM modules, including relative imports
  and matching upstream LICENSE/NOTICE files. Inspect the actual installed npm
  package and built tree for bundled helpers (including any tslib code) and
  their original notices; the npm lock alone cannot enumerate vendored code.
- **Project assets:** the source has the ArkhMD logo, derived raster icons, CSS
  themes, system font stacks and synthetic test images. No bundled font file
  was found in the export. Confirm author/provenance of icons, examples and
  third-party snippets before publishing; do not infer ownership from filenames.

## Native components and distribution

WebKitGTK/GTK and other native libraries, WebView2 on Windows, and WebKit on
macOS are not enumerated completely by Cargo/npm. Distinguish system-provided
components from those actually redistributed; review the exact package and
installer contents for each target. No platform-specific release is approved.

## Português

Este é um índice preliminar; as licenças e avisos originais de terceiros devem
ser preservados conforme suas condições. O relatório local da etapa 09.2 coleta
os textos candidatos, mas não confirma compatibilidade legal. Antes de publicar,
revisar os componentes efetivamente distribuídos, completar as atribuições e
incluir os textos exigidos nos artefatos finais. Consulte [o procedimento](docs/LICENSES.md).

Local evidence received: 496 locked external records, 862 candidate files,
34 packages without candidate files. See the collection review and outstanding
obligations in [docs/LICENSES.md](docs/LICENSES.md). This remains a preliminary
index; no complete artifact-specific notice has been produced.
