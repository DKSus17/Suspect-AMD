# SPDX-License-Identifier: GPL-3.0-or-later
"""Looks at the finished files of the AMD edition, before anybody gets them (check-build.ps1 -Package runs it):

    python -I scripts\\check-package.py --package <folder of the engine> [--launcher <folder of the launcher>]
                                       [--private <folder> ...]

  every file is one that the package has a reason for, and none is NVIDIA's, by name or as a library of a program;
  the runtime files of other makers are the ones of engine/packaging/runtimes.json; one that is missing is named;
  the programs hold no folder nor name of this PC, are the build they say they are, and have the red icon and the
  version of this edition;
  the launcher carries every file of the mod menu, as it is in shared/payload.

It reads and starts nothing. Ends with 0 when all is right, 3 when only runtime files are missing, 1 for the rest.
What is private on this PC is read when it runs, and never written: a finding says which kind it is.
"""
import argparse
import hashlib
import json
import os
import re
import struct
import sys
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[1]
RUNTIMES = REPOSITORY / "engine/packaging/runtimes.json"
ICON = REPOSITORY / "launcher/branding/victory-suspect.ico"
# The sources of the replacement shaders: the package has what the build makes of each one.
SHADERS = REPOSITORY / "engine/shaders/replace"
# The list the launcher is built with: each file of the mod menu goes whole into the program.
MENU = REPOSITORY / "shared/files.rs"
# DLSS, Streamline (Reflex and frame generation), Aftermath, the driver's libraries, and what others built on them.
NVIDIA = re.compile(r"^(?:_?nvngx|sl\.|nvapi|nvlowlatency|nvofapi|nvcuda|nvoptix|nvrtx|nvtoolsext|gfsdk|gsdk)|aftermath|reflex|"
                    r"dlss|mfgunlocker|streamline", re.I)
PROGRAMS = ("victory-suspect.exe", "victory-suspect-znver5.exe")
OWN = re.compile(r"build-info\.json|LICENSE|NOTICE\.md|SOURCE\.txt|INCOMPLETE\.txt|licenses/[\w.-]+\.(?:txt|md)|"
                 r"shader-replace/[0-9a-f]{16}\.(?:compute|pixel|vertex|mesh)\.(?:dxil|views|interface)")
# A whole path with a drive. Those of Windows itself and of its SDK are the same on every PC.
DRIVE = re.compile(r"(?<![A-Za-z0-9])[A-Za-z]:[\\/]+(?=[\w.-]{3})[^\"'<>|*?\s:;,)\]}]+")
EVERY_PC = re.compile(r"[a-z]:[\\/](?:windows|program ?files|programdata)\b", re.I)


class Program:
    """What of a Windows program or library is needed here, from its bytes: it is never loaded."""

    def __init__(self, data):
        self.data = data
        head = self.number(0x3C)
        if data[:2] != b"MZ" or data[head:head + 4] != b"PE\0\0":
            raise ValueError("not a Windows program")
        self.machine, sections = struct.unpack_from("<HH", data, head + 4)
        optional = head + 24
        wide = struct.unpack_from("<H", data, optional)[0] == 0x20B
        table = optional + (112 if wide else 96)
        self.folders = [struct.unpack_from("<II", data, table + 8 * i) for i in range(self.number(table - 4))]
        first = optional + struct.unpack_from("<H", data, head + 20)[0]
        self.sections = [struct.unpack_from("<8sIIII", data, first + 40 * i)[1:] for i in range(sections)]
        self.base = struct.unpack_from("<Q" if wide else "<I", data, optional + (24 if wide else 28))[0]

    def number(self, at):
        return struct.unpack_from("<I", self.data, at)[0]

    def at(self, address):
        for size, start, stored, offset in self.sections:
            if start <= address < start + max(size, stored):
                return offset + address - start
        raise ValueError("an address outside the file")

    def text(self, address):
        at = self.at(address)
        return self.data[at:self.data.index(b"\0", at)].decode("latin-1")

    def folder(self, index):
        return self.folders[index] if index < len(self.folders) else (0, 0)

    def libraries(self):
        """The libraries it is linked with, those loaded at their first use too."""
        found = []
        for index, size, name in ((1, 20, 12), (13, 32, 4)):
            address = self.folder(index)[0]
            if not address:
                continue
            at = self.at(address)
            while self.number(at + name):
                found.append(self.text(self.number(at + name)))
                at += size
        return found

    def exports(self):
        address = self.folder(0)[0]
        if not address:
            return {}
        at = self.at(address)
        functions, names, ordinals = (self.at(self.number(at + o)) for o in (28, 32, 36))
        return {self.text(self.number(names + 4 * i)): self.number(functions + 4 * struct.unpack_from("<H", self.data, ordinals + 2 * i)[0])
                for i in range(self.number(at + 24))}

    def resources(self, kind):
        """{name or number: bytes} of the resources of a kind, in whichever language."""
        address = self.folder(2)[0]
        if not address:
            return {}
        root = self.at(address)

        def entries(at):
            named, numbered = struct.unpack_from("<HH", self.data, at + 12)
            for i in range(named + numbered):
                name, to = struct.unpack_from("<II", self.data, at + 16 + 8 * i)
                yield name, root + (to & 0x7FFFFFFF)
        found = {}
        for number, names in entries(root):
            if number == kind:
                for name, languages in entries(names):
                    for _, leaf in entries(languages):
                        start, size = struct.unpack_from("<II", self.data, leaf)
                        found[name] = self.data[self.at(start):self.at(start) + size]
        return found

    def icon(self):
        """The images of the first icon, which is the one Windows shows."""
        groups, images = self.resources(14), self.resources(3)
        if not groups:
            return []
        first = groups[min(groups)]
        return [images[struct.unpack_from("<H", first, 6 + 14 * i + 12)[0]] for i in range(struct.unpack_from("<H", first, 4)[0])]

    def version(self):
        text = next(iter(self.resources(16).values()), b"").decode("utf-16-le", "replace")
        return dict(re.findall(r"(CompanyName|FileDescription|FileVersion|LegalCopyright|OriginalFilename|ProductName|ProductVersion)\0+([^\0]+)", text))

    def symbols(self):
        """The name of its .pdb, as it is written in it."""
        address, size = self.folder(6)
        for i in range(size // 28 if address else 0):
            kind, length, _, at = struct.unpack_from("<IIII", self.data, self.at(address) + 28 * i + 12)
            if kind == 2 and self.data[at:at + 4] == b"RSDS":
                return self.data[at + 24:at + length].split(b"\0")[0].decode("utf-8", "replace")
        return ""


def strings(data):
    """Its texts of six letters and more, one byte a letter and two."""
    for m in re.finditer(rb"[\x20-\x7e]{6,}", data):
        yield m.start(), m[0].decode("ascii")
    for m in re.finditer(rb"(?:[\x20-\x7e]\0){6,}", data):
        yield m.start(), m[0].decode("utf-16-le")


def private_words(folders):
    home = Path.home()
    words = {"the user's folder": [str(home)], "a folder of this work": [str(REPOSITORY), *map(str, folders)],
             "the user's name": [home.name, os.environ.get("USERNAME", "")], "this PC's name": [os.environ.get("COMPUTERNAME", "")]}
    found = []
    for kind, given in words.items():
        for word in {w for w in given if len(w) > 3}:
            # Either slash, once or doubled as in a quoted text; a name only as a whole word.
            text = r"[\\/]+".join(map(re.escape, re.split(r"[\\/]+", word)))
            found.append((kind, re.compile(r"(?<![A-Za-z0-9])%s(?![A-Za-z0-9])" % text, re.I)))
    return found


def images_of(ico):
    data = ico.read_bytes()
    count = struct.unpack_from("<H", data, 4)[0]
    places = [struct.unpack_from("<II", data, 6 + 16 * i + 8) for i in range(count)]
    return [data[at:at + size] for size, at in places]


class Check:
    def __init__(self, private):
        self.private, self.wrong, self.missing = private_words(private), [], []

    def say(self, right, what, more=()):
        print("%s  %s" % ("ok   " if right else "WRONG", what))
        for line in list(more)[:20]:
            print("         %s" % line)
        if not right:
            self.wrong.append(what)

    def program(self, path, wanted, version):
        """One of our two programs: `wanted` is what its version resource has to say."""
        name, program = path.name, Program(path.read_bytes())
        libraries = program.libraries()
        bad = [n for n in libraries if NVIDIA.search(n)]
        self.say(not bad, "%s: linked with %d libraries, none of NVIDIA's" % (name, len(libraries)), bad)
        spots, seen = [], {}
        for at, text in strings(program.data):
            kinds = [kind for kind, pattern in self.private if pattern.search(text)]
            spots += ["%s at %s" % (kind, hex(at)) for kind in kinds]
            for m in DRIVE.finditer(text):
                if not kinds and not EVERY_PC.match(m[0]):
                    seen.setdefault(m[0], at)
        self.say(not spots, "%s: no name nor folder of this PC in its texts" % name, spots)
        # Somebody's folder all the same, on any PC.
        people = [p for p in seen if re.match(r"[A-Za-z]:[\\/]+(?:Users|Proyectos|Projects)[\\/]+\w", p, re.I)]
        self.say(not people, "%s: no folder of a person in its texts" % name, people)
        if seen:
            print("       other paths in it: %s" % ", ".join(sorted(seen)[:12]))
        symbols = program.symbols()
        self.say(not re.search(r"[\\/:]", symbols), "%s: its symbols are named without a folder (%s)" % (name, symbols or "none"))
        self.say(program.icon() == images_of(ICON), "%s: its icon is launcher/branding/victory-suspect.ico" % name)
        said = program.version()
        wanted = dict(wanted, FileVersion=version, ProductVersion=version)
        other = ["%s is %r, not %r" % (k, said.get(k), v) for k, v in wanted.items() if said.get(k) != v]
        other += ["%s names NVIDIA" % k for k, v in said.items() if "nvidia" in v.lower()]
        self.say(not other, "%s: Windows shows it as %s %s" % (name, said.get("FileDescription"), said.get("FileVersion")), other)
        return program

    def build(self, folder, exe, project, manifest):
        info = json.loads((folder / "build-info.json").read_text("utf-8-sig"))
        sha = hashlib.sha256(exe.read_bytes()).hexdigest()
        self.say(info.get("project") == project and info.get("sha256") == sha, "%s: the program of its build-info.json" % exe.name)
        now = re.search(r'(?m)^version = "([^"]+)"', (REPOSITORY / manifest).read_text("utf-8"))[1]
        self.say(info.get("version") == now, "%s: version %s, the one of %s" % (exe.name, info.get("version"), manifest), [] if info.get("version") == now else ["the source is %s" % now])
        self.say(not info.get("dirty"), "%s: built from commit %s without local changes" % (exe.name, info.get("commit")))
        return info

    def package(self, folder):
        listed = json.loads(RUNTIMES.read_text("utf-8"))["files"]
        runtimes = {r["file"]: r for r in listed}
        files = {p.relative_to(folder).as_posix(): p for p in sorted(folder.rglob("*")) if p.is_file()}
        nvidia = [n for n in files if any(NVIDIA.search(part) for part in n.split("/"))]
        self.say(not nvidia, "%d files, none of NVIDIA's" % len(files), nvidia)
        strange = [n for n in files if n not in runtimes and n not in PROGRAMS and not OWN.fullmatch(n)]
        self.say(not strange, "every file has a reason to be there", strange)
        for name, r in runtimes.items():
            if name not in files:
                self.missing.append(name)
                print("MISSING  %s (%s %s, %s bytes): %s" % (name, r["product"], r["version"], r["size"], r["without"]))
        other = [n for n, r in runtimes.items() if n in files and (files[n].stat().st_size, hashlib.sha256(files[n].read_bytes()).hexdigest()) != (r["size"], r["sha256"])]
        self.say(not other, "%d of the %d runtime files, each as its maker publishes it" % (len(runtimes) - len(self.missing), len(runtimes)), other)
        self.say("INCOMPLETE.txt" in files if self.missing else "INCOMPLETE.txt" not in files, "it says of itself that it is %s" % ("incomplete" if self.missing else "whole"))
        for name in runtimes:
            if name in files:
                bad = [n for n in Program(files[name].read_bytes()).libraries() if NVIDIA.search(n)]
                self.say(not bad, "%s: linked with none of NVIDIA's" % name, bad)
        shaders = [n for n in files if n.startswith("shader-replace/") and n.endswith(".dxil")]
        whole = [n for n in shaders if files[n].read_bytes()[:4] == b"DXBC"]
        self.say(shaders and shaders == whole, "shader-replace: %d shaders (the engine does not start without the folder)" % len(shaders))
        wanted = ["shader-replace/" + re.sub(r"\.hlsl$", ".dxil", p.name) for p in sorted(SHADERS.iterdir()) if p.suffix in (".hlsl", ".views", ".interface")]
        lack = [n for n in wanted if n not in files]
        self.say(not lack, "shader-replace: the %d files made from the source, all there" % len(wanted), lack)
        needed = [n for n in ("LICENSE", "NOTICE.md", "SOURCE.txt", "licenses/THIRD-PARTY.txt", *("licenses/" + r["licence"] for r in listed)) if n not in files]
        named = re.findall(r"[A-Za-z0-9.-]+-(?:LICENSE|license|NOTICES?|CREDITS|README|CHANGELOG|files)\.(?:txt|md)|[A-Za-z0-9.-]+\.txt", files["licenses/THIRD-PARTY.txt"].read_text("utf-8")) if "licenses/THIRD-PARTY.txt" in files else []
        needed += [n for n in ("licenses/" + n for n in named) if n not in files]
        self.say(not needed, "the licences, the notice and where the source is", sorted(set(needed)))
        texts = [n for n, p in files.items() if p.suffix in (".txt", ".md", ".json") or n == "LICENSE"]
        leaks = ["%s: %s" % (n, kind) for n in texts for kind, pattern in self.private if pattern.search(files[n].read_text("utf-8", "replace"))]
        self.say(not leaks, "no name nor folder of this PC in its %d texts" % len(texts), leaks)

        info = self.build(folder, folder / PROGRAMS[0], "Suspect-AMD", "engine/Cargo.toml")
        for name in PROGRAMS:
            if name not in files:
                continue
            program = self.program(files[name], {"FileDescription": "VIctory Suspect - AMD Edition", "ProductName": "VIctory Suspect AMD Edition",
                                                 "OriginalFilename": "victory-suspect.exe", "CompanyName": "Suspect"}, info["version"])
            if name == PROGRAMS[1]:
                self.say(info.get("znver5_sha256") == hashlib.sha256(program.data).hexdigest(), "%s: the one build-info.json names" % name)
            ids = set(re.findall(rb"SUSPECT-BUILD-ID:([^;]{1,80});", program.data))
            # The one for Zen 5 is another build of the same commit.
            same = ids == {info.get("buildId", "").encode()} if name == PROGRAMS[0] else len(ids) == 1 and next(iter(ids)).startswith(info["commit"].encode())
            self.say(same, "%s: its build is %s" % (name, ", ".join(i.decode() for i in ids)))
            self.say(b"suspect.toml" in program.data, "%s: names suspect.toml, by which the launcher knows how to give it the settings" % name)
            exports = program.exports()
            sdk = program.number(program.at(exports["D3D12SDKVersion"])) if "D3D12SDKVersion" in exports else None
            agility = runtimes["D3D12/D3D12Core.dll"]["version"].split(".")[1]
            self.say(str(sdk) == agility and "D3D12SDKPath" in exports, "%s: asks Windows for the Direct3D 12 runtime %s of its D3D12 folder" % (name, sdk))

    def menu(self, name, data):
        carried = re.findall(r'include_bytes!\("([^"]+)"\)', MENU.read_text("utf-8"))
        gone = [n for n in carried if not (MENU.parent / n).is_file()]
        other = [n for n in carried if n not in gone and (MENU.parent / n).read_bytes() not in data]
        self.say(carried and not gone, "shared: the %d files of the mod menu are there" % len(carried), ["%s is missing" % n for n in gone])
        self.say(not other, "%s: carries the mod menu of this source" % name, ["%s is not in it, or another one is" % n for n in other])

    def launcher(self, folder):
        exe = folder / "VIctory-Suspect-Launcher.exe"
        info = self.build(folder, exe, "victory-suspect-launcher", "launcher/src-tauri/Cargo.toml")
        program = self.program(exe, {"FileDescription": "VIctory Suspect AMD Edition", "ProductName": "VIctory Suspect AMD Edition"}, info["version"])
        self.menu(exe.name, program.data)
        sums = (folder / "SHA256SUMS.txt").read_text("utf-8").split()
        self.say(sums == [info["sha256"], exe.name], "SHA256SUMS.txt is of this program")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--package", type=Path)
    parser.add_argument("--launcher", type=Path)
    parser.add_argument("--private", action="append", default=[], help="a folder that must not be named in the files")
    given = parser.parse_args()
    if not (given.package or given.launcher):
        parser.error("--package or --launcher")
    check = Check(given.private)
    if given.package:
        check.package(given.package.resolve())
    if given.launcher:
        check.launcher(given.launcher.resolve())
    if check.wrong:
        print("NOT RIGHT: %d thing(s)%s" % (len(check.wrong), "; also INCOMPLETE, missing: " + ", ".join(check.missing) if check.missing else ""))
        return 1
    if check.missing:
        print("INCOMPLETE: missing %s" % ", ".join(check.missing))
        return 3
    print("RIGHT%s" % (" AND COMPLETE" if given.package else ""))
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.exit(main())
