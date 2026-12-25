# Trial: live diagrams for the wiki (2026-12-25)

`diagram-trial.exe` opens the live trial. `page.png` is a drawn picture of a whole wiki page; nothing on it works.
The source is `pkg/diagram` and `probe`. To build it, put both into a clone of hmdfrds/workspace at d0e4c9c, set the members in `workspace.blood` to `["app", "probe", "pkg/*"]`, then `blood build probe.main --release`.
It belongs to section 4 of `../../modules/wiki.md`. It is a trial, not the product.
