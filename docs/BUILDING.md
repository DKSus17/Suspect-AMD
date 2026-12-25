# Building the AMD edition

[Home](../README.md) · Windows x64 only

## What it takes

- Git and PowerShell 7. Windows PowerShell 5.1 does not do.
- Visual Studio 2022 or its Build Tools, with **Desktop development with C++**.
- The Windows SDK 10.0.26100, for `rc.exe` and `dxc.exe`. The newest `dxc.exe` of the SDK is used, or the one that the `DXC` variable names.
- Rust with rustup. The version is the one in [rust-toolchain.toml](../engine/rust-toolchain.toml).
- Python 3.12 or newer for the scripts in Python, and Node.js only for the preview of the window.

The build scripts do not use the network. Download the libraries once, and again when a `Cargo.lock` changes:

```powershell
cargo fetch --locked --manifest-path engine\Cargo.toml
cargo fetch --locked --manifest-path launcher\src-tauri\Cargo.toml
```

## The two programs

From the root of a clean checkout:

```powershell
pwsh -File scripts\build-engine.ps1
pwsh -File scripts\build-launcher.ps1
```

The engine goes to a folder of its own in `build\engine`, and the launcher to `dist\launcher`. The `build-info.json` beside each
one says which commit it is of.

**From a source ZIP:** the scripts write the commit in what they build, so the folder needs one. Extract the ZIP and, in its
folder, before anything else:

```powershell
git init
git add --all
git commit -m "Source"
```

## The engine's package

The launcher installs the engine from a ZIP that also has the runtime files of other makers: Microsoft's Direct3D 12 runtime, SDL,
AMD's FidelityFX and Intel's XeSS. They are not in this repository, and no script downloads them. Put them in a folder and give it
to [package-engine.ps1](../scripts/package-engine.ps1), which says which files it wants and takes only the ones it knows by their
SHA-256:

```powershell
pwsh -File scripts\package-engine.ps1 -Artifact build\engine\<folder> -RuntimeDlls <folder with D3D12\, fsr\, xess\ and SDL3.dll>
```

It leaves the package in `dist\engine\v<version>`. In the launcher, **Library > Versions > Add local ZIP** installs it.

## Tests

```powershell
# Engine. The graphics and loader tests share one device: one at a time.
cd engine
cargo test --locked --workspace --exclude suspect-gpu --exclude suspect-loader
cargo test --locked -p suspect-gpu -p suspect-loader -- --test-threads=1

# Launcher.
cd ..\launcher\src-tauri
cargo test --locked

# Scripts and documents, from the root.
cd ..\..
python -m unittest discover -s .github/ci -p "test_*.py"
python -m unittest discover -s mantenimiento -p "test_*.py"
python -I .github/ci/links.py
```

None of them starts the game. They run on any card, so they say nothing of how the game goes on a Radeon.

On GitHub, **Build and test** and **Documentation** do the same. They only run when someone starts them, and publish nothing.

## The window without the program

`node launcher/ui-preview/serve.mjs` shows the launcher's window at `http://localhost:4173` with made-up data.

## The files of a release

Each step writes a folder on this PC. None of them uploads anything.

1. Build and package the engine, and put its version, size and SHA-256 in `launcher/src-tauri/engine-release.json`.
2. Build the launcher.
3. `python -I scripts\crate-licenses.py . <licences folder>`
4. `pwsh -File scripts\package-release.ps1 -Engine dist\engine\v<version> -Launcher dist\launcher\v<version> -Guide docs\release -Licenses <licences folder> -Name VIctory-Suspect-v<version>`
5. `python -I mantenimiento\preparar_github.py`, which signs the list that the launchers read and says what to upload. It refuses anything of the NVIDIA edition. `--help` has its options.
