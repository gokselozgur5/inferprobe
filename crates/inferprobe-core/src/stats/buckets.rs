//! Input validation and histogram bucket construction for latency samples.

use super::HistogramBucket;

pub(super) fn validate_and_sort(samples_ms: &[f64]) -> Result<Vec<f64>, String> {
    if samples_ms.is_empty() {
        return Err("samples cannot be empty".into());
    }
    if let Some((i, v)) = samples_ms
        .iter()
        .enumerate()
        .find(|(_, v)| !v.is_finite() || **v < 0.0)
    {
        return Err(format!("invalid latency sample at index {i}: {v}"));
    }
    let mut sorted: Vec<f64> = samples_ms
        .iter()
        .map(|&v| if v == 0.0 { 0.0 } else { v })
        .collect();
    sorted.sort_by(f64::total_cmp);
    Ok(sorted)
}

/// Builds `bins` evenly spaced histogram buckets from validated millisecond samples.
pub fn build_histogram_buckets_with_bins(
    samples_ms: &[f64],
    bins: usize,
) -> Result<Vec<HistogramBucket>, String> {
    if bins == 0 {
        return Err("histogram bins must be >= 1, got 0".into());
    }
    Ok(buckets_from_sorted_bins(
        &validate_and_sort(samples_ms)?,
        bins,
    ))
}

/// Builds evenly spaced histogram buckets from validated millisecond samples.
pub fn build_histogram_buckets(samples_ms: &[f64]) -> Result<Vec<HistogramBucket>, String> {
    Ok(buckets_from_sorted(&validate_and_sort(samples_ms)?))
}

pub(super) fn buckets_from_sorted(sorted: &[f64]) -> Vec<HistogramBucket> {
    buckets_from_sorted_bins(sorted, sorted.len().clamp(1, 10))
}

fn buckets_from_sorted_bins(sorted: &[f64], bins: usize) -> Vec<HistogramBucket> {
    let (min_ms, max_ms) = (sorted[0], sorted[sorted.len() - 1]);
    if max_ms <= min_ms {
        let count = sorted.len();
        return vec![HistogramBucket {
            lower_ms: min_ms,
            upper_ms: max_ms,
            count,
        }];
    }
    let n = bins.max(1);
    let w = (max_ms - min_ms) / (n as f64);
    let mut counts = vec![0usize; n];
    for &v in sorted {
        counts[(((v - min_ms) / w).floor() as usize).min(n - 1)] += 1;
    }
    (0..n)
        .map(|i| HistogramBucket {
            lower_ms: min_ms + (i as f64) * w,
            upper_ms: if i + 1 == n {
                max_ms
            } else {
                min_ms + ((i + 1) as f64) * w
            },
            count: counts[i],
        })
        .collect()
}
