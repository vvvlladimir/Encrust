//! `cargo xtask file-types`: the extensions the window opens, written into every file that tells
//! a system of them. See `docs/decisions/0533`.

use std::path::Path;

use anyhow::{Context, Result, bail};

/// Files with lists of extensions, and how each writes one, `{}` standing for the extension.
const LISTS: [(&str, &str); 3] = [
    ("assets/macos/Info.plist", "<string>{}</string>"),
    (
        "assets/msix/AppxManifest.xml",
        "<uap:FileType>.{}</uap:FileType>",
    ),
    ("assets/linux/encrust.xml", "<glob pattern=\"*.{}\"/>"),
];

/// What a list stands between, the first with the name of what it holds.
const START: &str = "<!-- file-types: ";
const END: &str = "<!-- file-types: end -->";

#[derive(clap::Args)]
pub struct Args {
    /// Fails where a list is out of date, in place of writing it.
    #[arg(long)]
    pub check: bool,
}

pub fn run(args: &Args) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (file, entry) in LISTS {
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).with_context(|| format!("cannot read {file}"))?;
        let filled = filled(&text, entry).with_context(|| format!("in {file}"))?;
        if filled == text {
            continue;
        }
        if args.check {
            bail!("{file} misses what the window opens now; run `cargo xtask file-types`");
        }
        std::fs::write(&path, filled).with_context(|| format!("cannot write {file}"))?;
        println!("{file}");
    }
    Ok(())
}

/// `text` with each of its lists written anew, an `entry` a line, as deep as the list's start.
fn filled(text: &str, entry: &str) -> Result<String> {
    let mut out = String::new();
    let mut lines = text.split_inclusive('\n');
    let mut lists = 0;
    while let Some(line) = lines.next() {
        out.push_str(line);
        let Some((indent, named)) = line.split_once(START) else {
            continue;
        };
        let name = named.trim_end().trim_end_matches(" -->");
        for extension in extensions(name)? {
            out.extend([indent, &entry.replace("{}", extension), "\n"]);
        }
        let end = lines.find(|line| line.trim() == END);
        out.push_str(end.with_context(|| format!("the list of {name} has no end"))?);
        lists += 1;
    }
    if lists == 0 {
        bail!("no list starts with `{START}`");
    }
    Ok(out)
}

fn extensions(name: &str) -> Result<Vec<&'static str>> {
    match name {
        "models" => Ok(core_mesh_io::MESH_EXTENSIONS.to_vec()),
        "sliced" => Ok(core_engine::picture_extensions()
            .filter(|&extension| extension != core_engine::project::EXTENSION)
            .collect()),
        other => bail!("a list of `{other}` is neither of models nor of sliced files"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_is_told_of_what_the_window_opens() {
        run(&Args { check: true }).expect("the lists are as `cargo xtask file-types` writes them");
    }

    #[test]
    fn a_list_is_written_anew_and_what_stands_around_it_kept() {
        let text = "a\n  <!-- file-types: models -->\n  .old\n  <!-- file-types: end -->\nb\n";
        let expected = "a\n  <!-- file-types: models -->\n  .stl\n  .obj\n  .3mf\n  \
                        <!-- file-types: end -->\nb\n";
        assert_eq!(filled(text, ".{}").expect("it has a list"), expected);
    }

    #[test]
    fn a_list_without_an_end_or_of_an_unknown_kind_is_refused() {
        for text in [
            "<!-- file-types: models -->\n.stl\n",
            "<!-- file-types: fonts -->\n<!-- file-types: end -->\n",
            "no list\n",
        ] {
            assert!(filled(text, ".{}").is_err(), "{text}");
        }
    }
}
