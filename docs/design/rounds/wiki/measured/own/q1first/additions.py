"""What can a quoted piece of code never see? A change that only adds. Small commits (1 to 3 product files, at most 40 lines), titles that speak of a fix or changed behaviour.
Counts how many remove or change no line of code at all. Usage: additions.py repo since ext"""
import re, subprocess, sys, random
repo, since, *ext = sys.argv[1:]
out = subprocess.run(["git", "-C", repo, "log", "--no-merges", f"--since={since}", "-p", "-U0", "-w", "--format=%x01%h %s", "--", *["*" + e for e in ext]], capture_output=True).stdout.decode("utf8", "replace")
n = only = 0; ex = []
plain = lambda x: x.strip() and not re.match(r"\s*(\*|//|/\*|import |package |@\w+$|[{})\];]+$)", x)
for c in out.split("\x01")[1:]:
    title, _, body = c.partition("\n"); files = re.split(r"^diff --git ", body, flags=re.M)[1:]
    files = [f for f in files if not re.search(r"test|\.spec\.|/i18n/|mock", f.split("\n")[0], re.I)]
    if not 1 <= len(files) <= 3 or not re.search(r"\b(fix\w*|bug|chang\w*|only|allow\w*|prevent\w*|limit\w*|must|should|when|if|not)\b", title, re.I): continue
    minus = [l[1:] for f in files for l in f.split("\n") if l.startswith("-") and not l.startswith("---") and plain(l[1:])]
    plus = [l[1:] for f in files for l in f.split("\n") if l.startswith("+") and not l.startswith("+++") and plain(l[1:])]
    if not plus and not minus or len(plus) + len(minus) > 40: continue
    n += 1; only += not minus; ex.append((title, len(minus), len(plus)))
print(repo.split("/")[-1], "small behaviour commits", n, "| only added lines:", only, f"({100*only/n:.0f}%)")
random.seed(11)
for e in random.sample(ex, min(int(__import__('os').environ.get('SHOW', 0)), len(ex))): print("  ", e)
