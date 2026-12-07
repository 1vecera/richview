---
title: Update RichView
description: Install a verified release of the native CLI and restore the previous installation.
styles: [scientific]
---

Run these commands in a terminal with the RichView installer’s `bin` folder on your PATH.

```sh
richview --version
richview update
richview --version
```

The update downloads the archive for your platform and verifies its size and SHA-256. It replaces the CLI, SQL worker and installer records together. Close programs using the installation on Windows. The next invocation runs the new version. Your reports and settings stay in place. You can inspect the published sizes, checksums and release notes in the [live release manifest](https://richview.ai/releases/latest.json).

During interactive use RichView checks once a day and prints a message when an update is available. The request sends no installation ID, version or platform. Checks are skipped in CI, when output is redirected, or when `RICHVIEW_NO_UPDATE_CHECK=1` is set. You can keep working offline.

To install available updates silently, run `richview update --auto on`. Use `richview update --auto off` to return to notifications. To restore the saved installation, run `richview update --rollback`. A manual update to an older published version requires `--allow-downgrade`.

The previous package lives beside the install folder in a folder ending in `.richview-update`. You can remove this backup after uninstalling. If your copy came from a package manager or a source build, update it the same way you installed it. If your installer predates the update command, uninstall and reinstall once using the [install guide](https://richview.ai/docs/install).
