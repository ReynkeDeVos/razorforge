use crate::Options;
use crate::inline_ignore::{InlineIgnore, directive};
use std::{borrow::Cow, ops::Range};
use tree_sitter::{Node, Parser, Tree};

pub fn format(src: &str, opts: &Options) -> Result<String, String> {
    rewrite(src, opts, 0, "", "", false)
}

pub fn block(src: &str, opts: &Options, depth: usize, members: bool) -> Result<String, String> {
    if members {
        rewrite(src, opts, depth, "class Razor {\n", "\n}", false)
    } else {
        rewrite(
            src,
            opts,
            depth,
            "class Razor { void Render() {\n",
            "\n} }",
            false,
        )
    }
}

pub fn expression(src: &str, opts: &Options) -> Result<String, String> {
    rewrite(
        src,
        opts,
        0,
        "class Razor { object Value => (\n",
        "\n); }",
        true,
    )
}

// Work around grammar ambiguities only in the parser's copy. Keep byte offsets
// identical so layout and both syntax checks always use the original spelling.
fn parser_input(src: &str) -> String {
    let mut input = src.replace("'\0'", "'x'");
    for (i, _) in src.match_indices("async") {
        if !src[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_')
            && src[i + 5..].trim_start().starts_with([':', ')'])
        {
            input.replace_range(i..i + 5, "axync");
        }
    }
    let mut offset = 0;
    for line in src.split_inclusive('\n') {
        offset += line.len();
        let directive = line.trim_start();
        let start = offset - directive.len();
        if let Some(rest) = directive.strip_prefix("#pragma checksum \"")
            && let Some((path, _)) = rest.split_once('"')
        {
            let i = offset - rest.len();
            input.replace_range(i..i + path.len(), &path.replace('\\', "/"));
        } else if directive.starts_with("#elseif (") && directive.trim_end().ends_with(')') {
            // .NET templates spell #elif as #elseif.
            input.replace_range(start..start + 7, "#elif  ");
        } else if directive.starts_with("#if (")
            && let Some((_, value)) = directive.split_once("== \"")
            && let Some(name) = value.trim_end().strip_suffix("\")")
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            let i = offset - value.len() - 1;
            input.replace_range(i..i + name.len() + 2, &format!("_{name}_"));
        }
    }
    input
}

// Tree-sitter treats everything after #elif as opaque. Check the other
// template expansions too, including declarations sharing a single body.
fn check_template(parser: &mut Parser, src: &str, input: &str, root: Node) -> Result<(), String> {
    let mut alternate: Vec<_> = input.lines().collect();
    let mut fallback = alternate.clone();
    let mut stack = Vec::new();
    let mut offset = 0;
    for (i, line) in src.split_inclusive('\n').enumerate() {
        offset += line.len();
        let line = line.trim_start();
        let start = offset - line.len();
        if !line.starts_with('#')
            || !root
                .descendant_for_byte_range(start, start + 1)
                .is_some_and(|node| matches!(node.kind(), "#" | "preproc_else"))
        {
            continue;
        }
        let line = line.trim_end();
        if line.starts_with("#if ") {
            stack.push((i, false));
        } else if line == "#endif" {
            stack.pop();
        } else if let Some(condition) = line.strip_prefix("#elseif (") {
            let Some((start, seen)) = stack.last_mut() else {
                return Err(format!("orphan template branch at {}", i + 1));
            };
            let name = condition.strip_suffix(')').unwrap_or_default();
            if *seen || name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return Err(format!("unsupported template condition at {}", i + 1));
            }
            alternate[*start + 1..=i].fill("");
            *seen = true;
        } else if line == "#else"
            && let Some(&(start, true)) = stack.last()
        {
            fallback[start + 1..=i].fill("");
        }
    }
    if !stack.is_empty() {
        return Err("unclosed template conditional".into());
    }
    parse_checked(parser, &alternate.join("\n"))?;
    parse_checked(parser, &fallback.join("\n"))?;
    Ok(())
}

// With no project defines, a simple #if SYMBOL branch is inactive. Only
// shield complete, unnested branches whose directives the C# parser recognized.
// A block-comment surrogate keeps the span atomic when printing the original.
fn inactive_regions(src: &str, tree: &Tree) -> Option<String> {
    if !src.contains("#if ") || src.contains("#define") {
        return None;
    }
    let mut masked = None;
    let mut begin = None;
    let mut pos = 0;
    for line in src.split_inclusive('\n') {
        pos += line.len();
        let text = line.trim_start();
        let start = pos - text.len();
        if !text.starts_with('#') {
            continue;
        }
        let hash = tree
            .root_node()
            .descendant_for_byte_range(start, start + 1)?;
        if hash.kind() != "#" {
            continue;
        }
        let previous = begin.take();
        if let Some(name) = text.trim_end().strip_prefix("#if ") {
            if name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && !matches!(name, "true" | "false")
                && hash.next_sibling()?.kind() == "preproc_if"
            {
                begin = Some(start);
            }
        } else if text.trim_end() == "#endif"
            && hash.next_sibling()?.kind() == "preproc_endif"
            && let Some(from) = previous
        {
            let end = start + "#endif".len();
            let input = masked.get_or_insert_with(|| src.to_owned());
            input.replace_range(from..end, &format!("/*{}*/", " ".repeat(end - from - 4)));
        }
    }
    masked
}

fn parse(parser: &mut Parser, src: &str) -> Result<Tree, String> {
    let template = src.contains("#elseif (");
    if !template && !src.contains('\0') {
        let result = parse_checked(parser, src);
        if result.is_ok() {
            return result;
        }
    }
    let input = parser_input(src);
    let tree = match parse_checked(parser, &input) {
        Err(err) if !template && input.contains("#if ") => {
            let masked = parser
                .parse(&input, None)
                .and_then(|tree| inactive_regions(&input, &tree))
                .ok_or_else(|| err.clone())?;
            parse_checked(parser, &masked).map_err(|_| err)?
        }
        other => other?,
    };
    if template {
        check_template(parser, src, &input, tree.root_node())?;
    }
    Ok(tree)
}

fn parse_checked(parser: &mut Parser, src: &str) -> Result<Tree, String> {
    let tree = parser.parse(src, None).ok_or("C# parsing failed")?;
    let mut n = tree.root_node();
    if n.has_error() {
        while let Some(child) = n.children(&mut n.walk()).find(Node::has_error) {
            n = child;
        }
        let p = n.start_position();
        return Err(format!("invalid C# at {}:{}", p.row + 1, p.column + 1));
    }
    Ok(tree)
}

fn rewrite(
    src: &str,
    opts: &Options,
    depth: usize,
    prefix: &str,
    suffix: &str,
    inline: bool,
) -> Result<String, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let input = if prefix.is_empty() {
        Cow::Borrowed(src)
    } else {
        Cow::Owned(format!("{prefix}{src}{suffix}"))
    };
    let tree = parse(&mut parser, &input)?;
    let mut layout = Layout {
        src: &input,
        range: prefix.len()..prefix.len() + src.len(),
        tokens: vec![],
        groups: vec![],
        opts,
    };
    layout.collect(tree.root_node(), "", "", depth, 0, None)?;
    let output = layout.render(inline);
    if output != src.trim_end_matches('\n') {
        let formatted = if prefix.is_empty() {
            Cow::Borrowed(output.as_str())
        } else {
            Cow::Owned(format!("{prefix}{output}{suffix}"))
        };
        let check =
            parse(&mut parser, &formatted).map_err(|e| format!("formatter produced {e}"))?;
        // The grammar omits optional punctuation from its visible children.
        if !src
            .bytes()
            .filter(|b| !b.is_ascii_whitespace())
            .eq(output.bytes().filter(|b| !b.is_ascii_whitespace()))
            || !unchanged(tree.root_node(), check.root_node(), &input, &formatted, 0)
        {
            return Err("formatting would change C# syntax or tokens".into());
        }
    }
    Ok(output)
}

// Keep the contents of literals and inactive conditional branches byte-for-byte.
fn atomic(node: Node) -> bool {
    node.child_count() == 0
        || matches!(
            node.kind(),
            "interpolated_string_expression"
                | "string_literal"
                | "verbatim_string_literal"
                | "raw_string_literal"
                | "character_literal"
                | "documentation_comment"
                | "ignored_directive"
        )
        || node.kind().starts_with("preproc_")
}

fn unchanged(a: Node, b: Node, left: &str, right: &str, level: usize) -> bool {
    if level > 512 || a.kind_id() != b.kind_id() || a.child_count() != b.child_count() {
        return false;
    }
    if a.kind() == "documentation_comment" {
        return left[a.byte_range()]
            .lines()
            .map(str::trim_start)
            .eq(right[b.byte_range()].lines().map(str::trim_start));
    }
    if atomic(a) {
        return left[a.byte_range()].trim_end_matches('\n')
            == right[b.byte_range()].trim_end_matches('\n');
    }
    a.children(&mut a.walk())
        .zip(b.children(&mut b.walk()))
        .all(|(x, y)| unchanged(x, y, left, right, level + 1))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Gap {
    Tight,
    Space,
    Line,
    Blank,
}

struct Token<'a> {
    text: &'a str,
    parent: &'a str,
    kind: &'a str,
    depth: usize,
    gap: Gap,
    end: usize,
    wrap: Option<usize>,
}

impl Token<'_> {
    fn directive(&self) -> bool {
        self.kind.starts_with("preproc_")
            || matches!(self.kind, "#" | "ignored_directive" | "shebang_directive")
    }
    fn comment(&self) -> bool {
        matches!(self.kind, "comment" | "documentation_comment")
    }
    fn generic(&self) -> bool {
        matches!(
            self.parent,
            "type_argument_list" | "type_parameter_list" | "function_pointer_type"
        )
    }
    fn operator(&self) -> bool {
        matches!(
            self.parent,
            "binary_expression" | "assignment_expression" | "conditional_expression"
        ) && self.kind == self.text
            && !matches!(self.text, "true" | "false" | "null")
    }
    fn control(&self) -> bool {
        matches!(
            self.parent,
            "if_statement"
                | "for_statement"
                | "foreach_statement"
                | "while_statement"
                | "do_statement"
                | "using_statement"
                | "switch_statement"
                | "lock_statement"
                | "fixed_statement"
                | "catch_declaration"
                | "catch_filter_clause"
        )
    }
}

#[derive(Default)]
struct Group {
    end: usize,
    split: Option<bool>,
    list: bool,
    brace: Option<usize>,
    dots: usize,
    call: Option<usize>,
}

fn chain(k: &str) -> bool {
    matches!(
        k,
        "invocation_expression"
            | "member_access_expression"
            | "conditional_access_expression"
            | "element_access_expression"
            | "postfix_unary_expression"
    )
}

struct Layout<'a> {
    groups: Vec<Group>,
    src: &'a str,
    range: Range<usize>,
    opts: &'a Options,
    tokens: Vec<Token<'a>>,
}

impl<'a> Layout<'a> {
    fn token(
        &self,
        text: &'a str,
        kind: &'a str,
        parent: &'a str,
        depth: usize,
        start: usize,
    ) -> Token<'a> {
        let mut t = Token {
            text,
            parent,
            kind,
            depth,
            wrap: None,
            gap: Gap::Tight,
            end: start + text.len(),
        };
        if let Some(prev) = self.tokens.last() {
            let between = &self.src[prev.end..start];
            t.gap = gap(prev, &t, between, self.opts);
        }
        t
    }

    fn collect(
        &mut self,
        n: Node<'a>,
        parent: &'a str,
        outer: &'a str,
        depth: usize,
        level: usize,
        inherited: Option<usize>,
    ) -> Result<(), String> {
        if n.end_byte() <= self.range.start || n.start_byte() >= self.range.end {
            return Ok(());
        }
        if level > 512 {
            return Err("C# nesting limit exceeded".into());
        }
        let kind = n.kind();
        if atomic(n) {
            let text = self.src[n.byte_range()].trim_end_matches('\n');
            if text.is_empty() {
                return Ok(());
            }
            let mut t = self.token(text, kind, parent, depth, n.start_byte());
            if t.text == "]"
                && parent == "attribute_list"
                && !matches!(outer, "parameter" | "type_parameter" | "lambda_expression")
            {
                t.parent = "declaration_attribute";
            }
            self.tokens.push(t);
            return Ok(());
        }
        let start = self.tokens.len();
        let mut list = None;
        let mut group = inherited;
        if group.is_none()
            && (chain(kind)
                || matches!(
                    kind,
                    "binary_expression" | "conditional_expression" | "query_expression"
                ))
        {
            group = Some(self.groups.len());
            self.groups.push(Group::default());
        }
        let mut inside = false;
        let mut after_label = false;
        let mut previous = "";
        let mut cursor = n.walk();
        let expanded = matches!(
            kind,
            "block"
                | "declaration_list"
                | "enum_member_declaration_list"
                | "switch_body"
                | "switch_expression"
                | "extension_body"
        ) || kind == "accessor_list"
            && n.children(&mut n.walk()).any(|child| {
                !self.src[child.byte_range()].trim_end().ends_with(';')
                    && child.kind() == "accessor_declaration"
            });
        let marker = |node: Node| {
            if node.kind() != "comment" {
                return None;
            }
            directive(self.src[node.byte_range()].strip_prefix("//")?)
        };
        let mut ignore = InlineIgnore::default();
        let mut children = n.children(&mut cursor);
        while let Some(child) = children.next() {
            let k = child.kind();
            // The grammar hides the opening paren of (x, out y) => ... .
            if kind == "lambda_expression" {
                let from = self
                    .tokens
                    .last()
                    .map_or(n.start_byte(), |t| t.end.max(n.start_byte()));
                let before = self.src[from..child.start_byte()].trim_start();
                if before.starts_with('(') {
                    let pos = child.start_byte() - before.len();
                    self.tokens.push(self.token("(", "(", kind, depth, pos));
                }
            }
            if k == "}" {
                inside = false
            }
            let unbraced = matches!(
                kind,
                "if_statement"
                    | "for_statement"
                    | "foreach_statement"
                    | "while_statement"
                    | "do_statement"
                    | "using_statement"
                    | "lock_statement"
                    | "fixed_statement"
            ) && k.ends_with("_statement")
                && !(previous == "else" && k == "if_statement");
            let index = self.tokens.len();
            let context = if expanded && matches!(k, "{" | "}") {
                "expanded"
            } else if k == "(" && kind == "parameter_list" && parent == "lambda_expression" {
                "lambda_expression"
            } else {
                kind
            };
            let share = chain(kind) && chain(k)
                || kind == "binary_expression"
                    && k == kind
                    && n.child_by_field_name("operator").map(|op| op.kind_id())
                        == child.child_by_field_name("operator").map(|op| op.kind_id());
            let child_depth = depth + usize::from(inside || after_label || unbraced);
            if let Some(last) = ignore.end(child, &mut children, marker, || {
                k.ends_with("_statement") || k.ends_with("_declaration") || k == "block"
            })? {
                let start = child.start_byte();
                self.tokens.push(self.token(
                    &self.src[start..last.end_byte()],
                    if k == "comment" { "comment" } else { "ignored" },
                    context,
                    child_depth,
                    start,
                ));
            } else {
                self.collect(
                    child,
                    context,
                    parent,
                    child_depth,
                    level + 1,
                    if share { group } else { None },
                )?;
            }
            if self.tokens.len() == index {
                continue;
            }
            if k == "{" && expanded {
                inside = true
            }
            let t = &mut self.tokens[index];
            if k == "argument_list"
                && let Some(id) = group
            {
                self.groups[id].call = Some(index);
            }
            if (k == "("
                && !matches!(
                    kind,
                    "cast_expression" | "typeof_expression" | "sizeof_expression"
                ))
                || (k == "["
                    && !matches!(
                        kind,
                        "array_rank_specifier" | "implicit_array_creation_expression"
                    ))
                || (k == "{" && !expanded)
            {
                list = Some(self.groups.len());
                let brace = k == "{" && self.opts.brace_new_line;
                if brace {
                    t.wrap = list;
                }
                self.groups.push(Group {
                    brace: brace.then_some(index),
                    list: true,
                    ..Group::default()
                });
            } else if let Some(id) = list {
                if matches!(k, ")" | "]" | "}") {
                    if !matches!(previous, "(" | "[" | "{") {
                        self.groups[id].end = index;
                        t.wrap = Some(id);
                    }
                    list = None;
                } else if matches!(previous, "(" | "[" | "{" | "," | ";") {
                    t.wrap = Some(id);
                }
            } else if matches!(k, "." | "?") && chain(kind)
                || t.operator() && !child.is_named()
                || kind == "query_expression" && k.ends_with("_clause") && index > start
            {
                t.wrap = group;
                if chain(kind)
                    && let Some(id) = group
                {
                    self.groups[id].dots += 1
                }
            }
            if k == ":" && matches!(kind, "switch_section" | "labeled_statement") {
                after_label = true
            }
            if index > start {
                let t = &mut self.tokens[index];
                let blank = (previous == "using_directive"
                    && k != "using_directive"
                    && !t.comment()
                    && !t.directive())
                    || (kind == "file_scoped_namespace_declaration" && previous == ";")
                    || (matches!(
                        kind,
                        "compilation_unit"
                            | "declaration_list"
                            | "file_scoped_namespace_declaration"
                    ) && previous.ends_with("_declaration")
                        && k.ends_with("_declaration")
                        && !(k == previous
                            && matches!(
                                k,
                                "field_declaration"
                                    | "property_declaration"
                                    | "event_field_declaration"
                            )));
                if blank {
                    t.gap = Gap::Blank
                } else if unbraced
                    || (previous == ":" && after_label)
                    || (kind == "switch_body" && k == "switch_section")
                    || (kind == "accessor_list" && expanded && k == "accessor_declaration")
                    || (kind == "declaration_list"
                        && previous.ends_with("_declaration")
                        && k.ends_with("_declaration"))
                {
                    t.gap = t.gap.max(Gap::Line)
                }
            }
            previous = k;
        }
        // Tree-sitter hides the optional semicolon after a braced declaration.
        if kind.ends_with("_declaration")
            && n.end_byte() <= self.range.end
            && let Some(last) = self.tokens.last()
            && last.end < n.end_byte()
            && self.src[last.end..n.end_byte()].trim() == ";"
        {
            self.tokens.push(Token {
                text: ";",
                kind: ";",
                parent: kind,
                depth,
                gap: Gap::Tight,
                end: n.end_byte(),
                wrap: None,
            });
        }
        if let Some(id) = group {
            self.groups[id].end = self.tokens.len();
        }
        Ok(())
    }

    fn render(&mut self, inline: bool) -> String {
        let mut out = String::with_capacity(self.src.len());
        let opts = self.opts;
        let width = |s: &str| {
            s.chars()
                .map(|c| if c == '\t' { opts.tab_width } else { 1 })
                .sum::<usize>()
        };
        let indent_width = width(&opts.indent);
        // Prefix widths make each nested group's fit check constant time.
        let mut widths = Vec::with_capacity(self.tokens.len() + 1);
        let mut lines = Vec::with_capacity(self.tokens.len() + 1);
        lines.push(0usize);
        widths.push(0);
        for t in &self.tokens {
            lines.push(lines.last().unwrap() + usize::from(t.gap >= Gap::Line));
            widths.push(widths.last().unwrap() + width(t.text) + usize::from(t.gap == Gap::Space));
        }
        let mut ends = vec![0usize; self.tokens.len() + 1];
        let mut extra = 0usize;
        let mut column = 0usize;
        for (i, t) in self.tokens.iter().enumerate() {
            extra -= ends[i];
            let mut gap = t.gap;
            let mut opening_brace = false;
            if inline
                && i > 0
                && gap >= Gap::Line
                && !self.tokens[i - 1].text.starts_with("//")
                && !t.directive()
                && !self.tokens[i - 1].directive()
            {
                gap = Gap::Space;
            }
            if !inline && let Some(id) = t.wrap {
                let g = &mut self.groups[id];
                let split = g.split.get_or_insert_with(|| {
                    if g.end <= i {
                        return false;
                    }
                    let mut end = g.end + usize::from(g.list);
                    if g.dots == 1
                        && let Some(call) = g.call
                        && call > i
                        && self.tokens.get(call + 1).is_some_and(|t| t.text != ")")
                    {
                        end = call + 1;
                    }
                    if self
                        .tokens
                        .get(end)
                        .is_some_and(|t| matches!(t.text, ";" | ","))
                    {
                        end += 1
                    }
                    if column + (widths[end] - widths[i]) > opts.width
                        || g.list && lines[i] != lines[end]
                    {
                        ends[g.end] += 1;
                        extra += 1;
                        true
                    } else {
                        false
                    }
                });
                if *split {
                    opening_brace = g.brace == Some(i);
                    gap = gap.max(Gap::Line)
                }
            }
            if out.is_empty() || gap >= Gap::Line {
                if !out.is_empty() {
                    out.push('\n')
                }
                if gap == Gap::Blank {
                    out.push('\n')
                }
                let depth = t.depth + extra - usize::from(opening_brace);
                for _ in 0..depth {
                    out.push_str(&opts.indent)
                }
                column = depth * indent_width;
            } else if gap == Gap::Space {
                out.push(' ');
                column += 1
            }
            if t.kind == "documentation_comment" {
                for (j, line) in t.text.lines().enumerate() {
                    if j > 0 {
                        out.push('\n');
                        for _ in 0..t.depth + extra {
                            out.push_str(&opts.indent)
                        }
                    }
                    out.push_str(line.trim_start());
                }
            } else {
                out.push_str(t.text);
            }
            column += widths[i + 1] - widths[i] - usize::from(t.gap == Gap::Space);
        }
        out
    }
}

fn gap(a: &Token, b: &Token, between: &str, o: &Options) -> Gap {
    use Gap::*;
    let (x, y) = (a.text, b.text);
    let line = if between.matches('\n').count() > 1 {
        Blank
    } else {
        Line
    };
    if a.kind == "#" {
        return Tight;
    }
    if a.directive() || b.directive() || x.starts_with("//") {
        return line;
    }
    if x == "{" && a.parent == "expanded" {
        return Line;
    }
    if b.kind == "documentation_comment" {
        return line;
    }
    if b.comment() {
        return if between.contains('\n') { line } else { Space };
    }
    if a.kind == "ignored" && y != "," {
        return line;
    }
    if a.comment() && between.contains('\n') {
        return line;
    }
    if matches!(y, "else" | "catch" | "finally") || (y == "while" && b.parent == "do_statement") {
        let newline = match y {
            "catch" => o.newline_before_catch,
            "finally" => o.newline_before_finally,
            _ => o.newline_before_else,
        };
        return if newline || x != "}" { Line } else { Space };
    }
    if y == "{" && b.parent == "expanded" {
        return if o.brace_new_line { Line } else { Space };
    }
    if y == "}" && b.parent == "expanded" {
        return Line;
    }
    if x == "}" && a.parent == "expanded" && !matches!(y, ";" | "," | ")" | "]" | "." | "=") {
        return line;
    }
    if x == ";" && !matches!(a.parent, "for_statement" | "accessor_declaration") {
        return line;
    }
    if x == ","
        && matches!(
            a.parent,
            "switch_expression" | "enum_member_declaration_list"
        )
    {
        return Line;
    }
    if x == "]" && matches!(a.parent, "declaration_attribute" | "global_attribute") {
        return Line;
    }
    if y == "," && o.space_before_comma {
        return Space;
    }
    if matches!(y, "," | ";" | "." | "::" | "->") || matches!(x, "." | "::" | "->") {
        return Tight;
    }
    if y == ":"
        && !matches!(
            b.parent,
            "conditional_expression"
                | "base_list"
                | "constructor_initializer"
                | "type_parameter_constraints_clause"
        )
    {
        return Tight;
    }
    if x == "," {
        return if o.space_after_comma && y != "]" && a.parent != "array_rank_specifier" {
            Space
        } else {
            Tight
        };
    }
    if x == "(" || y == ")" {
        let parent = if x == "(" { a.parent } else { b.parent };
        let space = o.space_in_parens
            || match parent {
                "argument_list" => o.space_inside_call,
                "parameter_list" => o.space_inside_declaration,
                _ => false,
            };
        return if space && (x, y) != ("(", ")") {
            Space
        } else {
            Tight
        };
    }
    if x == "[" || y == "]" {
        return if o.space_inside_brackets && (x, y) != ("[", "]") {
            Space
        } else {
            Tight
        };
    }
    if y == "["
        && matches!(
            b.parent,
            "array_rank_specifier"
                | "bracketed_argument_list"
                | "element_binding_expression"
                | "bracketed_parameter_list"
                | "implicit_array_creation_expression"
                | "implicit_stackalloc_expression"
        )
    {
        return Tight;
    }
    if y == "("
        && ((b.parent == "argument_list" && o.space_before_call)
            || (b.parent == "parameter_list" && o.space_before_declaration))
    {
        return Space;
    }
    if y == "(" && b.control() {
        return if o.space_after_keywords { Space } else { Tight };
    }
    if y == "("
        && matches!(
            b.parent,
            "argument_list"
                | "parameter_list"
                | "attribute_argument_list"
                | "typeof_expression"
                | "sizeof_expression"
                | "nameof_expression"
                | "default_expression"
                | "checked_expression"
                | "constructor_constraint"
                | "positional_pattern_clause"
        )
    {
        return Tight;
    }
    if matches!(y, "<" | ">") && b.generic() || x == "<" && a.generic() {
        return Tight;
    }
    if matches!(
        b.parent,
        "postfix_unary_expression"
            | "nullable_type"
            | "pointer_type"
            | "conditional_access_expression"
    ) && matches!(y, "!" | "++" | "--" | "?" | "*")
    {
        return Tight;
    }
    if x == ")" && a.parent == "cast_expression" {
        return if o.space_after_cast { Space } else { Tight };
    }
    if x == "~" && a.parent == "destructor_declaration" {
        return Tight;
    }
    if a.parent == "prefix_unary_expression"
        && matches!(x, "+" | "-" | "!" | "~" | "^" | "++" | "--" | "&" | "*")
    {
        return if matches!((x, y), ("-", "-") | ("+", "+") | ("&", "&")) {
            Space
        } else {
            Tight
        };
    }
    if (x == ".." && a.parent == "range_expression")
        || (y == ".." && b.parent == "range_expression")
    {
        return Tight;
    }
    if !o.space_around_binary && (a.operator() || b.operator() || x == "=" || y == "=") {
        return if matches!(
            (x, y),
            ("-", "-" | "--") | ("+", "+" | "++") | ("&", "&") | ("/", "*")
        ) {
            Space
        } else {
            Tight
        };
    }
    Space
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stable(src: &str, opts: &Options) -> String {
        let out = format(src, opts).unwrap();
        assert_eq!(format(&out, opts).unwrap(), out);
        out
    }

    #[test]
    fn contextual_async_and_implicit_lambda_modifiers() {
        let o = Options::default();
        let out = stable("void F(bool async){if(!async)F(async:true);}", &o);
        assert!(out.contains("if (!async)"));
        assert!(out.contains("F(async: true);"));
        assert_eq!(
            stable("var f=static (x,out y,z)=>x;", &o),
            "var f = static (x, out y, z) => x;"
        );
        assert!(format("F(async:);", &o).is_err());
    }

    #[test]
    fn original_literal_and_checksum_bytes_survive_parsing() {
        let o = Options::default();
        let pragma =
            r#"#pragma checksum "D:\k\a.cshtml" "{ff1816ec-aa5e-4d10-87f7-6f4963833460}" "abcd""#;
        assert_eq!(
            stable(&format!("{pragma}\nvar c='\0';"), &o),
            format!("{pragma}\nvar c = '\0';")
        );
        assert!(format("var c='\0';class Root;\n}", &o).is_err());
        assert!(format(&format!("{pragma}\nF(new[] {{1}};"), &o).is_err());
    }

    #[test]
    fn template_alternatives_share_a_body() {
        let o = Options::default();
        let src = "#if (hostIdentifier == \"vs\")\nclass A\n#elseif (Graph)\nclass B\n#else\nclass C\n#endif\n{\n}";
        assert_eq!(stable(src, &o), src);
        for branch in ["class A", "class B", "class C"] {
            assert!(format(&src.replace(branch, "class }"), &o).is_err());
        }
        let literal = "var text = \"\"\"\n#elseif (Graph)\n\"\"\";";
        assert_eq!(stable(literal, &o), literal);
        assert!(format(&src.replace("(Graph)", "()"), &o).is_err());
    }

    #[test]
    fn declarations() {
        let src = "using System;namespace A;[Test]class C<T>:Base<T>{public List<T?> X{get;set;}=new();void M(){if(x<1)y();else if(z){F();}}}";
        assert_eq!(
            stable(src, &Options::default()),
            "using System;\n\nnamespace A;\n\n[Test]\nclass C<T> : Base<T>\n{\n    public List<T?> X { get; set; } = new();\n\n    void M()\n    {\n        if (x < 1)\n            y();\n        else if (z)\n        {\n            F();\n        }\n    }\n}"
        );
    }

    #[test]
    fn razor() {
        let o = Options::default();
        assert_eq!(
            block("int x=1;return x;", &o, 2, false).unwrap(),
            "        int x = 1;\n        return x;"
        );
        assert_eq!(
            block("public int X{get;set;}", &o, 1, true).unwrap(),
            "    public int X { get; set; }"
        );
        assert_eq!(
            expression("items?.Get<T>(x, y)??fallback", &o).unwrap(),
            "items?.Get<T>(x, y) ?? fallback"
        );
        assert!(format("class C{", &o).is_err());
    }

    #[test]
    fn wraps_at_syntax_boundaries() {
        let o = Options {
            width: 49,
            ..Options::default()
        };
        let result = stable(
            "public class Demo { public void Process(int firstParameter, string secondParameter, bool thirdParameter){Console.WriteLine(firstParameter, secondParameter, thirdParameter);}}",
            &o,
        );
        assert!(result.contains("Process(\n        int firstParameter,\n        string secondParameter,\n        bool thirdParameter\n    )"));
        assert!(result.contains("Console.WriteLine(\n            firstParameter,"));
        assert!(result.lines().all(|l| l.len() <= o.width));
        assert_eq!(
            stable(
                "var r=data.Where(x=>x.Active).Select(x=>x.Value).ToList();",
                &o
            ),
            "var r = data\n    .Where(x => x.Active)\n    .Select(x => x.Value)\n    .ToList();"
        );
    }

    #[test]
    fn initializer_braces_follow_allman() {
        let o = Options {
            width: 35,
            ..Options::default()
        };
        assert_eq!(
            stable("var p=new Person{Name=firstName,Age=currentAge};", &o),
            "var p = new Person\n{\n    Name = firstName,\n    Age = currentAge\n};"
        );
    }

    #[test]
    fn respects_options() {
        let o = Options {
            indent: "\t".into(),
            brace_new_line: false,
            newline_before_else: false,
            space_around_binary: false,
            space_after_comma: false,
            space_after_keywords: false,
            space_in_parens: true,
            ..Options::default()
        };
        assert_eq!(
            stable("if (x > 0) { F(x, y); } else { y = x + 1; }", &o),
            "if( x>0 ) {\n\tF( x,y );\n} else {\n\ty=x+1;\n}"
        );
    }

    #[test]
    fn literals_comments_and_directives() {
        let result = stable(
            "#if DEBUG\nclass C{\n/// <summary>\n/// Hello\n/// </summary>\nvoid M(){var s=$\"{x+1}  {{}}\"; // token\nvar t=@\"one\ntwo\";var u=\"\"\"\n   hello\n   \"\"\";}}\n#else\nint x=0;\n#endif\n",
            &Options::default(),
        );
        assert!(result.contains("    /// Hello\n    /// </summary>"));
        assert!(result.contains("$\"{x+1}  {{}}\"; // token\n"));
        assert!(result.contains("@\"one\ntwo\";"));
        assert!(result.contains("\"\"\"\n   hello\n   \"\"\";"));
        assert!(result.ends_with("#else\nint x=0;\n#endif"));
    }

    #[test]
    fn operators_generics_and_control_flow() {
        let o = Options::default();
        assert_eq!(
            stable(
                "var x=new Dictionary<string,List<int?>>();var f=(x,y)=>x<y?-x:y++;var s=data[..^1];",
                &o
            ),
            "var x = new Dictionary<string, List<int?>>();\nvar f = (x, y) => x < y ? -x : y++;\nvar s = data[..^1];"
        );
        assert_eq!(
            stable("for(int i=0;i<5;i++){if(!ok)continue;F(i);}", &o),
            "for (int i = 0; i < 5; i++)\n{\n    if (!ok)\n        continue;\n    F(i);\n}"
        );
        assert_eq!(
            expression("x switch{0=>false,_=>true}", &o).unwrap(),
            "x switch { 0 => false, _ => true }"
        );
    }
}
