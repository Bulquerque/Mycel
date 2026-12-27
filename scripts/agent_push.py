#!/usr/bin/env python3

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

try:
    from scripts.gh_cli_env import preferred_git_https_env
except ImportError:  # pragma: no cover - direct script execution path
    from gh_cli_env import preferred_git_https_env


ROOT_DIR = Path(__file__).resolve().parent.parent


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="scripts/agent_push.py",
        description=(
            "Push an explicit commit ref to a GitHub HTTPS remote using the agent "
            "GH_TOKEN identity instead of the default Codespaces GITHUB_TOKEN identity."
        ),
    )
    parser.add_argument("commit_ref", help="tip commit to push, preferably its full SHA")
    parser.add_argument("--include", action="append", default=[], metavar="SHA",
                        help="also authorize this earlier commit in the same batch (repeatable)")
    parser.add_argument("--agent-id", help="expected Agent-Id of every outgoing commit")
    parser.add_argument(
        "--remote",
        default="origin",
        help="git remote name to push to (default: origin)",
    )
    parser.add_argument(
        "--branch",
        default="main",
        help="target branch to update on the remote (default: main)",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="check the remote and simulate the push without updating it",
    )
    return parser.parse_args()


def validate_env() -> dict[str, str]:
    env = preferred_git_https_env()
    if not env.get("GH_TOKEN", "").strip():
        raise SystemExit("GH_TOKEN is required for agent HTTPS git operations")
    return env


def build_push_command(args: argparse.Namespace, tip: str) -> list[str]:
    cmd = ["git", "push", "--no-follow-tags"]
    if args.dry_run:
        cmd.append("--dry-run")
    cmd.extend(["--", args.remote, f"{tip}:refs/heads/{args.branch}"])
    return cmd


def git_output(*args: str, env: dict[str, str]) -> str:
    proc = subprocess.run(
        ["git", *args],
        cwd=ROOT_DIR,
        env=env,
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(proc.stderr.strip() or f"git {args[0]} failed")
    return proc.stdout.strip()


def resolve_commit(ref: str, env: dict[str, str]) -> str:
    return git_output("rev-parse", "--verify", "--end-of-options", f"{ref}^{{commit}}", env=env)


def commit_agent(sha: str, env: dict[str, str]) -> str:
    agent = git_output("show", "-s", "--format=%(trailers:key=Agent-Id,valueonly,separator=%x2C)",
                       sha, env=env)
    if not agent or "," in agent or len(agent.split()) != 1:
        raise SystemExit(f"{sha} must have exactly one Agent-Id trailer")
    return agent


def check_outgoing(args: argparse.Namespace, tip: str, owner: str, env: dict[str, str]) -> None:
    """A refspec publishes every missing ancestor, including commits from other chats."""
    ref = f"refs/heads/{args.branch}"
    git_output("check-ref-format", ref, env=env)
    # Inspect the same destination Git will update, even with a separate push URL.
    targets = git_output("remote", "get-url", "--push", "--all", "--", args.remote, env=env).splitlines()
    if len(targets) != 1:
        raise SystemExit("expected a single push destination")
    remote = git_output("ls-remote", "--exit-code", "--refs", "--", targets[0], ref, env=env)
    base = remote.split()[0]
    if base == tip and not args.include:
        return
    ancestry = subprocess.run(
        ["git", "merge-base", "--is-ancestor", base, tip], cwd=ROOT_DIR, env=env, capture_output=True
    )
    if ancestry.returncode != 0:
        raise SystemExit(f"Cannot confirm a fast-forward to {ref}. Fetch and rebase before retrying")
    outgoing = set(git_output("rev-list", f"{base}..{tip}", env=env).splitlines())
    allowed = {tip} | {resolve_commit(earlier, env) for earlier in args.include}
    if outgoing != allowed:
        raise SystemExit(
            "outgoing commits differ from the explicit allowlist. "
            f"Unexpected: {sorted(outgoing - allowed)}. Missing: {sorted(allowed - outgoing)}. "
            "Review the range and use --include SHA for each intended earlier commit."
        )
    for sha in outgoing - {tip}:
        if commit_agent(sha, env) != owner:
            raise SystemExit(f"{sha} belongs to a different agent")


def check_guard_for_agent(agent_id: str) -> tuple[int, str | None]:
    try:
        try:
            from scripts.agent_guard import (
                EXIT_BLOCKED as guard_exit_blocked,
                EXIT_STATE_ERROR as guard_exit_state_error,
                AgentGuardError,
                check_agent,
                format_block_message,
            )
        except ImportError:  # pragma: no cover - direct script execution path
            from agent_guard import (
                EXIT_BLOCKED as guard_exit_blocked,
                EXIT_STATE_ERROR as guard_exit_state_error,
                AgentGuardError,
                check_agent,
                format_block_message,
            )

        guard_result = check_agent(agent_id)
        if guard_result["blocked"]:
            return guard_exit_blocked, format_block_message(guard_result)
        return 0, None
    except AgentGuardError as exc:
        return guard_exit_state_error, f"error: {exc}"


def main() -> int:
    args = parse_args()
    env = validate_env()
    tip = resolve_commit(args.commit_ref, env)
    agent_id = commit_agent(tip, env)
    if args.agent_id is not None and args.agent_id != agent_id:
        raise SystemExit(f"{tip} does not belong to {args.agent_id}")
    guard_code, guard_message = check_guard_for_agent(agent_id)
    if guard_code != 0:
        if guard_message:
            print(guard_message, file=sys.stderr)
        return guard_code
    check_outgoing(args, tip, agent_id, env)
    cmd = build_push_command(args, tip)
    proc = subprocess.run(
        cmd,
        cwd=ROOT_DIR,
        env=env,
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        detail = proc.stderr.strip() or proc.stdout.strip() or "git push failed"
        print(detail, file=sys.stderr)
        return proc.returncode
    if proc.stderr:
        print(proc.stderr, end="", file=sys.stderr)
    if proc.stdout:
        print(proc.stdout, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
