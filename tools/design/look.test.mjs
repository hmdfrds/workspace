// Proves look.mjs on boards whose faults are known because they were planted. Run: node --test tools/design/*.test.mjs
import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { faultsOf, look, sourceFaults } from "./look.mjs";

const page = (body, css = "") => `<!doctype html><html lang="en"><head><title>t</title><style>body{margin:0;background:#fff;color:#111;font:20px sans-serif}${css}</style></head><body><div style="position:relative;width:1920px;height:1080px;overflow:hidden">${body}</div></body></html>`;
const clean = page(`<h1 style="margin:80px">Seven words are on this clean board</h1>`);
const faulty = page(`
  <p style="margin:40px;font-size:11px">tiny words</p>
  <p style="margin:40px;color:#bbb">faint words</p>
  <div style="margin:40px;width:120px;white-space:nowrap;overflow:hidden">chopped words that do not fit in here</div>
  <p style="position:absolute;left:1850px;top:300px;white-space:nowrap">leaving words that run off</p>
  <p style="position:absolute;left:600px;top:600px">under words</p><p style="position:absolute;left:610px;top:604px">over words</p>
  <p style="display:none">hidden words</p>`);
let dir, report;
before(async () => { dir = await mkdtemp(join(tmpdir(), "look-test-")); await writeFile(join(dir, "1.html"), clean); await writeFile(join(dir, "2.html"), faulty); report = await look(dir, join(dir, "out")); });
after(() => rm(dir, { recursive: true, force: true }));

test("a clean board has no faults and its words are counted", () => { assert.deepEqual(faultsOf(report["1.html"]), []); assert.equal(report["1.html"].words, 7); });
test("every planted fault is found, once each", () => {
  const b = report["2.html"]; const only = (list, word) => { assert.equal(list.length, 1, JSON.stringify(list)); assert.match(list[0], new RegExp(word)); };
  only(b.smallText, "tiny"); only(b.lowContrast, "faint"); only(b.overlaps, "under"); only(b.outside, "leaving");
  assert.ok(b.cutOff.some((t) => t.includes("chopped"))); assert.ok(!JSON.stringify(b).includes("hidden words"));
});
test("the pictures have the promised sizes", async () => {
  const size = async (f) => { const b = await readFile(join(dir, "out", f)); return [b.readUInt32BE(16), b.readUInt32BE(20)]; };
  assert.deepEqual(await size("1.png"), [1920, 1080]); assert.deepEqual(await size("1-glance.png"), [640, 360]);
});
test("what the canvas refuses is caught in the source", () => {
  for (const bad of ["<script>1</script>", "<img src='a'>", "<b>{{x}}</b>", "url(data:image/png;base64,x)", "<p>🍺</p>", `<link href="https://example.com/a.css">`, "<style>@keyframes a{}</style>"]) assert.equal(sourceFaults(bad).length, 1, bad);
  assert.deepEqual(sourceFaults(`<link href="https://fonts.googleapis.com/css2?family=Inter"><a href="https://github.com/DSpace/DSpace/pull/12281">→ PR</a>`), []);
});
