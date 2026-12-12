package engine

import "testing"

func TestSubdomainHostMatchingRules(t *testing.T) {
	seeds := []string{
		"https://www.uobasrah.edu.iq/",
		"http://127.0.0.1:8080/",
	}
	allowed, roots := buildHostRules(seeds)

	if !isHostAllowed("www.uobasrah.edu.iq", allowed, roots, false) {
		t.Fatal("expected exact seed host to be allowed")
	}
	if isHostAllowed("library.uobasrah.edu.iq", allowed, roots, false) {
		t.Fatal("expected subdomain to be blocked when includeSubdomains=false")
	}
	if isHostAllowed("uobasrah.edu.iq", allowed, roots, false) {
		t.Fatal("expected bare root to be blocked when seed has www and includeSubdomains=false")
	}

	for _, okHost := range []string{
		"uobasrah.edu.iq",
		"library.uobasrah.edu.iq",
		"en.sustainability.uobasrah.edu.iq",
		"127.0.0.1",
	} {
		if !isHostAllowed(okHost, allowed, roots, true) {
			t.Fatalf("expected %q to be allowed with includeSubdomains=true", okHost)
		}
	}

	for _, badHost := range []string{
		"myuobasrah.edu.iq",
		"uobasrah.edu.iq.evil.com",
		"evil.127.0.0.1",
		"bjas.bajas.edu.iq",
	} {
		if isHostAllowed(badHost, allowed, roots, true) {
			t.Fatalf("expected %q to be rejected with includeSubdomains=true", badHost)
		}
	}
}

func TestDynamicBloomCapacityScaling(t *testing.T) {
	if got := computeBloomCapacity(100, 500); got != 10_000 {
		t.Fatalf("got %d, want 10000", got)
	}
	if got := computeBloomCapacity(3000, 15000); got != 22_500 {
		t.Fatalf("got %d, want 22500", got)
	}
	if got := computeBloomCapacity(10000, 50000); got != 75_000 {
		t.Fatalf("got %d, want 75000", got)
	}
}
