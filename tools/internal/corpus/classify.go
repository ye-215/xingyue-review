package corpus

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"time"
)

// 分层标签（与 XY-COMPAT-001 §2.1 一致）。
const (
	StratumStatic   = "STATIC"
	StratumJS       = "JS"
	StratumJSON     = "JSON"
	StratumEncoding = "ENCODING"
	StratumWebView  = "WEBVIEW"
	StratumLogin    = "LOGIN"
)

// StrataOrder 是抽样与报表使用的固定顺序。
var StrataOrder = []string{StratumStatic, StratumJS, StratumJSON, StratumEncoding, StratumWebView, StratumLogin}

// Features 是一条书源的扫描特征（对应 XY-COMPAT-001 §2.2 的 features）。
type Features struct {
	HasJS            bool           `json:"has_js"`
	UsesWebView      bool           `json:"uses_webview"`
	NeedsLogin       bool           `json:"needs_login"`
	UTF8OK           bool           `json:"utf8_ok"`
	APIsUsed         []string       `json:"apis_used"`
	APICalls         map[string]int `json:"api_calls,omitempty"`
	RhinoExtHits     int            `json:"rhino_ext_hits"`
	RhinoExtPatterns map[string]int `json:"rhino_ext_patterns,omitempty"`
	JSBlocks         int            `json:"js_blocks"`
	JSBytes          int            `json:"js_bytes"`
	CharsetHits      []string       `json:"charset_hits,omitempty"`
}

// RuleFeatures 是规则语法特性的命中计数（对应 XY-PLAN-002 §5.2）。
type RuleFeatures struct {
	CSS            int  `json:"css"`
	XPath          int  `json:"xpath"`
	JSON           int  `json:"json"`
	JS             int  `json:"js"`
	And            int  `json:"and"`
	Or             int  `json:"or"`
	Replace        int  `json:"replace"`
	Template       int  `json:"template"`
	Put            int  `json:"put"`
	Get            int  `json:"get"`
	NextTocURL     bool `json:"next_toc_url"`
	NextContentURL bool `json:"next_content_url"`
}

// Classification 是分类结果中的单条记录（不含书源正文）。
type Classification struct {
	ID             string       `json:"id"`
	Name           string       `json:"name"`
	URL            string       `json:"url"`
	Group          string       `json:"group"`
	Hash           string       `json:"hash"`
	Stratum        string       `json:"stratum"`
	StrataAll      []string     `json:"strata_all"`
	Features       Features     `json:"features"`
	RuleFeatures   RuleFeatures `json:"rule_features"`
	EstimatedLevel string       `json:"estimated_level"`
	Reasons        []string     `json:"reasons"`
	Warnings       []string     `json:"warnings,omitempty"`
}

// ClassifiedFile 是 classify 的输出文件（corpus/snapshots/<id>/classified.json）。
type ClassifiedFile struct {
	SchemaVersion int              `json:"schema_version"`
	GeneratedAt   string           `json:"generated_at"`
	Total         int              `json:"total"`
	StrataCounts  map[string]int   `json:"strata_counts"`
	LevelCounts   map[string]int   `json:"level_counts"`
	Sources       []Classification `json:"sources"`
}

var (
	ruleObjectKeys = []string{"ruleSearch", "ruleExplore", "ruleBookInfo", "ruleToc", "ruleContent"}
	topTextKeys    = []string{"searchUrl", "exploreUrl", "loginUrl", "loginCheckJs", "coverDecodeJs", "jsLib", "bookUrlPattern", "header"}

	reJava    = regexp.MustCompile(`java\.([A-Za-z_][A-Za-z0-9_]*)`)
	reWebView = regexp.MustCompile(`java\.(webView|webViewGetSource|webViewGetOverrideUrl|startBrowser|startBrowserAwait|getVerificationCode)\b`)
	reCharset = regexp.MustCompile(`(?i)\b(gbk|gb2312|gb18030|big5)\b`)

	reJSAt    = regexp.MustCompile(`@js:`)
	reJSLT    = regexp.MustCompile(`<js[\s>]`)
	reCSS     = regexp.MustCompile(`@css:`)
	reXPath   = regexp.MustCompile(`@xpath:`)
	reJSON    = regexp.MustCompile(`@json:`)
	rePut     = regexp.MustCompile(`@put\b`)
	reGet     = regexp.MustCompile(`@get\b`)
	reAnd     = regexp.MustCompile(`&&`)
	reOr      = regexp.MustCompile(`\|\|`)
	reReplace = regexp.MustCompile(`##`)
	reTmpl    = regexp.MustCompile(`\{\{`)

	// Rhino 中通过 java.* 包名访问 JDK 类（java.util.Base64 等）——不是宿主 API，单列为 Rhino 包对象访问。
	javaPackages = map[string]bool{
		"lang": true, "util": true, "io": true, "net": true, "math": true, "text": true,
		"time": true, "nio": true, "security": true, "sql": true, "beans": true,
		"awt": true, "swing": true, "applet": true,
	}

	rhinoPatterns = []struct {
		name string
		re   *regexp.Regexp
	}{
		{"for_each", regexp.MustCompile(`for\s+each\s*\(`)},
		{"importClass", regexp.MustCompile(`importClass\s*\(`)},
		{"Packages", regexp.MustCompile(`\bPackages\.`)},
		{"Java.type", regexp.MustCompile(`Java\.type\s*\(`)},
	}
)

// collectStrings 递归收集 JSON 值中的所有字符串（map 键排序保证顺序稳定）。
func collectStrings(v any, fn func(string)) {
	switch t := v.(type) {
	case string:
		fn(t)
	case map[string]any:
		keys := make([]string, 0, len(t))
		for k := range t {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		for _, k := range keys {
			collectStrings(t[k], fn)
		}
	case []any:
		for _, e := range t {
			collectStrings(e, fn)
		}
	}
}

func ruleField(s Source, ruleKey, field string) string {
	rm, ok := s[ruleKey].(map[string]any)
	if !ok {
		return ""
	}
	return strings.TrimSpace(str(rm[field]))
}

// ClassifySource 计算单条书源的特征、分层与预计兼容级别。
func ClassifySource(s Source, idx int) Classification {
	c := Classification{
		ID:    fmt.Sprintf("SRC-%04d", idx+1),
		Name:  strings.TrimSpace(str(s["bookSourceName"])),
		URL:   strings.TrimSpace(str(s["bookSourceUrl"])),
		Group: strings.TrimSpace(str(s["bookSourceGroup"])),
		Hash:  HashSource(s),
	}
	feat := Features{APIsUsed: []string{}, APICalls: map[string]int{}, RhinoExtPatterns: map[string]int{}}
	var b strings.Builder
	jsBytes := 0
	jsBlocks := 0
	onString := func(x string) {
		if x == "" {
			return
		}
		b.WriteString(x)
		b.WriteString("\n")
		if strings.Contains(x, "@js:") || strings.Contains(x, "<js") {
			jsBytes += len(x)
			jsBlocks += len(reJSAt.FindAllString(x, -1)) + len(reJSLT.FindAllString(x, -1))
		}
	}
	collectStringsFrom := func(v any) { collectStrings(v, onString) }
	for _, k := range topTextKeys {
		if v, ok := s[k]; ok {
			collectStringsFrom(v)
		}
	}
	for _, k := range ruleObjectKeys {
		if v, ok := s[k]; ok {
			collectStringsFrom(v)
		}
	}
	text := b.String()

	// java.* API 调用（排除 Rhino 的 java.<package>.* JDK 包对象访问；"Packages.java.x" 已计入 Packages，不重复计）
	for _, loc := range reJava.FindAllStringSubmatchIndex(text, -1) {
		name := text[loc[2]:loc[3]]
		if javaPackages[name] {
			if start := loc[0]; start >= len("Packages.") && text[start-len("Packages."):start] == "Packages." {
				continue
			}
			feat.RhinoExtPatterns["java."+name]++
			continue
		}
		feat.APICalls[name]++
	}
	for name := range feat.APICalls {
		feat.APIsUsed = append(feat.APIsUsed, name)
	}
	sort.Strings(feat.APIsUsed)

	// WebView / 浏览器交互
	wv := map[string]int{}
	for _, m := range reWebView.FindAllStringSubmatch(text, -1) {
		wv[m[1]]++
	}
	feat.UsesWebView = len(wv) > 0

	// 字符集
	cs := map[string]bool{}
	for _, m := range reCharset.FindAllString(strings.ToLower(text), -1) {
		cs[m] = true
	}
	for k := range cs {
		feat.CharsetHits = append(feat.CharsetHits, k)
	}
	sort.Strings(feat.CharsetHits)
	feat.UTF8OK = len(feat.CharsetHits) == 0

	// 登录
	loginURL := strings.TrimSpace(str(s["loginUrl"]))
	loginUI := strings.TrimSpace(str(s["loginUi"]))
	feat.NeedsLogin = loginURL != "" || (loginUI != "" && loginUI != "[]" && loginUI != "null")

	// Rhino 扩展语法
	for _, p := range rhinoPatterns {
		if n := len(p.re.FindAllStringIndex(text, -1)); n > 0 {
			feat.RhinoExtPatterns[p.name] = n
			feat.RhinoExtHits += n
		}
	}
	for k, n := range feat.RhinoExtPatterns {
		if strings.HasPrefix(k, "java.") {
			feat.RhinoExtHits += n // Rhino JDK 包对象访问（java.util.* 等）
		}
	}

	feat.JSBlocks = jsBlocks
	feat.JSBytes = jsBytes
	feat.HasJS = jsBlocks > 0 || len(feat.APIsUsed) > 0

	// 规则语法特征
	rf := RuleFeatures{
		CSS:            len(reCSS.FindAllStringIndex(text, -1)),
		XPath:          len(reXPath.FindAllStringIndex(text, -1)),
		JSON:           len(reJSON.FindAllStringIndex(text, -1)),
		JS:             len(reJSAt.FindAllStringIndex(text, -1)),
		And:            len(reAnd.FindAllStringIndex(text, -1)),
		Or:             len(reOr.FindAllStringIndex(text, -1)),
		Replace:        len(reReplace.FindAllStringIndex(text, -1)),
		Template:       len(reTmpl.FindAllStringIndex(text, -1)),
		Put:            len(rePut.FindAllStringIndex(text, -1)),
		Get:            len(reGet.FindAllStringIndex(text, -1)),
		NextTocURL:     ruleField(s, "ruleToc", "nextTocUrl") != "",
		NextContentURL: ruleField(s, "ruleContent", "nextContentUrl") != "",
	}

	searchURL := strings.TrimSpace(str(s["searchUrl"]))
	exploreURL := strings.TrimSpace(str(s["exploreUrl"]))
	jsonHint := rf.JSON > 0 || strings.Contains(strings.ToLower(searchURL), ".json") || strings.Contains(strings.ToLower(exploreURL), ".json")

	// 分层
	all := make([]string, 0, 4)
	if feat.NeedsLogin {
		all = append(all, StratumLogin)
	}
	if feat.UsesWebView {
		all = append(all, StratumWebView)
	}
	if !feat.UTF8OK {
		all = append(all, StratumEncoding)
	}
	if jsonHint {
		all = append(all, StratumJSON)
	}
	if feat.HasJS {
		all = append(all, StratumJS)
	}
	primary := StratumStatic
	if len(all) > 0 {
		primary = all[0]
	} else {
		all = append(all, StratumStatic)
	}

	// 预计兼容级别
	level := "C1"
	switch {
	case feat.UsesWebView:
		level = "C3"
	case feat.HasJS:
		level = "C2"
	}

	// 理由
	var reasons []string
	if feat.NeedsLogin {
		if loginURL != "" {
			reasons = append(reasons, "依赖登录（loginUrl 非空）")
		} else {
			reasons = append(reasons, "依赖登录（loginUi 非空）")
		}
	}
	if feat.UsesWebView {
		keys := make([]string, 0, len(wv))
		for k := range wv {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		parts := make([]string, 0, len(keys))
		for _, k := range keys {
			parts = append(parts, fmt.Sprintf("%s×%d", k, wv[k]))
		}
		reasons = append(reasons, "WebView/浏览器 API: "+strings.Join(parts, ", "))
	}
	if !feat.UTF8OK {
		reasons = append(reasons, "非 UTF-8 字符集: "+strings.Join(feat.CharsetHits, ", "))
	}
	if jsonHint {
		reasons = append(reasons, fmt.Sprintf("JSON 规则 @json:×%d", rf.JSON))
	}
	if feat.HasJS {
		reasons = append(reasons, fmt.Sprintf("JS 块 %d 处 / java.* API %d 个", feat.JSBlocks, len(feat.APIsUsed)))
	}
	if feat.RhinoExtHits > 0 {
		reasons = append(reasons, fmt.Sprintf("Rhino 扩展语法 %d 处", feat.RhinoExtHits))
	}
	if len(reasons) == 0 {
		reasons = append(reasons, "纯静态规则")
	}

	// 警告
	var warnings []string
	if searchURL == "" && exploreURL == "" {
		warnings = append(warnings, "no_search_and_explore")
	}
	if feat.JSBytes > 50*1024 {
		warnings = append(warnings, "js_bytes_gt_50k")
	}

	c.Stratum = primary
	c.StrataAll = all
	c.Features = feat
	c.RuleFeatures = rf
	c.EstimatedLevel = level
	c.Reasons = reasons
	c.Warnings = warnings
	return c
}

// ClassifyFile 读取 unique.json，输出 classified.json。
func ClassifyFile(inPath, outPath string) (*ClassifiedFile, error) {
	sources, err := LoadSources(inPath)
	if err != nil {
		return nil, err
	}
	cf := &ClassifiedFile{
		SchemaVersion: 1,
		GeneratedAt:   time.Now().Format(time.RFC3339),
		Total:         len(sources),
		StrataCounts:  map[string]int{},
		LevelCounts:   map[string]int{},
		Sources:       make([]Classification, 0, len(sources)),
	}
	for i, s := range sources {
		c := ClassifySource(s, i)
		cf.Sources = append(cf.Sources, c)
		cf.StrataCounts[c.Stratum]++
		cf.LevelCounts[c.EstimatedLevel]++
	}
	if err := os.MkdirAll(filepath.Dir(outPath), 0o755); err != nil {
		return nil, err
	}
	f, err := os.Create(outPath)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	enc := json.NewEncoder(f)
	enc.SetEscapeHTML(false)
	if err := enc.Encode(cf); err != nil {
		return nil, err
	}
	return cf, nil
}

// LoadClassified 读取 classified.json。
func LoadClassified(path string) (*ClassifiedFile, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	cf := &ClassifiedFile{}
	if err := json.Unmarshal(data, cf); err != nil {
		return nil, err
	}
	return cf, nil
}
