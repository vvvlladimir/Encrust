//! A bench for joints on a model cut into parts: each seam's time to read and what it takes of
//! a joint — how many fixings, how wide and long, and why a seam takes none. See
//! `docs/design/joints.md`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use core_document::{CutModel, CutSeams, found_loops, joinable_parts, parts_mesh};
use core_edit::{CutLine, ObjectId, PartsPrecision};
use core_geometry::Transform;
use core_joint::{Joinable, JointKind, Joints, Profile};
use core_mesh_io::loader_for_extension;
use core_volume::Cancel;

fn main() -> Result<()> {
    let mut paths = Vec::new();
    let mut kind = JointKind::Frustum;
    let mut per_piece = 1;
    let mut fixed = None;
    let mut precision = PartsPrecision::Middle;
    let mut moved = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--pins" => kind = JointKind::Pins,
            "--dowels" => kind = JointKind::Dowels,
            "--per-piece" => {
                per_piece = args.next().context("--per-piece N")?.parse()?;
            }
            "--low" => precision = PartsPrecision::Low,
            "--high" => precision = PartsPrecision::High,
            "--moved" => moved = true,
            "--fixed" => {
                let size = args.next().context("--fixed D:L")?;
                let (diameter, length) = size.split_once(':').context("--fixed D:L")?;
                fixed = Some((diameter.parse()?, length.parse()?));
            }
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    if paths.is_empty() {
        bail!(
            "joint-lab model.stl [more] [--pins|--dowels] [--per-piece N] [--fixed D:L] [--low|--high] [--moved]"
        );
    }
    let mut joints = asked(kind, per_piece);
    if let Some((diameter_mm, length_mm)) = fixed {
        for pegs in [&mut joints.pegs, &mut joints.frustum.pegs] {
            (pegs.auto_size, pegs.diameter_mm, pegs.length_mm) = (false, diameter_mm, length_mm);
        }
    }
    for path in &paths {
        run(path, &joints, precision, moved)?;
    }
    Ok(())
}

/// The window's defaults for `kind`, sized from the face, as the Joints step opens.
fn asked(kind: JointKind, per_piece: u32) -> Joints {
    let mut joints = Joints {
        kind: Some(kind),
        ..Joints::default()
    };
    joints.pegs.per_piece = per_piece;
    joints.frustum.pegs.per_piece = per_piece;
    joints.frustum.pegs.profile = Profile::Hexagon;
    joints
}

fn run(path: &Path, joints: &Joints, precision: PartsPrecision, moved: bool) -> Result<()> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("stl");
    let mesh = loader_for_extension(extension)?
        .load(path)
        .with_context(|| format!("reading {}", path.display()))?
        .mesh;
    println!("\n== {} ({} faces)", path.display(), mesh.faces.len());
    let model = CutModel {
        printed: Arc::new(mesh),
        cuts: None,
        solid: None,
        transform: Transform::default(),
    };
    let id = ObjectId(1);
    let started = Instant::now();
    let printed = parts_mesh(&model, id)?;
    let loops = found_loops(&printed, precision, Cancel::never(), id)?;
    println!(
        "painted: {} loops in {:.2} s",
        loops.len(),
        started.elapsed().as_secs_f64()
    );
    let started = Instant::now();
    let cut = joinable_parts(&model, &loops, &CutSeams::default(), Cancel::never(), id)?;
    println!("cut: {:.2} s", started.elapsed().as_secs_f64());
    if moved {
        cut_again_moved(&model, &loops, &cut, id)?;
    }
    let seams = cut.seams;
    let mut total = 0.0;
    let mut joined = 0;
    for (at, seam) in seams.iter().enumerate() {
        let line = match seam {
            None => "cuts nothing".to_owned(),
            Some(Err(error)) => format!("plain: {error}"),
            Some(Ok(seam)) => {
                let (line, seconds, placed) = read(seam, joints);
                total += seconds;
                joined += usize::from(placed);
                line
            }
        };
        println!("  cut {:>2}: {line}", at + 1);
    }
    println!("joined {joined} of {}, read in {total:.2} s", seams.len());
    Ok(())
}

/// One seam read for `joints`: what it takes, the seconds it took, and whether anything went in.
fn read(seam: &Joinable, joints: &Joints) -> (String, f64, bool) {
    let face = seam
        .face()
        .aabb()
        .map_or(0.0, |aabb| aabb.extents().max_element());
    let started = Instant::now();
    let fit = seam.fit(joints);
    let seconds = started.elapsed().as_secs_f64();
    let again = Instant::now();
    _ = seam.fit(joints);
    let again = again.elapsed().as_secs_f64();
    let Ok((fit, _)) = fit else {
        return (format!("refused {fit:?}"), seconds, false);
    };
    let size: Vec<String> = (fit.spots.iter())
        .filter_map(|spot| spot.size_mm)
        .map(|[diameter, length]| format!("{diameter:.1}x{length:.1}"))
        .collect();
    let size = size.join(" ");
    let mut changes: Vec<String> = fit.changes.iter().map(ToString::to_string).collect();
    changes.extend(
        (fit.spots.iter())
            .filter_map(|spot| spot.refused)
            .map(|why| format!("refused: {why}")),
    );
    changes.extend(fit.most.iter().map(|most| format!("most: {most}")));
    let line = format!(
        "{:.3} s, again {again:.3} s  face {face:5.1} mm  placed {}/{} bare {}  d x L {size}  {}",
        seconds,
        fit.placed,
        fit.asked,
        fit.bare,
        changes.join("; ")
    );
    (line, seconds, fit.placed > 0)
}

/// Each loop moved in turn, as a drag that ends where it began does, and cut again after `cut`.
fn cut_again_moved(
    model: &CutModel,
    loops: &[Vec<CutLine>],
    cut: &CutSeams,
    id: ObjectId,
) -> Result<()> {
    for at in 0..loops.len() {
        let mut moved = loops.to_vec();
        if let Some(ring) = moved[at].first_mut() {
            ring.points.rotate_left(1);
        }
        let started = Instant::now();
        joinable_parts(model, &moved, cut, Cancel::never(), id)?;
        println!(
            "  moved {:>2}: cut again in {:.2} s",
            at + 1,
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}
