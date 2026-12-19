use fastbound::{Fix, Leg, Rect, Verdict};
use std::hint::black_box;
use std::time::Instant;

fn scan(leg: &Leg, fences: &[Rect]) -> [usize; 3] {
    let mut counts = [0; 3];
    for &fence in fences {
        let index = match leg.classify(fence) {
            Verdict::Clear => 0,
            Verdict::Possible => 1,
            Verdict::Unknown => 2,
        };
        counts[index] += 1;
    }
    counts
}

fn main() {
    let fences: Vec<_> = (-32..32)
        .flat_map(|y| (-64..64).map(move |x| Rect::new(x, y, x + 8, y + 8)))
        .collect();
    const PASSES: usize = 32;
    for radius in [0, 5] {
        let leg = Leg::new(Fix::new(-40, 0, radius), Fix::new(40, 0, radius), 9, 10).unwrap();
        let [clear, possible, unknown] = scan(&leg, &fences);
        let mut samples = [0; 21];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..PASSES {
                black_box(scan(black_box(&leg), black_box(&fences)));
            }
            *sample = start.elapsed().as_nanos();
        }
        samples.sort_unstable();
        let ns = samples[samples.len() / 2] as f64 / (PASSES * fences.len()) as f64;
        println!("radius={radius}  clear={clear} possible={possible} unknown={unknown}  {ns:.2} ns/fence");
    }
}
