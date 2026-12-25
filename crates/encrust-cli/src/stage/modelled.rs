//! The modelling flags as edits of the plate, in the order they shape: combine, label, cut
//! across a plane, along a line or into parts, then split or part-off (ADR 0312, 0458).

use anyhow::{Context, Result, anyhow, bail};
use core_document::{Applied, ApplyError, Report};
use core_edit::{CutLine, Edit, ObjectId, PartCuts};
use core_geometry::{Plane, Vec3};
use core_joint::{Drift, Joints};
use printer_profiles::PrinterProfile;

use super::document::{Staging, said};
use super::joint;
use super::placed::centre;
use crate::exit::Stop;
use crate::hollowing::cavity_through;
use crate::modelling::{ModelArgs, Op};
use crate::parts_loops::{self, Drawn};
use crate::pipeline::Watch;

/// Combines, centres the one model that makes where `centred` names the printer's plate, then
/// labels, cuts and parts the plate's objects as `args` ask, a joint on a resin whose offsets
/// open a fit by `drift`.
pub(super) fn modelled(
    staging: &mut Staging,
    (args, drift): (&ModelArgs, Drift),
    centred: Option<Option<&PrinterProfile>>,
    watch: &Watch,
) -> Result<()> {
    let (talk, stop) = (watch.talk, watch.stop);
    let joints = args.joints(drift);
    if let Some(op) = args.combine {
        combine(staging, op, (talk, stop))?;
        if let Some(printer) = centred {
            for id in staging.every_target() {
                centre(staging, id, printer, watch)?;
            }
        }
    }
    if let Some(text) = &args.label {
        for id in staging.every_target() {
            label(staging, id, text, args, (talk, stop))?;
        }
    }
    if let Some(plane) = args.plane_cut() {
        for id in staging.every_target() {
            cut(staging, id, plane, (args, &joints), (talk, stop))?;
        }
    }
    if let Some(line) = args.line() {
        for id in staging.every_target() {
            cut_along(staging, id, &line, (args, &joints), (talk, stop))?;
        }
    }
    if let Some((cuts, own_joints)) = part_cuts(args, drift)? {
        if !joints.at.is_empty() {
            bail!(
                "--joint-at places the fixings of one cut; a loop of --parts-loops takes its own"
            );
        }
        let targets = staging.every_target();
        if args.parts_loops_out.is_some() && targets.len() > 1 {
            bail!(
                "--parts-loops-out writes the loops of one model, and there are {}",
                targets.len()
            );
        }
        for id in targets {
            let cuts = written_out(staging, id, cuts.clone(), args, watch)?;
            into_parts(staging, id, (&cuts, &joints, &own_joints), (talk, stop))?;
        }
    }
    for id in staging.every_target() {
        part(staging, id, args, (talk, stop))?;
    }
    Ok(())
}

fn combine(staging: &mut Staging, op: Op, (talk, stop): (bool, &Stop)) -> Result<()> {
    let objects = staging.every_target();
    if objects.len() < 2 {
        bail!("--combine takes two models or more, got {}", objects.len());
    }
    let edit = Edit::Combine {
        objects: objects.clone(),
        op: op.into(),
        toward: None,
    };
    let applied = (staging.apply(&edit, objects[0], stop))
        .map_err(|error| match error {
            ApplyError::NotSolid(_) => anyhow!("a model is not a closed solid"),
            other => said(other),
        })
        .context("combining the models")?;
    if talk && let Report::Combined { voxel_mm, cavity } = applied.report {
        match voxel_mm {
            None => println!("Combined {} models", objects.len()),
            Some(voxel_mm) => println!(
                "Combined {} models on a {voxel_mm:.2} mm lattice, as one is not a closed solid",
                objects.len()
            ),
        }
        if let Some(cavity) = cavity {
            println!("{}", cavity_through(cavity));
        }
        println!();
    }
    Ok(())
}

fn label(
    staging: &mut Staging,
    object: ObjectId,
    text: &str,
    args: &ModelArgs,
    (talk, stop): (bool, &Stop),
) -> Result<()> {
    let at_mm = args.label_at.context("--label needs --label-at")?;
    let edit = Edit::Label {
        object,
        text: text.to_owned(),
        at_mm,
        height_mm: Some(args.label_height),
        depth_mm: Some(args.label_depth),
        raised: !args.label_sunk,
        follow_surface: args.label_follow,
        angle_deg: args.label_angle,
        font: args.label_font.clone(),
    };
    let applied = (staging.apply(&edit, object, stop))
        .map_err(|error| match error {
            ApplyError::NoSurface(_) => anyhow!("the model has no surface near --label-at"),
            ApplyError::NotSolid(_) => anyhow!("the model is not a closed solid"),
            ApplyError::BadFont {
                path: Some(path), ..
            } => anyhow!("cannot read the font {}", path.display()),
            other => said(other),
        })
        .context("writing the label")?;
    if talk {
        println!("Labelled with {text:?} at {at_mm}");
        if let Report::Labelled {
            cavity: Some(cavity),
        } = applied.report
        {
            println!("{}", cavity_through(cavity));
        }
        println!();
    }
    Ok(())
}

fn cut(
    staging: &mut Staging,
    object: ObjectId,
    plane: Plane,
    (args, joints): (&ModelArgs, &Joints),
    (talk, stop): (bool, &Stop),
) -> Result<()> {
    let edit = Edit::Cut {
        object,
        normal: plane.normal,
        at_mm: plane.offset_mm(),
        keep: args.keep.into(),
        joints: joints.clone(),
        lay_flat: !args.cut_upright,
    };
    let applied = staging
        .apply(&edit, object, stop)
        .map_err(|error| match error {
            ApplyError::Missed(_) => anyhow!("the cut plane misses the model"),
            other => said(other),
        })?;
    told_cut(staging, &applied, talk)
}

/// Stops where the joint asked for could not be built, and says what the cut did and what of
/// its joint is not as asked.
fn told_cut(staging: &mut Staging, applied: &Applied, talk: bool) -> Result<()> {
    let Report::Cut {
        open_loops,
        fit,
        unjoined,
        ..
    } = &applied.report
    else {
        return Ok(());
    };
    if let Some(reason) = unjoined {
        bail!("the joint could not be built into the halves: {reason}");
    }
    if talk {
        let placed = fit.placed;
        println!("Cut: {placed} fixings, {open_loops} open loops left uncapped");
        for note in joint::notes(fit) {
            println!("  {note}");
        }
        println!();
    }
    staging.cuts.note(applied);
    Ok(())
}

fn cut_along(
    staging: &mut Staging,
    object: ObjectId,
    line: &CutLine,
    (args, joints): (&ModelArgs, &Joints),
    (talk, stop): (bool, &Stop),
) -> Result<()> {
    let edit = Edit::CutAlong {
        object,
        line: line.clone(),
        keep: args.keep.into(),
        joints: joints.clone(),
        lay_flat: !args.cut_upright,
    };
    let applied = (staging.apply(&edit, object, stop))
        .map_err(|error| match error {
            ApplyError::LineMissed(_) => {
                anyhow!("the line leaves nothing of the model on one side")
            }
            ApplyError::NotSolid(_) => anyhow!("the model is not a closed solid"),
            other => said(other),
        })
        .context("cutting along the line")?;
    if talk {
        println!("Cut along a line of {} points", line.points.len());
    }
    told_cut(staging, &applied, talk)
}

/// What `--parts` or `--parts-loops` cuts the models into parts along, if either is given,
/// with each loop's own joint on a resin whose offsets open a fit by `drift`.
fn part_cuts(args: &ModelArgs, drift: Drift) -> Result<Option<Drawn>> {
    if let Some(precision) = args.parts {
        return Ok(Some((PartCuts::Found { precision }, Vec::new())));
    }
    (args.parts_loops.as_deref())
        .map(|given| parts_loops::read(given, drift))
        .transpose()
}

/// `cuts`, the loops `--parts` finds on `object` written where `--parts-loops-out` asks and
/// then cut along as given, so the model is painted once.
fn written_out(
    staging: &Staging,
    object: ObjectId,
    cuts: PartCuts,
    args: &ModelArgs,
    watch: &Watch,
) -> Result<PartCuts> {
    let (Some(path), PartCuts::Found { precision }) = (&args.parts_loops_out, &cuts) else {
        return Ok(cuts);
    };
    let loops = (staging.loops_of(object, *precision, watch.stop))
        .map_err(said)
        .context("painting the model into parts")?;
    (watch.held).hold_text(path, &parts_loops::text_of(&loops)?)?;
    Ok(PartCuts::Drawn { loops })
}

fn into_parts(
    staging: &mut Staging,
    object: ObjectId,
    (cuts, joints, own_joints): (&PartCuts, &Joints, &[Option<Joints>]),
    (talk, stop): (bool, &Stop),
) -> Result<()> {
    let edit = Edit::Parts {
        object,
        cuts: cuts.clone(),
        joints: joints.clone(),
        own_joints: own_joints.to_vec(),
    };
    let applied = (staging.apply(&edit, object, stop))
        .map_err(|error| match error {
            ApplyError::NoParts(_) => {
                anyhow!("the model comes to one part at this precision: no loop cuts it")
            }
            ApplyError::NotSolid(_) => anyhow!("the model is not a closed solid"),
            other => said(other),
        })
        .context("cutting the model into parts")?;
    staging.cuts.note(&applied);
    if talk {
        told_parts(&applied.report);
    }
    Ok(())
}

fn told_parts(report: &Report) {
    let Report::Parts {
        parts,
        placed,
        unjoined,
        short,
        failed,
        ..
    } = report
    else {
        return;
    };
    println!("Cut into {parts} parts: {placed} fixings");
    if *unjoined > 0 {
        println!("  {unjoined} seams left plain, the joint not fitting them");
    }
    if *short > 0 {
        println!("  {short} seams with fewer or smaller fixings than asked");
    }
    if !failed.is_empty() {
        let numbers: Vec<String> = failed.iter().map(|at| (at + 1).to_string()).collect();
        println!(
            "  loops {} cut nothing, their parts left joined",
            numbers.join(", ")
        );
    }
    println!();
}

fn part(
    staging: &mut Staging,
    object: ObjectId,
    args: &ModelArgs,
    (talk, stop): (bool, &Stop),
) -> Result<()> {
    if let Some(at_mm) = args.part_off {
        return part_off(staging, object, at_mm, (talk, stop));
    }
    if !args.split {
        return Ok(());
    }
    let edit = Edit::Split {
        object,
        smallest_mm3: Some(args.split_smallest),
    };
    let applied = staging.apply(&edit, object, stop).map_err(said)?;
    if talk
        && let Report::Split {
            parts,
            joined,
            dropped,
        } = applied.report
    {
        println!("Split into {parts} parts: {joined} scraps joined, {dropped} dropped\n");
    }
    Ok(())
}

fn part_off(
    staging: &mut Staging,
    object: ObjectId,
    at_mm: Vec3,
    (talk, stop): (bool, &Stop),
) -> Result<()> {
    let edit = Edit::PartOff { object, at_mm };
    (staging.apply(&edit, object, stop))
        .map_err(|error| match error {
            ApplyError::NoNeck(_) => anyhow!("there is no narrow join to cut at from this point"),
            other => said(other),
        })
        .context("cutting the part off")?;
    if talk {
        println!("Cut the part at {at_mm} off where it joins the rest\n");
    }
    Ok(())
}
