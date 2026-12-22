package scan

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"xingyue-tools/internal/corpus"
)

func TestScanAggregation(t *testing.T) {
	cf := &corpus.ClassifiedFile{
		SchemaVersion: 1,
		Total:         3,
		Sources: []corpus.Classification{
			{
				ID: "SRC-0001", Name: "static", URL: "https://a", Hash: "sha256:a", Stratum: "STATIC",
				StrataAll: []string{"STATIC"}, EstimatedLevel: "C1",
				Features: corpus.Features{UTF8OK: true, APIsUsed: []string{}, APICalls: map[string]int{}},
			},
			{
				ID: "SRC-0002", Name: "js", URL: "https://b", Hash: "sha256:b", Stratum: "JS",
				StrataAll: []string{"JS"}, EstimatedLevel: "C2",
				Features: corpus.Features{
					HasJS: true, UTF8OK: true,
					APIsUsed: []string{"ajax", "base64Decode", "fooBar"},
					APICalls: map[string]int{"ajax": 2, "base64Decode": 1, "fooBar": 1},
					JSBlocks: 2, JSBytes: 4096,
				},
				Warnings: []string{"no_search_and_explore"},
			},
			{
				ID: "SRC-0003", Name: "webview-login", URL: "https://c", Hash: "sha256:c", Stratum: "WEBVIEW",
				StrataAll: []string{"LOGIN", "WEBVIEW", "JS"}, EstimatedLevel: "C3",
				Features: corpus.Features{
					HasJS: true, UsesWebView: true, NeedsLogin: true, UTF8OK: true,
					APIsUsed: []string{"ajax", "webView"}, APICalls: map[string]int{"ajax": 1, "webView": 1},
					RhinoExtHits: 2, RhinoExtPatterns: map[string]int{"for_each": 2},
				},
			},
		},
	}
	m := &corpus.Manifest{
		SchemaVersion: 1, SnapshotID: "t-3", Totals: corpus.ManifestTotals{ValidJSON: 3, Sampled: 3},
	}
	apis := []APIInfo{
		{Name: "ajax", Tier: "A", Priority: "P0", Status: "planned"},
		{Name: "base64Decode", Tier: "A", Priority: "P0", Status: "planned"},
		{Name: "webView", Tier: "C", Priority: "P1", Status: "planned"},
		{Name: "toast", Tier: "A", Priority: "P2", Status: "planned"},
	}
	res := Scan(cf, m, apis, ScanOptions{TopN: 10, ClassifiedPath: "classified.json", ManifestPath: "manifest.json"})

	if res.Scope.SnapshotID != "t-3" || res.Scope.Sampled != 3 {
		t.Errorf("scope=%+v", res.Scope)
	}
	if res.Totals.Sources != 3 || res.Totals.ByStratum["STATIC"] != 1 || res.Totals.ByStratum["JS"] != 1 || res.Totals.ByStratum["WEBVIEW"] != 1 {
		t.Errorf("totals=%+v", res.Totals)
	}
	if res.Totals.WithJS != 2 || res.Totals.UsesWebView != 1 || res.Totals.NeedsLogin != 1 || res.Totals.SourcesWithAnyAPI != 2 || res.Totals.RhinoExtSources != 1 {
		t.Errorf("totals=%+v", res.Totals)
	}
	if res.Totals.ByLevel["C1"] != 1 || res.Totals.ByLevel["C2"] != 1 || res.Totals.ByLevel["C3"] != 1 {
		t.Errorf("levels=%v", res.Totals.ByLevel)
	}
	if len(res.APIFreq) != 4 {
		t.Fatalf("api_freq len=%d", len(res.APIFreq))
	}
	first := res.APIFreq[0]
	if first.API != "ajax" || first.Sources != 2 || first.CallSites != 3 || first.StratumBreakdown["JS"] != 1 || first.StratumBreakdown["WEBVIEW"] != 1 {
		t.Errorf("first api freq=%+v", first)
	}
	if first.SourcesPct != 66.67 {
		t.Errorf("pct=%v", first.SourcesPct)
	}
	if len(res.UnlistedAPIs) != 1 || res.UnlistedAPIs[0].API != "fooBar" || res.UnlistedAPIs[0].Sources != 1 {
		t.Errorf("unlisted=%+v", res.UnlistedAPIs)
	}
	if res.RhinoExt.Sources != 1 || res.RhinoExt.Hits != 2 || res.RhinoExt.Patterns["for_each"] != 2 {
		t.Errorf("rhino=%+v", res.RhinoExt)
	}
	if len(res.TopRisk) == 0 || res.TopRisk[0].ID != "SRC-0003" {
		t.Errorf("top risk=%+v", res.TopRisk)
	}
	// Tier A: ajax(3 calls), base64Decode(1 call), toast => APIs=3, seen=2, P0=2/2, P1=0/0, callSites=4
	tsA := res.TierSummary[0]
	if tsA.Tier != "A" || tsA.APIs != 3 || tsA.APIsSeen != 2 || tsA.P0APIs != 2 || tsA.P0Seen != 2 || tsA.CallSites != 4 {
		t.Errorf("tier A=%+v", tsA)
	}
	tsC := res.TierSummary[2]
	if tsC.Tier != "C" || tsC.APIs != 1 || tsC.APIsSeen != 1 || tsC.P1APIs != 1 || tsC.P1Seen != 1 || tsC.CallSites != 1 {
		t.Errorf("tier C=%+v", tsC)
	}

	md := RenderMarkdown(res)
	for _, want := range []string{"静态兼容扫描报告", "`ajax`", "`fooBar`", "SRC-0003", "top"} {
		if want == "top" {
			continue
		}
		if !strings.Contains(md, want) {
			t.Errorf("markdown missing %q", want)
		}
	}

	out := t.TempDir()
	freqPath := filepath.Join(out, "api-freq.json")
	if err := WriteReport(out, res, freqPath); err != nil {
		t.Fatal(err)
	}
	for _, f := range []string{"scan.json", "scan.md"} {
		if _, err := os.Stat(filepath.Join(out, f)); err != nil {
			t.Errorf("missing %s: %v", f, err)
		}
	}
	ff, err := os.ReadFile(freqPath)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(ff), `"api": "ajax"`) {
		t.Errorf("api-freq.json missing ajax")
	}
}

func TestAPILists(t *testing.T) {
	apis := DefaultAPIs()
	if len(apis) < 50 {
		t.Fatalf("default api list too small: %d", len(apis))
	}
	seen := map[string]bool{}
	for _, a := range apis {
		if seen[a.Name] {
			t.Errorf("duplicate api %s", a.Name)
		}
		seen[a.Name] = true
		if a.Tier != "A" && a.Tier != "B" && a.Tier != "C" {
			t.Errorf("bad tier for %s: %s", a.Name, a.Tier)
		}
	}
	for _, must := range []string{"ajax", "connect", "post", "getCookie", "base64Decode", "md5Encode", "createSymmetricCrypto", "importScript", "webView", "put", "getString", "queryBase64TTF"} {
		if !seen[must] {
			t.Errorf("default api list missing %s", must)
		}
	}
}
