// Contract frm: a decision submitted from the pinned browser reaches the ledger. Every other test of the
// decision form writes its request by hand, headers included; a browser decides itself which `Origin` it
// sends, + the kernel refuses a foreign one.
// node ui-decision-probe.mjs <pinned headless browser> <ckc> <repo-root>
// <repo-root> = a git repository that holds the document /g/alpha/doc/a-10.html + no ledger; it gets one row.
// rc 0 = pass; 1 = a wrong answer; 2 = usage, server or browser failure.
import { spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { open } from "./cdp-pipe.mjs";

const [browser, ckc, root] = process.argv.slice(2);
let server;
const fail = (why) => { console.error(`ui-decision: ${why}`); server?.kill(); process.exit(2); };
if (!root) fail("usage: ui-decision-probe.mjs <headless browser> <ckc> <repo-root>");
const port = await new Promise((ok) => {
  const probe = createServer().listen(0, "127.0.0.1", () => { const { port } = probe.address(); probe.close(() => ok(port)); });
});
// No opener in reach: the server prints the sign-in address.
const env = Object.fromEntries(Object.entries(process.env).filter(([name]) =>
  !["BROWSER", "DISPLAY", "WAYLAND_DISPLAY", "WSL_DISTRO_NAME"].includes(name)));
server = spawn(ckc, ["ui", "serve", String(port), root], { env, stdio: ["pipe", "pipe", "inherit"] });
server.on("exit", (code) => fail(`server exited (${code})`));
server.stdout.setEncoding("utf8");
const site = `http://127.0.0.1:${port}`;
const { send, event, timed, quit, close } = open(browser, "ui-decision-", fail);
const ledger = join(root, "guidelines/alpha/audit/adjudication.tsv");
const rows = () => existsSync(ledger) ? readFileSync(ledger, "utf8").split("\n").slice(1, -1) : [];
const failures = [];
const expect = (label, got, want) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) failures.push(`${label}: ${JSON.stringify(got)}, expected ${JSON.stringify(want)}`);
};
try {
  let printed = "";
  const signin = await timed(new Promise((ok) => server.stdout.on("data", (text) => {
    printed += text;
    const at = printed.match(/Open this address: (\S+)\n/);
    if (at) ok(at[1]);
  })), "sign-in address");
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId: session } = await send("Target.attachToTarget", { targetId, flatten: true });
  await send("Page.enable", {}, session);
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, returnByValue: true }, session);
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  const loads = async (act) => {
    const loaded = event("Page.loadEventFired", session);
    await act();
    await timed(loaded, "page load");
  };
  const visit = (url) => loads(() => send("Page.navigate", { url }, session));
  // One decision through the form's own button → the title + path of the page that answers.
  const decide = async (name, comment) => {
    await loads(() => evaluate(`(() => {
      const form = document.querySelector("form");
      form.querySelector("input[value=approved]").checked = true;
      form.querySelector("input[name=reviewer]").value = ${JSON.stringify(name)};
      form.querySelector("textarea[name=comment]").value = ${JSON.stringify(comment)};
      form.querySelector("button").click();
    })()`));
    return evaluate("[document.title, location.pathname]");
  };
  const page = "/g/alpha/doc/a-10.html";
  await visit(signin);
  // Red input: the page under the policy that hides its origin → the browser sends `Origin: null`.
  await send("Fetch.enable", { patterns: [{ urlPattern: `*${page}`, requestStage: "Response" }] }, session);
  const paused = event("Fetch.requestPaused", session);
  const visited = visit(site + page);
  const { requestId, responseStatusCode, responseHeaders } = await timed(paused, "document answer");
  const hidden = responseHeaders.map((h) => h.name.toLowerCase() === "referrer-policy" ? { ...h, value: "no-referrer" } : h);
  await send("Fetch.continueResponse", { requestId, responseCode: responseStatusCode, responseHeaders: hidden }, session);
  await visited;
  await send("Fetch.disable", {}, session);
  expect("hidden origin", [await decide("Sample", "one line"), rows()], [["Forbidden", page], []]);
  // The page as the server sends it. Enter in the comment box posts a line break, which the ledger's
  // one line a row cannot hold: the refusal names it (contract ldg).
  await visit(site + page);
  expect("line break", [await decide("Sample", "one\nline"), rows()], [["Bad request", page], []]);
  expect("its page", (await evaluate("document.querySelector('main p').textContent")).split(". ")[0],
    "The comment holds a line break, a tab or a hidden control character");
  await visit(site + page);
  const title = await evaluate("document.title");
  expect("decision", await decide("Sample", "one line"), [title, page]);
  expect("ledger row", rows().map((row) => row.split("\t")).map((f) => [f[0], f[3], f[4], f[6]]), [["a-10", "approved", "Sample", "one line"]]);
  server.removeAllListeners("exit");
  server.kill();
  await close();
} catch (error) { quit(error.message); }
for (const line of failures) console.log(`bad: ${line}`);
if (failures.length) process.exit(1);
console.log("ui-decision: one decision recorded from the browser; a page that hides its origin + a comment of two lines are refused");
