// One list of items over several child processes (contract rsm D5): a child gets its share as
// [index, item] pairs on stdin + reports [index, result] pairs as one JSON line. The parent takes
// the results alone when every item has exactly one, whatever the children say about the rest.
import { spawn } from "node:child_process";

const run = (command, args, share) =>
  new Promise((ok, ko) => {
    const child = spawn(command, args, { stdio: ["pipe", "pipe", "pipe"] });
    let out = "", err = "";
    child.stdout.setEncoding("utf8").on("data", (text) => (out += text));
    child.stderr.setEncoding("utf8").on("data", (text) => (err += text));
    child.on("error", (e) => ko(new Error(`shard: ${e.message}`)));
    child.on("close", (code, signal) => {
      if (code !== 0) return ko(new Error(err.trimEnd() || `shard ended (${signal ?? code})`));
      try {
        ok(JSON.parse(out));
      } catch (e) {
        ko(new Error(`shard: ${e.message}`));
      }
    });
    // A child that ends before it has read its share answers by its exit.
    child.stdin.on("error", () => {});
    child.stdin.end(JSON.stringify(share));
  });

// Every result in item order; rejects with the first fault once all children have ended.
export const sharded = async (items, count, command, args) => {
  const pairs = items.map((item, i) => [i, item]);
  const shares = Array.from({ length: Math.min(count, items.length) }, (_, k) =>
    pairs.filter(([i]) => i % count === k));
  const ended = await Promise.allSettled(shares.map((share) => run(command, args, share)));
  const failed = ended.find((e) => e.status === "rejected");
  if (failed) throw failed.reason;
  const results = new Map();
  for (const { value } of ended) {
    if (!Array.isArray(value)) throw new Error("shard: no list of results");
    for (const pair of value) {
      if (!Array.isArray(pair) || pair.length !== 2) throw new Error("shard: no [index, result] pair");
      const [i] = pair;
      if (!Number.isInteger(i) || i < 0 || i >= items.length) throw new Error(`shard: foreign result ${i}`);
      if (results.has(i)) throw new Error(`shard: two results for ${items[i]}`);
      results.set(i, pair[1]);
    }
  }
  return items.map((item, i) => {
    if (!results.has(i)) throw new Error(`shard: no result for ${item}`);
    return results.get(i);
  });
};

// A child's share, read whole.
export const share = async () => {
  let text = "";
  for await (const chunk of process.stdin.setEncoding("utf8")) text += chunk;
  return JSON.parse(text);
};
