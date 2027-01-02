# pictures.py FOLDER THEMES PLACES: draws the same places in the themes with FOLDER/before and FOLDER/after (the built programs), without a window, and compares them by pixel.
# The made-up workspace is that of workspace-evidence, docs/design/trials/1058-small-window/draw.py. Each place is drawn twice with "before": what differs there is no doing of the new Blood.
import os, subprocess, sys
from datetime import date, timedelta
from pathlib import Path
from PIL import Image, ImageChops

P = Path(sys.argv[1]).resolve()
THEMES = sys.argv[2].split(",")
PLACES = sys.argv[3].split(",")
home = P / "home"; page = home / "Shop"; code = home / "code"
env = {k: os.environ[k] for k in ("SYSTEMROOT", "WINDIR", "COMSPEC", "PATHEXT") if k in os.environ}
env.update(PATH=r"C:\Program Files\Git\cmd;" + os.environ["SYSTEMROOT"] + r"\System32", GIT_CONFIG_NOSYSTEM="1", COMPUTERNAME="Shop", WORKSPACE_FOLDER=page.as_posix(), WORKSPACE_SIZE="1280x800")
for k in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "TMP", "TEMP"): env[k] = str(home)
DAY = date.today()
DATED = {**env, "GIT_AUTHOR_DATE": f"{DAY}T00:10:00+0000", "GIT_COMMITTER_DATE": f"{DAY}T00:10:00+0000"}


def write(p, t):
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(t, encoding="utf8", newline="\n")


def git(at, *a, who="Ana"):
    subprocess.run(["git", "-C", str(at), "-c", f"user.name={who}", "-c", "user.email=somebody@example.org", *a], env=DATED, check=True, capture_output=True)


def workspace():
    write(page / "Today" / f"{DAY}.md", "Ben asks whether the export can also write the numbers of the parcels #orders\n\n- [ ] Write to the customer about the delivery that was split into two parcels\n- [x] Look at the change of the discount rules\n- [ ] [[Delivery of orders in several parcels]]\n\n| Country | Rate | Since |\n|---|---|---|\n| Germany | 19 % | 2007 |\n| Austria | 20 % | 1984 |\n")
    write(page / "Today" / f"{DAY - timedelta(days=1)}.md", "- [ ] Call the bank about the export\n- [x] Test the login with an old password\n")
    for n, (t, l) in enumerate([("Split an order into two parcels and print a label for each of them", "orders"), ("Export as CSV too, in both repositories", "export"), ("The login forgets the page that somebody wanted to see", "login"), ("Drafts are kept for 30 days", "orders")]):
        write(page / "Tasks" / f"2026123{n % 2}-09000{n}.md", f"# {t}\nHeavy orders go out in **two parcels**, each with its own label.\n\n- [x] The label knows its number\n- [ ] The bill lists both numbers\n\n#{l}\n")
    write(page / "Wiki" / "Delivery of orders in several parcels.md", "# Delivery of orders in several parcels\n\nAn order of more than 30 kg goes out in two parcels[^1]. See [[Rules for discounts]].\n\n> [!note] Since March\n> The post takes 30 kg and not 31.\n\n## How it is done\n\n```java\nif (order.weight().compareTo(LIMIT_FOR_ONE_PARCEL) > 0) { return split(order, LIMIT_FOR_ONE_PARCEL); }\n```\n\n| Weight | Parcels | Who carries them | What it costs |\n|---|---|---|---|\n| up to 30 kg | 1 | the post | 6.99 |\n| up to 60 kg | 2 | the post | 12.99 |\n\n## Open questions\n\n- Who pays for the second label?\n\n[^1]: Since March.\n")
    write(page / "Wiki" / "Rules for discounts.md", "# Rules for discounts\n\nThree orders in a month give 5 %.\n")
    for name in ("shop-backend", "shop-frontend"):
        at = code / name
        write(at / "src/main/java/shop/order/OrderResource.java", "class OrderResource { }\n")
        write(at / "src/main/java/shop/login/LoginFilter.java", "class LoginFilter { }\n")
        write(at / "readme.md", "# Shop\n")
        git(at.parent, "init", "-q", "-b", "main", str(at)); git(at, "add", "-A"); git(at, "commit", "-qm", "Begin")
        for n, t in enumerate(["Keep drafts for 30 days and not for 7, as support has asked", "Remove the old routes of the orders", "A discount is given once only", "The login says what is wrong"]):
            write(at / "src/main/java/shop/order/OrderResource.java", "class OrderResource {\n" + "".join(f"    int value{k} = {n};\n" for k in range(6)) + "}\n")
            git(at, "add", "-A"); git(at, "commit", "-qm", t, who=["Ana", "Ben"][n % 2])


def draw(program, name, theme, place):
    f = P / "pictures" / f"{theme.replace(' ', '-')}-{place}-{name}.png"
    f.parent.mkdir(exist_ok=True)
    write(page / "settings.json", '{"projects":["%s"],"theme":"%s"}' % (code.as_posix(), theme))
    r = subprocess.run([str(P / program / "workspace.exe"), "--headless-render", f.as_posix(), "--frames", "45"], cwd=P / program, env={**env, "WORKSPACE_PICTURE": place}, stdin=subprocess.DEVNULL, capture_output=True, timeout=120)
    if r.returncode or not f.exists(): raise SystemExit(f"{program} {theme} {place}: {r.returncode} {r.stderr[-300:]}")
    return Image.open(f).convert("RGB")


def differs(a, b):
    if a.size != b.size: return f"another size, {a.size} and {b.size}"
    d = ImageChops.difference(a, b)
    if d.getbbox() is None: return "the same"
    each = list(d.getdata())
    return f"{sum(1 for x in each if any(x))} pixels, at most {max(max(x) for x in each)} of 255, within {d.getbbox()}"


workspace()
same = other = 0
for theme in THEMES:
    for place in PLACES:
        one, two, again = draw("before", "before", theme, place), draw("after", "after", theme, place), draw("before", "again", theme, place)
        said, noise = differs(one, two), differs(one, again)
        if said == "the same": same += 1
        else: other += 1
        print(f"{theme:<14} {place:<9} {said}" + ("" if noise == "the same" else f"   (twice with the old one: {noise})"), flush=True)
print(f"{same} the same, {other} not")
