//! Every relative link of the repository's Markdown names a path that exists, and its anchor a
//! heading of that file, so a split or a move cannot leave a reader at a dead end.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use clap::Args as ClapArgs;

/// Directories never read: build output, the git store and notes kept out of the repository.
const SKIPPED: [&str; 4] = ["target", ".git", "local-docs", "node_modules"];
/// Hidden directories that are still the repository's own documents.
const HIDDEN_READ: [&str; 2] = [".claude", ".github"];

#[derive(ClapArgs)]
pub struct Args {
    /// The repository to read, for running the check from somewhere else.
    #[arg(long, default_value = ".")]
    root: PathBuf,
}

pub fn run(args: &Args) -> Result<()> {
    let root = fs::canonicalize(&args.root)
        .with_context(|| format!("resolving {}", args.root.display()))?;
    let broken = broken(&root)?;
    for line in &broken {
        eprintln!("broken: {line}");
    }
    if !broken.is_empty() {
        bail!("{} broken links in Markdown", broken.len());
    }
    Ok(())
}

/// Each broken link under `root` as `path:line: target`, paths relative to `root`.
fn broken(root: &Path) -> Result<Vec<String>> {
    let mut anchors = HashMap::new();
    let mut found = Vec::new();
    for file in markdown(root)? {
        let text = read(&file)?;
        let dir = file.parent().unwrap_or(root);
        for (line, target) in links(&text) {
            let (path, anchor) = target.split_once('#').unwrap_or((target, ""));
            let resolved = if path.is_empty() {
                file.clone()
            } else {
                dir.join(path)
            };
            let ok = resolved.exists()
                && (anchor.is_empty()
                    || resolved
                        .extension()
                        .is_none_or(|extension| extension != "md")
                    || headings(&mut anchors, &resolved)?.contains(anchor));
            if !ok {
                let shown = crate::slashed(file.strip_prefix(root).unwrap_or(&file));
                found.push(format!("{shown}:{line}: {target}"));
            }
        }
    }
    found.sort();
    Ok(found)
}

fn headings<'a>(
    cache: &'a mut HashMap<PathBuf, HashSet<String>>,
    path: &Path,
) -> Result<&'a HashSet<String>> {
    if !cache.contains_key(path) {
        let found = anchors(&read(path)?);
        cache.insert(path.to_owned(), found);
    }
    Ok(&cache[path])
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

/// Every `.md` under `root`, the skipped and hidden directories apart.
fn markdown(root: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let path = entry?.path();
            let name = path.file_name().map(|name| name.to_string_lossy());
            let name = name.as_deref().unwrap_or("");
            if path.is_dir() {
                let hidden = name.starts_with('.') && !HIDDEN_READ.contains(&name);
                if !hidden && !SKIPPED.contains(&name) {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|extension| extension == "md") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Each relative link target of `text` with its line, numbered from 1; code apart.
fn links(text: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    for (line, prose) in prose_lines(text) {
        for span in prose.split('`').step_by(2) {
            let mut rest = span;
            while let Some(at) = rest.find("](") {
                rest = &rest[at + 2..];
                let end = rest.find([')', ' ']).unwrap_or(rest.len());
                let target = &rest[..end];
                if !target.is_empty() && !has_scheme(target) {
                    found.push((line, target));
                }
            }
        }
    }
    found
}

/// The lines of `text` outside fenced code, numbered from 1.
fn prose_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut fenced = false;
    text.lines().enumerate().filter_map(move |(at, line)| {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            return None;
        }
        (!fenced).then_some((at + 1, line))
    })
}

/// `https:`, `mailto:` and the like: what this check leaves to the network.
fn has_scheme(target: &str) -> bool {
    target.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_alphabetic())
    })
}

/// The anchors the headings of `text` get, as the forge renders them: a repeated heading
/// takes `-1`, `-2` after its first.
fn anchors(text: &str) -> HashSet<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut found = HashSet::new();
    for (_, line) in prose_lines(text) {
        let level = line.chars().take_while(|&c| c == '#').count();
        if !(1..=6).contains(&level) {
            continue;
        }
        let Some(heading) = line[level..].strip_prefix(' ') else {
            continue;
        };
        let slug = slug(heading);
        let count = seen.entry(slug.clone()).or_default();
        found.insert(if *count == 0 {
            slug
        } else {
            format!("{slug}-{count}")
        });
        *count += 1;
    }
    found
}

/// A heading's anchor: lower case, spaces to hyphens, any other punctuation dropped.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|&c| c.is_alphanumeric() || c == '-' || c == '_' || c == ' ')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}
