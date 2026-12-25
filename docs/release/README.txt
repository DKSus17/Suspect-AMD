VICTORY SUSPECT, AMD EDITION
============================
(Español: LEEME.txt)

An engine and a launcher for Windows that run your own copy of the game on an AMD Radeon card. Free and open source.
No game files are included.

IT IS NEW AND HAS NOT BEEN TESTED ON AN AMD CARD. We have no Radeon to try it on. It may not start, or show a wrong picture.
If you try it, tell us how it went, well or badly.

With an NVIDIA card, use the NVIDIA edition. It is another program, and both can be on one PC.


WHAT YOU NEED
-------------
- An AMD Radeon RX 6000, RX 7000 or RX 9000. The launcher does not start the game on an older one.
- AMD Software (Adrenalin) 26.12.1 or newer is recommended.
- 64-bit Windows 10 or 11, and a processor with AVX2.
- Your own copy of the game, best on your fastest drive, and 10 GB free for the shaders.
- About 18 GB free between RAM and page file. The launcher warns you when there is less.
- If the launcher says that vcruntime140.dll or msvcp140.dll is missing, install this from Microsoft and open it again:
  https://aka.ms/vs/17/release/vc_redist.x64.exe


INSTALL
-------
1. If you downloaded everything in one ZIP, extract it first (right-click > "Extract All"). Keep all the files in one folder.
   Do not extract the ZIP whose name begins with VIctory-Suspect-Engine.
2. Open VIctory-Suspect-Launcher.exe. It is not signed, so Windows may show a blue notice. To go on: "More info" > "Run
   anyway". If your antivirus blocks it, do not turn the antivirus off: check the file (see CHECK THE FILES) and tell us.
3. Settings > "Game folder": choose the folder that has game_scarlett_master.exe.
4. Library > Versions > "Download engine". With the engine's ZIP beside the launcher it takes that one and downloads nothing.
   Check that it then says "In use".
5. Performance > "Optimize my PC". It chooses the settings for your card and your screen.
6. Press Play. The first start makes the shaders and can take half an hour or more. Do not close it: the game opens by itself.


IN THE GAME
-----------
- F9: performance monitor. Each press goes on to compact, complete and off.
- F10: settings, with an explanation of each one. Some wait for the next start, and the menu says so.
- Insert: SUSPECT Menu, for story mode only. With a controller, RB and d-pad left. What you change with it stays in your saved
  game: make a copy first, in Library > Saved games > "Make a copy". You can turn it off in Mods.
- The picture: FSR is on from the start, and XeSS is there as another choice. Frame generation is in the same place. Anti-Lag 2
  is on from the start and pauses while frame generation runs.


IF SOMETHING GOES WRONG
-----------------------
- The first start seems stuck: it can take a long time. Leave it open.
- The game does something odd: turn SUSPECT Menu off in Mods and try again.
- It closes after you change a setting: Tools > Diagnostics > "Advanced settings" > "Restore stable settings". The engine keeps
  them after five minutes of play without changes.
- The last session ended badly: in Play, press "Start once with gentle settings".
- It stutters or runs short of memory: close the browser and other programs before you play.


REPORT A PROBLEM
----------------
1. Tools > Diagnostics > "Create report". It makes a ZIP and sends nothing: you send it. The launcher takes your user name, your
   PC's name and your folders out of it.
2. Say what you were doing, your card, your version of AMD Software and your processor. If the picture is wrong, a photo or a
   video helps a lot.
3. Write to us on Fluxer (https://fluxer.gg/yH120KAu).


CHECK THE FILES
---------------
SHA256SUMS.txt has the SHA-256 of each file. Open PowerShell in the folder where you have them and write, for example:
  Get-FileHash .\VIctory-Suspect-Launcher.exe
The "Hash" it shows has to be the one in SHA256SUMS.txt. Capital letters make no difference.


REMOVE
------
Almost everything is in %LOCALAPPDATA%\VIctorySuspectAMD, also your saved games and the copies you made in Saved games.
1. To keep your saved games, first go to Library > Storage > "Backups" > "Back up now" and check that the ZIP is in the folder
   shown there (Documents\VIctory Suspect AMD Backups, unless you changed it). It holds the games in use, not the copies in Saved
   games. Your mods are in the mods folder of VIctorySuspectAMD: copy out what you want to keep.
2. Close the game and the launcher.
3. Delete these: %LOCALAPPDATA%\VIctorySuspectAMD
                 %LOCALAPPDATA%\com.suspect.victory.amd.launcher
                 the launcher and its shortcuts
   To reach the two folders, type %LOCALAPPDATA% in File Explorer's address bar. If you moved the shader cache, it is where you
   put it.
Your screenshots stay in Pictures\VIctory Suspect Screenshots.

If you also have the NVIDIA edition, do not touch its folders. They are the ones without AMD in their names: VIctorySuspect,
com.suspect.victory.launcher and VIctory Suspect Backups.


LICENCE AND CREDITS
-------------------
VIctory Suspect is free software under the GPL-3.0 or later. It is built on other free projects, named in NOTICE.md. SUSPECT Menu
is a modified version of VISE 0.9.5 by letilav0 (MIT licence). The credits (NOTICE.md) and the licences of others are in the
licences ZIP, and the source code is in its own ZIP.
It is not affiliated with AMD, with the makers or publishers of the game, or with Microsoft.
