/// Minimal deterministic RNG so a given `(program, contract, seed)` reproduces
/// an identical trace — required for the mutation / `CALL`-corruption rolls and
/// for leaderboard determinism (see ISA §"Determinism boundary").
///
/// This is `xorshift64` — not cryptographic, just stable, fast, and seedable.
#[derive(Clone, Debug)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {

    pub fn new(seed: u64) -> Self {
        // Mix the seed so an all-zero seed doesn't land on xorshift's fixed point.
        Self {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Returns true with probability `numerator / denominator`
    /// (e.g. `chance(1, 4)` → 25%, the `XOR` mutation roll when `HM > 128`).
    pub fn chance(&mut self, numerator: u64, denominator: u64) -> bool {
        self.next_u64() % denominator < numerator
    }
}
