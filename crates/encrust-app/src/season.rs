//! What the time and the place decorate the start page with; see `docs/design/snow.md`.

use jiff::civil::Date;

use crate::ui::{Garland, Snow};

/// Zones whose every place has a northern winter, by how their names begin.
const SNOWY_REGIONS: [&str; 7] = [
    "Europe/",
    "Arctic/",
    "US/",
    "Canada/",
    "America/Indiana/",
    "America/Kentucky/",
    "America/North_Dakota/",
];

/// The snowy zones of the regions that also hold warm ones, and old names some systems keep.
const SNOWY_ZONES: &str = "\
    America/Adak America/Anchorage America/Atikokan America/Blanc-Sablon America/Boise \
    America/Cambridge_Bay America/Chicago America/Coral_Harbour America/Creston \
    America/Danmarkshavn America/Dawson America/Dawson_Creek America/Denver America/Detroit \
    America/Edmonton America/Fort_Nelson America/Fort_Wayne America/Glace_Bay America/Godthab \
    America/Goose_Bay America/Halifax America/Indianapolis America/Inuvik America/Iqaluit \
    America/Juneau America/Knox_IN America/Los_Angeles America/Louisville America/Menominee \
    America/Metlakatla America/Miquelon America/Moncton America/Montreal America/New_York \
    America/Nipigon America/Nome America/Nuuk America/Pangnirtung America/Rainy_River \
    America/Rankin_Inlet America/Regina America/Resolute America/Scoresbysund America/Shiprock \
    America/Sitka America/St_Johns America/Swift_Current America/Thule America/Thunder_Bay \
    America/Toronto America/Vancouver America/Whitehorse America/Winnipeg America/Yakutat \
    America/Yellowknife \
    Asia/Almaty Asia/Anadyr Asia/Aqtau Asia/Aqtobe Asia/Ashgabat Asia/Ashkhabad Asia/Atyrau \
    Asia/Baku Asia/Barnaul Asia/Bishkek Asia/Chita Asia/Choibalsan Asia/Chongqing \
    Asia/Chungking Asia/Dushanbe Asia/Harbin Asia/Hovd Asia/Irkutsk Asia/Istanbul Asia/Kabul \
    Asia/Kamchatka Asia/Kashgar Asia/Khandyga Asia/Krasnoyarsk Asia/Magadan Asia/Novokuznetsk \
    Asia/Novosibirsk Asia/Omsk Asia/Oral Asia/Pyongyang Asia/Qostanay Asia/Qyzylorda \
    Asia/Sakhalin Asia/Samarkand Asia/Seoul Asia/Shanghai Asia/Srednekolymsk Asia/Tashkent \
    Asia/Tbilisi Asia/Tehran Asia/Tokyo Asia/Tomsk Asia/Ulaanbaatar Asia/Ulan_Bator \
    Asia/Urumqi Asia/Ust-Nera Asia/Vladivostok Asia/Yakutsk Asia/Yekaterinburg Asia/Yerevan \
    Atlantic/Faeroe Atlantic/Faroe Atlantic/Jan_Mayen Atlantic/Reykjavik \
    CET CST6CDT EET EST5EDT Eire GB Iceland Iran Japan MET MST7MDT Navajo PRC PST8PDT Poland \
    ROK Turkey W-SU";

/// The start page's decorations, each there in its days.
#[derive(Default)]
pub struct Season {
    pub snow: Option<Snow>,
    pub garland: Option<Garland>,
}

impl Season {
    /// Today's, by this computer's own clock and time zone. Lights hang everywhere, snow
    /// only where the winter has it.
    pub fn now() -> Self {
        let now = jiff::ZonedDateTime::now();
        let snowy = now.time_zone().iana_name().is_some_and(has_snowy_winter);
        Self {
            snow: (snowy && is_winter(now.date())).then(Snow::default),
            garland: is_new_year(now.date()).then(Garland::default),
        }
    }

    /// Whether today has anything to show at all; under *Reduce motion* snow is not drawn.
    pub fn is_any(&self, reduced: bool) -> bool {
        (self.snow.is_some() && !reduced) || self.garland.is_some()
    }
}

/// December and January.
fn is_winter(date: Date) -> bool {
    matches!(date.month(), 12 | 1)
}

/// From 20 December to 8 January.
fn is_new_year(date: Date) -> bool {
    matches!((date.month(), date.day()), (12, 20..) | (1, ..=8))
}

/// Whether December is a snowy month in the IANA zone `name`; one not known is not.
fn has_snowy_winter(name: &str) -> bool {
    // The only warm zones the regions above take in.
    let warm = matches!(name, "US/Hawaii" | "US/Samoa" | "US/Arizona");
    let region = SNOWY_REGIONS.iter().any(|region| name.starts_with(region));
    !warm && (region || SNOWY_ZONES.split_whitespace().any(|zone| zone == name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn it_snows_in_december_and_january_and_lights_hang_round_the_new_year() {
        for (day, snows, shines) in [
            (date(2026, 11, 30), false, false),
            (date(2026, 12, 1), true, false),
            (date(2026, 12, 19), true, false),
            (date(2026, 12, 20), true, true),
            (date(2027, 1, 8), true, true),
            (date(2027, 1, 9), true, false),
            (date(2027, 1, 31), true, false),
            (date(2027, 2, 1), false, false),
        ] {
            assert_eq!(is_winter(day), snows, "snow on {day}");
            assert_eq!(is_new_year(day), shines, "lights on {day}");
        }
    }

    #[test]
    fn snow_alone_has_nothing_to_turn_off_under_reduce_motion() {
        let mut season = Season {
            snow: Some(Snow::default()),
            garland: None,
        };
        assert!(season.is_any(false) && !season.is_any(true));
        season.garland = Some(Garland::default());
        assert!(season.is_any(true), "the lights still shine");
    }

    #[test]
    fn only_places_with_a_snowy_december_have_snow() {
        for name in [
            "Europe/Moscow",
            "America/New_York",
            "Asia/Tokyo",
            "Asia/Omsk",
        ] {
            assert!(has_snowy_winter(name), "{name} has a snowy winter");
        }
        for name in [
            "Australia/Sydney",
            "Pacific/Auckland",
            "America/Sao_Paulo",
            "Africa/Johannesburg",
            "Asia/Singapore",
            "Pacific/Honolulu",
            "US/Hawaii",
            "US/Arizona",
            "Etc/UTC",
        ] {
            assert!(!has_snowy_winter(name), "{name} has none");
        }
    }
}
