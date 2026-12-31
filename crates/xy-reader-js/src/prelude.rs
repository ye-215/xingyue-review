//! 旧 `xy-js` JS prelude 原样迁移（Rhino/Java 最小互操作与 Legado 全局对象）。

pub const PRELUDE: &str = r#"
(function(){
  const call = function(name, args){
    const raw = __host.call(name, JSON.stringify(args || []));
    const r = JSON.parse(raw);
    if(!r.ok) throw new Error(r.error || ('host call failed: ' + name));
    return r.value;
  };
  globalThis.__call = call;
  function wrapEl(o){
    return {
      text: function(){ return o.text; },
      html: function(){ return o.html; },
      outer: function(){ return o.outer; },
      textNodes: function(){ return o.text; },
      ownText: function(){ return o.text; },
      attr: function(n){ return (o.attrs || {})[n] || ''; },
      select: function(){ return []; },
      toString: function(){ return o.text; }
    };
  }
  globalThis.__wrapEl = wrapEl;
  // Rhino/Java 互操作最小桥：仅覆盖 S0/S2 语料里出现的 javax.crypto(DESede/AES) + android.util.Base64 + String.getBytes
  String.prototype.getBytes = function(charset){
    const cs = charset || 'utf-8';
    const b = __call('str_to_bytes', [this.toString(), cs]);
    const o = { __jbytes: b, length: b.length };
    o.toString = function(){ return __call('bytes_to_str', [b, cs]); };
    return o;
  };
  function javaBytes(b){ return { __jbytes: b, length: b.length, toString: function(){ return __call('bytes_to_str', [b, 'utf-8']); } }; }
  Array.prototype.toArray = function(){ return this; };
  Array.prototype.size = function(){ return this.length; };
  Array.prototype.get = function(i){ return this[i]; };
  const J = {};
  J.javax = {
    crypto: {
      Cipher: {
        getInstance: function(trans){
          return {
            trans: String(trans), mode: 2, key: null, iv: null,
            init: function(mode, key, iv){ this.mode = mode; this.key = key; this.iv = iv; },
            doFinal: function(data){
              const bytes = (data && data.__jbytes) ? data.__jbytes : data;
              return __call('legacy_cipher', [this.trans, this.mode, this.key, this.iv, bytes]);
            }
          };
        }
      },
      spec: {
        SecretKeySpec: function(key, alg){ return { __jkey: (key && key.__jbytes) ? key.__jbytes : key, alg: String(alg) }; },
        IvParameterSpec: function(iv){ return { __jiv: (iv && iv.__jbytes) ? iv.__jbytes : iv }; }
      }
    }
  };
  J.android = {
    text: { TextUtils: {
      isEmpty: function(s){ return s === null || s === undefined || String(s).length === 0; },
      equals: function(a, b){ return String(a) === String(b); },
      join: function(delim, it){ try { return Array.prototype.slice.call(it).join(delim); } catch(e){ return String(it); } }
    } },
    util: {
      Base64: {
        decode: function(str, flags){
          let s;
          if (typeof str === 'string') s = str;
          else if (str && str.__jbytes) s = __call('bytes_to_str', [str.__jbytes, 'utf-8']);
          else s = String(str);
          return javaBytes(__call('j_base64_decode', [s, flags || 0]));
        }
      }
    }
  };
  J.java = { lang: { String: function(x){ return String(x); } },
    net: { URLEncoder: { encode: function(s, enc){ return call('encode_uri', [String(s), enc || 'utf-8']).replace(/\+/g, '%20'); } } },
    util: { ArrayList: function(){ const a=[]; a.add=function(x){a.push(x); return true;}; a.size=function(){return a.length;}; a.get=function(i){return a[i];}; return a; },
      HashMap: function(){ const m={}; m.put=function(k,v){m[String(k)]=v; return v;}; m.get=function(k){return m[String(k)];}; m.containsKey=function(k){return String(k) in m;}; m.remove=function(k){delete m[String(k)];}; return m; } }
  };
  globalThis.JavaImporter = function(){
    return { packages: [], importPackage: function(){ for (let i=0;i<arguments.length;i++) this.packages.push(arguments[i]); } };
  };
  globalThis.importPackage = function(){};
  globalThis.importClass = function(){};
  globalThis.Packages = new Proxy(J, { get: function(t, p){
    // 未列入最小桥的包：访问到具体类时再报错
    if (p in t) return t[p];
    return new Proxy({}, { get: function(_, q){ throw new Error('rhino_java_interop_unavailable: Packages.' + String(p) + '.' + String(q)); } });
  }});
  // HTTP 响应包装：MD3 `java.get/connect` 返回 Jsoup Connection.Response / StrResponse。
  // 同时兼容 `headers('Location')`（返回同名响应头数组）与 `headers()`/`header(name)`。
  function makeHeaderAccessor(map){
    map = map || {};
    const lower = {};
    for (var k in map) {
      if (Object.prototype.hasOwnProperty.call(map, k)) lower[String(k).toLowerCase()] = map[k];
    }
    function values(name){
      var v = lower[String(name).toLowerCase()];
      if (v === undefined || v === null) return [];
      return Array.isArray(v) ? v : [v];
    }
    const headers = function(name){
      if (name === undefined || name === null) {
        const out = {};
        for (var key in lower) out[key] = lower[key];
        out.get = function(n){ var v = lower[String(n).toLowerCase()]; return v === undefined ? null : v; };
        out.header = function(n){ var a = values(n); return a.length ? a[0] : ''; };
        out.values = function(n){ return values(n); };
        return out;
      }
      return values(name);
    };
    headers.get = function(n){ var v = lower[String(n).toLowerCase()]; return v === undefined ? null : v; };
    headers.header = function(n){ var a = values(n); return a.length ? a[0] : ''; };
    headers.values = function(n){ return values(n); };
    return headers;
  }
  function makeResponse(r){
    if (r === null || r === undefined) return r;
    if (typeof r === 'string') return r;
    const h = makeHeaderAccessor(r.headers || {});
    return {
      code: function(){ return r.code; },
      statusCode: function(){ return r.code; },
      statusMessage: function(){ return r.statusMessage || ''; },
      url: function(){ return r.url; },
      body: function(){ return r.body === undefined ? '' : r.body; },
      headers: h,
      header: function(n){ return h.header(n); },
      contentType: function(){ return r.contentType || ''; },
      charset: function(){ return ''; },
      toString: function(){ return r.body === undefined ? '' : String(r.body); }
    };
  }
  const java = {
    ajax: function(url, headers){ return call('ajax',[url, headers==null?null:headers]); },
    ajaxAll: function(urls, headers){ return call('ajax_all',[urls, headers==null?null:headers]); },
    connect: function(url, headers){
      return makeResponse(call('connect',[url, headers==null?null:headers]));
    },
    get: function(a,b){
      // 兼容旧变量读取：单参数且非 http(s) URL 走 job 变量；URL 请求按 MD3 返回响应对象。
      if(b===undefined && typeof a === 'string' && !/^https?:\/\//i.test(a)) return call('var_get',[a]);
      return makeResponse(call('get',[a, b==null?null:b]));
    },
    head: function(url, headers){ return call('head',[url, headers==null?null:headers]); },
    post: function(url, body, headers){ return call('post',[url, body===undefined?null:body, headers==null?null:headers]); },
    put: function(k,v){ return call('put',[k,v]); },
    getCookie: function(url){ return call('get_cookie',[url||'']); },
    getWebViewUA: function(){ return call('webview_ua',[]); },
    base64Decode: function(s, flags){ return call('base64_decode',[s, flags]); },
    base64DecodeToByteArray: function(s, flags){ return call('base64_decode_bytes',[s, flags]); },
    base64Encode: function(s, flags){ return call('base64_encode',[s, flags]); },
    hexDecodeToByteArray: function(s){ return call('hex_decode_bytes',[s]); },
    hexDecodeToString: function(s, charset){ return call('hex_decode_string',[s, charset]); },
    hexEncodeToString: function(a, charset){ return call('hex_encode_string',[a, charset]); },
    strToBytes: function(s, charset){ return call('str_to_bytes',[s, charset]); },
    bytesToStr: function(a, charset){ return call('bytes_to_str',[a, charset]); },
    encodeURI: function(s, charset){ return call('encode_uri',[s, charset]); },
    htmlFormat: function(s){ return call('html_format',[s]); },
    t2s: function(s){ return call('t2s',[s]); },
    s2t: function(s){ return call('s2t',[s]); },
    timeFormatUTC: function(ts, fmt, sh){ return call('time_format_utc',[ts, fmt, sh]); },
    timeFormat: function(ts, fmt){ return call('time_format',[ts, fmt]); },
    toNumChapter: function(s){ return call('to_num_chapter',[s]); },
    randomUUID: function(){ return call('random_uuid',[]); },
    androidId: function(){ return call('android_id',[]); },
    md5Encode: function(s){ return call('md5_encode',[s]); },
    md5Encode16: function(s){ return call('md5_encode_16',[s]); },
    digestHex: function(s, algo){ return call('digest_hex',[s, algo]); },
    digestBase64Str: function(s, algo){ return call('digest_base64',[s, algo]); },
    HMacHex: function(s, algo, key){ return call('hmac_hex',[s, algo, key]); },
    HMacBase64: function(s, algo, key){ return call('hmac_base64',[s, algo, key]); },
    getString: function(rule, mContent, isUrl){ return call('get_string',[rule, mContent===undefined?null:mContent, isUrl===undefined?null:isUrl]); },
    getStringList: function(rule){ return call('get_string_list',[rule]); },
    getElement: function(rule){ const o = call('get_element',[rule]); return o ? wrapEl(o) : null; },
    getElements: function(rule){ const arr = call('get_elements',[rule]); return (arr||[]).map(wrapEl); },
    setContent: function(content, baseUrl){ return call('set_content',[content, baseUrl===undefined?null:baseUrl]); },
    refreshTocUrl: function(){ return call('refresh_toc_url',[]); },
    log: function(msg){ return call('log',[String(msg)]); },
    logType: function(msg){ return call('log',[String(msg)]); },
    toast: function(msg){ return call('toast',[String(msg)]); },
    longToast: function(msg){ return call('long_toast',[String(msg)]); },
    startBrowser: function(url, ...rest){ return call('webview_start_browser',[url, rest.length?rest[rest.length-1]:null]); },
    startBrowserAwait: function(url, ...rest){ return call('webview_start_browser_await',[url, rest.length?rest[rest.length-1]:null]); },
    webView: function(html, url, js){ return call('webview_load',[html==null?'':String(html), url==null?'':String(url), js==null?'':String(js)]); },
    webViewGetSource: function(html, url, js, sourceRegex){ return call('webview_get_source',[html==null?'':String(html), url==null?'':String(url), js==null?'':String(js), sourceRegex==null?'':String(sourceRegex)]); },
    webViewGetOverrideUrl: function(html, url, js, overrideUrlRegex){ return call('webview_get_override_url',[html==null?'':String(html), url==null?'':String(url), js==null?'':String(js), overrideUrlRegex==null?'':String(overrideUrlRegex)]); },
    getVerificationCode: function(url, ...rest){ return call('webview_verification_code',[url]); },
    openUrl: function(url){ return call('webview_open_url',[url]); },
    importScript: function(path){ return call('import_script',[path]); },
    cacheFile: function(url, saveTime){ return call('cache_file',[url, saveTime==null?null:saveTime]); },
    downloadFile: function(url){ return call('download_file',[url]); },
    getFile: function(path){ return call('get_file',[path]); },
    readFile: function(path, charset){ return call('read_file',[path, charset==null?null:charset]); },
    readTxtFile: function(path, charset){ return call('read_file',[path, charset==null?null:charset]); },
    deleteFile: function(path){ return call('delete_file',[path]); },
    unzipFile: function(path){ return call('unzip_file',[path]); },
    un7zFile: function(path){ return call('un7z_file',[path]); },
    unrarFile: function(path){ return call('unrar_file',[path]); },
    unArchiveFile: function(path){ return call('unarchive_file',[path]); },
    getTxtInFolder: function(path){ return call('get_txt_in_folder',[path]); },
    getZipStringContent: function(path, name){ return call('get_zip_string_content',[path, name]); },
    getZipByteArrayContent: function(path, name){ return call('get_zip_byte_array_content',[path, name]); },
    getRarStringContent: function(path, name){ return call('get_rar_string_content',[path, name]); },
    getRarByteArrayContent: function(path, name){ return call('get_rar_byte_array_content',[path, name]); },
    get7zStringContent: function(path, name){ return call('get_7z_string_content',[path, name]); },
    get7zByteArrayContent: function(path, name){ return call('get_7z_byte_array_content',[path, name]); },
    createSymmetricCrypto: function(transformation, key, iv, algorithm){
      return {
        __trans: String(transformation), __key: key, __iv: iv,
        decrypt: function(data){ return call('sym_decrypt',[this.__trans, this.__key, this.__iv, data]); },
        decryptStr: function(data, charset){ return call('sym_decrypt_str',[this.__trans, this.__key, this.__iv, data, charset==null?null:charset]); },
        encrypt: function(data){ return call('sym_encrypt',[this.__trans, this.__key, this.__iv, data]); },
        encryptStr: function(data, charset){ return call('sym_encrypt_str',[this.__trans, this.__key, this.__iv, data, charset==null?null:charset]); },
        encryptBase64: function(data){ return call('sym_encrypt_base64',[this.__trans, this.__key, this.__iv, data]); },
        encryptHex: function(data){ return call('sym_encrypt_hex',[this.__trans, this.__key, this.__iv, data]); }
      };
    },
    createAsymmetricCrypto: function(){ return call('unsupported','createAsymmetricCrypto'); },
    createSign: function(){ return call('unsupported','createSign'); },
    queryTTF: function(){ return call('unsupported','queryTTF'); },
    queryBase64TTF: function(){ return call('unsupported','queryBase64TTF'); },
    replaceFont: function(){ return call('unsupported','replaceFont'); },
    toURL: function(url, base){ return call('to_url',[url, base==null?null:base]); }
  };
  // 旧版 AES / DES / 3DES API 别名（仅少数源使用，能力范围内尽量映射）
  ['aesDecodeToByteArray','aesDecodeToString','aesDecodeArgsBase64Str','aesBase64DecodeToByteArray','aesBase64DecodeToString',
   'aesEncodeToByteArray','aesEncodeToString','aesEncodeToBase64ByteArray','aesEncodeToBase64String','aesEncodeArgsBase64Str',
   'desDecodeToString','desBase64DecodeToString','desEncodeToString','desEncodeToBase64String',
   'tripleDESDecodeStr','tripleDESDecodeArgsBase64Str','tripleDESEncodeBase64Str','tripleDESEncodeArgsBase64Str'
  ].forEach(function(n){
    java[n] = function(){ const a = Array.prototype.slice.call(arguments); return call('legacy_crypto',[n].concat(a)); };
  });
  globalThis.java = java;
  globalThis.source = {
    bookSourceUrl: __source_url,
    bookSourceName: __source_name,
    getKey: function(){ return __source_url; },
    getVariable: function(k){ return call('var_get',[k]); },
    putVariable: function(k,v){ call('put',[k,v]); return v; },
    setVariable: function(k,v){ call('put',[k,v]); }
  };
  globalThis.cookie = {
    getCookie: function(url){ return call('get_cookie',[url||'']); },
    removeCookie: function(url){ call('cookie_remove',[url||'']); return ''; },
    setCookie: function(url, value){ return ''; }
  };
  globalThis.cache = {
    get: function(k){ return call('cache_get',[k]); },
    put: function(k,v){ call('cache_put',[k,v]); return v; },
    delete: function(k){ call('cache_delete',[k]); },
    getFile: function(path){ return call('cache_get',[String(path)]); },
    putFile: function(path, value, time){ call('cache_put',[String(path), value]); return value; }
  };
  // org.jsoup 最小互操作：Jsoup.parse(html, base).select(css) -> Elements
  function JsoupEl(html, base){ this._html = html; this._base = base || ''; }
  JsoupEl.prototype.attr = function(n){ return call('jsoup_attr', [this._html, String(n), this._base]); };
  JsoupEl.prototype.text = function(){ return call('jsoup_text', [this._html]); };
  JsoupEl.prototype.html = function(){ return this._html; };
  JsoupEl.prototype.outerHtml = function(){ return this._html; };
  JsoupEl.prototype.select = function(css){ return new JsoupEls(call('jsoup_select', [this._html, String(css), this._base]), this._base); };
  function JsoupEls(arrJson, base){
    var arr = [];
    try {
      var raw = JSON.parse(arrJson) || [];
      arr = raw.map(function(h){ return new JsoupEl(h, base || ''); });
    } catch(e){ arr = []; }
    var def = function(k, fn){ try { Object.defineProperty(arr, k, { value: fn, enumerable: false, configurable: true }); } catch(e) { arr[k] = fn; } };
    def('size', function(){ return arr.length; });
    def('get', function(i){ return arr[i]; });
    def('first', function(){ return arr.length ? arr[0] : null; });
    def('text', function(){ return arr.map(function(e){ return e.text(); }).join(' '); });
    def('attr', function(n){ return arr.length ? arr[0].attr(n) : ''; });
    def('select', function(css){
      var all = [];
      for (var i = 0; i < arr.length; i++) {
        var sub = arr[i].select(css);
        for (var j = 0; j < sub.size(); j++) all.push(sub.get(j)._html);
      }
      return new JsoupEls(JSON.stringify(all), base);
    });
    return arr;
  }
  const __ent = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: '\u00a0' };
  function __unescapeEntities(s){
    return String(s == null ? '' : s).replace(/&(#x[0-9a-fA-F]+|#\d+|[a-zA-Z]+);/g, function(m, code){
      if (code.charAt(0) === '#'){
        const n = code.charAt(1).toLowerCase() === 'x' ? parseInt(code.slice(2), 16) : parseInt(code.slice(1), 10);
        if (!isNaN(n)) { try { return String.fromCodePoint(n); } catch(e){ return m; } }
        return m;
      }
      const v = __ent[code.toLowerCase()];
      return v === undefined ? m : v;
    });
  }
  globalThis.org = { jsoup: { Jsoup: { parse: function(html, base){ return new JsoupEl(String(html == null ? '' : html), base == null ? '' : String(base)); } },
    parser: { Parser: { unescapeEntities: function(s, inAttribute){ return __unescapeEntities(s, inAttribute); } } } } };
  J.org = globalThis.org;
  globalThis.Parser = {
    parseHtml: function(html, base){ return globalThis.org.jsoup.Jsoup.parse(html, base); },
    parseJson: function(json){ return typeof json === 'string' ? JSON.parse(json) : json; },
    parseXml: function(xml, base){ return globalThis.org.jsoup.Jsoup.parse(String(xml == null ? '' : xml), base); },
    getString: function(rule, content, isUrl){ return java.getString(rule, content === undefined ? null : content, isUrl === undefined ? null : isUrl); },
    getStringList: function(rule, content){ if (content !== undefined) java.setContent(String(content)); return java.getStringList(rule); },
    getElement: function(rule, content){ if (content !== undefined) java.setContent(String(content)); return java.getElement(rule); },
    getElements: function(rule, content){ if (content !== undefined) java.setContent(String(content)); return java.getElements(rule); }
  };
  globalThis.log = function(m){ return java.log(m); };
  globalThis.toast = function(m){ return java.toast(m); };
  if (Array.isArray(globalThis.result)) {
    globalThis.result = globalThis.result.map(function(h){ return new JsoupEl(String(h), typeof baseUrl !== 'undefined' ? String(baseUrl) : ''); });
  }
  globalThis.__unwrap = function(v){
    if (v && typeof v === 'object' && typeof v._html === 'string') return v._html;
    if (Array.isArray(v)) return v.map(__unwrap);
    if (v && typeof v === 'object') { var o = {}; for (var k in v) { if (k !== '_html' && k !== '_base') o[k] = __unwrap(v[k]); } return o; }
    return v;
  };
})();
"#;
