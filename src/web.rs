use crate::Options;
use dprint_plugin_json as json;
use dprint_plugin_typescript as ts;
use std::path::Path;

thread_local! {
    static TS_MEMORY: ts::FormatMemory = ts::FormatMemory::new();
    static JSON_MEMORY: json::FormatMemory = json::FormatMemory::new();
}

pub fn document(src: &str, opts: &Options, ext: &str) -> Result<String, String> {
    let tabs = opts.indent == "\t";
    let size = if tabs {
        opts.tab_width
    } else {
        opts.indent.len()
    };
    let path = format!("file.{ext}");
    let path = Path::new(&path);
    match ext {
        "css" | "scss" => {
            let mut cfg = malva::config::FormatOptions::default();
            cfg.layout.indent_width = size;
            cfg.layout.use_tabs = tabs;
            cfg.layout.print_width = opts.width;
            let syntax = if ext == "css" {
                malva::Syntax::Css
            } else {
                malva::Syntax::Scss
            };
            malva::format_text(src, syntax, &cfg).map_err(|e| e.to_string())
        }
        "html" | "htm" => {
            let mut cfg = markup_fmt::config::FormatOptions::default();
            cfg.language.script_indent = true;
            cfg.language.style_indent = true;
            cfg.layout.indent_width = size;
            cfg.layout.use_tabs = tabs;
            cfg.layout.print_width = opts.width;
            markup_fmt::format_text(src, markup_fmt::Language::Html, &cfg, |text, hint| {
                if hint.attr || !matches!(hint.ext, "js" | "ts" | "css" | "scss" | "json") {
                    return Ok(text.into());
                }
                let embedded = Options {
                    width: hint.print_width.max(20),
                    ..opts.clone()
                };
                document(text, &embedded, hint.ext)
                    .map(Into::into)
                    .map_err(anyhow::Error::msg)
            })
            .map_err(|e| e.to_string())
        }
        "json" | "jsonc" => {
            if ext == "json" {
                serde_json::from_str::<serde::de::IgnoredAny>(src).map_err(|e| e.to_string())?;
            }
            let cfg = json::configuration::ConfigurationBuilder::new()
                .line_width(opts.width as u32)
                .use_tabs(tabs)
                .indent_width(size as u8)
                .build();
            JSON_MEMORY
                .with(|mem| json::format_text(path, src, &cfg, mem))
                .map(|s| s.unwrap_or_else(|| src.to_owned()))
                .map_err(|e| e.to_string())
        }
        _ => {
            use ts::configuration::*;
            let names = if opts.sort_named_imports_exports {
                SortOrder::CaseInsensitive
            } else {
                SortOrder::Maintain
            };
            let cfg = ConfigurationBuilder::new()
                .line_width(opts.width as u32)
                .use_tabs(tabs)
                .indent_width(size as u8)
                .semicolons(Semicolons::Always)
                .use_braces(UseBraces::Maintain)
                .quote_style(QuoteStyle::PreferDouble)
                .arrow_function_use_parentheses(UseParentheses::Force)
                .trailing_commas(TrailingCommas::OnlyMultiLine)
                .module_sort_import_declarations(SortOrder::Maintain)
                .module_sort_export_declarations(SortOrder::Maintain)
                .import_declaration_sort_named_imports(names)
                .export_declaration_sort_named_exports(names)
                .build();
            TS_MEMORY.with(|memory| {
                // A wrapped child can force a parent expression to break on the next pass.
                let mut current = std::borrow::Cow::Borrowed(src);
                for _ in 0..5 {
                    let next = ts::format_text(ts::FormatTextOptions {
                        path,
                        extension: None,
                        text: &current,
                        config: &cfg,
                        external_formatter: None,
                        memory,
                    })
                    .map_err(|e| e.to_string())?;
                    let Some(next) = next else {
                        return Ok(current.into_owned());
                    };
                    current = std::borrow::Cow::Owned(next);
                }
                Err("JavaScript/TypeScript formatting did not stabilize".into())
            })
        }
    }
}

pub fn format(src: &str, opts: &Options, depth: usize, css: bool) -> Result<String, String> {
    let prefix = opts.indent.repeat(depth);
    let embedded = Options {
        width: opts.width.saturating_sub(depth * opts.tab_width).max(20),
        ..opts.clone()
    };
    // Reindenting a multiline template or escaped newline would change its value.
    if src.contains('`') || src.contains("\\\n") {
        return Err("cannot reindent a literal spanning lines".into());
    }
    // Remove the host indentation before formatting multiline comments.
    let body = src
        .lines()
        .map(|line| line.strip_prefix(&prefix).unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let formatted = document(body.trim(), &embedded, if css { "css" } else { "js" })?;
    Ok(formatted
        .lines()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{prefix}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n"))
}
