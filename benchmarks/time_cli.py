"""Measure fresh processes on identical copies of the MudBlazor library."""
import json
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import tempfile
import time


def run(cmd, cwd, data=None, codes=(0,)):
    start = time.perf_counter_ns()
    result = subprocess.run(cmd, cwd=cwd, input=data, capture_output=True)
    ms = (time.perf_counter_ns() - start) / 1e6
    if result.returncode not in codes or data and not result.stdout.strip():
        raise RuntimeError(cmd, result.returncode, result.stderr[:500])
    return round(ms, 3), result.stderr.decode()


def measure(source, folder, ext, other):
    for path in source.rglob("*." + ext):
        target = folder / path.relative_to(source)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, target)
    count = len(list(folder.rglob("*." + ext)))
    exclusions = {}
    if ext == "razor":
        for cmd in [["razorforge", "check", "."], [other, "--check", "."]]:
            _, err = run(cmd, folder, codes=(0, 1, 2, 3))
            exclusions[cmd[0]] = sorted({
                str(Path(line.split(": ", 1)[1].split(":", 1)[0]))
                for line in err.splitlines() if line.startswith(cmd[0] + ": ")
            })
        for name in set().union(*exclusions.values()):
            path = (folder / name).resolve()
            assert path.is_relative_to(folder) and path.suffix == ".razor"
            path.unlink()
    files = list(folder.rglob("*." + ext))
    assert files
    alert = folder / "Components/Alert" / ("MudAlert.razor" + (".cs" if ext == "cs" else ""))
    data = alert.read_bytes()
    writes = [["razorforge", "format", "."], [other, "--write", "."] if ext == "razor" else
              [other, "format", "--no-cache", "--no-msbuild-check", "."]]
    stdin = [["razorforge", "--stdin-filepath", str(alert)], [other] if ext == "razor" else
             [other, "format", "--stdin-path", str(alert), "--write-stdout", "--no-cache", "--no-msbuild-check"]]
    result = dict(total=count, exclusions=exclusions, files=len(files),
                  bytes=sum(f.stat().st_size for f in files), stdin_bytes=len(data))
    for label, commands in [("batch", writes), ("stdin", stdin)]:
        raw = {cmd[0]: [] for cmd in commands}
        for iteration in range(8):
            for cmd in commands[::1 if iteration % 2 == 0 else -1]:
                if label == "batch":
                    with tempfile.TemporaryDirectory(dir=folder.parent) as tmp:
                        shutil.copytree(folder, tmp, dirs_exist_ok=True)
                        ms, _ = run(cmd, tmp)
                else:
                    ms, _ = run(cmd, folder, data)
                if iteration:
                    raw[cmd[0]].append(ms)
        result[label] = {tool: dict(median_ms=statistics.median(times), samples_ms=times)
                         for tool, times in raw.items()}
    return result


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    sha = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
    with tempfile.TemporaryDirectory() as work:
        results = {"MudBlazor": sha}
        for suffix, tool in [("cs", "csharpier"), ("razor", "razorfmt")]:
            results[suffix] = measure(root / "src/MudBlazor", Path(work) / suffix, suffix, tool)
        print(json.dumps(results, indent=2))
