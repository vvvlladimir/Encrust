//! Supports from the command line, the window's sequence without hand placement: find contacts,
//! columns, trunks, mesh, merge, and Merge into one by points. See `docs/design/supports.md`.

use std::fmt;

use anyhow::Result;
use core_document::Report;
use core_geometry::{Scalar, Vec3};
use core_supports::Unstood;

use crate::hollowing::point;

/// The points one `--merge-supports` names supports by, plate mm: two or more.
#[derive(Debug, Clone, PartialEq)]
pub struct MergePoints(pub Vec<Vec3>);

/// `X,Y,Z;X,Y,Z…` as the points of one merge.
pub fn merge_points(text: &str) -> Result<MergePoints, String> {
    let points = text.split(';').map(point).collect::<Result<Vec<_>, _>>()?;
    if points.len() < 2 {
        return Err(format!("a merge names two supports or more, got {text:?}"));
    }
    Ok(MergePoints(points))
}

/// What a supports edit grew, as its [`Report::Supported`] says it.
pub struct SupportsGrown {
    pub trees: usize,
    pub contacts: Vec<Vec3>,
    pub standing: usize,
    pub unheld: Vec<(Vec3, Unstood)>,
    pub crowded: Vec<Vec3>,
}

impl SupportsGrown {
    /// What `report` says was grown; `None` of any other edit's.
    pub fn of(report: Report) -> Option<Self> {
        let Report::Supported {
            trees,
            contacts_mm: contacts,
            standing,
            unheld,
            crowded_mm: crowded,
            ..
        } = report
        else {
            return None;
        };
        Some(Self {
            trees,
            contacts,
            standing,
            unheld,
            crowded,
        })
    }
}

/// What automatic placement put under one model.
pub struct SupportReport {
    /// How far the model was stood off the plate to make room, millimetres; zero for one
    /// that already stood clear of it.
    pub lifted_mm: Scalar,
    /// Where each contact touches the model, plate coordinates, millimetres.
    pub contacts: Vec<Vec3>,
    pub standing: usize,
    /// The contacts the run found but could not stand a column under, plate millimetres,
    /// each with why.
    pub unheld: Vec<(Vec3, Unstood)>,
    /// The contacts of supports nearer the model beside them than their clearance, plate mm.
    pub crowded: Vec<Vec3>,
    pub trees: usize,
    pub faces: usize,
    /// The resin they were made on, where the plate prints another (ADR 0500).
    pub made_for_resin: Option<String>,
}

impl SupportReport {
    /// How many contacts the run found but could not stand a column under.
    pub fn unsupported(&self) -> usize {
        self.unheld.len()
    }
}

impl fmt::Display for SupportReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Supports")?;
        if self.lifted_mm > 0.0 {
            writeln!(f, "  lifted         {:.2} mm", self.lifted_mm)?;
        }
        writeln!(f, "  contacts       {}", self.contacts.len())?;
        writeln!(f, "  standing       {}", self.standing)?;
        writeln!(f, "  trunks         {}", self.trees)?;
        writeln!(f, "  triangles      {}", self.faces)?;
        if let Some(resin) = &self.made_for_resin {
            writeln!(f, "  made for       {resin}, not the plate's resin")?;
        }
        if self.unsupported() > 0 {
            writeln!(f, "  no room for    {}", self.unsupported())?;
        }
        for why in [Unstood::HeadBlocked, Unstood::FacesUp, Unstood::NoGround] {
            let count = self.unheld.iter().filter(|(_, lost)| *lost == why).count();
            if count > 0 {
                writeln!(f, "    {:<13}{count}", why_named(why).replace('-', " "))?;
            }
        }
        if !self.crowded.is_empty() {
            writeln!(f, "  under clearance {}", self.crowded.len())?;
        }
        writeln!(f)
    }
}

/// How the report names why a contact has no support, in the terminal and in `--json`.
pub fn why_named(why: Unstood) -> &'static str {
    match why {
        Unstood::HeadBlocked => "head-blocked",
        Unstood::FacesUp => "faces-up",
        Unstood::NoGround => "no-ground",
    }
}

impl SupportReport {
    /// What `other`, stood beside these on the same model, adds to them.
    pub fn add(&mut self, other: Self) {
        self.contacts.extend(other.contacts);
        self.standing += other.standing;
        self.unheld.extend(other.unheld);
        self.crowded.extend(other.crowded);
        self.trees += other.trees;
        self.faces += other.faces;
    }
}
