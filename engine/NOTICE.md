# NOTICE

The engine of VIctory Suspect's AMD edition is free software under the GNU General Public License, version 3 or later
(`LICENSE`).

## What it is based on

This is a modified version of **vodka-rdna v1.5.0-pre.3** (commit 84034f3640bd9ada041d774323a9e817baae41ce),
GPL-3.0-or-later, by VGLALALA: https://git.gtahub.st/VGLALALA/vodka-rdna. That program is based on **VODKA** by skuza-oss
and its contributors (GPL-3.0-or-later).

Its own description, its list of changes and its credits, with everyone whose work is in it, are kept in
`docs/upstream/README.md` ("License and credits") and `docs/upstream/CHANGELOG.md`, in its authors' words, without the parts
that are only about NVIDIA's cards and libraries. Among them are the contributors of larpcity/larp, iceboerg00's larp-amd,
VIctory by Marvisak, OceanDrive, GIMZZY, DropItLikeItsHot, MiniXS, Boxon, recompdev/Tequila, Community Enhanced larp and
VI-Ultrawide by outcome.

## What was changed

Modified by Suspect since 2026-12-24:

- The program, its crates, switches, folders and texts carry VIctory Suspect's names. `mantenimiento/importar_motor.py` in
  the source makes that change and lists it; `docs/upstream/IMPORT.json` says from which commit.
- Its launcher, its packaging and its plans are not here: VIctory Suspect has its own.
- It is made for AMD's cards. What only an NVIDIA card used was taken out of the source, with its options, texts, tests and
  licences: DLSS and its frame generation, NGX, Streamline, Reflex, Frame Warp, Ray Reconstruction, NVAPI and the driver's
  profiles, the MFG unlocker, Aftermath and NVIDIA Image Scaling. So was the DLSS 5 network on AMD cards, which needs a model
  made from a file of NVIDIA's.

## What comes from elsewhere

The settings the launcher and the engine share (`crates/suspect-settings-core`), the texts (`locales`) and `packaging` come
from the engine of VIctory Suspect 2.2.0, a modified version of **larp-more-better v0.8.1**, which is based on **larp-frontier** by
CuddlyBlanket (all GPL-3.0-or-later). Its notice, with the authors, is in `docs/upstream/NOTICE-first-amd-engine.md`, and the
credits of larp-more-better in `docs/upstream/CREDITS.md`. What VIctory Suspect 1.x brought to it is in
`docs/upstream/NOTICE-previous-engine.md`.

The replacement shaders (`shaders/replace`), whose sources vodka-rdna does not keep, are those of **VODKA v0.8.1** by
skuza-oss and its contributors (GPL-3.0-or-later): 77 of them, with the two includes, the `.views` and `.interface` files
and the `README.md`. Four more (`2dc364df5d3278b8`, `34fb51b8a0312e82`, `940c2635dc1312f4`, `f0c91b4d2578f5bf`) are of
VODKA v0.5.5, from vodka-rdna's commit 14158a92: v0.8.1's need bindings this engine does not have.
`docs/upstream/shader-pack.sha256` is vodka-rdna's list of the compiled ones.

Comments in the source that credit other projects or name their issues are left as their authors wrote them.

## Libraries and runtime files

`packaging/licenses/THIRD-PARTY.txt` lists them with their licences. The licences of the sources that are in this tree are
beside them (`third-party`, `crates/suspect-gpu/d3d12ma`, `crates/suspect-ultrawide`).
