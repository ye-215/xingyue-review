package corpus

import (
	"encoding/json"
	"fmt"
	"math/rand"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"time"
)

// ManifestItem 是 manifest 中的一条抽样记录（对应 XY-COMPAT-001 §2.2）。
type ManifestItem struct {
	ID             string   `json:"id"`
	Name           string   `json:"name"`
	URL            string   `json:"url"`
	Group          string   `json:"group"`
	Hash           string   `json:"hash"`
	Stratum        string   `json:"stratum"`
	StrataAll      []string `json:"strata_all"`
	Features       Features `json:"features"`
	EstimatedLevel string   `json:"estimated_level"`
	S2Result       string   `json:"s2_result,omitempty"`
}

// ManifestTotals 是语料快照的总体计数。
type ManifestTotals struct {
	Fetched   int `json:"fetched"`
	ValidJSON int `json:"valid_json"`
	Deduped   int `json:"deduped"`
	Sampled   int `json:"sampled"`
}

// Manifest 是 corpus/snapshots/<id>/manifest.json 的结构。
type Manifest struct {
	SchemaVersion   int            `json:"schema_version"`
	SnapshotID      string         `json:"snapshot_id"`
	CreatedAt       string         `json:"created_at"`
	Seed            int64          `json:"seed"`
	SourceOrigin    string         `json:"source_origin"`
	Totals          ManifestTotals `json:"totals"`
	Strata          map[string]int `json:"strata"`
	StrataAvailable map[string]int `json:"strata_available"`
	Shortfalls      map[string]int `json:"shortfalls,omitempty"`
	Items           []ManifestItem `json:"items"`
}

// SampleOptions 是 sample 的参数。
type SampleOptions struct {
	Size       int
	Seed       int64
	Quotas     map[string]int
	SnapshotID string
	Origin     string
	Fetched    int
	Deduped    int
}

// ParseQuotas 解析形如 "STATIC:60,JS:60,JSON:25" 的配额串。
func ParseQuotas(s string) (map[string]int, error) {
	out := map[string]int{}
	if strings.TrimSpace(s) == "" {
		return out, nil
	}
	valid := map[string]bool{}
	for _, st := range StrataOrder {
		valid[st] = true
	}
	for _, part := range strings.Split(s, ",") {
		part = strings.TrimSpace(part)
		if part == "" {
			continue
		}
		kv := strings.SplitN(part, ":", 2)
		if len(kv) != 2 {
			return nil, fmt.Errorf("bad quota %q (want STRATUM:N)", part)
		}
		k := strings.ToUpper(strings.TrimSpace(kv[0]))
		if !valid[k] {
			return nil, fmt.Errorf("unknown stratum %q", k)
		}
		n, err := strconv.Atoi(strings.TrimSpace(kv[1]))
		if err != nil || n < 0 {
			return nil, fmt.Errorf("bad quota count in %q", part)
		}
		out[k] = n
	}
	return out, nil
}

func shuffled(ids []string, seed int64) []string {
	cp := append([]string(nil), ids...)
	r := rand.New(rand.NewSource(seed))
	r.Shuffle(len(cp), func(i, j int) { cp[i], cp[j] = cp[j], cp[i] })
	return cp
}

// Sample 按主分层做确定性分层抽样，返回 manifest。
func Sample(cf *ClassifiedFile, opt SampleOptions) (*Manifest, error) {
	if opt.Size <= 0 {
		return nil, fmt.Errorf("size must be > 0")
	}
	quotaSum := 0
	for _, st := range StrataOrder {
		quotaSum += opt.Quotas[st]
	}
	if quotaSum > opt.Size {
		return nil, fmt.Errorf("quota sum %d exceeds size %d", quotaSum, opt.Size)
	}
	byStratum := map[string][]*Classification{}
	byID := map[string]*Classification{}
	for i := range cf.Sources {
		c := &cf.Sources[i]
		byID[c.ID] = c
		byStratum[c.Stratum] = append(byStratum[c.Stratum], c)
	}
	for st := range byStratum {
		sort.Slice(byStratum[st], func(i, j int) bool { return byStratum[st][i].ID < byStratum[st][j].ID })
	}

	selected := map[string]bool{}
	order := make([]string, 0, opt.Size)
	shortfalls := map[string]int{}

	for si, st := range StrataOrder {
		quota := opt.Quotas[st]
		if quota == 0 {
			continue
		}
		cands := byStratum[st]
		ids := make([]string, 0, len(cands))
		for _, c := range cands {
			ids = append(ids, c.ID)
		}
		ids = shuffled(ids, opt.Seed+int64(si+1)*1000)
		taken := 0
		for _, id := range ids {
			if taken >= quota || len(order) >= opt.Size {
				break
			}
			if selected[id] {
				continue
			}
			selected[id] = true
			order = append(order, id)
			taken++
		}
		if taken < quota {
			shortfalls[st] = quota - taken
		}
	}

	// 配额不足时，从剩余语料中确定性补齐
	if len(order) < opt.Size {
		var rest []string
		for i := range cf.Sources {
			id := cf.Sources[i].ID
			if !selected[id] {
				rest = append(rest, id)
			}
		}
		sort.Strings(rest)
		rest = shuffled(rest, opt.Seed+99000)
		for _, id := range rest {
			if len(order) >= opt.Size {
				break
			}
			selected[id] = true
			order = append(order, id)
		}
	}
	if len(order) < opt.Size {
		return nil, fmt.Errorf("corpus has only %d sources, cannot sample %d", len(order), opt.Size)
	}

	m := &Manifest{
		SchemaVersion:   1,
		SnapshotID:      opt.SnapshotID,
		CreatedAt:       time.Now().Format(time.RFC3339),
		Seed:            opt.Seed,
		SourceOrigin:    opt.Origin,
		Totals:          ManifestTotals{Fetched: opt.Fetched, ValidJSON: cf.Total, Deduped: opt.Deduped, Sampled: len(order)},
		Strata:          map[string]int{},
		StrataAvailable: map[string]int{},
		Shortfalls:      shortfalls,
		Items:           make([]ManifestItem, 0, len(order)),
	}
	if len(shortfalls) == 0 {
		m.Shortfalls = nil
	}
	for _, st := range StrataOrder {
		m.StrataAvailable[st] = len(byStratum[st])
	}
	for _, id := range order {
		c := byID[id]
		m.Strata[c.Stratum]++
		m.Items = append(m.Items, ManifestItem{
			ID:             c.ID,
			Name:           c.Name,
			URL:            c.URL,
			Group:          c.Group,
			Hash:           c.Hash,
			Stratum:        c.Stratum,
			StrataAll:      c.StrataAll,
			Features:       c.Features,
			EstimatedLevel: c.EstimatedLevel,
		})
	}
	return m, nil
}

// SampleFromFile 读取 classified.json，抽样并写出 manifest.json。
func SampleFromFile(classifiedPath string, opt SampleOptions) (*Manifest, error) {
	cf, err := LoadClassified(classifiedPath)
	if err != nil {
		return nil, err
	}
	m, err := Sample(cf, opt)
	if err != nil {
		return nil, err
	}
	if err := SaveManifest("", m); err != nil {
		return nil, err
	}
	return m, nil
}

// SaveManifest 把 manifest 写到 outPath（空串表示只返回不落盘）。
func SaveManifest(outPath string, m *Manifest) error {
	if outPath == "" {
		return nil
	}
	if err := os.MkdirAll(filepath.Dir(outPath), 0o755); err != nil {
		return err
	}
	data, err := json.MarshalIndent(m, "", "  ")
	if err != nil {
		return err
	}
	data = append(data, '\n')
	return os.WriteFile(outPath, data, 0o644)
}

// LoadManifest 读取 manifest.json。
func LoadManifest(path string) (*Manifest, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	m := &Manifest{}
	if err := json.Unmarshal(data, m); err != nil {
		return nil, err
	}
	return m, nil
}

// ValidateManifest 校验 manifest 的内部一致性。
func ValidateManifest(m *Manifest) error {
	if m.SchemaVersion != 1 {
		return fmt.Errorf("unsupported schema_version %d", m.SchemaVersion)
	}
	if m.SnapshotID == "" {
		return fmt.Errorf("snapshot_id is empty")
	}
	if len(m.Items) != m.Totals.Sampled {
		return fmt.Errorf("items=%d but totals.sampled=%d", len(m.Items), m.Totals.Sampled)
	}
	counts := map[string]int{}
	seen := map[string]bool{}
	for i, it := range m.Items {
		if it.ID == "" || it.Hash == "" || it.Stratum == "" {
			return fmt.Errorf("item[%d] missing id/hash/stratum", i)
		}
		if seen[it.ID] {
			return fmt.Errorf("duplicate item id %s", it.ID)
		}
		seen[it.ID] = true
		counts[it.Stratum]++
	}
	for st, n := range counts {
		if m.Strata[st] != n {
			return fmt.Errorf("strata[%s]=%d but items count=%d", st, m.Strata[st], n)
		}
	}
	for st, n := range m.Strata {
		if n != counts[st] {
			return fmt.Errorf("strata[%s]=%d but items count=%d", st, n, counts[st])
		}
	}
	return nil
}
