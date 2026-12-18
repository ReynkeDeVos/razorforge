const { execFile } = require("node:child_process");

const binary = process.platform === "win32" ? "razorforge.exe" : "razorforge";
const pattern =
  "**/*.{cs,csx,razor,cshtml,xml,csproj,props,targets,slnx,proj,resx,nuspec,runsettings,pubxml,config,ruleset,dcproj,html,htm,js,mjs,cjs,ts,mts,cts,slnf,webmanifest,json,jsonc,yaml,yml,css,scss}";

function format(executable, filename, input, signal) {
  return new Promise((resolve, reject) => {
    const child = execFile(executable, ["--stdin-filepath", filename], {
      signal,
      windowsHide: true,
      timeout: 15000,
      maxBuffer: 32 * 1024 * 1024,
    }, (error, stdout, stderr) => {
      if (error) return reject(new Error(stderr.trim() || error.message));
      if (input.trim() && !stdout.trim())
        return reject(new Error("Formatter returned empty output"));
      resolve(stdout);
    });
    child.stdin.on("error", (error) => {
      // Early exit may close stdin before the CLI reports its diagnostic.
      if (error.code !== "EPIPE") reject(error);
    });
    child.stdin.end(input);
  });
}

function activate(context) {
  const vscode = require("vscode");
  const executable = context.asAbsolutePath("bin/" + binary);
  context.subscriptions.push(vscode.languages.registerDocumentFormattingEditProvider(
    { scheme: "file", pattern },
    {
      async provideDocumentFormattingEdits(document, options, token) {
        const version = document.version;
        const input = document.getText();
        const controller = new AbortController();
        const cancellation = token.onCancellationRequested(() => controller.abort());
        try {
          const output = await format(executable, document.uri.fsPath, input, controller.signal);
          if (token.isCancellationRequested || version !== document.version || output === input)
            return [];
          const range = new vscode.Range(document.positionAt(0), document.positionAt(input.length));
          return [vscode.TextEdit.replace(range, output)];
        } catch (error) {
          if (!token.isCancellationRequested)
            vscode.window.showErrorMessage("RazorForge: " + error.message);
          return [];
        } finally {
          cancellation.dispose();
        }
      },
    },
  ));
}

module.exports = { activate, binary, format };
