# RazorForge reference

## CLI

Build with stable Rust, Cargo and a C compiler for the Tree-sitter grammars.

```sh
cargo install --locked --path .
razorforge Pages/Counter.razor             # print the result
razorforge diff .                          # preview changes
razorforge format .                        # format in place
razorforge check .                         # verify in CI
razorforge list-files .                    # inspect the scan
razorforge print-config Pages/Counter.razor # resolved options as JSON
razorforge init                            # create a new .editorconfig
razorforge completions bash                # also zsh, fish, powershell and elvish
razorforge --width 80 --stdin-filepath Pages/Counter.razor < Pages/Counter.razor
```

Use `--help` or `--version` to inspect the installed CLI. `format` (aliases `fmt` and `write`) requires explicit paths. `check`, `diff` and `list-files` default to the current directory. Use `--jobs 4` to limit workers, `--verbose` for timing or `check --quiet` for errors only. The original modes `--check`, `--diff` and `--write` also work.

Check and diff exit with **0** for clean, **1** for changes and **2** for errors. Standard input never writes to the named file. Independent files run in parallel. Each changed file is replaced separately, so a failed batch can still update other files. Preview the first run in a clean checkout.

## Ignoring files

Put one Git-style pattern per line in `.razorforgeignore`. For example, to skip snapshots and generated C# clients while keeping one client in the formatter’s scope, use

```gitignore
Snapshots/
Clients/*.cs
!Clients/Manual.cs
```

`format`, `check`, `diff` and `list-files` skip matching files and directories even when named directly. Formatting a single ignored file to stdout or passing an ignored editor buffer through `--stdin-filepath` returns the original text. Use `--verbose` to see skipped inputs.

Directory scans respect Git ignore rules and `.razorforgeignore`. They include YAML workflows in `.github/workflows/` and `.gitlab-ci.yml`. They skip other hidden entries, symlinks, common generated suffixes, minified JS/CSS, `bin`, `obj`, `target`, `dist`, `node_modules` and `wwwroot/lib`. Explicit files bypass other scan exclusions, including `.gitignore`.

## Inline ignores

Put `// razorforge-ignore` above a C# statement or member to keep its internal layout. This also works in C# blocks in Razor. Use `-start` and `-end` for several statements, members or object initializer entries. An optional reason follows a space and a hyphen.

```csharp
// razorforge-ignore - keep the coordinates together
var origin = new Point( 0, 0 );

// razorforge-ignore-start
var left  = new Point(-1, 0);
var right = new Point( 1, 0);
// razorforge-ignore-end
```

In `.razor` and `.cshtml` markup, use a Razor comment before the next element, component or Razor block. It preserves the contents too, including nested markup and expressions. [Razor comments](https://learn.microsoft.com/en-us/aspnet/core/mvc/views/razor#comments) stay out of rendered HTML.

```razor
@* razorforge-ignore - keep this row together *@
<tr><td>@item.Name</td><td>@item.Price</td></tr>

@* razorforge-ignore-start *@
<Cell Value="Min"     />
<Cell Value="Maximum" />
@* razorforge-ignore-end *@
```

Keep both range markers under the same parent. RazorForge also recognizes `@* @formatter:off *@` and `@* @formatter:on *@` as a pair in Razor markup.

In XML and MSBuild files, use XML comments around a range or above the element to preserve, including its children.

```xml
<!-- razorforge-ignore -->
<ItemGroup><Compile Include="Example.cs" /></ItemGroup>
```

All three markers also accept the [CSharpier spelling](https://csharpier.com/docs/Ignore), such as `// csharpier-ignore` and `<!-- csharpier-ignore-start -->`. Keep both ends of a range in the same block, initializer or XML parent. Unmatched range markers cause a formatting error. Ignored code must still parse. File-wide line ending settings still apply.

## Formatting

The preferred width is 100 columns. Long calls and component attributes break across lines. An indivisible token, comment, string or expression can exceed the target.

| Files | Behavior |
| --- | --- |
| C# and scripts | Four spaces, Allman braces, wrapping for calls, parameters, initializers, chains and expressions. Parsed C# is checked again after changes for syntax and token preservation. |
| Razor and CSHTML | Four spaces, HTML nesting and attribute wrapping, C# blocks, expressions, control flow and plain JS/CSS blocks. Mixed content and whitespace-sensitive regions receive conservative handling. |
| XML, MSBuild and resources | Two spaces. Preserves namespace declarations, values, mixed content, CDATA and `xml:space="preserve"`. |
| YAML and YML | Two spaces by default, even with a global tab preference. The formatter checks parsed values, tags, aliases and structure before writing. A final literal or folded block keeps the original trailing line breaks. |
| HTML, CSS, SCSS, JS, TS, JSON and JSONC | Two spaces and LF. JavaScript and TypeScript prefer double quotes, semicolons, parentheses on arrow parameters and trailing commas in multiline lists. Common .NET appsettings files allow JSON comments. |

The defaults follow [CSharpier](https://csharpier.com/docs/Configuration) and [Oxfmt](https://oxc.rs/docs/guide/usage/formatter/config-file-reference). Output can differ. The C# and Razor printers use Tree-sitter, XML uses roxmltree, YAML uses pretty_yaml and saphyr-parser, and the web printers use dprint, Malva and markup_fmt. See the [extension list](src/lib.rs) and [editor setup](editors/README.md).

## Presets and sorting

Run one command in a project without an existing `.editorconfig`. If you already have one, merge the relevant settings from the linked file. All editors and the CLI read the same file.

| Command | C# and Razor layout |
| --- | --- |
| `razorforge init` | [Default](editorconfig.example) · four spaces, Allman braces, width 100 |
| `razorforge init --preset google` | [Google-inspired](presets/google.editorconfig) · two spaces, same-line braces and `else`, width 100 |
| `razorforge init --preset microsoft` | [ASP.NET Core-inspired](presets/microsoft.editorconfig) · four spaces, Allman braces, explicit newline settings, inherited width |
| `razorforge init --preset openai` | [OpenAI .NET SDK](presets/openai.editorconfig) · Allman and explicit spacing from the SDK’s custom C# section, two spaces for XML |
| `razorforge init --preset anthropic` | [Anthropic C# SDK](presets/anthropic.editorconfig) · Four spaces, CRLF |
| `razorforge init --preset aws-lambda` | [AWS Lambda for .NET](presets/aws-lambda.editorconfig) · Four spaces, Allman, width 140, CRLF |
| `razorforge init --preset unity-graphics` | [Unity Graphics](presets/unity-graphics.editorconfig) · Four spaces, LF |
| `razorforge init --preset jetbrains-fsharp` | [JetBrains ReSharper F# plugin](presets/jetbrains-fsharp.editorconfig) · Two spaces, LF, applies the plugin’s C# settings |
| `razorforge init --preset maui` | [.NET MAUI](presets/maui.editorconfig) · Tabs, Allman |

These starting points cover a subset of [Google’s C# guide](https://google.github.io/styleguide/csharpguide.html) and [Microsoft’s ASP.NET Core settings](https://github.com/dotnet/aspnetcore/blob/main/.editorconfig). Each project preset links to its source in the first line. We extend selected C# layout settings to Razor. These are project examples, with no claim of company-wide rules, naming enforcement or exact vendor output. Check your diff before adopting a preset that changes line endings.

Import and export order is preserved by default. To alphabetize named JS and TS bindings inside braces, add this to `.editorconfig`.

```ini
[*.{js,mjs,cjs,ts,mts,cts}]
razorforge_sort_named_imports_exports = true
```

This changes `import { z, a }` to `import { a, z }` and sorts named exports the same way. Module declarations stay in place to preserve side effects. C# `using` and Razor `@using` directives retain their order.

## EditorConfig

No configuration is required. The nearest matching settings win, including nested sections and globs. A CLI width overrides `max_line_length`.

```ini
root = true

[*]
max_line_length = 100
indent_style = space
indent_size = 2
insert_final_newline = true

[*.{cs,csx,razor,cshtml}]
indent_size = 4
csharp_new_line_before_open_brace = all

[*.{razor,cshtml}]
razorforge_wrap_attributes = true
```

Supported properties include `tab_width`, `end_of_line`, `charset` (UTF-8 BOM handling), `max_line_length` (10–1000000, or `off` for a high limit), and the settings above. C# supports selected [spacing and newline options](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/style-rules/csharp-formatting-options) for braces (all/none), else, catch, finally, commas, casts, operators, control keywords, calls, declarations and brackets. [The settings reader](src/config.rs) lists all recognized keys. Other options are ignored.

## Limits

Under a directory containing `.template.config/template.json`, RazorForge handles conditional JSON and retries failed Razor templates branch by branch. It supports up to six distinct conditions (64 combinations) and keeps shared lines when the layouts disagree. Double-escaped JSON template blocks stay intact. It does not evaluate arbitrary .NET template logic.

The CLI assumes no project-defined C# symbols. If parsing fails, it can preserve a simple `#if SYMBOL` block with no alternative branch or local `#define`. Compile with your actual build flags to validate that code.

Use `--verbose` to see which empty or command-argument `.config` files and `.Encoded.html` test snapshots with `HtmlEncode[[...]]` markers were preserved.

This is an early release. Unsupported or incomplete syntax can fail formatting. Interpolated strings and conditional compilation sections can retain their original layout. Razor files with `@preservewhitespace true` skip layout changes. Ambiguous embedded scripts and styles can be preserved as written. Check rendered pages where whitespace matters. Editor buffers use UTF-8. Disk files can also use BOM-marked UTF-16 in either byte order. The CLI preserves that encoding on write. JSON files accept comments and trailing commas. Some mixed Razor constructs retain their internal formatting. See the [remaining project test failures](benchmarks/remaining.md). XML DTDs are unsupported. Atomic replacements preserve file permissions, but can change ownership and extended metadata.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
node --test editors/vscode/extension.test.js
node editors/vscode/package.js
```

Packaging needs Node and aube. Run it on each target platform. It copies the local release executable into a platform-specific VSIX without publishing it. The CLI and VSIX are build outputs and are excluded from Git.
