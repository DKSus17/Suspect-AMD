# SPDX-License-Identifier: GPL-3.0-or-later
"""Lo que preparar_github.py acepta y lo que rechaza, con una release inventada: ni red, ni clave, ni cargo.

    python -m unittest discover -s mantenimiento -p "test_*.py"
"""
import argparse, contextlib, hashlib, io, json, subprocess, tempfile, unittest, urllib.error, zipfile
from pathlib import Path
from unittest.mock import patch

import preparar_github as g

KEY = "ab" * 32
NVIDIA = "https://github.com/DKSus17/Suspect/releases/"


def sha(data):
    return hashlib.sha256(data).hexdigest()


class Release(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.keys = self.root / "keys.txt"
        self.keys.write_text(KEY, "utf8")
        (self.root / "key").write_bytes(b"x")
        # Without a Radeon the launcher opens the other edition's page: it names both.
        self.launcher = f"MZ {KEY} {g.PAGE}download/ {NVIDIA}".encode()
        self.guide = b"AMD"
        self.project = g.PROJECT
        self.published = None
        self.enterContext(contextlib.redirect_stdout(io.StringIO()))
        self.enterContext(patch.object(g, "launcher_check", lambda: "program"))
        self.enterContext(patch.object(g, "program_version", lambda path: "1.0.0"))
        self.enterContext(patch.object(g, "dpapi", lambda data, protect=False: b"\0" * 32))
        self.enterContext(patch.object(g, "desk", self.desk))
        self.enterContext(patch.object(g.urllib.request, "urlopen", self.github))

    def desk(self, program, what, file, keys, last=0, seed=None):
        if what == "sign":
            Path(f"{file}.sig").write_text("signed", "utf8")

    def github(self, ask, timeout):
        self.assertTrue(ask.full_url.startswith(g.PAGE))
        if self.published is None:
            raise urllib.error.HTTPError(ask.full_url, 404, "Not Found", None, io.BytesIO())
        return io.BytesIO(json.dumps(self.published).encode())

    def make(self):
        """The folders of package-engine.ps1 and package-release.ps1, with what each test asks for."""
        release, engine = self.root / "VIctory-Suspect-v1.0.0", self.root / "engine"
        release.mkdir()
        (engine / "package").mkdir(parents=True)
        info = json.dumps({"project": self.project, "version": "1.0.0", "dirty": False, "sha256": sha(b"exe"), "shaders": "c" * 64})
        (engine / "package" / "build-info.json").write_text(info, "utf8")
        name = "VIctory-Suspect-Engine-1.0.0.zip"
        with zipfile.ZipFile(engine / name, "w") as z:
            z.writestr("victory-suspect.exe", b"exe")
            z.writestr("build-info.json", info)
        files = {g.LAUNCHER: self.launcher, name: (engine / name).read_bytes(), "LEEME.txt": self.guide, "README.txt": self.guide,
                 f"{release.name}-source.zip": b"s", f"{release.name}-licenses.zip": b"l"}
        for file, data in files.items():
            (release / file).write_bytes(data)
        (release / "SHA256SUMS.txt").write_text("".join(f"{sha(d)}  {f}\n" for f, d in files.items()), "utf8")
        return argparse.Namespace(release=str(release), motor=str(engine), clave=str(self.root / "key"), claves=str(self.keys),
                                  primera=False, launcher_minimo="1.0.0", lista_anterior=None, salida=str(self.root / "out"))

    def refused(self, why, **changes):
        a = self.make()
        vars(a).update(changes)
        with self.assertRaisesRegex(g.Wrong, why):
            g.prepare(a)
        self.assertFalse(Path(a.salida).exists())

    def test_a_beta_goes_before_its_finished_version(self):
        in_order = ["0.9.0", "1.0.0-beta", "1.0.0-beta.2", "1.0.0", "1.0.1-beta", "1.0.1"]
        self.assertEqual(sorted(reversed(in_order), key=g.order), in_order)
        for wrong in ("1.0", "1.0.0-rc1", "1.0.0-beta-2"):
            self.assertIsNone(g.re.fullmatch(g.VERSION, wrong))

    def test_the_repository_is_the_one_of_the_launcher(self):
        self.assertEqual(g.PAGE, "https://github.com/DKSus17/Suspect-AMD/releases/")
        self.assertTrue(g.PROJECT)

    def test_the_two_repositories_are_told_apart(self):
        for other in (NVIDIA, "git@github.com:DKSus17/Suspect.git", "https://github.com/dksus17/suspect"):
            self.assertTrue(g.of_nvidia(other.encode()), other)
        for ours in (g.PAGE, "git@github.com:DKSus17/Suspect-AMD.git"):
            self.assertFalse(g.of_nvidia(ours.encode()), ours)

    def test_the_first_list_is_made_only_when_it_is_said(self):
        self.refused("--primera")
        a = self.make_again()
        a.primera = True
        g.prepare(a)
        m = json.loads((Path(a.salida) / g.LIST).read_text("utf8"))
        self.assertEqual(m["project"], g.PROJECT)
        self.assertEqual([e["min_launcher"] for e in m["engines"]], ["1.0.0"])
        for r in [m["launcher"], *m["engines"]]:
            self.assertTrue(r["url"].startswith(f"{g.PAGE}download/v1.0.0/"), r["url"])
        steps = (Path(a.salida) / "QUE-SUBIR.txt").read_bytes()
        self.assertIn(f"{g.PAGE}new".encode(), steps)
        self.assertIsNone(g.of_nvidia(steps))

    def make_again(self):
        for name in ("VIctory-Suspect-v1.0.0", "engine"):
            g.shutil.rmtree(self.root / name)
        return self.make()

    def test_a_first_list_does_not_replace_a_published_one(self):
        self.published = {"serial": 5, "engines": []}
        self.refused("quita --primera", primera=True)

    def test_a_later_list_follows_the_published_one(self):
        old = {"tag": "v0.9.0", "version": "0.9.0", "exe_sha256": "d" * 64}
        self.published = {"serial": 1 << 40, "engines": [old]}
        a = self.make()
        g.prepare(a)
        m = json.loads((Path(a.salida) / g.LIST).read_text("utf8"))
        self.assertEqual((m["serial"], [e["version"] for e in m["engines"]]), ((1 << 40) + 1, ["1.0.0", "0.9.0"]))

    def test_the_nvidia_editions_launcher_is_refused(self):
        self.launcher = f"MZ {KEY} {NVIDIA}download/".encode()
        self.refused("no es el de la edición AMD", primera=True)

    def test_a_guide_that_sends_to_the_nvidia_repository_is_refused(self):
        self.guide = NVIDIA.encode()
        self.refused("LEEME.txt", primera=True)

    def test_an_engine_of_another_project_is_refused(self):
        self.project = "victory-other"
        self.refused("victory-other", primera=True)

    def test_the_nvidia_editions_list_is_not_the_previous_one(self):
        self.published = {"serial": 5, "engines": [{"url": NVIDIA + "download/v1.0.0/x.zip"}]}
        self.refused("edición NVIDIA")

    def test_a_copy_of_the_nvidia_repository_is_refused(self):
        with patch.multiple(g, REPOSITORY="DKSus17/Suspect", PAGE=NVIDIA):
            self.refused("update.rs", primera=True)

    def test_a_folder_joined_to_the_nvidia_repository_is_refused(self):
        repo = self.root / "repo"
        for words in (["init", "--quiet", str(repo)], ["-C", str(repo), "remote", "add", "origin", "https://github.com/DKSus17/Suspect.git"]):
            subprocess.run(["git", *words], check=True, capture_output=True)
        with patch.object(g, "REPO", repo):
            self.refused("git remote", primera=True)


if __name__ == "__main__":
    unittest.main()
