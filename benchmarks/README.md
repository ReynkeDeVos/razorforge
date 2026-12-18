# RazorForge 0.1.3 field test

## What worked on real projects?

We ran the default formatter in separate copies of three repositories, respecting their EditorConfig and ignore files. Then we ran `check` on those copies. A rejection includes any file the CLI reported as an error, even malformed test inputs and unsupported encodings. Accepted files include files already formatted and files intentionally left alone.

| Repository at tested revision | Files scanned | Rejected | Razor rejected / scanned | Further changes on second pass |
| --- | ---: | ---: | ---: | ---: |
| [MudBlazor](https://github.com/MudBlazor/MudBlazor/tree/54cee6a8a6b3bcf051489a12ff66ac48af145a3d) | 3,601 | 135 | 135 / 2,142 | 0 |
| [Orchard Core](https://github.com/OrchardCMS/OrchardCore/tree/07eaff605c59cc4bbb956ee357c045935ebf3a74) | 11,066 | 67 | 44 / 2,211 | 0 |
| [ASP.NET Core](https://github.com/dotnet/aspnetcore/tree/e57b0c26a1815ead6927d904ebd37e92961a6a5d) | 14,548 | 162 | 121 / 1,622 | 0 |
| **Total** | **29,215** | **364** | **300 / 5,975** | **0** |

All three commands reported errors on each pass (exit 2). The same paths failed both times. Of particular concern, RazorForge rejected 50 of the 168 components in MudBlazor’s main library. Try `razorforge check .` before making it mandatory in CI.

**What changed after the first run?** Version 0.1.2 would have changed 108 files again. The new version stabilizes nested JavaScript and TypeScript wrapping and embedded CSS comment indentation. We also fixed dropped optional C# declaration semicolons, kept comparisons together in long boolean chains and aligned Razor child content.

**Why keep 100 columns?** With four spaces for C# and Razor, it leaves room for a typical component call while allowing long argument lists to wrap. Two spaces keep nested web assets compact. We kept those defaults after reviewing sample diffs. The repositories have their own overrides. This exercise measures stability and coverage, not developer preference.

### Independent checks

The [.NET 10 validator](validate/Program.cs) compared 13,921 changed C# files. Roslyn found zero differences in ordered node kinds, token kinds, token text or missing flags. This skips trivia such as comments and inactive preprocessor regions. The validator reads text, ignoring BOM-only differences.

Across 3,986 changed Razor files, the standalone Razor SDK parser reported a different set of error IDs with multiplicities for [Interop.razor](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Components/Testing/testassets/NativeAotTestApp/Components/Pages/Interop.razor). This parser runs without project imports or tag helpers and reported errors in both versions. Both versions compiled cleanly in a minimal .NET 10 Razor project with supporting types. We did not build the three full applications or compare rendered pages. Stable output alone cannot establish semantic equivalence.

## How long does a fresh CLI call take?

![MudBlazor CLI timings by language](../docs/benchmarks.png)

| Input from MudBlazor | RazorForge | CSharpier 1.4.3 | RazorFmt 0.7.0 |
| --- | ---: | ---: | ---: |
| 682 C# files, write to disk | 253.322 ms | 2,298.190 ms | — |
| 112 Razor files, write to disk | 19.223 ms | — | 893.242 ms |
| MudAlert.razor.cs, stdin, 8,321 bytes | 4.657 ms | 310.987 ms | — |
| MudAlert.razor, stdin, 790 bytes | 2.655 ms | — | 493.250 ms |

[Raw samples and exclusions](times.json) · [Timing script](time_cli.py)

We copied only the matching source files from `src/MudBlazor`, with no project configuration. All 682 C# files ran. Of 168 Razor files, RazorForge rejected 50 and RazorFmt rejected 9, with 3 in common. We excluded the union of 56 from **both** timed runs. The tools apply different formatting rules and may change different numbers of files.

Each sample launches a fresh process on Linux x64 (Intel Core Ultra 5 135U, 14 logical CPUs, .NET SDK 10.0.405). Wall-clock medians include startup and I/O. We alternated order, discarded one warm-up per tool and measured seven runs per case. Every write started on a fresh copy. Copy time is excluded. CSharpier ran with caching and its MSBuild check disabled. We did not benchmark Rider, persistent servers or editor latency. Measurements used the Linux x64 release binary.

## Reproduce

Set `RF` to an absolute RazorForge checkout path. Put the release CLI, CSharpier and RazorFmt on PATH. Use a fresh directory outside your projects. Check out the three revisions linked above with the directory names below. Run the following in Bash with .NET SDK 10.0.405. The validator uses SDK internals that may change.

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
python3 "$RF/benchmarks/time_cli.py" MudBlazor > times.json
```
