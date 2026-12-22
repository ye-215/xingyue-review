package scan

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

// APIFreqFile 是 --emit-api-freq 的输出（供回填 XY-COMPAT-001 与 S2-B 的 TOP20 门槛）。
type APIFreqFile struct {
	SchemaVersion int       `json:"schema_version"`
	GeneratedAt   string    `json:"generated_at"`
	SnapshotID    string    `json:"snapshot_id,omitempty"`
	TotalSources  int       `json:"total_sources"`
	TopN          int       `json:"top_n"`
	Top           []APIFreq `json:"top"`
	APIs          []APIFreq `json:"apis"`
	UnlistedAPIs  []APIFreq `json:"unlisted_apis"`
}

func pct(a, b int) string {
	if b == 0 {
		return "0.00%"
	}
	return fmt.Sprintf("%.2f%%", float64(a)*100/float64(b))
}

func writeJSONFile(path string, v any) error {
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	b, err := json.MarshalIndent(v, "", "  ")
	if err != nil {
		return err
	}
	b = append(b, '\n')
	return os.WriteFile(path, b, 0o644)
}

func stratumBreakdown(m map[string]int) string {
	if len(m) == 0 {
		return "—"
	}
	keys := make([]string, 0, len(m))
	for k := range m {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	parts := make([]string, 0, len(keys))
	for _, k := range keys {
		parts = append(parts, fmt.Sprintf("%s:%d", k, m[k]))
	}
	return strings.Join(parts, ", ")
}

// RenderMarkdown 生成 scan.md 正文。
func RenderMarkdown(res *ScanResult) string {
	var b strings.Builder
	t := res.Totals
	total := t.Sources

	fmt.Fprintf(&b, "# 星阅 · 书源静态兼容扫描报告\n\n")
	fmt.Fprintf(&b, "| 项目 | 内容 |\n|---|---|\n")
	fmt.Fprintf(&b, "| 工具 | %s v%s |\n", res.Tool, res.ToolVersion)
	fmt.Fprintf(&b, "| 生成时间 | %s |\n", res.GeneratedAt)
	if res.Scope.SnapshotID != "" {
		fmt.Fprintf(&b, "| 语料快照 | %s（抽样 %d 条） |\n", res.Scope.SnapshotID, res.Scope.Sampled)
	}
	fmt.Fprintf(&b, "| 扫描范围 | 全量分类语料 %d 条（`%s`） |\n", total, res.Scope.ClassifiedPath)
	fmt.Fprintf(&b, "| 口径 | 静态正则初筛，仅作归因与优先级参考；最终以 S2 执行结果为准（XY-COMPAT-001 §5） |\n\n")

	b.WriteString("## 1. 总览\n\n")
	fmt.Fprintf(&b, "| 指标 | 数值 | 占比 |\n|---|---|---|\n")
	fmt.Fprintf(&b, "| 语料总数（去重后） | %d | 100.00%% |\n", total)
	fmt.Fprintf(&b, "| 含 JS 脚本（`<js>` / `@js:` / `java.*`） | %d | %s |\n", t.WithJS, pct(t.WithJS, total))
	fmt.Fprintf(&b, "| 调用 `java.*` 的源 | %d | %s |\n", t.SourcesWithAnyAPI, pct(t.SourcesWithAnyAPI, total))
	fmt.Fprintf(&b, "| 依赖 WebView / 浏览器交互 | %d | %s |\n", t.UsesWebView, pct(t.UsesWebView, total))
	fmt.Fprintf(&b, "| 依赖登录（loginUrl / loginUi） | %d | %s |\n", t.NeedsLogin, pct(t.NeedsLogin, total))
	fmt.Fprintf(&b, "| 涉及非 UTF-8 字符集 | %d | %s |\n", t.EncodingSources, pct(t.EncodingSources, total))
	fmt.Fprintf(&b, "| 命中 Rhino 扩展语法 | %d | %s |\n\n", t.RhinoExtSources, pct(t.RhinoExtSources, total))

	b.WriteString("## 2. 分层分布（主标签，最高依赖层优先）\n\n| 分层 | 数量 | 占比 |\n|---|---|---|\n")
	for _, st := range []string{"STATIC", "JS", "JSON", "ENCODING", "WEBVIEW", "LOGIN"} {
		fmt.Fprintf(&b, "| %s | %d | %s |\n", st, t.ByStratum[st], pct(t.ByStratum[st], total))
	}
	b.WriteString("\n## 3. 预计兼容级别分布\n\n| 级别 | 含义 | 数量 | 占比 |\n|---|---|---|---|\n")
	levelDesc := map[string]string{"C1": "纯规则执行（无 JS）", "C2": "需要 JS 脚本（非 WebView）", "C3": "需要 WebView / 浏览器回退"}
	for _, lv := range []string{"C1", "C2", "C3"} {
		fmt.Fprintf(&b, "| %s | %s | %d | %s |\n", lv, levelDesc[lv], t.ByLevel[lv], pct(t.ByLevel[lv], total))
	}

	fmt.Fprintf(&b, "\n## 4. `java.*` API 频次 TOP %d（已列入契约）\n\n", res.TopN)
	b.WriteString("| 排名 | API | 档位 | 优先级 | 状态 | 覆盖源数 | 覆盖率 | 调用点 | 分层分布 |\n|---|---|---|---|---|---|---|---|---|\n")
	topN := res.TopN
	if topN > len(res.APIFreq) {
		topN = len(res.APIFreq)
	}
	for i := 0; i < topN; i++ {
		f := res.APIFreq[i]
		fmt.Fprintf(&b, "| %d | `%s` | %s | %s | %s | %d | %s | %d | %s |\n",
			i+1, f.API, f.Tier, f.Priority, f.Status, f.Sources, pct(f.Sources, total), f.CallSites, stratumBreakdown(f.StratumBreakdown))
	}

	b.WriteString("\n## 5. 未列入契约的 `java.*` 方法\n\n")
	if len(res.UnlistedAPIs) == 0 {
		b.WriteString("无。\n")
	} else {
		b.WriteString("> 这些方法出现在语料中但不在 XY-COMPAT-001 §3 的清单内，需在 v0.2 核对原版源码后决定归类（可能属于登录上下文或旧版 API）。\n\n")
		b.WriteString("| API | 覆盖源数 | 覆盖率 | 调用点 | 分层分布 |\n|---|---|---|---|---|\n")
		for _, f := range res.UnlistedAPIs {
			fmt.Fprintf(&b, "| `%s` | %d | %s | %d | %s |\n", f.API, f.Sources, pct(f.Sources, total), f.CallSites, stratumBreakdown(f.StratumBreakdown))
		}
	}

	b.WriteString("\n## 6. 按档位汇总（API 覆盖）\n\n| 档位 | 清单 API 数 | 语料中出现的 API 数 | P0 清单/出现 | P1 清单/出现 | 调用点 |\n|---|---|---|---|---|---|\n")
	for _, ts := range res.TierSummary {
		fmt.Fprintf(&b, "| %s | %d | %d | %d / %d | %d / %d | %d |\n",
			ts.Tier, ts.APIs, ts.APIsSeen, ts.P0APIs, ts.P0Seen, ts.P1APIs, ts.P1Seen, ts.CallSites)
	}

	b.WriteString("\n## 7. Rhino 扩展语法\n\n")
	if res.RhinoExt.Sources == 0 {
		b.WriteString("未发现 `for each`、`importClass`、`Packages.`、`Java.type` 等命中。\n")
	} else {
		fmt.Fprintf(&b, "命中源数 %d，总命中 %d 处。\n\n| 模式 | 命中处数 |\n|---|---|\n", res.RhinoExt.Sources, res.RhinoExt.Hits)
		keys := make([]string, 0, len(res.RhinoExt.Patterns))
		for k := range res.RhinoExt.Patterns {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		for _, k := range keys {
			fmt.Fprintf(&b, "| %s | %d |\n", k, res.RhinoExt.Patterns[k])
		}
	}

	fmt.Fprintf(&b, "\n## 8. 高风险源 TOP %d（启发式评分，供 S2 抽样与兼容专项参考）\n\n", res.TopN)
	if len(res.TopRisk) == 0 {
		b.WriteString("无。\n")
	} else {
		b.WriteString("| # | ID | 书源名 | 分层 | 级别 | 评分 | 风险因素 |\n|---|---|---|---|---|---|---|\n")
		for i, r := range res.TopRisk {
			fmt.Fprintf(&b, "| %d | %s | %s | %s | %s | %d | %s |\n", i+1, r.ID, r.Name, r.Stratum, r.Level, r.Score, strings.Join(r.Reasons, "；"))
		}
	}

	if len(res.WarningCounts) > 0 {
		b.WriteString("\n## 9. 警告计数\n\n| 警告 | 源数 |\n|---|---|\n")
		keys := make([]string, 0, len(res.WarningCounts))
		for k := range res.WarningCounts {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		for _, k := range keys {
			fmt.Fprintf(&b, "| %s | %d |\n", k, res.WarningCounts[k])
		}
	}

	b.WriteString("\n## 10. 回填建议（自动生成）\n\n")
	b.WriteString("- **S2-B 的 TOP20 高频方法**（按覆盖源数）：")
	topNames := make([]string, 0, topN)
	if topN > 20 {
		topN = 20
	}
	for i := 0; i < topN; i++ {
		topNames = append(topNames, fmt.Sprintf("`%s`(%d)", res.APIFreq[i].API, res.APIFreq[i].Sources))
	}
	b.WriteString(strings.Join(topNames, "、"))
	b.WriteString("\n")
	var p0Seen, p0Missing []string
	for _, f := range res.APIFreq {
		if f.Priority != "P0" {
			continue
		}
		if f.Sources > 0 {
			p0Seen = append(p0Seen, f.API)
		} else {
			p0Missing = append(p0Missing, f.API)
		}
	}
	fmt.Fprintf(&b, "- **P0 API 在语料中出现**（%d 个）：%s\n", len(p0Seen), strings.Join(p0Seen, "、"))
	fmt.Fprintf(&b, "- **P0 API 未出现**（%d 个，S2 可后置验证）：%s\n", len(p0Missing), strings.Join(p0Missing, "、"))
	fmt.Fprintf(&b, "- 未列入契约但出现的 API：%d 个（见 §5），需在 XY-COMPAT-001 v0.2 核对归类。\n", len(res.UnlistedAPIs))
	return b.String()
}

// WriteReport 写出 scan.json / scan.md，并在 emitAPIFreqPath 非空时写出 api-freq.json。
func WriteReport(outDir string, res *ScanResult, emitAPIFreqPath string) error {
	if err := os.MkdirAll(outDir, 0o755); err != nil {
		return err
	}
	if err := writeJSONFile(filepath.Join(outDir, "scan.json"), res); err != nil {
		return err
	}
	md := RenderMarkdown(res)
	if err := os.WriteFile(filepath.Join(outDir, "scan.md"), []byte(md), 0o644); err != nil {
		return err
	}
	if emitAPIFreqPath != "" {
		topN := res.TopN
		if topN > len(res.APIFreq) {
			topN = len(res.APIFreq)
		}
		f := &APIFreqFile{
			SchemaVersion: 1,
			GeneratedAt:   res.GeneratedAt,
			SnapshotID:    res.Scope.SnapshotID,
			TotalSources:  res.Totals.Sources,
			TopN:          res.TopN,
			Top:           res.APIFreq[:topN],
			APIs:          res.APIFreq,
			UnlistedAPIs:  res.UnlistedAPIs,
		}
		if err := writeJSONFile(emitAPIFreqPath, f); err != nil {
			return err
		}
	}
	return nil
}
