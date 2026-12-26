//! The `encrust` command line: subcommands, flags and the runs they drive, testable in process.
//! `main.rs` is argument parsing, Ctrl-C and an exit code. Worked examples: `docs/cli.md`.

mod args;
mod batch;
mod commands;
mod config;
mod diagnose;
mod edits;
mod estimate;
mod exit;
mod fixes;
mod hollowing;
mod joint_args;
mod json;
mod keep_solid;
mod kept_poses;
mod meeting;
mod modelling;
mod numbers;
mod outputs;
mod parts_loops;
mod placing;
mod plate_edits;
mod plate_file;
mod plate_objects;
mod png_stack;
mod progress;
mod project;
mod raster_report;
mod recipe;
mod resin_set;
mod slice_report;
mod sliced_file;
mod sliced_read;
mod spent;
mod stack;
mod stage;
mod stats;
mod steps;
mod supports;

pub mod pipeline;
pub mod profiles;
pub mod report;
pub mod score;

pub use commands::{Cli, Command, GlobalArgs, init_tracing, run};
pub use config::{parse_from, usage_error};
pub use exit::{Cancelled, Exit, Stop, exit_code, until_the_pipe_closes};
pub use json::{SCHEMA, error as json_error};
pub use steps::Steps;
pub use supports::SupportReport;
