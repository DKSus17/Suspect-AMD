# Guide to the AMD edition

[Español](GUIA.md) · [What it is, what it needs and how to install it](../README.md)

This edition has not been tested on an AMD card yet. Where this guide says what the program does, it is what the source says it
does.

## Before the first start

1. Install the game in the drive you like best, a fast one if you can.
2. In **Settings > Game folder** choose the folder with `game_scarlett_master.exe`.
3. In **Library > Versions** press **Download engine**, or **Add local ZIP** if you were given the engine as a ZIP.
4. In **Performance** choose what to put first (balanced, image quality or frame rate) and press **Optimize my PC**. It goes by
   your card and your screen: it is a starting point, not a measurement.
5. Press **Play**. The engine makes its shaders before the game opens. It takes long the first time, half an hour or more on some
   PCs, and only then.

**Play** tells you when something is missing. These stop the start: no Radeon with RDNA 2 or newer (the RX 6000 and later), no engine,
no game folder or a file of the game missing, or the game already running. The rest are warnings, and you decide.

## Keys

| Key | What it does |
| --- | --- |
| **F9** | Performance monitor: compact, complete and off |
| **F10** | Settings inside the game: Graphics, Display, Controls, Key bindings and Advanced |
| **Insert** | SUSPECT Menu, for story mode only. With a controller, RB and d-pad left |
| **Alt+Enter** | Full screen or window |

F9 and F10 are in English and Spanish, and follow the launcher's language. An option that waits for the next start says so.

## The picture and the frame rate

They are in **Graphics > AMD Radeon** in the launcher, and in **F10 > Graphics** in the game.

- **Upscaler**: off, FSR or XeSS. FSR is the one it starts with. FSR 4 is for the RX 9000, and the others use FSR 3.1.
- **Frame generation**: FSR makes one picture between each two of the game. It adds delay, and it needs a good frame rate to
  begin with. F9 tells the frames of the game from the made ones.
- **Anti-Lag 2**: AMD's driver shortens the delay between your hand and the picture. It is on from the start. It needs AMD Software
  24 or newer, and pauses while frame generation runs.
- **Ray tracing**: off, light or full. It is what costs most: try light first.

Change one thing at a time. **Performance > Benchmarks** compares two settings with the same route.

## Saved games

**Library > Saved games** makes copies, brings them back and brings games in from another folder. The launcher makes one by itself
after each session. **Library > Storage > Backups** makes a ZIP in `Documents\VIctory Suspect AMD Backups`, which stays when you
remove the program.

## Mods

- **SUSPECT Menu** comes with the launcher. What you change with it stays in your saved game: make a copy first. If the game does
  something odd, turn it off first, in **Mods**, and start again.
- **Your own mods** are added in **Mods**, and each one can be turned off.
- Other mods named there are downloads you choose, from their authors. Spotify Radio is the exception: we built its setup, not its
  author, and it is not signed. The launcher puts it together from the author's download and a part of its own. It changes files
  of the game, so use it on a separate copy.

## When something fails

| What happens | What to do |
| --- | --- |
| The first start seems stuck | Leave it: it is making the shaders. |
| It says that `vcruntime140.dll` or `msvcp140.dll` is missing | Install [Microsoft's Visual C++ files](https://aka.ms/vs/17/release/vc_redist.x64.exe) and open the launcher again. |
| It says there is no Radeon, and you have one | Install AMD Software again from [AMD's page](https://www.amd.com/en/support/download/drivers.html) and restart the PC. |
| It closes after you change a setting | **Tools > Diagnostics > Advanced settings > Restore stable settings**. The engine keeps them after five minutes of play without changes. |
| The last session ended badly | On **Play**, press **Start once with gentle settings**. It lowers the graphics and loads no mods, that time only. |
| Stutter, or it closes for lack of memory | Close the browser and other programs. **Tools > My PC** says what is free, and has the page file. |
| Low frame rate | Turn on FSR, lower ray tracing and lower textures if F9 shows the card's memory full. |
| Something looks wrong | Turn off frame generation, then ray tracing, then the mods, one by one, and tell us which one it was. |

If it goes on, use **Tools > Diagnostics > Create report** and send us the ZIP with your card, your version of AMD Software and the
engine's version. The logs are in **View logs**.

## Questions

**Can I have the NVIDIA edition too?** Yes. Each one has its own folder, settings, saved games and backups. Do not mix their
files: the engine of one is not for the other. Do not play with both at once: two games need far more memory.

**Does it work with the graphics inside my processor?** If they are RDNA 2 or newer (Radeon 680M, 780M or 890M, for example),
the launcher warns you and lets you try, but the engine is made for cards. With older ones it does not start the game. In a PC
with an NVIDIA card and no Radeon card it does not start it either: that PC is for the NVIDIA edition.

**Does it work on Linux?** Not this edition. The Linux client in the source is still the NVIDIA edition's.

**Does it change the game's files?** The engine does not. Some mods do, and they say so before they start.
