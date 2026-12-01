use std::path::PathBuf;

use anyhow::{Context, Result};
use core_joint::Drift;
use core_samples::{JOINT_GAUGE, TestPrint, joint_gauge};

use crate::commands::GlobalArgs;
use crate::exit::Exit;
use crate::joint_args::{Joint, JointArgs};
use crate::json;

#[derive(clap::Args, Debug)]
pub struct TestPrintCommand {
    /// Which test print, as the window's start page offers them.
    #[arg(value_enum)]
    pub print: Printed,
    /// Where the STL goes: a file, or a directory it takes its own name in. The current
    /// directory when absent.
    #[arg(short, long, value_name = "PATH")]
    pub output: Option<PathBuf>,
    /// The joint the joint gauge is of.
    #[arg(long, value_enum, default_value = "dowels")]
    pub joint: Joint,
    #[command(flatten)]
    pub joint_sizes: JointArgs,
}

/// The test prints by the names the command line takes.
#[derive(clap::ValueEnum, Clone, Copy, Debug)]
pub enum Printed {
    /// Spikes, ledges and pillars: the finest detail that prints.
    Detail,
    /// Pins, fins, slots and holes from fine to coarse: under- or overexposed.
    Exposure,
    /// Faces at each angle: the finish a surface takes.
    Surface,
    /// A hole and pins at each clearance: what fits.
    Fit,
    /// A cut's joint at each clearance from 0 to 0.2 mm, as --joint and its flags set it: which
    /// clearance fits.
    Joint,
}

impl Printed {
    /// The print of the start page it is; none for the joint gauge, built from the flags.
    fn kept(self) -> Option<TestPrint> {
        Some(match self {
            Self::Detail => TestPrint::Detail,
            Self::Exposure => TestPrint::Exposure,
            Self::Surface => TestPrint::Surface,
            Self::Fit => TestPrint::Fit,
            Self::Joint => return None,
        })
    }
}

impl TestPrintCommand {
    pub fn run(&self, global: &GlobalArgs) -> Result<Exit> {
        let (name, file, mesh) = match self.print.kept() {
            Some(print) => (print.name(), print.file(), print.build()),
            None => {
                let joints = self.joint_sizes.joints(Some(self.joint), Drift::default());
                let gauge = joint_gauge(&joints).context("cannot build the joint gauge")?;
                ("joint", JOINT_GAUGE, gauge)
            }
        };
        let path = match &self.output {
            Some(path) if path.is_dir() => path.join(file),
            Some(path) => path.clone(),
            None => PathBuf::from(file),
        };
        let bytes = core_samples::stl(&mesh);
        std::fs::write(&path, bytes).with_context(|| format!("cannot write {}", path.display()))?;
        if global.json {
            json::print(&serde_json::json!({ "print": name, "path": path }))?;
        } else if !global.quiet {
            println!("Wrote the {} test print to {}", name, path.display());
        }
        Ok(Exit::Success)
    }
}
