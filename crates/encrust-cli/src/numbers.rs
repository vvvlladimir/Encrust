//! What a number typed on the command line has to be.

use std::ops::RangeInclusive;
use std::str::FromStr;

/// The most a number on the command line may be, either side of zero: 100 m, or over a day in
/// seconds. Past it a size overflows the grids it is laid on.
const MOST: f32 = 100_000.0;

/// A number, never `nan` or an infinity: either would reach the geometry as if it were a size.
pub(crate) fn finite(text: &str) -> Result<f32, String> {
    let value = f32::from_str(text.trim()).map_err(|_| format!("{text:?} is not a number"))?;
    check_finite(value)
}

/// `value`, read out of a file, held to what [`finite`] takes on the command line.
pub(crate) fn check_finite(value: f32) -> Result<f32, String> {
    if !value.is_finite() {
        return Err(format!("{value} is not a number"));
    }
    if value.abs() > MOST {
        return Err(format!(
            "{value} is past {MOST}, the most a number here may be"
        ));
    }
    Ok(value)
}

/// A number of `range`, which the window's field for the same setting keeps to.
pub(crate) fn within(
    range: RangeInclusive<f32>,
) -> impl Fn(&str) -> Result<f32, String> + Clone + Send + Sync + 'static {
    move |text| check_within(finite(text)?, &range)
}

/// `value`, read out of a file, held to what [`within`] takes on the command line.
pub(crate) fn check_within(value: f32, range: &RangeInclusive<f32>) -> Result<f32, String> {
    if range.contains(&value) {
        return Ok(value);
    }
    Err(format!(
        "{value} is not from {} to {}",
        range.start(),
        range.end()
    ))
}

/// A count of bottom or transition layers.
pub(crate) fn layers<N: TryFrom<u32>>(text: &str) -> Result<N, String> {
    let range = printer_profiles::ranges::BLOCK_LAYERS;
    (u32::from_str(text.trim()).ok())
        .filter(|layers| range.contains(layers))
        .and_then(|layers| N::try_from(layers).ok())
        .ok_or_else(|| {
            format!(
                "{text} is not a count from {} to {}",
                range.start(),
                range.end()
            )
        })
}

/// A share of a whole, 0 to 1.
pub(crate) fn share(text: &str) -> Result<f32, String> {
    within(0.0..=1.0)(text)
}

/// A size, time or speed that means nothing at zero.
pub(crate) fn positive(text: &str) -> Result<f32, String> {
    check_positive(finite(text)?)
}

/// `value`, read out of a file, held to what [`positive`] takes on the command line.
pub(crate) fn check_positive(value: f32) -> Result<f32, String> {
    let value = check_finite(value)?;
    (value > 0.0)
        .then_some(value)
        .ok_or_else(|| format!("{value} is not a number above zero"))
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

    #[test]
    fn a_number_past_any_size_is_refused() {
        assert_eq!(finite("100000"), Ok(MOST));
        assert!(finite("1e30").is_err());
        assert!(finite("-1e30").is_err());
    }

    #[test]
    fn a_number_of_a_range_is_held_to_both_its_ends() {
        let wall = within(0.5..=2.0);
        assert_eq!((wall("0.5"), wall("2")), (Ok(0.5), Ok(2.0)));
        assert!(wall("0.4").is_err() && wall("2.1").is_err());
        assert_eq!(layers::<u16>("200"), Ok(200));
        assert!(layers::<u16>("201").is_err() && layers::<u32>("-1").is_err());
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
