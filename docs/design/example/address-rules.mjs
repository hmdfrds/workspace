// Replays how DSpace makes a web address from a title, before and after DSpace/DSpace#12281, to prove concern R1 in
// STORY.md. The steps are copied from normalizeUrl in CustomUrlServiceImpl.java (BSD-3-Clause): the old one at
// ed3c1c54~1, the new one at ed3c1c54, lines 228-250. Run: node docs/design/example/address-rules.mjs
const noAccents = (t) => t.normalize("NFD").replace(/[\u0300-\u036f]/g, "");
const slug = (t) => t.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
const before = (t) => slug(noAccents(t));
const after = (t) => slug(noAccents(t).replace(/[^a-zA-Z0-9\s.\-_]+/g, ""));

// Known answers from DSpace's own tests at ed3c1c54 (CustomUrlServiceImplIT, CustomUrlConsumerIT): the replay is only
// worth something if it agrees with them.
const known = [["Study 2024: Étude 数据研究", "study-2024-etude"], ["Test Тестовый Publication", "test-publication"],
  ["Smith John测试Тест", "smith-john"], ["Тестовая статья", ""]];
for (const [title, want] of known) {
  if (after(title) !== want) { console.error(`replay is wrong: ${title} gave ${after(title)}, DSpace's test wants ${want}`); process.exit(1); }
}
console.log(`${known.length} of DSpace's own test cases match\n`);
for (const t of ["Input/Output models", "Research&Development", "O'Brien", "Q&A: Part 1", "Tests (2024)", "Smith John"]) {
  const [b, a] = [before(t), after(t)];
  console.log(`${t.padEnd(22)} before ${b.padEnd(22)} after ${a.padEnd(22)} ${a === b ? "same" : "CHANGED"}`);
}
