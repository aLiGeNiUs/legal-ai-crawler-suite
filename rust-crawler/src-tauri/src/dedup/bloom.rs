use std::sync::RwLock;

use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct BloomStats {
    pub total_bits: u64,
    pub hash_functions: u64,
    pub inserted_count: u64,
    pub memory_bytes: u64,
    pub target_fp_rate: f64,
}

struct BloomInner {
    bits: Vec<u64>,
    count: u64,
}

pub struct BloomFilter {
    inner: RwLock<BloomInner>,
    m: u64,
    k: u64,
    fp_rate: f64,
}

impl BloomFilter {
    pub fn new(expected_items: u64, fp_rate: f64) -> Self {
        let items = expected_items.max(1000);
        let rate = if fp_rate <= 0.0 || fp_rate >= 0.5 {
            0.001
        } else {
            fp_rate
        };

        let ln2 = std::f64::consts::LN_2;
        let m_float = -(items as f64) * rate.ln() / (ln2 * ln2);
        let m = (m_float.ceil() as u64).max(64);
        let k_float = (m as f64 / items as f64) * ln2;
        let k = (k_float.ceil() as u64).max(1);

        let words = m.div_ceil(64) as usize;
        Self {
            inner: RwLock::new(BloomInner {
                bits: vec![0u64; words],
                count: 0,
            }),
            m,
            k,
            fp_rate: rate,
        }
    }

    fn hash_pair(key: &str) -> (u64, u64) {
        let digest = Sha256::digest(key.as_bytes());
        let h1 = u64::from_le_bytes(digest[0..8].try_into().expect("sha256 slice 0..8"));
        let h2 = u64::from_le_bytes(digest[8..16].try_into().expect("sha256 slice 8..16")) | 1;
        (h1, h2)
    }

    pub fn test(&self, key: &str) -> bool {
        let (h1, h2) = Self::hash_pair(key);
        let guard = self.inner.read().expect("bloom lock poisoned");

        for i in 0..self.k {
            let idx = h1.wrapping_add(i.wrapping_mul(h2)) % self.m;
            let word = (idx / 64) as usize;
            let mask = 1u64 << (idx % 64);
            if (guard.bits[word] & mask) == 0 {
                return false;
            }
        }
        true
    }

    pub fn add(&self, key: &str) {
        let (h1, h2) = Self::hash_pair(key);
        let mut guard = self.inner.write().expect("bloom lock poisoned");

        for i in 0..self.k {
            let idx = h1.wrapping_add(i.wrapping_mul(h2)) % self.m;
            let word = (idx / 64) as usize;
            guard.bits[word] |= 1u64 << (idx % 64);
        }
        guard.count += 1;
    }

    /// يفحص وجود الرابط ويضيفه في عملية ذرية واحدة؛ يعيد true إذا كان موجوداً مسبقاً.
    pub fn test_and_add(&self, key: &str) -> bool {
        let (h1, h2) = Self::hash_pair(key);
        let mut guard = self.inner.write().expect("bloom lock poisoned");

        let mut already_present = true;
        for i in 0..self.k {
            let idx = h1.wrapping_add(i.wrapping_mul(h2)) % self.m;
            let word = (idx / 64) as usize;
            let mask = 1u64 << (idx % 64);
            if (guard.bits[word] & mask) == 0 {
                already_present = false;
                guard.bits[word] |= mask;
            }
        }
        if !already_present {
            guard.count += 1;
        }
        already_present
    }

    pub fn stats(&self) -> BloomStats {
        let guard = self.inner.read().expect("bloom lock poisoned");
        BloomStats {
            total_bits: self.m,
            hash_functions: self.k,
            inserted_count: guard.count,
            memory_bytes: (guard.bits.len() as u64) * 8,
            target_fp_rate: self.fp_rate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bloom_memory_and_accuracy() {
        let bf = BloomFilter::new(100_000, 0.001);

        assert!(!bf.test_and_add("https://example.com/article/1"));
        assert!(bf.test_and_add("https://example.com/article/1"));
        assert!(bf.test("https://example.com/article/1"));

        for i in 0..10_000 {
            bf.add(&format!("https://example.com/page/{i}"));
        }

        let stats = bf.stats();
        assert!(stats.memory_bytes < 200 * 1024);
        println!(
            "Rust BloomFilter(100k, 0.1% FP) => RAM: {:.2} KB | k={} hashes",
            stats.memory_bytes as f64 / 1024.0,
            stats.hash_functions
        );
    }
}