package engine

import (
	"container/heap"
	"context"
	"sync"
)

// FrontierItem يمثل رابطاً بانتظار الزحف مع عمقه وأولويته.
type FrontierItem struct {
	URL      string
	Depth    int
	Priority float64 // كلما كبرت القيمة ارتفعت الأولوية ضمن نفس العمق
	seq      uint64
}

type frontierHeap []FrontierItem

func (h frontierHeap) Len() int { return len(h) }
func (h frontierHeap) Less(i, j int) bool {
	// أولاً BFS (الأقرب للجذر أولاً)، ثم الأعلى أولوية، ثم الأقدم دخولاً
	if h[i].Depth != h[j].Depth {
		return h[i].Depth < h[j].Depth
	}
	if h[i].Priority != h[j].Priority {
		return h[i].Priority > h[j].Priority
	}
	return h[i].seq < h[j].seq
}
func (h frontierHeap) Swap(i, j int) { h[i], h[j] = h[j], h[i] }
func (h *frontierHeap) Push(x any)   { *h = append(*h, x.(FrontierItem)) }
func (h *frontierHeap) Pop() any {
	old := *h
	n := len(old)
	item := old[n-1]
	*h = old[:n-1]
	return item
}

// Frontier طابور الروابط المركزي الآمن للتزامن مع تتبع المهام الجارية.
type Frontier struct {
	mu       sync.Mutex
	cond     *sync.Cond
	pq       frontierHeap
	nextSeq  uint64
	inFlight int
	maxQueue int
	closed   bool
}

// NewFrontier ينشئ طابور الروابط بحد أقصى للحجم لحماية الذاكرة.
func NewFrontier(maxQueue int) *Frontier {
	if maxQueue <= 0 {
		maxQueue = 250_000
	}
	f := &Frontier{
		maxQueue: maxQueue,
	}
	f.cond = sync.NewCond(&f.mu)
	heap.Init(&f.pq)
	return f
}

// Push يضيف رابطاً جديداً إلى الطابور.
func (f *Frontier) Push(item FrontierItem) bool {
	f.mu.Lock()
	defer f.mu.Unlock()

	if f.closed || len(f.pq) >= f.maxQueue {
		return false
	}
	f.nextSeq++
	item.seq = f.nextSeq
	heap.Push(&f.pq, item)
	f.cond.Signal()
	return true
}

// Pop يسحب الرابط التالي للزحف؛ يعيد false عند اكتمال العمل أو إغلاق الطابور.
func (f *Frontier) Pop(ctx context.Context) (FrontierItem, bool) {
	f.mu.Lock()
	defer f.mu.Unlock()

	for len(f.pq) == 0 {
		if f.closed || f.inFlight == 0 || ctx.Err() != nil {
			return FrontierItem{}, false
		}
		f.cond.Wait()
	}

	if f.closed || ctx.Err() != nil {
		return FrontierItem{}, false
	}

	item := heap.Pop(&f.pq).(FrontierItem)
	f.inFlight++
	return item, true
}

// Done يُستدعى بعد انتهاء العامل من معالجة الرابط المسحوب.
func (f *Frontier) Done() {
	f.mu.Lock()
	if f.inFlight > 0 {
		f.inFlight--
	}
	if len(f.pq) == 0 && f.inFlight == 0 {
		f.cond.Broadcast()
	}
	f.mu.Unlock()
}

// Close يغلق الطابور ويوقظ جميع العمال المنتظرين للخروج الفوري.
func (f *Frontier) Close() {
	f.mu.Lock()
	f.closed = true
	f.cond.Broadcast()
	f.mu.Unlock()
}

// Len يعيد عدد الروابط المنتظرة حالياً في الطابور.
func (f *Frontier) Len() int {
	f.mu.Lock()
	defer f.mu.Unlock()
	return len(f.pq)
}