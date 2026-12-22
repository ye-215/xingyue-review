// corpus 是 XY-PLAN-002 的 T1 工具：语料采集、分类、抽样与 manifest 校验。
package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"time"

	"xingyue-tools/internal/corpus"
)

const version = "0.1.0"

const defaultQuotas = "STATIC:60,JS:60,JSON:25,ENCODING:25,WEBVIEW:20,LOGIN:10"

func usage() {
	fmt.Fprintf(os.Stderr, `corpus %s —— 星阅兼容性语料工具（XY-PLAN-002 T1）

用法:
  corpus fetch    --out <unique.json> (--from-dir <dir> | --from-list <urls.txt>) [--stats <fetch-stats.json>]
  corpus classify --in <unique.json> --out <classified.json>
  corpus sample   --classified <classified.json> --out <manifest.json> [--size 200] [--seed 20261222] [--quotas ...]
  corpus manifest --manifest <manifest.json>
`, version)
}

func main() {
	os.Exit(run(os.Args[1:]))
}

func run(args []string) int {
	if len(args) == 0 {
		usage()
		return 64
	}
	switch args[0] {
	case "fetch":
		return runFetch(args[1:])
	case "classify":
		return runClassify(args[1:])
	case "sample":
		return runSample(args[1:])
	case "manifest":
		return runManifest(args[1:])
	case "version", "-v", "--version":
		fmt.Println("corpus", version)
		return 0
	default:
		usage()
		return 64
	}
}

func writeJSON(path string, v any) error {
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

func runFetch(args []string) int {
	fs := flag.NewFlagSet("corpus fetch", flag.ContinueOnError)
	out := fs.String("out", "", "输出 unique.json 路径（必填）")
	fromDir := fs.String("from-dir", "", "本地书源 JSON 目录（递归读取 *.json）")
	fromList := fs.String("from-list", "", "URL 清单文件（每行一个 URL，忽略空行与 # 注释）")
	statsPath := fs.String("stats", "", "写入 fetch 统计 JSON（可选）")
	timeout := fs.Duration("timeout", 20*time.Second, "单请求超时")
	rate := fs.Duration("rate", 500*time.Millisecond, "同一主机最小请求间隔")
	conc := fs.Int("concurrency", 4, "并发数（1–16）")
	if err := fs.Parse(args); err != nil {
		return 64
	}
	if *out == "" || (*fromDir == "" && *fromList == "") || (*fromDir != "" && *fromList != "") {
		fmt.Fprintln(os.Stderr, "fetch: 需要 --out 且 --from-dir / --from-list 二选一")
		return 64
	}
	var (
		res *corpus.FetchResult
		err error
	)
	if *fromDir != "" {
		res, err = corpus.FetchFromDir(*fromDir)
	} else {
		res, err = corpus.FetchFromList(*fromList, filepath.Dir(*out), *timeout, *rate, *conc)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "fetch error:", err)
		return 1
	}
	if err := corpus.WriteUnique(*out, res.Sources); err != nil {
		fmt.Fprintln(os.Stderr, "write unique error:", err)
		return 1
	}
	if *statsPath != "" {
		if err := writeJSON(*statsPath, res.Stats); err != nil {
			fmt.Fprintln(os.Stderr, "write stats error:", err)
			return 1
		}
	}
	b, _ := json.MarshalIndent(res.Stats, "", "  ")
	fmt.Println(string(b))
	return 0
}

func runClassify(args []string) int {
	fs := flag.NewFlagSet("corpus classify", flag.ContinueOnError)
	in := fs.String("in", "", "unique.json 路径（必填）")
	out := fs.String("out", "", "输出 classified.json 路径（必填）")
	if err := fs.Parse(args); err != nil {
		return 64
	}
	if *in == "" || *out == "" {
		fmt.Fprintln(os.Stderr, "classify: 需要 --in 与 --out")
		return 64
	}
	cf, err := corpus.ClassifyFile(*in, *out)
	if err != nil {
		fmt.Fprintln(os.Stderr, "classify error:", err)
		return 1
	}
	summary := map[string]any{
		"total":         cf.Total,
		"strata_counts": cf.StrataCounts,
		"level_counts":  cf.LevelCounts,
		"out":           *out,
	}
	b, _ := json.MarshalIndent(summary, "", "  ")
	fmt.Println(string(b))
	return 0
}

func runSample(args []string) int {
	fs := flag.NewFlagSet("corpus sample", flag.ContinueOnError)
	classified := fs.String("classified", "", "classified.json 路径（必填）")
	out := fs.String("out", "", "输出 manifest.json 路径（必填）")
	size := fs.Int("size", 200, "抽样条数")
	seed := fs.Int64("seed", 20261222, "随机种子（固定种子保证可复现）")
	quotas := fs.String("quotas", defaultQuotas, "分层配额，形如 STATIC:60,JS:60,...")
	snapshotID := fs.String("snapshot-id", "", "快照 ID（默认 <YYYYMMDD>-<size>）")
	origin := fs.String("origin", "AOAOSTAR 公开书源（aoaostar/legado 公开仓库）", "语料来源描述")
	fetched := fs.Int("fetched", 0, "原始条目数（可选，来自 fetch 统计 raw_entries）")
	deduped := fs.Int("deduped", 0, "去重条数（可选，来自 fetch 统计 deduped）")
	if err := fs.Parse(args); err != nil {
		return 64
	}
	if *classified == "" || *out == "" {
		fmt.Fprintln(os.Stderr, "sample: 需要 --classified 与 --out")
		return 64
	}
	q, err := corpus.ParseQuotas(*quotas)
	if err != nil {
		fmt.Fprintln(os.Stderr, "sample:", err)
		return 64
	}
	sid := *snapshotID
	if sid == "" {
		sid = fmt.Sprintf("%s-%d", time.Now().Format("20060102"), *size)
	}
	m, err := corpus.SampleFromFile(*classified, corpus.SampleOptions{
		Size: *size, Seed: *seed, Quotas: q, SnapshotID: sid, Origin: *origin, Fetched: *fetched, Deduped: *deduped,
	})
	if err != nil {
		fmt.Fprintln(os.Stderr, "sample error:", err)
		return 1
	}
	if err := corpus.SaveManifest(*out, m); err != nil {
		fmt.Fprintln(os.Stderr, "write manifest error:", err)
		return 1
	}
	summary := map[string]any{
		"snapshot_id":      m.SnapshotID,
		"sampled":          m.Totals.Sampled,
		"strata":           m.Strata,
		"strata_available": m.StrataAvailable,
		"shortfalls":       m.Shortfalls,
		"out":              *out,
	}
	b, _ := json.MarshalIndent(summary, "", "  ")
	fmt.Println(string(b))
	return 0
}

func runManifest(args []string) int {
	fs := flag.NewFlagSet("corpus manifest", flag.ContinueOnError)
	path := fs.String("manifest", "", "manifest.json 路径（必填）")
	if err := fs.Parse(args); err != nil {
		return 64
	}
	if *path == "" {
		fmt.Fprintln(os.Stderr, "manifest: 需要 --manifest")
		return 64
	}
	m, err := corpus.LoadManifest(*path)
	if err != nil {
		fmt.Fprintln(os.Stderr, "manifest load error:", err)
		return 1
	}
	if err := corpus.ValidateManifest(m); err != nil {
		fmt.Fprintln(os.Stderr, "manifest INVALID:", err)
		return 2
	}
	summary := map[string]any{
		"snapshot_id": m.SnapshotID,
		"valid":       true,
		"totals":      m.Totals,
		"strata":      m.Strata,
	}
	b, _ := json.MarshalIndent(summary, "", "  ")
	fmt.Println(string(b))
	return 0
}
