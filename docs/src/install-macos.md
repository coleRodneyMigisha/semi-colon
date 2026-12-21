# Install on macOS

> macOS 12 or newer on Apple Silicon (M1 or later). This build is a preview.

To check your Mac, open the Apple menu → **About This Mac**: the chip should start with "Apple M". Intel Macs are not supported.

## Install

1. Download [`semi-colon-macos-arm64.dmg`](https://github.com/coleRodneyMigisha/semi-colon/releases/latest/download/semi-colon-macos-arm64.dmg).
2. Double-click the downloaded file, then drag **semi-colon** onto **Applications**.
3. Open semi-colon from Applications. macOS blocks it, because the app is not signed with an Apple developer account. Close the warning with **Done** (not "Move to Bin").
4. Open **System Settings → Privacy & Security**, scroll down to the message about semi-colon and press **Open Anyway**. Enter your password if asked.
5. Open semi-colon again and choose **Open**. From now on it opens normally.

If macOS says the app is "damaged" instead, open **Terminal**, run this, and open the app again:

```sh
xattr -cr /Applications/semi-colon.app
```

## Update and remove

**Update:** the **Update** button in the bottom bar lights up when a new version is out and opens the download page. Download the new `.dmg` and drag it onto Applications again, choosing **Replace**; your settings are kept. In a terminal, `semi-colon update` says whether a new version is out.

**Remove:** drag semi-colon from Applications to the Bin.

> The macOS build is new. Please [open an issue](https://github.com/coleRodneyMigisha/semi-colon/issues) if something is wrong.
