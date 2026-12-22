// Photographs design boards and reports faults a person would trip over (issue #3; rules in docs/design/round-1/BRIEF.md).
//   node tools/design/look.mjs <folder with 1.html, 2.html, ...> <folder for the pictures>
// For each board: N.png as drawn, N-glance.png at a third of the size (small text cannot be read there, as when you only
// glance at the other monitor), and one report.json. Exit code 1 when a board breaks a rule. Test: look.test.mjs.
import { spawn } from "node:child_process";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const EDGE = "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"; // on every Windows PC, so nothing to install
export const SIZE = { width: 1920, height: 1080 };
const GLANCE = 1 / 3;
const MIN_FONT = 14;      // px at 1920x1080; smaller is hard to read on a second monitor
const MIN_CONTRAST = 4.5; // WCAG 2.2 AA for normal text; 3 from 24 px, or bold from 18.66 px

/** Rules that follow from where the boards end up: a Design canvas, which allows no scripts and no outside files. */
export function sourceFaults(html) {
  const faults = [];
  if (/<script\b/i.test(html)) faults.push("has a <script>: boards are plain HTML and CSS");
  if (/<(iframe|object|embed|img)\b/i.test(html)) faults.push("has an iframe, object, embed or img: draw with CSS or inline SVG");
  if (/data:[a-z]+\//i.test(html)) faults.push("has a data: link");
  if (/\{\{|\}\}/.test(html)) faults.push("has {{ or }}, which the canvas reads as code");
  if (/\p{Extended_Pictographic}/u.test(html.replace(/[©®™]/g, ""))) faults.push("has an emoji: draw icons as SVG");
  const outside = [...html.matchAll(/(?:href|src)="(https?:[^"]+)"|url\(\s*['"]?(https?:[^)'"]+)/gi)].map((m) => m[1] ?? m[2])
    .filter((u) => !/^https:\/\/fonts\.(googleapis|gstatic)\.com/.test(u) && !/^https:\/\/github\.com\//.test(u));
  if (outside.length) faults.push(`loads or links outside files: ${outside.join(", ")}`);
  if (/@keyframes/.test(html) && !/prefers-reduced-motion/.test(html)) faults.push("moves without a prefers-reduced-motion rule");
  return faults;
}

/** Runs inside the page. Returns what is visible and what is wrong with it. */
function inspect({ width, height, minFont, minContrast }) {
  const rgba = (c) => { const m = c.match(/[\d.]+/g)?.map(Number) ?? [0, 0, 0, 0]; return [m[0], m[1], m[2], m[3] ?? 1]; };
  const over = (top, under) => top.slice(0, 3).map((v, i) => v * top[3] + under[i] * (1 - top[3]));
  const light = (c) => { const [r, g, b] = c.map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  // The colour behind an element, or null when a picture, gradient or SVG is behind it: that needs eyes, not a sum.
  const behind = (el) => {
    const layers = [];
    for (let e = el; e; e = e.parentElement) {
      if (e.namespaceURI !== "http://www.w3.org/1999/xhtml") return null;
      const s = getComputedStyle(e);
      if (s.backgroundImage !== "none") return null;
      const c = rgba(s.backgroundColor); if (c[3] > 0) layers.push(c);
      if (c[3] === 1) break;
      if (s.position === "absolute" || s.position === "fixed") return null; // may sit on top of something that is not its parent
    }
    return layers.reverse().reduce((under, top) => over(top, under), [255, 255, 255]);
  };
  const out = { words: 0, smallText: [], lowContrast: [], cutOff: [], outside: [], overlaps: [], contrastUnknown: 0 };
  const boxes = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const text = n.data.replace(/\s+/g, " ").trim(); const el = n.parentElement;
    if (!text || !el || el.closest("style, title, desc, [aria-hidden='true']")) continue;
    const s = getComputedStyle(el); const range = document.createRange(); range.selectNodeContents(n); const r = range.getBoundingClientRect();
    if (s.visibility === "hidden" || !el.checkVisibility({ opacityProperty: true }) || r.width < 1 || r.height < 1) continue;
    out.words += text.split(" ").filter((w) => /[\p{L}\p{N}]/u.test(w)).length;
    const label = text.slice(0, 50); const svg = !!el.closest("svg");
    const px = parseFloat(s.fontSize) * (svg ? el.getScreenCTM?.()?.a ?? 1 : 1);
    if (px < minFont - 0.01) out.smallText.push(`${px.toFixed(1)}px "${label}"`);
    if (r.left < -1 || r.top < -1 || r.right > width + 1 || r.bottom > height + 1) out.outside.push(label);
    for (let e = el; e && e !== document.body; e = e.parentElement) {
      const es = getComputedStyle(e); const b = e.getBoundingClientRect();
      if (es.overflow !== "visible" && (r.right > b.right + 2 || r.bottom > b.bottom + 4 || r.left < b.left - 2 || r.top < b.top - 4)) { out.cutOff.push(label); break; }
    }
    const bg = svg ? null : behind(el);
    if (!bg) out.contrastUnknown++;
    else {
      const [a, b] = [light(over(rgba(s.color), bg)), light(bg)]; const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      const need = px >= 24 || (px >= 18.66 && parseInt(s.fontWeight) >= 700) ? 3 : minContrast;
      if (ratio < need) out.lowContrast.push(`${ratio.toFixed(2)} (needs ${need}) "${label}"`);
    }
    for (const c of range.getClientRects()) boxes.push({ c, el, label });
  }
  for (let i = 0; i < boxes.length; i++) for (let j = i + 1; j < boxes.length; j++) {
    const [p, q] = [boxes[i], boxes[j]]; if (p.el === q.el || p.el.contains(q.el) || q.el.contains(p.el)) continue;
    const w = Math.min(p.c.right, q.c.right) - Math.max(p.c.left, q.c.left); const h = Math.min(p.c.bottom, q.c.bottom) - Math.max(p.c.top, q.c.top);
    if (w > 4 && h > 0.35 * Math.min(p.c.height, q.c.height)) out.overlaps.push(`"${p.label}" and "${q.label}"`);
  }
  const root = document.documentElement;
  if (root.scrollWidth > width + 1 || root.scrollHeight > height + 1) out.outside.push(`the page is ${root.scrollWidth}x${root.scrollHeight}`);
  for (const k of ["smallText", "lowContrast", "cutOff", "outside", "overlaps"]) out[k] = [...new Set(out[k])];
  return out;
}

/** A tiny DevTools client: Edge speaks it over a WebSocket, which Node has built in. */
async function openBrowser() {
  const profile = await mkdtemp(join(tmpdir(), "tavern-look-"));
  const edge = spawn(EDGE, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run", "--hide-scrollbars", "--force-color-profile=srgb", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const url = await new Promise((ok, no) => {
    let log = ""; const late = setTimeout(() => no(new Error(`Edge did not start in 20 s: ${log}`)), 20_000);
    edge.stderr.on("data", (d) => { log += d; const m = log.match(/ws:\/\/\S+/); if (m) { clearTimeout(late); ok(m[0]); } });
    edge.on("error", no);
  });
  const ws = new WebSocket(url); await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; });
  let id = 0; const waiting = new Map(); const events = [];
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { const w = waiting.get(m.id); waiting.delete(m.id); m.error ? w.no(new Error(m.error.message)) : w.ok(m.result); }
    else for (const e of [...events]) if (e.method === m.method && e.sessionId === m.sessionId) { events.splice(events.indexOf(e), 1); e.ok(m.params); }
  };
  const send = (method, params = {}, sessionId) => new Promise((ok, no) => { waiting.set(++id, { ok, no }); ws.send(JSON.stringify({ id, method, params, sessionId })); });
  const once = (method, sessionId) => new Promise((ok) => events.push({ method, sessionId, ok }));
  const close = async () => {
    const gone = new Promise((ok) => edge.once("exit", ok)); await send("Browser.close").catch(() => {}); ws.close(); await gone;
    await rm(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }); // Edge lets go of its files a moment after it exits
  };
  return { send, once, close };
}

export async function look(folder, outFolder) {
  const files = (await readdir(folder)).filter((f) => /^\d+\.html$/.test(f)).sort((a, b) => parseInt(a) - parseInt(b));
  if (!files.length) throw new Error(`no 1.html, 2.html, ... in ${folder}`);
  await mkdir(outFolder, { recursive: true });
  const browser = await openBrowser(); const report = {};
  try {
    for (const file of files) {
      const { targetId } = await browser.send("Target.createTarget", { url: "about:blank" });
      const { sessionId } = await browser.send("Target.attachToTarget", { targetId, flatten: true });
      const page = (m, p) => browser.send(m, p, sessionId);
      const scale = (deviceScaleFactor) => page("Emulation.setDeviceMetricsOverride", { ...SIZE, deviceScaleFactor, mobile: false });
      const evaluate = async (expression) => { const r = await page("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text); return r.result.value; };
      await page("Page.enable"); await scale(1);
      await page("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] }); // the finished look, not a frame of an animation
      const loaded = browser.once("Page.loadEventFired", sessionId);
      await page("Page.navigate", { url: pathToFileURL(join(folder, file)).href }); await loaded;
      await evaluate("document.fonts.ready.then(() => new Promise((ok) => requestAnimationFrame(() => requestAnimationFrame(ok))))");
      const shot = async (name) => writeFile(join(outFolder, name), Buffer.from((await page("Page.captureScreenshot", { format: "png" })).data, "base64"));
      const n = parseInt(file);
      const found = await evaluate(`(${inspect})(${JSON.stringify({ ...SIZE, minFont: MIN_FONT, minContrast: MIN_CONTRAST })})`);
      await shot(`${n}.png`); await scale(GLANCE); await shot(`${n}-glance.png`);
      report[file] = { rules: sourceFaults(await readFile(join(folder, file), "utf8")), ...found };
      await browser.send("Target.closeTarget", { targetId });
    }
  } finally { await browser.close(); }
  await writeFile(join(outFolder, "report.json"), JSON.stringify(report, null, 2));
  return report;
}

export const faultsOf = (b) => ["rules", "smallText", "lowContrast", "cutOff", "outside", "overlaps"].flatMap((k) => b[k].map((v) => `${k}: ${v}`));

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [folder, out] = process.argv.slice(2);
  if (!folder || !out) { console.error("usage: node look.mjs <folder with 1.html ...> <folder for the pictures>"); process.exit(2); }
  const report = await look(resolve(folder), resolve(out)); let bad = 0;
  for (const [file, b] of Object.entries(report)) {
    const faults = faultsOf(b); bad += faults.length;
    console.log(`${file}: ${b.words} words, ${faults.length} faults${b.contrastUnknown ? `, ${b.contrastUnknown} texts on a picture (check their contrast by eye)` : ""}`);
    for (const f of faults) console.log(`  ${f}`);
  }
  process.exit(bad ? 1 : 0);
}
