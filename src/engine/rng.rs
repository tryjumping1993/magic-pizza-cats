use std::sync::atomic::{AtomicU64, Ordering};

/// Deterministic or system random number generator interface matching JS `() => number` in `[0, 1)`.
pub trait Rng {
    /// Returns a float uniformly distributed in `[0.0, 1.0)`.
    fn next_f64(&mut self) -> f64;

    /// Returns a random index in `0..len` (returns 0 if `len == 0`).
    fn gen_index(&mut self, len: usize) -> usize {
        if len == 0 {
            return 0;
        }
        let idx = (self.next_f64() * (len as f64)).floor() as usize;
        idx.min(len - 1)
    }

    /// Returns `true` with probability `p`.
    fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < p
    }
}

/// Extension methods usable on both concrete `Rng` types and `dyn Rng` trait objects.
pub trait RngExt: Rng {
    /// Fisher-Yates shuffle matching JS `shuffle(arr, rng)`.
    fn shuffle<T>(&mut self, slice: &mut [T]) {
        if slice.len() <= 1 {
            return;
        }
        for i in (1..slice.len()).rev() {
            let j = self.gen_index(i + 1);
            slice.swap(i, j);
        }
    }

    /// Picks a random element from a non-empty slice.
    fn pick<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
        if slice.is_empty() {
            None
        } else {
            Some(&slice[self.gen_index(slice.len())])
        }
    }
}

impl<R: Rng + ?Sized> RngExt for R {}

impl<R: Rng + ?Sized> Rng for &mut R {
    fn next_f64(&mut self) -> f64 {
        (**self).next_f64()
    }
}

/// Mulberry32 PRNG matching the `seeded(seed)` generator in the JS test suite.
#[derive(Debug, Clone)]
pub struct SeededRng {
    state: u32,
}

impl SeededRng {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }
}

impl Rng for SeededRng {
    fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6D2B_79F5);
        let mut t = (self.state ^ (self.state >> 15)).wrapping_mul(1 | self.state);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        let out = t ^ (t >> 14);
        (out as f64) / 4_294_967_296.0
    }
}

/// Fixed cycling sequence RNG matching `fixedRng(seq)` in tests.
#[derive(Debug, Clone)]
pub struct SeqRng {
    seq: Vec<f64>,
    idx: usize,
}

impl SeqRng {
    pub fn new(seq: impl Into<Vec<f64>>) -> Self {
        let v = seq.into();
        assert!(!v.is_empty(), "SeqRng requires a non-empty sequence");
        Self { seq: v, idx: 0 }
    }

    pub fn constant(val: f64) -> Self {
        Self::new(vec![val])
    }

    pub fn default_fixed() -> Self {
        Self::new(vec![0.2, 0.7, 0.4, 0.9, 0.1])
    }
}

impl Rng for SeqRng {
    fn next_f64(&mut self) -> f64 {
        let v = self.seq[self.idx % self.seq.len()];
        self.idx = self.idx.wrapping_add(1);
        v
    }
}

/// System RNG backed by `rand::rng()`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemRng;

impl Rng for SystemRng {
    fn next_f64(&mut self) -> f64 {
        let mut r = rand::rng();
        rand::Rng::random::<f64>(&mut r)
    }
}

static UID_SEQ: AtomicU64 = AtomicU64::new(1);

/// Generates a unique string identifier with the given prefix.
pub fn make_uid(prefix: &str) -> String {
    let seq = UID_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{seq}")
}
