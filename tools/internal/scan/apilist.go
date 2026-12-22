package scan

import (
	"encoding/json"
	"fmt"
	"os"
)

// APIInfo 描述一个 java.* 宿主 API（导出为 docs/compat/api-list.json，供扫描器使用）。
type APIInfo struct {
	Name     string `json:"name"`
	Tier     string `json:"tier"`     // A / B / C（XY-COMPAT-001 §3）
	Priority string `json:"priority"` // P0 / P1 / P2
	Status   string `json:"status"`   // planned / implemented
	Note     string `json:"note,omitempty"`
}

type apiSeed struct {
	name, tier, prio, note string
}

// DefaultAPIs 返回 XY-COMPAT-001 §3 的 A/B/C 档 API 清单（S0 时全部为 planned）。
func DefaultAPIs() []APIInfo {
	seeds := []apiSeed{
		// A 档 · 网络（§3.1）
		{"ajax", "A", "P0", "网络"}, {"ajaxAll", "A", "P1", "网络"}, {"connect", "A", "P0", "网络"},
		{"get", "A", "P1", "网络"}, {"head", "A", "P2", "网络"}, {"post", "A", "P0", "网络"},
		{"getCookie", "A", "P0", "网络"}, {"getWebViewUA", "A", "P1", "网络"},
		// A 档 · 编码/文本/时间（§3.2）
		{"base64Decode", "A", "P0", "编码"}, {"base64DecodeToByteArray", "A", "P1", "编码"},
		{"base64Encode", "A", "P0", "编码"}, {"hexDecodeToByteArray", "A", "P1", "编码"},
		{"hexDecodeToString", "A", "P1", "编码"}, {"hexEncodeToString", "A", "P1", "编码"},
		{"strToBytes", "A", "P1", "编码"}, {"bytesToStr", "A", "P1", "编码"},
		{"encodeURI", "A", "P1", "编码"}, {"htmlFormat", "A", "P0", "编码"},
		{"t2s", "A", "P1", "文本"}, {"s2t", "A", "P1", "文本"},
		{"timeFormatUTC", "A", "P2", "时间"}, {"timeFormat", "A", "P1", "时间（S0 复核上调：覆盖 111 源）"},
		{"toNumChapter", "A", "P2", "文本"}, {"randomUUID", "A", "P2", "标识"}, {"androidId", "A", "P2", "标识"},
		// A 档 · 摘要与加解密（§3.3）
		{"md5Encode", "A", "P0", "摘要"}, {"md5Encode16", "A", "P0", "摘要"},
		{"digestHex", "A", "P1", "摘要"}, {"digestBase64Str", "A", "P1", "摘要"},
		{"HMacHex", "A", "P1", "摘要"}, {"HMacBase64", "A", "P1", "摘要"},
		{"createSymmetricCrypto", "A", "P1", "加密"}, {"createAsymmetricCrypto", "A", "P2", "加密"}, {"createSign", "A", "P2", "加密"},
		// A 档 · 已弃用加解密（§3.3 A-C6）
		{"aesDecodeToByteArray", "A", "P2", "弃用"}, {"aesDecodeToString", "A", "P2", "弃用"},
		{"aesDecodeArgsBase64Str", "A", "P2", "弃用"}, {"aesBase64DecodeToByteArray", "A", "P2", "弃用"},
		{"aesBase64DecodeToString", "A", "P2", "弃用"}, {"aesEncodeToByteArray", "A", "P2", "弃用"},
		{"aesEncodeToString", "A", "P2", "弃用"}, {"aesEncodeToBase64ByteArray", "A", "P2", "弃用"},
		{"aesEncodeToBase64String", "A", "P2", "弃用"}, {"aesEncodeArgsBase64Str", "A", "P2", "弃用"},
		{"desDecodeToString", "A", "P2", "弃用"}, {"desBase64DecodeToString", "A", "P2", "弃用"},
		{"desEncodeToString", "A", "P2", "弃用"}, {"desEncodeToBase64String", "A", "P2", "弃用"},
		{"tripleDESDecodeStr", "A", "P2", "弃用"}, {"tripleDESDecodeArgsBase64Str", "A", "P2", "弃用"},
		{"tripleDESEncodeBase64Str", "A", "P2", "弃用"}, {"tripleDESEncodeArgsBase64Str", "A", "P2", "弃用"},
		// A 档 · 字体反爬与 URL/日志（§3.5）
		{"queryTTF", "A", "P2", "字体"}, {"queryBase64TTF", "A", "P2", "字体"}, {"replaceFont", "A", "P2", "字体"},
		// A 档 · AnalyzeRule / AnalyzeUrl 上下文方法（S0 发现并核对源码：java = 规则对象实例，实现 JsExtensions 并额外暴露以下方法）
		{"put", "A", "P0", "AnalyzeRule 上下文"}, {"getString", "A", "P0", "AnalyzeRule 上下文"},
		// 注：AnalyzeRule.get(key) 与网络 java.get(url, headers) 同名，扫描器按名字合并统计；S2 按上下文分别实现
		{"getStringList", "A", "P1", "AnalyzeRule 上下文"},
		{"getElement", "A", "P1", "AnalyzeRule 上下文"}, {"getElements", "A", "P1", "AnalyzeRule 上下文"},
		{"setContent", "A", "P1", "AnalyzeRule 上下文"}, {"refreshTocUrl", "A", "P2", "AnalyzeRule 上下文"},
		{"toURL", "A", "P2", "URL"}, {"log", "A", "P0", "调试"}, {"logType", "A", "P2", "调试"},
		{"toast", "A", "P2", "调试"}, {"longToast", "A", "P2", "调试"},
		// B 档 · 文件/缓存/压缩（§3.4）
		{"importScript", "B", "P0", "脚本"}, {"cacheFile", "B", "P1", "缓存"}, {"downloadFile", "B", "P2", "缓存"},
		{"getFile", "B", "P2", "文件"}, {"readFile", "B", "P2", "文件"}, {"readTxtFile", "B", "P2", "文件"},
		{"deleteFile", "B", "P2", "文件"}, {"unzipFile", "B", "P2", "压缩"}, {"un7zFile", "B", "P2", "压缩"},
		{"unrarFile", "B", "P2", "压缩"}, {"unArchiveFile", "B", "P2", "压缩"}, {"getTxtInFolder", "B", "P2", "压缩"},
		{"getZipStringContent", "B", "P2", "压缩"}, {"getZipByteArrayContent", "B", "P2", "压缩"},
		{"getRarStringContent", "B", "P2", "压缩"}, {"getRarByteArrayContent", "B", "P2", "压缩"},
		{"get7zStringContent", "B", "P2", "压缩"}, {"get7zByteArrayContent", "B", "P2", "压缩"},
		// C 档 · 浏览器交互（§3.6）
		{"webView", "C", "P1", "浏览器"}, {"webViewGetSource", "C", "P2", "浏览器"},
		{"webViewGetOverrideUrl", "C", "P2", "浏览器"}, {"startBrowser", "C", "P2", "浏览器"},
		{"startBrowserAwait", "C", "P2", "浏览器"}, {"getVerificationCode", "C", "P2", "浏览器"}, {"openUrl", "C", "P2", "浏览器"},
	}
	apis := make([]APIInfo, 0, len(seeds))
	for _, s := range seeds {
		apis = append(apis, APIInfo{Name: s.name, Tier: s.tier, Priority: s.prio, Status: "planned", Note: s.note})
	}
	return apis
}

// LoadAPIList 读取 api-list.json：接受 []APIInfo 或 {"apis": [...]}。
func LoadAPIList(path string) ([]APIInfo, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var arr []APIInfo
	if err := json.Unmarshal(data, &arr); err == nil && len(arr) > 0 {
		return arr, nil
	}
	var wrap struct {
		APIs []APIInfo `json:"apis"`
	}
	if err := json.Unmarshal(data, &wrap); err != nil {
		return nil, err
	}
	if len(wrap.APIs) == 0 {
		return nil, fmt.Errorf("api list %s is empty or malformed", path)
	}
	return wrap.APIs, nil
}
