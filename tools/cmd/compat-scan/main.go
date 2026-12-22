// compat-scan 是 XY-PLAN-002 的 T2 工具：书源静态兼容扫描器。
package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"path/filepath"

	"xingyue-tools/internal/corpus"
	"xingyue-tools/internal/scan"
)

func usage() {
	fmt.Fprintf(os.Stderr, `compat-scan %s —— 星阅书源静态兼容扫描器（XY-PLAN-002 T2）

用法:
  compat-scan --classified <classified.json> --manifest <manifest.json> --out <dir> [options]
  compat-scan --snapshot <corpus/snapshots/<id>> --out <dir> [options]

选项:
  --classified <file>       classify 输出的 classified.json
  --snapshot <dir>          快照目录（等价于 --manifest <dir>/manifest.json --classified <dir>/classified.json）
  --manifest <file>         manifest.json（可选，用于标注快照 ID 与抽样数）
  --api-list <file>         api-list.json（缺省用内置的 XY-COMPAT-001 §3 清单）
  --out <dir>               输出目录（写 scan.json / scan.md）
  --emit-api-freq <file>    写出 api-freq.json（可选）
  --top <n>                 TOP 列表长度（默认 20）
`, scan.ToolVersion)
}

func main() {
	os.Exit(run(os.Args[1:]))
}

func run(args []string) int {
	if len(args) > 0 && (args[0] == "version" || args[0] == "-v" || args[0] == "--version") {
		fmt.Println(scan.ToolName, scan.ToolVersion)
		return 0
	}
	fs := flag.NewFlagSet("compat-scan", flag.ContinueOnError)
	classified := fs.String("classified", "", "classified.json 路径")
	manifestPath := fs.String("manifest", "", "manifest.json 路径（可选）")
	snapshot := fs.String("snapshot", "", "快照目录（含 manifest.json，可含 classified.json）")
	out := fs.String("out", "", "输出目录（必填）")
	apiList := fs.String("api-list", "", "api-list.json 路径（可选）")
	emitFreq := fs.String("emit-api-freq", "", "api-freq.json 输出路径（可选）")
	dumpAPIList := fs.String("dump-api-list", "", "把当前 API 清单导出为 JSON 后退出（可选）")
	topN := fs.Int("top", 20, "TOP 列表长度")
	if err := fs.Parse(args); err != nil {
		return 64
	}
	if *out == "" && *dumpAPIList == "" {
		fmt.Fprintln(os.Stderr, "compat-scan: 需要 --out")
		return 64
	}
	if *dumpAPIList != "" {
		apis := scan.DefaultAPIs()
		if *apiList != "" {
			var err error
			apis, err = scan.LoadAPIList(*apiList)
			if err != nil {
				fmt.Fprintln(os.Stderr, "load api-list error:", err)
				return 1
			}
		}
		b, _ := json.MarshalIndent(apis, "", "  ")
		b = append(b, '\n')
		if err := os.WriteFile(*dumpAPIList, b, 0o644); err != nil {
			fmt.Fprintln(os.Stderr, "dump api-list error:", err)
			return 1
		}
		fmt.Printf("wrote %d apis to %s\n", len(apis), *dumpAPIList)
		return 0
	}
	cp := *classified
	mp := *manifestPath
	if *snapshot != "" {
		if mp == "" {
			mp = filepath.Join(*snapshot, "manifest.json")
		}
		if cp == "" {
			cp = filepath.Join(*snapshot, "classified.json")
		}
	}
	if cp == "" {
		fmt.Fprintln(os.Stderr, "compat-scan: 需要 --classified 或 --snapshot")
		return 64
	}

	cf, err := corpus.LoadClassified(cp)
	if err != nil {
		fmt.Fprintln(os.Stderr, "load classified error:", err)
		return 1
	}
	var manifest *corpus.Manifest
	if mp != "" {
		if _, statErr := os.Stat(mp); statErr == nil {
			manifest, err = corpus.LoadManifest(mp)
			if err != nil {
				fmt.Fprintln(os.Stderr, "load manifest error:", err)
				return 1
			}
			if err := corpus.ValidateManifest(manifest); err != nil {
				fmt.Fprintln(os.Stderr, "manifest INVALID:", err)
				return 2
			}
		} else if *snapshot != "" {
			fmt.Fprintln(os.Stderr, "warn: manifest not found at", mp)
		}
	}

	apis := scan.DefaultAPIs()
	if *apiList != "" {
		apis, err = scan.LoadAPIList(*apiList)
		if err != nil {
			fmt.Fprintln(os.Stderr, "load api-list error:", err)
			return 1
		}
	}

	res := scan.Scan(cf, manifest, apis, scan.ScanOptions{
		TopN:           *topN,
		ClassifiedPath: cp,
		ManifestPath:   mp,
	})
	if err := scan.WriteReport(*out, res, *emitFreq); err != nil {
		fmt.Fprintln(os.Stderr, "write report error:", err)
		return 1
	}
	summary := map[string]any{
		"snapshot_id":  res.Scope.SnapshotID,
		"sources":      res.Totals.Sources,
		"by_stratum":   res.Totals.ByStratum,
		"by_level":     res.Totals.ByLevel,
		"api_listed":   len(res.APIFreq),
		"api_unlisted": len(res.UnlistedAPIs),
		"out":          *out,
	}
	b, _ := json.MarshalIndent(summary, "", "  ")
	fmt.Println(string(b))
	return 0
}
