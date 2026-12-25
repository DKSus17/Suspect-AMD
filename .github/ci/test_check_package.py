"""What scripts/check-package.py says of a package's files, with a small one made here: no build is needed."""
import contextlib
import hashlib
import importlib.util
import io
import json
import struct
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("check_package", ROOT / "scripts/check-package.py")
check_package = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_package)


def program(libraries, late=(), text=b""):
    """The least of a 64-bit program: one section with the names of its libraries, `late` for its first use, and a text."""
    start, offset = 0x1000, 0x400
    body = bytearray(20 * (len(libraries) + 1) + 32 * (len(late) + 1))
    second = 20 * (len(libraries) + 1)
    for i, name in enumerate(libraries):
        struct.pack_into("<I", body, 20 * i + 12, start + len(body))
        body += name.encode() + b"\0"
    for i, name in enumerate(late):
        struct.pack_into("<I", body, second + 32 * i + 4, start + len(body))
        body += name.encode() + b"\0"
    body += b"\0" * 8 + text
    head = bytearray(offset)
    head[:2] = b"MZ"
    struct.pack_into("<I", head, 0x3C, 0x80)
    head[0x80:0x84] = b"PE\0\0"
    struct.pack_into("<HH", head, 0x84, 0x8664, 1)
    struct.pack_into("<H", head, 0x94, 240)
    struct.pack_into("<H", head, 0x98, 0x20B)
    struct.pack_into("<I", head, 0x98 + 108, 16)
    struct.pack_into("<II", head, 0x98 + 112 + 8 * 1, start, second)
    struct.pack_into("<II", head, 0x98 + 112 + 8 * 13, start + second, 32)
    struct.pack_into("<8sIIII", head, 0x98 + 240, b".rdata", len(body), start, len(body), offset)
    return bytes(head + body)


class Package(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.runtimes = [r["file"] for r in json.loads(check_package.RUNTIMES.read_text("utf-8"))["files"]]

    def put(self, name, data=b"x"):
        path = self.folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def look(self):
        """What it finds wrong and missing in the files; the programs are looked at apart."""
        check = check_package.Check([])
        info = json.dumps({"project": "Suspect-AMD", "sha256": hashlib.sha256(b"x").hexdigest(), "dirty": False, "version": "1", "commit": "1"})
        self.put("victory-suspect.exe")
        self.put("build-info.json", info.encode())
        check.program = lambda *_: self.skip()
        said = io.StringIO()
        with contextlib.suppress(Stop), contextlib.redirect_stdout(said):
            check.package(self.folder)
        return check, said.getvalue()

    def skip(self):
        raise Stop

    def test_each_missing_runtime_file_is_named_and_the_package_has_to_say_it(self):
        check, said = self.look()
        self.assertEqual(check.missing, self.runtimes)
        for name in self.runtimes:
            self.assertIn("MISSING  " + name, said)
        self.assertIn("it says of itself that it is incomplete", check.wrong)
        self.put("INCOMPLETE.txt")
        self.assertNotIn("it says of itself that it is incomplete", self.look()[0].wrong)

    def test_a_file_of_nvidia_and_a_strange_one_are_found(self):
        for name in ("nvngx_dlss.dll", "_nvngx.dll", "streamline/sl.common.dll", "sl.reflex.dll", "GFSDK_Aftermath_Lib.x64.dll", "nvapi64.dll", "MFGUnlocker.dll"):
            self.put(name)
            check, said = self.look()
            self.assertTrue(any("none of NVIDIA's" in w for w in check.wrong), name)
            self.assertIn(name, said)
            (self.folder / name).unlink()
        self.put("mods/thing.asi")
        self.assertIn("every file has a reason to be there", self.look()[0].wrong)

    def test_a_replacement_shader_that_is_missing_is_named(self):
        names = sorted(p.name for p in check_package.SHADERS.glob("*.hlsl"))
        self.put("shader-replace/" + names[0].replace(".hlsl", ".dxil"), b"DXBC")
        check, said = self.look()
        self.assertTrue(any("made from the source" in w for w in check.wrong))
        self.assertNotIn(names[0].replace(".hlsl", ".dxil"), said)
        self.assertIn(names[1].replace(".hlsl", ".dxil"), said)

    def test_a_runtime_file_with_other_contents_is_not_taken_for_the_right_one(self):
        self.put("SDL3.dll", program([]))
        check, said = self.look()
        self.assertNotIn("SDL3.dll", check.missing)
        self.assertTrue(any("as its maker publishes it" in w for w in check.wrong), said)

    def test_the_libraries_of_a_program_are_read_and_those_of_the_first_use_too(self):
        read = check_package.Program(program(["KERNEL32.dll", "d3d12.dll"], ["nvngx_dlssg.dll"]))
        self.assertEqual(read.libraries(), ["KERNEL32.dll", "d3d12.dll", "nvngx_dlssg.dll"])
        self.assertEqual([n for n in read.libraries() if check_package.NVIDIA.search(n)], ["nvngx_dlssg.dll"])

    def test_a_private_name_is_found_in_both_kinds_of_text_and_not_written(self):
        folder = "Q:\\Somebody Here\\work"
        words = check_package.private_words([folder])
        for text in (b"at " + folder.encode() + b"\\src\\main.rs", ("at " + folder + "\\src").encode("utf-16-le"), folder.replace("\\", "/").encode()):
            found = [kind for _, line in check_package.strings(program(["KERNEL32.dll"], text=text)) for kind, p in words if p.search(line)]
            self.assertEqual(found, ["a folder of this work"], text)
        self.assertFalse([1 for _, line in check_package.strings(b"Q:\\Somebody Hereafter\\work") for _, p in words if p.search(line)])

    def test_a_menu_file_that_is_missing_or_not_in_the_launcher_is_named(self):
        self.put("files.rs", b'include_bytes!("payload/menu.asi") include_bytes!("payload/core.dll")')
        self.put("payload/core.dll", b"the core")
        self.addCleanup(setattr, check_package, "MENU", check_package.MENU)
        check_package.MENU = self.folder / "files.rs"

        def look(data):
            check, said = check_package.Check([]), io.StringIO()
            with contextlib.redirect_stdout(said):
                check.menu("launcher.exe", data)
            return len(check.wrong), said.getvalue()
        wrong, said = look(b"-the core-")
        self.assertEqual(wrong, 1)
        self.assertIn("payload/menu.asi is missing", said)
        self.put("payload/menu.asi", b"the menu")
        wrong, said = look(b"-the core-")
        self.assertEqual(wrong, 1)
        self.assertIn("payload/menu.asi is not in it", said)
        self.assertEqual(look(b"-the core-the menu-")[0], 0)


class Stop(Exception):
    pass


if __name__ == "__main__":
    unittest.main()
