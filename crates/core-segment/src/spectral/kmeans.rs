//! Lloyd's k-means, seeded from the first row and then the rows farthest from those taken, so
//! the same rows always cluster the same way.

/// Rounds of moving the centres at most.
const MOST_ROUNDS: usize = 100;

fn squared(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum()
}

/// The cluster, `0..k`, of each row; none left empty while another can spare a row.
pub(crate) fn kmeans(rows: &[Vec<f64>], k: usize) -> Vec<usize> {
    let n = rows.len();
    if k <= 1 {
        return vec![0; n];
    }
    let mut centres = seeded(rows, k);
    let mut label = vec![usize::MAX; n];
    for _ in 0..MOST_ROUNDS {
        let mut size = vec![0; k];
        let mut changed = false;
        for (i, row) in rows.iter().enumerate() {
            let best = (1..k).fold(0, |best, c| {
                if squared(row, &centres[c]) < squared(row, &centres[best]) {
                    c
                } else {
                    best
                }
            });
            changed |= label[i] != best;
            label[i] = best;
            size[best] += 1;
        }
        changed |= refill(rows, &centres, &mut label, &mut size);
        centres = means(rows, &label, &size, k);
        if !changed {
            break;
        }
    }
    label
}

fn seeded(rows: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> {
    let n = rows.len();
    let mut taken = vec![false; n];
    let mut near = vec![f64::INFINITY; n];
    let mut centres: Vec<Vec<f64>> = Vec::with_capacity(k);
    let mut next = 0;
    while centres.len() < k {
        taken[next] = true;
        centres.push(rows[next].clone());
        for (i, row) in rows.iter().enumerate() {
            near[i] = near[i].min(squared(row, &rows[next]));
        }
        let mut best = -1.0;
        for i in 0..n {
            if !taken[i] && near[i] > best {
                (best, next) = (near[i], i);
            }
        }
    }
    centres
}

/// Each emptied cluster takes the row worst served by a cluster that can spare one; whether
/// any moved.
fn refill(
    rows: &[Vec<f64>],
    centres: &[Vec<f64>],
    label: &mut [usize],
    size: &mut [usize],
) -> bool {
    let mut changed = false;
    for c in 0..centres.len() {
        if size[c] > 0 {
            continue;
        }
        let worst = |i: usize| squared(&rows[i], &centres[label[i]]);
        let spare = (0..rows.len())
            .filter(|&i| size[label[i]] > 1)
            .max_by(|&a, &b| worst(a).total_cmp(&worst(b)).then(b.cmp(&a)));
        let Some(i) = spare else { break };
        size[label[i]] -= 1;
        (label[i], size[c], changed) = (c, 1, true);
    }
    changed
}

fn means(rows: &[Vec<f64>], label: &[usize], size: &[usize], k: usize) -> Vec<Vec<f64>> {
    let width = rows.first().map_or(0, Vec::len);
    let mut centres = vec![vec![0.0; width]; k];
    for (row, &c) in rows.iter().zip(label) {
        for (sum, x) in centres[c].iter_mut().zip(row) {
            *sum += x;
        }
    }
    for (centre, &count) in centres.iter_mut().zip(size) {
        for x in centre {
            *x /= count.max(1) as f64;
        }
    }
    centres
}

#[cfg(test)]
mod tests {
    use super::kmeans;

    #[test]
    fn every_cluster_takes_rows_and_near_rows_go_together() {
        let rows: Vec<Vec<f64>> = [0.0, 0.1, 5.0, 5.1, 9.0].iter().map(|x| vec![*x]).collect();
        let label = kmeans(&rows, 3);
        assert!(label[0] == label[1] && label[2] == label[3], "{label:?}");
        assert!(
            label[0] != label[2] && label[4] != label[0] && label[4] != label[2],
            "{label:?}"
        );
    }
}
