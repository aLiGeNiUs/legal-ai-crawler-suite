use std::collections::HashMap;
use std::sync::RwLock;

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

pub fn compute_simhash(text: &str) -> u64 {
    let tokens = tokenize_normalized(text);
    if tokens.is_empty() {
        return 0;
    }

    let mut weights = [0i32; 64];
    if tokens.len() == 1 {
        accumulate_hash(&mut weights, fnv1a_64(&tokens[0]));
    } else {
        for pair in tokens.windows(2) {
            let mut shingle = String::with_capacity(pair[0].len() + pair[1].len() + 1);
            shingle.push_str(&pair[0]);
            shingle.push(' ');
            shingle.push_str(&pair[1]);
            accumulate_hash(&mut weights, fnv1a_64(&shingle));
        }
    }

    let mut fingerprint = 0u64;
    for (bit, &w) in weights.iter().enumerate() {
        if w > 0 {
            fingerprint |= 1u64 << bit;
        }
    }
    fingerprint
}

pub fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

fn accumulate_hash(weights: &mut [i32; 64], h: u64) {
    for (bit, w) in weights.iter_mut().enumerate() {
        if (h & (1u64 << bit)) != 0 {
            *w += 1;
        } else {
            *w -= 1;
        }
    }
}

fn fnv1a_64(s: &str) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for b in s.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn tokenize_normalized(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut buf = String::new();

    for ch in text.chars() {
        let code = ch as u32;
        // تجاهل التشكيل العربي والتطويل
        if (0x064B..=0x065F).contains(&code) || code == 0x0670 || code == 0x0640 {
            continue;
        }
        if ch.is_alphanumeric() {
            match ch {
                'أ' | 'إ' | 'آ' | 'ٱ' => buf.push('ا'),
                'ى' => buf.push('ي'),
                'ة' => buf.push('ه'),
                _ => {
                    for lower in ch.to_lowercase() {
                        buf.push(lower);
                    }
                }
            }
        } else if !buf.is_empty() {
            tokens.push(std::mem::take(&mut buf));
        }
    }
    if !buf.is_empty() {
        tokens.push(buf);
    }
    tokens
}

fn split_bands(fp: u64) -> [u16; 4] {
    [
        (fp >> 48) as u16,
        ((fp >> 32) & 0xFFFF) as u16,
        ((fp >> 16) & 0xFFFF) as u16,
        (fp & 0xFFFF) as u16,
    ]
}

struct SimHashState {
    bands: [HashMap<u16, Vec<u64>>; 4],
    all: Vec<u64>,
    count: usize,
}

pub struct SimHashIndex {
    max_distance: u32,
    state: RwLock<SimHashState>,
}

impl SimHashIndex {
    pub fn new(max_distance: u32) -> Self {
        Self {
            max_distance,
            state: RwLock::new(SimHashState {
                bands: [
                    HashMap::new(),
                    HashMap::new(),
                    HashMap::new(),
                    HashMap::new(),
                ],
                all: Vec::new(),
                count: 0,
            }),
        }
    }

    /// يفحص إن كان النص شبه مكرر، وإن كان فريداً يضيف بصمته في عملية ذرية واحدة.
    pub fn check_and_add(&self, text: &str) -> (bool, u64, i32) {
        let fp = compute_simhash(text);
        if fp == 0 && text.trim().is_empty() {
            return (false, 0, -1);
        }

        let mut st = self.state.write().expect("simhash lock poisoned");
        let (is_dup, dist) = self.find_match_locked(&st, fp);
        if is_dup {
            return (true, fp, dist);
        }

        let keys = split_bands(fp);
        for b in 0..4 {
            st.bands[b].entry(keys[b]).or_default().push(fp);
        }
        if self.max_distance > 3 {
            st.all.push(fp);
        }
        st.count += 1;
        (false, fp, dist)
    }

    fn find_match_locked(&self, st: &SimHashState, fp: u64) -> (bool, i32) {
        let mut best_dist: i32 = -1;

        if self.max_distance <= 3 {
            let keys = split_bands(fp);
            for b in 0..4 {
                if let Some(candidates) = st.bands[b].get(&keys[b]) {
                    for &cand in candidates {
                        let d = hamming_distance(fp, cand) as i32;
                        if best_dist == -1 || d < best_dist {
                            best_dist = d;
                        }
                        if d <= self.max_distance as i32 {
                            return (true, d);
                        }
                    }
                }
            }
            return (false, best_dist);
        }

        for &cand in &st.all {
            let d = hamming_distance(fp, cand) as i32;
            if best_dist == -1 || d < best_dist {
                best_dist = d;
            }
            if d <= self.max_distance as i32 {
                return (true, d);
            }
        }
        (false, best_dist)
    }

    pub fn count(&self) -> usize {
        self.state.read().map(|s| s.count).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simhash_arabic_normalization() {
        let plain = "انشاء زاحف شبكي قانوني يحترم ملف الروبوتات ويحفظ البيانات في قاعدة مستقرة";
        let diacritized = "إِنْشَــاءُ زَاحِفٍ شَبَكِيٍّ قَانُونِيٍّ يَحْتَرِمُ مَلَفَّ الرُّوبُوتَاتِ وَيَحْفَظُ البَيَانَاتِ فِي قَاعِدَةٍ مُسْتَقِرَّةٍ";

        let fp1 = compute_simhash(plain);
        let fp2 = compute_simhash(diacritized);
        assert_eq!(hamming_distance(fp1, fp2), 0);
    }

    #[test]
    fn test_simhash_arabic_near_duplicate() {
        let index = SimHashIndex::new(3);
        let mut base = String::new();
        for i in 1..=30 {
            base.push_str(&format!(
                "القسم رقم {i} يشرح قواعد بناء الزاحف الشبكي القانوني بلغة راست مع احترام ملف روبوتس وتنظيم معدل الطلبات باستخدام خوارزمية دلو الرموز وفحص تكرار الروابط عبر فلتر بلوم وتنظيف الصفحات قبل حفظها. "
            ));
        }

        let doc1 = format!("{base}آخر تحديث للصفحة عام 2025");
        let doc2 = format!(
            "القِسْمُ رَقْمُ {}آخر تحديث للصفحة عام 2026",
            base.trim_start_matches("القسم رقم ")
        );
        let doc3 = "دليل برمجة شبكات الاستشعار الصناعية وتصحيح أخطاء بروتوكولات التحكم الآلي والمحركات الكهربائية في المصانع الذكية الحديثة";

        let (dup1, fp1, _) = index.check_and_add(&doc1);
        assert!(!dup1);

        let (dup2, fp2, _) = index.check_and_add(&doc2);
        let dist12 = hamming_distance(fp1, fp2);
        assert!(dup2, "expected near-duplicate Arabic page to be caught, dist={dist12}");
        println!("Rust SimHash doc1 vs doc2 Hamming distance = {dist12} (fp1={fp1:016x})");

        let (dup3, fp3, _) = index.check_and_add(doc3);
        let dist13 = hamming_distance(fp1, fp3);
        assert!(!dup3, "expected unrelated doc3 to be unique, dist={dist13}");
        println!("Rust SimHash doc1 vs doc3 Hamming distance = {dist13}");
    }
}