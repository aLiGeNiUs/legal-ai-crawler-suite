package dedup

import (
	"hash/fnv"
	"math/bits"
	"strings"
	"sync"
	"unicode"
)

// ComputeSimHash يحسب بصمة SimHash بحجم 64-bit لنص الصفحة مع تطبيع متعدد اللغات والعربية.
func ComputeSimHash(text string) uint64 {
	tokens := tokenizeNormalized(text)
	if len(tokens) == 0 {
		return 0
	}

	var weights [64]int

	if len(tokens) == 1 {
		accumulateHash(&weights, hash64(tokens[0]))
	} else {
		for i := 0; i < len(tokens)-1; i++ {
			shingle := tokens[i] + " " + tokens[i+1]
			accumulateHash(&weights, hash64(shingle))
		}
	}

	var fingerprint uint64
	for bit := 0; bit < 64; bit++ {
		if weights[bit] > 0 {
			fingerprint |= 1 << uint(bit)
		}
	}
	return fingerprint
}

// HammingDistance يحسب عدد البتات المختلفة بين بصمتين باستخدام تعليمة العتاد POPCNT.
func HammingDistance(a, b uint64) int {
	return bits.OnesCount64(a ^ b)
}

func accumulateHash(weights *[64]int, h uint64) {
	for bit := 0; bit < 64; bit++ {
		if (h & (1 << uint(bit))) != 0 {
			weights[bit]++
		} else {
			weights[bit]--
		}
	}
}

func hash64(s string) uint64 {
	h := fnv.New64a()
	_, _ = h.Write([]byte(s))
	return h.Sum64()
}

func tokenizeNormalized(text string) []string {
	var tokens []string
	var buf strings.Builder

	flush := func() {
		if buf.Len() > 0 {
			tokens = append(tokens, buf.String())
			buf.Reset()
		}
	}

	for _, r := range text {
		// تجاهل التشكيل العربي والتطويل
		if (r >= 0x064B && r <= 0x065F) || r == 0x0670 || r == 0x0640 {
			continue
		}
		if unicode.IsLetter(r) || unicode.IsNumber(r) {
			buf.WriteRune(normalizeRune(r))
		} else {
			flush()
		}
	}
	flush()
	return tokens
}

func normalizeRune(r rune) rune {
	switch r {
	case 'أ', 'إ', 'آ', 'ٱ':
		return 'ا'
	case 'ى':
		return 'ي'
	case 'ة':
		return 'ه'
	default:
		return unicode.ToLower(r)
	}
}

// SimHashIndex فهرس سريع لكشف الصفحات شبه المكررة باستخدام مبدأ برج الحمام (4 نطاقات × 16 بت).
type SimHashIndex struct {
	mu          sync.RWMutex
	maxDistance int
	bands       [4]map[uint16][]uint64
	all         []uint64
	count       int
}

// NewSimHashIndex ينشئ فهرس كشف التكرار (العتبة القياسية للويب هي 3 بتات).
func NewSimHashIndex(maxDistance int) *SimHashIndex {
	if maxDistance < 0 {
		maxDistance = 3
	}
	idx := &SimHashIndex{
		maxDistance: maxDistance,
	}
	for i := 0; i < 4; i++ {
		idx.bands[i] = make(map[uint16][]uint64)
	}
	return idx
}

func splitBands(fp uint64) [4]uint16 {
	return [4]uint16{
		uint16(fp >> 48),
		uint16((fp >> 32) & 0xFFFF),
		uint16((fp >> 16) & 0xFFFF),
		uint16(fp & 0xFFFF),
	}
}

// CheckAndAdd يفحص إن كان النص شبه مكرر، وإن كان فريداً يضيف بصمته في عملية ذرية واحدة.
func (idx *SimHashIndex) CheckAndAdd(text string) (isDuplicate bool, fp uint64, closestDistance int) {
	fp = ComputeSimHash(text)
	if fp == 0 && strings.TrimSpace(text) == "" {
		return false, 0, 64
	}

	idx.mu.Lock()
	defer idx.mu.Unlock()

	isDup, dist := idx.findMatchLocked(fp)
	if isDup {
		return true, fp, dist
	}

	idx.insertLocked(fp)
	return false, fp, dist
}

func (idx *SimHashIndex) findMatchLocked(fp uint64) (bool, int) {
	bestDist := -1

	// عند maxDistance <= 3 يضمن مبدأ برج الحمام تطابق نطاق واحد على الأقل بدقة 100%
	if idx.maxDistance <= 3 {
		keys := splitBands(fp)
		for b := 0; b < 4; b++ {
			candidates := idx.bands[b][keys[b]]
			for _, cand := range candidates {
				d := HammingDistance(fp, cand)
				if bestDist == -1 || d < bestDist {
					bestDist = d
				}
				if d <= idx.maxDistance {
					return true, d
				}
			}
		}
		return false, bestDist
	}

	for _, cand := range idx.all {
		d := HammingDistance(fp, cand)
		if bestDist == -1 || d < bestDist {
			bestDist = d
		}
		if d <= idx.maxDistance {
			return true, d
		}
	}
	return false, bestDist
}

func (idx *SimHashIndex) insertLocked(fp uint64) {
	keys := splitBands(fp)
	for b := 0; b < 4; b++ {
		idx.bands[b][keys[b]] = append(idx.bands[b][keys[b]], fp)
	}
	if idx.maxDistance > 3 {
		idx.all = append(idx.all, fp)
	}
	idx.count++
}

// Count يعيد عدد الصفحات الفريدة المفهرسة حالياً.
func (idx *SimHashIndex) Count() int {
	idx.mu.RLock()
	defer idx.mu.RUnlock()
	return idx.count
}