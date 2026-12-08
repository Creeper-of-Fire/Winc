#!/usr/bin/env python3
"""重新生成 release/windows/icons 下的文件类型图标。

图标由三层 SVG 叠成：文档底板、中间的类型符号、右下角 winc 自己的角标。底板和十个
类型的符号是从 VS Code 的文件类型图标复刻的（SVG 在 src/ 下），其余类型的符号来自
Material Icon Theme 或 winc 自己。合成后交给 Edge 渲染，再打包成含九个尺寸的 ICO。

依赖：Python 3、Pillow、Microsoft Edge。
用法：python scripts/build-file-icons.py [额外的输出目录]
"""

import io
import os
import re
import shutil
import subprocess
import sys
import tempfile

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "release", "windows", "icons", "src")
OUT = os.path.join(ROOT, "release", "windows", "icons")
BADGE = os.path.join(ROOT, "crates", "winc-app", "assets", "icon.svg")

SIZES = [16, 20, 24, 32, 48, 64, 96, 128, 256]

# 符号的坐标系和图标像素一一对应，直接叠到底板上
DIRECT = ["c", "config", "file", "go", "javascript", "json", "markdown",
          "script", "style", "typescript"]

# 符号是一份独立的 SVG，按内容包围盒缩放后定位
SCALED = {
    "code": "glyph-code.svg",
    "markup": "glyph-markup.svg",
    "project": "glyph-folder-project.svg",
    "python": "glyph-python.svg",
    "rust": "glyph-rust.svg",
    "table": "glyph-table.svg",
    "text": "glyph-text.svg",
}

GLYPH_WIDTH = 0.80            # 符号最长边占文档宽度的比例
BADGE_SIZE = 0.266            # 角标边长占文档宽度的比例
BADGE_CENTER = (0.80, 0.853)  # 角标中心在文档内的相对位置
BADGE_MIN = 64                # 小于这个尺寸不画角标，与 VS Code 一致


def find_edge():
    """返回 Edge 可执行文件的路径，找不到时退出。"""
    for base in (os.environ.get("ProgramFiles", ""),
                 os.environ.get("ProgramFiles(x86)", "")):
        path = os.path.join(base, "Microsoft", "Edge", "Application", "msedge.exe")
        if os.path.isfile(path):
            return path
    sys.exit("找不到 Microsoft Edge，无法渲染 SVG")


def shoot(edge, work, html, png, width, height):
    """把一段 HTML 交给 Edge 无头模式渲染成透明底 PNG。"""
    page = os.path.join(work, "page.html")
    with open(page, "w", encoding="utf-8") as f:
        f.write(html)
    subprocess.run([edge, "--headless", "--disable-gpu", "--hide-scrollbars",
                    "--user-data-dir=" + os.path.join(work, "edge-profile"),
                    "--force-device-scale-factor=1",
                    "--window-size=%d,%d" % (width, height),
                    "--default-background-color=00000000",
                    "--screenshot=" + png,
                    "file:///" + page.replace("\\", "/")],
                   capture_output=True)
    return os.path.isfile(png)


def inner(svg):
    """拆出 SVG 的 viewBox 和内部元素（去掉外层 <svg>）。"""
    vb = re.search(r'viewBox="([^"]+)"', svg)
    box = [float(x) for x in vb.group(1).split()] if vb else [0, 0, 32, 32]
    body = re.sub(r"^.*?<svg[^>]*>", "", svg, flags=re.S)
    return box, re.sub(r"</svg>\s*$", "", body, flags=re.S)


def prefix_ids(svg, tag):
    """给 id 和 url(#...) 加前缀，避免同一页里多份 SVG 互相引用错。"""
    svg = re.sub(r'id="([^"]+)"', lambda m: 'id="%s-%s"' % (tag, m.group(1)), svg)
    return re.sub(r"url\(#([^)]+)\)", lambda m: "url(#%s-%s)" % (tag, m.group(1)), svg)


def body_box(svg):
    """底板里纸张主体的包围盒（不含边框）。"""
    m = re.search(r'id="[^"]*-body"\s+d="([^"]+)"', svg)
    if not m:
        sys.exit("底板 SVG 里找不到纸张主体")
    nums = [float(x) for x in re.findall(r"-?\d+(?:\.\d+)?", m.group(1))]
    xs, ys = nums[0::2], nums[1::2]
    return (min(xs), min(ys), max(xs), max(ys))


def content_box(edge, work, svg_path):
    """渲染符号，量出实际内容的包围盒（换算回该 SVG 的 viewBox 坐标）。

    符号在 viewBox 里往往只占一部分，按 viewBox 缩放会让可见大小忽大忽小，
    所以缩放和定位都以内容为准。
    """
    with open(svg_path, encoding="utf-8") as f:
        svg = f.read()
    box, _ = inner(svg)
    vx, vy, vw, vh = box
    png = os.path.join(work, "probe.png")
    html = ('<!doctype html><html><head><meta charset="utf-8"><style>'
            "html,body{margin:0;padding:0;background:transparent;overflow:hidden}"
            "svg{width:256px;height:256px;display:block}"
            "</style></head><body>" + svg + "</body></html>")
    if not shoot(edge, work, html, png, 256, 256):
        return (vx, vy, vw, vh)
    bb = Image.open(png).convert("RGBA").getbbox()
    if not bb:
        return (vx, vy, vw, vh)
    sx, sy = vw / 256.0, vh / 256.0
    return (vx + bb[0] * sx, vy + bb[1] * sy,
            (bb[2] - bb[0]) * sx, (bb[3] - bb[1]) * sy)


def compose(name, size, plate, plate_box, content, badge):
    """返回某个类型某个尺寸的完整 SVG 文本。"""
    tag = "%s-%d" % (name, size)
    _, plate_inner = inner(prefix_ids(plate, tag))
    parts = [plate_inner]
    x0, y0, x1, y1 = plate_box
    doc_w, doc_h = x1 - x0, y1 - y0

    if name in DIRECT:
        path = os.path.join(SRC, "glyph", "glyph-%s-%d.svg" % (name, size))
        with open(path, encoding="utf-8") as f:
            _, body = inner(prefix_ids(f.read(), tag + "-g"))
        parts.append(body)
    else:
        with open(os.path.join(SRC, "glyph", SCALED[name]), encoding="utf-8") as f:
            _, body = inner(f.read())
        cx, cy, cw, ch = content[name]
        side = doc_w * GLYPH_WIDTH
        target_w = side * cw / max(cw, ch)
        target_h = side * ch / max(cw, ch)
        parts.append('<svg x="%.4f" y="%.4f" width="%.4f" height="%.4f" '
                     'viewBox="%.4f %.4f %.4f %.4f">%s</svg>'
                     % (x0 + (doc_w - target_w) / 2, y0 + (doc_h - target_h) / 2,
                        target_w, target_h, cx, cy, cw, ch, body))

    if size >= BADGE_MIN:
        bbox, bbody = inner(badge)
        side = doc_w * BADGE_SIZE
        parts.append('<svg x="%.4f" y="%.4f" width="%.4f" height="%.4f" '
                     'viewBox="%s">%s</svg>'
                     % (x0 + doc_w * BADGE_CENTER[0] - side / 2,
                        y0 + doc_h * BADGE_CENTER[1] - side / 2, side, side,
                        " ".join(str(v) for v in bbox), bbody))

    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %d %d" '
            'width="%d" height="%d">%s</svg>'
            % (size, size, size, size, "".join(parts)))


def render_all(edge, work, jobs):
    """一次渲染全部 SVG，按顺序切出各尺寸的位图。"""
    pad, gap, cols = 4, 8, 16
    cell = 256 + pad * 2
    rows = (len(jobs) + cols - 1) // cols
    html = ['<!doctype html><html><head><meta charset="utf-8"><style>',
            "html,body{margin:0;padding:0;background:transparent;overflow:hidden}",
            ".grid{display:grid;grid-template-columns:repeat(%d,%dpx);gap:%dpx}"
            % (cols, cell, gap),
            ".cell{width:%dpx;height:%dpx}" % (cell, cell),
            ".cell svg{width:256px;height:256px;display:block;margin:%dpx}" % pad,
            '</style></head><body><div class="grid">']
    for _, _, svg in jobs:
        html.append('<div class="cell">%s</div>' % svg)
    html.append("</div></body></html>")
    png = os.path.join(work, "sheet.png")
    shoot(edge, work, "".join(html), png,
          cols * cell + (cols - 1) * gap + 20, rows * (cell + gap) + 20)
    sheet = Image.open(png).convert("RGBA")
    out = {}
    for i, (name, size, _) in enumerate(jobs):
        left = (i % cols) * (cell + gap) + pad
        top = (i // cols) * (cell + gap) + pad
        tile = sheet.crop((left, top, left + 256, top + 256))
        out[(name, size)] = tile if size == 256 else tile.resize((size, size), Image.LANCZOS)
    return out


def build_ico(images):
    """按 ICO 目录格式打包：6 字节文件头，之后每项 16 字节，图像数据依次存放。"""
    ico = bytearray([0, 0, 1, 0])
    ico += len(images).to_bytes(2, "little")
    offset = 6 + 16 * len(images)
    body = bytearray()
    for size, data in images:
        # ICO 的宽高字段各 1 字节，用 0 表示 256 像素。
        dim = 0 if size == 256 else size
        ico += bytes([dim, dim, 0, 0])
        ico += (1).to_bytes(2, "little")
        ico += (32).to_bytes(2, "little")
        ico += len(data).to_bytes(4, "little")
        ico += offset.to_bytes(4, "little")
        body += data
        offset += len(data)
    return bytes(ico + body)


def png_bytes(im):
    buf = io.BytesIO()
    im.save(buf, format="PNG")
    return buf.getvalue()


def main():
    edge = find_edge()
    work = tempfile.mkdtemp(prefix="winc-file-icons-")
    try:
        names = sorted(set(DIRECT) | set(SCALED))
        plates, boxes = {}, {}
        for size in SIZES:
            with open(os.path.join(SRC, "plate", "plate-%d.svg" % size),
                      encoding="utf-8") as f:
                plates[size] = f.read()
            boxes[size] = body_box(plates[size])
        content = {n: content_box(edge, work, os.path.join(SRC, "glyph", p))
                   for n, p in SCALED.items()}
        with open(BADGE, encoding="utf-8") as f:
            badge = f.read()

        jobs = [(n, s, compose(n, s, plates[s], boxes[s], content, badge))
                for n in names for s in SIZES]
        rendered = render_all(edge, work, jobs)

        targets = [OUT] + [os.path.abspath(p) for p in sys.argv[1:]]
        for name in names:
            images = [(s, png_bytes(rendered[(name, s)])) for s in SIZES]
            data = build_ico(images)
            for target in targets:
                os.makedirs(target, exist_ok=True)
                with open(os.path.join(target, name + ".ico"), "wb") as f:
                    f.write(data)
            print("%-11s %d 个尺寸 %7d B" % (name, len(images), len(data)))
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
