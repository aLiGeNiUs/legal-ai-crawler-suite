package dedup

import (
	"fmt"
	"strings"
	"testing"
)

func TestBloomFilterMemoryAndAccuracy(t *testing.T) {
	bf := NewBloomFilter(100_000, 0.001)

	if bf.TestAndAdd("https://example.com/article/1") {
		t.Fatal("expected first insert to return false")
	}
	if !bf.TestAndAdd("https://example.com/article/1") {
		t.Fatal("expected duplicate insert to return true")
	}

	for i := 0; i < 10_000; i++ {
		bf.Add(fmt.Sprintf("https://example.com/page/%d", i))
	}

	stats := bf.Stats()
	if stats.MemoryBytes > 200*1024 {
		t.Fatalf("expected bloom memory under 200 KB for 100k URLs, got %d bytes", stats.MemoryBytes)
	}
	t.Logf("BloomFilter(100k, 0.1%% FP) => RAM: %.2f KB | k=%d hashes",
		float64(stats.MemoryBytes)/1024.0, stats.HashFunctions)
}

func TestSimHashArabicNormalization(t *testing.T) {
	plain := "انشاء زاحف شبكي قانوني يحترم ملف الروبوتات ويحفظ البيانات في قاعدة مستقرة"
	diacritized := "إِنْشَــاءُ زَاحِفٍ شَبَكِيٍّ قَانُونِيٍّ يَحْتَرِمُ مَلَفَّ الرُّوبُوتَاتِ وَيَحْفَظُ البَيَانَاتِ فِي قَاعِدَةٍ مُسْتَقِرَّةٍ"

	fp1 := ComputeSimHash(plain)
	fp2 := ComputeSimHash(diacritized)
	dist := HammingDistance(fp1, fp2)

	if dist != 0 {
		t.Fatalf("expected exact 0 Hamming distance after Arabic normalization, got %d", dist)
	}
}

func TestSimHashArabicNearDuplicate(t *testing.T) {
	index := NewSimHashIndex(3)

	var body strings.Builder
	for i := 1; i <= 30; i++ {
		fmt.Fprintf(&body,
			"القسم رقم %d يشرح قواعد بناء الزاحف الشبكي القانوني بلغة جو مع احترام ملف روبوتس وتنظيم معدل الطلبات باستخدام خوارزمية دلو الرموز وفحص تكرار الروابط عبر فلتر بلوم وتنظيف الصفحات قبل حفظها. ",
			i,
		)
	}
	baseArticle := body.String()

	doc1 := baseArticle + "آخر تحديث للصفحة عام 2025"
	doc2 := "القِسْمُ رَقْمُ " + strings.TrimPrefix(baseArticle, "القسم رقم ") + "آخر تحديث للصفحة عام 2026"
	doc3 := "دليل برمجة شبكات الاستشعار الصناعية وتصحيح أخطاء بروتوكولات التحكم الآلي والمحركات الكهربائية في المصانع الذكية الحديثة"

	dup1, fp1, _ := index.CheckAndAdd(doc1)
	if dup1 {
		t.Fatal("expected doc1 to be unique")
	}

	dup2, fp2, dist2 := index.CheckAndAdd(doc2)
	actualDist12 := HammingDistance(fp1, fp2)
	if !dup2 {
		t.Fatalf("expected doc2 (near-duplicate web page) to be caught, actual Hamming=%d, indexDist=%d", actualDist12, dist2)
	}
	t.Logf("doc1 vs doc2 Hamming distance = %d (fp1=%016x, fp2=%016x)", actualDist12, fp1, fp2)

	dup3, fp3, _ := index.CheckAndAdd(doc3)
	actualDist13 := HammingDistance(fp1, fp3)
	if dup3 {
		t.Fatalf("expected doc3 (different topic) to be unique, actual Hamming=%d", actualDist13)
	}
	t.Logf("doc1 vs doc3 (different topic) Hamming distance = %d", actualDist13)
}