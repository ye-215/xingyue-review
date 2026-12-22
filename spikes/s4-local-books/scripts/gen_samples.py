#!/usr/bin/env python3
"""确定性生成 S4 本地书样本集（TXT 20 / EPUB 10 + 3 安全样本）。
用法: python3 gen_samples.py [--root <repo>] [--skip-large]
大文件 txt-20-large-100mb.txt 约 100MB，默认生成但不纳入 git（见 .gitignore）。
"""
import argparse, hashlib, json, os, zipfile

def sha256_text(s: str) -> str:
    return hashlib.sha256(s.encode('utf-8')).hexdigest()

def heading(n: int, style: str = "zh") -> str:
    cn = "一二三四五六七八九十"
    if style == "zh":
        return f"第{cn[(n-1)%10]}章 第{n}夜"
    if style == "num":
        return f"第{n}章 第{n}夜"
    return f"Chapter {n}"

def build_body(seed: str, n: int, trad: bool = False) -> list[str]:
    texts = [
        "山雨欲来风满楼，青石巷口的灯笼在暮色里轻轻摇晃。",
        "他推开斑驳的木门，屋里只剩一盏将熄未熄的油灯。",
        "远处传来更鼓声，一声一声，像是在催促远行的人。",
        "桌上摊着一封旧信，墨迹已经淡了，却仍能辨出落款。",
        "风从窗缝钻进来，吹动纸页，也吹动了人心里的旧事。",
        "她抬头望向北方，那里有未化的雪和尚未抵达的春天。",
    ]
    trad_texts = [
        "山雨欲來風滿樓，青石巷口的燈籠在暮色裡輕輕搖晃。",
        "他推開斑駁的木門，屋裡只剩一盞將熄未熄的油燈。",
        "遠處傳來更鼓聲，一聲一聲，像是在催促遠行的人。",
        "桌上攤著一封舊信，墨跡已經淡了，卻仍能辨出落款。",
        "風從窗縫鑽進來，吹動紙頁，也吹動了人心裡的舊事。",
        "她抬頭望向北方，那裡有未化的雪和尚未抵達的春天。",
    ]
    ts = trad_texts if trad else texts
    return [f"{seed} 第{n}段。{ts[(n+i)%len(ts)]}" for i in range(1, 8)]

def build_book(title: str, nchap: int, style: str = "zh", trad: bool = False) -> tuple[list[str], list[str]]:
    preface = "自序：這是一份用於 Phase 0 S4 驗證的自製樣本。" if trad else "自序：这是一份用于 Phase 0 S4 验证的自制样本。"
    lines = [f"《{title}》", "", preface, ""]
    titles = []
    for c in range(1, nchap + 1):
        h = heading(c, style) if style != "special" else f"第{c}章 旧梦之{c}"
        titles.append(h)
        lines.append(h)
        lines.append("")
        for p in build_body(f"{title}·{c}", 0, trad=trad):
            lines.append(p)
        lines.append("")
    return lines, titles

def write_txt(samples_dir, manifest, sid, filename, text, encoding, titles, *, custom_rule=None, crlf=False, leading_spaces=False, large=False, extra=None):
    raw_text = text
    if leading_spaces:
        raw_text = "\n".join(("  " + ln if (ln in titles) else ln) for ln in raw_text.split("\n"))
    plain = raw_text.replace("\r\n", "\n").replace("\r", "\n")
    if encoding == "UTF-8":
        data = plain.encode('utf-8')
        if crlf: data = plain.replace("\n", "\r\n").encode('utf-8')
    elif encoding == "UTF-8-BOM":
        data = b'\xef\xbb\xbf' + (plain.replace("\n", "\r\n") if crlf else plain).encode('utf-8')
        encoding = "UTF-8"
    elif encoding == "UTF-16LE-BOM":
        data = b'\xff\xfe' + plain.encode('utf-16-le'); encoding = "UTF-16LE"
    elif encoding == "UTF-16BE-BOM":
        data = b'\xfe\xff' + plain.encode('utf-16-be'); encoding = "UTF-16BE"
    elif encoding == "GB18030":
        data = plain.encode('gb18030'); encoding = "GB18030"
    elif encoding == "Big5":
        data = plain.encode('big5'); encoding = "Big5"
    else:
        raise ValueError(encoding)
    path = os.path.join(samples_dir, os.path.basename(filename))
    with open(path, 'wb') as f:
        f.write(data)
    rec = {"id": sid, "file": filename, "encoding": encoding, "plain_sha256": sha256_text(plain),
           "chapters": titles, "chapter_count": len(titles), "large": large}
    if custom_rule: rec["custom_rule"] = custom_rule
    if extra: rec.update(extra)
    manifest.append(rec)

def make_txt(root):
    base = os.path.join(root, 'assets/testdata')
    d = os.path.join(base, 'txt')
    m = []
    t1, c1 = build_book("山海遗梦", 5)
    write_txt(d, m, "txt-01", "txt/txt-01-utf8-cn.txt", "\n".join(t1), "UTF-8", c1)
    t2, c2 = build_book("北境行记", 6, style="num")
    write_txt(d, m, "txt-02", "txt/txt-02-utf8-bom-crlf.txt", "\n".join(t2), "UTF-8-BOM", c2, crlf=True)
    t3, c3 = build_book("旧城灯火", 4)
    write_txt(d, m, "txt-03", "txt/txt-03-utf16le-bom.txt", "\n".join(t3), "UTF-16LE-BOM", c3)
    t4 = ["《长夜书》", "", "序章", "", "风雪覆盖了整座城。", "", "第一章 灯下客", "", "有人在灯下等信。", "", "第二章 远行人", "", "天亮时他出了城门。", ""]
    write_txt(d, m, "txt-04", "txt/txt-04-utf16be-bom.txt", "\n".join(t4), "UTF-16BE-BOM", ["序章", "第一章 灯下客", "第二章 远行人"])
    t5, c5 = build_book("江南旧事", 5)
    write_txt(d, m, "txt-05", "txt/txt-05-gb18030-bomless.txt", "\n".join(t5), "GB18030", c5)
    t6, c6 = build_book("河山故人", 4)
    write_txt(d, m, "txt-06", "txt/txt-06-gb18030-alt.txt", "\n".join(t6), "GB18030", c6)
    # Big5 traditional
    t7, c7 = build_book("風雪長安", 4, trad=True)
    c7 = ["第一章 第1夜", "第二章 第2夜", "第三章 第3夜", "第四章 第4夜"]
    write_txt(d, m, "txt-07", "txt/txt-07-big5-tw.txt", "\n".join(t7), "Big5", c7)
    t8, c8 = build_book("海邊小店", 3, trad=True)
    c8 = ["第一章 第1夜", "第二章 第2夜", "第三章 第3夜"]
    write_txt(d, m, "txt-08", "txt/txt-08-big5-alt.txt", "\n".join(t8), "Big5", c8)
    t9 = ["《无题短篇》", "", "这是一个没有任何章节标记的短篇。", "只有一段一段的文字。", "供解析器验证默认单章行为。"]
    write_txt(d, m, "txt-09", "txt/txt-09-utf8-nochapter.txt", "\n".join(t9), "UTF-8", [])
    t10, _ = build_book("河岸无声", 0)
    t10 += ["正文没有任何章节标记，只有连续叙述。", "第二段。", "第三段。"]
    write_txt(d, m, "txt-10", "txt/txt-10-gb18030-nochapter.txt", "\n".join(t10), "GB18030", [])
    t11 = ["The Old Lantern", "", "Chapter 1 The Arrival", "", "A quiet road led to town.", "", "Chapter 2 The Letter", "", "She read the letter twice.", "", "Chapter 3 The Departure", "", "Morning came with rain.", ""]
    write_txt(d, m, "txt-11", "txt/txt-11-utf8-english.txt", "\n".join(t11), "UTF-8", ["Chapter 1 The Arrival", "Chapter 2 The Letter", "Chapter 3 The Departure"])
    t12, c12 = build_book("空格与空行", 4, style="num")
    write_txt(d, m, "txt-12", "txt/txt-12-utf8-indented.txt", "\n".join(t12), "UTF-8", c12, leading_spaces=True)
    t13 = ["《幕间》", "", "【第一幕】启程", "", "锣声响起。", "", "【第二幕】相逢", "", "他在桥边停下。", "", "【第三幕】别离", "", "船渐渐远了。", ""]
    write_txt(d, m, "txt-13", "txt/txt-13-utf8-custom-rule.txt", "\n".join(t13), "UTF-8", ["【第一幕】启程", "【第二幕】相逢", "【第三幕】别离"], custom_rule=r"^\s*【第[一二三四五六七八九十0-9]+幕】.*$")
    t14 = ["《杂章》", "", "第1章 起", "", "正文一。", "", "第二章 承", "", "正文二。", "", "第三回 转", "", "正文三。", "", "第４章 合", "", "正文四。", ""]
    write_txt(d, m, "txt-14", "txt/txt-14-utf8-mixed-headings.txt", "\n".join(t14), "UTF-8", ["第1章 起", "第二章 承", "第三回 转", "第４章 合"])
    t15 = ["《旧梦》", "", "楔子", "", "很久以前。", "", "第一章 初见", "", "她站在桥头。", "", "尾声", "", "很多年以后。", ""]
    write_txt(d, m, "txt-15", "txt/txt-15-utf8-special-headings.txt", "\n".join(t15), "UTF-8", ["楔子", "第一章 初见", "尾声"])
    t16, c16 = build_book("蜀道难", 5, style="zh")
    write_txt(d, m, "txt-16", "txt/txt-16-gb18030-long.txt", "\n".join(t16 + t16), "GB18030", c16 + c16)
    t17, c17 = build_book("古港潮聲", 4, trad=True)
    c17 = ["第一章 第1夜", "第二章 第2夜", "第三章 第3夜", "第四章 第4夜"]
    write_txt(d, m, "txt-17", "txt/txt-17-big5-long.txt", "\n".join(t17), "Big5", c17)
    t18 = ["第一章 唯一一章", "", "很短的一本书。", ""]
    write_txt(d, m, "txt-18", "txt/txt-18-utf8-single-chapter.txt", "\n".join(t18), "UTF-8", ["第一章 唯一一章"])
    t19, c19 = build_book("空行测试", 3, style="num")
    t19 = [x for ln in t19 for x in ([ln, "", ""] if ln.strip() else [ln])]
    write_txt(d, m, "txt-19", "txt/txt-19-utf8-blank-lines.txt", "\n".join(t19), "UTF-8", c19)
    # 100MB generated large file
    big_path = os.path.join(d, "txt-20-large-100mb.txt")
    if not (os.path.exists(big_path) and os.path.getsize(big_path) >= 100 * 1024 * 1024):
        chunk_lines = []
        headers = []
        for i in range(1, 1201):
            h = f"第{i}章 长卷之{i}"
            headers.append(h)
            chunk_lines.append(h)
            body = build_body(f"长卷{i}", 0)
            for _ in range(90):
                chunk_lines.extend(body)
            chunk_lines.append("")
        text = "\n".join(chunk_lines).encode('utf-8')
        pad_line = ("补白文字，用于把样本填充到约 100MB。" * 4 + "\n").encode('utf-8')
        with open(big_path, 'wb') as f:
            f.write(text)
            written = len(text)
            target = 100 * 1024 * 1024
            while written < target:
                f.write(pad_line); written += len(pad_line)
    # compute plain sha and chapters for large lazily from known structure
    with open(big_path, 'rb') as f:
        digest = hashlib.sha256()
        for chunk in iter(lambda: f.read(1 << 20), b''):
            digest.update(chunk)
    m.append({"id": "txt-20", "file": "txt/txt-20-large-100mb.txt", "encoding": "UTF-8",
              "plain_sha256": digest.hexdigest(), "chapters": ["第1章 长卷之1", "第1200章 长卷之1200"],
              "chapter_count": 1200, "large": True, "size_bytes": os.path.getsize(big_path)})
    return m

# ---------------- EPUB ----------------
def xhtml_doc(title, paragraphs, *, extra_head="", body_attrs=""):
    ps = "\n".join(f"<p>{p}</p>" for p in paragraphs)
    return f'''<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xml:lang="zh-CN">
<head><title>{title}</title>{extra_head}</head>
<body{body_attrs}>
<h1>{title}</h1>
{ps}
</body></html>'''

def make_epub(path, *, version=2, title="未命名", author="佚名", lang="zh-CN",
              chapters=None, nav_mode="ncx", nested=False, cover=None, css_files=None,
              container_target="OEBPS/content.opf", broken_opf=False, spine_order=None,
              extra_zip_entries=None, **extra):
    """chapters: list of (id, label, filename, paragraphs[, full_html])"""
    chapters = chapters or []
    folders = sorted({os.path.dirname(c[2]) for c in chapters if os.path.dirname(c[2])})
    css_files = css_files or []
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr('mimetype', 'application/epub+zip', compress_type=zipfile.ZIP_STORED)
        z.writestr('META-INF/container.xml', f'''<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="{container_target}" media-type="application/oebps-package+xml"/></rootfiles>
</container>''')
        if broken_opf:
            z.writestr('OEBPS/readme.txt', 'this package intentionally lacks its OPF')
            return
        manifest_items = []
        spine_items = []
        for i, ch in enumerate(chapters):
            cid, label, fname = ch[0], ch[1], ch[2]
            paras = ch[3]
            full_html = ch[4] if len(ch) > 4 else None
            if full_html is None:
                html = xhtml_doc(label, paras)
            else:
                html = full_html
            z.writestr('OEBPS/' + fname, html)
            manifest_items.append(f'<item id="{cid}" href="{fname}" media-type="application/xhtml+xml"/>')
        if css_files:
            for i, css in enumerate(css_files):
                cf = f"Styles/style{i+1}.css"
                z.writestr('OEBPS/' + cf, css)
                manifest_items.append(f'<item id="css{i+1}" href="{cf}" media-type="text/css"/>')
        spine_order = spine_order or [c[0] for c in chapters]
        for cid in spine_order:
            spine_items.append(f'<itemref idref="{cid}"/>')
        # NCX
        ncx_xml = ''
        if nav_mode in ("ncx", "both"):
            ncx = ['<?xml version="1.0" encoding="utf-8"?>',
                   '<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">',
                   f'<head><meta name="dtb:uid" content="urn:uuid:{hashlib.md5(title.encode()).hexdigest()}"/></head>',
                   f'<docTitle><text>{title}</text></docTitle>', '<navMap>']
            def point(idx, ch, indent=3):
                cid, label, fname = ch[0], ch[1], ch[2]
                return (f'<navPoint id="np{idx}" playOrder="{idx}"><navLabel><text>{label}</text></navLabel>'
                        f'<content src="{fname}"/></navPoint>')
            if nested and len(chapters) >= 4:
                ncx.append('<navPoint id="np1" playOrder="1"><navLabel><text>上卷</text></navLabel>'
                           f'<content src="{chapters[0][2]}"/>')
                for j, ch in enumerate(chapters[:2], start=2):
                    ncx.append(point(j, ch))
                ncx.append('</navPoint>')
                ncx.append('<navPoint id="np3" playOrder="3"><navLabel><text>下卷</text></navLabel>'
                           f'<content src="{chapters[2][2]}"/>')
                for j, ch in enumerate(chapters[2:4], start=4):
                    ncx.append(point(j, ch))
                ncx.append('</navPoint>')
            else:
                for i, ch in enumerate(chapters, 1):
                    ncx.append(point(i, ch))
            ncx.append('</navMap></ncx>')
            ncx_xml = "\n".join(ncx)
            z.writestr('OEBPS/toc.ncx', ncx_xml)
            manifest_items.append('<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>')
        # Nav
        if nav_mode in ("nav", "both"):
            links = "\n".join(f'<li><a href="{ch[2]}">{ch[1]}</a></li>' for ch in chapters)
            nav = f'''<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>目录</title></head><body>
<nav epub:type="toc" id="toc"><h1>目录</h1><ol>{links}</ol></nav>
</body></html>'''
            z.writestr('OEBPS/nav.xhtml', nav)
            manifest_items.append('<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>')
        # cover
        if cover:
            cfname, cdata = cover
            z.writestr('OEBPS/' + cfname, cdata)
            ext = os.path.splitext(cfname)[1].lstrip('.').lower() or 'jpeg'
            mt = 'image/png' if ext == 'png' else 'image/jpeg'
            manifest_items.append(f'<item id="cover-image" href="{cfname}" media-type="{mt}" properties="cover-image"/>')
        # OPF
        meta_extra = ''
        if cover:
            meta_extra += '<meta name="cover" content="cover-image"/>'
        opf = f'''<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="{3.0 if version == 3 else 2.0}" unique-identifier="bookid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="bookid">urn:uuid:{hashlib.md5(title.encode()).hexdigest()}</dc:identifier>
    <dc:title>{title}</dc:title>
    <dc:creator>{author}</dc:creator>
    <dc:language>{lang}</dc:language>
    {meta_extra}
  </metadata>
  <manifest>
    {''.join(manifest_items)}
  </manifest>
  <spine {'toc="ncx"' if nav_mode in ('ncx','both') else ''}>
    {''.join(spine_items)}
  </spine>
</package>'''
        z.writestr('OEBPS/content.opf', opf)
        # extra entries placed last
        for name, data in (extra_zip_entries or []):
            z.writestr(name, data)

def chs(prefix, n, labels=None):
    out = []
    for i in range(1, n + 1):
        out.append((f"c{i}", (labels[i-1] if labels else f"第{i}章 {prefix}{i}"), f"Text/ch{i}.xhtml",
                    [f"这是第{i}章的正文。窗外天色渐暗，桌上的茶已经凉了。", f"第{i}章第二段，用来验证抽取文本顺序与段落。" ]))
    return out

def make_epub_samples(root):
    base = os.path.join(root, 'assets/testdata')
    d = os.path.join(base, 'epub'); sd = os.path.join(base, 'epub-security')
    m = []
    def add(sid, fname, **kw):
        path = os.path.join(d, fname)
        make_epub(path, **kw)
        rec = {"id": sid, "file": "epub/" + fname, "valid": True,
               "title": kw.get('title'), "author": kw.get('author'),
               "toc": [c[1] for c in kw.get('chapters', [])], "spine_hrefs": [c[2] for c in kw.get('chapters', [])],
               "cover": kw.get('cover', (None,))[0],
               "text_must_contain": kw.get('text_must_contain') or [c[3][0] for c in kw.get('chapters', [])[:2] if c[3]]}
        if kw.get('nested'):
            rec['toc'] = ['上卷', kw['chapters'][0][1], kw['chapters'][1][1], '下卷', kw['chapters'][2][1], kw['chapters'][3][1]]
        if kw.get('spine_order'):
            mapping = {c[0]: c[2] for c in kw['chapters']}
            rec['spine_hrefs'] = [mapping[x] for x in kw['spine_order']]
        m.append(rec)

    add('epub-01', 'epub-01-epub2-ncx.epub', version=2, title='星野旧事', author='林川',
        chapters=chs('远行', 4, ['第一章 星野', '第二章 旧事', '第三章 来客', '第四章 归途']), nav_mode='ncx')
    add('epub-02', 'epub-02-epub3-nav.epub', version=3, title='长夜将明', author='沈青',
        chapters=chs('长夜', 3, ['第一章 起风', '第二章 渡口', '第三章 天明']), nav_mode='nav')
    add('epub-03', 'epub-03-epub3-dual.epub', version=3, title='双目录之书', author='顾北',
        chapters=chs('双', 5), nav_mode='both')
    add('epub-04', 'epub-04-plain-ascii.epub', version=2, title='The Quiet Road', author='A. Writer', lang='en',
        chapters=[('c1','Chapter 1 Morning','Text/ch1.xhtml',['The road was quiet in the morning.','Birds crossed the pale sky.']),
                  ('c2','Chapter 2 Evening','Text/ch2.xhtml',['Evening came with a soft rain.','The lantern glowed by the door.']),
                  ('c3','Chapter 3 Night','Text/ch3.xhtml',['Night folded over the town.','All was still.'])], nav_mode='ncx')
    cover_png = b'\x89PNG\r\n\x1a\n' + b'\x00' * 64
    add('epub-05', 'epub-05-illustrated-cover.epub', version=3, title='有封面的书', author='苏禾',
        chapters=chs('图文', 2), nav_mode='nav', cover=('images/cover.png', cover_png))
    # entities and css
    ent_ch = []
    for i in range(1, 5):
        html = xhtml_doc(f"第{i}章 实体", [f"第一段含实体 &amp; 与 &#x4E2D; 和&nbsp;空格。", f"第二段 <span>行内标签</span> 与<br/>换行。"])
        ent_ch.append((f"c{i}", f"第{i}章 实体", f"Text/ch{i}.xhtml", [], html))
    add('epub-06', 'epub-06-entities-css.epub', version=3, title='实体与样式', author='周南',
        chapters=ent_ch, nav_mode='both', css_files=['body { font-family: serif; } p { line-height: 1.8; }', 'h1 { color: #333; }'], text_must_contain=['第一段含实体 & 与 中', '第二段'])
    add('epub-07', 'epub-07-single-chapter.epub', version=3, title='单章小书', author='白露',
        chapters=chs('单', 1), nav_mode='nav')
    # nested
    n_ch = chs('卷', 4, ['第一章 上卷一', '第二章 上卷二', '第三章 下卷一', '第四章 下卷二'])
    add('epub-08', 'epub-08-nested-ncx.epub', version=2, title='上下卷', author='陈舟', chapters=n_ch, nav_mode='ncx', nested=True)
    # css variety + non-alphabetical spine order
    v_ch = chs('样式', 4, ['第一章 甲', '第二章 乙', '第三章 丙', '第四章 丁'])
    add('epub-09', 'epub-09-spine-order-css.epub', version=3, title='样式与顺序', author='叶迟',
        chapters=v_ch, nav_mode='both', spine_order=['c3', 'c1', 'c4', 'c2'],
        css_files=['div.box { margin: 0; }', '.title { font-weight: bold; }', 'p { text-indent: 2em; }'])
    # invalid: missing OPF
    path = os.path.join(d, 'epub-10-invalid-missing-opf.epub')
    make_epub(path, broken_opf=True)
    m.append({"id": "epub-10", "file": "epub/epub-10-invalid-missing-opf.epub", "valid": False, "expect_error": "OPF_NOT_FOUND"})

    sec = []
    # zip bomb: 600MB zeros
    p1 = os.path.join(sd, 'security-01-zip-bomb.epub')
    with zipfile.ZipFile(p1, 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr('mimetype', 'application/epub+zip', compress_type=zipfile.ZIP_STORED)
        z.writestr('META-INF/container.xml', '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
        z.writestr('OEBPS/content.opf', '<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0"><metadata/><manifest/><spine/></package>')
        z.writestr('OEBPS/bomb.bin', b'\x00' * (600 * 1024 * 1024))
    sec.append({"id": "security-01", "file": "epub-security/security-01-zip-bomb.epub", "expect_error": "ZIP_BOMB_LIMIT"})
    # path traversal
    p2 = os.path.join(sd, 'security-02-path-traversal.epub')
    with zipfile.ZipFile(p2, 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr('mimetype', 'application/epub+zip', compress_type=zipfile.ZIP_STORED)
        z.writestr('META-INF/container.xml', '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
        z.writestr('OEBPS/content.opf', '<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0"><metadata/><manifest/><spine/></package>')
        z.writestr('../evil.txt', 'path traversal payload')
    sec.append({"id": "security-02", "file": "epub-security/security-02-path-traversal.epub", "expect_error": "ZIP_PATH_TRAVERSAL"})
    # xxe entity
    p3 = os.path.join(sd, 'security-03-xxe.epub')
    xxe_html = '''<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html [<!ENTITY xxe SYSTEM "file:///etc/passwd">]>
<html xmlns="http://www.w3.org/1999/xhtml"><head><title>x</title></head><body><p>&xxe;</p></body></html>'''
    with zipfile.ZipFile(p3, 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr('mimetype', 'application/epub+zip', compress_type=zipfile.ZIP_STORED)
        z.writestr('META-INF/container.xml', '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
        z.writestr('OEBPS/content.opf', '''<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>xxe</dc:title></metadata><manifest><item id="c1" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>''')
        z.writestr('OEBPS/Text/ch1.xhtml', xxe_html)
    sec.append({"id": "security-03", "file": "epub-security/security-03-xxe.epub", "expect_error": "DTD_ENTITY_FORBIDDEN"})
    return m, sec

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--root', default=os.path.abspath(os.path.join(os.path.dirname(__file__), '../../..')))
    ap.add_argument('--skip-large', action='store_true')
    a = ap.parse_args()
    root = a.root
    base = os.path.join(root, 'assets/testdata')
    manifest = {"txt": make_txt(root), "epub": [], "epub_security": []}
    ep, sec = make_epub_samples(root)
    manifest["epub"] = ep; manifest["epub_security"] = sec
    if a.skip_large:
        manifest["txt"] = [x for x in manifest["txt"] if not x.get("large")]
        manifest["txt_skipped_large"] = True
    with open(os.path.join(base, 'manifest.json'), 'w', encoding='utf-8') as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
    print(f"txt={len(manifest['txt'])} epub={len(ep)} security={len(sec)} manifest=assets/testdata/manifest.json")

if __name__ == '__main__':
    main()
