<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · AMD Edition"></p>

# VIctory Suspect, AMD edition

<p align="center"><strong>VIctory Suspect v1.0.0 BETA · AMD Edition</strong><br>
Windows x64 &nbsp; · &nbsp; Game 1.0.2.1 &nbsp; · &nbsp; AMD Radeon</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect-AMD/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect-AMD?label=release&amp;labelColor=161D25&amp;color=FF2036&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect-AMD/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect-AMD/total?label=asset%20downloads&amp;labelColor=161D25&amp;color=FF2036&amp;style=flat" alt="Total downloads"></a>
  <a href="https://github.com/DKSus17/Suspect-AMD"><img src="https://img.shields.io/github/stars/DKSus17/Suspect-AMD?label=stars&amp;labelColor=161D25&amp;color=FF2036&amp;style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="LEEME.md">Español</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect-AMD/">Official website</a> &nbsp; · &nbsp; <a href="#install">Install</a> &nbsp; · &nbsp; <a href="docs/GUIDE.md">Guide</a> &nbsp; · &nbsp; <a href="CHANGELOG.md">Changes</a> &nbsp; · &nbsp; <a href="#licence-and-credits">Credits</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect">NVIDIA edition</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-Launcher.exe">Windows launcher</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-Engine-1.0.0-beta.zip">Engine ZIP</a></strong><br>
<a href="https://github.com/DKSus17/Suspect-AMD/releases/tag/v1.0.0-beta">Release notes</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-v1.0.0-beta-source.zip">Source ZIP</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-v1.0.0-beta-licenses.zip">Licences</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
</p>

An engine and a launcher for Windows that run your own copy of the game on an AMD Radeon card. The engine is a Direct3D 12
compatibility layer written in Rust. Free and open source, GPL-3.0. No game files are included.

> [!WARNING]
> **New, and not tested on an AMD card yet.** We have no Radeon to try it on: what is written here comes from the source and
> from automatic tests. It may not start, or show a wrong picture. If you try it, tell us how it went.

**Downloads:** only those on the [releases page](https://github.com/DKSus17/Suspect-AMD/releases) of this repository are ours.

This edition is for AMD only. NVIDIA cards have an edition of their own, with another launcher, another engine and another
repository. They share no files or settings, and both can be on one PC.

## What you need

| | |
| --- | --- |
| **Card** | AMD Radeon RX 6000, RX 7000 or RX 9000, with Direct3D 12 and mesh shaders. The launcher does not start the game on an older Radeon or without one. Graphics inside the processor only get a warning if they are RDNA 2 or newer (Radeon 680M, 780M or 890M, for example) and the PC has no NVIDIA card; otherwise the game does not start either. |
| **Driver** | AMD Software (Adrenalin) 26.12.1 or newer is recommended. With an older one the launcher warns and lets you play. |
| **Processor** | 64-bit, with AVX2. |
| **Windows** | 64-bit Windows 10 or 11, with [Microsoft's Visual C++ files](https://aka.ms/vs/17/release/vc_redist.x64.exe) and WebView2, which Windows 11 already has. |
| **Memory** | The game takes about 18 GB of RAM and page file together. The launcher warns when less is free, or less than 6 GB of RAM. |
| **Disk** | 10 GB free for the shader cache, besides the game. |
| **Game** | Your own copy, with `game_scarlett_master.exe` in its folder. The engine knows build 1.0.2.1; with another one the launcher warns. |

## What it has

- **FSR** upscaling and frame generation. By itself it picks FSR 4 on an RX 9000 and FSR 3.1 on the others. **XeSS** is there as another choice.
- **Anti-Lag 2**, on from the start. It pauses while frame generation runs.
- Ray tracing (off, light or full), HDR, sharpening and ultrawide screens.
- **F9**, the performance monitor, and **F10**, the settings menu inside the game, both in English and Spanish.
- **Saved games**: copies that you make and bring back, and an automatic one after each session.
- **Achievements**, kept on your PC.
- **Mods**: your own, and SUSPECT Menu, for story mode only. It comes with the launcher, is on from the start and opens with Insert. You can turn it off in Mods.
- A launcher in English and Spanish, with other languages translated by machine.

## The launcher

<p align="center"><img src="docs/media/v1.0.0-beta/play.jpg" width="100%" alt="The launcher, Play page"></p>

| Graphics | Performance |
| --- | --- |
| ![Graphics](docs/media/v1.0.0-beta/graphics.jpg) | ![Performance](docs/media/v1.0.0-beta/performance.jpg) |
| **Mods** | **Saved games** |
| ![Mods](docs/media/v1.0.0-beta/mods.jpg) | ![Saved games](docs/media/v1.0.0-beta/saves.jpg) |

The pictures have sample data: the card, the dates and the FPS in them are not measurements.

## Install

1. Put `VIctory-Suspect-Launcher.exe` and `VIctory-Suspect-Engine-<version>.zip` in one folder. Do not extract that ZIP.
2. Open the launcher. It is not signed, so Windows may show a blue notice: **More info > Run anyway**.
3. **Settings > Game folder**: choose the one with `game_scarlett_master.exe`.
4. **Library > Versions > Download engine**. With the ZIP beside the launcher it takes that one and downloads nothing. The engine then says **In use**.
5. **Performance > Optimize my PC** chooses the settings for your card and your screen.
6. **Play**. The first start makes the shaders and can take a long time. Leave it open.

The [guide](docs/GUIDE.md) has the keys, the options and what to do when something fails.

## Remove

1. To keep your saved games, first go to **Library > Storage > Backups > Back up now**. The copy goes to `Documents\VIctory Suspect AMD Backups`.
2. Close the game and the launcher.
3. Delete `%LOCALAPPDATA%\VIctorySuspectAMD`, `%LOCALAPPDATA%\com.suspect.victory.amd.launcher`, the launcher and its shortcuts.

The NVIDIA edition keeps its things in folders without `AMD` in their names (`VIctorySuspect` and
`com.suspect.victory.launcher`). If you have it too, leave those where they are.

## Report a problem

Say which card you have, which version of AMD Software, which engine version and what you were doing, and add the ZIP made by
**Tools > Diagnostics > Create report**. The launcher takes your user name, your PC's name and your folders out of it, and sends
nothing by itself. You can write to us on [Fluxer](https://fluxer.gg/yH120KAu).

## Build it

With PowerShell 7, Git, Visual Studio 2022 Build Tools (C++), the Windows SDK 10.0.26100 and Rust, from a clean checkout:

```powershell
pwsh -File scripts\build-engine.ps1
pwsh -File scripts\build-launcher.ps1
```

They go to `build\engine` and `dist\launcher`. [Building](docs/BUILDING.md) has the rest: the engine's package, the tests and
how to build from a source ZIP.

| Folder | What it is |
| --- | --- |
| `engine` | The engine (Rust) |
| `launcher` | The launcher (Tauri 2) and its window (`launcher/ui`) |
| `shared`, `vise` | SUSPECT Menu, and what was changed in it |
| `scripts` | Building, checking and packaging |
| `mantenimiento` | Tools of whoever looks after this repository |
| `launcher-linux`, `launcher/linux` | The Linux client. Not converted to AMD yet, and not part of this edition |

## Licence and credits

[GPL-3.0](LICENSE) or later. This edition exists because of other people's free work:

- **The engine** is a modified version of [vodka-rdna](https://git.gtahub.st/VGLALALA/vodka-rdna) v1.5.0-pre.3 by **VGLALALA**, which is based on **VODKA** by **skuza-oss** and its contributors.
- **Work inside it** of the contributors of larpcity/larp, iceboerg00 (larp-amd), Marvisak (VIctory), OceanDrive, GIMZZY, DropItLikeItsHot, MiniXS, Boxon, recompdev (Tequila), Community Enhanced larp and outcome (VI-Ultrawide).
- **Settings, texts and packaging** come from [larp-more-better](https://github.com/larp-more-better/larp-more-better) v0.8.1 and its authors, based on larp-frontier by **CuddlyBlanket**.
- **The launcher** is a modified version of the launcher of VIctory Bogdy V2.5.0, with parts from larp-more-better's.
- **SUSPECT Menu** is a modified version of [VISE](https://github.com/letilav0/VISE) 0.9.5 by **letilav0**, with ViceHook by Ethan Aldrich, Dear ImGui by Omar Cornut and work by ACDevkit and Ahmet Dedeler.
- **Libraries**: AMD FidelityFX SDK, Intel XeSS, Microsoft DirectX Agility SDK, SDL and others, each under its own licence.

The full lists, with every author and licence, are in the notices of the [engine](engine/NOTICE.md) and of the
[launcher](launcher/NOTICE.md), and in [`engine/docs/upstream`](engine/docs/upstream). If your work is here and your name is not, tell us.

Not affiliated with AMD, with the makers or publishers of the game, or with Microsoft. Radeon, FSR and Anti-Lag are names of
AMD. You need your own copy of the game.
