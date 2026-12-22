// Package scan 实现 XY-PLAN-002 的 T2 静态兼容扫描：基于 corpus classifed 结果，
// 聚合 java.* API 频次、分层/级别统计、Rhino 扩展、风险源清单，并输出 scan.json / scan.md / api-freq.json。
package scan

import (
	"fmt"
	"math"
	"sort"
	"time"

	"xingyue-tools/internal/corpus"
)

const ToolName = "compat-scan"
const ToolVersion = "0.1.0"

// APIFreq 是某个 java.* 方法的聚合频次。
type APIFreq struct {
	API              string         `json:"api"`
	Tier             string         `json:"tier,omitempty"`
	Priority         string         `json:"priority,omitempty"`
	Status           string         `json:"status,omitempty"`
	Listed           bool           `json:"listed"`
	CallSites        int            `json:"call_sites"`
	Sources          int            `json:"sources_with_call"`
	SourcesPct       float64        `json:"sources_pct"`
	StratumBreakdown map[string]int `json:"stratum_breakdown"`
}

// TierSummary 是按档位（A/B/C）汇总的 API 覆盖情况。
type TierSummary struct {
	Tier      string `json:"tier"`
	APIs      int    `json:"apis"`
	APIsSeen  int    `json:"apis_seen"`
	P0APIs    int    `json:"p0_apis"`
	P0Seen    int    `json:"p0_seen"`
	P1APIs    int    `json:"p1_apis"`
	P1Seen    int    `json:"p1_seen"`
	CallSites int    `json:"call_sites"`
}

// RhinoSummary 汇总 Rhino 扩展语法命中。
type RhinoSummary struct {
	Sources  int            `json:"sources"`
	Hits     int            `json:"hits"`
	Patterns map[string]int `json:"patterns"`
}

// RiskItem 是高风险源条目。
type RiskItem struct {
	ID      string   `json:"id"`
	Name    string   `json:"name"`
	URL     string   `json:"url"`
	Stratum string   `json:"stratum"`
	Level   string   `json:"level"`
	Score   int      `json:"score"`
	Reasons []string `json:"reasons"`
}

// Scope 说明本次扫描的输入范围。
type Scope struct {
	ClassifiedPath string `json:"classified"`
	ManifestPath   string `json:"manifest,omitempty"`
	SnapshotID     string `json:"snapshot_id,omitempty"`
	TotalSources   int    `json:"total_sources"`
	Sampled        int    `json:"sampled,omitempty"`
}

// ScanTotals 是全局统计。
type ScanTotals struct {
	Sources            int            `json:"sources"`
	ByStratum          map[string]int `json:"by_stratum"`
	ByLevel            map[string]int `json:"by_level"`
	WithJS             int            `json:"with_js"`
	UsesWebView        int            `json:"uses_webview"`
	NeedsLogin         int            `json:"needs_login"`
	EncodingSources    int            `json:"encoding_sources"`
	RhinoExtSources    int            `json:"rhino_ext_sources"`
	SourcesWithAnyAPI  int            `json:"sources_with_any_java_api"`
	SourceWithUnlisted bool           `json:"has_unlisted_apis"`
}

// ScanResult 是 scan.json 的结构。
type ScanResult struct {
	SchemaVersion int            `json:"schema_version"`
	Tool          string         `json:"tool"`
	ToolVersion   string         `json:"tool_version"`
	GeneratedAt   string         `json:"generated_at"`
	Scope         Scope          `json:"scope"`
	Totals        ScanTotals     `json:"totals"`
	TierSummary   []TierSummary  `json:"tier_summary"`
	APIFreq       []APIFreq      `json:"api_freq"`
	UnlistedAPIs  []APIFreq      `json:"unlisted_apis"`
	RhinoExt      RhinoSummary   `json:"rhino_ext"`
	WarningCounts map[string]int `json:"warning_counts"`
	TopRisk       []RiskItem     `json:"top_risk"`
	TopN          int            `json:"top_n"`
}

// ScanOptions 是 Scan 的输入。
type ScanOptions struct {
	TopN           int
	ClassifiedPath string
	ManifestPath   string
}

func round2(f float64) float64 { return math.Round(f*100) / 100 }

// Scan 聚合分类结果，生成扫描报告数据结构。
func Scan(cf *corpus.ClassifiedFile, m *corpus.Manifest, apis []APIInfo, opt ScanOptions) *ScanResult {
	if opt.TopN <= 0 {
		opt.TopN = 20
	}
	res := &ScanResult{
		SchemaVersion: 1,
		Tool:          ToolName,
		ToolVersion:   ToolVersion,
		GeneratedAt:   time.Now().Format(time.RFC3339),
		Scope: Scope{
			ClassifiedPath: opt.ClassifiedPath,
			ManifestPath:   opt.ManifestPath,
			TotalSources:   cf.Total,
		},
		Totals: ScanTotals{
			ByStratum: map[string]int{},
			ByLevel:   map[string]int{},
		},
		WarningCounts: map[string]int{},
		TopN:          opt.TopN,
		RhinoExt: RhinoSummary{
			Patterns: map[string]int{},
		},
	}
	if m != nil {
		res.Scope.SnapshotID = m.SnapshotID
		res.Scope.Sampled = m.Totals.Sampled
	}

	freqByName := map[string]*APIFreq{}
	for _, a := range apis {
		freqByName[a.Name] = &APIFreq{
			API: a.Name, Tier: a.Tier, Priority: a.Priority, Status: a.Status, Listed: true,
			StratumBreakdown: map[string]int{},
		}
	}

	var risks []RiskItem
	for i := range cf.Sources {
		s := &cf.Sources[i]
		res.Totals.Sources++
		res.Totals.ByStratum[s.Stratum]++
		res.Totals.ByLevel[s.EstimatedLevel]++
		if s.Features.HasJS {
			res.Totals.WithJS++
		}
		if s.Features.UsesWebView {
			res.Totals.UsesWebView++
		}
		if s.Features.NeedsLogin {
			res.Totals.NeedsLogin++
		}
		if !s.Features.UTF8OK {
			res.Totals.EncodingSources++
		}
		if len(s.Features.APIsUsed) > 0 {
			res.Totals.SourcesWithAnyAPI++
		}
		if s.Features.RhinoExtHits > 0 {
			res.Totals.RhinoExtSources++
			res.RhinoExt.Sources++
			res.RhinoExt.Hits += s.Features.RhinoExtHits
			for p, n := range s.Features.RhinoExtPatterns {
				res.RhinoExt.Patterns[p] += n
			}
		}
		for _, w := range s.Warnings {
			res.WarningCounts[w]++
		}

		// API 频次
		for api, calls := range s.Features.APICalls {
			f, ok := freqByName[api]
			if !ok {
				f = &APIFreq{API: api, Listed: false, StratumBreakdown: map[string]int{}}
				freqByName[api] = f
			}
			f.CallSites += calls
			f.Sources++
			f.StratumBreakdown[s.Stratum]++
		}

		// 风险评分
		score := 0
		var reasons []string
		if s.Features.UsesWebView {
			score += 30
			reasons = append(reasons, "WebView/浏览器 API")
		}
		if s.Features.NeedsLogin {
			score += 20
			reasons = append(reasons, "依赖登录")
		}
		if s.Features.RhinoExtHits > 0 {
			add := s.Features.RhinoExtHits * 5
			if add > 15 {
				add = 15
			}
			score += add
			reasons = append(reasons, fmt.Sprintf("Rhino 扩展 %d 处", s.Features.RhinoExtHits))
		}
		if s.Features.JSBytes > 0 {
			add := s.Features.JSBytes / 2048
			if add > 15 {
				add = 15
			}
			score += add
			reasons = append(reasons, fmt.Sprintf("JS 体积 %.1fKB", float64(s.Features.JSBytes)/1024))
		}
		if len(s.Features.APIsUsed) >= 6 {
			score += 10
			reasons = append(reasons, fmt.Sprintf("调用 API %d 个", len(s.Features.APIsUsed)))
		}
		if len(s.Warnings) > 0 {
			score += 5 * len(s.Warnings)
			reasons = append(reasons, "警告: "+fmt.Sprint(s.Warnings))
		}
		if s.RuleFeatures.JSON > 0 && s.Stratum == corpus.StratumJSON {
			score += 5
			reasons = append(reasons, "JSON 接口源")
		}
		if score > 0 {
			risks = append(risks, RiskItem{
				ID: s.ID, Name: s.Name, URL: s.URL, Stratum: s.Stratum, Level: s.EstimatedLevel,
				Score: score, Reasons: reasons,
			})
		}
	}
	total := cf.Total

	var listed, unlisted []APIFreq
	for _, f := range freqByName {
		if total > 0 {
			f.SourcesPct = round2(float64(f.Sources) * 100 / float64(total))
		}
		if f.Listed {
			listed = append(listed, *f)
		} else {
			unlisted = append(unlisted, *f)
		}
	}
	sortFreq := func(a []APIFreq) {
		sort.Slice(a, func(i, j int) bool {
			if a[i].Sources != a[j].Sources {
				return a[i].Sources > a[j].Sources
			}
			if a[i].CallSites != a[j].CallSites {
				return a[i].CallSites > a[j].CallSites
			}
			return a[i].API < a[j].API
		})
	}
	sortFreq(listed)
	sortFreq(unlisted)
	if listed == nil {
		listed = []APIFreq{}
	}
	if unlisted == nil {
		unlisted = []APIFreq{}
	}
	res.APIFreq = listed
	res.UnlistedAPIs = unlisted
	res.Totals.SourceWithUnlisted = len(unlisted) > 0

	// 按档位汇总（只统计已列入契约的 API）
	tierOrder := []string{"A", "B", "C"}
	for _, t := range tierOrder {
		ts := TierSummary{Tier: t}
		for _, f := range listed {
			if f.Tier != t {
				continue
			}
			ts.APIs++
			ts.CallSites += f.CallSites
			if f.Sources > 0 {
				ts.APIsSeen++
				switch f.Priority {
				case "P0":
					ts.P0Seen++
				case "P1":
					ts.P1Seen++
				}
			}
			switch f.Priority {
			case "P0":
				ts.P0APIs++
			case "P1":
				ts.P1APIs++
			}
		}
		res.TierSummary = append(res.TierSummary, ts)
	}

	// 高风险源 Top N
	sort.Slice(risks, func(i, j int) bool {
		if risks[i].Score != risks[j].Score {
			return risks[i].Score > risks[j].Score
		}
		return risks[i].ID < risks[j].ID
	})
	if len(risks) > opt.TopN {
		risks = risks[:opt.TopN]
	}
	if risks == nil {
		risks = []RiskItem{}
	}
	res.TopRisk = risks
	return res
}
