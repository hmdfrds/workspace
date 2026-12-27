"""python -B .claude/hooks/test_on_github.py : real git folders in a temporary folder, no network."""

import json
import os
import subprocess
import tempfile
import unittest

import on_github

HUMAN = {"kind": "human"}


def run(folder, *words):
    subprocess.run(["git", "-C", folder, "-c", "user.name=t", "-c", "user.email=t@t", *words], check=True, capture_output=True)


class OnGithub(unittest.TestCase):
    def setUp(self):
        self.box = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(self.box.cleanup)
        # The name of the repository stands in the path, so it counts as a clone of it.
        self.server = self.at("hmdfrds/workspace.git")
        subprocess.run(["git", "init", "-q", "--bare", self.server], check=True)
        self.project, self.scratch = self.at("project"), self.at("scratch")
        self.clone(self.project)
        self.put(self.project, "a.md")
        self.push(self.project)
        self.log = self.at("log/s1.jsonl")
        self.write(self.log, "")

    def at(self, name):
        return os.path.join(self.box.name, name).replace("\\", "/")

    def write(self, path, text):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)

    def clone(self, to):
        subprocess.run(["git", "clone", "-q", self.server, to], check=True, capture_output=True)

    def put(self, folder, name):
        self.write(folder + "/" + name, "x")

    def commit(self, folder):
        run(folder, "add", "-A")
        run(folder, "commit", "-qm", "one")

    def push(self, folder):
        self.commit(folder)
        run(folder, "push", "-q", "origin", "HEAD")

    def says(self, again=False):
        return on_github.answer({"transcript_path": self.log, "stop_hook_active": again}, self.project, self.scratch)

    def talk(self, *entries):
        self.write(self.log, "\n".join(json.dumps(e) for e in entries))

    def test_everything_there_is_silent(self):
        self.assertIsNone(self.says())

    def test_a_loose_file_outside_of_docs_is_no_work(self):
        self.put(self.project, "anc.txt")
        self.clone(self.scratch + "/one")
        self.put(self.scratch + "/one", "a.txt")
        self.assertIsNone(self.says())

    def test_a_new_design_refuses_then_tells_the_person(self):
        self.put(self.project, "docs/design.md")
        self.assertEqual(self.says()["decision"], "block")
        self.assertIn("design.md", self.says()["reason"])
        self.assertIn("design.md", self.says(again=True)["systemMessage"])

    def test_a_commit_that_was_not_pushed(self):
        self.put(self.project, "design.md")
        self.commit(self.project)
        self.assertIn("1 commits not pushed", self.says()["reason"])

    def test_a_council_run(self):
        self.write(self.at("log/s1/workflows/wf_ab-1.json"), "{}")
        self.assertIn("wf_ab-1", self.says()["reason"])
        evidence = self.project + "/evidence"
        self.write(self.project + "/.git/info/exclude", "/evidence/\n")
        self.clone(evidence)
        self.put(evidence, "docs/rounds/wf_ab-1.json")
        self.assertIn("evidence", self.says()["reason"])
        self.push(evidence)
        self.assertIsNone(self.says())

    def test_a_worktree_has_the_evidence_of_the_primary_root(self):
        self.write(self.project + "/.git/info/exclude", "/evidence/\n")
        self.clone(self.project + "/evidence")
        run(self.project, "worktree", "add", "-q", "--detach", self.at("tree"))
        self.put(self.project + "/evidence", "docs/new.md")
        self.project = self.at("tree")
        self.assertIn("new.md", self.says()["reason"])

    def test_a_clone_and_a_clone_of_it(self):
        self.clone(self.scratch + "/one")
        subprocess.run(["git", "clone", "-q", self.scratch + "/one", self.scratch + "/two"], check=True, capture_output=True)
        subprocess.run(["git", "init", "-q", self.scratch + "/other"], check=True)
        self.put(self.scratch + "/other", "docs/b")
        self.assertIsNone(self.says())
        self.put(self.scratch + "/two", "docs/b")
        self.assertIn("scratch", self.says()["reason"])

    def test_words_until_they_are_written_to_an_issue(self):
        said = {"type": "user", "origin": HUMAN, "message": {"content": "more colours"}}
        late = {"type": "attachment", "attachment": {"type": "queued_command", "prompt": "and pictures", "origin": HUMAN}}
        note = {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "1", "input": {"command": "gh issue comment 94"}}]}}
        good = {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "1", "content": "ok"}]}}
        bad = {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "1", "is_error": True, "content": "no"}]}}
        self.talk(said, note, bad)
        self.assertIn("more colours", self.says()["reason"])
        self.talk(said, note, good)
        self.assertIsNone(self.says())
        self.talk(said, note, late, good)
        self.assertNotIn("more colours", self.says()["reason"])
        self.assertIn("and pictures", self.says()["reason"])

    def test_only_a_command_that_runs_counts_as_writing(self):
        for command in ("gh issue comment 94", "cd x && gh issue create", "gh api -X PATCH repos/a/issues/comments/1", "for n in 1; do gh issue edit $n; done"):
            self.assertTrue(on_github.WRITES_ISSUE.search(command), command)
        for command in ('echo "gh issue comment 94"', "gh issue view 94", "gh api repos/a/issues/94"):
            self.assertFalse(on_github.WRITES_ISSUE.search(command), command)

    def test_words_are_asked_about_once(self):
        said = {"type": "user", "origin": HUMAN, "message": {"content": "thanks"}}
        self.talk(said)
        asked = {"type": "user", "isMeta": True, "message": {"content": "Stop hook feedback:\n" + self.says()["reason"]}}
        self.talk(said, asked)
        self.assertIsNone(self.says())


if __name__ == "__main__":
    unittest.main()
