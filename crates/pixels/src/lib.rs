//! The loops that touch every pixel, apart from the app so that they are built
//! for speed while the app is built for size (see `[profile.release.package]`).

pub mod raster;

/// A picture of `from` pixels, read a row at a time,
/// made `to` pixels: the very pixels of `image`'s `resize` with
/// `FilterType::Triangle`, by the same sums, made one row at a time.
/// `image` keeps the whole picture as floats in between (2.9 MB for each
/// frame of a 640x640 video); this keeps one row of them.
pub fn shrink_rows(from: [usize; 2], to: [usize; 2], row: &dyn Fn(usize, &mut [u8])) -> Vec<u8> {
    let ([w, h], [nw, nh]) = (from, to);
    let (columns, rows) = (triangle_taps(w, nw), triangle_taps(h, nh));
    // The input rows read lately, each kept until one `at_once` rows on
    // takes its place: neighbouring output rows share most of theirs, and
    // each is read (turned into RGBA) once.
    let at_once = rows.iter().map(|(_, wts)| wts.len()).max().unwrap_or(1);
    let mut lines: Vec<(usize, Vec<u8>)> = (0..at_once).map(|_| (usize::MAX, vec![0u8; w * 4])).collect();
    let mut sums = vec![0f32; w * 4];
    let mut out = Vec::with_capacity(nw * nh * 4);
    for (top, weights) in rows {
        // Down first: the input rows under this output row, blended.
        sums.fill(0.0);
        for (i, wt) in weights.iter().enumerate() {
            let (at, line) = &mut lines[(top + i) % at_once];
            if *at != top + i {
                line.fill(0);
                row(top + i, line);
                *at = top + i;
            }
            for (t, &v) in sums.iter_mut().zip(line.iter()) {
                *t += v as f32 * wt;
            }
        }
        // Then across that blended row.
        for (left, weights) in &columns {
            let mut t = [0f32; 4];
            for (j, wt) in weights.iter().enumerate() {
                for (c, v) in t.iter_mut().zip(&sums[(left + j) * 4..][..4]) {
                    *c += v * wt;
                }
            }
            out.extend(t.map(|v| v.clamp(0.0, 255.0).round() as u8));
        }
    }
    out
}

/// For each of `to` positions along one side, the first of the `from`
/// pixels it is made of and how much each counts: a triangle filter, as
/// `image` computes it (wider when shrinking, normalised to add up to 1).
fn triangle_taps(from: usize, to: usize) -> Vec<(usize, Vec<f32>)> {
    let ratio = from as f32 / to as f32;
    let stretch = ratio.max(1.0);
    (0..to)
        .map(|o| {
            let centre = (o as f32 + 0.5) * ratio;
            let first = ((centre - stretch).floor() as i64).clamp(0, from as i64 - 1);
            let end = ((centre + stretch).ceil() as i64).clamp(first + 1, from as i64);
            let mut weights: Vec<f32> = (first..end).map(|i| (1.0 - ((i as f32 - (centre - 0.5)) / stretch).abs()).max(0.0)).collect();
            let sum = weights.iter().fold(0.0, |s, w| s + w);
            weights.iter_mut().for_each(|w| *w /= sum);
            (first as usize, weights)
        })
        .collect()
}
