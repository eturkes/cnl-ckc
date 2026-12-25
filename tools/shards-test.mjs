// Red inputs of tools/shards.mjs, the second step of `just mobile`: a child that loses, repeats or
// invents a result, or ends badly, fails the whole run, beside children that answered.
import { sharded, share } from "./shards.mjs";
import { fileURLToPath } from "node:url";

const self = fileURLToPath(import.meta.url);
const [mode] = process.argv.slice(2);
if (mode !== undefined) {
  const mine = await share();
  // The child that holds item 0 misbehaves.
  const pairs = mine.map(([i, item]) => [i, item.toUpperCase()]);
  if (mine[0][0] === 0) {
    if (mode === "skip") pairs.shift();
    if (mode === "repeat") pairs.push(pairs[0]);
    if (mode === "foreign") pairs.push([99, "X"]);
    if (mode === "bare") pairs[0] = [0];
    if (mode === "garbage") process.stdout.write("not JSON ");
    if (mode === "status") process.exitCode = 1;
    if (mode === "killed") process.kill(process.pid, "SIGKILL");
  }
  if (mode === "late") await new Promise((ok) => setTimeout(ok, 40 * (7 - mine[0][0])));
  console.log(JSON.stringify(pairs));
} else {
  const items = [..."abcdefg"];
  const bad = [];
  for (const [count, kind] of [[1, "plain"], [3, "plain"], [3, "late"], [8, "plain"]]) {
    const got = await sharded(items, count, process.execPath, [self, kind]).catch((e) => [e.message]);
    if (got.join("") !== "ABCDEFG") bad.push(`${count} ${kind}: ${got}`);
  }
  for (const [kind, want] of [
    ["skip", "no result for a"],
    ["repeat", "two results for a"],
    ["foreign", "foreign result 99"],
    ["bare", "no [index, result] pair"],
    ["garbage", "JSON"],
    ["status", "ended (1)"],
    ["killed", "ended (SIGKILL)"],
  ]) {
    const got = await sharded(items, 3, process.execPath, [self, kind]).then(() => "passed", (e) => e.message);
    if (!got.includes(want)) bad.push(`${kind}: ${got}`);
  }
  for (const line of bad) console.log(`bad: ${line}`);
  console.log(`shards: 11 cases, ${bad.length} bad`);
  process.exit(bad.length === 0 ? 0 : 1);
}
