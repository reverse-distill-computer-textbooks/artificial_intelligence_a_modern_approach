//! Exact filtering for two hidden humidity states and dry/wet readings.
const PRIOR: [u64; 2] = [3, 1];
const MOVE: [[u64; 2]; 2] = [[3, 1], [2, 2]];
const OBSERVE: [[u64; 2]; 2] = [[3, 1], [1, 3]];

fn forward(readings: &[usize]) -> [u64; 2] {
    let mut weights = PRIOR;
    for &reading in readings {
        weights = std::array::from_fn(|j| {
            OBSERVE[j][reading] * (0..2).map(|i| weights[i]*MOVE[i][j]).sum::<u64>()
        });
    }
    weights
}

fn enumerate_paths(readings: &[usize]) -> [u64; 2] {
    let mut total = [0, 0];
    for path in 0..(1 << (readings.len()+1)) {
        let mut old = path & 1;
        let mut weight = PRIOR[old];
        for (time, &obs) in readings.iter().enumerate() {
            let current = (path >> (time+1)) & 1;
            weight *= MOVE[old][current] * OBSERVE[current][obs];
            old = current;
        }
        total[old] += weight;
    }
    total
}

fn main() {
    let mut count = 0;
    for n in 0..=8 {
        for bits in 0..(1 << n) {
            let obs: Vec<_> = (0..n).map(|i| (bits >> i) & 1).collect();
            assert_eq!(forward(&obs), enumerate_paths(&obs));
            count += 1;
        }
    }
    assert_eq!(count, 511);
    assert_eq!(forward(&[1]), [11,15]);
    let [dry, wet] = forward(&[1,0,1]);
    println!("Checked {count} histories. Latest damp-state posterior: {wet}/{}.", dry+wet);
}
