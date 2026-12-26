//! A lift as the archive's settings state it. See `docs/formats/pwsz.md`.

use core_format::{LayerPeel, PrintJob};

use crate::peel::{paired_mm_s, single_mm_s};

/// A block's two stages, each its height in mm and its speeds up and down in mm/s.
pub(crate) type Stages = [[f32; 3]; 2];

/// Both blocks' lifts, and whether the settings call them two-stage.
pub(crate) struct Lifts {
    pub two_stage: bool,
    pub bottom: Stages,
    pub normal: Stages,
}

impl Lifts {
    /// The lifts of the job's resin, two-stage where either block's lift has a second.
    pub(crate) fn of(job: &PrintJob) -> Self {
        let [bottom, normal] = [true, false].map(|bottom| job.material.peel(bottom));
        let two_stage = bottom.second_lift_mm > 0.0 || normal.second_lift_mm > 0.0;
        Self {
            two_stage,
            bottom: stages(bottom, two_stage),
            normal: stages(normal, two_stage),
        }
    }

    /// The first stage of the bottom block or of the rest, which a layer's own row states.
    pub(crate) fn first(&self, bottom: bool) -> [f32; 3] {
        if bottom {
            self.bottom[0]
        } else {
            self.normal[0]
        }
    }
}

/// One block's stages. The flag is the resin's, so a block of one lift under it is halved: a
/// stage of no height is reported to stop a print, see `docs/formats/pwsz.md`.
fn stages(mut peel: LayerPeel, two_stage: bool) -> Stages {
    if peel.second_retract_mm <= 0.0 {
        peel.second_retract_speed_mm_min = peel.retract_speed_mm_min;
    }
    if !two_stage {
        // One speed down is all there is room for: the slower stage's, next to the film.
        peel.retract_speed_mm_min = peel.second_retract_speed_mm_min;
        let [height, up, down] = single_mm_s(&peel);
        return [[height, up, down], [0.0, up, down]];
    }
    if peel.second_lift_mm <= 0.0 {
        peel.lift_mm /= 2.0;
        peel.second_lift_mm = peel.lift_mm;
        peel.second_lift_speed_mm_min = peel.lift_speed_mm_min;
    }
    paired_mm_s(&peel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::sample_job;

    /// An 8 mm lift at 6 mm/s up and 4 mm/s down in both blocks.
    fn one_stage() -> PrintJob {
        let mut job = sample_job(1);
        let material = &mut job.material;
        material.lift_distance_mm = 8.0;
        material.lift_speed_mm_min = 360.0;
        material.retract_distance_mm = 8.0;
        material.retract_speed_mm_min = 240.0;
        material.bottom_lift_distance_mm = 8.0;
        material.bottom_lift_speed_mm_min = 360.0;
        material.bottom_retract_speed_mm_min = 240.0;
        job
    }

    #[test]
    fn one_stage_is_the_whole_lift() {
        let lifts = Lifts::of(&one_stage());
        assert!(!lifts.two_stage);
        assert_eq!(lifts.normal, [[8.0, 6.0, 4.0], [0.0, 6.0, 4.0]]);
        assert_eq!(lifts.bottom, lifts.normal);
    }

    /// BUG: the block without a second stage was stated with one of no height and no speed.
    #[test]
    fn a_block_of_one_lift_beside_a_two_stage_one_is_halved() {
        let halves = [[4.0, 6.0, 4.0]; 2];
        let split = [[8.0, 6.0, 4.0], [3.0, 2.0, 4.0]];

        let mut job = one_stage();
        let stage = &mut job.material.second_stage;
        stage.bottom_lift_distance_mm = 3.0;
        stage.bottom_lift_speed_mm_min = 120.0;
        let lifts = Lifts::of(&job);
        assert!(lifts.two_stage);
        assert_eq!((lifts.bottom, lifts.normal), (split, halves));

        let mut job = one_stage();
        let stage = &mut job.material.second_stage;
        stage.lift_distance_mm = 3.0;
        stage.lift_speed_mm_min = 120.0;
        let lifts = Lifts::of(&job);
        assert!(lifts.two_stage);
        assert_eq!((lifts.bottom, lifts.normal), (halves, split));
    }

    #[test]
    fn a_second_retract_alone_is_one_stage_down_at_its_speed() {
        let mut job = one_stage();
        let stage = &mut job.material.second_stage;
        stage.retract_distance_mm = 3.0;
        stage.retract_speed_mm_min = 60.0;
        let lifts = Lifts::of(&job);
        assert!(!lifts.two_stage);
        assert_eq!(lifts.normal, [[8.0, 6.0, 1.0], [0.0, 6.0, 1.0]]);
        assert_eq!(lifts.bottom, [[8.0, 6.0, 4.0], [0.0, 6.0, 4.0]]);
    }

    #[test]
    fn two_stages_both_ways_pair_the_first_lift_with_the_second_retract() {
        let mut job = one_stage();
        let stage = &mut job.material.second_stage;
        stage.lift_distance_mm = 3.0;
        stage.lift_speed_mm_min = 120.0;
        stage.retract_distance_mm = 3.0;
        stage.retract_speed_mm_min = 60.0;
        let lifts = Lifts::of(&job);
        assert_eq!(lifts.normal, [[8.0, 6.0, 1.0], [3.0, 2.0, 4.0]]);
    }
}
