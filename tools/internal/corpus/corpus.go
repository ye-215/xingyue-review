// Package corpus 实现 XY-PLAN-002 的 T1 语料采集与抽样：
// fetch（从本地目录或 URL 清单加载书源并去重规范化）、classify（分层特征）、
// sample（确定性分层抽样并生成 manifest）、manifest（校验 manifest）。
package corpus

import (
	"bufio"
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"io/fs"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"sync"
	"time"
)

// Source 表示一条书源 JSON 对象。
type Source map[string]any

// FetchStats 是 T1 fetch 的统计信息，写入 --stats 文件。
type FetchStats struct {
	Files        int `json:"files"`
	RawEntries   int `json:"raw_entries"`
	Invalid      int `json:"invalid"`
	InvalidFiles int `json:"invalid_files,omitempty"`
	Deduped      int `json:"deduped"`
	Unique       int `json:"unique"`
}

// FetchResult 是 fetch 的返回值。
type FetchResult struct {
	Stats   FetchStats `json:"stats"`
	Sources []Source   `json:"-"`
}

func str(v any) string {
	if s, ok := v.(string); ok {
		return s
	}
	return ""
}

// decodeSources 接受 JSON 数组或单个对象；数字保留为 json.Number。
func decodeSources(data []byte) ([]Source, error) {
	dec := json.NewDecoder(bytes.NewReader(data))
	dec.UseNumber()
	var arr []Source
	if err := dec.Decode(&arr); err == nil {
		out := make([]Source, 0, len(arr))
		for _, s := range arr {
			if s != nil {
				out = append(out, s)
			}
		}
		return out, nil
	}
	dec2 := json.NewDecoder(bytes.NewReader(data))
	dec2.UseNumber()
	var one Source
	if err := dec2.Decode(&one); err != nil {
		return nil, err
	}
	if one == nil {
		return nil, fmt.Errorf("empty object")
	}
	return []Source{one}, nil
}

func lastUpdate(s Source) float64 {
	switch v := s["lastUpdateTime"].(type) {
	case json.Number:
		f, _ := v.Float64()
		return f
	case float64:
		return v
	}
	return 0
}

// HashSource 返回规范化后书源对象的 SHA-256（Go 的 json.Marshal 对 map 键排序，结果稳定）。
func HashSource(s Source) string {
	b, _ := json.Marshal(s)
	sum := sha256.Sum256(b)
	return "sha256:" + hex.EncodeToString(sum[:])
}

// ProcessFiles 解析若干书源 JSON 文件，按 bookSourceUrl 去重（保留 lastUpdateTime 更新者，平局取先出现者）。
func ProcessFiles(files []string) (*FetchResult, error) {
	res := &FetchResult{}
	byURL := make(map[string]Source)
	byURLTime := make(map[string]float64)
	for _, f := range files {
		data, err := os.ReadFile(f)
		if err != nil {
			return nil, err
		}
		srcs, err := decodeSources(data)
		if err != nil {
			res.Stats.InvalidFiles++
			continue
		}
		res.Stats.Files++
		for _, s := range srcs {
			res.Stats.RawEntries++
			u := strings.TrimSpace(str(s["bookSourceUrl"]))
			if u == "" {
				res.Stats.Invalid++
				continue
			}
			s["bookSourceUrl"] = u
			lu := lastUpdate(s)
			if _, ok := byURL[u]; ok {
				res.Stats.Deduped++
				if lu > byURLTime[u] {
					byURL[u] = s
					byURLTime[u] = lu
				}
				continue
			}
			byURL[u] = s
			byURLTime[u] = lu
		}
	}
	urls := make([]string, 0, len(byURL))
	for u := range byURL {
		urls = append(urls, u)
	}
	sort.Strings(urls)
	res.Sources = make([]Source, 0, len(urls))
	for _, u := range urls {
		res.Sources = append(res.Sources, byURL[u])
	}
	res.Stats.Unique = len(res.Sources)
	return res, nil
}

// FetchFromDir 从本地目录（递归）加载 *.json 书源文件。
func FetchFromDir(dir string) (*FetchResult, error) {
	var files []string
	err := filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if d.IsDir() {
			return nil
		}
		name := d.Name()
		if strings.HasPrefix(name, ".") {
			return nil
		}
		if strings.HasSuffix(strings.ToLower(name), ".json") {
			files = append(files, path)
		}
		return nil
	})
	if err != nil {
		return nil, err
	}
	sort.Strings(files)
	if len(files) == 0 {
		return nil, fmt.Errorf("no .json files found under %s", dir)
	}
	return ProcessFiles(files)
}

type hostLimiter struct {
	mu       sync.Mutex
	last     map[string]time.Time
	interval time.Duration
}

func (l *hostLimiter) wait(host string) {
	l.mu.Lock()
	now := time.Now()
	if t, ok := l.last[host]; ok {
		if next := t.Add(l.interval); next.After(now) {
			l.mu.Unlock()
			time.Sleep(time.Until(next))
			now = time.Now()
		}
	}
	l.last[host] = now
	l.mu.Unlock()
}

const maxFetchBytes = 128 << 20

// FetchFromList 读取 URL 清单（每行一个，忽略空行与 # 开头），抓取后保存到 <outDir>/fetched/ 再统一处理。
func FetchFromList(listFile, outDir string, timeout, rate time.Duration, concurrency int) (*FetchResult, error) {
	lf, err := os.Open(listFile)
	if err != nil {
		return nil, err
	}
	defer lf.Close()
	var urls []string
	sc := bufio.NewScanner(lf)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		urls = append(urls, line)
	}
	if err := sc.Err(); err != nil {
		return nil, err
	}
	if len(urls) == 0 {
		return nil, fmt.Errorf("no urls in %s", listFile)
	}
	if concurrency < 1 {
		concurrency = 1
	}
	if concurrency > 16 {
		concurrency = 16
	}

	fetchedDir := filepath.Join(outDir, "fetched")
	if err := os.MkdirAll(fetchedDir, 0o755); err != nil {
		return nil, err
	}
	client := &http.Client{Timeout: timeout}
	limiter := &hostLimiter{last: make(map[string]time.Time), interval: rate}

	var (
		wg       sync.WaitGroup
		mu       sync.Mutex
		saved    []string
		failures int
	)
	jobs := make(chan string)
	for i := 0; i < concurrency; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for u := range jobs {
				parsed, err := url.Parse(u)
				if err != nil || parsed.Host == "" {
					mu.Lock()
					failures++
					mu.Unlock()
					continue
				}
				limiter.wait(parsed.Host)
				req, err := http.NewRequest(http.MethodGet, u, nil)
				if err != nil {
					mu.Lock()
					failures++
					mu.Unlock()
					continue
				}
				req.Header.Set("User-Agent", "xingyue-tools/0.1 (compat corpus; non-commercial research)")
				resp, err := client.Do(req)
				if err != nil {
					mu.Lock()
					failures++
					mu.Unlock()
					continue
				}
				body, readErr := io.ReadAll(io.LimitReader(resp.Body, maxFetchBytes))
				resp.Body.Close()
				if readErr != nil || resp.StatusCode != http.StatusOK {
					mu.Lock()
					failures++
					mu.Unlock()
					continue
				}
				sum := sha256.Sum256([]byte(u))
				name := hex.EncodeToString(sum[:8]) + ".json"
				if err := os.WriteFile(filepath.Join(fetchedDir, name), body, 0o644); err != nil {
					mu.Lock()
					failures++
					mu.Unlock()
					continue
				}
				mu.Lock()
				saved = append(saved, filepath.Join(fetchedDir, name))
				mu.Unlock()
			}
		}()
	}
	for _, u := range urls {
		jobs <- u
	}
	close(jobs)
	wg.Wait()
	sort.Strings(saved)
	if len(saved) == 0 {
		return nil, fmt.Errorf("all %d url(s) failed", failures)
	}
	res, err := ProcessFiles(saved)
	if err != nil {
		return nil, err
	}
	res.Stats.InvalidFiles += failures
	return res, nil
}

// WriteUnique 将去重规范化后的书源数组写入 out（紧凑 JSON）。
func WriteUnique(out string, sources []Source) error {
	if err := os.MkdirAll(filepath.Dir(out), 0o755); err != nil {
		return err
	}
	f, err := os.Create(out)
	if err != nil {
		return err
	}
	defer f.Close()
	enc := json.NewEncoder(f)
	return enc.Encode(sources)
}

// LoadSources 读取 unique.json（书源对象数组）。
func LoadSources(path string) ([]Source, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	dec := json.NewDecoder(bytes.NewReader(data))
	dec.UseNumber()
	var arr []Source
	if err := dec.Decode(&arr); err != nil {
		return nil, err
	}
	return arr, nil
}
