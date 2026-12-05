//! Eigenvalues, ascending, and eigenvectors of a small dense symmetric matrix: Householder to
//! tridiagonal form, then the implicit QL method (Numerical Recipes, `tred2` and `tqli`).
#![expect(
    clippy::many_single_char_names,
    clippy::needless_range_loop,
    reason = "the book's names and index loops, kept so each step reads against it"
)]

/// Sweeps one eigenvalue may take at most before it is taken as it stands.
const MOST_SWEEPS: usize = 60;

/// Rows of a square matrix.
pub(crate) type Square = Vec<Vec<f64>>;

/// The eigenvalues of symmetric `matrix`, ascending, and the eigenvectors as its columns in
/// the same order.
pub(crate) fn symmetric(mut matrix: Square) -> (Vec<f64>, Square) {
    let n = matrix.len();
    let (mut diagonal, mut off) = tridiagonal(&mut matrix);
    accumulate(&mut matrix, &mut diagonal);
    off.rotate_left(1.min(n));
    if let Some(last) = off.last_mut() {
        *last = 0.0;
    }
    for low in 0..n {
        for _ in 0..MOST_SWEEPS {
            if !sweep(low, &mut diagonal, &mut off, &mut matrix) {
                break;
            }
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&x, &y| diagonal[x].total_cmp(&diagonal[y]));
    let vectors = (matrix.iter())
        .map(|row| order.iter().map(|&k| row[k]).collect())
        .collect();
    (order.iter().map(|&k| diagonal[k]).collect(), vectors)
}

/// Householder reflections down to tridiagonal: its diagonal before accumulation, and the
/// element below it in each row.
fn tridiagonal(a: &mut Square) -> (Vec<f64>, Vec<f64>) {
    let n = a.len();
    let (mut d, mut e) = (vec![0.0; n], vec![0.0; n]);
    for i in (1..n).rev() {
        let l = i;
        let scale: f64 = a[i][..l].iter().map(|x| x.abs()).sum();
        if l == 1 || scale == 0.0 {
            e[i] = a[i][l - 1];
            continue;
        }
        let mut h = 0.0;
        for k in 0..l {
            a[i][k] /= scale;
            h += a[i][k] * a[i][k];
        }
        let f = a[i][l - 1];
        let g = if f >= 0.0 { -h.sqrt() } else { h.sqrt() };
        e[i] = scale * g;
        h -= f * g;
        a[i][l - 1] = f - g;
        reflect(a, &mut e, i, h);
        d[i] = h;
    }
    (d, e)
}

/// Applies the reflection of row `i`, whose norm is `h`, to the rows above it.
fn reflect(a: &mut Square, e: &mut [f64], i: usize, h: f64) {
    let mut tau = 0.0;
    for j in 0..i {
        a[j][i] = a[i][j] / h;
        let mut g = 0.0;
        for k in 0..=j {
            g += a[j][k] * a[i][k];
        }
        for k in j + 1..i {
            g += a[k][j] * a[i][k];
        }
        e[j] = g / h;
        tau += e[j] * a[i][j];
    }
    let hh = tau / (h + h);
    for j in 0..i {
        let f = a[i][j];
        let g = e[j] - hh * f;
        e[j] = g;
        for k in 0..=j {
            let x = f * e[k] + g * a[i][k];
            a[j][k] -= x;
        }
    }
}

/// Builds the product of the reflections in `a`, keeping the diagonal in `d`.
fn accumulate(a: &mut Square, d: &mut [f64]) {
    for i in 0..a.len() {
        if i > 0 && d[i] != 0.0 {
            for j in 0..i {
                let g: f64 = (0..i).map(|k| a[i][k] * a[k][j]).sum();
                for k in 0..i {
                    let x = g * a[k][i];
                    a[k][j] -= x;
                }
            }
        }
        d[i] = a[i][i];
        a[i][i] = 1.0;
        for j in 0..i {
            a[j][i] = 0.0;
            a[i][j] = 0.0;
        }
    }
}

/// One implicit QL step on the block from `low`; whether it found anything to do.
fn sweep(low: usize, d: &mut [f64], e: &mut [f64], z: &mut Square) -> bool {
    let n = d.len();
    let split = (low..n - 1)
        .find(|&m| e[m].abs() <= f64::EPSILON * (d[m].abs() + d[m + 1].abs()))
        .unwrap_or(n - 1);
    if split == low {
        return false;
    }
    let mut g = (d[low + 1] - d[low]) / (2.0 * e[low]);
    let mut r = g.hypot(1.0);
    g = d[split] - d[low] + e[low] / (g + if g >= 0.0 { r } else { -r });
    let (mut s, mut c, mut p) = (1.0, 1.0, 0.0);
    for i in (low..split).rev() {
        let f = s * e[i];
        let b = c * e[i];
        r = f.hypot(g);
        e[i + 1] = r;
        if r == 0.0 {
            d[i + 1] -= p;
            e[split] = 0.0;
            return true;
        }
        (s, c) = (f / r, g / r);
        g = d[i + 1] - p;
        r = (d[i] - g) * s + 2.0 * c * b;
        p = s * r;
        d[i + 1] = g + p;
        g = c * r - b;
        rotate(z, i, s, c);
    }
    d[low] -= p;
    e[low] = g;
    e[split] = 0.0;
    true
}

fn rotate(z: &mut Square, i: usize, s: f64, c: f64) {
    for row in z.iter_mut() {
        let f = row[i + 1];
        row[i + 1] = s * row[i] + c * f;
        row[i] = c * row[i] - s * f;
    }
}

#[cfg(test)]
mod tests {
    use super::symmetric;

    #[test]
    fn eigenpairs_solve_the_matrix() {
        let n = 12;
        let matrix: Vec<Vec<f64>> = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| ((i * 7 + j * 7 + i * j) % 11) as f64)
                    .collect()
            })
            .collect();
        let (values, vectors) = symmetric(matrix.clone());
        assert!(
            values.windows(2).all(|w| w[0] <= w[1]),
            "ascending: {values:?}"
        );
        for k in 0..n {
            for i in 0..n {
                let left: f64 = (0..n).map(|j| matrix[i][j] * vectors[j][k]).sum();
                let right = values[k] * vectors[i][k];
                assert!(
                    (left - right).abs() < 1e-8,
                    "row {i} of pair {k}: {left} against {right}"
                );
            }
        }
    }

    #[test]
    fn a_diagonal_matrix_keeps_its_values() {
        let (values, _) = symmetric(vec![
            vec![3.0, 0.0, 0.0],
            vec![0.0, 1.0, 0.0],
            vec![0.0, 0.0, 2.0],
        ]);
        assert_eq!(values, [1.0, 2.0, 3.0]);
    }
}
