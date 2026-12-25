Question to answer here, asked on 2026-12-24: "can we write it with blood_lang"

Blood is a new systems language by Anomaly, who also make opencode (MIT licence, first public in December 2026). Read in its source at `v0.0.21` (2026-12-23). Nothing was built or run with it here.

**For it:** compiles to native programs, has its own window library that draws on the GPU (Direct3D 12 on Windows), and packages for git, SQLite, JSON-RPC and syntax trees.

**Against it today:**
- `README.md:14-15`: "early pre-alpha and will change a lot, with no backward compatibility before 1.0"; the ownership checker has "known gaps".
- `.github/SECURITY.md:28`: "still accepts some unsafe programs"; line 33: Windows "is experimental throughout `0.x`".
- `docs/windows-bootstrap.md`: desktop apps with `pkg/ui` on Windows "Passed on an earlier compiler. Not run again since its store was rewritten."
- Open issues that hit this app directly: anomalyco/blood issue 353 (no way to build a Windows program without a console), issue 168 (right and middle mouse clicks are not delivered), issue 1423 (on Windows a database in WAL mode cannot be shared with other processes).

**Recommendation:** stay with Rust and gpui-fast for this product. Look again when Windows is no longer experimental. The idea and the design do not depend on the language.

**What would change this:** the finished main screen, built in both, measured on the same computer.
