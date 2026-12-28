#!/usr/bin/env python3

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

if __package__:
    from .agent_transport import ACTOR, REPOSITORY, cli_environment, publish_environment, read_connector, transport
else:
    from agent_transport import ACTOR, REPOSITORY, cli_environment, publish_environment, read_connector, transport


ROOT_DIR = Path(__file__).resolve().parent.parent


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="scripts/agent_push.py",
        description="Check commit ownership and publish by Git, prepare a connector update, or save a patch.",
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
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dry-run", action="store_true", help="simulate a direct Git push")
    mode.add_argument("--connector", metavar="REPORT", help="prepare a read-only connector plan using JSON or stdin (-)")
    mode.add_argument("--patch", type=Path, help="write an offline patch to a new file without publishing")
    parser.add_argument("--base", help="explicit full base SHA for an offline patch (default: remote-tracking ref)")
    parser.add_argument("--verify-commit", metavar="SHA", help="compare a fetched connector commit with the plan")
    args = parser.parse_args()
    if args.verify_commit and not args.connector:
        parser.error("--verify-commit requires --connector")
    if args.base and not args.patch:
        parser.error("--base is for offline patches only")
    if args.connector and (args.remote != "origin" or args.branch != "main" or args.include):
        parser.error("connector plans publish one commit to origin/main")
    return args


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


def push_target(remote: str, env: dict[str, str]) -> str:
    targets = git_output("remote", "get-url", "--push", "--all", "--", remote, env=env).splitlines()
    if len(targets) != 1:
        raise SystemExit("expected a single push destination")
    return targets[0]


def check_outgoing(args: argparse.Namespace, tip: str, owner: str, env: dict[str, str]) -> None:
    ref = f"refs/heads/{args.branch}"
    git_output("check-ref-format", ref, env=env)
    remote = git_output("ls-remote", "--exit-code", "--refs", "--", push_target(args.remote, env), ref, env=env)
    check_range(remote.split()[0], tip, owner, args.include, env)


def check_range(base: str, tip: str, owner: str, include: list[str], env: dict[str, str]) -> None:
    """Every missing ancestor must be intentional and owned by the same session."""
    if not re.fullmatch("[0-9a-f]{40}", base):
        raise SystemExit("expected a full base commit SHA")
    if base == tip and not include:
        return
    ancestry = subprocess.run(
        ["git", "merge-base", "--is-ancestor", base, tip], cwd=ROOT_DIR, env=env, capture_output=True
    )
    if ancestry.returncode != 0:
        raise SystemExit(f"Cannot confirm a fast-forward from {base}. Fetch and rebase before retrying")
    outgoing = set(git_output("rev-list", f"{base}..{tip}", env=env).splitlines())
    allowed = {tip} | {resolve_commit(earlier, env) for earlier in include}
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


def plan_connector(args: argparse.Namespace, tip: str, owner: str, env: dict[str, str]) -> None:
    """Build a plan for the host. This path never writes a ref or authenticates a client."""
    try:
        report = read_connector(args.connector)
    except (OSError, ValueError) as exc:
        raise SystemExit(f"invalid connector report: {exc}") from exc
    base = report["head"]
    check_range(base, tip, owner, [], env)
    if git_output("show", "-s", "--format=%P", tip, env=env) != base:
        raise SystemExit("connector commit must have only the observed main head as its parent")
    tree = git_output("rev-parse", f"{tip}^{{tree}}", env=env)
    message = git_output("show", "-s", "--format=%B", tip, env=env)
    output = {
        "status": "prepared", "published": False, "actor": ACTOR, "repository": REPOSITORY,
        "branch": "main", "expected_sha": base, "tip": tip, "tree": tree, "message": message,
        "base_tree": git_output("rev-parse", f"{base}^{{tree}}", env=env),
    }
    if args.verify_commit:
        candidate = resolve_commit(args.verify_commit, env)
        if candidate != args.verify_commit:
            raise SystemExit("supply the full fetched candidate SHA")
        check_range(base, candidate, owner, [], env)
        if (git_output("show", "-s", "--format=%P", candidate, env=env) != base
                or git_output("rev-parse", f"{candidate}^{{tree}}", env=env) != tree
                or git_output("show", "-s", "--format=%B", candidate, env=env) != message
                or commit_agent(candidate, env) != owner):
            raise SystemExit("candidate differs from the approved parent, tree, message or owner")
        output.update(status="verified", candidate=candidate)
    else:
        changes = subprocess.check_output(
            ["git", "diff-tree", "--no-commit-id", "--no-renames", "--raw", "--no-abbrev",
             "-r", "-z", base, tip], cwd=ROOT_DIR, env=env,
        ).split(b"\0")
        entries = []
        for header, name in zip(changes[::2], changes[1::2]):
            old, mode, _, sha, action = header.decode("ascii").split()
            deleted = action == "D"
            mode = old[1:] if deleted else mode
            if mode not in {"100644", "100755", "120000"}:
                raise SystemExit("unsupported tree entry, use direct Git or an offline patch")
            entries.append({"path": name.decode(), "mode": mode, "type": "blob",
                            "sha": None if deleted else sha})
        output["entries"] = entries
    print(json.dumps(output))


def save_patch(args: argparse.Namespace, tip: str, owner: str, env: dict[str, str]) -> None:
    if args.base:
        base = args.base
    else:
        base = resolve_commit(f"refs/remotes/{args.remote}/{args.branch}", env)
    check_range(base, tip, owner, args.include, env)
    if base == tip or git_output("rev-list", "--merges", f"{base}..{tip}", env=env):
        raise SystemExit("patch export needs a nonempty linear range")
    data = subprocess.check_output(
        ["git", "format-patch", "--binary", "--full-index", "--no-signature",
         "--no-cover-letter", "--no-stat", "--stdout", f"{base}..{tip}"], cwd=ROOT_DIR, env=env,
    )
    if not data:
        raise SystemExit("no file changes to export")
    try:
        with args.patch.open("xb") as target:
            target.write(data)
    except OSError as exc:
        raise SystemExit(f"cannot save patch: {exc}") from exc
    print(json.dumps({"status": "patch-only", "published": False, "base": base, "tip": tip,
                      "tree": git_output("rev-parse", f"{tip}^{{tree}}", env=env), "path": str(args.patch)}))


def main() -> int:
    args = parse_args()
    env = cli_environment()
    tip = resolve_commit(args.commit_ref, env)
    agent_id = commit_agent(tip, env)
    if args.agent_id is not None and args.agent_id != agent_id:
        raise SystemExit(f"{tip} does not belong to {args.agent_id}")
    guard_code, guard_message = check_guard_for_agent(agent_id)
    if guard_code != 0:
        if guard_message:
            print(guard_message, file=sys.stderr)
        return guard_code
    if args.connector:
        plan_connector(args, tip, agent_id, env)
        return 0
    if args.patch:
        save_patch(args, tip, agent_id, env)
        return 0
    target = push_target(args.remote, env)
    env = publish_environment(ROOT_DIR, transport(target))
    if push_target(args.remote, env) != target:
        raise SystemExit("push destination changed during authentication")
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
