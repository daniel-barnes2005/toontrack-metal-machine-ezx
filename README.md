<h1 align="center">Toontrack Metal Machine Ezx - Metal Drum Sample Expansion for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-dc2626?style=flat" alt="Version 2026"></p>

<p align="center"><i>Toontrack Metal Machine Ezx - metal drum samples, EZX expansion, drum mixer presets, heavy guitar mixes</i></p>

<p align="center"><img src="./assets/cover.png" alt="Toontrack Metal Machine Ezx on Windows, reference page banner" width="100%"></p>

<h2 align="center">Grab the Installer</h2>

<p align="center">
  <a href="https://daniel-barnes2005.github.io/toontrack-metal-machine-ezx/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a kit-piece swap panel in the EZX interface so snare, kick, and tom slots can be reassigned without reloading the library.
* Fixed a gain-staging bug where the room mic channel reset to default after switching mixer presets in the Mixer tab.
* Improved sample streaming so the first kit load after a cold start is roughly 30 percent faster on NVMe drives.
* Removed the legacy 32-bit VST2 build from the installer; only 64-bit VST3 and AU wrappers ship now.
* Updated the bundled preset bank with 12 new metal mix presets and corrected channel naming in the output routing list.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Kit-piece swap panel, faster cold load, 12 new presets |
| 2026.1 | 2026-01-09 | Mixer preset recall fix, output routing labels corrected |
| 2025.4 | 2025-10-22 | 64-bit only installer, VST3 wrapper rebuilt |
| 2025.3 | 2025-07-30 | Room mic leakage controls, sample path validation |
| 2025.2 | 2025-04-14 | New tom articulations, reduced RAM footprint |

## Core features

* Recorded metal drum samples organized into kick, snare, tom, cymbal, and room groups.
* Mixer presets stored as recallable snapshots in the EZX Mixer tab.
* Per-channel processing for bleed, room leakage, and direct mic balance.
* Multiple articulations per kit piece, including rimshot, sidestick, and bell hits.
* Output routing to separate DAW tracks or a single stereo bus.
* Sample library stored on any local or external drive with a configurable path.
* 64-bit VST3 plug-in wrapper for Windows hosts, with a standalone player build.
* Preset import and export as portable files for moving mixes between machines.

## Migration from previous versions

Version 2026.2 drops the 32-bit VST2 wrapper and moves mixer preset storage to a new per-user folder under AppData\Roaming\Toontrack. Projects that reference the old VST2 plug-in ID will not load the wrapper automatically, and any presets saved inside the old library directory need to be re-imported once. Sample content itself is unchanged, so existing kits sound the same after the swap.

Before updating, open the old EZX in your host and export your mixer presets to a folder outside the library path. Install 2026.2, point the sample path setting at your existing library, then use the Import Presets command in the Mixer tab to load the exported files back in. Keep a copy of the previous installer until your sessions have been re-saved with the VST3 wrapper.

## FAQ

### Do the Metal Machine drum samples work in any EZX host?

Yes. The library loads in any host that supports the Toontrack EZX format, so it can sit alongside other EZX titles in the same session without a separate sample path.
​
### Can I move the sample library to another drive after install?

Yes. Change the library location in the EZX settings, then let it re-index the folder. The samples are referenced by path, so presets stay valid as long as the folder structure is intact.

### Why do some of my old presets show empty channels?

Presets saved before 2026.2 use the old channel numbering for the room mics. Re-import them through the Mixer tab, which remaps the channels, instead of loading the raw preset file.
​
### Does the expansion include MIDI grooves?

The library ships drum samples and mixer presets only. MIDI grooves come from separate Toontrack MIDI packs and can be dropped onto the EZX track as usual.

## Notes

Toontrack and Metal Machine EZX are trademarks of their respective owners. This page documents release notes and upgrade guidance for the Windows build and is not an official Toontrack publication. Sample content and plug-in behavior remain governed by the vendor's license terms.

<!-- m:818e8700c0 -->

