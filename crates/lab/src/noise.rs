//! Values that look random but depend only on what is asked, so that the lab
//! tells the same story every time.

/// A well-mixed number for a list of parts.
pub fn hash(parts: &[u64]) -> u64 {
    let mut h = 0x9e37_79b9_7f4a_7c15u64;
    for p in parts {
        h = (h ^ p).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 29)).wrapping_mul(0x94d0_49bb_1331_11eb);
        h ^= h >> 32;
    }
    h
}

/// The same for text.
pub fn key(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// Between 0 and 1.
pub fn unit(parts: &[u64]) -> f64 {
    (hash(parts) >> 11) as f64 / (1u64 << 53) as f64
}

pub fn pick<'a, T>(items: &'a [T], parts: &[u64]) -> &'a T {
    &items[(hash(parts) % items.len().max(1) as u64) as usize]
}

/// A curve through a random point every `period` seconds, between -1 and 1.
pub fn wave(seed: u64, t: f64, period: f64) -> f64 {
    let x = t / period;
    let (i, f) = (x.floor(), x.fract());
    let at = |i: f64| unit(&[seed, i as i64 as u64]) * 2.0 - 1.0;
    let smooth = f * f * (3.0 - 2.0 * f);
    at(i) * (1.0 - smooth) + at(i + 1.0) * smooth
}

/// How busy a working day is at `t` seconds since 1970, between 0 and 1.
pub fn working_day(t: f64) -> f64 {
    let day = (t / 86_400.0).floor();
    let hour = (t - day * 86_400.0) / 3600.0;
    let bell = |centre: f64, width: f64| (-((hour - centre) / width).powi(2)).exp();
    let shape = (bell(10.5, 2.4) + 0.92 * bell(15.0, 2.6)).min(1.0);
    // 1 January 1970 was a Thursday.
    let weekend = matches!((day as i64 + 4).rem_euclid(7), 0 | 6);
    0.12 + 0.88 * shape * if weekend { 0.25 } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_itself_and_stays_in_range() {
        for i in 0..500u64 {
            let t = i as f64 * 977.0;
            assert!((-1.0..=1.0).contains(&wave(7, t, 60.0)));
            assert!((0.1..=1.0).contains(&working_day(t)));
            assert_eq!(unit(&[1, i]), unit(&[1, i]));
        }
        let mean = (0..4000).map(|i| unit(&[3, i])).sum::<f64>() / 4000.0;
        assert!((mean - 0.5).abs() < 0.03, "{mean}");
    }
}
