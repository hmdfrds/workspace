"""Which branches of known projects does one fixed rule take for a release? Input: files of `git ls-remote --heads`."""
import glob, os, re, sys
rule = re.compile(r"^(?:[A-Za-z]+[-/_])?v?\d+(?:[._]\d+)*[._](?:\d+|x)$|^(?:releases?|support|maintenance)[-/]v?\d+$")
for p in sorted(glob.glob(sys.argv[1] + "/heads-*.txt")):
    h = [l.split("refs/heads/")[1].strip() for l in open(p, encoding="utf8") if "refs/heads/" in l]
    y = [b for b in h if rule.match(b)]
    odd = [b for b in y if not re.match(r"^(release[-/]|v?\d|dspace-)", b)]
    print(os.path.basename(p)[6:-4], len(h), "branches,", len(y), "taken; prefix to look at:", *odd)
