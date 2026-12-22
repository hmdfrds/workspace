// Replays how DSpace makes a web address from a title, before and after DSpace/DSpace#12281, to prove concern R2 in
// STORY.md. The steps are copied from normalizeUrl in CustomUrlServiceImpl.java (BSD-3-Clause): lines 229-250 at ed3c1c54,
// and the same method one commit earlier. Run: node docs/design/example/address-rules.mjs
const noAccents = (t) => t.normalize("NFD").replace(/[\u0300-\u036f]/g, "");
const slug = (t) => t.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
const before = (t) => slug(noAccents(t));
const after = (t) => slug(noAccents(t).replace(/[^a-zA-Z0-9 \t\n\x0B\f\r.\-_]+/g, "")); // Java's \s spelled out: JavaScript's matches more spaces

// [title, address before, address after]. The first four are DSpace's own test cases (CustomUrlServiceImplIT,
// CustomUrlConsumerIT), but both rules pass those, so they cannot tell the rules apart. The rest were worked out by hand from
// lines 240 and 244: a sign inside a word was a hyphen, and is now nothing.
const known = [["Study 2024: Étude 数据研究", "study-2024-etude", "study-2024-etude"], ["Test Тестовый Publication", "test-publication", "test-publication"],
  ["Smith John测试Тест", "smith-john", "smith-john"], ["Тестовая статья", "", ""],
  ["a/b c", "a-b-c", "ab-c"], ["a / b", "a-b", "a-b"], ["a.b_c-d", "a-b-c-d", "a-b-c-d"], ["a\u00a0b", "a-b", "ab"]];
for (const [title, was, is] of known) {
  if (before(title) !== was || after(title) !== is) { console.error(`replay is wrong for ${JSON.stringify(title)}: ${before(title)} / ${after(title)}, expected ${was} / ${is}`); process.exit(1); }
}
console.log(`${known.length} known cases match\n`);
for (const t of ["Input/Output models", "Research&Development", "Budget 2010–2020", "O'Brien", "Tests (2024)", "Smith John"]) {
  const [b, a] = [before(t), after(t)];
  console.log(`${t.padEnd(22)} before ${b.padEnd(22)} after ${a.padEnd(22)} ${a === b ? "same" : "CHANGED"}`);
}
