# The logo

The decision for issue #506. "Branches" was chosen on 2026-12-28: a W drawn as one line that ends in a point, like a branch in Changes.

![The logo](../../pkg/logo/logo.svg)

**Two drawings are the source**, both in `pkg/logo`: `logo.svg`, and `small.svg` below 30 pixels, with a thicker line, a larger point and less
empty space. The edge of the large one would be thinner than a pixel there, and grey. The tile has a lighter edge, because its own dark blue disappears on a dark taskbar.

**The icon is made of them and kept in git.** `blood run logo.main` writes `app/workspace.ico`, and a test fails when it does not show the drawings any
more. It is not made at each build, because Blood reads it from the package while it builds: `windows: Windows { icon: "workspace.ico" }` in
`app/package.blood` (Blood 0.0.25, docs/guide/packages.md, "Windows"). It has every size that Windows asks for in the title bar, the taskbar and Start from 100 to 400 percent
([Microsoft Learn, "Construct your Windows app's icon"](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-construction), 2026-08-05).

**Nothing else has to say it.** The Explorer and the entry in the Start menu show the icon of the file. Blood's toolkit gives it to the window, in the size that
fits the screen, and the taskbar takes it from there (Blood 0.0.25, `pkg/ui/win/shell_win.c:363`).

## Compared with other logos

Looked up on 2026-12-28, by words and by looking at the logos of 21 products that begin with W. It was no search by picture and none for trademarks.

| Logo | How near |
|---|---|
| [Wantedly](https://sg.wantedly.com/companies/wantedly/post_articles/332322), a network for jobs | **Too near for the first drawing**: a W whose last stroke is a loose light blue point at the top right |
| [Workspace by Ariehant](https://github.com/Ariehant/Workspace/pull/15), a desktop program for notes with the same name | a white W on a black tile, of three filled wedges, without a line or a point |
| [WakaTime](https://wakatime.com), time spent on code | a W as one line, in a ring, without a point |
| [Wellfound](https://wellfound.com), jobs | a heavy W with two points beside it, like a colon |

So the first drawing was changed: the point is no longer loose. The whole last stroke is blue and grows out of the white line, as a branch leaves the
main line, and the point sits on its end.
