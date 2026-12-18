# RazorForge 0.1.5 field test

## What worked on real projects?

We ran the default formatter in separate copies of three repositories, respecting their EditorConfig and ignore files. Then we ran `check` on those copies. A rejection includes any file the CLI reported as an error, even malformed test inputs and unsupported encodings. Accepted files include files already formatted and files intentionally left alone.

| Repository at tested revision | Files scanned | Rejected | Razor rejected / scanned | Further changes on second pass |
| --- | ---: | ---: | ---: | ---: |
| [MudBlazor](https://github.com/MudBlazor/MudBlazor/tree/54cee6a8a6b3bcf051489a12ff66ac48af145a3d) | 3,601 | 0 | 0 / 2,142 | 0 |
| [Orchard Core](https://github.com/OrchardCMS/OrchardCore/tree/07eaff605c59cc4bbb956ee357c045935ebf3a74) | 11,066 | 1 | 0 / 2,211 | 0 |
| [ASP.NET Core](https://github.com/dotnet/aspnetcore/tree/e57b0c26a1815ead6927d904ebd37e92961a6a5d) | 14,548 | 1 | 1 / 1,622 | 0 |
| **Total** | **29,215** | **2** | **1 / 5,975** | **0** |

The same inputs produced [364 errors in 0.1.3](https://github.com/ReynkeDeVos/razorforge/blob/v0.1.3/benchmarks/README.md), [23 in 0.1.4](https://github.com/ReynkeDeVos/razorforge/blob/v0.1.4/benchmarks/README.md) and **two in 0.1.5**. Both remaining files deliberately trigger compiler or parser errors. Both commands reported the same two paths and exited 2 in the affected repositories. MudBlazor passed without exclusions.

Of the [previous 23 errors](remaining.md), 17 files went through formatting, including 16 conditional templates. Seven needed edits. Four more files were non-XML configurations or encoded snapshots and stayed untouched. Across the entire run, the CLI explicitly marked 12 files as preserved. With the two optional fixture exclusions, `check` exited 0 on all three formatted copies, covering 29,213 files.

**Why keep 100 columns?** With four spaces for C# and Razor, it leaves room for a typical component call while allowing long argument lists to wrap. Two spaces keep nested web assets compact. We kept those defaults after reviewing sample diffs. The repositories have their own overrides. This exercise measures stability and coverage, not developer preference.

### Independent checks

The [.NET 10 validator](validate/Program.cs) compared 13,933 changed C# files. Roslyn found zero differences in ordered node kinds, token kinds, token text or missing flags. This skips trivia such as comments and inactive preprocessor regions. The validator reads text, ignoring BOM-only differences.

Across 4,250 changed Razor files, the standalone Razor SDK parser reported a different set of error IDs with multiplicities for [Interop.razor](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Components/Testing/testassets/NativeAotTestApp/Components/Pages/Interop.razor). This parser runs without project imports or tag helpers and reported errors in both versions. Both versions compiled cleanly in a minimal .NET 10 Razor project with supporting types. We did not build the three full applications or compare rendered pages. Stable output alone cannot establish semantic equivalence.

We also expanded the 16 template inputs before and after formatting using `dotnet new` with a temporary template manifest and four sets of Boolean flags. All 52 JSON comparisons matched after parsing without comments. All 12 Razor comparisons matched after removing whitespace. These checks cover sample combinations and cannot detect changes in whitespace-sensitive Razor output.

## How long does a fresh CLI call take?

The timings below are from **0.1.4**. We reran the compatibility tests above for 0.1.5.

![Median and range of CLI timings on MudBlazor](../docs/benchmarks.png)

### C# project test

All tools received copies of the same 682 C# sources from `src/MudBlazor` with no repository configuration. We used a minimal .NET 10 project and solution, with restore outside the timed interval. Each command ran once to warm up, then five times with inputs reset each time. The order alternated within two groups, first Microsoft project mode, JetBrains and CSharpier, then RazorForge and Microsoft folder mode. Timings include process startup, project loading and file writes. Machine load varied, so the ranges matter.

| Command | Median | Range | Files changed |
| --- | ---: | ---: | ---: |
| RazorForge 0.1.4 | 305 ms | 281–323 ms | 446 |
| CSharpier 1.4.3 | 3,465 ms | 2,766–7,177 ms | 545 |
| dotnet format whitespace · folder | 4,260 ms | 3,404–6,483 ms | 0 |
| dotnet format whitespace · project | 4,770 ms | 4,314–8,010 ms | 0 |
| JetBrains ReSharper CleanupCode 2026.3.2 | 80,647 ms | 53,190–108,097 ms | 682 |

[Project samples](project.json) · [Commands and checks](time_project.py)

Roslyn’s whitespace rules left the original sources unchanged. The diagnostic summary confirmed the workspace size. A separate control run corrected a deliberately misformatted file. ReSharper used the built-in Reformat Code profile with building disabled. CSharpier ran without caching or its MSBuild check. The tools do different work. This measures a fresh CLI invocation with warm filesystem caches, excluding project creation and input copying. We did not measure the Rider IDE, editor plugins or persistent servers.

### Razor and single-buffer tests

Of 168 Razor components, RazorForge accepted all and RazorFmt rejected 9. We timed the 159 accepted by both. For editor-style input, each invocation processes one unsaved buffer over stdin. These are separate seven-run medians after one warm-up, alternating order. The script also records a second C# batch outside the project test.

| Input | RazorForge | Other CLI |
| --- | ---: | ---: |
| 159 Razor files, write to disk | 70.383 ms | RazorFmt 1427.497 ms |
| MudAlert.razor, 790 bytes | 3.434 ms | RazorFmt 620.433 ms |
| MudAlert.razor.cs, 8,321 bytes | 5.579 ms | CSharpier 354.147 ms |

[Samples and exclusions](times.json) · [Timing script](time_cli.py)

Linux x64, Intel Core Ultra 5 135U, 14 logical CPUs, .NET SDK 10.0.405, RazorFmt 0.7.0. Output styles differ.

## Reproduce

Set `RF` to an absolute RazorForge checkout path. Put the release CLI, CSharpier, RazorFmt and JetBrains `jb` on PATH. Use a fresh directory outside your projects. Check out the three revisions linked above with the directory names below. Run the following in Bash with .NET SDK 10.0.405. The validator uses SDK internals that may change.

```bash
for repo in MudBlazor OrchardCore aspnetcore; do
  razorforge list-files "$repo" > "$repo.files"
  cp -a "$repo" "$repo.out"
  (cd "$repo.out" && razorforge format . --verbose) 2> "$repo.errors" || test $? -eq 2
  (cd "$repo.out" && razorforge check . --verbose) > "$repo.drift" 2> "$repo.errors2" || test $? -eq 2
  grep -c '^razorforge:' "$repo.errors"
  wc -l "$repo.drift"
done
dotnet run --project "$RF/benchmarks/validate" -c Release -- MudBlazor OrchardCore aspnetcore
python3 "$RF/benchmarks/time_project.py" MudBlazor dotnet jetbrains csharpier > project-tools.json
python3 "$RF/benchmarks/time_project.py" MudBlazor razorforge dotnet-folder > project-other.json
python3 "$RF/benchmarks/time_cli.py" MudBlazor > times.json
```
