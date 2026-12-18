"""Run asset-free repository and Rust checks from the workspace root."""

import re
import subprocess
import tomllib
from urllib.parse import unquote
from pathlib import Path


def check_repository():
    agents = list(Path(".codex/agents").glob("*.toml"))
    skills = list(Path(".agents/skills").glob("*/SKILL.md"))
    if not agents or not skills:
        raise SystemExit("Missing agent profiles or skills")
    for path in agents:
        profile = tomllib.loads(path.read_text(encoding="utf-8"))
        if profile["name"] != path.stem or not profile["developer_instructions"].strip():
            raise SystemExit(f"Invalid agent profile in {path}")
    for path in skills:
        header = path.read_text(encoding="utf-8").split("---", 2)
        if len(header) != 3 or f"name: {path.parent.name}" not in header[1].splitlines():
            raise SystemExit(f"Invalid skill name in {path}")
        if not re.search(r"^description: .+", header[1], re.MULTILINE):
            raise SystemExit(f"Missing skill description in {path}")

    tasks = set()
    for status in ("pending", "ongoing", "blocked", "completed"):
        folder = Path(".agents/tasks") / status
        if not folder.is_dir():
            raise SystemExit(f"Missing task folder {folder}")
        for task in folder.glob("*.md"):
            if task.name in tasks:
                raise SystemExit(f"Duplicate task {task.name}")
            tasks.add(task.name)

    for pattern in ("*.md", "docs/**/*.md", ".agents/**/*.md"):
        for path in Path().glob(pattern):
            for link in re.findall(r"\]\(([^)#]+)", path.read_text(encoding="utf-8")):
                if "://" not in link and not (path.parent / unquote(link)).exists():
                    raise SystemExit(f"Broken link in {path} to {link}")


if __name__ == "__main__":
    check_repository()
    packages = [
        "-p", "mudcrab-tri",
        "-p", "mudcrab-character",
        "-p", "mudcrab-character-bevy",
        "-p", "mudcrab-tri-nif",
    ]
    subprocess.run(["cargo", "fmt", "--all", "--check"], check=True)
    subprocess.run(
        ["cargo", "clippy", "--locked", *packages, "--all-targets", "--all-features",
         "--", "-D", "warnings"],
        check=True,
    )
    subprocess.run(["cargo", "test", "--locked", *packages], check=True)
