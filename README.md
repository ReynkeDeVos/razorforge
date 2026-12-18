# RazorForge

**Why should a long C# call stop wrapping when you move it from `Orders.razor.cs` into `@code`?**

RazorForge gives both files the same [CSharpier](https://csharpier.com/)-inspired layout. It also wraps component attributes, formats Razor expressions and handles plain CSS and JavaScript inside the page. The same Rust binary runs in your editor and in CI, with [Oxfmt](https://oxc.rs/docs/guide/usage/formatter.html)-inspired defaults for web assets.

**Linux x64** · [Download VS Code extension](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-0.1.2-linux-x64.vsix) · [Download JetBrains plugin](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-jetbrains-0.1.2-linux-x64.zip) · [Download CLI](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-0.1.2-linux-x64.tar.gz) · [All releases](https://github.com/ReynkeDeVos/razorforge/releases)

<details>
<summary><strong>Compare RazorForge with 16 alternatives</strong></summary>

**RazorForge keeps one C# style across code-behind files and Razor blocks.** Roslyn and Curb understand more C# style settings. CSharpier is the reference if you need exact CSharpier output. RazorForge can preserve mixed scripts and whitespace-sensitive markup, and complex Razor syntax can still fail.

✅ Supported · ◐ Partial, optional or delegated · 🧪 Experimental · ❌ Outside the documented scope · ? Unconfirmed · — No Razor support

| Formatter | .cs | .razor | .cshtml | XML / .csproj | Wrap C# | Wrap C# in Razor | Indent Razor HTML | Wrap attributes by width | Razor expressions | Inline JS / CSS | Web files¹ | JSON | YAML | EditorConfig | Opinionated | VS Code | CLI |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **RazorForge** | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ◐ | ◐ | ✅ | ✅ | ✅ | ◐ | ✅ | ✅ | ✅ |
| [Roslyn + Razor tooling](https://github.com/dotnet/razor) | ✅ | ✅ | ✅ | ❌ | ❌ | ❌ | ✅ | ? | ✅ | ? | ❌ | ❌ | ❌ | ✅ | ❌ | ✅ | ◐ |
| [dotnet format](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-format) | ✅ | ❌ | ❌ | ❌ | ❌ | — | — | — | — | — | ❌ | ❌ | ❌ | ✅ | ❌ | — | ✅ |
| [CSharpier](https://csharpier.com/docs/Configuration) | ✅ | ❌ | ❌ | ✅ | ✅ | — | — | — | — | — | ❌ | ❌ | ❌ | ◐ | ✅ | ✅ | ✅ |
| [Curb](https://github.com/nullean/curb#razor-experimental) | ✅ | 🧪 | 🧪 | ❌ | ◐ | 🧪 | 🧪 | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ✅ | ❌ | ? | ✅ |
| [RazorFmt](https://github.com/vybraan/razorfmt) | ❌ | ✅ | ✅ | ❌ | ❌ | ❌ | ✅ | ◐ | ◐ | ❌ | ❌ | ❌ | ❌ | ◐ | ◐ | ✅ | ✅ |
| [CSharpier + RazorFmt](https://github.com/vybraan/razorfmt) | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ | ✅ | ◐ | ◐ | ❌ | ❌ | ❌ | ❌ | ◐ | ◐ | ✅ | ✅ |
| [RazorFormatter](https://github.com/Khilaraj123/RazorFormatter) | ❌ | ✅ | ✅ | ❌ | ❌ | ? | ✅ | ◐ | ? | ✅ | ❌ | ❌ | ❌ | ◐ | ◐ | ✅ | ✅ |
| [BlazorLore](https://marketplace.visualstudio.com/items?itemName=BlazorLore.blazor-formatter) | ❌ | ✅ | ✅ | ❌ | ❌ | ? | ✅ | ◐ | ? | ? | ❌ | ❌ | ❌ | ? | ◐ | ✅ | ✅ |
| [Prettier + razor2 + CSharpier](https://github.com/rmacfie/prettier-plugin-razor2) | ✅ | ✅ | ✅ | ✅ | ✅ | ◐ | ✅ | ◐ | ? | ? | ✅ | ✅ | ✅ | ◐ | ✅ | ◐ | ✅ |
| [rsharpier](https://github.com/vivainio/rsharpier) | ✅ | ❌ | ❌ | ✅ | ✅ | — | — | — | — | — | ❌ | ❌ | ❌ | ◐ | ✅ | ? | ✅ |
| [csharp-format](https://github.com/uwx/csharp-format) | ✅ | ❌ | ❌ | ❌ | ✅ | — | — | — | — | — | ❌ | ❌ | ❌ | ✅ | ❌ | ? | ✅ |
| [Rider / ReSharper](https://www.jetbrains.com/help/rider/Code_Style_CSHARP_LineBreaksPageSchema.html) | ✅ | ✅ | ✅ | ✅ | ✅ | ? | ✅ | ? | ◐ | ? | ✅ | ✅ | ✅ | ✅ | ❌ | ❌ | ◐ |
| [dprint + CSharpier + Oxc](https://plugins.dprint.dev/info.json) | ◐ | ❌ | ❌ | ◐ | ◐ | — | — | — | — | — | ◐ | ◐ | ? | ? | ◐ | ✅ | ✅ |
| [Oxfmt](https://oxc.rs/docs/guide/usage/formatter.html) | ❌ | ❌ | ❌ | ❌ | ❌ | — | — | — | — | — | ✅ | ✅ | ✅ | ◐ | ✅ | ✅ | ✅ |
| [Prettier](https://prettier.io/docs/options) | ❌ | ❌ | ❌ | ❌ | ❌ | — | — | — | — | — | ✅ | ✅ | ✅ | ◐ | ✅ | ✅ | ✅ |
| [Rapikan](https://marketplace.visualstudio.com/items?itemName=Rapikan.rapikan) | ◐ | ❌ | ❌ | ? | ◐ | — | — | — | — | — | ◐ | ◐ | ◐ | ? | ◐ | ✅ | ? |

¹ Standalone HTML, CSS, JS and TS. The markup columns refer to Razor files only. Wrapping means inserting line breaks to fit a width. BlazorLore uses attribute counts. RazorFmt can wrap tags and formats single-line `@(...)` expressions. Pairing it with CSharpier keeps CSharpier in separate files. The [razor2 plugin](https://github.com/rmacfie/prettier-plugin-razor2#c-formatting) calls it inside Razor blocks.

Based on the linked documentation in December 2026. Rows that name multiple tools need those tools together. [Microsoft’s Razor tooling](https://github.com/dotnet/razor) supplies Razor support in the editor. [`dotnet format`](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-format) covers the C# side in CI. Roslyn LSP and Conform can still provide code intelligence and format-on-save respectively.

</details>

<details>
<summary><strong>Supported files and project settings</strong></summary>

| Purpose | Extensions |
| --- | --- |
| C# and Razor | `.cs` `.csx` `.razor` `.cshtml` |
| Build, publish and test | `.csproj` `.slnx` `.slnf` `.proj` `.dcproj` `.props` `.targets` `.nuspec` `.pubxml` `.runsettings` `.ruleset` |
| Configuration and resources | `.xml` `.config` (XML) `.resx` `.json` `.jsonc` `.webmanifest` |
| CI and deployment | `.yaml` `.yml` (GitHub Actions, GitLab CI, Docker Compose) |
| Pages, styles and interop | `.html` `.htm` `.css` `.scss` `.js` `.mjs` `.cjs` `.ts` `.mts` `.cts` |

That includes `Directory.Build.props`, `Directory.Packages.props`, `NuGet.Config`, `global.json`, `appsettings.*.json`, `launchSettings.json`, `Counter.razor.css` and [`Counter.razor.js`](https://learn.microsoft.com/en-us/aspnet/core/blazor/javascript-interoperability/location-of-javascript). TypeScript is optional source for projects that compile it to JavaScript. RazorForge does no compilation.

[EditorConfig](REFERENCE.md#editorconfig) is read for settings. Classic `.sln` and INI files are outside the formatter’s scope.

</details>

[![RazorForge wraps the same C# call in a code-behind file and a Razor block, then formats CSS and JavaScript](docs/demo.gif)](https://raw.githubusercontent.com/ReynkeDeVos/razorforge/main/docs/razorforge.mp4)

[Watch the 30-second demo with preservation and CI examples](https://raw.githubusercontent.com/ReynkeDeVos/razorforge/main/docs/razorforge.mp4) · Silent, 48-column example. Default width is 100.

## Set up your editor

**Linux x64 preview** · glibc 2.34+. Each option below includes or downloads the formatter. Install the CLI separately only for terminal use, CI or [manual setup](editors/README.md). The [installer](install.sh) leaves existing editor configs intact and writes a snippet to merge when needed.

<details>
<summary><strong>VS Code</strong></summary>

[Download the VSIX](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-0.1.2-linux-x64.vsix) → **Extensions → … → Install from VSIX…**. Or run

```sh
curl -fsSL https://raw.githubusercontent.com/ReynkeDeVos/razorforge/v0.1.2/install.sh | sh -s -- vscode
```

Choose **Format Document With… → Configure Default Formatter… → RazorForge** for each language. [Enable format on save](editors/vscode/README.md).

</details>

<details>
<summary><strong>Rider 2026.3</strong></summary>

[Download the plugin ZIP](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-jetbrains-0.1.2-linux-x64.zip) and leave it zipped. In **Settings → Plugins → ⚙ → Install Plugin from Disk…**, select the ZIP. Use **Tools → Format with RazorForge**. [File Watchers](editors/README.md#intellij-idea-and-rider) are an alternative for automatic formatting on save.

</details>

<details>
<summary><strong>IntelliJ IDEA 2026.3</strong></summary>

[Download the plugin ZIP](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-jetbrains-0.1.2-linux-x64.zip) and leave it zipped. In **Settings → Plugins → ⚙ → Install Plugin from Disk…**, select the ZIP. Use **Tools → Format with RazorForge**. [File Watchers](editors/README.md#intellij-idea-and-rider) are an alternative for automatic formatting on save.

</details>

<details>
<summary><strong>Neovim 0.10+</strong></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/ReynkeDeVos/razorforge/v0.1.2/install.sh | sh -s -- nvim
```

Restart Neovim. Save a file or run `:RazorForge`. No plugin manager required. If you already use Conform, see the [manual setup](editors/README.md#neovim).

</details>

<details>
<summary><strong>LazyVim</strong></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/ReynkeDeVos/razorforge/v0.1.2/install.sh | sh -s -- lazyvim
```

Restart LazyVim and use `<leader>cf` or save with autoformat enabled. This uses LazyVim’s existing Conform setup. Skip the plain Neovim installer.

</details>

<details>
<summary><strong>Zed</strong></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/ReynkeDeVos/razorforge/v0.1.2/install.sh | sh -s -- zed
```

Restart Zed and save a file. Enable the [language extensions](editors/README.md#zed) you use. Razor files use HTML highlighting.

</details>

<details>
<summary><strong>Helix</strong></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/ReynkeDeVos/razorforge/v0.1.2/install.sh | sh -s -- helix
```

Restart Helix and save a file or run `:format`. The built-in external formatter needs no plugin.

</details>

<details>
<summary><strong>Copy a setup prompt for an AI assistant</strong></summary>

```text
Set up https://github.com/ReynkeDeVos/razorforge for [editor] on this machine.
Check the OS, CPU and existing formatter settings first. Use the official
release for this host and the README’s editor-specific setup. Avoid a
separate CLI if the editor already bundles it. Preserve my settings, merge
only the necessary entries and ask before replacing another formatter.
Verify with a temporary .razor file. Do not reformat my project.
```

</details>

## CLI and CI

<details>
<summary><strong>Install with mise · Linux x64</strong></summary>

```sh
mise use -g github:ReynkeDeVos/razorforge@0.1.2
```

Omit `-g` to pin the tool in this project.

</details>

<details>
<summary><strong>Install with Homebrew · macOS or Linux</strong></summary>

```sh
brew tap reynkedevos/razorforge https://github.com/ReynkeDeVos/razorforge
brew install reynkedevos/razorforge/razorforge
```

Uses the Linux x64 binary where available. Other hosts build from source.

</details>

<details>
<summary><strong>Install with the shell script · Linux x64</strong></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/ReynkeDeVos/razorforge/v0.1.2/install.sh | sh -s -- cli
```

Installs to `~/.local/bin`. Keep that directory on your PATH.

</details>

<details>
<summary><strong>Download the binary · Linux x64</strong></summary>

[Get the archive](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-0.1.2-linux-x64.tar.gz) and [checksums](https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/SHA256SUMS). Extract `razorforge` into a directory on your PATH.

</details>

<details>
<summary><strong>Build with Cargo</strong></summary>

Requires stable Rust and a C compiler.

```sh
cargo install --locked --git https://github.com/ReynkeDeVos/razorforge --tag v0.1.2
```

</details>

```sh
razorforge diff .     # Preview changes
razorforge format .   # Apply them
razorforge check .    # CI exits 0 if clean, 1 for changes, 2 on error
```

[All commands](REFERENCE.md#cli) · [Formatting defaults](REFERENCE.md#formatting) · [Known limits](REFERENCE.md#limits) · [Development](REFERENCE.md#development)
