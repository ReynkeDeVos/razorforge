const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { format } = require("./extension");

test("passes one literal path and the unsaved UTF-8 buffer, rejects failed or empty results", {
  skip: process.platform === "win32",
}, async (t) => {
  const dir = fs.mkdtempSync(path.join(require("node:os").tmpdir(), "razorforge-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const command = path.join(dir, "fake formatter");
  const file = path.join(dir, "a b;$(exit 1).razor");
  fs.writeFileSync(
    command,
    `#!/bin/sh
[ "$#" = 2 ] && [ "$1" = --stdin-filepath ] || exit 1
case "$2" in
  fail) echo partial; echo diagnostic >&2; exit 1 ;;
  empty) exit 0 ;;
esac
echo "$2"
cat
`,
    { mode: 0o755 },
  );
  const text = '@code { string name = "λ"; }\r\n';
  assert.equal(await format(command, file, text), file + "\n" + text);
  await assert.rejects(format(command, "fail", text), /diagnostic/);
  await assert.rejects(format(command, "empty", text), /empty output/);
});
