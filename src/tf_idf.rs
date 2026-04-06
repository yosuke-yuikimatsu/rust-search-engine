use crate::index::{TF, TermFreqIndex};

pub fn tf(t: &str, d: &TF) -> f32 {
    let numerator = *d.get(t).unwrap_or(&0) as f32;
    let denominator: f32 = d.iter().map(|(_, f)| *f as f32).sum();
    numerator / denominator
}

pub fn idf(t: &str, d: &TermFreqIndex) -> f32 {
    let n = d.len() as f32;
    let counter = d.values().filter(|f| f.contains_key(t)).count().max(1) as f32;
    f32::log10(n / (counter))
}
