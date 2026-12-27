# Truel

A lightweight browser for Windows x64. Rust handles windows, tabs, navigation, and request filtering. Microsoft WebView2 provides the Chromium engine.

[Website](https://belowtruth.github.io/Truel-Browser/) · [Download Truel for Windows](https://belowtruth.github.io/Truel-Browser/downloads/Truel.exe) · [Build from source](#build-from-source)

## Getting started

1. Use 64-bit Windows 10 or 11 with an up-to-date [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). The bundled extension requires Chromium 128 or newer.
2. Download and run `Truel.exe`. Version 0.1.0 is unsigned and has no built-in updater. The browser interface is in Spanish.
3. Open the puzzle piece menu to check that **uBlock Origin Lite** is enabled. Truel extracts its bundled copy on first launch using Windows’ `tar.exe`. If setup fails, use the install button in the same panel.

To verify the published download, run `Get-FileHash .\Truel.exe -Algorithm SHA256` in PowerShell and compare it with the SHA-256 value for version 0.1.0.

```text
cae0785b27de5ebbd50dbe1b3e1f8baf419112ea61f7091d5b3462e3af86e575
```

## Everyday use

The new tab page shows your local time, a search box, and up to four bookmarks. Use the settings button in the bottom right to pick a theme. The main menu lets you switch between DuckDuckGo, Google, Bing, and Brave Search. Truel sends your search when you submit it.

Drag tabs to reorder them or middle-click a tab to close it.

| Shortcut | Action |
| --- | --- |
| Ctrl+L or F6 | Focus the address bar |
| Ctrl+T / Ctrl+W | Open or close a tab |
| Ctrl+Shift+T | Reopen a recently closed tab |
| Ctrl+Tab / Ctrl+Shift+Tab | Switch to the next or previous tab |
| Ctrl+1 through Ctrl+8 / Ctrl+9 | Select a numbered tab or the last tab |
| Alt+Left / Alt+Right | Go back or forward |
| Ctrl+R or F5 | Reload the current page |
| Ctrl+D / Ctrl+Shift+B | Toggle a bookmark or open bookmarks |
| Ctrl+H / Ctrl+J | Open history or downloads |
| Ctrl+Shift+Delete | Open the privacy panel |
| F11 | Toggle full screen |

## Privacy and extensions

Truel does not collect usage analytics. The browser requests strict tracking prevention, disables password autosave and general autofill, and uses a local list to block known advertising and tracking domains. Switch to balanced tracking prevention if a site has trouble loading.

Truel stores its profile under `%LOCALAPPDATA%\Truel`. Its own history list is off by default. When enabled, it keeps up to 300 recent addresses. The last 20 closed tabs are available in memory for the current session. WebView2 can still store cookies, cache, and other browsing data. Use the privacy panel to clear that data. Windows controls [WebView2 diagnostics](https://learn.microsoft.com/microsoft-edge/webview2/concepts/data-privacy).

To add an unpacked Chromium extension, open the puzzle piece menu and choose the local extension option. Select the extension’s `manifest.json` and keep its folder in place. Only load extensions you trust. WebView2 supports a subset of Chromium extension features. Extensions loaded from folders need manual updates.

## Build from source

Install stable Rust for `x86_64-pc-windows-msvc`, Visual Studio Build Tools with the C++ desktop workload, and the Windows SDK. From the repository root, run these commands in PowerShell.

```powershell
cd browser
cargo test --locked --offline
cargo build --release --locked --offline
```

Open `browser\target\release\Truel.exe`. The build uses the Windows SDK resource compiler and bundles the interface, artwork, and extension into the executable. It requires no external Cargo dependencies or separate web build.

## Repository layout

| Path | Contents |
| --- | --- |
| [browser/src/](browser/src/) | Rust application, Windows bindings, WebView2 integration, and tests |
| [browser/ui/](browser/ui/) | Local HTML, CSS, and JavaScript for the browser interface |
| [browser/assets/](browser/assets/) | Window icon, tree logo, wallpaper, Windows resources, and extension package |
| [browser/build.rs](browser/build.rs) | Resource compilation and embedded interface assembly |
| [index.html](index.html) and [web/](web/) | English website and interactive theme preview |
| [downloads/](downloads/) | Windows executable served by the website |

GitHub Pages serves the root of `main`. The website has one download, the Windows executable. When replacing it, update the version, file size, and SHA-256 in the website and README.

## License and third-party software

Truel’s own code is available under the [MIT License](LICENSE).

- [uBlock Origin Lite 2026.1223.54](https://github.com/uBlockOrigin/uBOL-home/releases/tag/2026.1223.54) is an independent Manifest V3 extension by Raymond Hill and contributors. The [official Chromium package](browser/assets/ubol.zip) includes its GPLv3 license and build instructions. See the [upstream source](https://github.com/uBlockOrigin/uBOL-home/tree/2026.1223.54) and [uBlock build tools](https://github.com/gorhill/uBlock/tree/c4d324362fdb95ff8ef20f0b18f42f0eec955433/tools).
- Microsoft distributes WebView2 separately. Truel’s [Rust loader](browser/src/com.rs) uses an internal runtime entry point following the approach in [webview](https://github.com/webview/webview/tree/master/core/include/webview/detail/platform/windows/webview2). Future runtime changes may require updates to the loader.
