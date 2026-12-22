// Proves canvas.mjs keeps every board, link and position right. Run: node --test tools/design/*.test.mjs
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { build, toBoard } from "./canvas.mjs";

const html = (n, link) => `<!doctype html><html lang="en"><head><title>Board ${n}</title><link href="https://fonts.googleapis.com/css2?family=Inter&display=swap" rel="stylesheet"><style>body{margin:0}</style></head><body><!-- note --><div style="width:1920px">${link ? `<a href="${link}">next</a>` : "end"}</div></body></html>`;
let dir;
before(async () => { dir = await mkdtemp(join(tmpdir(), "canvas-test-")); for (const k of ["a", "b"]) { await mkdir(join(dir, k)); await writeFile(join(dir, k, "1.html"), html(1, "2.html")); await writeFile(join(dir, k, "2.html"), html(2, "1.html")); } });
after(() => rm(dir, { recursive: true, force: true }));

test("two designs become four boards that do not overlap and lead to each other", async () => {
  const out = join(dir, "out"); const index = await build({ title: "T", at: "2026-12-23T00:00:00Z", rows: [{ key: "b", name: "B", note: "hi" }, { key: "a", name: "A" }] }, dir, out);
  assert.deepEqual(index.order, ["Main.dc.html", "b-2.dc.html", "a-1.dc.html", "a-2.dc.html"]);
  const read = (f) => readFile(join(out, "project", f), "utf8");
  assert.match(await read("Main.dc.html"), /href="b-2\.dc\.html"/); assert.match(await read("b-2.dc.html"), /href="Main\.dc\.html"/); assert.match(await read("a-2.dc.html"), /href="a-1\.dc\.html"/);
  const b = Object.values(index.boards);
  for (let i = 0; i < b.length; i++) for (let j = i + 1; j < b.length; j++) assert.ok(b[i].x + b[i].w <= b[j].x || b[j].x + b[j].w <= b[i].x || b[i].y + b[i].h <= b[j].y || b[j].y + b[j].h <= b[i].y, `${i} covers ${j}`);
  assert.deepEqual(JSON.parse(await read("canvas.json")), index);
});
test("a board keeps its font, style and content, and loses its comments", () => {
  const b = toBoard(html(1, "2.html"), () => "x.dc.html");
  for (const part of ["css2?family=Inter", "body{margin:0}", `<script src="./support.js"></script>`, "<div style=\"width:1920px\">"]) assert.ok(b.includes(part), part);
  assert.ok(!b.includes("<!-- note -->"));
});
test("a link to nowhere and a forbidden script are refused", () => {
  assert.throws(() => toBoard(html(1, "9.html"), () => null), /does not exist/); assert.throws(() => toBoard(html(1).replace("end", "<script></script>"), () => null), /script/);
});
