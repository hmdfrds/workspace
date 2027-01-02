"""The one of live.py that no row saw at first."""
import runpy
from pathlib import Path
_m = runpy.run_path(str(Path(__file__).parent / "live.py"))
ALL = [m for m in _m["ALL"] if m[0].startswith("f:")]
tested = _m["tested"]
