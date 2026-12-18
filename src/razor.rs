use crate::inline_ignore::{Directive, InlineIgnore, directive};
use crate::{Options, csharp, web};
use std::ops::Range;
use tree_sitter::{Node, Parser};

pub fn format(src: &str, opts: &Options) -> Result<String, String> {
    if !src.contains(['<', '@']) {
        return Ok(src.to_owned());
    }
    match render(src, opts, false) {
        Ok(s) => Ok(s),
        Err(original) => {
            let output = render(src, opts, true)?;
            if !src
                .split_ascii_whitespace()
                .flat_map(str::bytes)
                .eq(output.split_ascii_whitespace().flat_map(str::bytes))
            {
                return Err(original);
            }
            Ok(output)
        }
    }
}

// For syntax the mixed grammar cannot represent, parse a byte-aligned view.
// All printing still slices the original source, including protected comments.
fn view(src: &str) -> Vec<u8> {
    let mut bytes = src.as_bytes().to_vec();
    let mut start = 0;
    for line in src.split_inclusive('\n') {
        let end = start + line.len();
        let text = line.trim();
        let name = text.split_whitespace().next().unwrap_or("");
        if (text.starts_with('[') && text.ends_with(']') && text.contains(": "))
            || matches!(
                name,
                "@using"
                    | "@inherits"
                    | "@inject"
                    | "@model"
                    | "@page"
                    | "@addTagHelper"
                    | "@removeTagHelper"
                    | "@tagHelperPrefix"
                    | "@typeparam"
            ) && !text.starts_with("@using (")
                && text.len() > name.len()
        {
            protect(
                &mut bytes
                    [start + line.len() - line.trim_start().len()..start + line.trim_end().len()],
            );
        }
        start = end;
    }
    let mut i = 0;
    while i < bytes.len() {
        let rest = &bytes[i..];
        if rest.starts_with(b"<tbody>")
            && !src.contains("</tbody>")
            && rest.windows(8).any(|s| s == b"</table>")
        {
            protect(&mut bytes[i..i + 7]);
            i += 7;
            continue;
        }
        if rest.starts_with(b"\"//") {
            bytes[i + 1..i + 3].fill(b'x');
            i += 3;
            continue;
        }
        if (rest.starts_with(b"<script") || rest.starts_with(b"<style"))
            && let Some(len) = rest.windows(2).position(|w| w == b"</")
        {
            let tag = if rest.starts_with(b"<script") {
                b"</script>".as_slice()
            } else {
                b"</style>".as_slice()
            };
            if rest[len..].starts_with(tag) {
                i += len + tag.len();
                protect(&mut bytes[i - len - tag.len()..i]);
                continue;
            }
        }
        if (rest.starts_with(b"<!DOCTYPE ") || rest.starts_with(b"<!doctype "))
            && let Some(len) = rest.iter().position(|&b| b == b'>')
        {
            protect(&mut bytes[i..=i + len]);
            i += len + 1;
            continue;
        }
        if rest.starts_with(b"<") {
            let from = i + 1 + usize::from(rest.starts_with(b"</"));
            let count = bytes[from..]
                .iter()
                .take_while(|&&b| b.is_ascii_alphanumeric() || b == b'_' || b >= 128)
                .count();
            for c in &mut bytes[from..from + count] {
                if *c == b'_' || *c >= 128 {
                    *c = b'x';
                }
            }
        }
        let rest = &bytes[i..];
        if rest.starts_with(b"@*")
            && let Some(n) = rest[2..].windows(2).position(|w| w == b"*@")
        {
            i += n + 4;
            continue;
        }
        if rest.starts_with(b"@section ")
            && let Some(n) = rest.iter().position(|&b| b == b'{')
            && let Some(end) = balanced(&bytes, i + n, b'}')
            && !bytes[i + n..end].contains(&b'<')
        {
            protect(&mut bytes[i..end]);
            i = end;
            continue;
        }
        if rest.starts_with(b"@code<") {
            bytes[i] = b'x';
            continue;
        }
        if (rest.starts_with(b"@code") && !rest.get(5).is_some_and(u8::is_ascii_alphabetic))
            || (rest.starts_with(b"@functions")
                && !rest.get(10).is_some_and(u8::is_ascii_alphabetic))
            || rest.starts_with(b"@{")
        {
            let n = 1 + rest[1..]
                .iter()
                .take_while(|c| c.is_ascii_alphabetic())
                .count();
            let open = i
                + n
                + rest[n..]
                    .iter()
                    .take_while(|c| c.is_ascii_whitespace())
                    .count();
            if bytes.get(open) == Some(&b'{')
                && let Some(end) = balanced(&bytes, open, b'}')
            {
                let body = &src[open + 1..end - 1];
                if body.contains('#')
                    || body.contains("@<")
                    || body.contains("</")
                    || body.contains("/>")
                    || body.contains(" union ")
                    || body.contains("@await ")
                    || csharp::block(body, &Options::default(), 1, n > 1).is_ok()
                {
                    protect(&mut bytes[i..end]);
                    i = end;
                    continue;
                }
            }
        }
        if rest.starts_with(b"@") {
            let name_len = 1 + rest[1..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || b"_.:-".contains(c))
                .count();
            if name_len > 1
                && rest[name_len..].starts_with(b"=")
                && i > 0
                && bytes[i - 1].is_ascii_whitespace()
            {
                bytes[i] = b'x';
                i += name_len;
                continue;
            }
            if name_len > 1
                && rest[name_len..].starts_with(b"[\"")
                && let Some(end) = balanced(&bytes, i + name_len, b']')
            {
                bytes[i + name_len + 1..end - 1].fill(b'x');
                i = end;
                continue;
            }
            let n = 1 + rest[1..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
                .count();
            if n > 1 && rest[n..].starts_with(b"!(") {
                bytes[i + n] = b'x';
                i += n;
                continue;
            }
            if n > 1
                && rest[n..].starts_with(b"='")
                && let Some(len) = rest[n + 2..].iter().position(|&c| c == b'\'')
            {
                bytes[i] = b'x';
                i += n + len + 3;
                continue;
            }
        }
        let rest = &bytes[i..];
        if rest.starts_with(b"@(")
            && let Some(end) = balanced(&bytes, i + 1, b')')
        {
            bytes[i + 2..end - 1].fill(b'x');
            i = end;
            continue;
        }
        if rest.starts_with(b"=@(")
            && let Some(end) = balanced(&bytes, i + 2, b')')
        {
            bytes[i + 1..end].fill(b'x');
            bytes[i + 1] = b'"';
            bytes[end - 1] = b'"';
            i = end;
            continue;
        }
        if bytes[i] == b'=' && i > 0 && bytes[i - 1].is_ascii_alphanumeric() {
            let end = i
                + 1
                + rest[1..]
                    .iter()
                    .take_while(|&&c| c.is_ascii_alphanumeric() || b"@_.".contains(&c))
                    .count();
            if end == i + 2
                && rest[1].is_ascii_digit()
                && bytes
                    .get(end)
                    .is_some_and(|c| c.is_ascii_whitespace() || b"/>".contains(c))
            {
                bytes[i..end].fill(b'x');
                i = end;
                continue;
            }
            if end >= i + 3
                && bytes
                    .get(end)
                    .is_some_and(|c| c.is_ascii_whitespace() || b"/>".contains(c))
            {
                bytes[i + 1..end].fill(b'x');
                bytes[i + 1] = b'"';
                bytes[end - 1] = b'"';
                i = end;
                continue;
            }
        }
        if rest.starts_with(b"@@") {
            bytes[i..i + 2].fill(b'x');
        } else if rest.starts_with(b"@")
            && (rest.starts_with(b"@class")
                || rest.starts_with(b"@readonly")
                || rest.starts_with(b"@operator")
                || rest.starts_with(b"@object")
                || bytes[..i]
                    .iter()
                    .rev()
                    .find(|c| !c.is_ascii_whitespace())
                    .is_some_and(|c| b"(,?=!".contains(c)))
        {
            bytes[i] = b'_';
        }
        i += 1;
    }
    bytes
}

fn protect(s: &mut [u8]) {
    if s.len() >= 4 {
        let n = s.len();
        s.fill(b'x');
        s[..2].copy_from_slice(b"@*");
        s[n - 2..].copy_from_slice(b"*@");
    }
}

fn balanced(bytes: &[u8], start: usize, close: u8) -> Option<usize> {
    let mut depth = 1;
    let mut pos = start + 1;
    while pos < bytes.len() {
        let ch = bytes[pos];
        pos += 1;
        if ch == bytes[start] {
            depth += 1;
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                return Some(pos);
            }
        } else if ch == b'"' || (ch == b'\'' && !bytes[pos - 2].is_ascii_alphanumeric()) {
            while pos < bytes.len() {
                let next = bytes[pos];
                pos += 1;
                if next == b'\\' {
                    pos += 1;
                }
                if next == ch {
                    break;
                }
            }
        } else if ch == b'/' && bytes.get(pos) == Some(&b'/') {
            pos += bytes[pos..].iter().position(|c| *c == b'\n')?;
        } else if ch == b'/' && bytes.get(pos) == Some(&b'*') {
            pos += bytes[pos + 1..].windows(2).position(|w| w == b"*/")? + 3;
        }
    }
    None
}

fn render(src: &str, opts: &Options, recover: bool) -> Result<String, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_razor_modern::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let masked = recover.then(|| view(src));
    let tree = parser
        .parse(masked.as_deref().unwrap_or(src.as_bytes()), None)
        .ok_or("Razor parsing failed")?;
    let root = tree.root_node();
    let f = Formatter {
        src,
        opts,
        level: 0,
        recover,
    };
    let nodes = children(root);
    if nodes
        .iter()
        .any(|&n| n.kind() == "razor_preservewhitespace_directive" && f.raw(n).ends_with("true"))
    {
        return Ok(src.to_owned());
    }
    if root.has_error() {
        check_errors(root, src)?;
    }
    let output = f.content(0..src.len(), &nodes, 0, true)?;
    if output != src {
        let masked = recover.then(|| view(&output));
        let formatted = parser
            .parse(masked.as_deref().unwrap_or(output.as_bytes()), None)
            .ok_or("Razor reparse failed")?;
        if formatted.root_node().has_error() {
            check_errors(formatted.root_node(), &output)
                .map_err(|e| format!("Formatter produced {e}"))?;
        }
    }
    Ok(output)
}

fn check_errors(root: Node, src: &str) -> Result<(), String> {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        // The grammar requires a statement even in a legal empty Razor body.
        if n.is_missing()
            && n.kind() == ";"
            && n.parent().is_some_and(|p| p.kind() == "empty_statement")
        {
            continue;
        }
        // Qualified Blazor component names tokenize as a prefix and a simple name.
        if n.is_error()
            && n.prev_sibling().is_some_and(|prev| prev.kind() == "</")
            && src[n.byte_range()].ends_with('.')
            && src[n.byte_range()]
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_'))
        {
            continue;
        }
        if n.is_error() || n.is_missing() {
            let at = n.start_position();
            return Err(format!(
                "Unsupported or invalid Razor at {}:{}",
                at.row + 1,
                at.column + 1
            ));
        }
        stack.extend(n.children(&mut n.walk()).filter(Node::has_error));
    }
    Ok(())
}

fn children(n: Node) -> Vec<Node> {
    n.children(&mut n.walk()).collect()
}

fn tag_name(tag: &str) -> &str {
    tag.trim_start_matches('<')
        .split([' ', '\n', '\t', '/', '>'])
        .next()
        .unwrap_or_default()
}

fn inline(name: &str) -> bool {
    matches!(
        name,
        "a" | "abbr"
            | "b"
            | "bdi"
            | "bdo"
            | "br"
            | "button"
            | "cite"
            | "code"
            | "data"
            | "del"
            | "dfn"
            | "em"
            | "i"
            | "img"
            | "input"
            | "ins"
            | "kbd"
            | "label"
            | "mark"
            | "output"
            | "q"
            | "s"
            | "samp"
            | "select"
            | "small"
            | "span"
            | "strong"
            | "sub"
            | "sup"
            | "svg"
            | "textarea"
            | "time"
            | "u"
            | "var"
            | "wbr"
    )
}

struct Formatter<'a> {
    src: &'a str,
    opts: &'a Options,
    level: usize,
    recover: bool,
}

impl<'a> Formatter<'a> {
    fn raw(&self, n: Node) -> &'a str {
        &self.src[n.byte_range()]
    }

    fn line(&self, depth: usize) -> String {
        format!("\n{}", self.opts.indent.repeat(depth))
    }

    fn structural(&self, n: Node) -> bool {
        match n.kind() {
            "element" => !inline(tag_name(self.raw(n))),
            "razor_explicit_expression"
            | "razor_implicit_expression"
            | "razor_escape"
            | "razor_comment"
            | "html_comment" => false,
            _ => true,
        }
    }

    // Ordinary HTML text is absent from the syntax tree. Only replace gaps
    // consisting entirely of layout whitespace, never spaces in a text run.
    fn content(
        &self,
        range: Range<usize>,
        nodes: &[Node],
        depth: usize,
        layout: bool,
    ) -> Result<String, String> {
        let mut out = String::new();
        let mut pos = range.start;
        let marker = |i: usize| {
            let n = nodes[i];
            if n.kind() != "razor_comment" {
                return None;
            }
            let text = self.raw(n).strip_prefix("@*")?.strip_suffix("*@")?.trim();
            match text {
                "@formatter:off" => Some(Directive::Start),
                "@formatter:on" => Some(Directive::End),
                _ => directive(text),
            }
        };
        let mut ignore = InlineIgnore::default();
        let mut siblings = 0..nodes.len();
        while let Some(i) = siblings.next() {
            let n = nodes[i];
            let gap = &self.src[pos..n.start_byte()];
            if layout && gap.trim_ascii().is_empty() {
                if i > 0
                    && (gap.contains('\n') || self.structural(nodes[i - 1]) || self.structural(n))
                {
                    if gap.matches('\n').count() > 1 {
                        out.push('\n');
                    }
                    out.push_str(&self.line(depth));
                } else if i > 0 {
                    out.push_str(gap);
                }
            } else {
                out.push_str(gap);
            }
            if let Some(j) = ignore.end(i, &mut siblings, marker, || {
                !matches!(n.kind(), "razor_comment" | "html_comment" | "comment")
            })? {
                // Razor checks matching tags and nesting during rendering.
                for &child in &nodes[i..=j] {
                    self.node(child, depth)?;
                }
                pos = nodes[j].end_byte();
                out.push_str(&self.src[n.start_byte()..pos]);
            } else {
                out.push_str(&self.node(n, depth)?);
                pos = n.end_byte();
            }
        }
        let tail = &self.src[pos..range.end];
        if !layout || !tail.trim_ascii().is_empty() {
            out.push_str(tail);
        }
        Ok(out)
    }

    fn node(&self, n: Node, depth: usize) -> Result<String, String> {
        if self.level >= 128 {
            return Err("Razor nesting exceeds 128 levels".into());
        }
        let child = Formatter {
            level: self.level + 1,
            ..*self
        };
        let raw = self.raw(n);
        match n.kind() {
            "razor_comment" if self.recover && raw.ends_with('}') => {
                if let Some((head, body)) = raw[..raw.len() - 1].split_once('{')
                    && matches!(head.trim(), "@code" | "@functions" | "@")
                    && let Ok(code) = csharp::block(body, self.opts, depth + 1, head.trim() != "@")
                    && !code.is_empty()
                {
                    let sep = if head.trim() == "@" {
                        String::new()
                    } else if self.opts.brace_new_line {
                        self.line(depth)
                    } else {
                        " ".into()
                    };
                    return Ok(format!(
                        "{}{sep}{{\n{code}{}}}",
                        head.trim(),
                        self.line(depth)
                    ));
                }
                Ok(raw.into())
            }
            "element" => child.element(n, depth),
            "block" => child.control(n, depth),
            _ if statement_block(n) => child.control(n, depth),
            "razor_explicit_expression" | "razor_implicit_expression" => Ok(self.expression(n)),
            "razor_if"
            | "razor_else_if"
            | "razor_else"
            | "razor_switch"
            | "razor_for"
            | "razor_foreach"
            | "razor_while"
            | "razor_do_while"
            | "razor_try"
            | "razor_catch"
            | "razor_finally"
            | "razor_section"
            | "razor_block"
            | "razor_compound_using"
            | "razor_lock" => child.control(n, depth),
            kind if kind.ends_with("_directive") => {
                let head = n
                    .child(1)
                    .map_or(raw.len(), |c| c.end_byte() - n.start_byte());
                let (prefix, args) = raw.split_at(head);
                Ok(if args.is_empty() {
                    raw.to_owned()
                } else {
                    format!("{prefix} {}", args.trim_start())
                })
            }
            _ => Ok(raw.into()),
        }
    }

    fn parens(&self, inner: &str) -> String {
        let space = if self.opts.space_in_parens && !inner.is_empty() {
            " "
        } else {
            ""
        };
        format!("({space}{inner}{space})")
    }

    fn expression(&self, n: Node) -> String {
        let src = self.raw(n);
        let Some((before, expr)) = src.split_once('@') else {
            return src.into();
        };
        if !expr.contains(['(', '[']) || expr.contains("//") {
            return src.into();
        }
        let formatted =
            if let Some(inner) = expr.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
                csharp::expression(inner, self.opts).map(|s| self.parens(s.trim()))
            } else {
                csharp::expression(expr, self.opts)
            };
        match formatted {
            Ok(expr) => format!("{before}@{expr}"),
            Err(_) => src.into(),
        }
    }

    fn attribute(&self, n: Node) -> String {
        let raw = self.raw(n);
        if n.kind() == "razor_comment" {
            return raw.into();
        }
        if n.kind() != "razor_html_attribute" {
            return self.expression(n);
        }
        let Some((name, value)) = raw.split_once('=') else {
            return raw.into();
        };
        let value = value.trim();
        let Some(inner) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
            return raw.into();
        };
        let expr = if inner.starts_with('@') || name.trim().ends_with(":format") {
            n.child(2)
                .and_then(|c| c.named_child(0))
                .filter(|&n| self.raw(n) == inner)
                .filter(|n| {
                    n.kind() == "razor_explicit_expression"
                        || n.kind() == "razor_implicit_expression"
                })
                .map(|n| self.expression(n))
        } else {
            csharp::expression(inner, self.opts).ok()
        };
        format!("{}=\"{}\"", name.trim(), expr.as_deref().unwrap_or(inner))
    }

    // Attribute names and text are hidden tokens. Use the grammar's expression
    // boundaries so quotes and spaces in C# never delimit HTML attributes.
    fn opening(
        &self,
        range: Range<usize>,
        nodes: &[Node],
        end: &str,
        depth: usize,
    ) -> (String, bool) {
        let mut chunks = Vec::new();
        let mut word = String::new();
        let mut quote = None;
        let mut pos = range.start;
        let mut atoms = nodes
            .iter()
            .filter(|n| n.kind().starts_with("razor_"))
            .peekable();
        while pos < range.end {
            if let Some(&&n) = atoms.peek()
                && n.start_byte() == pos
            {
                word.push_str(&self.attribute(n));
                pos = n.end_byte();
                atoms.next();
                continue;
            }
            // The recovery tree can hide a whole unquoted lambda behind a
            // placeholder. Keep its spaces and nested quotes inside one attribute.
            if self.recover
                && self.src[pos..range.end].starts_with("@(")
                && let Some(end) = balanced(self.src.as_bytes(), pos + 1, b')')
                && end <= range.end
            {
                word.push_str(&self.src[pos..end]);
                pos = end;
                while atoms.peek().is_some_and(|atom| atom.start_byte() < end) {
                    atoms.next();
                }
                continue;
            }
            let ch = self.src[pos..].chars().next().unwrap();
            pos += ch.len_utf8();
            if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                } else if ch.is_ascii_whitespace() {
                    let rest = self.src[pos..range.end].trim_ascii_start();
                    pos = range.end - rest.len();
                    if !word.is_empty() && !word.ends_with('=') && !rest.starts_with('=') {
                        chunks.push(std::mem::take(&mut word));
                    }
                    continue;
                }
            }
            word.push(ch);
        }
        if !word.is_empty() {
            chunks.push(word);
        }
        let css = chunks[0] == "<style";
        let pure = (css || chunks[0] == "<script")
            && chunks[1..].iter().all(|attr| {
                let attr = attr.to_ascii_lowercase();
                let (key, value) = attr.split_once('=').unwrap_or((&attr, ""));
                let value = value.trim_matches(['\'', '"']);
                !attr.contains('@')
                    && match key {
                        "type" if css => value == "text/css",
                        "type" => matches!(
                            value,
                            "module" | "text/javascript" | "application/javascript"
                        ),
                        "src" | "language" => false,
                        _ => true,
                    }
            });
        let close = if end == "/>" { " />" } else { ">" };
        let width = self
            .opts
            .indent
            .chars()
            .map(|ch| if ch == '\t' { self.opts.tab_width } else { 1 })
            .sum::<usize>()
            * depth
            + chunks.iter().map(|s| s.chars().count()).sum::<usize>()
            + chunks.len()
            - 1
            + close.len();
        let sep = if self.opts.wrap_attributes && width > self.opts.width {
            self.line(depth + 1)
        } else {
            " ".into()
        };
        (chunks.join(&sep) + close, pure)
    }

    fn element(&self, n: Node, depth: usize) -> Result<String, String> {
        let raw = self.raw(n);
        let name = tag_name(raw);
        let nodes = children(n);
        let Some(i) = nodes.iter().position(|c| matches!(c.kind(), ">" | "/>")) else {
            return Ok(raw.into());
        };
        let open = nodes[i];
        let (mut out, pure) = self.opening(
            n.start_byte()..open.start_byte(),
            &nodes[..i],
            open.kind(),
            depth,
        );
        let Some(j) = nodes.iter().rposition(|c| c.kind() == "</") else {
            out.push_str(&self.src[open.end_byte()..n.end_byte()]);
            return Ok(out);
        };
        let range = open.end_byte()..nodes[j].start_byte();
        let body = &self.src[range.clone()];
        let body_nodes = &nodes[i + 1..j];
        let closing = &self.src[range.end..n.end_byte()];
        if !name.eq_ignore_ascii_case(closing[2..closing.len() - 1].trim()) {
            return Err(format!("Mismatched end tag {closing} for <{name}>"));
        }
        match name {
            "pre" | "textarea" | "text" | "code" | "svg" | "title" => out.push_str(body),
            "script" | "style" => {
                if pure
                    && !self.recover
                    && !body.contains('@')
                    && !body.trim().is_empty()
                    && let Ok(code) = web::format(body, self.opts, depth + 1, name == "style")
                {
                    out.push('\n');
                    out.push_str(&code);
                    out.push_str(&self.line(depth));
                } else {
                    out.push_str(body);
                }
            }
            _ => {
                let mut pos = range.start;
                let only_nodes = body_nodes.iter().all(|child| {
                    let gap = &self.src[pos..child.start_byte()];
                    pos = child.end_byte();
                    gap.trim_ascii().is_empty()
                }) && self.src[pos..range.end].trim_ascii().is_empty();
                let layout = only_nodes
                    && !body_nodes.is_empty()
                    && (body_nodes.iter().any(|&c| self.structural(c))
                        || (body.starts_with('\n')
                            && body.trim_end_matches([' ', '\t']).ends_with('\n')
                            && !inline(name))
                        || (!inline(name)
                            && !matches!(
                                name,
                                "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "td" | "th"
                            )
                            && body_nodes.iter().any(|n| n.kind() == "element")));
                if layout {
                    out.push_str(&self.line(depth + 1));
                }
                out.push_str(&self.content(
                    range,
                    body_nodes,
                    depth + usize::from(layout),
                    layout,
                )?);
                if layout {
                    out.push_str(&self.line(depth));
                }
            }
        }
        out.push_str(closing);
        Ok(out)
    }

    fn header(&self, raw: &str) -> String {
        let header = raw.trim();
        let (prefix, code) = if let Some(s) = header.strip_prefix('@') {
            ("@", s)
        } else if let Some(s) = header.strip_prefix("else") {
            ("else ", s.trim_start())
        } else {
            ("", header)
        };
        if !code.contains('(') {
            return header.into();
        }
        // Formatting a complete statement also covers for initializers, tuple
        // deconstruction and using declarations, which aren't expressions.
        let statement = format!("{code} {{}}");
        if let Ok(formatted) = csharp::block(&statement, self.opts, 0, false)
            && let Some((head, _)) = formatted.rsplit_once('{')
        {
            return format!("{prefix}{}", head.trim_end());
        }
        header.into()
    }

    fn control(&self, n: Node, depth: usize) -> Result<String, String> {
        let mut nodes = children(n);
        if statement_block(n) {
            let Some(block) = nodes.iter().position(|n| n.kind() == "block") else {
                return Ok(self.raw(n).into());
            };
            let parts = children(nodes[block]);
            nodes.splice(block..=block, parts);
        }
        let Some(open) = nodes.iter().position(|c| c.kind() == "{") else {
            return Ok(self.raw(n).into());
        };
        let Some(close) = nodes.iter().rposition(|c| c.kind() == "}") else {
            return Ok(self.raw(n).into());
        };
        let mut out = self.header(&self.src[n.start_byte()..nodes[open].start_byte()]);
        let members = matches!(out.as_str(), "@code" | "@functions");
        if out != "@" {
            if self.opts.brace_new_line || out.contains("//") {
                out.push_str(&self.line(depth));
            } else {
                out.push(' ');
            }
        }
        out.push('{');
        let body = self.body(&nodes[open + 1..close], depth + 1, members)?;
        if !body.is_empty() {
            out.push('\n');
            out.push_str(&body);
        }
        out.push_str(&self.line(depth));
        out.push('}');
        let sep = if self.opts.newline_before_else {
            self.line(depth)
        } else {
            " ".into()
        };
        if n.kind() == "razor_do_while" {
            out.push_str(&sep);
            let tail = &self.src[nodes[close].end_byte()..n.end_byte()];
            out.push_str(&self.header(tail.trim_end_matches(';')));
            out.push(';');
        } else {
            for (i, &next) in nodes[close + 1..].iter().enumerate() {
                let after_comment = nodes[close + i].kind() == "comment";
                match next.kind() {
                    "block" => {
                        if after_comment && !self.opts.brace_new_line {
                            out.push_str(&self.line(depth));
                        }
                        out.push_str(&self.node(next, depth)?);
                    }
                    "if_statement" => {
                        if after_comment {
                            out.push_str(&self.line(depth));
                        } else {
                            out.push(' ');
                        }
                        out.push_str(&self.node(next, depth)?);
                    }
                    _ => {
                        if after_comment {
                            out.push_str(&self.line(depth));
                        } else {
                            out.push_str(&sep);
                        }
                        out.push_str(&self.node(next, depth)?);
                    }
                }
            }
        }
        Ok(out)
    }

    fn body(&self, mut nodes: &[Node], depth: usize, members: bool) -> Result<String, String> {
        let mut lines = Vec::new();
        let indent = self.opts.indent.repeat(depth);
        while let Some(&n) = nodes.first() {
            if matches!(n.kind(), "razor_switch_case" | "razor_switch_default") {
                let parts = children(n);
                let colon = parts
                    .iter()
                    .position(|c| c.kind() == ":")
                    .ok_or("Missing switch label")?;
                let label = self.src[n.start_byte()..parts[colon].start_byte()].trim_end();
                lines.push(format!("{indent}{label}:"));
                let case = self.body(&parts[colon + 1..], depth + 1, false)?;
                if !case.is_empty() {
                    lines.push(case);
                }
            } else {
                let is_markup = markup(n);
                let end = nodes
                    .iter()
                    .take_while(|&&item| {
                        markup(item) == is_markup
                            && !matches!(item.kind(), "razor_switch_case" | "razor_switch_default")
                    })
                    .count();
                let range = n.start_byte()..nodes[end - 1].end_byte();
                if is_markup {
                    let html = self.content(range, &nodes[..end], depth, true)?;
                    lines.push(format!("{indent}{html}"));
                } else if !range.is_empty() {
                    let code = &self.src[range];
                    match csharp::block(code, self.opts, depth, members) {
                        Ok(formatted) => lines.push(formatted),
                        Err(error) if !members && (code.contains('<') || code.contains('@')) => {
                            for &stmt in &nodes[..end] {
                                if statement_block(stmt) || stmt.kind() == "block" {
                                    lines.push(format!("{indent}{}", self.node(stmt, depth)?));
                                } else {
                                    lines.push(
                                        csharp::block(self.raw(stmt), self.opts, depth, false)
                                            .map_err(|_| error.clone())?,
                                    );
                                }
                            }
                        }
                        Err(e) => return Err(e),
                    }
                }
                nodes = &nodes[end..];
                continue;
            }
            nodes = &nodes[1..];
        }
        Ok(lines.join("\n"))
    }
}

fn statement_block(n: Node) -> bool {
    matches!(
        n.kind(),
        "if_statement"
            | "foreach_statement"
            | "for_statement"
            | "while_statement"
            | "using_statement"
            | "lock_statement"
    )
}

fn markup(n: Node) -> bool {
    n.kind().starts_with("razor_")
        || matches!(
            n.kind(),
            "element" | "explicit_line_transition" | "html_comment" | "html_doctype"
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(input: &str, expected: &str, opts: Options) {
        let output = format(input, &opts).unwrap();
        assert_eq!(output, expected);
        assert_eq!(format(&output, &opts).unwrap(), output);
    }

    #[test]
    fn component_page() {
        check(
            r#"@page   "/"
<div><h1>Hello, <b>@User.Name</b>!</h1>@if(x>0){<p>@(x+2)</p>}else{<p>Empty</p>}</div>
@code{private int x=1;}"#,
            r#"@page "/"
<div>
    <h1>Hello, <b>@User.Name</b>!</h1>
    @if (x > 0)
    {
        <p>@(x + 2)</p>
    }
    else
    {
        <p>Empty</p>
    }
</div>
@code
{
    private int x = 1;
}"#,
            Options::default(),
        );
    }

    #[test]
    fn attributes_and_voids() {
        check(
            r#"<div><Widget   Label = "a  b" @onclick="()=>F(1,2)" disabled/><hr></div>"#,
            "<div>\n\t<Widget\n\t\tLabel=\"a  b\"\n\t\t@onclick=\"() => F(1, 2)\"\n\t\tdisabled />\n\t<hr>\n</div>",
            Options {
                width: 32,
                indent: "\t".into(),
                ..Default::default()
            },
        );
    }

    #[test]
    fn nested_loop() {
        check(
            "@{var x=2;}\n@foreach(var i in items){<li>@i</li>}",
            "@{\n  var x = 2;\n}\n@foreach (var i in items) {\n  <li>@i</li>\n}",
            Options {
                indent: "  ".into(),
                brace_new_line: false,
                ..Default::default()
            },
        );
    }

    #[test]
    fn mixed_code_and_markup() {
        check(
            "@{if(x>0){<i>one</i><b>two</b>}else{<p>zero</p>}}",
            "@{\n    if (x > 0)\n    {\n        <i>one</i><b>two</b>\n    }\n    else\n    {\n        <p>zero</p>\n    }\n}",
            Options::default(),
        );
    }

    #[test]
    fn nested_quotes() {
        check(
            r#"<p class="@(x?"a  b":"c")" @onclick = "@(()=>Save(1,2))">hello</p>"#,
            r#"<p class="@(x ? "a  b" : "c")" @onclick="@(() => Save(1, 2))">hello</p>"#,
            Options::default(),
        );
    }

    #[test]
    fn embedded_web() {
        check(
            "<script>let n=1</script><style>.x{color:red}</style>",
            "<script>\n    let n = 1;\n</script>\n<style>\n    .x {\n        color: red;\n    }\n</style>",
            Options::default(),
        );
    }

    #[test]
    fn options_and_comments() {
        check(
            "@if(x>0){}else if(x<0){<p>@(x+2)</p>}else{<b>0</b>}",
            "@if(x>0) {\n} else if(x<0) {\n    <p>@(x+2)</p>\n} else {\n    <b>0</b>\n}",
            Options {
                brace_new_line: false,
                newline_before_else: false,
                space_around_binary: false,
                space_after_keywords: false,
                ..Default::default()
            },
        );
        check(
            "@if(x){<p>yes</p>} // note\nelse{<p>no</p>}",
            "@if (x) {\n    <p>yes</p>\n} // note\nelse {\n    <p>no</p>\n}",
            Options {
                brace_new_line: false,
                newline_before_else: false,
                ..Default::default()
            },
        );
    }

    #[test]
    fn cshtml_statements() {
        check(
            "@model Demo.Product\n@for(int i=0;i<3;i++){<p>@Model.Name</p>}\n@functions{int Count()=>3;}",
            "@model Demo.Product\n@for (int i = 0; i < 3; i++)\n{\n    <p>@Model.Name</p>\n}\n@functions\n{\n    int Count() => 3;\n}",
            Options::default(),
        );
        check(
            "@switch(x){case 1:<p>ok</p>break;default:break;}",
            "@switch (x)\n{\n    case 1:\n        <p>ok</p>\n        break;\n    default:\n        break;\n}",
            Options::default(),
        );
    }

    #[test]
    fn checked_markup() {
        check(
            "<My.App.Widget  Id = '1'>Text</My.App.Widget>",
            "<My.App.Widget Id='1'>Text</My.App.Widget>",
            Options::default(),
        );
        assert!(format("<div></p>", &Options::default()).is_err());
        assert!(format("<div>", &Options::default()).is_err());
        let nested = "<span>".repeat(150) + &"</span>".repeat(150);
        assert!(format(&nested, &Options::default()).is_err());
    }

    #[test]
    fn literal_content() {
        for src in [
            "<p>  Hi <i>a</i><b>b</b> @name!  </p>",
            "<textarea>  a\n  b </textarea>",
            "<pre>  <b> a </b> \n   b</pre>",
            "<script>const message = '@Name';</script>",
            "<script type='application/json'> { \"a\": 2 } </script>",
            "<span title=\" @name  @other\">é 🚀</span>",
            "@preservewhitespace true\n<div><p> x </p></div>",
        ] {
            check(src, src, Options::default());
        }
    }
}
