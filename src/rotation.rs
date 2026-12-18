//! Picks wallpapers for rotation, including one different image per monitor.

/// Picks `count` pool indices for one rotation step.
///
/// Random order: distinct indices (as far as the pool allows), none equal to
/// `previous` when the pool has room. Sequential order: consecutive indices
/// after `previous`. `entropy` is any changing number (e.g. a clock reading).
pub fn pick_indices(pool_len: usize, count: usize, previous: usize, random: bool, entropy: u64) -> Vec<usize> {
    if pool_len == 0 || count == 0 {
        return Vec::new();
    }
    if !random {
        return (0..count).map(|i| (previous + 1 + i) % pool_len).collect();
    }
    let mut state = entropy ^ 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        // xorshift64*: cheap, good enough for shuffling wallpapers.
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let mut picked: Vec<usize> = Vec::with_capacity(count);
    for _ in 0..count {
        let free = |i: usize, picked: &[usize]| !picked.contains(&i) && (pool_len < 2 || i != previous % pool_len);
        let mut candidate = (next() % pool_len as u64) as usize;
        let mut tries = 0;
        while !free(candidate, &picked) && tries < pool_len {
            candidate = (candidate + 1) % pool_len;
            tries += 1;
        }
        if !free(candidate, &picked) {
            // Pool smaller than the screen count: repeats are unavoidable.
            candidate = (next() % pool_len as u64) as usize;
        }
        picked.push(candidate);
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_inputs() {
        assert!(pick_indices(0, 2, 0, true, 1).is_empty());
        assert!(pick_indices(5, 0, 0, true, 1).is_empty());
    }

    #[test]
    fn random_is_distinct_and_avoids_previous() {
        for seed in 0..500u64 {
            let v = pick_indices(6, 2, 3, true, seed);
            assert_eq!(v.len(), 2);
            assert_ne!(v[0], v[1], "seed {seed}");
            assert!(v.iter().all(|&i| i != 3 && i < 6), "seed {seed}");
        }
    }

    #[test]
    fn small_pool_still_returns_valid() {
        let v = pick_indices(2, 3, 0, true, 7);
        assert_eq!(v.len(), 3);
        assert!(v.iter().all(|&i| i < 2));
        assert_eq!(pick_indices(1, 2, 0, true, 7), vec![0, 0]);
    }

    #[test]
    fn sequential_walks_forward() {
        assert_eq!(pick_indices(5, 2, 3, false, 0), vec![4, 0]);
    }
}
