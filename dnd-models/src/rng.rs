//! `np.random.default_rng(seed)`: the same numbers in the same order, so a ported model keeps its shape.
//! PCG64 seeded through SeedSequence; `uniform`, `normal`, `integers` and `choice` of one item as in NumPy. Other draws (arrays
//! of integers) are not here yet: add them with a test against NumPy when a model needs one.
use std::sync::OnceLock;

pub struct Rng {
    state: u128,
    inc: u128,
    /// Upper half of the last word split by `next_u32`.
    half: Option<u32>,
    seed: u64,
    /// Generators made with `spawn` so far.
    children: u32,
}

const MULT: u128 = 0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645;

/// The words of `SeedSequence(seed)`, or of its child number `child`.
fn seed_words(seed: u64, child: Option<u32>) -> [u64; 4] {
    let mut hc = 0x43b0_d7e5u32;
    let mut hash = |mut x: u32| {
        x ^= hc;
        hc = hc.wrapping_mul(0x931e_8875);
        x = x.wrapping_mul(hc);
        x ^ (x >> 16)
    };
    let mut pool = [seed as u32, (seed >> 32) as u32, 0, 0].map(&mut hash);
    for s in 0..4 {
        for d in 0..4 {
            if s != d {
                let x = pool[d].wrapping_mul(0xca01_f9dd).wrapping_sub(hash(pool[s]).wrapping_mul(0x4973_f715));
                pool[d] = x ^ (x >> 16);
            }
        }
    }
    if let Some(k) = child {
        for p in &mut pool {
            let x = p.wrapping_mul(0xca01_f9dd).wrapping_sub(hash(k).wrapping_mul(0x4973_f715));
            *p = x ^ (x >> 16);
        }
    }
    let mut hc = 0x8b51_f9ddu32;
    let w: [u64; 8] = std::array::from_fn(|i| {
        let mut x = pool[i % 4] ^ hc;
        hc = hc.wrapping_mul(0x58f3_8ded);
        x = x.wrapping_mul(hc);
        u64::from(x ^ (x >> 16))
    });
    std::array::from_fn(|i| w[2 * i] | w[2 * i + 1] << 32)
}

const R: f64 = 3.654_152_885_361_009;

/// Ziggurat tables (k, w, f) of 256 strips.
fn ziggurat() -> &'static ([u64; 256], [f64; 256], [f64; 256]) {
    static T: OnceLock<([u64; 256], [f64; 256], [f64; 256])> = OnceLock::new();
    T.get_or_init(|| {
        let (m, area) = ((1u64 << 52) as f64, 0.004_928_673_233_99);
        let g = |x: f64| (-0.5 * x * x).exp();
        let (mut k, mut w, mut f) = ([0; 256], [0.0; 256], [0.0; 256]);
        let q = area / g(R);
        (k[0], w[0], f[0]) = ((R / q * m) as u64, q / m, 1.0);
        (w[255], f[255]) = (R / m, g(R));
        let mut last = R;
        for i in (1..255).rev() {
            let x = (-2.0 * (area / last + g(last)).ln()).sqrt();
            k[i + 1] = (x / last * m) as u64;
            (w[i], f[i]) = (x / m, g(x));
            last = x;
        }
        (k, w, f)
    })
}

const RE: f64 = 7.697_117_470_131_05;

/// The same tables for the exponential distribution.
fn ziggurat_exp() -> &'static ([u64; 256], [f64; 256], [f64; 256]) {
    static T: OnceLock<([u64; 256], [f64; 256], [f64; 256])> = OnceLock::new();
    T.get_or_init(|| {
        let (m, area) = ((1u64 << 53) as f64, 0.003_949_659_822_581_557);
        let (mut k, mut w, mut f) = ([0; 256], [0.0; 256], [0.0; 256]);
        let q = area / (-RE).exp();
        (k[0], w[0], f[0]) = ((RE / q * m) as u64, q / m, 1.0);
        (w[255], f[255]) = (RE / m, (-RE).exp());
        let mut last = RE;
        for i in (1..255).rev() {
            let x = -(area / last + (-last).exp()).ln();
            k[i + 1] = (x / last * m) as u64;
            (w[i], f[i]) = (x / m, (-x).exp());
            last = x;
        }
        (k, w, f)
    })
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng::seeded(seed, None)
    }
    /// An independent generator (`rng.spawn(1)[0]`) of one made with `new`; it takes no draw from this one.
    pub fn spawn(&mut self) -> Rng {
        self.children += 1;
        Rng::seeded(self.seed, Some(self.children - 1))
    }
    fn seeded(seed: u64, child: Option<u32>) -> Rng {
        let w = seed_words(seed, child).map(u128::from);
        let mut r = Rng { state: 0, inc: (w[2] << 64 | w[3]) << 1 | 1, half: None, seed, children: 0 };
        r.step();
        r.state = r.state.wrapping_add(w[0] << 64 | w[1]);
        r.step();
        r
    }
    fn step(&mut self) {
        self.state = self.state.wrapping_mul(MULT).wrapping_add(self.inc);
    }
    pub fn next_u64(&mut self) -> u64 {
        self.step();
        ((self.state >> 64) as u64 ^ self.state as u64).rotate_right((self.state >> 122) as u32)
    }
    fn next_u32(&mut self) -> u32 {
        self.half.take().unwrap_or_else(|| {
            let x = self.next_u64();
            self.half = Some((x >> 32) as u32);
            x as u32
        })
    }
    /// One item, each equally likely (`rng.choice(items)`, `items[rng.integers(len(items))]`).
    pub fn choice<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u32) as usize]
    }
    fn below(&mut self, n: u32) -> u32 {
        if n == 1 {
            return 0; // NumPy draws nothing here
        }
        loop {
            let m = u64::from(self.next_u32()) * u64::from(n);
            if m as u32 >= n.wrapping_neg() % n {
                return (m >> 32) as u32;
            }
        }
    }
    /// `size` different numbers below n (`rng.choice(n, size, replace=False)`).
    pub fn sample(&mut self, n: usize, size: usize) -> Vec<usize> {
        let mut out: Vec<usize>;
        let first = if n > 10_000 && size > n / 50 {
            out = (0..n).collect();
            (n - size).max(1)
        } else {
            let mut seen = std::collections::HashSet::new();
            out = Vec::with_capacity(size);
            for j in n - size..n {
                let x = self.below(j as u32 + 1) as usize;
                let x = if seen.insert(x) { x } else { j };
                seen.insert(x);
                out.push(x);
            }
            1
        };
        for i in (first..out.len()).rev() {
            let j = self.below(i as u32 + 1) as usize;
            out.swap(i, j);
        }
        out.split_off(out.len() - size)
    }
    /// The numbers below n in random order (`rng.permutation(n)`).
    pub fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut out: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            // unlike the other draws: the low bits of a number, again and again until they are no more than i
            let mask = (i + 1).next_power_of_two() as u32 - 1;
            let j = loop {
                let x = (self.next_u32() & mask) as usize;
                if x <= i {
                    break x;
                }
            };
            out.swap(i, j);
        }
        out
    }
    /// lo <= x < hi, one draw (`rng.integers(lo, hi)`).
    pub fn integers(&mut self, lo: i64, hi: i64) -> i64 {
        lo + i64::from(self.below((hi - lo) as u32))
    }
    /// `choice(len(w), p=w / sum(w))`: an index, drawn with these weights.
    pub fn weighted(&mut self, w: &[f64]) -> usize {
        let total: f64 = w.iter().sum();
        let u = self.unit();
        let mut c = 0.0;
        let cdf: Vec<f64> = w.iter().map(|w| { c += w / total; c }).collect();
        cdf.iter().position(|c| u < c / cdf[w.len() - 1]).unwrap_or(w.len() - 1)
    }
    /// 0 <= x < 1 (`rng.uniform()`, `rng.random()`).
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    /// `rng.uniform(lo, hi, n)`; arrays of more dimensions are filled last axis first.
    pub fn uniforms(&mut self, lo: f64, hi: f64, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.uniform(lo, hi)).collect()
    }
    /// `rng.normal(mean, sd, 3)`.
    pub fn normal3(&mut self, mean: f64, sd: f64) -> crate::geom::V3 {
        crate::geom::V3(std::array::from_fn(|_| self.normal(mean, sd)))
    }
    /// `rng.standard_exponential()`.
    pub fn exponential(&mut self) -> f64 {
        let (k, w, f) = ziggurat_exp();
        loop {
            let r = self.next_u64() >> 3;
            let (i, m) = ((r & 255) as usize, r >> 8);
            let x = m as f64 * w[i];
            if m < k[i] {
                return x;
            }
            if i == 0 {
                return RE - (-self.unit()).ln_1p();
            } else if (f[i - 1] - f[i]) * self.unit() + f[i] < (-x).exp() {
                return x;
            }
        }
    }
    /// `rng.dirichlet((1, 1, 1))`: three shares that add up to 1.
    pub fn shares(&mut self) -> [f64; 3] {
        let e: [f64; 3] = std::array::from_fn(|_| self.exponential());
        e.map(|x| x / (e[0] + e[1] + e[2]))
    }
    pub fn normal(&mut self, mean: f64, sd: f64) -> f64 {
        let (k, w, f) = ziggurat();
        loop {
            let r = self.next_u64();
            let (i, neg, m) = ((r & 255) as usize, r >> 8 & 1 == 1, r >> 9 & 0x000f_ffff_ffff_ffff);
            let x = m as f64 * w[i] * if neg { -1.0 } else { 1.0 };
            if m < k[i] {
                return mean + sd * x;
            }
            if i == 0 {
                loop {
                    let a = -(-self.unit()).ln_1p() / R;
                    let b = -(-self.unit()).ln_1p();
                    if b + b > a * a {
                        return mean + sd * if m >> 8 & 1 == 1 { -(R + a) } else { R + a };
                    }
                }
            } else if (f[i - 1] - f[i]) * self.unit() + f[i] < (-0.5 * x * x).exp() {
                return mean + sd * x;
            }
        }
    }
}

#[cfg(test)]
mod integer_draws {
    use super::Rng;

    /// `r = np.random.default_rng(7)`: six of `r.integers(4, 120)`, `r.normal(size=3)`, `r.integers(0, 5)`, `r.random()`.
    #[test]
    fn integers_and_normal3_as_numpy() {
        let mut r = Rng::new(7);
        let got: Vec<i64> = (0..6).map(|_| r.integers(4, 120)).collect();
        assert_eq!(got, [113, 76, 83, 108, 71, 93]);
        let n = r.normal3(0.0, 1.0);
        for (a, b) in n.0.iter().zip([-0.8905918387572742, -0.45467078517172255, -0.9916465549964624]) {
            assert!((a - b).abs() < 1e-8, "{a} {b}");
        }
        assert_eq!(r.integers(0, 5), 4);
        assert!((r.unit() - 0.8212284183827663).abs() < 1e-15);
    }

    /// `r = np.random.default_rng(7)`: `r.permutation(16)`, `r.random()`.
    #[test]
    fn permutation_as_numpy() {
        let mut r = Rng::new(7);
        assert_eq!(r.permutation(16), [3, 10, 6, 8, 1, 14, 0, 7, 4, 13, 15, 2, 12, 5, 9, 11]);
        assert!((r.unit() - 0.2784256121007733).abs() < 1e-15);
    }

    /// `r = np.random.default_rng(297)`: `r.uniform()`, the first `uniform()` of each of `r.spawn(2)`, `r.uniform()`.
    #[test]
    fn spawn_as_numpy() {
        let mut r = Rng::new(297);
        let got = [r.unit(), r.spawn().unit(), r.spawn().unit(), r.unit()];
        for (a, b) in got.iter().zip([0.07455011019350122, 0.4765680469320218, 0.5643389056092794, 0.27540269719831956]) {
            assert!((a - b).abs() < 1e-15, "{a} {b}");
        }
    }

    /// `r = np.random.default_rng(7)`: the sum of 2000 `r.standard_exponential()`, `r.dirichlet((1, 1, 1))`, `r.random()`.
    #[test]
    fn exponential_and_shares_as_numpy() {
        let mut r = Rng::new(7);
        let sum: f64 = (0..2000).map(|_| r.exponential()).sum();
        assert!((sum - 1995.1470632476046).abs() < 1e-7, "{sum}");
        for (a, b) in r.shares().iter().zip([0.18175108353241123, 0.6117710293575656, 0.20647788711002332]) {
            assert!((a - b).abs() < 1e-8, "{a} {b}");
        }
        assert!((r.unit() - 0.11444101731165734).abs() < 1e-15);
    }
}
