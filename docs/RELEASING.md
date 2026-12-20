# Releasing Passyble for Windows

Each release has two installers of Passyble (the product name; the executable is still `Pass.exe`, see
Core/desktop-app/README.md):

* `Passyble_<version>_x64-setup.exe`: NSIS, per user, no admin rights. What users download, and the
  only installer the in-app updater installs (`latest.json` points at it).
* `Passyble_<version>_x64_en-US.msi`: WiX, per machine (`C:\Program Files\Passyble`, admin), for IT
  deployment. MSI installs don't update themselves: deploy the next version's MSI (see [The
  MSI](#the-msi-it-deployment)).

Releases are built by hand on a Windows PC, from this repository (PassybleWindows) with PassybleCore,
PassybleMacOS, PassybleLinux and PassybleExtension checked out next to it, and published on a **public** repository,
`sensyble/pass-releases`, which the in-app updater (and anyone downloading the installer) fetches without a
token; it holds releases only, separate from the source repositories. The installed app asks

```
https://github.com/sensyble/pass-releases/releases/latest/download/latest.json
```

once a minute after start and then daily (Settings → About → Check for updates automatically), and
installs only an installer whose minisign signature matches the public key in
`Core/desktop-app/src-tauri/tauri.conf.json` (`plugins.updater.pubkey`) **and** names, in its signed
trusted comment, the version `latest.json` announces (`plugins.updater.requireSignedVersion`). The
manifest itself isn't signed; without that check whoever controls it could pair `"version": "99.0.0"`
with an older, genuinely signed but vulnerable installer and downgrade everyone. The updater only
offers versions higher than the installed one (`allowDowngrades` stays off).

**Fail closed.** `updates.rs` turns updates off altogether (no checks, nothing to install; Settings
says "Updates are turned off in this build") unless `plugins.updater` has a well-formed minisign
public key, `requireSignedVersion: true`, and none of `allowDowngrades`,
`dangerousInsecureTransportProtocol`, `dangerousAcceptInvalidCerts`,
`dangerousAcceptInvalidHostnames`. A placeholder key therefore can't ship a working updater. The
app refuses an installer whose signature isn't by that key or doesn't carry the version, so check
that before publishing (step 4 below).

Whoever holds the private key (and its password) can push code to every installed Passyble, i.e. read
every vault the moment it is unlocked. Treat it like that: see [Protecting the signing
key](#protecting-the-signing-key).

## Cutting a release

The steps below run on the release PC, by hand. The same installers can also be built and signed by GitHub Actions
(see [Automated build and code signing](#automated-build-and-code-signing)); the updater signature (step 3's `.sig`)
and publishing stay manual. The signing key, its
password and (optionally) the code-signing certificate and Google client are set up once, see
[One-time setup](#one-time-setup).

1. **Bump the version** in `Core/desktop-app/src-tauri/Cargo.toml` (`[workspace.package] version = "0.2.0"`). It is
   the single source of truth: `tauri.conf.json` has no `version`, so Tauri uses the crate's,
   which inherits the workspace one (the installers are `Passyble_0.2.0_x64-setup.exe` and
   `Passyble_0.2.0_x64_en-US.msi`, Settings → About shows `Passyble 0.2.0`). Run `cargo check -p pass-desktop` there so its `Cargo.lock` follows, and commit in PassybleCore.
   Versions must go up (semver): the updater only offers a higher version than the installed one.
2. **Check the tree**: be on `main` with everything committed and the commit pushed (a release is
   built from a commit on `main` only), and run the tests (`scripts\cargo-low.cmd test` here and in
   PassybleCore, `npm test` in PassybleExtension). Check that `cargo metadata --locked --format-version 1`
   succeeds in `Core\desktop-app\src-tauri` (`Cargo.lock` is current; the build uses exactly the locked dependencies) and that
   `plugins.updater.requireSignedVersion` is `true` in `Core/desktop-app/src-tauri/tauri.conf.json`.
   The tag is `v` + the version and is created on `sensyble/pass-releases` by step 6, not in these repositories.
3. **Build and sign.** First see which updater key signs this release: `signWith` in
   `Core/scripts/updater-signing.json` (see [Changing the key](#changing-the-key)). `"previous"` means the key the
   installed apps trust from before the last key change; `"current"` means the key whose public key is in
   `tauri.conf.json`. In PowerShell, from the folder that holds the sibling repositories, set the secrets for this
   shell only, with the key file and password of that key:

   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "<path to the updater key file>" -Raw
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Read-Host "Key password"
   # optional, both or neither (Google Drive; or use Core\desktop-app\src-tauri\google-oauth.env):
   $env:PASS_GOOGLE_CLIENT_ID = "..."; $env:PASS_GOOGLE_CLIENT_SECRET = "..."
   # optional code signing: see "Code signing (Authenticode) and SmartScreen"
   cd Core\desktop-app\src-tauri
   npx --yes @tauri-apps/cli@2.13.0 build --config tauri.bundle.conf.json --config tauri.release.conf.json
   # with a certificate, add:  --config $env:TEMP\tauri.codesign.conf.json
   ```

   `tauri.bundle.conf.json` adds the native host sidecar, the extension and the passkey provider package
   files (`Windows/installer/before-bundle.ps1`); `tauri.release.conf.json` adds the updater `.sig` files. The
   CLI version is exact on purpose (2.11.5 or later writes the version into the signature, which the app
   requires). It writes, under `Core\desktop-app\src-tauri\target\release\` (its own Cargo workspace):
   `bundle\nsis\Passyble_0.2.0_x64-setup.exe` and its `.sig`, `bundle\msi\Passyble_0.2.0_x64_en-US.msi`,
   and the passkey package files in `package\`.
4. **Check the result** before publishing, from `Core\desktop-app\src-tauri`:

   ```powershell
   $version = "0.2.0"
   $setup = "Passyble_${version}_x64-setup.exe"; $msi = "Passyble_${version}_x64_en-US.msi"
   $conf = Get-Content tauri.conf.json -Raw | ConvertFrom-Json
   $signing = Get-Content ..\..\scripts\updater-signing.json -Raw | ConvertFrom-Json
   $signPub = if ($signing.signWith -eq "previous") { $signing.previousPubkey } else { $conf.plugins.updater.pubkey }
   $pubRaw = [Convert]::FromBase64String(([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($signPub)) -split "`n")[1].Trim())
   $keyId = [BitConverter]::ToString($pubRaw, 2, 8)          # the key id that signs this release
   if (-not (Test-Path "target/release/bundle/msi/$msi")) { throw "No MSI" }
   $lines = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String((Get-Content "target/release/bundle/nsis/$setup.sig" -Raw).Trim())) -split "`n"
   $sigRaw = [Convert]::FromBase64String($lines[1].Trim())
   if ($sigRaw.Length -ne 74) { throw "Malformed updater signature" }
   if ([BitConverter]::ToString($sigRaw, 2, 8) -ne $keyId) { throw "Signed with another key than signWith ($($signing.signWith)) says" }
   $fields = $lines[2].Trim() -replace '^trusted comment: ', '' -split "`t"
   if ($fields -notcontains "version:$version" -or $fields -notcontains "file:$setup") { throw "Signature doesn't name $setup version $version" }
   ```

   With a certificate also check `Get-AuthenticodeSignature` is `Valid` for the setup and the MSI. Then
   the passkey provider package (`target/release/package/AppxManifest.xml` exists; with a
   certificate also a validly signed `Passyble.msix`):

   ```powershell
   target\release\Pass.exe --passkey-setup status | ConvertFrom-Json   # package_files must be true (signed_package with a certificate)
   ```

   If `Pass.exe` doesn't start, check `PASSYBLE_PACKAGE_PUBLISHER`. Do not publish if any check fails.
5. **Write `latest.json`** (still in `Core\desktop-app\src-tauri`), pointing at the NSIS setup (not the MSI: per-user
   installs update to the setup, MSI installs don't update themselves). Use Core's `scripts/release-feed.mjs`: it
   checks the signature file (by the key `signWith` names) and the version, and keeps the other platforms' entries, because Windows, Linux
   (AppImage) and, once its updater is on, macOS all read this one file:

   ```powershell
   $b = "target\release\bundle"
   node ..\..\scripts\release-feed.mjs --feed "$b\latest.json" --version $version --platform windows-x86_64 `
     --file "$b\nsis\$setup" --notes (Get-Content "docs\release-notes\$version-feed.txt" -Raw)
   ```

   Start from an empty feed for each new version (the script refuses a feed of another version). When the Linux
   or macOS build of the same version is done later on its own machine, it adds its entry to this same file and
   uploads it again (`gh release upload "v$version" latest.json --clobber --repo sensyble/pass-releases`); see
   Linux/README.md, "Release builds and the update feed", and macOS/README.md, "Updates". Never upload a
   Windows-only feed over one that already has the Linux entry: AppImage users would stop getting updates.

   The first ~280 characters of `notes` show in Settings next to "Version 0.2.0 available", with a
   **What's new** link to the release page.
   The notes for each version are kept in `docs/release-notes/` (`<version>-feed.txt` for the feed, `<version>.md`
   for the release page, `android-<version>.md` and `extension-<version>.md` for the Play listing and the
   extension stores). Write them before building; "Passyble $version." is only for test builds.
6. **Publish** on the public `sensyble/pass-releases` as a **draft** first (the updater can't see
   drafts). `--target main` creates the tag there from its own `main`, since this repository's
   commits don't exist there. This needs `gh auth login` as a maintainer of that repository.

   ```powershell
   gh release create "v$version" --repo sensyble/pass-releases --target main --draft --title "Passyble $version" `
     --notes "Passyble for Windows $version. Download the x64-setup.exe and run it (installs for your Windows account, no admin needed). Already installed? It finds this update by itself: Settings, About. IT deployment: the x64_en-US.msi installs for all users (Program Files, needs admin); update it by deploying the next MSI." `
     "$b\nsis\$setup" "$b\nsis\$setup.sig" "$b\msi\$msi" "$b\msi\$msi.sig" "$b\latest.json"
   ```

   Look at the draft on GitHub (edit the notes if you like), then publish it and mark it latest:

   ```powershell
   gh release edit "v$version" --repo sensyble/pass-releases --draft=false --latest
   ```

   If something is wrong, delete the draft (`gh release delete "v$version" --repo sensyble/pass-releases
   --cleanup-tag`), fix, and run again.

   **Only one release is "latest".** The installed app reads `releases/latest/download/latest.json`, so the
   latest release must always carry the Windows setup, its `.sig` and `latest.json`. Put the other platforms'
   files (Linux, Android, the extension zip, the server binaries) into this same release (`gh release upload
   "v$version" ... --repo sensyble/pass-releases`), or publish a separate release with `--latest=false`. If a
   release without them is marked latest, Windows installs stop finding updates until that is fixed.
7. **Point passyble.com at it.** The download buttons go to `passyble.com/dl/...`, which redirects to files
   of one pinned release. Once every file is published, replace the old version with the new one in
   `Website/deploy/downloads.conf` and `Website/_redirects`, commit, and redeploy passyble.com.
   The file names each link expects are in Website/README.md, "Downloads".

A release that is published can't be "unreleased" for clients that already updated; to undo a bad
release, publish a fixed higher version.

## One-time setup

### 1. The public releases repository

Create `sensyble/pass-releases` as a **public** repository **with a README** (so it has a `main`
branch: each release tag is created there from `main`, since this repository's commits don't
exist there). Nothing else goes in it.

### 2. Secrets on the release PC

Nothing is stored on GitHub. The release PC holds:

| what | value |
|---|---|
| updater private key | the key file (see below). Its password is **required**: Tauri refuses to sign without one |
| GitHub access | `gh auth login` as someone with write access to `sensyble/pass-releases` (creates releases and tags, uploads files) |
| code-signing certificate *(optional)* | an Authenticode certificate (`.pfx`) imported into `Cert:\CurrentUser\My`; see "Code signing (Authenticode) and SmartScreen" for the extra Tauri config and the variables to set |
| `PASS_GOOGLE_CLIENT_ID` *(optional)* | the Google OAuth **Desktop** client ID, compiled into `Pass.exe` so the released app offers Google Drive backup and sync ([Core/docs/GOOGLE_DRIVE.md](https://github.com/sensyble/PassybleCore/blob/main/docs/GOOGLE_DRIVE.md)) |
| `PASS_GOOGLE_CLIENT_SECRET` *(optional)* | that client's secret. Set both or neither: the build fails if only the ID is set. It isn't confidential (it ends up in the binary, and Google says so for installed apps), but Google's token endpoint requires it |

Set the two `PASS_GOOGLE_*` values as environment variables or in the git-ignored
`Core/desktop-app/src-tauri/google-oauth.env`. Without them the build still succeeds, but the
installer has **no Google option** (the build prints a warning). They are read by
`Core/desktop-app/src-tauri/build.rs` at build time.

Protect `main` of every repository (require a pull request with an approving review, block force
pushes), and on `sensyble/pass-releases` give write access only to the release maintainers and
protect `main` there too (the release tags are created from it). Enable 2FA for everyone with
access to any of these repositories.

### 3. The updater signing key

The public key in `tauri.conf.json` (`plugins.updater.pubkey`, minisign key id `32E88E251FC92597`)
belongs to the maintainers' updater signing key, made with `tauri signer generate`. The private key and
its password are held by the release maintainers, outside every repository, and are never committed, printed or
shared. The key must always have a long random password: a key without one is a file any malware on that PC can
copy and sign "updates" with.

`Core/scripts/updater-signing.json` says which key signs the next release (`signWith`) and holds the
public key of the key before the current one (`previousPubkey`, key id `8B5F06F15D1B1324`). Core's
`scripts/release-feed.mjs` and the check in step 4 refuse a signature by the other key.

#### Changing the key

An installed copy only accepts an update signed by the key whose public key it embeds. So a new key
takes two releases:

* **Release N** embeds the new public key and is **signed with the previous key**, which every installed
  copy still trusts (`signWith: "previous"`).
* **Release N+1 and every later one** is signed with the new key (`signWith: "current"`). Copies that
  installed release N trust only the new key from then on.

Copies older than N that skip N can't install N+1 (it is signed with a key they don't trust); their
users have to download the installer by hand. So leave release N as the latest for a while (the app
checks daily) before publishing N+1.

The steps:

1. On a trusted PC (ideally offline or a fresh account), generate a key with a long random
   password (from Passyble's generator):

   ```powershell
   npx --yes @tauri-apps/cli@2.13.0 signer generate -w "<path to the new key file>" -f   # asks for the password
   ```

   or `cargo tauri signer generate …` with tauri-cli 2.11.5 or later.
2. In `Core/scripts/updater-signing.json`, set `previousPubkey` to the current `plugins.updater.pubkey`
   and `signWith` to `"previous"`. Then paste the whole contents of the `.pub` file written next to the new
   key (one base64 line) into `plugins.updater.pubkey` and into `PUBKEY` in the `updates.rs` tests (with its
   key id), and the new key id into `KEY_ID` (and the old one into `PREVIOUS_KEY_ID`) in
   `Core/scripts/test/release-feed.test.mjs`. Run the `updates.rs` tests on Windows (`cargo test -p
   pass-desktop updates`; `the_shipped_config_enables_updates` checks the key) and `node --test
   scripts/test/*.test.mjs` in Core, and commit.
3. Release N as usual, signed with the **previous** key and its password.
4. After release N is out, set `signWith` to `"current"` in `Core/scripts/updater-signing.json` and
   commit. Release N+1 and every later one is signed with the new key and its password.
5. Keep the private key file on the release PC only, and back the key file and its password up
   **separately** (e.g. the key file in one Passyble vault entry, the password in another vault or on
   paper in a safe). It is needed for every release and for signing a local test build. If the key or
   password is lost, installed copies can't be updated any more (users would have to download a new
   installer by hand). If it leaks, change it right away (as above: release N signed with the old key
   carrying the new public key) and assume an attacker can ship updates until every user has that
   release. Keep the previous key until release N+1 is out, then retire it.

#### Protecting the signing key

* It is only used on the release PC. Keep that PC clean and use the key's password every time.
* Everything that runs during the build runs with the key in its environment. That includes every
  build script and proc-macro of every crate in `Cargo.lock` and the npm package
  `@tauri-apps/cli`, so review dependency updates (`Cargo.lock` diffs) as carefully as code, and
  build with `Cargo.lock` as committed (`cargo metadata --locked`).
* Use the same Tauri CLI version every time, at least 2.11.5 (older CLIs don't put the version into
  the signature, and the app would reject the update).

To sign a local build (testing the updater), with tauri-cli **2.11.5 or later** (earlier versions
don't record the version in the signature, which the app requires), with the key whose public key the
installed test build embeds:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "<path to the updater key file>" -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Read-Host "Key password"
cd Core\desktop-app\src-tauri
npx --yes @tauri-apps/cli@2.13.0 build --config tauri.bundle.conf.json --config tauri.release.conf.json
```

## Code signing (Authenticode) and SmartScreen

The updater's minisign signature protects updates. It doesn't help with Windows' own checks: an
installer **without an Authenticode signature** shows "Windows protected your PC" (Microsoft Defender
SmartScreen) on first run, behind **More info → Run anyway**, and browsers may warn about an
uncommon download. Updates through the app are not affected (Passyble runs the installer itself, no
Mark-of-the-Web).

To sign, import the certificate and write the extra Tauri config the build takes with a third `--config`:

```powershell
$cert = Import-PfxCertificate -FilePath cert.pfx -CertStoreLocation Cert:\CurrentUser\My -Password (Read-Host "PFX password" -AsSecureString)
@{ bundle = @{ windows = @{ certificateThumbprint = $cert.Thumbprint; digestAlgorithm = "sha256"
  timestampUrl = "http://timestamp.digicert.com" } } } | ConvertTo-Json -Depth 5 | Set-Content "$env:TEMP\tauri.codesign.conf.json" -Encoding utf8
# the passkey provider package's publisher must be the certificate's subject:
$env:PASSYBLE_PACKAGE_PUBLISHER = $cert.Subject
$env:PASSYBLE_PACKAGE_SIGN_THUMBPRINT = $cert.Thumbprint
```

Set the two variables before building: `build.rs` compiles the publisher into `Pass.exe` and
`Windows/installer/packaging/build-sparse-package.ps1` builds and signs `Passyble.msix` with it. Then
Tauri signs `Pass.exe`, `pass-native-host.exe` and both installers (SHA-256, timestamped); check the
installers' signatures before publishing. The command-line tool `bin\passyble.exe` is a bundle resource, which
Tauri doesn't sign: it is unsigned unless a `signCommand` covers it too (not set up yet). The same certificate signs the
passkey provider's `Passyble.msix` (see "The Windows passkey provider package" below). Without one it builds unsigned. An OV certificate still builds SmartScreen reputation over downloads; an EV
certificate (on a hardware token or a cloud HSM such as Azure Trusted Signing, which needs a
`signCommand` instead of a PFX) is trusted right away. Since 2023 new OV certificates also live on
hardware tokens / HSMs, so in practice this means Azure Trusted Signing (or another cloud HSM) and
a `signCommand` in that config instead of `certificateThumbprint`.

Authenticode is about first installs (and antivirus heuristics). Updates don't depend on it: the
minisign signature covers the whole installer, which contains `Pass.exe` and
`pass-native-host.exe`. Without Authenticode, a user who downloads the installer has nothing but the
HTTPS download from `github.com/sensyble/pass-releases` to tell a genuine installer from a lookalike
on another site, so link only to that page.

## Automated build and code signing

`.github/workflows/build.yml` builds the NSIS setup and the MSI on a GitHub-hosted Windows runner from public
sources only: this repository, PassybleCore, PassybleExtension and PassybleFirefox at the full commit SHAs in its
`env` block, `ci/platform-stubs/` for the macOS and Linux platform crates (see its README), Rust, Node, wasm-bindgen
and the Tauri CLI at fixed versions, and every `Cargo.lock` with `--locked`. It runs on pull requests and pushes to
`main` and uploads the unsigned installers as a workflow artifact.

`.github/workflows/release.yml` (a `v<version>` tag, or by hand) runs that build with the Google Drive client
(repository secrets `PASS_GOOGLE_CLIENT_ID` and `PASS_GOOGLE_CLIENT_SECRET`; without them the app has no Google
option), then, once signing is turned on, sends the installers to SignPath with
`signpath/github-action-submit-signing-request`. SignPath Foundation signs open-source projects for free
(https://signpath.org/terms) with its own certificate (the publisher Windows shows is SignPath Foundation), after a
person approves each request. The signed files are checked (`Get-AuthenticodeSignature`), uploaded as an artifact and,
for a tag, attached to a draft release of this repository.

To cut a signed release:

1. Bump the version in Core (step 1 above), push Core, and set `CORE_REF` (and `EXTENSION_REF`, `FIREFOX_REF` when
   they changed) in `build.yml` to the pushed commits. Commit and push here.
2. Tag: `git tag v0.2.0 && git push origin v0.2.0`. The tag must equal the app version.
3. Approve the signing request in SignPath once the build is done (the workflow waits up to about 5 hours).
4. Download the signed setup from the draft release and make the updater signature from it, on the release PC (the
   Authenticode signature changes the file, so the `.sig` must be made after it):

   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "<path to the updater key file>" -Raw
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Read-Host "Key password"
   npx --yes @tauri-apps/cli@2.13.0 signer sign "Passyble_${version}_x64-setup.exe"
   ```

   Check it with step 4 above, write `latest.json` (step 5), upload both to the draft release, then publish it.

Turning signing on, once SignPath has accepted the project: create the project, its signing policy (manual approval)
and the artifact configuration from `.github/signpath/artifact-configuration.xml`, link the GitHub repository as a
trusted build system, then add the repository variables `SIGNPATH_SIGNING_ENABLED` (`true`),
`SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`,
`SIGNPATH_ARTIFACT_CONFIGURATION_SLUG` and the secret `SIGNPATH_API_TOKEN` (a CI user that may only submit). The
passkey provider's `Passyble.msix` must be signed by the publisher compiled into `Pass.exe`: to sign it with the
SignPath Foundation certificate too, set the repository variable `PASSYBLE_PACKAGE_PUBLISHER` to that certificate's
subject first.

## Testing an update locally

1. Build and install version N (`cargo tauri build …`, run the setup exe).
2. Bump to N+1 and build it **signed** (above).
3. Serve a folder with the installer and a `latest.json`:

   ```json
   {
     "version": "0.2.0",
     "notes": "Test build",
     "pub_date": "2026-10-10T12:00:00Z",
     "platforms": {
       "windows-x86_64": {
         "signature": "<contents of Passyble_0.2.0_x64-setup.exe.sig>",
         "url": "http://127.0.0.1:8080/Passyble_0.2.0_x64-setup.exe"
       }
     }
   }
   ```

   e.g. `python -m http.server 8080` in that folder. **Release builds only accept `https://`
   endpoints** (the updater plugin refuses `http://` outside debug builds, and Passyble doesn't turn on
   `dangerousInsecureTransportProtocol`); with a plain `http://` server, build versions N and N+1
   with `--debug` (still signed, still verified), or serve the folder over HTTPS (e.g. a published release on a
   public test repository, or a local HTTPS server whose certificate Windows trusts).
4. In the installed Passyble's `%APPDATA%\Pass\settings.json` add
   `"update_endpoints": ["http://127.0.0.1:8080/latest.json"]`, restart Passyble, Settings → About →
   **Check now** → **Update and restart**. The signature (key and signed version) is
   still checked against the built-in public key, whatever the endpoint: a test endpoint can't
   install anything that isn't signed with the release key. Remove `update_endpoints` afterwards.
   Also try a `latest.json` whose `version` doesn't match the installer: the download must be
   refused ("didn't have Passyble's signature").

## What the NSIS setup does

Per-user NSIS installer (`bundle.windows.nsis.installMode: currentUser`, no admin rights):

* installs to `%LOCALAPPDATA%\Programs\Passyble` (`Pass.exe`, `pass-native-host.exe`, `uninstall.exe`),
  adds a Start menu shortcut "Passyble" and an entry "Passyble" (publisher Sensyble) in Settings → Apps,
  registers the `pass+server://` URL scheme (HKCU), and offers to start Passyble at the end. The app
  registers the browser native messaging host itself at every start. "Start with Windows" is a switch
  in the app (Settings → Startup; HKCU Run value `Pass`).
* **Command-line tool**: `bin\passyble.exe` (Core/cli, docs/CLI.md in Core), alone in its folder. After
  every install and update the hook runs `Pass.exe --cli-path add`, which appends `<install>\bin` to the
  user's PATH (`HKCU\Environment\Path`, type kept) unless it is there, and tells running programs; new
  terminals find `passyble`. The uninstaller (not an update) runs `--cli-path remove`, which takes out only
  that entry. NSIS never reads or writes PATH itself: its strings are cut at 1024 or 8192 characters.
* **Upgrade from "SenPass" or "Pass"** (installs under the earlier product names:
  `%LOCALAPPDATA%\Programs\SenPass` / `%LOCALAPPDATA%\Programs\Pass`, Apps entry "SenPass" / "Pass",
  `HKCU\...\Uninstall\SenPass` / `...\Uninstall\Pass` with publisher Sensyble): the setup closes the old
  `Pass.exe` and `pass-native-host.exe` (as below), runs the old uninstaller
  silently (files, Start menu and desktop shortcut `SenPass.lnk` / `Pass.lnk`, Apps entry, browser
  registrations; never vaults, settings or Windows Hello data), writes "Start with Windows" again for
  the new folder if it was on, and creates `Passyble.lnk` in the Start menu (and on the desktop) where
  the old install had its shortcut. The browser registrations come back at the app's next start. The
  same happens when an installed SenPass (or Pass) updates itself to Passyble: the update runs this
  setup with `/P /UPDATE /R`, in which Tauri's template creates no shortcuts, hence the hook
  (`installer-hooks.nsh`). An old install in the folder picked for Passyble is overwritten instead and
  only its Apps entry, registry folder and shortcuts are dropped.
* in update mode (run by the app: `/P /UPDATE /R`) it closes Passyble and `pass-native-host.exe`,
  replaces the files with a small progress window and starts Passyble again.
* **Running programs.** Install, update and uninstall first end the install's `Pass.exe`,
  `pass-native-host.exe` (kept running by a browser while the extension is connected),
  `passyble-mcp.exe` (kept running by an AI tool) and `bin\passyble.exe` (a command waiting for its
  approval), matched by full path, without asking; the browser
  extension and the AI tool start them again on their next request. In an update Passyble gets up to
  5 s to quit by itself first. Tauri's own "is it running" check can't do this: it uses Restart
  Manager, which can't shut down these processes since they harden their process DACL
  (`Core/agent/src/harden.rs`), and every setup used to stop with "Failed to kill ...". A file that
  is still in use a few seconds later is renamed to `<exe>.<n>.old` and the new one is written next
  to it; the next install or uninstall deletes those. Only when even that fails does an interactive
  setup ask (Retry / Cancel); silent and passive runs never ask (`PassCloseExe` in
  `installer-hooks.nsh`).
* the uninstaller removes the files, shortcut, URL scheme, the autostart entry, the native
  messaging registrations for Chrome, Edge and Firefox and the Windows passkey provider's
  registrations (`installer-hooks.nsh`). **Your data stays**:
  vaults, settings, Windows Hello unlock data and saved sync passwords. Ticking **Delete the
  application data** also removes `settings.json`, logs and Windows Hello unlock data (and the WebView
  cache); vault files (`*.vault`, also the local copies in `%LOCALAPPDATA%\Pass\vaults`) are never
  deleted, nor are the Credential Manager entries (`com.sensyble.pass.webdav`, `Pass/GoogleDrive/…`).

### Security notes

* **Install folder.** `%LOCALAPPDATA%\Programs\Passyble` belongs to the user, like every per-user
  install: anything running as that user can replace `Pass.exe`, `pass-native-host.exe` (which
  browsers start through the HKCU native messaging registration) or plant a DLL next to them.
  That is no privilege boundary (such malware can read the user's files and keystrokes anyway),
  but it means Passyble can't protect vaults from malware running as the same user. The MSI's
  per-machine install (admin, `Program Files`) closes that gap for the program files, at the cost of
  admin-deployed updates (the per-user browser registration and data stay in the user's profile).
* **"Update and restart"** downloads and verifies first, then saves the vault (if that fails, the
  update stops with an error and nothing is lost), locks it, and runs the installer, which ends
  Passyble. Edits not yet saved in the editor are not part of the vault.
* **Freeze attacks.** Whoever controls `latest.json` (GitHub, or the `pass-releases` token) can't
  install anything unsigned or older, but can keep users on the current version by serving an old
  manifest. Publishing security fixes also in the release notes / website helps users notice.
* **`update_endpoints`** in `settings.json` only changes where the manifest comes from; the key and
  version checks stay. The webview can't set it (`set_settings` doesn't accept it).

## The MSI (IT deployment)

Tauri's WiX template with `bundle.windows.wix` in `tauri.conf.json`: `upgradeCode`
`D4B7ACC3-C438-4E5D-AA8F-EC10FAB82A61` (fixed for good: it is what makes a newer MSI replace an older
one; never change it), language `en-US`.

* `msiexec /i Passyble_<version>_x64_en-US.msi` (or `/qn` for silent deployment, e.g. Intune or Group
  Policy) installs **per machine**, with admin rights, to `C:\Program Files\Passyble` (`Pass.exe`,
  `pass-native-host.exe`, `bin\passyble.exe` with `C:\Program Files\Passyble\bin` added to the system PATH by
  `installer/cli-path.wxs`, removed again on uninstall), a Start menu shortcut "Passyble" for all users and an Apps entry "Passyble"
  (publisher Sensyble), and registers the `pass+server://` URL scheme for all users
  (`HKLM\Software\Classes`; a per-user registration in HKCU, e.g. from an NSIS install, wins). WebView2
  is installed if missing (bootstrapper). The installing admin's HKCU gets Tauri's bookkeeping values
  under `Software\Sensyble\Passyble`.
* Per user, at the app's first start (as for every start): the browser native messaging registration
  (HKCU; the manifests go to `%LOCALAPPDATA%\Pass\native-messaging` because Program Files isn't
  writable), and data in `%APPDATA%\Pass` / `%LOCALAPPDATA%\Pass` as usual.
* **Running programs**: install, upgrade and uninstall end every user's `Pass.exe`,
  `pass-native-host.exe`, `passyble-mcp.exe` and `passyble.exe` first (`util:CloseApplication` in
  `installer/passkey-cleanup.wxs`, by name, as SYSTEM, before the old files are removed), so files
  in use don't need a reboot. In an interactive run Windows Installer may still list them as "in
  use" first; either choice there works.
* **Updates**: a newer MSI with the same upgrade code upgrades in place (major upgrade). The app
  recognises an MSI install (`tauri::utils::platform::bundle_type()` is `msi`, or `Pass.exe` runs
  from Program Files) and never installs updates there: no automatic checks, no dot on Settings, and
  Settings → About says "Managed install. Update with the new MSI." (`updates::managed_install`).
  **Check now** still shows whether a newer version exists. The in-app updater only follows the NSIS
  setup (`latest.json`), so an MSI install can't be "updated" into a per-user copy by accident.
* `msiexec /x` (or Settings → Apps) removes what the MSI installed: the program folder, the Start
  menu shortcut, the `pass+server://` registration and the Apps entry. Per-user state the app
  created stays in each profile: data and vaults, the HKCU native messaging keys (pointing at the
  removed host until Passyble is installed again, which re-registers them at its next start) and the
  "Start with Windows" value (it points at a missing file; Windows skips it). Remove those per user
  with a script if needed.
* Don't install both on one PC: running the NSIS setup where the MSI is installed makes Tauri's NSIS
  setup offer to uninstall the MSI first (it looks for an Apps entry with the same name and
  publisher), which needs admin rights.

## The Windows passkey provider package

Both installers ship the files of Passyble's *package with external location* in
`<install>\package\` (`Core/desktop-app/README.md`, "Windows passkey provider"): `AppxManifest.xml` and
the logos, staged by `Windows/installer/packaging/build-sparse-package.ps1` from
`Windows/installer/before-bundle.ps1` (`tauri.bundle.conf.json`), and checked with MakeAppx. Nothing is
registered at install time: the app registers the package when the user turns on Settings →
Autofill → Windows passkeys. Both uninstallers run `Pass.exe --passkey-setup remove` first (not on
updates), which removes Passyble's passkey authenticator and the package registration.

* **With the code-signing certificate** set `PASSYBLE_PACKAGE_PUBLISHER` (the certificate's subject)
  and `PASSYBLE_PACKAGE_SIGN_THUMBPRINT` before building.
  `build.rs` compiles that publisher into `Pass.exe`'s manifest and the staging script packs
  `package\Passyble.msix` with it and signs it (SHA-256, timestamped). Users can then turn the
  passkey provider on without Developer Mode.
* **Without it** only the loose manifest ships (publisher `CN=Sensyble`) and the passkey provider
  needs Developer Mode on the user's PC.
* Before publishing, check that the staged files are there, that `Pass.exe --passkey-setup status`
  runs (Windows refuses to start an exe whose manifest publisher it considers invalid: check the
  certificate subject) and matches the staged manifest, and, when a certificate is set, that
  `Passyble.msix` is present and validly signed. Don't publish if any of these fails.
* The publisher is part of the package identity. Changing the certificate subject (a renewed
  certificate with another subject, another CA) makes it a different package: after the update,
  Passyble registers the new one at its first start and asks for one more restart ("Restart to
  finish"); the old registration stays until the user removes it
  (`Get-AppxPackage Sensyble.Passyble`). Keep the subject stable.
