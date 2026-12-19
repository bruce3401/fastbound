use fastbound::{Fix, Leg, Rect};

fn main() {
    // Meters and seconds. The straight line misses the fence by 30 m.
    let fence = Rect::new(-10, -10, 10, 10);
    println!("gap (s)  error per fix (m)  verdict");
    for (gap, radius) in [(7, 0), (9, 0), (10, 0), (11, 0), (9, 4), (9, 5)] {
        let a = Fix::new(-40, 40, radius);
        let b = Fix::new(40, 40, radius);
        print!("{gap:>7}  {radius:>17}  ");
        match Leg::new(a, b, gap, 10) {
            Ok(leg) => println!("{:?}", leg.classify(fence)),
            Err(error) => println!("{error:?}"),
        }
    }
}
