"""The version of the source, the same in each file that names it."""
import json
import re
import tomllib
from pathlib import Path

TAG = re.compile(r"v(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}(?:-(?:alpha|beta|rc)(?:\.[0-9]+)?)?")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def version():
    engine = tomllib.loads(Path("engine/Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
    launcher = tomllib.loads(Path("launcher/src-tauri/Cargo.toml").read_text("utf8"))["package"]["version"]
    ui = json.loads(Path("launcher/src-tauri/tauri.conf.json").read_text("utf8"))["version"]
    tag = "v" + engine
    npm = json.loads(Path("launcher/package.json").read_text("utf8"))
    lock = json.loads(Path("launcher/package-lock.json").read_text("utf8"))
    check(TAG.fullmatch(tag) and len(tag) <= 64
          and engine == launcher == ui == npm["version"] == lock["version"] == lock["packages"][""]["version"],
          "Engine, launcher, Tauri and npm must agree on the version")
    return tag


if __name__ == "__main__":
    print(version())