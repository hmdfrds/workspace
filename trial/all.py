"""Every list of this folder at once, without those that need Windows."""
import runpy
from pathlib import Path
L = [runpy.run_path(str(Path(__file__).parent / f)) for f in ("mends.py", "second.py", "gone.py", "mistakes.py")]
ALL = [m for l in L for m in l["ALL"] if not m[1].startswith("app/")]
tested = L[0]["tested"]
