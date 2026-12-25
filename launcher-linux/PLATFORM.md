# Experimental Proton client

> **Not converted to AMD yet, and not part of the AMD edition.** This is still the client of the NVIDIA edition: it asks for an
> NVIDIA card and looks for its versions in that edition's repository. No release of the AMD edition has it.

`engine-1.x/` has the few files of the 1.x engine that it compiles or reads in its tests, with their notice.

This directory keeps the Linux and Steam client from revision 8cadb431, including
its shortcuts and Proton settings. From 2.1.0 on it starts the 2.x engines as the
Windows client does: `suspect.toml` through `--config`, the engine's own loading
screen and the `suspect-cache-2` cache (`src-tauri/src/toml_start.rs`). It reads
two files of the Windows client, so both download the same engine and trust the
same key: `launcher/src-tauri/engine-release.json` and `update-keys.txt`.

`scripts/prepare-version.py` sets its version with the other programs.

    victory-suspect-launcher --doctor

says what a PC lacks for a start through Proton (`src-tauri/src/doctor.rs`). The
command that installs the client, from the repository root:

    bash launcher/linux/install.sh

The native Windows client in launcher/ has its own updater. No workflow of this
repository builds or tests this client.
