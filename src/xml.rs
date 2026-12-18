use crate::Options;
use crate::inline_ignore::{InlineIgnore, directive};
use roxmltree::{Document, Node};
use std::fmt::Write;

pub fn format(src: &str, opts: &Options) -> Result<String, String> {
    let doc = Document::parse(src).map_err(|e| e.to_string())?;
    let mut out = String::with_capacity(src.len());
    if src
        .strip_prefix("<?xml")
        .is_some_and(|s| s.starts_with(char::is_whitespace))
        && let Some((decl, _)) = src.split_once("?>")
    {
        writeln!(out, "{decl}?>").unwrap();
    }
    children(src, doc.root(), opts, 0, &mut out)?;
    Document::parse(&out).map_err(|e| format!("invalid XML output: {e}"))?;
    Ok(out)
}

fn children(
    src: &str,
    parent: Node,
    opts: &Options,
    depth: usize,
    out: &mut String,
) -> Result<(), String> {
    let marker = |node: Node| {
        if node.is_comment() {
            directive(node.text()?)
        } else {
            None
        }
    };
    let mut ignore = InlineIgnore::default();
    let mut nodes = parent.children().filter(|n| !n.is_text());
    while let Some(node) = nodes.next() {
        if let Some(last) = ignore.end(node, &mut nodes, marker, || node.is_element())? {
            out.push_str(&opts.indent.repeat(depth));
            out.push_str(&src[node.range().start..last.range().end]);
        } else {
            render(src, node, opts, depth, out)?;
        }
        out.push('\n');
    }
    Ok(())
}

fn render(
    src: &str,
    node: Node,
    opts: &Options,
    depth: usize,
    out: &mut String,
) -> Result<(), String> {
    if depth > 256 {
        return Err("XML depth exceeds 256".into());
    }
    let raw = &src[node.range()];
    let indent = opts.indent.repeat(depth);
    out.push_str(&indent);
    if !node.is_element()
        || node.attribute(("http://www.w3.org/XML/1998/namespace", "space")) == Some("preserve")
    {
        out.push_str(raw);
        return Ok(());
    }
    // Scan the validated tag verbatim so namespace declarations and entity spellings survive.
    let mut rest = &raw[raw
        .find([' ', '\n', '\t', '/', '>'])
        .ok_or("missing XML tag boundary")?..];
    let name = &raw[..raw.len() - rest.len()];
    let mut attrs = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.starts_with(['/', '>']) {
            break;
        }
        let start = rest.find(['\'', '"']).ok_or("missing attribute quote")?;
        let quote = rest.as_bytes()[start] as char;
        let end = start
            + 2
            + rest[start + 1..]
                .find(quote)
                .ok_or("unterminated attribute")?;
        attrs.push(&rest[..end]);
        rest = &rest[end..];
    }
    let empty = rest.starts_with('/');
    let end = if empty { " />" } else { ">" };
    let width = depth * opts.tab_width
        + name.len()
        + end.len()
        + attrs.iter().map(|a| a.len() + 1).sum::<usize>();
    let wrap = opts.wrap_attributes && width > opts.width;
    out.push_str(name);
    for a in attrs {
        if wrap {
            out.push('\n');
            out.push_str(&indent);
            out.push_str(&opts.indent);
        } else {
            out.push(' ');
        }
        out.push_str(a);
    }
    out.push_str(end);
    if empty {
        return Ok(());
    }
    let body = &rest[1..];
    // Mixed content, leaf values, CDATA and explicit character references are data.
    if !node.children().any(|c| !c.is_text())
        || node.children().any(|c| {
            c.is_text()
                && (!src[c.range()].bytes().all(|b| b.is_ascii_whitespace())
                    || c.text().is_some_and(|s| !s.trim().is_empty()))
        })
        || body.contains("<![CDATA[")
    {
        out.push_str(body);
        return Ok(());
    }
    out.push('\n');
    children(src, node, opts, depth + 1, out)?;
    out.push_str(&indent);
    out.push_str(&body[body.rfind("</").ok_or("missing end tag")?..]);
    Ok(())
}
