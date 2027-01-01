#!/usr/bin/env python3
"""Checks a practice project written by an AI model.

    python3 scripts/check_project.py project.md [--crate rand=0.9]

- every ```rust block with `fn main` must build (and pass its tests),
- every ```rust,does_not_compile block with `fn main` must fail, with the
  error code written in the console block after it,
- the test block (`#[cfg(test)]` without `fn main`) is added to the last program,
- links must point to a chapter listed in prompts/project.md.

It builds and tests code on this computer: look at the file first.
"""

import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FENCE = re.compile(r"^(`{3,})\s*([^`]*)$")


def code_blocks(text):
    """Returns (language line, content, line number) of every fenced block."""
    blocks, fence, info, lines, start = [], None, "", [], 0
    for number, line in enumerate(text.splitlines(), 1):
        match = FENCE.match(line.strip())
        if fence is None:
            if match:
                fence, info, lines, start = match[1], match[2].strip(), [], number
        elif match and len(match[1]) >= len(fence) and not match[2]:
            blocks.append((info, "\n".join(lines) + "\n", start))
            fence = None
        else:
            lines.append(line)
    return blocks


def unwrap(text):
    """Removes the outer four-backtick block, if the whole text is inside one."""
    lines = text.strip().splitlines()
    if lines and lines[0].startswith("````") and lines[-1].startswith("````"):
        return "\n".join(lines[1:-1])
    return text


def cargo(directory, command, source):
    (directory / "src" / "main.rs").write_text(source, encoding="utf-8")
    return subprocess.run(
        ["cargo", command, "--quiet", "--color", "never"],
        cwd=directory,
        capture_output=True,
        text=True,
    )


def bad_links(text):
    prompt = (ROOT / "prompts" / "project.md").read_text(encoding="utf-8")
    listing = prompt.split("فهرست فصل‌ها:", 1)[1].split("\n# ", 1)[0]
    chapters = set(re.findall(r"[a-z0-9][a-z0-9-]+", listing))
    for target in re.findall(r"\]\((/book/[^)\s]*)\)", text):
        match = re.fullmatch(r"/book/([a-z0-9-]+)\.html", target)
        if not match or match[1] not in chapters:
            yield target


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("file", type=Path)
    parser.add_argument("--crate", action="append", default=[], help="name=version")
    args = parser.parse_args()

    text = unwrap(args.file.read_text(encoding="utf-8"))
    blocks = code_blocks(text)
    failures = [f"bad link: {link}" for link in bad_links(text)]

    dependencies = ""
    for item in args.crate:
        name, _, version = item.partition("=")
        dependencies += f'{name} = "{version or "*"}"\n'

    with tempfile.TemporaryDirectory() as temp:
        directory = Path(temp)
        (directory / "src").mkdir()
        (directory / "Cargo.toml").write_text(
            '[package]\nname = "check"\nversion = "0.1.0"\nedition = "2024"\n\n'
            f"[dependencies]\n{dependencies}\n[workspace]\n",
            encoding="utf-8",
        )
        os.environ["CARGO_TARGET_DIR"] = str(directory / "target")

        last_program, checked = None, 0
        for index, (info, code, line) in enumerate(blocks):
            if not info.startswith("rust") or "fn main" not in code:
                continue
            checked += 1

            if "does_not_compile" in info:
                result = cargo(directory, "build", code)
                print(f"\n--- line {line}: real compiler output ---\n{result.stderr}")
                following = blocks[index + 1][1] if index + 1 < len(blocks) else ""
                wanted = re.search(r"E\d{4}", following)
                if result.returncode == 0:
                    failures.append(f"line {line}: should fail but builds")
                elif not wanted:
                    failures.append(f"line {line}: no error code in the next block")
                elif wanted[0] not in result.stderr:
                    failures.append(f"line {line}: {wanted[0]} is not the real error")
            else:
                command = "test" if "#[cfg(test)]" in code else "build"
                result = cargo(directory, command, code)
                if result.returncode != 0:
                    failures.append(f"line {line}: cargo {command} failed\n{result.stderr}{result.stdout}")
                else:
                    last_program = code
                    if result.stderr.strip():
                        print(f"\n--- line {line}: warnings ---\n{result.stderr}")

        for info, code, line in blocks:
            if info.startswith("rust") and "#[cfg(test)]" in code and "fn main" not in code:
                if last_program is None:
                    failures.append(f"line {line}: no program to test")
                    continue
                result = cargo(directory, "test", f"{last_program}\n{code}")
                if result.returncode != 0:
                    failures.append(f"line {line}: tests failed\n{result.stdout}{result.stderr}")

    if checked == 0:
        failures.append("no ```rust block with fn main was found")

    print("\n" + ("\n".join(failures) if failures else f"OK: {checked} programs checked"))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
