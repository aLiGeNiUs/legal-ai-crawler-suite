package dedup

import (
	"crypto/sha256"
	"encoding/binary"
	"math"
	"sync"
)

// BloomStats إحصائيات استهلاك ذاكرة فلتر بلوم لعرضها في الواجهة الرسومية.
type BloomStats struct {
	TotalBits      uint64
	HashFunctions  uint64
	InsertedCount  uint64
	MemoryBytes    uint64
	TargetFPRate   float64
}

// BloomFilter بنية احتمالية فائقة السرعة لمنع زيارة نفس الرابط مرتين.
type BloomFilter struct {
	mu      sync.RWMutex
	bits    []uint64
	m       uint64
	k       uint64
	count   uint64
	fpRate  float64
}

// NewBloomFilter ينشئ فلتر بلوم بالحجم الرياضي الأمثل لعدد الروابط ونسبة الخطأ المطلوبة.
func NewBloomFilter(expectedItems uint64, fpRate float64) *BloomFilter {
	if expectedItems < 1000 {
		expectedItems = 1000
	}
	if fpRate <= 0 || fpRate >= 0.5 {
		fpRate = 0.001 // 0.1% افتراضياً
	}

	ln2 := math.Ln2
	mFloat := -float64(expectedItems) * math.Log(fpRate) / (ln2 * ln2)
	m := uint64(math.Ceil(mFloat))
	if m < 64 {
		m = 64
	}

	kFloat := (float64(m) / float64(expectedItems)) * ln2
	k := uint64(math.Ceil(kFloat))
	if k < 1 {
		k = 1
	}

	words := (m + 63) / 64
	return &BloomFilter{
		bits:   make([]uint64, words),
		m:      m,
		k:      k,
		fpRate: fpRate,
	}
}

func hashPair(key string) (uint64, uint64) {
	sum := sha256.Sum256([]byte(key))
	h1 := binary.LittleEndian.Uint64(sum[0:8])
	h2 := binary.LittleEndian.Uint64(sum[8:16]) | 1 // عدد فردي غير صفري لضمان التغطية الكاملة
	return h1, h2
}

// Test يفحص ما إذا كان الرابط قد زير مسبقاً (زمن ثابت O(k)).
func (bf *BloomFilter) Test(key string) bool {
	h1, h2 := hashPair(key)

	bf.mu.RLock()
	defer bf.mu.RUnlock()

	for i := uint64(0); i < bf.k; i++ {
		idx := (h1 + i*h2) % bf.m
		if (bf.bits[idx/64] & (1 << (idx % 64))) == 0 {
			return false
		}
	}
	return true
}

// Add يضيف الرابط إلى الفلتر.
func (bf *BloomFilter) Add(key string) {
	h1, h2 := hashPair(key)

	bf.mu.Lock()
	defer bf.mu.Unlock()

	for i := uint64(0); i < bf.k; i++ {
		idx := (h1 + i*h2) % bf.m
		bf.bits[idx/64] |= 1 << (idx % 64)
	}
	bf.count++
}

// TestAndAdd يفحص وجود الرابط ويضيفه في عملية ذرية واحدة لمنع تضارب العمال المتزامنين.
// يعيد true إذا كان الرابط موجوداً بالفعل، وfalse إذا كان جديداً وتم تسجيله الآن.
func (bf *BloomFilter) TestAndAdd(key string) bool {
	h1, h2 := hashPair(key)

	bf.mu.Lock()
	defer bf.mu.Unlock()

	alreadyPresent := true
	for i := uint64(0); i < bf.k; i++ {
		idx := (h1 + i*h2) % bf.m
		wordIdx := idx / 64
		mask := uint64(1) << (idx % 64)
		if (bf.bits[wordIdx] & mask) == 0 {
			alreadyPresent = false
			bf.bits[wordIdx] |= mask
		}
	}

	if !alreadyPresent {
		bf.count++
	}
	return alreadyPresent
}

// Stats يعيد حجم الذاكرة المستهلك وعدد العناصر المسجلة.
func (bf *BloomFilter) Stats() BloomStats {
	bf.mu.RLock()
	defer bf.mu.RUnlock()

	return BloomStats{
		TotalBits:     bf.m,
		HashFunctions: bf.k,
		InsertedCount: bf.count,
		MemoryBytes:   uint64(len(bf.bits)) * 8,
		TargetFPRate:  bf.fpRate,
	}
}