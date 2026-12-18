mod config;
mod csharp;
mod razor;
mod web;
mod xml;
mod yaml;

use anyhow::{Result, bail};
use std::path::Path;

#[derive(Clone, Debug, serde::Serialize)]
pub struct Options {
    pub width: usize,
    pub indent: String,
    pub tab_width: usize,
    pub brace_new_line: bool,
    pub space_after_comma: bool,
    pub space_after_keywords: bool,
    pub space_around_binary: bool,
    pub space_in_parens: bool,
    pub newline_before_else: bool,
    pub space_before_comma: bool,
    pub space_after_cast: bool,
    pub space_before_call: bool,
    pub space_before_declaration: bool,
    pub space_inside_call: bool,
    pub space_inside_declaration: bool,
    pub space_inside_brackets: bool,
    pub newline_before_catch: bool,
    pub newline_before_finally: bool,
    pub wrap_attributes: bool,
    pub sort_named_imports_exports: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            width: 100,
            indent: "    ".into(),
            tab_width: 4,
            brace_new_line: true,
            space_after_comma: true,
            space_after_keywords: true,
            space_around_binary: true,
            space_in_parens: false,
            newline_before_else: true,
            space_before_comma: false,
            space_after_cast: false,
            space_before_call: false,
            space_before_declaration: false,
            space_inside_call: false,
            space_inside_declaration: false,
            space_inside_brackets: false,
            newline_before_catch: true,
            newline_before_finally: true,
            wrap_attributes: true,
            sort_named_imports_exports: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Language {
    CSharp,
    Razor,
    Xml,
    Yaml,
    Web,
}
fn language(ext: &str) -> Option<Language> {
    Some(match ext {
        "yaml" | "yml" => Language::Yaml,
        "cs" | "csx" => Language::CSharp,
        "razor" | "cshtml" => Language::Razor,
        "csproj" | "slnx" | "proj" | "props" | "targets" | "xml" | "resx" | "config"
        | "ruleset" | "dcproj" | "nuspec" | "runsettings" | "pubxml" => Language::Xml,
        "js" | "mjs" | "cjs" | "ts" | "mts" | "cts" | "slnf" | "webmanifest" | "css" | "scss"
        | "html" | "htm" | "json" | "jsonc" => Language::Web,
        _ => return None,
    })
}
fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}
pub fn supported(path: &Path) -> bool {
    language(&extension(path)).is_some()
}

pub fn print_config(path: &Path, width: Option<usize>) -> Result<String> {
    let Some(lang) = language(&extension(path)) else {
        bail!("unsupported filename: {}", path.display())
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    Ok(serde_json::to_string_pretty(&config::Settings::load(
        path, lang, &text, width,
    )?)?)
}

pub fn format(path: &Path, source: &str, width: Option<usize>) -> Result<String> {
    let ext = extension(path);
    let Some(lang) = language(&ext) else {
        bail!("unsupported file extension .{ext}")
    };
    if source.contains('\0') {
        bail!("expected UTF-8 text without NUL bytes")
    }
    let cfg = config::Settings::load(path, lang, source, width)?;
    let opts = &cfg.options;
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    let normalized;
    let text = if text.contains('\r') {
        normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        &normalized
    } else {
        text
    };
    let mut result = match lang {
        Language::CSharp => csharp::format(text, opts),
        Language::Razor => razor::format(text, opts),
        Language::Yaml => yaml::format(text, opts),
        Language::Xml => xml::format(text, opts),
        Language::Web => {
            let config_json = ext == "json"
                && path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.starts_with("appsettings.")
                        || matches!(
                            n,
                            "tsconfig.json"
                                | "jsconfig.json"
                                | "launchSettings.json"
                                | "global.json"
                        )
                });
            let syntax = match ext.as_str() {
                "slnf" | "webmanifest" => "json",
                _ if config_json => "jsonc",
                _ => &ext,
            };
            web::document(text, opts, syntax)
        }
    }
    .map_err(anyhow::Error::msg)?;
    // A final YAML block scalar can include every trailing line break in its value.
    let preserve_ending = if lang == Language::Yaml {
        result.truncate(result.trim_end_matches('\n').len());
        result.push_str(&text[text.trim_end_matches('\n').len()..]);
        yaml::verify(text, &result)?
    } else {
        false
    };
    if !preserve_ending {
        result.truncate(result.trim_end_matches('\n').len());
        if cfg.final_newline && !result.is_empty() {
            result.push('\n');
        }
    }
    if cfg.eol != "\n" {
        result = result.replace('\n', cfg.eol);
    }
    if cfg.bom {
        result.insert(0, '\u{feff}');
    }
    Ok(result)
}
