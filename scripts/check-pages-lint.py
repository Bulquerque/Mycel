#!/usr/bin/env python3
"""Run local Pages lint when staged changes affect the site or its lint settings."""

from __future__ import annotations

import subprocess


LINT_INPUTS = (
    "pages/", "scripts/generate_docs_index.py", ".htmlvalidate.json",
    ".stylelintrc.json", ".nvmrc", "package.json", "package-lock.json",
)


def main() -> int:
    diff_proc = subprocess.run(
        ["git", "diff", "--cached", "--quiet", "--", *LINT_INPUTS],
        check=False,
    )
    if diff_proc.returncode == 0:
        return 0
    if diff_proc.returncode not in (0, 1):
        return diff_proc.returncode

    print("Pages or lint settings changed; running local Pages lint...")
    lint_proc = subprocess.run(["npm", "run", "lint:pages"], check=False)
    return lint_proc.returncode


if __name__ == "__main__":
    raise SystemExit(main())
