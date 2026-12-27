<h1 align="center">WinIsland</h1>

<p align="center">A Dynamic Island and app launcher for Windows 11, built with Rust and GPUI.</p>

<p align="center">
  <strong><a href="https://github.com/Aspectaquila/WinIsland/releases/latest/download/WinIslandSetup.exe">Download for Windows x64</a></strong> &nbsp; &middot; &nbsp;
  <a href="https://winisland.dev/#features">Try the demo</a> &nbsp; &middot; &nbsp;
  <a href="https://github.com/Aspectaquila/WinIsland/releases/latest">Release notes</a>
</p>

[![WinIsland in Notch mode with playback controls, weather and system usage over an alpine lake](branding/preview.webp)](https://winisland.dev/)

## Get started

Run **WinIslandSetup.exe** and choose a floating **Island** or a **Notch** attached to the top edge of your main display. Setup installs for your account without admin rights. To update, select your existing installation folder to keep your settings.

The installer is unsigned. You can compare its SHA-256 checksum with the one on the [release page](https://github.com/Aspectaquila/WinIsland/releases/latest).

| Action | How |
| --- | --- |
| Find an app, file or folder | Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Space</kbd>, type a name or full path, then use the arrow keys and <kbd>Enter</kbd>. |
| Change the layout, font or theme | Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F</kbd> or open Settings from the tray. |
| Expand the island | Click or hover. Move the pointer away to close it. |
| Adjust volume | Scroll over the island. Open the mixer to change one app at a time. |
| Quit | Choose **Exit** in the tray menu or **General → Quit** in Settings. |

[Search](https://winisland.dev/#search) covers installed apps and common personal folders. The island hides when an app goes fullscreen, the screen turns off or Windows locks.

## Choose a layout

| Floating Island | Edge-mounted Notch |
| :---: | :---: |
| <img src="website/assets/shots/island-two.png" width="360" alt="Music and a second activity in separate bubbles"> | <img src="website/assets/shots/notch-lyrics.png" width="360" alt="Synced lyrics in the expanded notch"> |
| Run a timer alongside your music. Click the smaller bubble to swap activities. | Open the dashboard for playback, lyrics, quick controls, Discord voice, the mixer and clipboard history. |

- **Music** &middot; Pick the player you want to control when several apps are playing. Click a synced lyric from [LRCLIB](https://lrclib.net/) to jump to that line.
- **Quick controls** &middot; Adjust brightness, volume, Wi-Fi, Bluetooth and microphone settings on supported hardware. Battery charge and power plans appear on laptops.
- **Live indicators** &middot; See when your camera or microphone is active, check the weather or watch CPU and memory usage.

## Background performance

WinIsland uses [GPUI](https://gpui.rs/) to draw the interface. The bundled version lets the display sync thread sleep while no window needs a frame.

| Average CPU across all processors | Private resident memory | Total resident memory |
| ---: | ---: | ---: |
| 0.11% | 23.7 MB | 81.5 MB |

One 60-second run of WinIsland 2.2 on Windows 11 with 20 logical processors, left untouched after startup. Private memory is included in the total. Results vary by hardware and activity.

[Explore the measurements](https://winisland.dev/#performance) &middot; [View the raw samples](website/src/performance.csv)

## Development

<details>
<summary><strong>Build the app and installer</strong></summary>

On Windows, install Rust with the MSVC toolchain, Visual Studio C++ Build Tools and the .NET SDK. From the repository root, run these commands in PowerShell.

```powershell
cargo build --release --manifest-path winisland/Cargo.toml
.\installer\build.ps1
```

The app builds to `winisland/target/release/winisland.exe`. The installer builds to `dist/WinIslandSetup.exe`.

### Project layout
```
WinIsland\
  winisland\      the app: Rust + GPUI. Build: cd winisland; cargo build --release → target\release\winisland.exe
    vendor\gpui\  gpui 0.2.2 with one patch: the vsync thread sleeps while no window needs a frame
  installer\      Setup\ (the .NET Framework 4.8 wizard: Engine.cs, Ui.cs, ui\setup.*) and build.ps1
  dist\           WinIslandSetup.exe (built by installer\build.ps1)
  website\        React website (Cloudflare Workers and GitHub Pages)
  branding\       app icon in all sizes (frost.ico, icon-*.png), social images; frost-v1-original.ico = the old icon
  src\, web\      the previous version (C# + WebView2), kept for reference
  tools\Capture\  WebView2 renderer used for the previous version's screenshots and video frames
  settings.json   options (created on first run, not in the repo). Installed copies keep it next to the app,
                  or in %LOCALAPPDATA%\WinIsland if the install folder isn't writable.
```

</details>

<details>
<summary><strong>Silent installation, removal and demo modes</strong></summary>

Uninstall from **Windows Settings → Apps → Installed apps → WinIsland**.

Silent: `WinIslandSetup.exe /silent [/dir="…"] [/style=notch|island] [/noautostart] [/desktop] [/nostartmenu] [/nolaunch]`,
uninstall: `"<install dir>\Uninstall.exe" /uninstall /silent [/keepsettings]`.

| What | How |
|---|---|
| Autostart | `HKCU\…\Run\FrostDesktop` (toggle in Settings → General) |
| Demo states | `winisland.exe --demo <scene> --demo-style notch\|island` (idle, music, expanded, lyrics, volume, drop, timer, two-activities, …) |

</details>

<details>
<summary><strong>Run and deploy the website</strong></summary>

Use Node.js 24 in `website/`. Run `npm ci` and `npm run dev` for local development.
Run `npm run build` to generate the static site in `website/dist/`. GitHub Pages deploys that directory as a mirror.

To publish the production site at [winisland.dev](https://winisland.dev/), run `npm run build` and
`npx wrangler@4.119.0 deploy` in `website/` with the Cloudflare account that owns the domain.
The Worker serves the static build, redirects `www` to the root domain, and limits each IP to
approximately 180 requests per minute per Cloudflare location, including asset requests.

</details>

## Credits and license

The author directed and reviewed development with AI assistance from Claude and Codex across the app, installer, website and promotional material.

WinIsland is an independent project. Dynamic Island is a trademark of Apple Inc.

WinIsland's original source code is licensed under the [Apache License 2.0](LICENSE).
Third-party components retain their own licenses, including [GPUI](winisland/vendor/gpui/LICENSE-APACHE),
the [bundled fonts](branding/fonts/) under the SIL Open Font License, and
[React Bits AnimatedContent](website/public/react-bits-license.txt) under MIT with the Commons Clause.
