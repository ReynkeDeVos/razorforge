use crate::Options;
use saphyr_parser::{Event, Parser, ScalarStyle};

pub fn format(text: &str, opts: &Options) -> Result<String, String> {
    let mut config = pretty_yaml::config::FormatOptions::default();
    config.layout.print_width = opts.width;
    config.layout.indent_width = opts.tab_width;
    config.language.trim_trailing_whitespaces = false;
    pretty_yaml::format_text(text, &config)
        .map_err(|e| format!("YAML at byte {}: {}", e.offset(), e.message()))
}

// Compare decoded scalars and structure, including tags, aliases and script whitespace.
pub fn verify(input: &str, output: &str) -> anyhow::Result<bool> {
    fn events(text: &str) -> impl Iterator<Item = Result<Event<'_>, saphyr_parser::ScanError>> {
        Parser::new_from_str(text).map(|event| {
            let (mut value, _) = event?;
            if let Event::Scalar(_, style @ ScalarStyle::SingleQuoted, _, _) = &mut value {
                *style = ScalarStyle::DoubleQuoted;
            }
            Ok(value)
        })
    }
    let mut last_block = false;
    let mut after = events(output);
    for before in events(input) {
        let before = before?;
        if let Event::Scalar(_, style, _, _) = &before {
            last_block = matches!(style, ScalarStyle::Literal | ScalarStyle::Folded);
        }
        anyhow::ensure!(
            Some(before) == after.next().transpose()?,
            "refusing to change YAML structure or values"
        );
    }
    anyhow::ensure!(after.next().is_none(), "unexpected extra YAML content");
    Ok(last_block)
}
