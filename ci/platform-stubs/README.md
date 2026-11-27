# Platform crate stand-ins for CI

The desktop app (`Core/desktop-app/src-tauri/Cargo.toml`) depends on `pass-macos` (`../../../macOS/platform`)
and `pass-linux` (`../../../Linux/platform`) for `cfg(target_os = "macos")` and `cfg(target_os = "linux")` only.
A Windows build never compiles them, but Cargo still reads the manifest of every path dependency to resolve
`Cargo.lock`, so those folders must exist.

The Passyble-macOS and Passyble-Linux repositories are not public yet. Until they are, the Windows build
workflows (`.github/workflows/build.yml`) copy these stand-ins into `macOS/` and `Linux/` next to the other
checkouts:

* `Cargo.toml` and `platform/Cargo.toml`: exact copies of the real manifests (macOS at
  42f5d5531aa3c34a3023f62f7644393e6e332e44, Linux at db392864ae6a527eb8118e51fff20be381683e21), so `Cargo.lock`
  resolves unchanged with `--locked`.
* `platform/src/lib.rs` (and `platform/build.rs` for macOS): empty. Nothing from them ends up in a Windows
  binary.

When either manifest changes in its repository (a dependency added or bumped), copy it here again; the
`cargo metadata --locked` step of the workflow fails until the copies match Core's `Cargo.lock`. Once the two
repositories are public, check them out at pinned commits instead and delete this folder.
