//! What one file measures: a source its functions, its code outside the inline test module and
//! that module; a document its lines. Each is reported once past its limit.

use std::ops::Range;

/// What a measure is of, with the code lines past which it is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Fn,
    File,
    Tests,
    /// A page under `docs/` other than a decision record.
    Page,
    /// A decision record, `docs/decisions/NNNN-*.md`.
    Record,
}

impl Kind {
    /// The most lines this kind may hold: a function's and a file's code lines, a test module's,
    /// a page's and a record's lines of any sort.
    pub fn limit(self) -> usize {
        match self {
            Self::Fn => 80,
            Self::File => 600,
            Self::Tests => 150,
            Self::Page => 300,
            Self::Record => 100,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fn => "fn",
            Self::File => "file",
            Self::Tests => "tests",
            Self::Page => "page",
            Self::Record => "record",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        [Self::Fn, Self::File, Self::Tests, Self::Page, Self::Record]
            .into_iter()
            .find(|kind| kind.name() == name)
    }
}

/// One measure past its limit: its kind, its file, the function's name or nothing, its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: Kind,
    pub path: String,
    pub name: String,
    pub lines: usize,
}

/// Every measure of `text`, the file at `path`, past its limit.
pub fn measure(path: &str, text: &str) -> Vec<Finding> {
    if std::path::Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "md")
    {
        return measure_document(path, text);
    }
    let lines: Vec<&str> = text.lines().collect();
    let tests = test_module(&lines);
    let outside = |at: usize| tests.as_ref().is_none_or(|range| !range.contains(&at));
    let mut found = Vec::new();
    let mut push = |kind: Kind, name: &str, count: usize| {
        if count > kind.limit() {
            found.push(Finding {
                kind,
                path: path.to_owned(),
                name: name.to_owned(),
                lines: count,
            });
        }
    };

    let code = code_mask(&lines);
    for at in (0..lines.len()).filter(|&at| outside(at) && code[at]) {
        let Some(name) = fn_name(lines[at]) else {
            continue;
        };
        if let Some(end) = body_end(&lines, at) {
            push(
                Kind::Fn,
                name,
                code[at..=end].iter().filter(|code| **code).count(),
            );
        }
    }
    let code = (0..lines.len())
        .filter(|&at| outside(at) && code[at])
        .count();
    push(Kind::File, "", code);
    if let Some(range) = tests {
        push(Kind::Tests, "", range.len());
    }
    found
}

fn measure_document(path: &str, text: &str) -> Vec<Finding> {
    let kind = if path.starts_with("docs/decisions/") {
        Kind::Record
    } else {
        Kind::Page
    };
    let lines = text.lines().count();
    (lines > kind.limit())
        .then(|| Finding {
            kind,
            path: path.to_owned(),
            name: String::new(),
            lines,
        })
        .into_iter()
        .collect()
}

/// The lines of an inline `#[cfg(test)] mod tests { … }`, first attribute to closing brace;
/// other attributes may stand between the two.
fn test_module(lines: &[&str]) -> Option<Range<usize>> {
    let (module, start) = lines.iter().enumerate().find_map(|(at, line)| {
        if !line.trim_start().starts_with("mod tests {") {
            return None;
        }
        let first = (0..at)
            .rev()
            .take_while(|&above| lines[above].trim_start().starts_with("#["))
            .last()?;
        lines[first..at]
            .iter()
            .any(|line| line.trim() == "#[cfg(test)]")
            .then_some((at, first))
    })?;
    let close = closing(lines[module]);
    let end = lines[module + 1..]
        .iter()
        .position(|line| *line == close)
        .map_or(lines.len(), |at| module + 1 + at + 1);
    Some(start..end)
}

/// The name of the function `line` opens, if it opens one.
fn fn_name(line: &str) -> Option<&str> {
    let mut rest = line.trim_start();
    if let Some(scoped) = rest.strip_prefix("pub(") {
        rest = scoped.split_once(')')?.1.trim_start();
    } else if let Some(public) = rest.strip_prefix("pub ") {
        rest = public;
    }
    for qualifier in ["const ", "async ", "unsafe ", "extern \"C\" "] {
        rest = rest.strip_prefix(qualifier).unwrap_or(rest);
    }
    let name = rest.strip_prefix("fn ")?;
    let end = name.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some(&name[..end])
}

/// The line closing the body of the function opened at `start`; `None` for a declaration or a
/// body on one line. Relies on `rustfmt` closing a body at the indent it was opened at.
fn body_end(lines: &[&str], start: usize) -> Option<usize> {
    let open = lines[start..].iter().position(|line| {
        let line = line.trim_end();
        line.ends_with('{') || line.ends_with(';') || line.ends_with('}')
    })? + start;
    if !lines[open].trim_end().ends_with('{') {
        return None;
    }
    let close = closing(lines[start]);
    let end = lines[open + 1..].iter().position(|line| *line == close)?;
    Some(open + 1 + end)
}

fn closing(opening: &str) -> String {
    let indent = opening.len() - opening.trim_start().len();
    format!("{}}}", " ".repeat(indent))
}

/// Which of `lines` are code: not blank, not a `//` comment, not inside a `/* */` comment.
fn code_mask(lines: &[&str]) -> Vec<bool> {
    let mut in_block = false;
    lines
        .iter()
        .map(|line| {
            let line = line.trim();
            if in_block {
                in_block = !line.contains("*/");
                return false;
            }
            if line.starts_with("/*") {
                in_block = !line.contains("*/");
                return false;
            }
            !line.is_empty() && !line.starts_with("//")
        })
        .collect()
}
