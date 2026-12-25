"""Draw small commits whose title says that behaviour changed, by lot, and print their old and new lines. The reader then writes the sentence that was true before.
Usage: draw.py repo since count seed ext..."""
import re, subprocess, sys, random
repo, since, count, seed, *ext = sys.argv[1:]
out = subprocess.run(["git", "-C", repo, "log", "--no-merges", f"--since={since}", "-p", "-U1", "-w", "--format=%x01%h %s", "--", *["*" + e for e in ext]], capture_output=True).stdout.decode("utf8", "replace")
ex = []
plain = lambda x: x.strip() and not re.match(r"\s*(\*|//|/\*|import |package |@\w+$)", x)
for c in out.split("\x01")[1:]:
    title, _, body = c.partition("\n"); files = re.split(r"^diff --git ", body, flags=re.M)[1:]
    files = [f for f in files if not re.search(r"test|\.spec\.|/i18n/|mock", f.split("\n")[0], re.I)]
    if not 1 <= len(files) <= 3 or not re.search(r"\b(only|allow\w*|prevent\w*|limit\w*|must|when|if|not|do not|don't|disallow\w*|require\w*|default|instead|longer|ignore\w*|increase\w*|reject\w*|validat\w*|changed)\b", title, re.I) or re.search(r"refactor|compil|typo|format|swagger|openapi|review|test", title, re.I): continue
    ls = [l for f in files for l in f.split("\n")[1:] if l[:1] in "+- @" and not re.match(r"\+\+\+|---", l) and (l[:1] == "@" or plain(l[1:]))]
    k = sum(l[0] in "+-" for l in ls)
    if 1 <= k <= 22: ex.append((title, [f.split("\n")[0].split("/")[-1] for f in files], ls))
random.seed(int(seed)); print(len(ex), "fit")
for t, f, ls in random.sample(ex, min(int(count), len(ex))): print("\n##", t[:170], f); print("\n".join(l[:190] for l in ls if l[0] != "@"))
