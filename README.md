# Orbit

A cross-platform Roblox launcher for **Windows and macOS** in one codebase.
Built with Tauri 2 (Rust) and Svelte 5. "Orbit" is a placeholder name.

## Run it

You need Node 20+ and Rust (install from https://rustup.rs). On Windows, also the
WebView2 runtime (already on Windows 11) and the MSVC build tools.

```bash
npm install
npm run tauri dev      # the real app
npm run dev            # UI only, in a browser, with mock data
npm run tauri build    # installers for the OS you're on
cd src-tauri && cargo test
```

## Installers

`npm run tauri build` makes installers for the OS you're on:

| OS | Output (in `src-tauri/target/release/bundle/`) |
|---|---|
| macOS | `dmg/Orbit_<version>_aarch64.dmg` (or `_x64` on Intel) and `macos/Orbit.app` |
| Windows | `nsis/Orbit_<version>_x64-setup.exe` (per-user, no admin) and `msi/…_x64_en-US.msi` |

To get all of them at once, push a tag like `v0.1.0` to GitHub:
`.github/workflows/release.yml` builds Apple Silicon, Intel and Windows
installers and attaches them to a draft release. `ci.yml` runs the checks and
a live Roblox install test on real Windows and macOS machines for every push.
Unsigned builds work but show an "unidentified developer" warning; add the
Apple/Windows signing secrets to remove it.

## Where Roblox goes

Orbit installs its own copy of Roblox, so it never fights Roblox's installer:

- Windows: `%LOCALAPPDATA%\dev.orbit.launcher\Roblox\version-…`
- macOS: `~/Library/Application Support/dev.orbit.launcher/Roblox/Roblox.app`

If you already have Roblox installed the usual way, Orbit uses that until you
install or update from Orbit. With "Keep Roblox up to date" on, Orbit checks
for a new version when it opens and installs it in the background, so
pressing Launch never waits on the network.

## While you play

By default Orbit closes its window once Roblox starts (Behaviour → When Roblox
starts → Background). That frees the WebView's memory; only the Rust process
stays, for Discord presence and game history, with a tray icon to reopen the
window. Orbit quits by itself when Roblox closes. Measured on macOS (debug
build): ≈135 MB with the window open, ≈65 MB in the background.

Live install tests (download real Roblox builds into a temp folder):

```bash
cd src-tauri && cargo test -- --ignored live_
```

## While you're in a game

- **Game theme** (Appearance → Match the game you're playing): the accent
  colour comes from the game's thumbnail (dominant colourful hue, clamped to
  stay readable), and the thumbnail shows blurred behind every page.
- **Game stats**: players online, your server's player count and ping (when
  it's in the first 500 public servers), like ratio, visits, genre. Stats
  refresh every minute, the server search every 3 minutes (Roblox rate
  limits its server list).
- **Live details from the game**: games that print Bloxstrap-format messages
  (`[BloxstrapRPC] {"command":"SetRichPresence",…}`) show their round, mode
  or score in Orbit and on Discord. Same rules as Bloxstrap/Corestrap, see
  `src-tauri/src/roblox/rpc.rs`. Games that don't print them (Arsenal, for
  one) only get the stats.

## FastFlags

Roblox only reads the 18 FastFlags on its
[official allowlist](https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569)
(checked November 2026) and ignores the rest. `src/lib/flagCatalog.ts` turns
all 18 into Quick settings with Performance / Balanced / Quality presets, used
on the FastFlags page and in profiles. Anything else is labelled "Ignored" in
the editor. Flags that give an unfair advantage (desync, noclip, fake lag…)
are deliberately not included. Descriptions draw on community notes in
[Dantezz025/Roblox-Fast-Flags](https://github.com/Dantezz025/Roblox-Fast-Flags) (MIT).

## History, stats and profiles

- **History** is saved to `history.jsonl` in Orbit's config folder, with each
  event's real time taken from the Roblox log line. On startup Orbit also
  imports the Roblox logs already on the computer (once each, tracked in
  `imported-logs.json`). "Your Roblox" turns it into play time per day/month,
  streaks, longest session and top games.
- **Profiles** (`profiles.json`) give games their own FastFlags (layered over
  the global ones) and mod selection. Orbit reads the game from the launch
  link, so they apply to website launches and Orbit's Play/Rejoin. FastFlags
  load when Roblox starts, so in-game teleports keep the launched profile.
- **Mods are reversible**: Roblox's original files are backed up to
  `content/.orbit-backup` before a mod replaces them and restored when the
  mod is turned off.

## Discord Rich Presence

Orbit talks to the Discord app on your computer (no login, no token). While
you play it shows the game's name, icon, creator, time played and a
"View game" button (plus "Join server" if you allow it in Integrations).

It needs a Discord application, once:

1. Go to https://discord.com/developers/applications → **New Application**.
   Its name is the card title ("Playing …"), so name it **Roblox**.
2. **Rich Presence → Art Assets**: upload `assets/discord/orbit.png` with the
   key `orbit`.
3. Copy the **Application ID** and build with it:
   `ORBIT_DISCORD_CLIENT_ID=123… npm run tauri dev` (or set `CLIENT_ID` in
   `src-tauri/src/discord.rs`). For releases, add it as a GitHub secret.
4. Try it without Roblox: `cd src-tauri && ORBIT_DISCORD_CLIENT_ID=123… cargo test -- --ignored manual_discord --nocapture`
   shows a sample card on your profile for 20 seconds.

## How it's laid out

```
src/                    Svelte UI
  lib/api.ts            typed wrappers for every Rust command (+ browser mocks)
  lib/types.ts          mirrors the Rust serde types
  lib/pages/            Home, Integrations, Mods, FastFlags, Appearance, Behaviour, Activity, About
  lib/components/       SettingRow, Switch, Banner, LaunchDialog… (the design system)
  lib/*.svelte.ts       shared state: settings, launch progress, game details
src-tauri/src/
  main.rs               app setup, link handling (argv on Windows, Apple Events on macOS)
  commands.rs           functions the UI calls; `launch()` = update → profile → flags → mods → start Roblox
  history.rs            saved history, log import, sessions
  profiles.rs           per-game FastFlags and mods
  discord.rs            Rich Presence thread: reconnects, builds the card from game activity
  state.rs              settings + paths in the per-user config folder
  platform/             the only place that knows about the OS
    mod.rs              `Platform` trait
    windows.rs          %LOCALAPPDATA%\Roblox, registry link handler
    macos.rs            Roblox.app, LaunchServices link handler
    unsupported.rs      lets it compile on Linux CI
  roblox/
    fflags.rs           read/write ClientAppSettings.json
    mods.rs             folders that mirror `content/`, copied on launch
    activity.rs         follows the newest log and emits join/leave events
    version.rs          latest client version from Roblox's API
    games.rs            game names, icons, thumbnails, stats and server lookup
    rpc.rs              live details games report (Bloxstrap message format)
    install/            installs and updates Roblox into Orbit's own folder
      windows_pkg.rs    Windows: ~20 zip packages from the manifest, MD5-checked
      macos_app.rs      macOS: one app zip per CPU (Apple Silicon / Intel), unpacked with ditto
    deeplink.rs         roblox-player:// parsing
```

User data (settings, FastFlags, Mods) lives in the app's config folder, never
in the Roblox install, because Roblox replaces that folder on every update.

## Not done yet

- [ ] Detect the version of an official (non-Orbit) Roblox install on macOS
- [ ] Download Windows packages in parallel (they're sequential now)
- [ ] Back up files that mods replace so disabling a mod restores them
- [ ] Re-register the link handler after Roblox updates on Windows
- [ ] Profiles, server-region display, Orbit self-updater, code signing

## Ground rules

- Only touch files before launch and read logs. Never inject into or modify the running game.
- Roblox only honours allowlisted FastFlags; don't promise more.
- If you copy code from AppleBlox or Bloxstrap, check their licenses (AppleBlox is GPL-3.0).
