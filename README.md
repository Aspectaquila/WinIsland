# WinIsland: a Dynamic Island for Windows

> **AI disclosure:** WinIsland was made with AI assistance. Large parts of the code, UI design, installer,
> website and promotional video were generated with Anthropic's Claude, directed and reviewed by the author.

A little black island at the top of your main display that unfolds into live activities. It's a native app
written in Rust with [GPUI](https://gpui.rs/) (the GPU UI framework behind the Zed editor): one small exe,
no browser engine. Two looks, switchable any time from the top of the Settings window:

| Look | What it is |
|---|---|
| **Dynamic Notch** | A notch flush with the top edge of the screen, with concave shoulders. Click or hover and it opens into a dashboard with playback, controls, Discord, mixer, clipboard, timer, lyrics and theme tabs. |
| **Dynamic Island** | A floating capsule 10 px below the edge, built like the iPhone's: a compact view with content on the left and right, a second bubble that splits off when two activities run (tap it to swap), Live Activity cards for music and timers, widget tiles (sky weather, Activity-style CPU/RAM rings) and an iOS-style volume HUD. |

* **Idle:** time + weather (or an empty island).
* **Live activities:** now playing (album art + visualizer from your real audio output), karaoke lyrics that sing
  along in the island, timer, camera/mic in use.
* **Events:** volume HUD, music pop-up on track change (can be switched off), notifications (if Windows allows),
  greeting at start-up.
* **Expanded view (click or hover):** album art, seek bar, controls, volume, weather, CPU/RAM, time-synced karaoke
  lyrics from LRCLIB (click a line to jump there) and a timer. With several players open (e.g. Spotify + YouTube)
  you choose which one you control.
* Moving the pointer off the island closes it, however it was opened. Scroll on the island to change volume.
  Hides during fullscreen apps, while locked and when the screen is off.

## Install
[Visit the website](https://winisland.dev/) or [download the latest published installer](https://github.com/Aspectaquila/WinIsland/releases/latest/download/WinIslandSetup.exe). The wizard asks for the look, the folder (per-user, no admin),
autostart, shortcuts and lyrics. Uninstall from **Windows Settings → Apps → Installed apps → WinIsland**.

Silent: `WinIslandSetup.exe /silent [/dir="…"] [/style=notch|island] [/noautostart] [/desktop] [/nostartmenu] [/nolaunch]`,
uninstall: `"<install dir>\Uninstall.exe" /uninstall /silent [/keepsettings]`.

## Use
| What | How |
|---|---|
| Settings | **Ctrl + Alt + F**, the tray icon, or Start → *WinIsland* |
| Switch look | the Dynamic Notch / Dynamic Island switch at the top of Settings |
| Quit | tray icon → Exit, or Settings → General → Quit |
| Autostart | `HKCU\…\Run\FrostDesktop` (toggle in Settings → General) |
| Demo states | `winisland.exe --demo <scene> --demo-style notch\|island` (idle, music, expanded, lyrics, volume, drop, timer, two-activities, …) |

## Project layout
```
FrostDesktop\
  winisland\      the app: Rust + GPUI. Build: cd winisland; cargo build --release → target\release\winisland.exe
    vendor\gpui\  gpui 0.2.2 with one patch: the vsync thread sleeps while no window needs a frame (≈0% idle CPU)
  installer\      Setup\ (the .NET Framework 4.8 wizard: Engine.cs, Ui.cs, ui\setup.*) and build.ps1
  dist\           WinIslandSetup.exe (built by installer\build.ps1)
  website\        promotional landing page (GitHub Pages)
  video\          After Effects promo project
  branding\       app icon in all sizes (frost.ico, icon-*.png), social images; frost-v1-original.ico = the old icon
  src\, web\      the previous version (C# + WebView2), kept for reference
  tools\Capture\  WebView2 renderer used for the previous version's screenshots and video frames
  settings.json   options (created on first run, not in the repo). Installed copies keep it next to the app,
                  or in %LOCALAPPDATA%\WinIsland if the install folder isn't writable.
```

The installer is attached to each GitHub release. Build it yourself with `installer\build.ps1`
(needs Rust and the .NET SDK).

## Background performance

During a 60-second test of WinIsland 2.2 on Windows 11 with 20 logical processors, the installed app averaged
0.11% of total CPU capacity and 81.5 MB of resident memory, including 23.7 MB of private resident memory.
The app was left untouched after startup. Results vary by machine and activity.
[Explore the measurements](https://winisland.dev/#performance) or [download the samples](website/src/performance.csv).

## Website

Use Node.js 24 in `website/`. Run `npm ci` and `npm run dev` for local development.
Run `npm run build` to generate the static site in `website/dist/`. GitHub Pages deploys that directory as a mirror.

To publish the production site at [winisland.dev](https://winisland.dev/), run `npm run build` and
`npx wrangler@4.119.0 deploy` in `website/` with the Cloudflare account that owns the domain.
The Worker serves the static build, redirects `www` to the root domain, and limits each IP to
approximately 180 requests per minute per Cloudflare location, including asset requests.

## License

WinIsland's original source code is licensed under the [Apache License 2.0](LICENSE).
Third-party components retain their own licenses, including [GPUI](winisland/vendor/gpui/LICENSE-APACHE),
the [bundled fonts](branding/fonts/) under the SIL Open Font License, and
[React Bits AnimatedContent](website/public/react-bits-license.txt) under MIT with the Commons Clause.
