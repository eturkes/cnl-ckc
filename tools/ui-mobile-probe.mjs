// Phone-layout probe for reviewer pages (n22): every .html under the given directories loads
// in a 390x844 mobile-emulated page (mobile viewport, touch, DPR 3); a page fails unless its
// clientWidth is 390 (the viewport meta applies), it has no page-level sideways scroll,
// every table wider than its box is one that a finger scrolls (a script also moves a clipped one) and
// brings its last column fully into view at scrollLeft = max, and no table cell's text leaves its cell
// (a table of fixed layout does not grow with a long word; contract rvk C5).
// The browser runs over its DevTools pipe (fds 3 + 4, NUL-delimited JSON; tools/cdp-pipe.mjs),
// so the probe needs node alone:  node tools/ui-mobile-probe.mjs <headless browser> <dir>...
//   → rc 0 | 1 (bad pages listed) | 2 (usage, no pages, browser failure, a page not measured once)
// The pages go over child probes, one browser each (tools/shards.mjs); `--shard <browser>` = a child.
import { readdirSync, statSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { open } from "./cdp-pipe.mjs";
import { share, sharded } from "./shards.mjs";

const fail = (why) => {
  console.error(`ui-mobile: ${why}`);
  process.exit(2);
};
const measure = () => {
  const de = document.documentElement;
  let wide = 0, reached = 0;
  for (const t of document.querySelectorAll("table")) {
    if (t.scrollWidth <= t.clientWidth) continue;
    wide += 1;
    t.scrollLeft = t.scrollWidth;
    const box = t.getBoundingClientRect();
    const cells = [...t.querySelectorAll("tr > :last-child")];
    const inside = (r) => r.left >= box.left - 1 && r.right <= box.right + 1;
    const scrolls = ["auto", "scroll"].includes(getComputedStyle(t).overflowX);
    if (scrolls && cells.every((c) => inside(c.getBoundingClientRect()))) reached += 1;
  }
  const spilt = [...document.querySelectorAll("th, td")].filter((c) => c.scrollWidth > c.clientWidth).length;
  return { cw: de.clientWidth, over: de.scrollWidth > de.clientWidth, wide, reached, spilt };
};

const probe = async (browser) => {
  const pages = await share();
  const { send, event, timed, quit, close } = open(browser, "ui-mobile-", fail);
  const measured = [];
  try {
    const { targetId } = await send("Target.createTarget", { url: "about:blank" });
    const { sessionId: s } = await send("Target.attachToTarget", { targetId, flatten: true });
    await send("Page.enable", {}, s);
    await send(
      "Emulation.setDeviceMetricsOverride",
      {
        width: 390,
        height: 844,
        deviceScaleFactor: 3,
        mobile: true,
        screenWidth: 390,
        screenHeight: 844,
        screenOrientation: { angle: 0, type: "portraitPrimary" },
      },
      s,
    );
    await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 1 }, s);
    for (const [index, f] of pages) {
      const loaded = event("Page.loadEventFired", s);
      const nav = await send("Page.navigate", { url: pathToFileURL(f).href }, s);
      if (nav.errorText) throw new Error(`${f}: ${nav.errorText}`);
      await timed(loaded, `${f}: load`);
      const { result, exceptionDetails } = await send(
        "Runtime.evaluate",
        { expression: `(${measure})()`, returnByValue: true },
        s,
      );
      if (exceptionDetails) throw new Error(`${f}: ${exceptionDetails.text}`);
      measured.push([index, result.value]);
    }
  } catch (e) {
    quit(e.message);
  }
  await close();
  console.log(JSON.stringify(measured));
};

const [first, ...rest] = process.argv.slice(2);
if (first === "--shard" && rest.length === 1) {
  await probe(rest[0]);
} else {
  if (!first || rest.length === 0) fail("usage: ui-mobile-probe.mjs <headless browser> <dir>...");
  const walk = (d) =>
    readdirSync(d).flatMap((n) => {
      const p = join(d, n);
      return statSync(p).isDirectory() ? walk(p) : p.endsWith(".html") ? [p] : [];
    });
  let files;
  try {
    files = rest.flatMap(walk).sort();
  } catch (e) {
    fail(e.message);
  }
  if (files.length === 0) fail("no .html pages under the given directories");
  const results = await sharded(files, Math.min(8, availableParallelism()), process.execPath, [
    fileURLToPath(import.meta.url),
    "--shard",
    first,
  ]).catch((e) => fail(e.message.replace(/^ui-mobile: /, "")));
  // Two counts that a page did not report, or that no page can have, are equal too.
  const count = (n) => Number.isSafeInteger(n) && n >= 0;
  const whole = (m) =>
    [m?.cw, m?.wide, m?.reached, m?.spilt].every(count) && m.reached <= m.wide && typeof m.over === "boolean";
  const torn = results.findIndex((m) => !whole(m));
  if (torn !== -1) fail(`${files[torn]}: not measured`);
  let bad = 0, wide = 0;
  results.forEach((m, i) => {
    wide += m.wide;
    if (m.cw !== 390 || m.over || m.reached !== m.wide || m.spilt > 0) {
      bad += 1;
      console.log(`bad: ${files[i]} clientWidth=${m.cw} sideways=${m.over} wide=${m.wide} reached=${m.reached} spilt=${m.spilt}`);
    }
  });
  console.log(`ui-mobile: ${files.length} pages, ${bad} bad, ${wide} wide tables`);
  process.exitCode = bad === 0 ? 0 : 1;
}
