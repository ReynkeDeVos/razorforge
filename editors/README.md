# RazorForge in your editor

The [quick installs](../README.md#set-up-your-editor) include a Linux x64 formatter. Use the instructions below for custom paths, existing configs or local builds.

Save-time fixes cover formatting, including spacing, indentation and wrapping. Use your language server for semantic code actions. Since 0.1.6, editor buffers and file watchers respect `.razorforgeignore`.

## VS Code

Install the VSIX for the workspace host via **Extensions → … → Install from VSIX…**. It includes the native executable. No CLI installation or path setting is needed. In a saved file, choose **Format Document With… → RazorForge**. The extension sends the current buffer, including unsaved edits, to the bundled executable. It leaves the document alone on failure, cancellation or concurrent edits.

See the [format-on-save example](vscode/README.md). VS Code chooses a default formatter by language, so enable it only for languages you want. The extension itself matches [file paths](https://code.visualstudio.com/api/references/document-selector). The built-in Razor mode uses `razor`. Microsoft’s [C# extension](https://github.com/dotnet/vscode-csharp/blob/main/package.json) calls both Razor extensions `aspnetcorerazor`. VS Code's [XML language](https://github.com/microsoft/vscode/blob/main/extensions/xml/package.json) covers most MSBuild files. For files classified as plain text, add a specific file association such as `"files.associations": { "*.resx": "xml" }`. Avoid assigning a default formatter for all plain text.

To build a [platform-specific VSIX](https://code.visualstudio.com/api/working-with-extensions/publishing-extension#platformspecific-extensions) from the repository root, use Node.js and aube on the same platform as the release build.

```sh
cargo build --release
cd editors/vscode
node --test extension.test.js
node package.js
```

The last command runs VSCE locally and writes a file such as `razorforge-0.1.6-linux-x64.vsix`. For a custom Cargo target directory, pass the path to the host's release binary as the first argument to `package.js`. It never publishes the package.

## Manual CLI installation

From the repository root on Linux or macOS, with `~/.local/bin` on your PATH, run the following. Omit the build if you already have the matching release binary.

```sh
cargo build --locked --release
mkdir -p ~/.local/bin
install -m 755 target/release/razorforge editors/helix/razorforge-helix ~/.local/bin/
razorforge --version
```

On Windows use `cargo install --locked --path .` for the CLI. If your GUI editor doesn't inherit the terminal PATH, use an absolute path for the executable. The VS Code extension always uses its bundled version.

## LazyVim

Copy [razorforge.lua](lazyvim/razorforge.lua) into `~/.config/nvim/lua/plugins/` and restart. Use `<leader>cf` or save with autoformat enabled. The [LazyVim integration](https://www.lazyvim.org/plugins/formatting) lets LazyVim control formatting and selects RazorForge for matching files, including web files. Remove language names in the snippet if you already use another formatter for those languages. Use this file alone, without the standalone Neovim setup.

If you disabled automatic formatting globally, use `:lua vim.b.autoformat = true` in the current buffer, then save. For all buffers, set `vim.g.autoformat = true` in `lua/config/options.lua`. This also enables other formatters registered with LazyVim.

## Zed

Zed includes [YAML support](https://zed.dev/docs/languages/yaml). Enable the C#, HTML and XML language extensions you use. Merge [settings.json](zed/settings.json) into the project's `.zed/settings.json` or your user settings. Zed runs the [external formatter](https://zed.dev/docs/configuring-languages) on save with the real buffer path. The example uses the language names from Zed's [C# extension](https://github.com/zed-extensions/csharp) and associates Razor files with HTML for highlighting. RazorForge selects the Razor parser by extension. If you have a separate Razor language, move the HTML formatter entry to that language and remove the HTML association for Razor files.

## Neovim

For Neovim 0.10+, copy [razorforge.lua](neovim/razorforge.lua) into `~/.config/nvim/plugin/` and restart. It formats on save and adds `:RazorForge`. Use only one setup per editor.

### Conform alternative

Install [conform.nvim](https://github.com/stevearc/conform.nvim) and load [conform.lua](neovim/conform.lua) after the plugin loads. For example, copy it to `~/.config/nvim/lua/razorforge.lua` and call `require("razorforge")`. If you already call `conform.setup`, merge the options into that call and avoid running two formatters on the same files.

The [custom formatter](https://github.com/stevearc/conform.nvim/blob/master/doc/conform.txt) passes `$FILENAME` as one argument and formats on save. It checks extensions so it also works for files without a recognized [Neovim filetype](https://github.com/neovim/neovim/blob/master/runtime/lua/vim/filetype.lua). Use `:ConformInfo` to check availability.

## Helix

[Helix still describes its plugin system as unavailable](https://helix-editor.com/). Its [built-in external formatter](https://docs.helix-editor.com/languages.html) supports stdin, `:format` and format on save. Tested with Helix 25.07.1 on Linux.

1. Put the executable [razorforge-helix](helix/razorforge-helix) on PATH alongside `razorforge`. This helper needs a POSIX shell.
2. Merge the desired entries from [languages.toml](helix/languages.toml) into `~/.config/helix/languages.toml` or the project's `.helix/languages.toml`. Merge existing entries by name.
3. Restart Helix and run `hx --health razor` to check the helper.

The [built-in language list](https://github.com/helix-editor/helix/blob/25.07.1/languages.toml) uses `c-sharp` for C#. The sample adds Razor and .NET XML associations. The helper combines the basename of [`%{buffer_name}`](https://docs.helix-editor.com/command-line.html) with the [formatter's working directory](https://github.com/helix-editor/helix/blob/25.07.1/helix-view/src/document.rs#L826-L840) so nested paths work. A configured formatter takes precedence over LSP formatting for the whole language. Unsupported suffixes such as `.svg` pass through unchanged.

## IntelliJ IDEA and Rider

For JetBrains 2026.3 on Linux x64, install the [plugin ZIP](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.6/razorforge-jetbrains-0.1.6-linux-x64.zip) from disk. It registers a whole-file formatting service and **Tools → Format with RazorForge**. The plugin includes the formatter. To build locally, use JDK 25, run `cargo build --release --locked` and then `editors/jetbrains/package.sh /path/to/rider`. The ZIP is written to `target/`.

### File Watchers alternative

With the standalone CLI on PATH, enable the File Watchers plugin. Open **Settings → Tools → File Watchers → [Import](https://www.jetbrains.com/help/rider/Settings_Tools_File_Watchers.html)** and select [razorforge.xml](jetbrains/razorforge.xml). It includes project watchers for C#, Razor and CSHTML. Enable the watchers you need. If the IDE groups both Razor extensions into the same file type, keep only one Razor watcher. Turn off overlapping cleanup or reformat-on-save actions. The watchers use the saved file on disk and ignore externally triggered changes.

### Manual formatting for any supported file

Use an [IntelliJ IDEA external tool](https://www.jetbrains.com/help/idea/configuring-third-party-tools.html) or a [Rider external tool](https://www.jetbrains.com/help/rider/Configuring_Third-Party_Tools.html). In **Settings → Tools → External Tools**, add a local tool with these values.

| Field | Value |
| --- | --- |
| Name | RazorForge |
| Program | Absolute path to the release executable |
| Arguments | `--write "$FilePath$"` |
| Working directory | `$FileDir$` |
| [Synchronize files after execution](https://www.jetbrains.com/help/idea/settings-tools-external-tools.html) | Enabled |

Save the current file first. Run **Tools → External Tools → RazorForge** or assign the action a shortcut under **Settings → Keymap → External Tools**. This action rewrites the saved file on disk.

## Other editors

For a buffer formatter, run `razorforge --stdin-filepath <absolute-file-path>` with the full document on stdin. Pass the filename as one argument. Apply stdout only on exit code zero and display stderr on failure. Use `razorforge --write <path>` only for saved files.
