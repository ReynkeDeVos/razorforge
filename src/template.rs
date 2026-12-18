// .NET templates can put alternate closing braces or opening tags in different
// branches. Never feed their concatenation to a language formatter.
use crate::{Options, razor, web};
use anyhow::{Result, bail, ensure};
use std::path::Path;

pub fn applies(path: &Path, src: &str, razor: bool) -> Result<bool> {
    let marker = if razor { "@*#if (" } else { "//#if (" };
    Ok(src.contains(marker)
        && std::path::absolute(path)?
            .ancestors()
            .skip(1)
            .any(|dir| dir.join(".template.config/template.json").is_file()))
}

pub fn format(src: &str, opts: &Options, is_razor: bool) -> Result<String> {
    let lines: Vec<_> = src.lines().collect();
    // Each bit represents one assignment of the condition strings. Repeated
    // conditions share a bit pattern so a closing comma follows its sibling.
    let mut active = u64::MAX;
    let mut stack = Vec::new();
    let mut symbols = Vec::new();
    let mut masks = Vec::new();
    let mut escaped = false;
    for line in &lines {
        let s = line.trim();
        // Double-escaped comment blocks are payload for a later expansion
        // pass, including prose and escaped URLs. Keep their bytes intact.
        if !is_razor && s.starts_with("////#if (") {
            ensure!(!escaped, "nested escaped template block");
            escaped = true;
        }
        if escaped {
            masks.push(0);
            escaped = s != "////#endif";
            continue;
        }
        let directive = if is_razor {
            s.strip_prefix("@*#")
                .or_else(|| s.strip_prefix("##").map(|d| d.trim_end_matches("*@")))
        } else {
            s.strip_prefix("//#")
        };
        match directive {
            Some(d) if d.starts_with("if (") && d.ends_with(')') => {
                let key = &d[4..d.len() - 1];
                ensure!(!key.is_empty(), "empty template condition");
                let bit = symbols
                    .iter()
                    .position(|k| *k == key)
                    .unwrap_or(symbols.len());
                ensure!(bit < 6, "more than 64 template combinations");
                if bit == symbols.len() {
                    symbols.push(key);
                }
                let selected = (0..64)
                    .filter(|i| i & (1 << bit) != 0)
                    .fold(0u64, |mask, i| mask | (1u64 << i));
                stack.push((active, false));
                active &= selected;
            }
            Some("else") => {
                let Some((parent, seen)) = stack.last_mut() else {
                    bail!("unexpected template else")
                };
                ensure!(!*seen, "duplicate template else");
                *seen = true;
                active ^= *parent;
            }
            Some("endif") => {
                let Some((parent, _)) = stack.pop() else {
                    bail!("unexpected template endif")
                };
                active = parent;
            }
            Some(_) => bail!("unsupported template directive: {s}"),
            None => {
                masks.push(active);
                continue;
            }
        }
        masks.push(0);
    }
    // A final Razor conditional can run to EOF in dotnet-new templates.
    ensure!(
        !escaped && (stack.is_empty() || is_razor && stack.len() == 1),
        "unclosed template conditional"
    );
    let mut edits = vec![None; lines.len()];
    for variant in 0..(1 << symbols.len()) {
        let mut input = String::new();
        let mut indices = Vec::new();
        for (i, &mask) in masks.iter().enumerate() {
            if mask & (1u64 << variant) != 0 {
                input.push_str(lines[i]);
                input.push('\n');
                if !lines[i].trim().is_empty() {
                    indices.push(i);
                }
            }
        }
        let formatted = if is_razor {
            razor::format(&input, opts)
        } else {
            web::document(&input, opts, "jsonc")
        }
        .map_err(anyhow::Error::msg)?;
        // Match whole lines by non-layout bytes. A formatter can wrap one
        // line into several, but may never move text across a directive.
        let mut output = formatted.lines().filter(|s| !s.trim().is_empty());
        for i in indices {
            let Some(first) = output.next() else {
                bail!("template line boundary lost")
            };
            let mut candidate = first.to_owned();
            let width = |s: &str| s.bytes().filter(|b| !b.is_ascii_whitespace()).count();
            let mut size = width(first);
            let target = width(lines[i]);
            while size < target {
                let Some(next) = output.next() else {
                    bail!("template line boundary lost")
                };
                candidate.push('\n');
                candidate.push_str(next);
                size += width(next);
            }
            ensure!(
                lines[i]
                    .split_ascii_whitespace()
                    .flat_map(str::bytes)
                    .eq(candidate.split_ascii_whitespace().flat_map(str::bytes)),
                "ambiguous template line"
            );
            match &edits[i] {
                None => edits[i] = Some(candidate),
                Some(prev) if prev != &candidate => edits[i] = Some(lines[i].to_owned()),
                _ => {}
            }
        }
        ensure!(output.next().is_none(), "extra template output");
    }
    Ok(lines
        .iter()
        .zip(&edits)
        .map(|(line, edit)| edit.as_deref().unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n"))
}
