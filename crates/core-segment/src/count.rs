//! How many parts low, middle and high give: the peaks of the locally normalised eigengap of
//! the patches' spectrum, three of them each half as many again as the one before.

/// Counts looked at, at most.
const MOST_PARTS: usize = 50;
/// Neighbouring gaps on each side a gap is measured against.
const AROUND: usize = 4;
/// How far a gap must stand above its neighbours to be a peak.
const PEAK_AT: f64 = 1.5;
/// `ln 1.5`: each count of the three is at least this much more than the one before.
const STEP: f64 = 0.405_465_108_108_164_4;

/// How strongly the spectrum suggests `k` parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Score {
    pub k: usize,
    pub value: f64,
    pub peak: bool,
}

pub(crate) fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    match values.len() {
        0 => 0.0,
        n if n % 2 == 1 => values[middle],
        _ => f64::midpoint(values[middle - 1], values[middle]),
    }
}

/// Scores for 1 to `most` parts of a spectrum sorted ascending, the gap after the `k`th value
/// against the median of the gaps round it.
pub(crate) fn scores(spectrum: &[f64], most: usize) -> Vec<Score> {
    let n = spectrum.len();
    let most = most.min(MOST_PARTS).min(n);
    let usable = most.min(n.saturating_sub(1));
    let gap: Vec<f64> = (0..usable)
        .map(|i| (spectrum[i + 1] - spectrum[i]).max(0.0))
        .collect();
    let top = spectrum.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mid = median(&mut gap.clone());
    // Noise of single precision, which the counts were first tuned in.
    let floor = (top * f64::from(f32::EPSILON) * 32.0).max(mid * 1e-3);
    let value: Vec<f64> = (0..usable)
        .map(|i| {
            let around = i.saturating_sub(AROUND)..(i + AROUND + 1).min(usable);
            let mut near: Vec<f64> = around.filter(|&j| j != i).map(|j| gap[j]).collect();
            let level = if near.is_empty() {
                mid
            } else {
                median(&mut near)
            };
            gap[i] / level.max(floor)
        })
        .collect();
    let at = |i: Option<usize>| {
        i.filter(|i| *i < usable)
            .map_or(f64::NEG_INFINITY, |i| value[i])
    };
    (0..most)
        .map(|i| {
            let v = at(Some(i));
            let peak = i < usable
                && gap[i] > floor
                && v >= PEAK_AT
                && v >= at(i.checked_sub(1))
                && v > at(Some(i + 1));
            Score {
                k: i + 1,
                value: if i < usable { v } else { 0.0 },
                peak,
            }
        })
        .collect()
}

/// Three counts each at least half as many again as the one before: most peaks, then most
/// score, then the most even steps, then the larger smaller step, then the widest.
fn triple(candidates: &[Score]) -> Option<[usize; 3]> {
    let ln = |a: usize, b: usize| (b as f64 / a as f64).ln();
    let mut best: Option<([f64; 5], [usize; 3])> = None;
    for (i, a) in candidates.iter().enumerate() {
        for (j, b) in candidates.iter().enumerate().skip(i + 1) {
            let p = ln(a.k, b.k);
            if p < STEP {
                continue;
            }
            for c in candidates[j + 1..].iter().filter(|c| ln(b.k, c.k) >= STEP) {
                let q = ln(b.k, c.k);
                let peaks = [a, b, c].iter().filter(|s| s.peak).count() as f64;
                let key = [
                    peaks,
                    a.value + b.value + c.value,
                    -(p - q).abs(),
                    p.min(q),
                    p + q,
                ];
                let better = best
                    .as_ref()
                    .is_none_or(|(k, _)| key.partial_cmp(k) == Some(std::cmp::Ordering::Greater));
                if better {
                    best = Some((key, [a.k, b.k, c.k]));
                }
            }
        }
    }
    best.map(|(_, counts)| counts)
}

/// Parts in all for low, middle and high, over `shells` shells worth counting.
pub(crate) fn totals(all: &[Score], shells: usize) -> [usize; 3] {
    let base = (shells.checked_sub(1).and_then(|i| all.get(i)).copied()).unwrap_or(Score {
        k: shells,
        value: 0.0,
        peak: false,
    });
    let mut candidates: Vec<Score> = if shells > 1 { vec![base] } else { Vec::new() };
    candidates.extend(all.iter().filter(|s| s.peak && s.k > shells));
    if let Some(counts) = triple(&candidates) {
        return counts;
    }
    if shells == 1 {
        candidates.insert(0, base);
        if let Some(counts) = triple(&candidates) {
            return counts;
        }
    }
    match candidates[..] {
        [] => [shells; 3],
        [only] => [only.k; 3],
        [low, high] => [low.k, high.k, high.k],
        [low, ref between @ .., high] => {
            let middle = (between.iter().copied())
                .reduce(|m, x| {
                    if x.value.total_cmp(&m.value).then(m.k.cmp(&x.k)).is_gt() {
                        x
                    } else {
                        m
                    }
                })
                .map_or(low.k, |m| m.k);
            [low.k, middle, high.k]
        }
    }
}

/// One cell of the allotting table: peaks and score so far, and the count taken here.
type Cell = Option<(usize, f64, usize)>;

/// `total` split over the shells, none under `least`: most peaks, then most score, then the
/// fewest parts to the earlier shells.
pub(crate) fn allot(shells: &[Vec<Score>], least: &[usize], total: usize) -> Vec<usize> {
    let room: usize = shells.iter().map(Vec::len).sum();
    let spare = total.min(room).saturating_sub(least.iter().sum());
    let mut table: Vec<Vec<Cell>> = vec![vec![None; spare + 1]];
    table[0][0] = Some((0, 0.0, 0));
    for (scores, &min) in shells.iter().zip(least) {
        let next = allot_shell(&table[table.len() - 1], scores, min, spare);
        table.push(next);
    }
    let mut left = spare;
    let mut out = vec![0; shells.len()];
    for i in (0..shells.len()).rev() {
        let k = table[i + 1][left].map_or(least[i], |cell| cell.2);
        out[i] = k;
        left -= k - least[i];
    }
    out
}

fn allot_shell(before: &[Cell], scores: &[Score], min: usize, spare: usize) -> Vec<Cell> {
    let mut now: Vec<Cell> = vec![None; spare + 1];
    for (used, cell) in before.iter().enumerate() {
        let Some((peaks, value, _)) = *cell else {
            continue;
        };
        for k in min..=scores.len().min(min + spare - used) {
            let score = scores[k - 1];
            let new = (peaks + usize::from(score.peak), value + score.value, k);
            let slot = &mut now[used + k - min];
            let better = slot.is_none_or(|old| {
                (new.0.cmp(&old.0))
                    .then(new.1.total_cmp(&old.1))
                    .then(old.2.cmp(&new.2))
                    .is_gt()
            });
            if better {
                *slot = Some(new);
            }
        }
    }
    now
}

#[cfg(test)]
mod tests {
    use super::{Score, allot, scores, totals};

    #[test]
    fn a_lone_gap_is_a_peak() {
        let spectrum = [0.0, 0.01, 0.02, 0.5, 0.51, 0.52, 0.53, 0.54];
        let peaks: Vec<usize> = (scores(&spectrum, 8).into_iter())
            .filter(|s| s.peak)
            .map(|s| s.k)
            .collect();
        assert_eq!(peaks, [3], "the one gap after the third value");
    }

    #[test]
    fn the_three_counts_stand_half_as_many_again_apart() {
        let mut all: Vec<Score> = (1..=12)
            .map(|k| Score {
                k,
                value: 0.1,
                peak: false,
            })
            .collect();
        for (k, value) in [(4, 3.0), (5, 9.0), (7, 2.0), (12, 2.0)] {
            all[k - 1] = Score {
                k,
                value,
                peak: true,
            };
        }
        let [low, middle, high] = totals(&all, 1);
        assert!(
            middle as f64 >= 1.5 * low as f64 && high as f64 >= 1.5 * middle as f64,
            "{low} {middle} {high}"
        );
    }

    #[test]
    fn allotting_spends_the_whole_total() {
        let spectra: Vec<Vec<Score>> = (0..3)
            .map(|i| {
                scores(
                    &(0..6)
                        .map(|k| f64::from(k * k + i) * 0.1)
                        .collect::<Vec<_>>(),
                    6,
                )
            })
            .collect();
        let got = allot(&spectra, &[1, 2, 1], 9);
        assert_eq!(got.iter().sum::<usize>(), 9);
        assert!(got[1] >= 2, "the second shell keeps its two: {got:?}");
    }
}
