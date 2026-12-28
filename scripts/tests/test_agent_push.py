import os
import sys
import subprocess
import tempfile
import unittest
from pathlib import Path

from scripts.agent_push import build_push_command
from scripts.gh_cli_env import preferred_git_https_env


REPO_ROOT = Path(__file__).resolve().parents[2]
SOURCE_SCRIPT = REPO_ROOT / "scripts" / "agent_push.py"
SOURCE_GH_CLI_ENV = REPO_ROOT / "scripts" / "gh_cli_env.py"
SOURCE_GUARD = REPO_ROOT / "scripts" / "agent_guard.py"
SOURCE_REGISTRY = REPO_ROOT / "scripts" / "agent_registry.py"
SOURCE_CHECKLIST = REPO_ROOT / "scripts" / "item_id_checklist.py"
SOURCE_MARKER = REPO_ROOT / "scripts" / "item_id_checklist_mark.py"


class AgentPushHelpersTest(unittest.TestCase):
    def test_preferred_git_https_env_promotes_agent_token_for_codespaces_git(self) -> None:
        env = preferred_git_https_env(
            {
                "GH_TOKEN": "agent-token",
                "GITHUB_TOKEN": "user-token",
            }
        )
        self.assertEqual("agent-token", env["GH_TOKEN"])
        self.assertEqual("agent-token", env["GITHUB_TOKEN"])
        self.assertEqual("0", env["GIT_TERMINAL_PROMPT"])
        self.assertEqual("https://github.com", env["GITHUB_SERVER_URL"])

    def test_build_push_command_uses_explicit_refspec(self) -> None:
        args = type(
            "Args",
            (),
            {
                "commit_ref": "abc1234",
                "remote": "origin",
                "branch": "main",
                "dry_run": False,
            },
        )()
        self.assertEqual(
            ["git", "push", "--no-follow-tags", "--", "origin", "abc1234:refs/heads/main"],
            build_push_command(args, "abc1234"),
        )


class AgentPushCliTest(unittest.TestCase):
    def setUp(self) -> None:
        self.temp_dir = tempfile.TemporaryDirectory()
        self.root = Path(self.temp_dir.name)
        (self.root / "scripts").mkdir(parents=True, exist_ok=True)
        transport = self.root / "scripts" / "agent_transport.py"
        transport.write_bytes((REPO_ROOT / "scripts" / transport.name).read_bytes())
        agent_push_target = self.root / "scripts" / "agent_push.py"
        agent_push_target.write_text(SOURCE_SCRIPT.read_text(encoding="utf-8"), encoding="utf-8")
        agent_push_target.chmod(0o755)
        guard_target = self.root / "scripts" / "agent_guard.py"
        guard_target.write_text(SOURCE_GUARD.read_text(encoding="utf-8"), encoding="utf-8")
        guard_target.chmod(0o755)
        gh_cli_env_target = self.root / "scripts" / "gh_cli_env.py"
        gh_cli_env_target.write_text(SOURCE_GH_CLI_ENV.read_text(encoding="utf-8"), encoding="utf-8")
        gh_cli_env_target.chmod(0o755)
        tasks = self.root / "scripts" / "agent_tasks.py"
        tasks.write_bytes((REPO_ROOT / "scripts" / tasks.name).read_bytes())
        registry_target = self.root / "scripts" / "agent_registry.py"
        registry_target.write_text(SOURCE_REGISTRY.read_text(encoding="utf-8"), encoding="utf-8")
        registry_target.chmod(0o755)
        checklist_target = self.root / "scripts" / "item_id_checklist.py"
        checklist_target.write_text(SOURCE_CHECKLIST.read_text(encoding="utf-8"), encoding="utf-8")
        checklist_target.chmod(0o755)
        marker_target = self.root / "scripts" / "item_id_checklist_mark.py"
        marker_target.write_text(SOURCE_MARKER.read_text(encoding="utf-8"), encoding="utf-8")
        marker_target.chmod(0o755)
        subprocess.run(["git", "init"], cwd=self.root, check=True, capture_output=True, text=True)
        subprocess.run(["git", "config", "user.name", "Test User"], cwd=self.root, check=True, capture_output=True, text=True)
        subprocess.run(["git", "config", "user.email", "test@example.com"], cwd=self.root, check=True, capture_output=True, text=True)

    def tearDown(self) -> None:
        self.temp_dir.cleanup()

    def run_cli(self, *args: str, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
        run_env = dict(os.environ)
        if env:
            run_env.update(env)
        return subprocess.run(
            ["python3", str(self.root / "scripts" / "agent_push.py"), *args],
            cwd=self.root,
            text=True,
            capture_output=True,
            env=run_env,
            check=False,
        )

    def test_does_not_fall_back_to_personal_or_missing_github_credentials(self) -> None:
        self.seed_remote()
        tip = self.append_commit("agt_a")
        self.git("remote", "set-url", "origin", "https://github.com/MycelLayer/Mycel.git")
        gh = self.root / "gh"
        for answer in ("personal-user", ""):
            gh.write_text(f"#!{sys.executable}\nprint({answer!r})\n", encoding="utf-8")
            gh.chmod(0o755)
            proc = self.run_cli(tip, env={"GH_TOKEN": "", "GH_TOKEN_AGENT": "", "GITHUB_TOKEN": "personal",
                                         "PATH": f"{self.root}{os.pathsep}{os.environ['PATH']}"})
            self.assertEqual(1, proc.returncode)
            self.assertIn("Cannot verify Mycel-agent", proc.stderr)
            self.assertNotIn("personal", proc.stderr)

    def git(self, *args: str) -> str:
        return subprocess.run(["git", *args], cwd=self.root, check=True,
                              capture_output=True, text=True).stdout.strip()

    def seed_remote(self) -> str:
        self.git("init", "--bare", "remote.git")
        self.git("remote", "add", "origin", str(self.root / "remote.git"))
        self.git("commit", "--allow-empty", "-m", "base")
        self.git("push", "origin", "HEAD:main")
        return self.git("rev-parse", "HEAD")

    def append_commit(self, agent: str) -> str:
        self.git("commit", "--allow-empty", "-m", "work", "-m", f"Agent-Id: {agent}")
        return self.git("rev-parse", "HEAD")

    def push(self, *args: str) -> subprocess.CompletedProcess[str]:
        return self.run_cli(*args, env={"GH_TOKEN": "local-fixture"})

    def remote_head(self) -> str:
        return self.git("--git-dir=remote.git", "rev-parse", "main")

    def test_dry_run_checks_range_and_only_real_push_updates_remote(self) -> None:
        base = self.seed_remote()
        tip = self.append_commit("agt_a")
        dry = self.push("HEAD", "--dry-run")
        self.assertEqual(0, dry.returncode, dry.stderr)
        self.assertEqual(base, self.remote_head())
        self.append_commit("agt_b")
        real = self.push(tip, "--agent-id", "agt_a")
        self.assertEqual(0, real.returncode, real.stderr)
        self.assertEqual(tip, self.remote_head())

    def test_excludes_foreign_ancestors_even_when_listed(self) -> None:
        base = self.seed_remote()
        foreign = self.append_commit("agt_b")
        tip = self.append_commit("agt_a")
        for extra, reason in [((), "Unexpected"), (("--include", foreign), "different agent")]:
            proc = self.push(tip, *extra)
            self.assertNotEqual(0, proc.returncode)
            self.assertIn(reason, proc.stderr)
            self.assertEqual(base, self.remote_head())

    def test_batch_must_match_exact_outgoing_set(self) -> None:
        base = self.seed_remote()
        first = self.append_commit("agt_a")
        tip = self.append_commit("agt_a")
        for args in [(), ("--include", base), ("--include", first, "--agent-id", "agt_b")]:
            self.assertNotEqual(0, self.push(tip, *args).returncode)
            self.assertEqual(base, self.remote_head())
        proc = self.push(tip, "--include", first)
        self.assertEqual(0, proc.returncode, proc.stderr)
        self.assertEqual(tip, self.remote_head())

    def test_rejects_missing_and_ambiguous_trailers(self) -> None:
        base = self.seed_remote()
        for msg in ["work", "work\n\nAgent-Id: agt_a\nAgent-Id: agt_b"]:
            self.git("commit", "--allow-empty", "-m", msg)
            result = self.push("HEAD")
            self.assertNotEqual(0, result.returncode)
            self.assertIn("exactly one Agent-Id", result.stderr)
            self.assertEqual(base, self.remote_head())

    def test_diverged_remote_requires_rebase(self) -> None:
        base = self.seed_remote()
        self.git("commit", "--allow-empty", "-m", "other work")
        remote = self.git("rev-parse", "HEAD")
        self.git("push", "origin", "HEAD:main")
        self.git("checkout", "--detach", base)
        self.append_commit("agt_a")
        self.assertIn("rebase", self.push("HEAD").stderr)
        self.assertEqual(remote, self.remote_head())

    def test_cli_rejects_push_when_commit_agent_is_blocked(self) -> None:
        tracked = self.root / "tracked.txt"
        tracked.write_text("one\n", encoding="utf-8")
        subprocess.run(["git", "add", "tracked.txt"], cwd=self.root, check=True, capture_output=True, text=True)
        subprocess.run(
            [
                "git",
                "commit",
                "--no-gpg-sign",
                "-m",
                "guarded commit\n\nAgent-Id: agt_test1234\nModel: gpt-5.4\nReasoning-Effort: medium",
            ],
            cwd=self.root,
            check=True,
            capture_output=True,
            text=True,
        )
        (self.root / ".agent-local" / "runtime").mkdir(parents=True, exist_ok=True)
        (self.root / ".agent-local" / "runtime" / "agent-blocks.json").write_text(
            (
                "{\n"
                '  "version": 1,\n'
                '  "blocks": {\n'
                '    "agt_test1234": {\n'
                '      "blocked": true,\n'
                '      "reason": "manual_policy_block",\n'
                '      "detected_at": "2026-03-25T15:28:43.925Z",\n'
                '      "source": "agent_work_cycle.begin",\n'
                '      "handoff_path": ".agent-local/mailboxes/agt_test1234.md",\n'
                '      "clear_requires": "new_chat_bootstrap"\n'
                "    }\n"
                "  }\n"
                "}\n"
            ),
            encoding="utf-8",
        )
        (self.root / ".agent-local" / "agents.json").write_text(
            (
                "{\n"
                '  "version": 2,\n'
                '  "updated_at": "2026-03-25T12:00:00+0800",\n'
                '  "agent_count": 1,\n'
                '  "agents": [\n'
                "    {\n"
                '      "agent_uid": "agt_test1234",\n'
                '      "role": "coding",\n'
                '      "current_display_id": "coding-1",\n'
                '      "display_history": [],\n'
                '      "assigned_by": "user",\n'
                '      "assigned_at": "2026-03-25T12:00:00+0800",\n'
                '      "confirmed_by_agent": true,\n'
                '      "confirmed_at": "2026-03-25T12:00:00+0800",\n'
                '      "last_touched_at": "2026-03-25T12:00:00+0800",\n'
                '      "inactive_at": null,\n'
                '      "paused_at": null,\n'
                '      "status": "inactive",\n'
                '      "scope": "guard-test",\n'
                '      "files": [],\n'
                '      "mailbox": ".agent-local/mailboxes/agt_test1234.md",\n'
                '      "recovery_of": null,\n'
                '      "superseded_by": null\n'
                "    }\n"
                "  ]\n"
                "}\n"
            ),
            encoding="utf-8",
        )

        proc = self.run_cli("HEAD", env={"GH_TOKEN": "agent-token", "GITHUB_TOKEN": "user-token"})

        self.assertEqual(10, proc.returncode)
        self.assertIn("agent execution blocked", proc.stderr)


if __name__ == "__main__":
    unittest.main()
