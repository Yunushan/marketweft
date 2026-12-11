# MarketWeft platform support

A successful web test validates a specific browser, build and host. Producing a native artifact and validating installation, launch, upgrades and normal operation on its target are separate release gates. No signed native distribution is part of this milestone.

The table records 0.9.0 evidence. The `v0.10.0` workflow uses the source from the `v0.9.1` tag as its installer upgrade baseline. [0.9.1 release evidence](verification.md#091-release-readiness)

| Target | Current route / available evidence | Required for official native or operational support |
| --- | --- | --- |
| Browser / installable PWA | Static React app with a Wasm core. On Windows x64, Playwright Chromium, Firefox and WebKit checked the extracted ZIP's terminal, CSV import, offline reload and responsive viewport. Chromium also ran workspace recovery and a multi-tab offline upgrade. | Physical-device PWA installation, upgrades and storage lifecycle acceptance. |
| Windows x64 | The unsigned per-user installer passed native WebView2 CSV import, an in-place 0.8.0-to-0.9.0 upgrade with exact workspace retention, and uninstall preserving a user-created file on Windows Server 2022 hosted CI and a Windows 11 Enterprise Evaluation 26H2 VirtualBox guest (build 26300.9457). [Hosted installer and client test packages](https://github.com/Yunushan/marketweft/actions/runs/48497851757) | Authenticode signing and a Windows client test of the signed installer. |
| Windows ARM64 | Browser route. Experimental native target. | ARM64 WebView2 runtime, native runner and package tests. |
| macOS Apple Silicon / Intel | Hosted macOS 15 runners installed each ad hoc-signed disk image. The native Open panel imported the 0.8.0 fixture and replacing the app at the same path with 0.9.0 preserved the exact OHLCV and EMA preference. [Apple Silicon run](https://github.com/Yunushan/marketweft/actions/runs/48501416446/job/148996369750) · [Intel run](https://github.com/Yunushan/marketweft/actions/runs/48501416446/job/148996369803) | Developer ID signing, notarization and verification of the signed packages. |
| Linux x64 | Ubuntu 24.04 hosted CI verified the unsigned `.deb` installation, native WebKit CSV import, and an in-place 0.8.0 to 0.9.0 upgrade with exact workspace retention. Debian 12 native window and chart rendering observed through AT-SPI. [Ubuntu package run](https://github.com/Yunushan/marketweft/actions/runs/48493120066/job/148968670331) | Signed distribution, broader distribution and runtime coverage, and continued backport maintenance. |
| Linux ARM64 | Browser route. Native toolchain target pending. | ARM64 GTK/WebKit build, launch and package evidence. |
| Android | Responsive browser path. Phone-sized desktop viewport tested. | Physical-device browser/PWA acceptance. Android wrapper project and signing remain future work. |
| iOS / iPadOS | Responsive browser route. | Safari storage/import, installation and device tests. Native wrapper and Apple signing remain future work. |
| FreeBSD / OpenBSD / NetBSD / DragonFly BSD | The complete static browser build uses standard web APIs, with no wrapper or server OS dependency. A BSD user may serve the ZIP's dist/ from any static server or open it on an HTTPS host. | Each BSD/browser combination needs its own offline and import tests. No native BSD wrapper has a release claim. |
| Headless servers | Serve the same dist/ using a static web server. The bundled Node launcher binds loopback. The Node observation package can run without a GUI. | Authenticated MarketWeft headless research service is planned. |
| OCI / Kubernetes / enterprise | A static hosting target is possible. A disposable Linux container exercised the external observation adapter. | Supported images, manifests, configuration, monitoring and restore drills remain planned. |

## Update a portable browser workspace

Export a workspace backup, then serve the complete replacement `dist/` at the same origin. When the terminal reports that an update is ready, close all MarketWeft tabs and reopen the same address. If the previous build predates the notice or remains active after reopening, quit the browser completely before opening the terminal again. Confirm the saved instrument and preferences, then check an offline reload. The open tabs can use their previous cached build until the last tab closes. The update worker verifies the new assets before activating.

[Workspace backup and recovery](workspace-backup.md) · [Release readiness](verification.md#090-release-readiness)

## Verify a Windows 11 x64 client upgrade

Use a disposable Windows 11 x64 account with WebView2, Python 3.11 or later, PowerShell 7 and no installed MarketWeft. Download the `windows-desktop-x64-attempt-*` artifact from a run that includes `windows-client-verification.json` and extract it. From the repository root, set `$PackageDirectory` to the extracted directory and run the fixture. It installs and removes the test packages in that account.

```powershell
$receipt = Get-Content (Join-Path $PackageDirectory 'windows-client-verification.json') -Raw | ConvertFrom-Json
$driver = & scripts/stage_edge_webdriver.ps1 -Architecture x64 -OutputDirectory (Join-Path $env:TEMP 'marketweft-edge-driver')
& scripts/verify_windows_desktop_upgrade.ps1 `
  -Baseline (Join-Path $PackageDirectory $receipt.baseline) `
  -Candidate (Join-Path $PackageDirectory $receipt.candidate) `
  -CandidateBinarySha256 $receipt.candidateBinarySha256 `
  -CandidateRevision $receipt.candidateRevision `
  -Driver $driver -WorkRoot $env:TEMP -RequireClient
```

## Verify publisher-signed native packages

### Prepare packages for signing

Use build artifacts from one successful hosted verification run and check out that run's exact commit. Keep the signing workspace separate from the downloaded artifacts.

- **Windows.** Confirm that `marketweft-desktop.exe` matches `candidateBinarySha256` in `windows-client-verification.json`. Sign and timestamp a copy of the executable through the publisher's Authenticode service, then build the NSIS installer around the signed executable with `python -B scripts/package_desktop_windows.py <signed-executable> --compiler <makensis.exe> --output <output-directory>`. Sign and timestamp the setup executable, then regenerate its `.exe.sha256` sidecar using the SHA-256, two spaces and the setup filename. For the signed upgrade check, pass the signed executable's SHA-256 in place of the unsigned receipt hash.
- **macOS.** On a Mac with the Developer ID Application signing identity in its keychain and a working `notarytool` Keychain profile, run `bash scripts/sign_desktop_macos.sh <candidate.zip> <output.dmg> <signing-identity> <notary-profile>` for each architecture. The script signs the app with hardened runtime, signs and notarizes the DMG, staples its ticket and hashes the final DMG. Use the matching 0.9.1 ZIP for the 0.10.0 upgrade fixture. [Apple notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow)
- **Ubuntu.** Check the candidate `.deb` SHA-256 against the CI sidecar. Use the publisher's protected release key to sign the sidecar with `gpg --local-user <publisher-fingerprint> --detach-sign <candidate.deb.sha256>`. Verify with the public release key on a clean Ubuntu system before running the signed upgrade test.

### Run acceptance on the signed packages

Record the full source revision and SHA-256 of the final signed artifacts. Run installation, native CSV import, and upgrade using those bytes on the intended OS and CPU architecture. The desktop test packages currently exercise the install path before publisher signing.

| Distribution | Evidence for acceptance |
| --- | --- |
| Windows installer | Verify the installer and installed executable using the Default Authenticode Verification Policy. Run the client fixture with the signed package, signed executable hash and `-PublisherThumbprint` from the expected certificate. The fixture checks the publisher and timestamp before running the signed installer and again before opening the installed app. [SignTool verification](https://learn.microsoft.com/en-us/windows/win32/seccrypto/using-signtool-to-verify-a-file-signature) |
| macOS disk image | Use macOS 15, Xcode, Node.js and `jq` on each distributed architecture. Check out the candidate source revision and obtain the expected publisher Team ID independently. Provide the 0.9.1 baseline ZIP, the signed and stapled 0.10.0 disk image and their `.sha256` sidecars. Run `bash scripts/verify_macos_workspace_upgrade.sh "$(uname -m)" <baseline.zip> <candidate.dmg> <result.xcresult> <publisher-team-id>`. The fixture checks the Developer ID signer on the image and app, validates the image's notarization ticket, assesses both with Gatekeeper and tests the workspace upgrade. [Apple notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow) · [Apple signing requirements](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements) |
| Ubuntu package | Obtain a dedicated binary GnuPG keyring containing the trusted publisher release key through an independent channel. Place the publisher's detached signature at `<candidate>.deb.sha256.sig` alongside the candidate and its `.deb.sha256` file. Run `sh scripts/verify_desktop_upgrade.sh <baseline.deb> <candidate.deb> <publisher-keyring.gpg>` on a disposable matching-architecture Ubuntu host. The fixture verifies the signed checksum and candidate bytes before installation and repeats the workspace upgrade on those bytes. |

## Verify a tagged portable browser release

Download the portable ZIP from the successful workflow run for the release tag. Verify the ZIP before extracting it. The example checks the 0.9.0 tag against its full commit and requires the MarketWeft workflow on a GitHub-hosted runner.

```sh
gh attestation verify MarketWeft-browser-0.9.0.zip \
  --repo Yunushan/marketweft \
  --signer-workflow Yunushan/marketweft/.github/workflows/verify.yml \
  --deny-self-hosted-runners \
  --source-ref refs/tags/v0.9.0 \
  --source-digest "$(git rev-list -n 1 v0.9.0)"
```

