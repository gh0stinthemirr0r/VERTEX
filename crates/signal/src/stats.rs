//! Statistics that one wild value cannot upset.

/// Value below which a share `q` of the numbers lies. Reorders the slice.
pub fn quantile(values: &mut [f64], q: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let at = q.clamp(0.0, 1.0) * (values.len() - 1) as f64;
    let (low, share) = (at.floor() as usize, at.fract());
    let (_, a, above) = values.select_nth_unstable_by(low, f64::total_cmp);
    let a = *a;
    let b = above.iter().copied().fold(f64::INFINITY, f64::min);
    Some(if share == 0.0 || !b.is_finite() { a } else { a + (b - a) * share })
}

pub fn median(values: &mut [f64]) -> Option<f64> {
    quantile(values, 0.5)
}

/// The middle and the usual distance from it, scaled to match a standard
/// deviation for ordinary noise.
pub fn centre_and_spread(values: &[f64]) -> Option<(f64, f64)> {
    let mut v = values.to_vec();
    let centre = median(&mut v)?;
    v.iter_mut().for_each(|x| *x = (*x - centre).abs());
    Some((centre, 1.4826 * median(&mut v)?))
}

/// Noise of a series, told from the differences between neighbours, so that a
/// jump or a slope does not count as noise.
pub fn noise(values: &[f64]) -> f64 {
    let mut d: Vec<f64> = values.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    1.4826 * median(&mut d).unwrap_or(0.0) / std::f64::consts::SQRT_2
}

/// Pearson correlation, or `None` when one side never moves.
pub fn correlation(a: &[f64], b: &[f64]) -> Option<f64> {
    let n = a.len().min(b.len());
    if n < 3 {
        return None;
    }
    let (a, b) = (&a[..n], &b[..n]);
    let mean = |v: &[f64]| v.iter().sum::<f64>() / n as f64;
    let (ma, mb) = (mean(a), mean(b));
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma) * (x - ma);
        bb += (y - mb) * (y - mb);
    }
    (aa > 1e-12 && bb > 1e-12).then(|| ab / (aa * bb).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_wild_values() {
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&mut [4.0, 1.0, 2.0, 3.0]), Some(2.5));
        assert_eq!(quantile(&mut [0.0, 10.0], 0.25), Some(2.5));
        assert_eq!(median(&mut []), None);
        let mut v: Vec<f64> = (0..101).map(f64::from).collect();
        v.push(1e9);
        let (centre, spread) = centre_and_spread(&v).unwrap_or_default();
        assert!((centre - 50.5).abs() < 0.1 && spread < 40.0);
        let step: Vec<f64> = (0..100).map(|i| if i < 50 { 0.0 } else { 100.0 } + f64::from(i % 2)).collect();
        assert!(noise(&step) < 2.0);
    }

    #[test]
    fn correlates() {
        let a: Vec<f64> = (0..50).map(f64::from).collect();
        let b: Vec<f64> = a.iter().map(|x| 3.0 - 2.0 * x).collect();
        assert!((correlation(&a, &b).unwrap_or_default() + 1.0).abs() < 1e-9);
        assert_eq!(correlation(&a, &[1.0; 50]), None);
    }
}
