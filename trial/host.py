"""Those of mends.py in app/, which need Windows."""
import runpy
from pathlib import Path
_m = runpy.run_path(str(Path(__file__).parent / "mends.py"))
ALL = [m for m in _m["ALL"] if m[1].startswith("app/")]
tested = _m["tested"]
