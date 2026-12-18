<h1 align="center">RazorForge</h1>
<p align="center"><strong>One formatter for C#, Razor and the web.</strong><br>Written in Rust. Runs in your editor and in CI.</p>

**Using C# and Razor?** Want [CSharpier](https://csharpier.com/)-style wrapping inside `@code` too? RazorForge wraps long C# calls and HTML attributes, formats Razor expressions, and tidies embedded CSS and JavaScript. Standalone web files, including TypeScript, use [Oxfmt](https://oxc.rs/docs/guide/usage/formatter)-inspired defaults.

**Want it in your favorite editor?** Save a file in VS Code, Neovim, LazyVim, Zed, Helix or Rider and let RazorForge handle the formatting.

<details>
<summary><strong>Install the CLI or set up your editor</strong></summary>

For the CLI, install stable Rust and a C compiler, then run

```sh
cargo install --locked --git https://github.com/ReynkeDeVos/razorforge
```

VS Code bundles the formatter. All other editors use `razorforge` on your PATH.

| Editor | Setup |
| --- | --- |
| [VS Code](editors/README.md#vs-code) | [Build the VSIX](editors/README.md#vs-code), then choose **Install from VSIX…** |
| [LazyVim](editors/README.md#lazyvim) | Copy [razorforge.lua](editors/lazyvim/razorforge.lua) into `~/.config/nvim/lua/plugins/` |
| [Neovim](editors/README.md#neovim) | Load the [Conform configuration](editors/neovim/conform.lua) |
| [Zed](editors/README.md#zed) | Merge [these settings](editors/zed/settings.json) into `.zed/settings.json` |
| [Helix](editors/README.md#helix) | Put [the helper](editors/helix/razorforge-helix) on PATH and merge [languages.toml](editors/helix/languages.toml) |
| [Rider / IntelliJ IDEA](editors/README.md#intellij-idea-and-rider) | Import [the file watchers](editors/jetbrains/razorforge.xml) under **Settings → Tools → File Watchers** |

</details>

**Want the same rules in your pipeline?** Run `razorforge --check .` in CI. It exits with `1` for formatting changes and `2` for errors.

```sh
razorforge --diff .    # Preview changes
razorforge --write .   # Apply them
```

| Supported files | Extensions |
| --- | --- |
| C#, Blazor & Razor Pages | `.cs` `.csx` `.razor` `.cshtml` |
| Projects & builds | `.csproj` `.fsproj` `.vbproj` `.slnx` `.proj` `.props` `.targets` `.nuspec` `.pubxml` |
| XML & resources | `.xml` `.config` `.resx` `.runsettings` `.xaml` `.axaml` |
| Markup & styles | `.html` `.htm` `.css` `.scss` |
| JavaScript & TypeScript | `.js` `.mjs` `.cjs` `.jsx` `.ts` `.mts` `.cts` `.tsx` |
| Data | `.json` `.jsonc` |

[EditorConfig](REFERENCE.md#editorconfig) · [Formatting rules](REFERENCE.md#formatting) · [Known limits](REFERENCE.md#limits) · [Development](REFERENCE.md#development)
