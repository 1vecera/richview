---
title: Install and update
description: Install, update or remove the native command, or try the browser playground.
styles: [scientific]
---

You can install RichView on your own machine, update it in place with one command, and uninstall it when you no longer need it. You can also try the [playground](https://richview.ai/playground) in your browser without installing anything.

RichView supports **Linux x64 with glibc 2.35 or newer and macOS arm64**.<!-- windows-unsupported:start --> Windows and Intel Mac are not supported yet.<!-- windows-unsupported:end --><!-- windows-preview:start --> It also runs on **Windows x64** with the same features, from its own PowerShell command: it is tested on Windows Server 2025, and Windows 10 and 11 on x64 should behave the same but are untested; see [Windows](https://richview.ai/docs/install#windows) below. Intel Mac is not supported yet.<!-- windows-preview:end -->

## Install the native command on macOS or Linux

Run the installer for macOS arm64 or Linux x64:

{{native-install}}

Publishing goes to RichView Cowork, the report server: RichView hosts it at [app.richview.ai](https://app.richview.ai), or you run your own with `richview server`. See [publishing](https://richview.ai/docs/publishing).

<!-- windows-preview:start -->
### Windows

The Windows command has the same features as the macOS and Linux one: the local preview, the MCP server, PDF output and SQL data sources.

Install it in PowerShell:

{{windows-install}}

The installer verifies the archive and installs into a new `.richview` folder in your home folder. It changes neither your PATH nor the registry and starts no service. Run the command by its full path, such as `& "$HOME\.richview\bin\richview.exe" init first-report`, or add `$HOME\.richview\bin` to your PATH yourself.

- **What is tested.** Before a release ships Windows, its exact build is installed on a fresh Windows Server 2025 machine and walked end to end: the install, the update from the previous release, `init`, `check` and `generate`, the local preview, the VS Code extension's editor service, PDF output, SQL data sources, the MCP server, publishing to a RichView server, and the uninstall. Windows 10 and 11 share Server 2025's kernel and should behave the same, but have not been tested.
- **Not signed.** The programs carry no code signature. The PowerShell command installs them without the download mark that SmartScreen checks. On Windows 11 with Smart App Control turned on, unsigned programs may be blocked; that has not been tested.
- **PDF output** prints through Microsoft Edge, which comes with Windows, or through Chrome or Chromium; see [HTML and PDF export](https://richview.ai/docs/export).
- **SQL data sources** run in a confined worker, as on Linux and macOS. The [data guide](https://richview.ai/docs/data#query-through-a-native-connector) says how Windows copies the database for it.
- **Update** with `richview update`. See [Update](#update) below for rollback and older installs. **Uninstall** with `powershell -ExecutionPolicy Bypass -File "$HOME\.richview\uninstall.ps1" -Uninstall`. Your reports and RichView state are kept. Remove any PATH entry you added yourself.
<!-- windows-preview:end -->

### Check the requirements for your platform

| Platform | Requirement |
| --- | --- |
| macOS arm64 | arm64 |
| Linux x64 | glibc 2.35 or newer |
| Linux with SQL or Parquet | Kernel 6.2 or newer, with Landlock ABI 3 enabled |
| Windows x64 | Tested on Windows Server 2025 |

On Linux, SQL queries and Parquet files need kernel 6.2 or newer with Landlock ABI 3 enabled. Debian 12's default 6.1 kernel and Ubuntu 22.04's original 5.15 kernel are below this requirement. Reports using neither SQL nor Parquet need glibc 2.35 or newer and have no additional kernel requirement.

## See what the installer does and does not do

The macOS and Linux installer creates a new `~/.richview` directory and removes its temporary download files. It does not overwrite an existing directory, modify shell configuration or start a service. A test run of the release installer took about three seconds, put 62 MB in `~/.richview` and printed:

```text output
Installed RichView 3.2.2 (commit 86d6fdb965) in /Users/<you>/.richview
Add /Users/<you>/.richview/bin to PATH, or invoke /Users/<you>/.richview/bin/richview directly.
Start a report: '/Users/<you>/.richview/bin/richview' init my-report
Agent MCP command: '/Users/<you>/.richview/bin/richview' mcp
Run your own report server, RichView Cowork: '/Users/<you>/.richview/bin/richview' server --help
When you publish, choose RichView Cowork hosted by RichView at app.richview.ai, or your own server; no hosted service was started.
Uninstall: sh '/Users/<you>/.richview/uninstall.sh' --uninstall --prefix '/Users/<you>/.richview'
```

- **A new folder, not an overwrite.** The installer refuses to overwrite an existing `~/.richview` directory.
- **No shell changes.** It does not modify your shell configuration, so you add its `bin` folder to your PATH yourself if you want to run `richview` by name.
- **No service.** It starts nothing in the background.
- **Reports stay yours.** Installing and updating do not move your reports or RichView state.

## Update

Run `richview update` in a terminal with the RichView installer's `bin` folder on your PATH.

```sh
richview --version
richview update
richview --version
```

The update downloads the archive for your platform and verifies its size and SHA-256. It replaces the CLI, SQL worker and installer records together. Close programs using the installation on Windows. The next invocation runs the new version. Your reports and settings stay in place. When you already have the latest release, `update` says `RichView <version> is up to date`; after an update it says `Updated RichView to <version>`.

| Option | What it does |
| --- | --- |
| `richview update --auto on` | Install updates silently during the daily check |
| `richview update --auto off` | Return to notifications from the daily check |
| `richview update --rollback` | Restore the previous installation without downloading anything |
| `richview update --allow-downgrade` | Permit a manual update when the latest release is older than this installation |

During interactive use RichView checks once a day and prints a message when an update is available. The request sends no installation ID, version or platform. Checks are skipped in CI, when output is redirected, or when `RICHVIEW_NO_UPDATE_CHECK=1` is set. You can keep working offline.

The previous package lives beside the install folder in a folder ending in `.richview-update`. If your copy came from a package manager or a source build, update it the same way you installed it. If your installer predates the update command, uninstall and reinstall once using the install command above.

Change `on` to `off` in `richview update --auto on`: updates stop installing silently and return to the daily notification.

## Check the download before you run it

The [live release manifest](https://richview.ai/releases/latest.json) lists, for each platform, the archive's address, size and SHA-256, and the release notes. Compare the SHA-256 for your platform with the archive you downloaded.

The update verifies its size and SHA-256 before it replaces the CLI, SQL worker and installer records together, and the Windows installer verifies its archive before it installs.

## Uninstall

Run the uninstaller for your installation:

```sh
sh "$HOME/.richview/uninstall.sh" --uninstall --prefix "$HOME/.richview"
```

The uninstaller refuses to remove an installation containing changed, missing or extra files. Your reports and RichView state are kept; remove any PATH entry you added yourself. After uninstalling, you can remove the `.richview-update` backup that sits beside the install folder.

<!-- repository-public:start -->
## Build from source

For contributors, the source build needs Git, [rustup](https://rustup.rs/), Node.js 26.5.0 (pinned in `.node-version`) with npm, and native build tools. On macOS, install Xcode Command Line Tools with `xcode-select --install`; on Linux, install a C compiler and linker through your distribution. The repository pins the Rust toolchain.

A cold build took about 10½ minutes on a 20-core Linux machine with Rust installed. Allow longer on a laptop or when installing prerequisites.

```sh
git clone https://github.com/1vecera/richview.git
cd richview
npm ci --ignore-scripts
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
cargo run --release --locked -p richview-build -- --repository-public
export PATH="$PWD/target/release:$PATH"
richview --help
```

Keep this shell open: the PATH change applies to it. If you copy `richview` elsewhere, keep the SQL and Parquet worker and font notices beside it:

```text
bin/
  richview
  richview-sql-worker
  font-licenses/
```

Exported HTML also carries its font notices. The build stages the website and editor files locally.
<!-- repository-public:end -->

Once the command is installed, continue with [your first report](https://richview.ai/docs/first-report). For PDF export, you also need a locally installed Chromium, Google Chrome or Microsoft Edge; see [HTML and PDF export](https://richview.ai/docs/export).
