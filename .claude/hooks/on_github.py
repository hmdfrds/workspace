"""Stop hook: a session cannot end its turn quietly while work of this project exists only on this PC.

Why (Firda, 2026-12-25): "from now on please track everyting", "i want this to be enforced", "prove it to me that this
mistake will not happen anymore". The full design of the wiki, two council runs and a commit lay on this PC only, although
a memory note already said that everything is tracked. So a program looks, and not the memory of an AI.

Tracked means ideas, to-dos and results, not every file (Firda, 2026-12-26: "what it mean by track is like todos. idea.
result. not file"). Before that it asked for any loose file, and three throwaway lists of a helper went to GitHub.

What it looks at, each time a session wants to stop:
  1. this folder, and `evidence` in the primary root (hmdfrds/workspace-evidence, #441): designs and results in `docs` that
     are not committed, commits that are not pushed. Any other loose file is nobody's business here
  2. council runs of this session: each result has to be a file in `evidence`, with the id of the run in its path
  3. clones of the repository in the scratch folder of this session: the same as 1
  4. words of the person that came after the last writing to an issue. No program can judge whether they hold a wish,
     so the session is asked once, and the answer is its own. This is the one part that is not certain.

The first time it refuses the stop. When 1 to 3 are still true at the second stop, it lets go, because a hook must not trap
a session without a network, and shows the list to the person. When the check itself fails, it says so to the person.
Tests: test_on_github.py beside this file.
"""

import glob
import json
import os
import re
import subprocess
import sys
import tempfile

REPOSITORY = "hmdfrds/workspace"
# Begins every refusal, so that words that were asked about once are not asked about again.
ASKED = "Not on GitHub yet"
# Only where a command begins: a file whose text names such a command writes nothing (found on 2026-12-25 with this file).
WRITES_ISSUE = re.compile(
    r"(?:^|[;&|(]|\bdo\b|\bthen\b)[ \t]*(?:gh issue (?:create|comment|edit)|gh api (?=[^\n]*(?:-X|--method|-f|-F|--input))[^\n]*issues)", re.M
)


def git(folder, *words):
    done = subprocess.run(["git", "-C", folder, *words], capture_output=True, text=True, encoding="utf-8", timeout=20)
    if done.returncode:
        raise RuntimeError("git %s in %s: %s" % (words[0], folder, done.stderr.strip()[:200]))
    return done.stdout


def only_here(folder):
    """What this git folder has that the server does not have."""
    out = []
    # Only `docs`: ideas and results are written there; elsewhere a loose file may be scrap.
    files = git(folder, "status", "--porcelain", "-uall", "--", "docs").splitlines()
    if files:
        out.append("%s: %d files not committed (%s)" % (folder, len(files), ", ".join(f[3:] for f in files[:3])))
    # HEAD besides the branches: a trial may stand on no branch.
    commits = git(folder, "log", "--format=%h %s", "HEAD", "--branches", "--not", "--remotes=origin").splitlines()
    if commits:
        out.append("%s: %d commits not pushed (%s)" % (folder, len(commits), commits[0]))
    return out


def of_repository(folder):
    """Whether this is a clone of the repository, also a clone of a clone on this PC."""
    for _ in range(3):
        try:
            origin = git(folder, "remote", "get-url", "origin").strip()
        except RuntimeError:
            return False
        if REPOSITORY in origin:
            return True
        if not os.path.isdir(origin):
            return False
        folder = origin
    return False


def evidence_of(project):
    """The checkout of the evidence, beside the folder that all worktrees share."""
    shared = git(project, "rev-parse", "--path-format=absolute", "--git-common-dir").strip()
    return os.path.join(os.path.dirname(shared), "evidence")


def runs_not_kept(transcript, evidence):
    kept = git(evidence, "ls-files") if os.path.isdir(evidence) else ""
    out = []
    for path in sorted(glob.glob(os.path.join(glob.escape(transcript[: -len(".jsonl")]), "workflows", "wf_*.json"))):
        run = os.path.basename(path)[: -len(".json")]
        if run not in kept:
            out.append("the result of the council run %s (%s) is not in evidence/docs/design/rounds" % (run, path))
    return out


def words_not_written(transcript):
    """What the person said after the last issue was written to, and after the last time this was asked."""
    words, writing = [], {}
    with open(transcript, encoding="utf-8") as lines:
        for line in lines:
            entry = json.loads(line)
            if entry.get("isSidechain"):
                continue
            what, message = entry.get("attachment") or {}, entry.get("message") or {}
            content = message.get("content")
            if entry.get("type") == "user" and isinstance(content, str) and content.startswith("Stop hook feedback") and ASKED in content:
                words = []
            elif (entry.get("origin") or what.get("origin") or {}).get("kind") == "human":
                said = what.get("prompt") if what else content
                if isinstance(said, list):
                    said = " ".join(part.get("text", "") for part in said if isinstance(part, dict))
                words.append(said or "(a picture)")
            for part in content if isinstance(content, list) else []:
                if part.get("type") == "tool_use" and WRITES_ISSUE.search(str((part.get("input") or {}).get("command", ""))):
                    writing[part["id"]] = len(words)
                # Counts only when it worked, and only for what had been said when it was written.
                elif part.get("type") == "tool_result" and part.get("tool_use_id") in writing:
                    before = writing.pop(part["tool_use_id"])
                    if not part.get("is_error"):
                        words = words[before:]
                        writing = {key: max(0, n - before) for key, n in writing.items()}
    return words


def answer(data, project, scratch):
    transcript = data["transcript_path"]
    evidence = evidence_of(project)
    left = only_here(project) + runs_not_kept(transcript, evidence)
    if os.path.isdir(evidence):
        left += only_here(evidence)
    for found in sorted(glob.glob(os.path.join(scratch, "*", ".git"))):
        clone = os.path.dirname(found)
        if of_repository(clone):
            left += only_here(clone)
    if data.get("stop_hook_active"):
        return {"systemMessage": ASKED + ": " + "; ".join(left)} if left else None
    words = words_not_written(transcript)
    if not left and not words:
        return None
    text = ASKED + "."
    if left:
        text += " Commit and push now (look first that nothing private is in it): " + "; ".join(left) + "."
    if words:
        text += (
            " The person said this after the last writing to an issue. Write each wish, decision and correction in it to its"
            " issue now. When there is none, just stop again: " + " | ".join('"%s"' % " ".join(w.split())[:200] for w in words)
        )
    return {"decision": "block", "reason": text}


def main():
    try:
        data = json.load(sys.stdin)
        project = os.environ.get("CLAUDE_PROJECT_DIR") or data["cwd"]
        found = glob.glob(os.path.join(tempfile.gettempdir(), "claude", "*", data["session_id"], "scratchpad"))
        out = answer(data, project, found[0] if found else os.path.join(project, "no-scratch-folder"))
    except Exception as error:  # Must not trap the session, and must not be silent either.
        out = {"systemMessage": "The check that everything is on GitHub could not run: %s" % error}
    if out:
        print(json.dumps(out))


if __name__ == "__main__":
    main()
