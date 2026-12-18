use anyhow::{Context, Result, bail, ensure};
use clap::{CommandFactory, Parser, Subcommand};
use ignore::WalkBuilder;
use rayon::prelude::*;
use similar::TextDiff;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    version,
    arg_required_else_help = true,
    subcommand_negates_reqs = true,
    about = "Format .NET, Razor and web files. A single input prints to stdout by default."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    /// Files or directories. Directories require --write, --check or --diff.
    #[arg(
        required_unless_present = "stdin_filepath",
        conflicts_with = "stdin_filepath"
    )]
    paths: Vec<PathBuf>,
    /// Read stdin using PATH to select language and EditorConfig.
    #[arg(
        long,
        value_name = "PATH",
        visible_alias = "stdin-filename",
        conflicts_with = "write"
    )]
    stdin_filepath: Option<PathBuf>,
    /// Replace changed files atomically.
    #[arg(short, long, group = "mode")]
    write: bool,
    /// List unformatted paths. Exit 1 for changes, 2 for errors.
    #[arg(short, long, group = "mode")]
    check: bool,
    /// Print a unified diff, using the same exit status as --check.
    #[arg(short, long, group = "mode")]
    diff: bool,
    /// Override the preferred line width (default 100).
    #[arg(long, global = true, visible_alias = "print-width")]
    width: Option<usize>,
    /// Limit parallel workers.
    #[arg(short = 'j', long, global = true)]
    jobs: Option<std::num::NonZeroUsize>,
    /// Only report errors in check mode.
    #[arg(short, long, global = true, conflicts_with = "verbose")]
    quiet: bool,
    /// Report file count and elapsed time on stderr.
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Clone, clap::ValueEnum)]
enum Preset {
    /// Four spaces, Allman braces and 100 columns.
    Razorforge,
    /// Google C# guide, two spaces and same-line braces.
    Google,
    /// ASP.NET Core, four spaces and Allman braces.
    Microsoft,
    /// OpenAI .NET SDK C# layout.
    Openai,
    /// Anthropic C# SDK, four spaces and CRLF.
    Anthropic,
    /// AWS Lambda for .NET, 140 columns and CRLF.
    AwsLambda,
    /// Unity Graphics, four spaces and LF.
    UnityGraphics,
    /// JetBrains ReSharper F# plugin, two spaces and LF for C#.
    JetbrainsFsharp,
    /// .NET MAUI, tabs and Allman braces.
    Maui,
}

#[derive(Subcommand)]
enum Command {
    /// Format files in place. Use --check or --diff to preview.
    #[command(visible_aliases=["fmt","write"])]
    Format {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        #[arg(long, conflicts_with = "diff")]
        check: bool,
        #[arg(long)]
        diff: bool,
    },
    /// List unformatted files without changing them.
    Check {
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,
    },
    /// Show a unified diff without changing files.
    Diff {
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,
    },
    /// List supported inputs after applying ignore rules.
    ListFiles {
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,
    },
    /// Print effective formatting options as JSON.
    PrintConfig { path: PathBuf },
    /// Create a starter .editorconfig without overwriting one.
    Init {
        /// Starting layout for C# and Razor.
        #[arg(long, value_enum, default_value = "razorforge")]
        preset: Preset,
    },
    /// Print shell completions.
    Completions { shell: clap_complete::Shell },
    /// Print the installed version.
    Version,
}

fn files(paths: &[PathBuf], verbose: bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut skipped = false;
    for path in paths {
        let kind = fs::symlink_metadata(path)
            .with_context(|| path.display().to_string())?
            .file_type();
        ensure!(
            kind.is_dir() || kind.is_file(),
            "expected regular file or directory: {}",
            path.display()
        );
        ensure!(
            kind.is_dir() || razorforge::supported(path),
            "unsupported file: {}",
            path.display()
        );
        if ignored(path, kind.is_dir(), verbose)? {
            skipped = true;
            continue;
        }
        if kind.is_file() {
            files.push(path.clone());
            continue;
        }
        let mut walker = WalkBuilder::new(path);
        walker
            .hidden(false)
            .require_git(false)
            .add_custom_ignore_filename(".razorforgeignore");
        walker.filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            if name.starts_with('.') && !matches!(&*name, ".github" | ".gitlab-ci.yml") {
                return false;
            }
            if let Some(parent) = e.path().parent() {
                if e.depth() > 1 && parent.ends_with(".github") {
                    return name == "workflows";
                }
                if e.depth() > 2 && parent.ends_with(".github/workflows") {
                    return name.ends_with(".yaml") || name.ends_with(".yml");
                }
            }
            !e.path().ends_with("wwwroot/lib")
                && !matches!(
                    name.as_ref(),
                    "bin" | "obj" | "node_modules" | "target" | "dist"
                )
        });
        for item in walker.build() {
            let item = item?;
            if !item.file_type().is_some_and(|t| t.is_file()) || !razorforge::supported(item.path())
            {
                continue;
            }
            let name = item.file_name().to_string_lossy().to_lowercase();
            if [
                ".g.cs",
                ".g.i.cs",
                ".designer.cs",
                ".generated.cs",
                ".g.razor",
                ".g.cshtml",
                ".min.js",
                ".min.css",
            ]
            .iter()
            .any(|s| name.ends_with(s))
            {
                continue;
            }
            files.push(item.into_path());
        }
    }
    files.sort_unstable();
    files.dedup();
    ensure!(skipped || !files.is_empty(), "no supported files found");
    Ok(files)
}

fn replace(path: &Path, original: &[u8], output: &[u8]) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    ensure!(
        meta.is_file() && !meta.permissions().readonly(),
        "refusing to overwrite non-file or read-only file"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(meta.nlink() == 1, "refusing to replace a hard link");
    }
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    file.write_all(output)?;
    file.as_file().set_permissions(meta.permissions())?;
    ensure!(fs::read(path)? == original, "file changed while formatting");
    file.persist(path)?;
    Ok(())
}

// The walker only filters descendants, not its starting paths or editor buffers.
fn ignored(input: &Path, is_dir: bool, verbose: bool) -> Result<bool> {
    let path = std::path::absolute(input)?;
    for dir in path.ancestors().skip(1) {
        let file = dir.join(".razorforgeignore");
        if !file.try_exists()? {
            continue;
        }
        let (rules, error) = ignore::gitignore::Gitignore::new(&file);
        if let Some(error) = error {
            return Err(error.into());
        }
        let matched = rules.matched_path_or_any_parents(&path, is_dir);
        if !matched.is_none() {
            if verbose && matched.is_ignore() {
                eprintln!("Ignored {} (.razorforgeignore)", input.display());
            }
            return Ok(matched.is_ignore());
        }
    }
    Ok(false)
}

fn process(path: &Path, args: &Cli) -> Result<Option<String>> {
    let bytes = if args.stdin_filepath.is_some() {
        io::read_to_string(io::stdin().lock())?.into_bytes()
    } else {
        fs::read(path)?
    };
    let input = razorforge::decode(&bytes)?;
    if args.stdin_filepath.is_some() && ignored(path, false, args.verbose)? {
        return Ok((!args.diff && !args.check).then(|| input.into_owned()));
    }
    let output = razorforge::format(path, &input, args.width)?;
    if args.verbose
        && let Some(reason) = razorforge::preserved_reason(path, &input)
    {
        eprintln!("Preserved {} ({reason})", path.display());
    }
    if !args.check && !args.write && !args.diff {
        return Ok(Some(output));
    }
    let utf16 = matches!(bytes.as_slice(), [0xff, 0xfe, ..] | [0xfe, 0xff, ..]);
    let output = if utf16 {
        output.strip_prefix('\u{feff}').unwrap_or(&output)
    } else {
        &output
    };
    if input == output {
        return Ok(None);
    }
    if args.write {
        if utf16 {
            let encode = if bytes[0] == 0xff {
                u16::to_le_bytes
            } else {
                u16::to_be_bytes
            };
            let mut encoded = bytes[..2].to_vec();
            encoded.extend(output.encode_utf16().flat_map(encode));
            replace(path, &bytes, &encoded)?;
        } else {
            replace(path, &bytes, output.as_bytes())?;
        }
        Ok(None)
    } else if args.quiet && args.check {
        Ok(Some(String::new()))
    } else if args.diff {
        let name = path.display().to_string();
        Ok(Some(
            TextDiff::from_lines(input.as_ref(), output)
                .unified_diff()
                .header(&name, &name)
                .to_string(),
        ))
    } else {
        Ok(Some(format!("{}\n", path.display())))
    }
}

fn run(mut args: Cli) -> Result<u8> {
    let start = std::time::Instant::now();
    if let Some(cmd) = args.command.take() {
        ensure!(
            args.paths.is_empty()
                && args.stdin_filepath.is_none()
                && !args.write
                && !args.check
                && !args.diff,
            "choose one command or mode"
        );
        match cmd {
            Command::Format { paths, check, diff } => {
                args.paths = paths;
                args.write = !check && !diff;
                args.check = check;
                args.diff = diff;
            }
            Command::Check { paths } => {
                args.check = true;
                args.paths = paths;
            }
            Command::Diff { paths } => {
                args.diff = true;
                args.paths = paths;
            }
            Command::ListFiles { paths } => {
                let mut out = io::stdout().lock();
                for file in files(&paths, args.verbose)? {
                    writeln!(out, "{}", file.display())?;
                }
                return Ok(0);
            }
            Command::PrintConfig { path } => {
                println!("{}", razorforge::print_config(&path, args.width)?);
                return Ok(0);
            }
            Command::Init { preset } => {
                let mut file =
                    fs::File::create_new(".editorconfig").context("cannot create .editorconfig")?;
                file.write_all(match preset {
                    Preset::Razorforge => include_bytes!("../editorconfig.example"),
                    Preset::Google => include_bytes!("../presets/google.editorconfig"),
                    Preset::Microsoft => include_bytes!("../presets/microsoft.editorconfig"),
                    Preset::Openai => include_bytes!("../presets/openai.editorconfig"),
                    Preset::Anthropic => include_bytes!("../presets/anthropic.editorconfig"),
                    Preset::AwsLambda => include_bytes!("../presets/aws-lambda.editorconfig"),
                    Preset::UnityGraphics => {
                        include_bytes!("../presets/unity-graphics.editorconfig")
                    }
                    Preset::JetbrainsFsharp => {
                        include_bytes!("../presets/jetbrains-fsharp.editorconfig")
                    }
                    Preset::Maui => include_bytes!("../presets/maui.editorconfig"),
                })?;
                return Ok(0);
            }
            Command::Completions { shell } => {
                clap_complete::generate(
                    shell,
                    &mut Cli::command(),
                    "razorforge",
                    &mut io::stdout(),
                );
                return Ok(0);
            }
            Command::Version => {
                println!("razorforge {}", env!("CARGO_PKG_VERSION"));
                return Ok(0);
            }
        }
    }
    ensure!(
        !args.quiet || args.check,
        "--quiet requires check or --check"
    );
    if let Some(jobs) = args.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(jobs.get())
            .build_global()?;
    }

    let print_source = !args.write && !args.check && !args.diff;
    if print_source
        && args.stdin_filepath.is_none()
        && (args.paths.len() != 1 || args.paths[0].is_dir())
    {
        bail!("choose --check, --diff or --write for multiple files or directories");
    }
    let paths = match &args.stdin_filepath {
        Some(p) => vec![p.clone()],
        None => files(&args.paths, args.verbose)?,
    };
    if print_source && paths.is_empty() {
        // An explicitly ignored file still needs to round-trip through stdout.
        io::stdout().write_all(razorforge::decode(&fs::read(&args.paths[0])?)?.as_bytes())?;
        return Ok(0);
    }
    let format_one =
        |path: &PathBuf| process(path, &args).with_context(|| path.display().to_string());
    let results: Vec<_> = if paths.len() < 4 {
        paths.iter().map(format_one).collect()
    } else {
        paths.par_iter().map(format_one).collect()
    };
    let mut status = 0;
    let mut stdout = io::stdout().lock();
    for result in results {
        match result {
            Err(e) => {
                eprintln!("razorforge: {e:#}");
                status = 2;
            }
            Ok(Some(s)) => {
                stdout.write_all(s.as_bytes())?;
                if args.check || args.diff {
                    status = status.max(1);
                }
            }
            Ok(None) => (),
        }
    }
    if args.verbose {
        eprintln!("{} files in {:.2?}", paths.len(), start.elapsed());
    }
    Ok(status)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(status) => ExitCode::from(status),
        Err(e) => {
            eprintln!("razorforge: {e:#}");
            ExitCode::from(2)
        }
    }
}
