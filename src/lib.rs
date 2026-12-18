mod config;
mod csharp;
mod inline_ignore;
mod razor;
mod template;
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

// Disk formatting preserves the original UTF-16 byte order. Editor buffers use UTF-8.
pub fn decode(bytes: &[u8]) -> Result<std::borrow::Cow<'_, str>> {
    if !matches!(bytes, [0xff, 0xfe, ..] | [0xfe, 0xff, ..]) {
        return Ok(std::str::from_utf8(bytes)?.into());
    }
    if !bytes.len().is_multiple_of(2) {
        bail!("truncated UTF-16 code unit");
    }
    let decode = if bytes[0] == 0xff {
        u16::from_le_bytes
    } else {
        u16::from_be_bytes
    };
    let units = bytes[2..].as_chunks::<2>().0.iter().copied().map(decode);
    Ok(char::decode_utf16(units)
        .collect::<Result<String, _>>()?
        .into())
}

pub fn print_config(path: &Path, width: Option<usize>) -> Result<String> {
    let Some(lang) = language(&extension(path)) else {
        bail!("unsupported filename: {}", path.display())
    };
    let bytes = match std::fs::read(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.into()),
    };
    Ok(serde_json::to_string_pretty(&config::Settings::load(
        path,
        lang,
        &decode(&bytes)?,
        width,
    )?)?)
}

/// Files with a supported suffix that contain another data format.
pub fn preserved_reason(path: &Path, source: &str) -> Option<&'static str> {
    let source = source.trim_start_matches('\u{feff}').trim();
    let name = path.file_name()?.to_str()?;
    if name.ends_with(".Encoded.html") && source.contains("HtmlEncode[[") && source.contains("]]") {
        return Some("encoded HTML test snapshot");
    }
    if path.extension()?.eq_ignore_ascii_case("config") {
        if source.is_empty() {
            return Some("empty configuration");
        }
        if source.lines().filter(|l| !l.trim().is_empty()).all(|line| {
            let mut fields = line.split_whitespace();
            fields
                .next()
                .and_then(|s| s.strip_prefix('-'))
                .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_alphabetic()))
                && fields.next().is_some()
        }) {
            return Some("command arguments in a non-XML configuration");
        }
    }
    None
}

pub fn format(path: &Path, source: &str, width: Option<usize>) -> Result<String> {
    let ext = extension(path);
    let Some(lang) = language(&ext) else {
        bail!("unsupported file extension .{ext}")
    };
    if source.contains('\0')
        && !(lang == Language::CSharp && !source.replace("'\0'", "").contains('\0'))
    {
        bail!("expected UTF-8 text without NUL bytes")
    }
    if preserved_reason(path, source).is_some() {
        return Ok(source.to_owned());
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
    let rendered = match lang {
        Language::Web
            if matches!(ext.as_str(), "json" | "jsonc")
                && template::applies(path, text, false)? =>
        {
            Ok(template::format(text, opts, false)?)
        }
        Language::CSharp => csharp::format(text, opts),
        Language::Razor => razor::format(text, opts),
        Language::Yaml => yaml::format(text, opts),
        Language::Xml => xml::format(text, opts),
        Language::Web => {
            let syntax = match ext.as_str() {
                "slnf" | "webmanifest" => "json",
                "json" => "jsonc",
                _ => &ext,
            };
            web::document(text, opts, syntax)
        }
    };
    let mut result = match rendered {
        Ok(text) => text,
        Err(_) if lang == Language::Razor && template::applies(path, text, true)? => {
            template::format(text, opts, true)?
        }
        Err(e) => bail!("{e}"),
    };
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
