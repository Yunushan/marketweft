# Native dependency review

## Upstream GLib

MarketWeft 0.317.0 resolves one registry release of GLib for the Linux desktop, version 0.22.11. Tauri 2.13.0 uses GTK 0.19.0 and WebKitGTK Rust bindings 3.0.0. The Linux application still links the GTK 3 and WebKitGTK 4.1 system libraries. The desktop runtime, CLI and Android workspace backup plugin use the published Tauri 2.13 release family. [Tauri 2.13 release and dependency build](https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.0)

RustSec lists GLib 0.20.0 and later as containing the correction for the variant string-array iterator. The native consumer test reads valid strings in both directions through the same GLib release used by the desktop. The advisory gate checks all registry packages without a backport exception. [RustSec advisory RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html)

```sh
cargo tree --locked --manifest-path apps/desktop/Cargo.toml --target x86_64-unknown-linux-gnu -i glib
cargo test --locked --release --manifest-path apps/desktop/Cargo.toml --test glib_variant_iter
python -B scripts/advisories.py
```

## Earlier GLib backport

MarketWeft 0.316.0 and earlier using Tauri's GLib 0.18 dependency graph selected a verified compatibility backport for the string iterator. The original crate archive SHA-256 was `233daaf6e83ae6a12a52055f568f9d7cf4671dabb78ff9560ab6da230ce00ee5`. The reviewed patched tree SHA-256 was `e8dbbd51b181d6ffc6d5e002bc28334a94760799a200181dedbfc263382076b1`. The final commit before retirement retains the bundled crate, its notices, the original gate and the comparison procedure in Git history. [MarketWeft 0.316 native review](https://github.com/Yunushan/marketweft/blob/240a2680f0fd2693007e64265ee49dac72e61b4c/docs/native-advisories.md) · [Upstream iterator correction](https://github.com/gtk-rs/gtk-rs-core/commit/05dff0ee696f9bcd8617cd48c4b812d046d440cb)

## Other native maintenance notices

The desktop lock includes optional `chrono 0.4.45` through `serde_with`. The default feature tree at the initial review did not activate it. The advisory gate reports upstream maintenance notices and fails on unresolved security findings. Native operating-system libraries and webview runtimes require independent release checks. [RustSec maintenance notice](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
