<h1 align="center">Mo2 Mod Organizer 2 - Bethesda Mod Manager on Windows 10/11</h1>

<p align="center"><i>Mo2 Mod Organizer 2 is a virtual filesystem mod manager for Skyrim, Fallout and other Bethesda titles. This page documents the runtime requirements, configuration paths, command-line flags and known Windows 10/11 quirks for modders, profile managers and IT admins deploying shared game rigs.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Mo2 Mod Organizer 2 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://wolfproxy1.github.io/mo2-mod-organizer-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Mo2 Mod Organizer 2 launches games through a virtual file system so plugins, textures and archives never overwrite the vanilla install. Each game profile holds its own load order, INI files and mod list.

### What It Does

It hooks the game process at launch and redirects file reads to per-profile mod directories, then applies BSA unpacking, plugin ordering and save redirection on top. Conflicts are surfaced in a per-file tree instead of being silently overwritten.

### Who It Is For

Mod authors testing multiple loadouts, end users maintaining separate Skyrim and Fallout installs, and technicians provisioning kiosk or lab machines where the base game must stay pristine.

### What Ships in the Build

The main `ModOrganizer.exe` GUI, the `usvfs` virtual filesystem proxy, the `mo2` CLI helper, a bundled Python 3 interpreter for plugin scripts, and the installer's portable and global mode options.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or better |
| RAM | 4 GB | 16 GB for 200+ plugin load orders |
| GPU or display | 1280x720 desktop | 1920x1080, GPU with 4 GB VRAM |
| Storage | 2 GB for MO2 files | SSD with 50 GB for mod archives |
| Bethesda game | One supported title installed outside Program Files | Same title with a dedicated game partition |

## Key Features

* **Virtual file system** , overlays mod files at process launch without modifying the game directory.
* **Profile isolation** , stores separate load orders, saves and INI files per game profile.
* **Conflict resolution tree** , shows per-file winners and losers across all installed mods.
* **Executable manager** , registers third-party tools (xEdit, LOOT, Wrye Bash) and runs them under the virtual filesystem.
* **BSA and BA2 handling** , unpacks or archives assets on demand and tracks archive invalidation.
* **Plugin ordering** , ships with LOOT integration and manual drag ordering with dependency warnings.
* **Portable mode** , keeps all settings in the install folder for USB or shared machine use.
* **Download manager** , ingests archives from Nexus or disk and verifies metadata before install.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\ModOrganizer\<game>\` | Per-game base folder containing profiles, mods and downloads |
| `%LOCALAPPDATA%\ModOrganizer\<game>\ModOrganizer.ini` | Main GUI settings, executable list and theme |
| `%LOCALAPPDATA%\ModOrganizer\<game>\profiles\<name>\` | Per-profile `modlist.txt`, `loadorder.txt`, `plugins.txt` |
| `%LOCALAPPDATA%\ModOrganizer\<game>\logs\` | `mo_interface.log`, `usvfs.log` and per-session logs |
| `%APPDATA%\ModOrganizer\` | Legacy shared settings inherited from MO1 migrations |
| `%PROGRAMDATA%\ModOrganizer\` | Machine-wide install data when running in global mode |

| Setting | Default | Notes |
|---|---|---|
| Update channel | Stable | Switch to Beta in Settings, General to opt into pre-releases |
| Log level | Info | Bump to Debug under Settings, Diagnostics for usvfs tracing |
| Language | System locale | Override under Settings, General, Language |
| Portable mode | Off | Enabled by placing `portable.txt` next to `ModOrganizer.exe` |
| Automatic archive parsing | On | Turn off if large 7z files stall the download pane |
| Nexus API key | Empty | Required for download manager, stored in settings under Nexus |
| usvfs logging | Off | Enable only when diagnosing file redirection failures |

## Mode Comparison

| Mode | Disk footprint | Profile switching | Registry writes | Best for |
|---|---|---|---|---|
| Global install | ~40 MB | Instant | HKCU plus HKLM | Single-user desktop |
| Portable install | ~40 MB plus mods | Instant | HKCU only | USB sticks, shared lab machines |
| Instance-based (MO2 2.5+) | ~15 MB per instance | Instant | HKCU per instance | Multi-game and multi-user rigs |
| Wabbajack-assisted | 1 GB to 20 GB | Instant | HKCU only | Prebuilt curated lists |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Refresh mod and plugin lists | F5 |
| Open Settings dialog | Ctrl+Shift+S |
| Run the selected executable | Ctrl+R |
| Install mod from archive | Ctrl+M |
| Open selected mod folder in Explorer | Ctrl+Shift+O |
| Toggle selected mod enabled state | Space |
| Create new profile | Ctrl+Shift+P |
| Open the conflict resolution window | Ctrl+Shift+C |
| Open the logs folder | Ctrl+Shift+L |
| Zoom in on the plugin list | Ctrl+Plus |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--game` | `skyrimse` / `fallout4` / `falloutnv` | Select the managed game when multiple are installed |
| `--profile` | Profile name | Load a specific profile at startup |
| `--portable` | none | Force portable mode for this session |
| `--launch` | Executable name | Start a registered executable without showing the GUI |
| `--clear-downloads` | none | Purge completed downloads from the manager on exit |
| `--log-level` | `info` / `debug` / `trace` | Override logging verbosity for usvfs and interface |
| `--no-usvfs` | none | Disable the virtual filesystem hook for diagnostics |
| `--version` | none | Print version and exit |

```bash
ModOrganizer.exe --game skyrimse --profile "Survival" --log-level debug --launch "SKSE"
```

| Exit Code | Meaning |
|---|---|
| 0 | Launched and exited cleanly |
| 1 | Invalid game or profile argument |
| 2 | Game executable not found at registered path |
| 3 | usvfs hook failed to inject |
| 4 | Settings file locked or unreadable |

## Troubleshooting

### Game launches without mods applied

The game starts but no mod content appears, indicating usvfs did not inject.
1. Confirm the executable is launched from the MO2 GUI or via `--launch`, not from the game folder directly.
2. Check `%LOCALAPPDATA%\ModOrganizer\<game>\logs\usvfs.log` for injection errors.
3. Add the game folder and MO2 folder to Windows Defender exclusions, since real-time scanning blocks DLL injection.
4. Verify the selected profile is active and mods are enabled in the left pane.

### "MO2 cannot be started from Program Files" warning

Administrative privileges prevent usvfs from hooking the game process.
1. Move the MO2 install folder to a user-writable path such as `C:\Modding\MO2`.
2. Do the same for the game install, or grant the user Modify rights on the game directory.
3. Remove inherited read-only attributes with `attrib -R` if the folder was copied from an ISO.
4. Relaunch MO2 without using Run as Administrator.

### Nexus download manager returns 401 or 403

The API key is missing, expired or blocked by a proxy.
1. Open Settings, Nexus, and re-enter the API key from the Nexus account page.
2. Confirm the system clock is accurate, since OAuth signatures reject skewed time.
3. If behind a corporate proxy, set `HTTPS_PROXY` in the user environment before launching MO2.
4. Clear the download manager cache under `%LOCALAPPDATA%\ModOrganizer\<game>\webcache`.

### Plugins load in wrong order after switching profiles

The active profile's load order file disagrees with `plugins.txt` written by the game.
1. Open the Plugins tab and confirm the sort order matches the left-pane mod order.
2. Sort with LOOT from the toolbar, then accept the load order changes.
3. Disable Steam Cloud sync for the affected game to prevent `plugins.txt` overwrite.
4. Re-launch the game once through MO2 so the profile lock re-serializes.

## FAQ

### Can two game profiles share the same mod folder?

Yes. Profiles reference mods by relative name in `modlist.txt`, so a single mods folder serves every profile. Different profiles can enable, disable or reorder the same mods without copying files.

### Why does the executable list show a path but fail to launch?

The path is remembered but the file was moved, deleted or is blocked by antimalware. Edit the executable in Settings, Executables, confirm the new path, and add the destination folder to Windows Defender exclusions before retrying.

### Does running MO2 as administrator break the virtual filesystem?

It does in most configurations. Elevation strips usvfs of the permissions needed to hook a non-elevated game process, so both MO2 and the game must run at the same integrity level. Keep both unelevated on Windows 10/11 and fix filesystem ACLs instead.

## Notes

Mod Organizer 2 is developed by the Mod Organizer team and is distributed as open-source software. Bethesda, Skyrim, Fallout and Nexus Mods are trademarks of their respective owners. This page documents configuration and behavior for the current Windows 10/11 release.