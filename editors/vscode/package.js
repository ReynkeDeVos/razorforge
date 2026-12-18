const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const { binary } = require("./extension");
const { name, version } = require("./package.json");

const target = process.platform + "-" + process.arch;
const source = process.argv[2] || path.join(__dirname, "../../target/release", binary);
const bin = path.join(__dirname, "bin");
const executable = path.join(bin, binary);
fs.mkdirSync(bin, { recursive: true });
fs.copyFileSync(source, executable);
fs.chmodSync(executable, 0o755);
execFileSync("aube", [
  "dlx",
  "--package",
  "@vscode/vsce@4.1.1",
  "vsce",
  "package",
  "--target",
  target,
  "--no-dependencies",
  "--skip-license",
  "--out",
  name + "-" + version + "-" + target + ".vsix",
], { cwd: __dirname, stdio: "inherit" });
