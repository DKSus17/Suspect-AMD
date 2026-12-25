# SPDX-License-Identifier: GPL-3.0-or-later
"""Imports a commit of vodka-rdna into a new folder under VIctory Suspect's names: the engine of the AMD edition.

    python importar_motor.py <git checkout of vodka-rdna> <commit> <output folder>

The output folder must not exist: this script never overwrites a tree. It works on bytes and stops at the
first site it does not recognise, so a new version is never renamed half-way.

Credits, licence texts and what a comment says of other people's repositories are kept word for word (GPL-3.0
sections 4 and 5). The project's README.md and CHANGELOG.md go to docs/upstream unchanged: in the repository the parts
that are only about NVIDIA are cut from them by hand, and each says so at its top, so do that again after an import.
"""
import io
import json
import re
import subprocess
import sys
import tarfile
from pathlib import Path

# Not part of the engine: the launcher, its CI, its packaging and plans, and the library that is built apart.
LEFT_OUT = ("launcher/", ".github/", ".claude/", ".portwatch", "docs/", "scripts/", "native/", "pipelines-list/", "README.zh-CN.md", ".gitignore")
KEPT_OF_THOSE = {"scripts/test-route-example.txt": "crates/suspect-hle/src/modules/gameinput/script/test-route-example.txt",
                 "launcher/src/theme.css": "crates/suspect-overlay/assets/theme.css"}
VERBATIM = {"CHANGELOG.md": "docs/upstream/CHANGELOG.md", "README.md": "docs/upstream/README.md"}
RAW_SUFFIX = (".dxil", ".rootsig", ".bin", ".ttf", ".otf", ".sig", ".png", ".ico", ".rgba", ".dll", ".wav", ".opus")
RAW_NAMES = re.compile(r"(^|/)(LICENSE|LICENCE|COPYING|NOTICES?|CREDITS)([.-][^/]*)?$", re.I)

# Sites a text rename breaks without a compile error, or that need a fixed length. (file, old, new)
BY_HAND = [
    ("crates/larp-hle/src/modules/gameinput.rs", b'id[..4].copy_from_slice(b"larp")', b'id[..7].copy_from_slice(b"suspect")'),
    ("crates/larp-hle/src/modules/dstorage/store.rs", rb'b"larp dstorage\0\0\0"', b'b"suspect dstorage"'),
    ("crates/larp-pipeline/src/pack.rs", rb'*b"larp cache-v06\0\x01"', rb'*b"suspect cachev6\x01"'),
    # The program is one more crate of the layer for the log's filter.
    ("crates/larp-core/src/logging.rs", b'"info,larp=debug"', b'"info,suspect=debug,victory_suspect=debug"'),
    # Another program of ours that runs is known by its file.
    ("crates/larp-gpu/src/pipeline/offline.rs", b'"larp.exe", "vodka.exe", "vodka-znver5.exe"', b'"victory-suspect.exe", "victory-suspect-znver5.exe"'),
    ("crates/larp-gpu/src/pipeline/offline.rs", b'["vodka.exe", "VODKA-ZNVER5.EXE", "larp.exe", "renamed.exe"]', b'["victory-suspect.exe", "VICTORY-SUSPECT-ZNVER5.EXE", "renamed.exe"]'),
    ("crates/larp-hle/src/modules/gameinput/script/steps.rs", b'include_str!("../../../../../../scripts/test-route-example.txt")', b'include_str!("test-route-example.txt")'),
    ("crates/larp-overlay/src/theme.rs", b'include_str!("../../../launcher/src/theme.css")', b'include_str!("../assets/theme.css")'),
    ("crates/larp-overlay/src/perf/draw.rs", b'"VODKA-RDNA"', b'"VIctory Suspect"'),
    ("crates/larp-overlay/src/settings/draw.rs", b'"VODKA-RDNA {}"', b'"VIctory Suspect {}"'),
    ("crates/larp-hle/src/modules/display.rs", b'"VODKA Screenshots"', b'"VIctory Suspect Screenshots"'),
    ("crates/larp-hle/src/modules/display.rs", b'"VODKA Snapmatic"', b'"VIctory Suspect Snapmatic"'),
    ("apps/larp/src/main.rs", b'name = "vodka",', b'name = "victory-suspect",'),
    ("apps/larp/src/main.rs", "VODKA \u2014 Run an Xbox Series title natively on Windows".encode(), "VIctory Suspect, AMD edition: runs an Xbox Series title natively on Windows".encode()),
    ("apps/larp/Cargo.toml", b'name = "vodka"', b'name = "victory-suspect"'),
    ("apps/larp/Cargo.toml", b'name = "larp"\n', b'name = "suspect"\ndefault-run = "victory-suspect"\n'),
]

# What names other people's work, kept as written: repositories with their owner, issues, versions and forks.
PEOPLE = [
    rb"[Ll]arp[Cc]ity's `apps/larp/src/\w+\.rs`", rb"larp-more-better v[\d.]+ `apps/larp/src/\w+\.rs`",
    rb"MiniXS \(GPL-3\.0\), crates/larp-hle/src/modules/bink\.rs", rb"larp-nomesh-patch \(crates/larp-gpu/src/\w+\.rs\)",
    rb"[Ll]arp[Cc]ity(?:/larp)?(?:'s)?(?: ?(?:PR )?#\d+)?", rb"(?<![\w./-])(?!apps/|crates/)[A-Za-z0-9][\w.-]*/[Ll]arp[\w-]*(?:#\d+)?",
    rb"\b(?:clancy-larp|VIda-LARP|LarpCeption|larp-(?:amd|more-better|nomesh-patch|weather-fix|nerr|dilih|frontier|winner))\b(?: ?#\d+)?",
    rb"\blarp (?=#\d{2,5})", rb"SAS CNF LARP", rb"larp \(CNF build\)", rb"Gimzzy\w*", rb"skuza-oss/vodka(?: ?#\d+)?", rb"VGLALALA/vodka(?:-rdna)?(?: ?#\d+)?",
]
# In a comment VODKA is a credit, except as the name of the program.
COMMENT = re.compile(rb"(?://|^\s*#|^\s*;|^\s*\*).*$", re.M)
VODKA_WORD = re.compile(rb"(?i:vodka)(?:-rdna)?(?![\w-]*\.exe)(?!_)")

RULES = [
    # program files
    (rb"(?i:\bvodka)(-launcher|-znver5)?\.exe\b", rb"victory-suspect\1.exe"),
    (rb"(?<![\w/-])larp(-znver5|-diag)?\.exe\b", rb"victory-suspect\1.exe"),
    # folders on disk: the AMD edition's own, beside the other one's
    (rb'\.join\("larp"\)', b'.join("VIctorySuspectAMD")'),
    (rb"%LOCALAPPDATA%\\larp\b", rb"%LOCALAPPDATA%\\VIctorySuspectAMD"),
    # everything else
    (rb"VODKA", b"SUSPECT"),
    (rb"Vodka", b"Suspect"),
    (rb"vodka", b"suspect"),
    (rb"LARP", b"SUSPECT"),
    (rb"Larp", b"Suspect"),
    (rb"larp", b"suspect"),
]
RULES = [(re.compile(p), r) for p, r in RULES]


def new_path(path):
    return path.replace("larp", "suspect").replace("Larp", "Suspect")


def rename(path, data):
    kept = []

    def hide(m):
        kept.append(m.group(0))
        return b"\x01K%d\x02" % (len(kept) - 1)

    for pattern in PEOPLE:
        data = re.sub(pattern, hide, data)
    if not path.endswith((".toml", ".lock")):
        data = COMMENT.sub(lambda m: VODKA_WORD.sub(hide, m.group(0)), data)
    for pattern, to in RULES:
        data = pattern.sub(to, data)
    # A mask inside a mask: the last one made is the outer one.
    for i in range(len(kept) - 1, -1, -1):
        data = data.replace(b"\x01K%d\x02" % i, kept[i])
    return data


def main():
    source, commit, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    if out.exists():
        sys.exit(f"{out} already exists")
    sha = subprocess.check_output(["git", "-C", str(source), "rev-parse", f"{commit}^{{commit}}"], text=True).strip()
    # The user's own autocrlf must not change the files' line endings.
    tar = subprocess.check_output(
        ["git", "-C", str(source), "-c", "core.autocrlf=false", "-c", "core.eol=lf", "archive", "--format=tar", sha])
    files, switches = {}, set()
    with tarfile.open(fileobj=io.BytesIO(tar)) as t:
        for member in t:
            if member.isfile() and (member.name in KEPT_OF_THOSE or not member.name.startswith(LEFT_OUT)):
                files[member.name] = t.extractfile(member).read()

    for path, old, new in BY_HAND:
        data = files.get(path)
        if data is None:
            sys.exit(f"by hand: {path} is not in this version")
        if old not in data:
            sys.exit(f"by hand: not found in {path}: {old!r}")
        files[path] = data.replace(old, new)

    written, seen = 0, {}
    for path, data in files.items():
        target = VERBATIM.get(path) or KEPT_OF_THOSE.get(path) or new_path(path)
        if path not in VERBATIM and not (path.endswith(RAW_SUFFIX) or RAW_NAMES.search(path) or path.startswith("third-party/")):
            switches.update(re.findall(rb"LARP_[A-Z0-9_]+", data))
            data = rename(path, data)
        if target in seen:
            sys.exit(f"{path} and {seen[target]} would both be {target}")
        seen[target] = path
        file = out / target
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(data)
        written += 1
    (out / "docs/upstream/IMPORT.json").write_text(json.dumps({
        "source": "https://git.gtahub.st/VGLALALA/vodka-rdna", "commit": sha,
        "files": written, "switches": len(switches)}, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{sha}: {written} files, {len(switches)} switches renamed -> {out}")


if __name__ == "__main__":
    main()