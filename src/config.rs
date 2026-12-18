use crate::{Language, Options};
use anyhow::{Result, anyhow, bail};
use std::path::Path;

#[derive(serde::Serialize)]
pub struct Settings {
    pub options: Options,
    pub eol: &'static str,
    pub bom: bool,
    pub final_newline: bool,
}

impl Settings {
    pub fn load(path: &Path, lang: Language, source: &str, width: Option<usize>) -> Result<Self> {
        let mut props = ec4rs::properties_of(std::path::absolute(path)?)?;
        props.use_fallbacks();
        for (_, value) in props.iter_mut() {
            if value.into_str().bytes().any(|b| b.is_ascii_uppercase()) {
                *value = value.to_lowercase();
            }
        }
        let get = |key: &str| props.get_raw_for_key(key).filter_unset().into_option();
        let flag = |key: &str, default: bool| match get(key) {
            Some("true") => true,
            Some("false") => false,
            _ => default,
        };
        let size = |name: &str, default: usize| -> Result<usize> {
            match get(name) {
                None | Some("tab") => Ok(default),
                Some(value) => value
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=16).contains(n))
                    .ok_or_else(|| anyhow!("expected {name} between 1 and 16")),
            }
        };
        let default_size = if matches!(lang, Language::Razor | Language::CSharp) {
            4
        } else {
            2
        };
        let tabs = lang != Language::Yaml && get("indent_style") == Some("tab");
        let size = if tabs {
            size("tab_width", default_size)?
        } else {
            size("indent_size", default_size)?
        };
        let width = match (width, get("max_line_length")) {
            (Some(w), _) => w,
            (None, Some("off")) => 1_000_000,
            (None, Some(v)) => v.parse()?,
            _ => 100,
        };
        if !(10..=1_000_000).contains(&width) {
            bail!("width must be between 10 and 1000000")
        }
        let options = Options {
            width,
            indent: if tabs { "\t".into() } else { " ".repeat(size) },
            tab_width: size,
            brace_new_line: get("csharp_new_line_before_open_brace") != Some("none"),
            space_after_comma: flag("csharp_space_after_comma", true),
            space_after_keywords: flag(
                "csharp_space_after_keywords_in_control_flow_statements",
                true,
            ),
            space_around_binary: get("csharp_space_around_binary_operators") != Some("none"),
            space_in_parens: get("csharp_space_between_parentheses") == Some("all"),
            newline_before_else: flag("csharp_new_line_before_else", true),
            newline_before_catch: flag("csharp_new_line_before_catch", true),
            newline_before_finally: flag("csharp_new_line_before_finally", true),
            space_before_comma: flag("csharp_space_before_comma", false),
            space_after_cast: flag("csharp_space_after_cast", false),
            space_before_call: flag(
                "csharp_space_between_method_call_name_and_opening_parenthesis",
                false,
            ),
            space_before_declaration: flag(
                "csharp_space_between_method_declaration_name_and_open_parenthesis",
                false,
            ),
            space_inside_call: flag(
                "csharp_space_between_method_call_parameter_list_parentheses",
                false,
            ),
            space_inside_declaration: flag(
                "csharp_space_between_method_declaration_parameter_list_parentheses",
                false,
            ),
            space_inside_brackets: flag("csharp_space_between_square_brackets", false),
            wrap_attributes: flag("razorforge_wrap_attributes", true),
            sort_named_imports_exports: flag("razorforge_sort_named_imports_exports", false),
        };
        let eol = match get("end_of_line") {
            Some("crlf") => "\r\n",
            Some("cr") => "\r",
            Some("lf") => "\n",
            _ if lang != Language::Web && source.contains("\r\n") => "\r\n",
            _ => "\n",
        };
        let bom = match get("charset") {
            Some("utf-8-bom") => true,
            Some("utf-8") => false,
            _ => source.starts_with('\u{feff}'),
        };
        Ok(Self {
            options,
            eol,
            bom,
            final_newline: flag("insert_final_newline", true),
        })
    }
}
