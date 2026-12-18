"""Stage the crates in a new local clone of the pinned Mudcrab revision."""

import argparse
import shutil
import subprocess
from pathlib import Path

REVISION = "39c377b80e458a3fa6af994ea92ac1874a0f3b8a"
ROOT = Path(__file__).resolve().parents[1]
CRATES = (
    "crates/tri",
    "crates/character",
    "crates/character-bevy",
    "integrations/mudcrab/tri-nif",
)


def stage(source, destination):
    if destination.exists():
        raise SystemExit("Choose an unused path for the disposable checkout")
    subprocess.run(["git", "clone", "--no-checkout", source, destination], check=True)
    subprocess.run(["git", "checkout", "--detach", REVISION], cwd=destination, check=True)
    members = []
    for path in CRATES:
        member = Path("crates") / Path(path).name
        shutil.copytree(ROOT / path, destination / member)
        members.append(f'    "{member.as_posix()}",')
    manifest = destination / "Cargo.toml"
    original = manifest.read_text(encoding="utf-8")
    marker = "members = [\n"
    if original.count(marker) != 1:
        raise SystemExit("Unexpected Mudcrab workspace layout")
    updated = original.replace(marker, marker + "\n".join(members) + "\n")
    manifest.write_text(updated, encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    stage(args.source.resolve(), args.destination.resolve())
    command = [
        "cargo",
        "--config",
        'profile.test.package."*".opt-level=0',
        "--config",
        "profile.test.opt-level=0",
        "test",
    ]
    for path in CRATES:
        command.extend(["-p", "mudcrab-" + Path(path).name])
    subprocess.run(command, cwd=args.destination, check=True)


if __name__ == "__main__":
    main()
