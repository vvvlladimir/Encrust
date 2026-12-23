//! What a number typed on the command line has to be.

use std::str::FromStr;

/// A number, never `nan` or an infinity: either would reach the geometry as if it were a size.
pub(crate) fn finite(text: &str) -> Result<f32, String> {
    (f32::from_str(text.trim()).ok())
        .filter(|value| value.is_finite())
        .ok_or_else(|| format!("{text:?} is not a number"))
}

/// A size, time or speed that means nothing at zero.
pub(crate) fn positive(text: &str) -> Result<f32, String> {
    let value = finite(text)?;
    (value > 0.0)
        .then_some(value)
        .ok_or_else(|| format!("{text} is not a number above zero"))
}

/// A distance or wait that may be none at all.
pub(crate) fn not_negative(text: &str) -> Result<f32, String> {
    let value = finite(text)?;
    (value >= 0.0)
        .then_some(value)
        .ok_or_else(|| format!("{text} is below zero"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cli;
    use clap::error::ErrorKind;
    use clap::{Arg, Command, CommandFactory};
    use std::any::TypeId;

    #[test]
    fn a_number_is_finite_and_on_the_side_of_zero_asked_for() {
        assert_eq!(finite(" -2.5 "), Ok(-2.5));
        for text in ["nan", "NaN", "inf", "-infinity", "1e99", "", "2,5"] {
            assert!(finite(text).is_err(), "{text:?} was taken");
            assert!(positive(text).is_err(), "{text:?} was taken");
            assert!(not_negative(text).is_err(), "{text:?} was taken");
        }
        assert!(positive("0").is_err());
        assert_eq!(not_negative("0"), Ok(0.0));
        assert!(not_negative("-1").is_err());
    }

    /// Every flag of `command` and below that takes one plain number, with its command.
    fn number_flags(command: &Command) -> Vec<(String, Arg)> {
        let own = (command.get_arguments())
            .filter(|arg| arg.get_value_parser().type_id() == TypeId::of::<f32>())
            .map(|arg| (command.get_name().to_owned(), arg.clone()));
        let below = command.get_subcommands().flat_map(number_flags);
        own.chain(below).collect()
    }

    #[test]
    fn no_number_flag_takes_what_is_not_a_number() {
        let flags = number_flags(&Cli::command());
        assert!(flags.len() > 30, "only {} flags found", flags.len());
        for (command, flag) in flags {
            let long = flag.get_long().expect("a number is given by a flag");
            let parser = flag.get_value_parser().clone();
            let alone =
                Command::new("alone").arg(Arg::new("number").long("number").value_parser(parser));
            let refused = alone.try_get_matches_from(["alone", "--number=nan"]);
            assert_eq!(
                refused.map_err(|error| error.kind()).err(),
                Some(ErrorKind::ValueValidation),
                "{command} --{long} takes nan"
            );
        }
    }
}
