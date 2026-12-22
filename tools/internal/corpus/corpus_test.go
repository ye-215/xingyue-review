package corpus

import (
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"testing"
)

func TestProcessFiles(t *testing.T) {
	dir := t.TempDir()
	a := `[
	  {"bookSourceUrl":" https://b.example ","bookSourceName":"B-old","lastUpdateTime":100},
	  {"bookSourceUrl":"https://a.example","bookSourceName":"A","lastUpdateTime":5},
	  {"bookSourceName":"no-url"},
	  {"bookSourceUrl":"https://b.example","bookSourceName":"B-new","lastUpdateTime":200}
	]`
	b := `{"bookSourceUrl":"https://c.example","bookSourceName":"C"}`
	if err := os.WriteFile(filepath.Join(dir, "one.json"), []byte(a), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "two.json"), []byte(b), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "bad.json"), []byte(`not json`), 0o644); err != nil {
		t.Fatal(err)
	}
	res, err := FetchFromDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	if res.Stats.Files != 2 || res.Stats.RawEntries != 5 || res.Stats.Invalid != 1 || res.Stats.Deduped != 1 || res.Stats.Unique != 3 || res.Stats.InvalidFiles != 1 {
		t.Fatalf("unexpected stats: %+v", res.Stats)
	}
	got := map[string]string{}
	for _, s := range res.Sources {
		got[str(s["bookSourceUrl"])] = str(s["bookSourceName"])
	}
	want := map[string]string{"https://a.example": "A", "https://b.example": "B-new", "https://c.example": "C"}
	if !reflect.DeepEqual(got, want) {
		t.Fatalf("got %v want %v", got, want)
	}
}

func TestHashSourceStable(t *testing.T) {
	s1 := Source{"bookSourceUrl": "https://x", "bookSourceName": "X", "weight": 1}
	s2 := Source{"bookSourceName": "X", "weight": 1, "bookSourceUrl": "https://x"}
	if HashSource(s1) != HashSource(s2) {
		t.Fatal("hash must not depend on map insertion order")
	}
	if len(HashSource(s1)) != len("sha256:")+64 {
		t.Fatal("unexpected hash format")
	}
}

func TestClassifySource(t *testing.T) {
	cases := []struct {
		name      string
		src       Source
		stratum   string
		level     string
		hasJS     bool
		webview   bool
		login     bool
		utf8      bool
		apis      []string
		rhinoHits int
		strataAll []string
	}{
		{
			name: "static",
			src: Source{
				"bookSourceUrl": "https://s.example", "bookSourceName": "S",
				"searchUrl":  "https://s.example/s?q={{key}}",
				"ruleSearch": map[string]any{"bookList": "class.b@tag.li", "name": "tag.a@text"},
			},
			stratum: "STATIC", level: "C1", utf8: true, apis: []string{}, strataAll: []string{"STATIC"},
		},
		{
			name: "js",
			src: Source{
				"bookSourceUrl": "https://j.example", "bookSourceName": "J",
				"searchUrl":   "https://j.example/s?q={{key}}",
				"ruleContent": map[string]any{"content": "@js:java.ajax(baseUrl+'/x')"},
			},
			stratum: "JS", level: "C2", hasJS: true, utf8: true, apis: []string{"ajax"}, strataAll: []string{"JS"},
		},
		{
			name: "webview",
			src: Source{
				"bookSourceUrl": "https://w.example", "bookSourceName": "W",
				"searchUrl":   "https://w.example/s?q={{key}}",
				"ruleContent": map[string]any{"content": "java.webView(baseUrl, '', '')"},
			},
			stratum: "WEBVIEW", level: "C3", hasJS: true, webview: true, utf8: true, apis: []string{"webView"}, strataAll: []string{"WEBVIEW", "JS"},
		},
		{
			name: "login",
			src: Source{
				"bookSourceUrl": "https://l.example", "bookSourceName": "L",
				"searchUrl": "https://l.example/s?q={{key}}", "loginUrl": "https://l.example/login",
			},
			stratum: "LOGIN", level: "C1", login: true, utf8: true, apis: []string{}, strataAll: []string{"LOGIN"},
		},
		{
			name: "gbk",
			src: Source{
				"bookSourceUrl": "https://e.example", "bookSourceName": "E",
				"searchUrl": "https://e.example/s?q={{key}},{\"charset\":\"gbk\"}",
			},
			stratum: "ENCODING", level: "C1", utf8: false, apis: []string{}, strataAll: []string{"ENCODING"},
		},
		{
			name: "json",
			src: Source{
				"bookSourceUrl": "https://q.example", "bookSourceName": "Q",
				"searchUrl":  "https://q.example/api/search?q={{key}}",
				"ruleSearch": map[string]any{"bookList": "@json:$.data.list[*]", "name": "$.name"},
			},
			stratum: "JSON", level: "C1", utf8: true, apis: []string{}, strataAll: []string{"JSON"},
		},
		{
			name: "rhino_pkg",
			src: Source{
				"bookSourceUrl": "https://p.example", "bookSourceName": "P",
				"searchUrl":   "https://p.example/s?q={{key}}",
				"ruleContent": map[string]any{"content": "@js:var b = new java.util.Base64(); java.put('a', b)"},
			},
			stratum: "JS", level: "C2", hasJS: true, utf8: true, apis: []string{"put"}, rhinoHits: 1, strataAll: []string{"JS"},
		},
		{
			name: "rhino",
			src: Source{
				"bookSourceUrl": "https://r.example", "bookSourceName": "R",
				"searchUrl":   "https://r.example/s?q={{key}}",
				"ruleContent": map[string]any{"content": "@js:for each (var x in list) { java.log(x) }"},
			},
			stratum: "JS", level: "C2", hasJS: true, utf8: true, apis: []string{"log"}, rhinoHits: 1, strataAll: []string{"JS"},
		},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			c := ClassifySource(tc.src, 0)
			if c.Stratum != tc.stratum {
				t.Errorf("stratum=%s want %s (%v)", c.Stratum, tc.stratum, c.Reasons)
			}
			if c.EstimatedLevel != tc.level {
				t.Errorf("level=%s want %s", c.EstimatedLevel, tc.level)
			}
			if c.Features.HasJS != tc.hasJS {
				t.Errorf("has_js=%v want %v", c.Features.HasJS, tc.hasJS)
			}
			if c.Features.UsesWebView != tc.webview {
				t.Errorf("uses_webview=%v want %v", c.Features.UsesWebView, tc.webview)
			}
			if c.Features.NeedsLogin != tc.login {
				t.Errorf("needs_login=%v want %v", c.Features.NeedsLogin, tc.login)
			}
			if c.Features.UTF8OK != tc.utf8 {
				t.Errorf("utf8_ok=%v want %v", c.Features.UTF8OK, tc.utf8)
			}
			if !reflect.DeepEqual(c.Features.APIsUsed, tc.apis) {
				t.Errorf("apis=%v want %v", c.Features.APIsUsed, tc.apis)
			}
			if c.Features.RhinoExtHits != tc.rhinoHits {
				t.Errorf("rhino hits=%d want %d", c.Features.RhinoExtHits, tc.rhinoHits)
			}
			if !reflect.DeepEqual(c.StrataAll, tc.strataAll) {
				t.Errorf("strata_all=%v want %v", c.StrataAll, tc.strataAll)
			}
			if c.ID != "SRC-0001" {
				t.Errorf("id=%s", c.ID)
			}
		})
	}
}

func makeClassified(n map[string]int) *ClassifiedFile {
	cf := &ClassifiedFile{SchemaVersion: 1, Total: 0, StrataCounts: map[string]int{}, LevelCounts: map[string]int{}}
	idx := 0
	for _, st := range StrataOrder {
		for i := 0; i < n[st]; i++ {
			idx++
			cf.Sources = append(cf.Sources, Classification{
				ID: fmt.Sprintf("SRC-%04d", idx), Name: fmt.Sprintf("%s-%d", st, i), URL: fmt.Sprintf("https://%s-%d.example", st, i),
				Hash: fmt.Sprintf("sha256:%064d", idx), Stratum: st, StrataAll: []string{st}, EstimatedLevel: "C1",
				Features: Features{APIsUsed: []string{}},
			})
			cf.StrataCounts[st]++
			cf.LevelCounts["C1"]++
		}
	}
	cf.Total = idx
	return cf
}

func TestSampleDeterministic(t *testing.T) {
	cf := makeClassified(map[string]int{"STATIC": 8, "JS": 6, "JSON": 2, "ENCODING": 1, "WEBVIEW": 1, "LOGIN": 1})
	quotas := map[string]int{"STATIC": 3, "JS": 3, "JSON": 2, "ENCODING": 1, "WEBVIEW": 1, "LOGIN": 1}
	opt := SampleOptions{Size: 12, Seed: 20261222, Quotas: quotas, SnapshotID: "t-12", Fetched: 19, Deduped: 0}

	m1, err := Sample(cf, opt)
	if err != nil {
		t.Fatal(err)
	}
	m2, err := Sample(cf, opt)
	if err != nil {
		t.Fatal(err)
	}
	if err := ValidateManifest(m1); err != nil {
		t.Fatalf("manifest invalid: %v", err)
	}
	if m1.Totals.Sampled != 12 || len(m1.Items) != 12 {
		t.Fatalf("sampled=%d items=%d", m1.Totals.Sampled, len(m1.Items))
	}
	ids1, ids2 := []string{}, []string{}
	for i := range m1.Items {
		ids1 = append(ids1, m1.Items[i].ID)
		ids2 = append(ids2, m2.Items[i].ID)
	}
	if !reflect.DeepEqual(ids1, ids2) {
		t.Fatal("same seed must produce identical sample")
	}
	// 配额 11 条 + 1 条补齐：各分层至少达到配额
	min := map[string]int{"STATIC": 3, "JS": 3, "JSON": 2, "ENCODING": 1, "WEBVIEW": 1, "LOGIN": 1}
	for st, want := range min {
		if m1.Strata[st] < want {
			t.Errorf("strata[%s]=%d want >= %d (%v)", st, m1.Strata[st], want, m1.Strata)
		}
	}
	if m1.Shortfalls != nil {
		t.Errorf("unexpected shortfalls: %v", m1.Shortfalls)
	}

	opt.Seed = 7
	m3, _ := Sample(cf, opt)
	diff := false
	for i := range m3.Items {
		if m3.Items[i].ID != m1.Items[i].ID {
			diff = true
			break
		}
	}
	if !diff {
		t.Error("different seed should change the sample")
	}
}

func TestSampleShortfallFill(t *testing.T) {
	cf := makeClassified(map[string]int{"STATIC": 8, "JS": 6, "JSON": 2, "ENCODING": 1, "WEBVIEW": 1, "LOGIN": 1})
	opt := SampleOptions{
		Size: 10, Seed: 1, SnapshotID: "t-10",
		Quotas: map[string]int{"STATIC": 2, "JS": 2, "JSON": 2, "WEBVIEW": 4},
	}
	m, err := Sample(cf, opt)
	if err != nil {
		t.Fatal(err)
	}
	if err := ValidateManifest(m); err != nil {
		t.Fatalf("manifest invalid: %v", err)
	}
	if m.Shortfalls["WEBVIEW"] != 3 {
		t.Errorf("shortfall WEBVIEW=%d want 3", m.Shortfalls["WEBVIEW"])
	}
	if len(m.Items) != 10 {
		t.Errorf("items=%d want 10", len(m.Items))
	}
}

func TestParseQuotas(t *testing.T) {
	q, err := ParseQuotas("STATIC:60, js:60,JSON:25")
	if err != nil {
		t.Fatal(err)
	}
	if q["STATIC"] != 60 || q["JS"] != 60 || q["JSON"] != 25 {
		t.Errorf("unexpected quotas: %v", q)
	}
	if _, err := ParseQuotas("NOPE:1"); err == nil {
		t.Error("expected error for unknown stratum")
	}
	if _, err := ParseQuotas("STATIC:-1"); err == nil {
		t.Error("expected error for negative count")
	}
}
