# NOTICE

This is the notice of the engine of VIctory Suspect 2.2.0, from which the AMD edition has the settings that the launcher and
the engine share, and the texts (see the engine's `NOTICE.md`). Most of the files it names are of that engine and not here. On
2026-12-24 the entries on what only NVIDIA's cards and libraries use were taken out of it: DLSS, its frame generation, Ray
Reconstruction, Frame Warp and DLSS 5 are not in the AMD edition.

VIctory Suspect's engine is free software under the GNU General Public License, version 3 or later (`LICENSE`).

## What it is based on

This is a modified version of **larp-more-better v0.8.1** (commit 82a3657a, engine ec5b73a), GPL-3.0-or-later:
https://github.com/larp-more-better/larp-more-better. That program is based on **larp-frontier** by CuddlyBlanket
(commit 3355eda, GPL-3.0-or-later): https://git.gtahub.st/cuddlyblanket/larp-frontier.

Their own credits, with everyone who worked on each release, are kept word for word in
`docs/upstream/CREDITS.md` (in the package: `licenses\UPSTREAM-CREDITS.md`).

## What was changed

Modified by Suspect since 2026-12-22:

- The program, its crates, switches, settings file, folders and texts carry VIctory Suspect's names.
  `mantenimiento/importar_motor.py` in the source makes that change and lists it.
- The F9 monitor and the F10 menu are VIctory Suspect's, over the engine's own settings.
- Functions of VIctory Suspect 1.2.0 and 2.0.0 beta that this engine did not have were added, off or neutral until
  the player chooses them. Their options are the `[suspect]` section of `suspect.toml`.
- Under Wine and Proton the in-game monitor keeps the descriptor heap of a renderer it replaces until its queue has drawn
  with a newer one: after dazedanon's change in larp-more-better (441, GPL-3.0).
- The pipeline cache tries again when another program holds a shard file for a moment: after mjanda0815's pull request 341
  of larp-more-better (GPL-3.0).
- The streaming pool is no longer held to the card's free memory in the game's loading pause: after MrEikka's change in
  Jaxe (92ca932, GPL-3.0).
- The thread that shows the generated frames no longer keeps a processor core busy while the card makes them, after Bionov's
  pull request 469 of larp-more-better, and the card wakes it when one is made, after EmanuelErnesto's 304 (GPL-3.0).
- With the camera of frame generation set to `synced`, a frame without the card's camera takes the game's and keeps the
  generator's history: JD-Espinoza's pull request 534 of larp-more-better (GPL-3.0).
- The tiles of render targets that share memory keep their place across addresses with no memory and memory shown twice:
  recompdev/tequila's fd7a1c7 (GPL-3.0-or-later), by way of pull request 614 of larp-more-better (GPL-3.0).
- A sampler the game makes in the plain form of D3D12 is made from the game's words: after mjanda0815's pull request 350 of
  larp-more-better (GPL-3.0).
- The use of a view is noted often enough that one in use every frame is not let go and made again: pull request 613 of
  larp-more-better (GPL-3.0).
- Streamed archives are read at normal disk priority: pull request 623 of larp-more-better (GPL-3.0).
- With HDR10 output, the interface is told from the picture by the shaders the game lays it with there, for frame generation:
  the pair of shaders is known from the Kelvaroq contributors' engine
  (GPL-3.0-or-later), whose notes say that larp-frontier (cuddlyblanket and contributors) first found that draw.
- An object that had no place the frame before is no longer given its whole position on the map as its speed, which had the
  ray-traced sun shadows of still things show dots: manupa14's pull request 578 of larp-more-better (GPL-3.0).
- The two halves of a group of the far trees' and models' culling wait for each other before they read each other's list:
  manupa14's pull request 571 of larp-more-better (GPL-3.0).
- Six programs of the reflections' cut-out surfaces judge each pixel by its own opacity: ZakME's pull request 459 of
  larp-more-better (GPL-3.0).
- The filter of the lamps' ray-traced shadows divides the sum of its nine samples by nine, and the pixels it finishes early keep
  their own value: MaximiliumM's pull request 683 of larp-more-better, with PegasusVI's division (GPL-3.0). The same pull
  request found that these shadows were added up by half tiles, that one of their programs read memory nobody had written, and
  that another asked for a lamp's flag pixel by pixel, so that most of them went without one of its rays.
- The two halves of a lamp shadow tile wait before the tile's marks are cleared: hodenbaer's pull request 2460 of VODKA and
  Kelvaroq (GPL-3.0-or-later).
- The noise at the edge of the reflections' reach takes the whole number of the frame: Bionov's pull request 552 of
  larp-more-better (GPL-3.0).
- The lamps' shadow mask holds the visibility and not its square root: found by Fidelity (808squigg), which larp-dilih and
  Kelvaroq took up (GPL-3.0-or-later).
- Behind an upscaler, streamed textures keep the distances of the output's size: after pull request 673 of
  larp-more-better (GPL-3.0), with the look at the game's own correction and the giving way for memory added.
- A card under its memory target keeps some of the streamed textures the game let go: after pull request 622 of
  larp-more-better (GPL-3.0).
- The record of the streamed textures trimmed last keeps its newer half when it is full: after pull request 498 of
  larp-more-better (GPL-3.0).
- The card memory trim no longer takes a busy look for an idle card: after pull request 497 of larp-more-better (GPL-3.0).
- A part of the card's memory is asked of Windows for the game: after pull request 740 of larp-more-better (GPL-3.0),
  which has the idea from clancy-larp 1.10 (GPL-3.0-or-later).
- With little PC memory free, the driver's mapped shader cache is taken out of the working set again: after pull request
  504 of larp-more-better (GPL-3.0).
- An update of a ray tracing structure that is missing is built in full with working memory of the engine's own where the
  game's is too small: after ExzoTikStyle's and vanya890's pull request 373 of LarpCity, by way of 808squigg's Fidelity
  (cb89e71, GPL-3.0-or-later).
- The ray traces of the indirect light's probes run in parts where they are too large for one dispatch, and what runs in
  parts is not charged to the budget of the list's indirect work: after 808squigg's Fidelity (9785735, GPL-3.0-or-later). The
  budget and the parts of the final gather at 5120x2160 are there after trustno1-coder's pull request 983 of Darner and
  skuza's VODKA.

The parts taken from VIctory Suspect's earlier engine descend from VIctory Bogdy V2.5.0 (GPL-3.0-or-later), modified by
Suspect since 2026-12-16, and, through it, from other GPL-3.0 programs. Their notice, with every author, is in
`docs/upstream/NOTICE-previous-engine.md` (in the package: `licenses\PREVIOUS-ENGINE-NOTICE.md`). The names of files in it
were brought up to this program's on 2026-12-22; it says there what else was changed.

Fixes of VODKA v0.9.0 (GPL-3.0-or-later), a sibling of the engine this one is based on, adapted by hand on 2026-12-23:

- Zeros instead of old upload memory where a piece's system copy cannot be read: skuzadev (a9ddea7).
- Short waits before a DirectStorage read refused for lack of memory fails: VGLALALA (PR 4657), over the recovery of
  Elijah-J (PR 2619).
- The barrier before the distant windows' draws: BUZZARDGTA (PR 4360), after a design by Obuk0 (ae22008).
- One thread at a time for the first bind of a pipeline: HombaGay420 (PR 2656; 42d8d12, faade50).
- The reflection lighting after the part that sets its shared block: skuzadev, reported by Baboi2 (7de8424).
- The switch that skips a `Sleep(0)` in the middle of a recording task: skuzadev (d16acab).
- The mip readback that keeps its resources until the copy has finished: harkis123 (PR 4841; 2757e8c).

The catch at the end of the game's pool of render records (`apps/suspect/src/poolend.rs`) is sanleesam's, of VODKA (PR 3802,
GPL-3.0-or-later), which VIctory Suspect 1.x had too: brought to this engine on 2026-12-24.

The guard in the game's check of a model that an object does not have (`apps/suspect/src/model_check.rs`) is the Kelvaroq
contributors' work, of build 9 of Kelvaroq-Resurrectum 0.4.0 (https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum,
e7ba556, GPL-3.0-or-later), adapted by hand on 2026-12-24. The head of the file says what was changed.
From VODKA v0.9.2 (GPL-3.0-or-later), adapted by hand on 2026-12-24: the hair's colour tables read where the title
records their copy (`crates/suspect-gpu/src/hairtables.rs`), by sanleesam, pedrovl97-netizen, fromthemoonx and 1tsethan
(issue 4932, PR 1881; 31c12b6, 2d2073b, 67ab19f), put into VODKA by skuzadev. Changed here: a copy whose rows cannot be
read there, or which its own list writes first, is left to the submission instead of dropped; the pass is known by a mark
its pipeline gets when it is made; and there is a switch.
Of VODKA v0.9.1 (GPL-3.0-or-later), adapted by hand on 2026-12-24:

- The memory that the render targets share ranked high on every card: skuzadev (05c43d6, e82676a, 7ace602), after LarpCity's.
- Geometry whose first upload found no memory is not shown from the card: Ibn_batutta (322b6ac).
- The game's streaming ring read in the order the game filled it, and before it what the game waits for: skuzadev (e06be48,
  ab92a48), after LarpCity's (#3791).

Frame generation's motion of moving shadows (`crates/suspect-gpu/src/shadowmotion.rs` and `.hlsl`) is LarpCity's
`fg_shadow_motion` (GPL-3.0-or-later; b38c5ee2, 2531ab36, 2ea96304) in the form Amelo32 gave it in his larp
(https://github.com/Amelo32/larp, d3b3ea8c3f, GPL-3.0-or-later), adapted by hand on 2026-12-23. The head of the file says
what was changed.

Fixes of play and of the picture on other screens, adapted by hand on 2026-12-24 (GPL-3.0-or-later). The numbers with # are
pull requests of larp-more-better, unless another program is named:

- The monitor's size is only taken when the game can draw it: #484.
- The program tells Windows itself that it handles the screen's scaling: #738.
- The presenter takes the game's window by its making, and not one that a mod opened: #742.
- HDR refused by the screen's mode goes back to SDR instead of a washed picture: man4red's 4134 in VODKA (72eb435, 39d5729).
- Loading pictures whole on screens wider than 16:9 (`apps/suspect/src/loading_art.rs`): UnknownSafe's #721, after
  VI-Ultrawide by outcome.
- 3840x1080 in the list of sizes: Harsh Agarwal's #603.
- What the mouse does in minigames (`crates/suspect-hle/src/modules/gameinput/own/minigame.rs`): from VIctory Suspect 1.2.0,
  whose scan and lists it shares with VODKA; the drill's controls are @Strykus' (VODKA's 1084).
- The mouse buttons in an open weapon or radio wheel at the wheel of a car: reported by @Lucas_M54, VODKA 9339e18.
- A map marker where the cursor is (`crates/suspect-hle/src/mapmark.rs`): @twinsticks' 19 in VODKA (27988e9).
- Two crashes of the game's scripts that are recovered from (`crates/suspect-loader/src/script_guard.rs`): VODKA (824373f,
  1d09592, 99fc71d), after LinkoArts and ka1qux, with @sanleesam's 3781.
- Phone photos read at the row pitch of their copy: Aintor (VGLALALA/vodka-rdna 118), in VODKA since 0.8.1, in the port of
  recompdev/tequila (5caa26f) and #605.
The engine's own resolve of the indirect light over the frames (`crates/suspect-gpu/src/shader_replace/probe_resolve.rs`, the
`.hlsl` and the tests beside it) is adapted on 2026-12-24 from 808squigg's Fidelity (9785735, GPL-3.0-or-later). Fidelity has it
from dariusnv's claude-project (ce8876e), over sanleesam's work in VODKA (PR 3801 and 4006), with earlier work by LarpCeption
(793253853), hako (7356eea21) and moritz-eckhard-nickel (VI-M, 108eaa596), a check KrakeKrip suggested, and luoshengjin's in
Darner (PR 1161). That it is part of the engine, chosen before the folder's files, and most of its tests are after build 19 of
Kelvaroq-Resurrectum (copyright (C) 2026 the Kelvaroq contributors, GPL-3.0-or-later). The heads of the files say what was
changed.
The settings of the game's block, adapted by hand on 2026-12-24:

- The three light levels that the game's own settings never raise, written only over a value that is one of their levels
  (`crates/suspect-hle/src/settings/hidden.rs`): the Kelvaroq contributors' `hidden.rs` of Kelvaroq-Resurrectum
  (https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum, e7ba556, GPL-3.0-or-later). The fields were found by fever308,
  their levels by 808squigg (Fidelity 1.7.2, GPL-3.0-or-later).
- The count that keeps the screen probes of Ultra's global illumination within what the game can tell apart
  (`crates/suspect-hle/src/rtultra.rs`): the Kelvaroq contributors' `raytracing/reflections.rs`, of the same version.
- The graphics preset Best picture, whose values go by the memory of the card
  (`crates/suspect-settings-core/src/presets.rs`): the idea is the Kelvaroq contributors', and which fields the game
  reads and what each level does come from the trace by 808squigg (Fidelity 1.7.2). The values are DKSuspect's.

Corrections of the game's own picture, brought by hand on 2026-12-24 from Fidelity 1.7.2 by 808squigg
(`9785735`, GPL-3.0-or-later), which has them from PengVIn (unstable `ca1766e`, GPL-3.0-or-later):

- The far corners of the area of full detail in double precision (`crates/suspect-game/src/cull_area.rs`,
  `apps/suspect/src/hooks/cull_area.rs`).
- The phone without a step of the exposure (`crates/suspect-game/src/phone_exposure.rs`,
  `apps/suspect/src/hooks/phone_exposure.rs`).

Comments in the source that credit other projects or name their issues are left as their authors wrote them.

## Libraries and runtime files

`packaging/licenses/THIRD-PARTY.txt` (in the package: `licenses\THIRD-PARTY.txt`) lists them with their licences.