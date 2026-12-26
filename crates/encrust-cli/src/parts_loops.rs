//! The loops `--parts-loops` cuts a model into parts along, each with its own joint where one
//! is given, and `--parts-loops-out` writing those `--parts` finds in the same form.

use std::path::Path;

use anyhow::{Context, Result};
use core_edit::{CutLine, LineShape, PartCuts};
use core_geometry::Vec3;
use core_joint::{Drift, Joints};
use serde::{Deserialize, Serialize};

/// A loop as `--parts-loops` takes it: its rings alone, or with the joint it alone is joined by.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum Looped {
    Rings(Vec<Vec<Vec3>>),
    Joined {
        rings: Vec<Vec<Vec3>>,
        joints: Joints,
    },
}

/// What `--parts-loops` cuts along, and each loop's own joint where it has one.
pub type Drawn = (PartCuts, Vec<Option<Joints>>);

/// The loops in `given`, a JSON list or the file holding one, each own joint on a resin whose
/// offsets open a fit by `drift`.
pub fn read(given: &str, drift: Drift) -> Result<Drawn> {
    let inline = given.trim_start().starts_with('[');
    let text = if inline {
        given.to_owned()
    } else {
        std::fs::read_to_string(given).with_context(|| format!("reading the loops in {given}"))?
    };
    let looped: Vec<Looped> = serde_json::from_str(&text).with_context(|| {
        if inline {
            "reading the loops given".to_owned()
        } else {
            format!("reading the loops in {given}")
        }
    })?;
    Ok(drawn(looped, drift))
}

fn drawn(looped: Vec<Looped>, drift: Drift) -> Drawn {
    let ring = |points| CutLine {
        points,
        shape: LineShape::Loop,
    };
    let (loops, own_joints) = (looped.into_iter())
        .map(|looped| match looped {
            Looped::Rings(rings) => (rings, None),
            Looped::Joined { rings, joints } => (rings, Some(Joints { drift, ..joints })),
        })
        .map(|(rings, own)| (rings.into_iter().map(ring).collect(), own))
        .unzip();
    (PartCuts::Drawn { loops }, own_joints)
}

/// `loops` written to `path` as `--parts-loops` takes them.
pub fn write(path: &Path, loops: &[Vec<CutLine>]) -> Result<()> {
    let looped: Vec<Looped> = (loops.iter())
        .map(|rings| Looped::Rings(rings.iter().map(|ring| ring.points.clone()).collect()))
        .collect();
    core_pipeline::replace_with(path, serde_json::to_string(&looped)?)
        .with_context(|| format!("writing the loops to {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRIFT: Drift = Drift {
        hole_mm: 0.05,
        fit_mm: 0.1,
    };

    #[test]
    fn a_loop_with_a_joint_is_joined_by_it_on_the_resin_given() {
        let given = r#"[[[[0,0,0],[1,0,0],[0,1,0]]],
            {"rings": [[[0,0,5],[1,0,5],[0,1,5]]], "joints": {"kind": "pins", "at": [[0.2,0.2,5]]}}]"#;
        let (cuts, own) = read(given, DRIFT).expect("the JSON is well formed");
        let PartCuts::Drawn { loops } = cuts else {
            panic!("given loops are drawn: {cuts:?}");
        };
        assert_eq!(loops.len(), 2, "both loops are cut");
        assert!(
            own[0].is_none(),
            "the first loop takes the joint every cut has"
        );
        let joined = own[1].as_ref().expect("the second has its own");
        assert_eq!(
            joined.at,
            vec![Vec3::new(0.2, 0.2, 5.0)],
            "its fixings stand where put"
        );
        assert_eq!(
            joined.drift, DRIFT,
            "and fit the resin, whatever the file says"
        );
    }

    #[test]
    fn loops_written_are_read_back_the_same() {
        let ring = |z: f32| CutLine {
            points: vec![
                Vec3::new(0.0, 0.0, z),
                Vec3::new(1.0, 0.0, z),
                Vec3::new(0.0, 1.0, z),
            ],
            shape: LineShape::Loop,
        };
        let loops = vec![vec![ring(0.0)], vec![ring(5.0)]];
        let path = std::env::temp_dir().join(format!("parts-loops-{}.json", std::process::id()));
        write(&path, &loops).expect("the temporary folder takes a file");
        let (cuts, own) = read(&path.display().to_string(), DRIFT).expect("written, it reads");
        let _ = std::fs::remove_file(&path);
        assert_eq!(cuts, PartCuts::Drawn { loops });
        assert!(
            own.iter().all(Option::is_none),
            "no loop has a joint of its own"
        );
    }

    #[test]
    fn a_file_that_is_not_there_says_so() {
        let error = read("/no/such/loops.json", DRIFT).expect_err("there is nothing to read");
        assert!(
            error.downcast_ref::<std::io::Error>().is_some(),
            "{error:#}"
        );
    }
}
