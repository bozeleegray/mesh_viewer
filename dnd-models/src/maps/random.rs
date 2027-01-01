//! Random numbers as Python's `random.Random` draws them (MT19937): the maps were made with it, and a port that draws other
//! numbers would move every tree. The figures use `crate::rng`, which is NumPy's generator.
use sha2::{Digest, Sha256};

const N: usize = 624;

pub struct Random {
    state: [u32; N],
    at: usize,
    /// Second of the two values that `gauss` makes at once.
    spare: Option<f64>,
}

impl Random {
    /// `random.Random(seed)`.
    pub fn new(seed: u64) -> Self {
        let key = [seed as u32, (seed >> 32) as u32];
        let key = if key[1] == 0 { &key[..1] } else { &key[..] };
        let mut s = [0u32; N];
        s[0] = 19_650_218;
        for i in 1..N {
            s[i] = 1_812_433_253u32.wrapping_mul(s[i - 1] ^ (s[i - 1] >> 30)).wrapping_add(i as u32);
        }
        let mut i = 1;
        let step = |s: &mut [u32; N], i: &mut usize, factor: u32, plus: u32| {
            s[*i] = (s[*i] ^ (s[*i - 1] ^ (s[*i - 1] >> 30)).wrapping_mul(factor)).wrapping_add(plus);
            *i += 1;
            if *i == N {
                s[0] = s[N - 1];
                *i = 1;
            }
        };
        for k in 0..N {
            let j = k % key.len();
            step(&mut s, &mut i, 1_664_525, key[j].wrapping_add(j as u32));
        }
        for _ in 1..N {
            let minus = (i as u32).wrapping_neg();
            step(&mut s, &mut i, 1_566_083_941, minus);
        }
        s[0] = 0x8000_0000;
        Random { state: s, at: N, spare: None }
    }

    /// The generator of a map for one purpose (`rng_for`).
    pub fn for_map(key: &str, salt: &str) -> Self {
        let hash = Sha256::digest(format!("{key}|{salt}"));
        Self::new(hash[..8].iter().fold(0, |n, b| n << 8 | u64::from(*b)))
    }

    fn next_u32(&mut self) -> u32 {
        if self.at == N {
            for i in 0..N {
                let y = self.state[i] & 0x8000_0000 | self.state[(i + 1) % N] & 0x7fff_ffff;
                self.state[i] = self.state[(i + 397) % N] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908_b0df } else { 0 };
            }
            self.at = 0;
        }
        let mut y = self.state[self.at];
        self.at += 1;
        y ^= y >> 11;
        y ^= y << 7 & 0x9d2c_5680;
        y ^= y << 15 & 0xefc6_0000;
        y ^ y >> 18
    }

    /// 0 <= x < 1 (`random()`).
    pub fn unit(&mut self) -> f64 {
        let (a, b) = (self.next_u32() >> 5, self.next_u32() >> 6);
        (f64::from(a) * 67_108_864.0 + f64::from(b)) / 9_007_199_254_740_992.0
    }

    pub fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// 0 <= i < n (`randrange(n)`).
    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0 && n < 1 << 32);
        let unused = (n as u32).leading_zeros();
        loop {
            let r = (self.next_u32() >> unused) as usize;
            if r < n {
                return r;
            }
        }
    }

    /// Both ends included.
    pub fn randint(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as usize) as i64
    }

    pub fn choice<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// Place of the one drawn by `choices(items, weights)`.
    pub fn weighted(&mut self, weights: &[f64]) -> usize {
        let sums: Vec<f64> = weights.iter().scan(0.0, |t, w| {
            *t += w;
            Some(*t)
        }).collect();
        let x = self.unit() * sums[sums.len() - 1];
        sums[..sums.len() - 1].partition_point(|s| *s <= x)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }

    pub fn gauss(&mut self, mean: f64, sd: f64) -> f64 {
        let z = self.spare.take().unwrap_or_else(|| {
            let turn = self.unit() * std::f64::consts::TAU;
            let r = (-2.0 * (1.0 - self.unit()).ln()).sqrt();
            self.spare = Some(turn.sin() * r);
            turn.cos() * r
        });
        mean + z * sd
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What Python 3.13 gives for `rng_for("camp", "trees")` and for `random.Random(7)`.
    #[test]
    fn draws_what_python_draws() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-14, "{a} {b}");
        let mut r = Random::for_map("camp", "trees");
        near(r.unit(), 0.16218484925470145);
        near(r.uniform(-2.0, 3.0), -0.7080777063688304);
        assert_eq!([0; 8].map(|_| r.randint(2, 11)), [9, 7, 9, 7, 8, 4, 9, 5]);
        assert_eq!([0; 8].map(|_| *r.choice(&[10, 20, 30])), [10, 10, 30, 30, 10, 10, 30, 20]);
        near(r.gauss(1.0, 2.0), 0.4692742920497357);
        near(r.gauss(1.0, 2.0), 4.360627118215724);
        assert_eq!([0; 8].map(|_| r.weighted(&[5.0, 3.0, 2.0])), [0, 0, 0, 0, 0, 1, 0, 0]);
        let mut items = [0, 1, 2, 3, 4, 5, 6, 7];
        r.shuffle(&mut items);
        assert_eq!(items, [3, 2, 7, 6, 5, 0, 4, 1]);
        // a seed of one word, and numbers past the first 624
        let mut r = Random::new(7);
        for _ in 0..1000 {
            r.unit();
        }
        near(r.unit(), 0.950867979111096);
    }
}
