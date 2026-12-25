// The five screens of the whole app, for tavern#55. Every colour, distance and corner is one of gpui-kit 1.1.0, whose look is
// based on shadcn/ui: crates/component/src/theme/default-theme.json (colours) and website/docs/design-guides.md:215-221
// (distances 2, 4, 8, 12, 16, 24, 32), sidebar rows 28 px (sidebar/menu.rs:839), buttons 24 and 32 px. Icons are the ones
// it ships. The shoe shop and its people are made up.
//   node make.mjs <icons folder of gpui-kit> <folder for the pages>
import { readFileSync, writeFileSync } from "node:fs";
const [icons, out] = process.argv.slice(2);
const i = (n, s = 16) => readFileSync(`${icons}/${n}.svg`, "utf8").replace(/width="24"\s+height="24"/, `width="${s}" height="${s}"`).replace(/\s+/g, " ");
const css = `.row{display:flex;gap:8px;align-items:center}.chip{display:inline-flex;align-items:center;gap:4px;height:24px;padding:0 8px;border-radius:6px;background:var(--mute);font-size:12px;color:#404040;white-space:nowrap}.chip.b{background:var(--pale);color:#1d4ed8}.chip.g{background:#f0fdf4;color:#15803d}
.two{flex:1;display:grid;min-height:0}.col{border-right:1px solid var(--line);padding:12px;display:flex;flex-direction:column;gap:2px}.doc{padding:32px 48px;overflow:hidden}.doc h1{font-size:24px;line-height:32px;font-weight:600;letter-spacing:-.01em}.doc h2{font-size:16px;line-height:24px;font-weight:600;margin:24px 0 8px}.doc p,.doc li{line-height:24px;max-width:560px}.doc ol{padding-left:20px}
.li{padding:8px;border-radius:8px}.li.on{background:var(--on)}.li p+p{margin-top:2px}.in{padding-left:20px}
.code{font:13px/22px "Cascadia Mono",Consolas,monospace;white-space:pre}.code div{padding:0 12px;display:grid;grid-template-columns:28px 16px 1fr}.code span{color:var(--mid)}.code .add{background:#f0fdf4}.code .del{background:var(--rose)}
*{box-sizing:border-box;margin:0;padding:0}
:root{--ink:#0a0a0a;--mid:#737373;--line:#e5e5e5;--side:#fafafa;--on:#e5e5e5;--mute:#f5f5f5;--blue:#2563eb;--pale:#eff6ff;--red:#dc2626;--rose:#fef2f2}
html,body{width:1536px;height:960px;overflow:hidden;background:#fff;color:var(--ink);font:14px/20px "Segoe UI Variable Text","Segoe UI",sans-serif}
svg{flex:none;display:block}b{font-weight:600}.mid{color:var(--mid)}.xs{font-size:12px;line-height:16px}
.app{display:grid;grid-template-columns:240px 1fr 376px;height:960px}
.side{background:var(--side);border-right:1px solid var(--line);padding:12px;display:flex;flex-direction:column;gap:2px}
.side .sp{height:40px;display:flex;align-items:center;gap:8px;padding:0 8px;margin-bottom:8px;font-weight:600}.side .sp i{width:24px;height:24px;border-radius:6px;background:var(--ink);color:#fff;display:grid;place-items:center}.side .sp>svg{margin-left:auto;color:var(--mid)}
.it{height:28px;display:flex;align-items:center;gap:8px;padding:0 8px;border-radius:6px}.it svg{color:#404040}.it.on{background:var(--on);font-weight:600}.it span:last-child:not(:first-of-type){margin-left:auto}
.gr{font-size:12px;line-height:16px;color:var(--mid);padding:20px 8px 4px}.side .end{margin-top:auto}
.mainc{display:flex;flex-direction:column;min-width:0}.bar{height:48px;border-bottom:1px solid var(--line);display:flex;align-items:center;gap:8px;padding:0 16px}.bar b{font-size:14px;margin-right:auto}
.btn{height:32px;padding:0 10px;display:inline-flex;align-items:center;gap:8px;border:1px solid var(--line);border-radius:8px;background:#fff;font-weight:500;white-space:nowrap}.btn.p{background:#171717;border-color:#171717;color:#fafafa}.btn.sm{height:24px;padding:0 8px;font-size:12px;border-radius:6px}.btn svg{color:currentColor}
.av{width:24px;height:24px;border-radius:12px;background:#e5e5e5;font-size:11px;font-weight:600;display:grid;place-items:center;border:2px solid #fff;margin-left:-4px}.avs{display:flex;margin-right:8px}
.board{flex:1;position:relative;background-color:var(--mute);background-image:radial-gradient(#d4d4d4 1px,transparent 1px);background-size:24px 24px}
.fr{position:absolute;width:280px;background:#fff;border:1px solid var(--line);border-radius:12px;padding:12px}.fr h3{font-size:14px;font-weight:600;padding:0 4px 8px}
.cd{height:56px;border:1px solid var(--line);border-radius:8px;padding:0 12px;display:flex;align-items:center;gap:12px;background:#fff;margin-top:8px;position:relative}.cd>svg{color:#404040}.cd p{line-height:18px}.cd .xs{line-height:16px}
.cd.new{border-color:var(--blue);box-shadow:0 0 0 1px var(--blue)}.cd.bad{border-color:var(--red);box-shadow:0 0 0 1px var(--red)}
.stick{position:absolute;width:176px;height:76px;padding:12px;background:#fef9c3;border-radius:4px;box-shadow:0 4px 12px #00000014}
.pin{position:absolute;right:-11px;top:-11px;width:22px;height:22px;border-radius:11px;background:var(--blue);color:#fff;font-size:12px;font-weight:600;display:grid;place-items:center}
.n{display:inline-grid;place-items:center;width:20px;height:20px;border-radius:10px;background:var(--blue);color:#fff;font-size:12px;font-weight:600}
.pop{position:absolute;width:280px;background:#fff;border:1px solid var(--line);border-radius:12px;box-shadow:0 10px 30px #0000001f,0 2px 6px #00000014;padding:16px}
.must{background:var(--rose);color:#b91c1c;border-radius:8px;padding:8px 12px;margin:12px 0;display:flex;gap:8px}.must svg{margin-top:2px}
.tools{position:absolute;left:50%;transform:translateX(-50%);bottom:16px;height:40px;padding:4px;display:flex;gap:4px;background:#fff;border:1px solid var(--line);border-radius:12px;box-shadow:0 4px 12px #00000014}.tools i{width:32px;height:32px;border-radius:8px;display:grid;place-items:center}.tools i.on{background:#171717;color:#fff}.zoom{left:auto;right:16px;transform:none;align-items:center;font-size:12px}
.chat{border-left:1px solid var(--line);display:flex;flex-direction:column}.job{border-bottom:1px solid var(--line);padding:12px 16px}.job div{display:flex;align-items:center;gap:8px;height:24px}.job span{margin-left:auto}.job i{width:8px;height:8px;border-radius:4px;background:var(--blue);margin:0 4px}
.talk{flex:1;padding:16px;display:flex;flex-direction:column;gap:16px;justify-content:flex-end}.me{align-self:flex-end;background:var(--mute);border-radius:12px;padding:8px 12px;max-width:288px}.ans{display:grid;grid-template-columns:20px 1fr;gap:8px 8px;margin-top:8px}
.say{margin:0 16px 16px;border:1px solid #d4d4d4;border-radius:12px;padding:12px;height:84px;display:flex;flex-direction:column;justify-content:space-between;color:var(--mid)}.say div{display:flex;justify-content:space-between;align-items:center}.say i{width:28px;height:28px;border-radius:14px;background:#171717;color:#fff;display:grid;place-items:center}`;
const it = (icon, name, end = "", on) => `<div class="it${on ? " on" : ""}">${i(icon)}<span>${name}</span>${end ? `<span class="xs mid">${end}</span>` : ""}</div>`;
const cd = (icon, name, what, cls = "", extra = "") => `<div class="cd ${cls}">${i(icon, 20)}<div><p><b>${name}</b></p><p class="xs mid">${what}</p></div>${extra}</div>`;
const fr = (x, y, name, cards) => `<div class="fr" style="left:${x}px;top:${y}px"><h3>${name}</h3>${cards.join("")}</div>`;
const X = [24, 320, 616], Y = [24, 368];
const board = [
  fr(X[0], Y[0], "Choosing shoes", [cd("house", "Home", "First page, offers"), cd("search", "Search", "Find by name, size, colour"), cd("footprints", "Shoe page", "Photos, sizes, price"), cd("star", "Reviews", "What buyers think")]),
  fr(X[1], Y[0], "Buying", [cd("shopping-cart", "Cart", "What people want to buy"), cd("gift", "Gift cards", "Sell and use gift cards"), cd("credit-card", "Payment", "Card, bank, refunds"), cd("receipt", "Checkout", "Address, delivery, total", "bad")]),
  fr(X[2], Y[0], "After buying", [cd("package", "Orders", "What was bought"), cd("truck", "Delivery", "Send and track"), cd("undo-2", "Returns", "Send shoes back", "new", `<span class="pin">1</span>`), cd("mail", "E-mails", "Messages to buyers")]),
  fr(X[0], Y[1], "People", [cd("log-in", "Log in", "Password, reset"), cd("circle-user", "My account", "Name, addresses")]),
  fr(X[2], Y[1], "Shop owner", [cd("warehouse", "Stock", "How many are left", "new", `<span class="pin">2</span>`), cd("percent", "Prices", "Prices and sales"), cd("chart-column", "Reports", "Sales per month")]),
  `<div class="fr" style="left:24px;top:684px;width:872px"><h3>Under the hood</h3><div style="display:grid;grid-template-columns:repeat(4,1fr);gap:8px">${[cd("layers", "Shared", "Used by all parts"), cd("boxes", "Database", "Where data is kept"), cd("settings", "Setup", "Servers, settings"), cd("flask-conical", "Tests", "Checks that it works")].join("")}</div></div>`,
  `<div class="stick" style="left:24px;top:568px">Ask Mia: why 30 days for returns?</div>`,
].join("");
const pop = `<div class="pop" style="left:${X[1]}px;top:${Y[1] - 20}px"><b>Delivery date is shown before paying</b><p class="xs mid" style="margin-top:4px">Changed by the AI today, 14:20</p>
<div class="must">${i("triangle-alert")}<span><b>Must read.</b> Gift cards can no longer be used. You didn’t ask for that.</span></div>
<p><b>Why</b> Your task “Buyers ask when shoes arrive”.</p><p style="margin-top:4px"><b>Checked</b> by a second AI.</p>
<div style="display:flex;gap:8px;margin-top:16px"><span class="btn p">Bring them back</span><span class="btn">Show code</span></div></div>`;
const head = (title, right = "") => `<header class="bar"><b>${title}</b>${right}</header>`;
const me = t => `<div class="me">${t}</div>`, ai = t => `<div>${t}</div>`;
const ans = points => `<div class="ans">${points.map((p, k) => `<span class="n">${k + 1}</span><p>${p}</p>`).join("")}</div>`;
const app = (place, main, talk) => `<!doctype html><meta charset="utf-8"><title>${place}</title><style>${css}</style><div class="app">
<nav class="side"><div class="sp"><i>${i("footprints", 14)}</i>Shoe shop${i("chevron-down")}</div>${it("search", "Search", "Ctrl K")}
<div style="height:12px"></div>${it("map", "Map", "", place === "Map")}${it("square-check", "Tasks", "4", place === "Tasks")}${it("book-open", "Wiki", "", place === "Wiki")}${it("notebook-pen", "Notes", "Today", place === "Notes")}
<div class="gr">Projects</div>${it("folder", "shop-ui")}${it("folder", "shop-backend")}${it("folder", "shop-e2e")}
<div class="gr">Tags</div>${it("hash", "payment")}${it("hash", "mobile")}${it("hash", "ask-mia")}
<div class="end">${it("settings", "Settings")}</div></nav><main class="mainc">${main}</main>
<aside class="chat"><header class="bar"><b>Chat</b></header><div class="job"><div class="xs mid">Working now</div><div><i></i>Writing tests<span class="xs mid">Checkout</span></div><div><i></i>Updating the wiki<span class="xs mid">Returns</span></div></div>
<div class="talk">${talk}</div><div class="say">Ask anything, or say what you want<div><span class="xs">One chat for everything</span><i>${i("arrow-up")}</i></div></div></aside></div>`;
const when = `<span class="avs"><span class="av" style="background:#171717;color:#fff">AI</span><span class="av">M</span><span class="av">J</span></span><span class="btn">${i("calendar")}Changes since yesterday${i("chevron-down")}</span><span class="btn">${i("git-branch")}Compare</span>`;
const tools = zoom => `<div class="tools"><i class="on">${i("mouse-pointer-2")}</i><i>${i("hand")}</i><i>${i("pencil")}</i><i>${i("sticky-note")}</i></div><div class="tools zoom"><i>${i("minus")}</i>${zoom}<i>${i("plus")}</i></div>`;
const page = (n, html) => writeFileSync(`${out}/${n}.html`, html);

page(1, app("Map", head("Map", when) + `<div class="board">${board}${pop}${tools("100%")}</div>`,
  me("Buyers ask when their shoes arrive. Can we show the day before they pay?") + ai(`<p>Done. The day is shown above the pay button.</p><p style="margin-top:8px;color:#b91c1c"><b>But gift cards stopped working.</b> You didn’t ask for that. Shall I bring them back?</p>`)
  + me("What did Mia change yesterday?") + ai("<p>Two things. They’re marked on the map.</p>" + ans(["<b>Returns:</b> buyers have 30 days now, before it was 14.", "<b>Stock:</b> the owner gets a mail when fewer than 5 pairs are left."]))));

const file = (name, note, cls = "") => `<div class="cd ${cls}" style="height:48px">${i("receipt", 16)}<div><p>${name}</p><p class="xs mid">${note}</p></div></div>`;
const code = (name, said, lines) => `<div class="fr" style="position:static;width:auto;padding:0;overflow:hidden"><div style="padding:12px 16px;border-bottom:1px solid var(--line)"><b>${name}</b><p class="mid">${said}</p></div><div class="code" style="padding:8px 0">${lines.map(([n, sign, t]) => `<div class="${{ "+": "add", "-": "del" }[sign] ?? ""}"><span>${n}</span><b>${sign}</b>${t.replace(/</g, "&lt;")}</div>`).join("")}</div></div>`;
page(2, app("Map", head(`Map <span class="mid" style="font-weight:400">/ Buying /</span> Checkout`, when) + `<div class="board">
  <div class="fr" style="left:24px;top:24px"><h3>What it does</h3><p style="padding:0 4px">People enter their address, choose the delivery and see the total before they pay.</p><div style="padding:12px 4px 4px"><span class="btn">${i("book-open")}Open in wiki</span></div></div>
  <div class="fr" style="left:24px;top:196px"><h3>shop-ui</h3>${file("Checkout page", "checkout.component.html", "bad")}${file("Address form", "address.component.ts")}${file("Total", "total.component.ts")}</div>
  <div class="fr" style="left:24px;top:436px"><h3>shop-backend</h3>${file("Making the order", "CheckoutService.java", "new")}${file("Checking the address", "AddressCheck.java")}${file("Adding up the total", "TotalService.java")}</div>
  <div class="fr" style="left:24px;top:676px"><h3>Works together with</h3><div class="row" style="flex-wrap:wrap;padding:0 4px">${["Cart", "Payment", "Gift cards", "Delivery"].map(x => `<span class="chip">${x}</span>`).join("")}</div></div>
  <div style="position:absolute;left:320px;top:24px;width:576px;display:flex;flex-direction:column;gap:16px">
  <div class="must" style="margin:0;border:1px solid #fecaca">${i("triangle-alert")}<span style="flex:1"><b>Must read.</b> The line for gift cards was taken out. You didn’t ask for that.</span><span class="btn p">Bring it back</span></div>
  ${code("Checkout page", "The delivery day is shown. The gift card field is gone.", [[11, "", "<app-total [order]=\"order\" />"], [12, "-", "<app-gift-card [order]=\"order\" />"], [12, "+", "<p>Arrives {{ order.arrival | date: 'EEEE' }}</p>"], [13, "", "<button (click)=\"pay()\">Pay</button>"]])}
  ${code("Making the order", "Asks Delivery for the day and keeps it with the order.", [[48, "", "Order order = orders.create(cart);"], [49, "+", "order.setArrival(delivery.dayFor(order.address()));"], [50, "", "return orders.save(order);"]])}</div>
  ${tools("240%")}</div>`, me("Why is the gift card field gone?") + ai("<p>That was a mistake. The new line was put in its place instead of below it.</p><p style='margin-top:8px'>Nothing else uses that field, so I can put it back without changing anything else.</p>")));

const li = (t, sub, on) => `<div class="li${on ? " on" : ""}"><p>${on ? `<b>${t}</b>` : t}</p><p class="xs mid">${sub}</p></div>`;
const shoeFilter = `<div style="width:360px;border:1px solid var(--line);border-radius:12px;padding:16px;margin-top:8px"><b>Size</b><div class="row" style="margin-top:8px">${[38, 39, 40, 41, 42, 43].map(n => `<span class="btn${n === 41 ? " p" : ""}" style="padding:0 12px">${n}</span>`).join("")}</div></div>`;
page(3, app("Tasks", head("Tasks", `<span class="btn">${i("hash")}Tag${i("chevron-down")}</span><span class="btn p">${i("plus")}New task</span>`) + `<div class="two" style="grid-template-columns:304px 1fr"><div class="col">
  <div class="gr" style="padding-top:4px">To do</div>${li("Filter shoes by size", "Search", 1)}${li("Mail when shoes are back in stock", "E-mails, Stock")}${li("Show photos in reviews", "Reviews")}${li("Remember the last address", "Checkout")}
  <div class="gr">AI is working on it</div>${li("Test the new delivery day", "Checkout")}<div class="gr">Done today</div>${li("Buyers ask when shoes arrive", "Checkout, 1 must read")}</div>
  <div class="doc"><div class="row" style="margin-bottom:12px"><span class="chip">To do</span><span class="chip b">${i("search", 12)}Search</span><span class="chip">${i("hash", 12)}mobile</span></div><h1>Filter shoes by size</h1>
  <p style="margin-top:12px">Buyers write that they click on a shoe and then see that their size is sold out. They want to see only shoes that fit.</p><h2>How it should look</h2>${shoeFilter}<h2>It’s done when</h2><p>Choosing 41 hides every shoe without a 41.</p><p>The choice stays when I open a shoe and go back.</p>
  <div class="row" style="margin-top:24px"><span class="btn p">${i("sparkles")}Let the AI do it</span><span class="btn">${i("map")}Show on map</span></div></div></div>`,
  me("What should I do first?") + ai("<p><b>Filter shoes by size.</b> Three of your notes this week are about it, and it’s small.</p>")));

const tr = (t, cls = "", icon = "") => `<div class="it ${cls}">${icon ? i(icon) : ""}<span>${t}</span></div>`;
page(4, app("Wiki", head(`Wiki <span class="mid" style="font-weight:400">/ Buying /</span> Checkout`, `<span class="btn">${i("map")}Show on map</span><span class="btn">${i("pencil")}Edit</span>`) + `<div class="two" style="grid-template-columns:240px 1fr"><div class="col">
  ${tr("Start here", "", "house")}<div class="gr">The shop</div>${tr("Choosing shoes", "", "folder")}${tr("Buying", "", "folder")}<div class="in">${tr("Cart")}${tr("Gift cards")}${tr("Payment")}${tr("Checkout", "on")}</div>${tr("After buying", "", "folder")}${tr("People", "", "folder")}${tr("Shop owner", "", "folder")}
  <div class="gr">How to</div>${tr("Start the shop on my laptop")}${tr("Put a new version live")}<div class="gr">Decisions</div>${tr("Why three projects")}${tr("Why we don’t store cards")}</div>
  <div class="doc"><h1>Checkout</h1><div class="row" style="margin-top:8px"><span class="chip g">${i("square-check", 12)}Matches the code, checked today</span><span class="chip">${i("hash", 12)}payment</span></div>
  <p style="margin-top:16px">The last page before paying. People enter their address, choose the delivery and see the total.</p><h2>What happens</h2><ol><li>The address is checked. A wrong postcode is shown right away.</li><li>Delivery gives the price and the day the shoes arrive.</li><li>Gift cards are taken off the total.</li><li>People press Pay, and <b>Payment</b> takes over.</li></ol>
  <h2>Good to know</h2><p>People can buy without an account. The order is saved before they pay, so nothing is lost when a card is refused.</p>
  <h2>Where it is</h2><div class="row"><span class="chip">${i("folder", 12)}shop-ui / checkout</span><span class="chip">${i("folder", 12)}shop-backend / checkout</span></div>
  <h2>Last changes</h2><p>Today: the delivery day is shown.</p><p>12 December: people can buy without an account.</p></div></div>`,
  me("What happens when a card is refused?") + ai("<p>The order stays saved. People see “Your card was refused” and can try another one.</p><p style='margin-top:8px'>That was missing on this page, so I added it.</p>")));

const mark = n => `<span class="n" style="margin-left:8px">${n}</span>`;
page(5, app("Notes", head("Notes") + `<div class="two" style="grid-template-columns:240px 1fr"><div class="col">${li("Today", "Filter by size, Mia, socks", 1)}${li("Wednesday", "Photos in reviews")}${li("Tuesday", "Meeting about returns")}${li("Monday", "New shoes are coming")}</div>
  <div class="doc"><h1>Thursday, 24 December</h1><p class="xs mid" style="margin-top:4px">Only you write here. The AI reads it when you ask.</p>
  <p style="margin-top:24px">two more people wrote they can’t find their size. we need a filter${mark(1)}</p><p style="margin-top:16px">ask mia why returns are 30 days now</p><p style="margin-top:16px">the photos on the shoe page load really slow on my phone${mark(2)}</p><p style="margin-top:16px">buy socks</p></div></div>`,
  me("Make tasks from today’s note.") + ai("<p>I found two:</p>" + ans(["<b>Filter shoes by size</b><br>You already have this task. I added the two new messages.", "<b>Photos load slowly on the phone</b><br>New, for Shoe page."]) + '<div class="row" style="margin-top:12px"><span class="btn p">Add it</span><span class="btn">No</span></div>')));
