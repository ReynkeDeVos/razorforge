"""Measure formatting-only CLI calls on a minimal project with MudBlazor sources."""
import json
import re
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

commands = {
    "razorforge": ["razorforge", "format", "src"],
    "csharpier": ["csharpier", "format", "--no-cache", "--no-msbuild-check", "src"],
    "dotnet": ["dotnet", "format", "whitespace", "Sample.csproj", "--no-restore", "-v", "diag"],
    "dotnet-folder": ["dotnet", "format", "whitespace", "--folder", "src", "-v", "diag"],
    "jetbrains": ["jb", "cleanupcode", "Sample.sln", "--no-build",
                  "--profile=Built-in: Reformat Code"],
}


def measure(root, tools):
    files = {f.relative_to(root): f.read_bytes() for f in root.rglob("*.cs")}
    assert files
    with tempfile.TemporaryDirectory() as work:
        path = Path(work)
        (path / "Sample.csproj").write_text(
            '<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>')
        def run(*cmd):
            return subprocess.run(cmd, check=True, cwd=path, capture_output=True)
        run("dotnet", "new", "sln", "--name", "Sample", "--format", "sln")
        run("dotnet", "sln", "Sample.sln", "add", "Sample.csproj")
        run("dotnet", "restore", "-p:NuGetAudit=false")
        out = path / "src"
        samples = {tool: [] for tool in tools}
        counts = {}
        for i in range(6):
            for name in tools[::1 if i % 2 == 0 else -1]:
                for f, data in files.items():
                    (out/f).parent.mkdir(parents=True, exist_ok=True)
                    (out/f).write_bytes(data)
                start = time.perf_counter_ns()
                result = run(*commands[name])
                ms = round((time.perf_counter_ns()-start)/1e6, 3)
                changed = sum((out/f).read_bytes() != data for f,data in files.items())
                if name.startswith("dotnet"):
                    summary = re.search(rb"Formatted (\d+) of (\d+) files",result.stdout + result.stderr)
                    assert summary and int(summary[2]) >= len(files), (result.stdout + result.stderr)[-500:]
                else:
                    assert changed
                assert changed == counts.setdefault(name, changed), (name,changed,result.stdout[-500:])
                print(name, i, ms, changed, file=sys.stderr, flush=True)
                if i:
                    samples[name].append(ms)
        return {name: dict(files=len(files),changed=counts[name],samples_ms=times,
                           median_ms=statistics.median(times)) for name,times in samples.items()}


if __name__ == "__main__":
    print(json.dumps(measure(Path(sys.argv[1])/"src/MudBlazor", sys.argv[2:] or list(commands)),indent=2))
