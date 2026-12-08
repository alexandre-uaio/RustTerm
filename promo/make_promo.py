"""Makes the RustTerm pictures and videos for Instagram and TikTok.

Input: frames and pictures recorded from the real app (see promo/LEIA-ME.md).
Output: app/divulgacao/
    instagram-post-1..6.png   carousel posts, 1080x1350
    story-1..2.png            Stories / TikTok covers, 1080x1920
    reels-tiktok.mp4          vertical video, 1080x1920, about 30 s
    instagram-feed.mp4        feed video, 1080x1350, about 20 s
    legendas.txt              suggested captions and hashtags

    python promo/make_promo.py            everything
    python promo/make_promo.py images     only the pictures
"""
import math
import os
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(HERE)
SHOTS = os.path.join(APP, "shots", "promo")
DOCS = os.path.join(APP, "docs", "images")
OUT = os.path.join(APP, "divulgacao")
ENCODER = os.path.join(APP, "target", "release", "promo-encode.exe" if os.name == "nt" else "promo-encode")
FONTS = os.path.join(os.environ.get("WINDIR", r"C:\Windows"), "Fonts")
FPS = 30

BG = (13, 16, 23)
ACCENT = (61, 139, 253)
ACCENT2 = (139, 92, 246)
GREEN = (63, 185, 80)
WHITE = (240, 243, 248)
MUTED = (154, 163, 178)

URL = "github.com/alexandre-uaio/RustTerm"
HANDLE = "@alexandre.souza.eng"
SITE = "www.uaio.com.br"


def font(name, size):
    return ImageFont.truetype(os.path.join(FONTS, name), size)


def black(s):
    return font("seguibl.ttf", s)


def bold(s):
    return font("segoeuib.ttf", s)


def semi(s):
    return font("seguisb.ttf", s)


def regular(s):
    return font("segoeui.ttf", s)


def mono(s):
    return font("CascadiaMono.ttf", s) if os.path.exists(os.path.join(FONTS, "CascadiaMono.ttf")) else font("consola.ttf", s)


# ---------------------------------------------------------------- helpers

_cache = {}


def load(path):
    if path not in _cache:
        _cache[path] = Image.open(path).convert("RGB")
    return _cache[path]


def ease(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def ease_out(t):
    t = max(0.0, min(1.0, t))
    return 1 - (1 - t) ** 3


def lerp(a, b, t):
    return a + (b - a) * t


def background(w, h):
    key = ("bg", w, h)
    if key in _cache:
        return _cache[key]
    img = Image.new("RGB", (w, h), BG)
    glow = Image.new("RGB", (w, h), (0, 0, 0))
    d = ImageDraw.Draw(glow)
    d.ellipse((-w * 0.35, -h * 0.18, w * 0.75, h * 0.42), fill=(28, 62, 130))
    d.ellipse((w * 0.4, h * 0.62, w * 1.4, h * 1.25), fill=(62, 38, 120))
    glow = glow.filter(ImageFilter.GaussianBlur(w // 5))
    img = Image.blend(img, glow, 0.55)
    # faint dot grid, like a terminal screen
    d = ImageDraw.Draw(img)
    step = max(28, w // 36)
    for y in range(step // 2, h, step):
        for x in range(step // 2, w, step):
            d.point((x, y), fill=(34, 40, 52))
    _cache[key] = img
    return img


def rounded_mask(size, r):
    key = ("mask", size, r)
    if key not in _cache:
        m = Image.new("L", size, 0)
        ImageDraw.Draw(m).rounded_rectangle((0, 0, size[0] - 1, size[1] - 1), r, fill=255)
        _cache[key] = m
    return _cache[key]


def shadow(size, r, blur=36, alpha=170):
    key = ("shadow", size, r, blur, alpha)
    if key not in _cache:
        pad = blur * 2
        s = Image.new("RGBA", (size[0] + pad * 2, size[1] + pad * 2), (0, 0, 0, 0))
        ImageDraw.Draw(s).rounded_rectangle((pad, pad + blur // 2, pad + size[0], pad + size[1] + blur // 2), r, fill=(0, 0, 0, alpha))
        _cache[key] = (s.filter(ImageFilter.GaussianBlur(blur)), pad)
    return _cache[key]


def paste_card(canvas, img, x, y, radius=22, border=True, glow=False):
    """Pastes a screenshot as a floating window with rounded corners and a shadow."""
    sh, pad = shadow(img.size, radius)
    canvas.paste(sh, (int(x) - pad, int(y) - pad), sh)
    if glow:
        g, gp = shadow(img.size, radius, blur=50, alpha=110)
        tint = Image.new("RGBA", g.size, ACCENT + (0,))
        tint.putalpha(g.getchannel("A"))
        canvas.paste(tint, (int(x) - gp, int(y) - gp - 20), tint)
    canvas.paste(img, (int(x), int(y)), rounded_mask(img.size, radius))
    if border:
        ImageDraw.Draw(canvas).rounded_rectangle((x, y, x + img.size[0] - 1, y + img.size[1] - 1), radius, outline=(58, 66, 82), width=2)


def crop_scaled(src, box, size):
    l, t, r, b = box
    return src.crop((int(l), int(t), int(r), int(b))).resize(size, Image.BICUBIC)


def text_w(d, s, f):
    return d.textlength(s, font=f)


def draw_center(d, cx, y, s, f, fill=WHITE):
    d.text((cx - text_w(d, s, f) / 2, y), s, font=f, fill=fill)


def wrap(d, s, f, maxw):
    words, lines, cur = s.split(), [], ""
    for w_ in words:
        test = (cur + " " + w_).strip()
        if text_w(d, test, f) <= maxw or not cur:
            cur = test
        else:
            lines.append(cur)
            cur = w_
    if cur:
        lines.append(cur)
    return lines


def headline(d, cx, y, s, f, maxw, fill=WHITE, gap=1.12, highlight=None):
    """Centered multi-line text; words in `highlight` get the accent colour."""
    lines = wrap(d, s, f, maxw)
    size = f.size
    for i, line in enumerate(lines):
        x = cx - text_w(d, line, f) / 2
        for k, word in enumerate(line.split(" ")):
            colour = ACCENT if highlight and word.strip(",.!?") in highlight else fill
            d.text((x, y + i * size * gap), word, font=f, fill=colour)
            x += text_w(d, word + " ", f)
    return y + len(lines) * size * gap


def pill(d, cx, y, s, f, fill=ACCENT, fg=WHITE, padx=26, pady=12):
    w = text_w(d, s, f)
    h = f.size + pady * 2
    d.rounded_rectangle((cx - w / 2 - padx, y, cx + w / 2 + padx, y + h), h / 2, fill=fill)
    d.text((cx - w / 2, y + pady - f.size * 0.12), s, font=f, fill=fg)
    return y + h


def logo(size):
    key = ("logo", size)
    if key not in _cache:
        _cache[key] = Image.open(os.path.join(APP, "packaging", "rustterm.png")).convert("RGBA").resize((size, size), Image.LANCZOS)
    return _cache[key]


def brand_row(canvas, cx, y, size=64, text_size=46):
    d = ImageDraw.Draw(canvas)
    f = black(text_size)
    w = size + 18 + text_w(d, "RustTerm", f)
    x = cx - w / 2
    lg = logo(size)
    canvas.paste(lg, (int(x), int(y)), lg)
    d.text((x + size + 18, y + size / 2 - text_size * 0.68), "RustTerm", font=f, fill=WHITE)


def footer(canvas, w, h, y=None):
    d = ImageDraw.Draw(canvas)
    y = h - 92 if y is None else y
    draw_center(d, w / 2, y, f"Grátis · {URL}", semi(30), MUTED)


# ---------------------------------------------------------------- frames of recorded clips

class Clip:
    """Frames recorded by RustTerm's --record mode, looked up by time."""

    def __init__(self, folder):
        self.dir = os.path.join(SHOTS, folder)
        self.stamps = []
        with open(os.path.join(self.dir, "timestamps.txt")) as fh:
            for line in fh:
                n, ms = line.split()
                self.stamps.append((int(ms) / 1000.0, int(n)))
        self.length = self.stamps[-1][0]
        self._last = (None, None)

    def at(self, t):
        t = max(0.0, min(self.length, t))
        lo, hi = 0, len(self.stamps) - 1
        while lo < hi:
            mid = (lo + hi + 1) // 2
            if self.stamps[mid][0] <= t:
                lo = mid
            else:
                hi = mid - 1
        n = self.stamps[lo][1]
        if self._last[0] != n:
            self._last = (n, Image.open(os.path.join(self.dir, f"frame_{n:05d}.png")).convert("RGB"))
        return self._last[1]


# ---------------------------------------------------------------- pictures

def post_cover(w=1080, h=1350):
    c = background(w, h).copy()
    d = ImageDraw.Draw(c)
    lg = logo(150)
    c.paste(lg, (w // 2 - 75, 90), lg)
    draw_center(d, w / 2, 255, "RustTerm", black(104))
    draw_center(d, w / 2, 395, "Terminal, SSH, SFTP e túneis", semi(46), MUTED)
    draw_center(d, w / 2, 452, "em uma só janela", semi(46), MUTED)
    colourful = os.path.join(SHOTS, "clip_term2", "frame_00400.png")
    shot = load(colourful if os.path.exists(colourful) else os.path.join(DOCS, "terminal.png"))
    card = crop_scaled(shot, (0, 0, 1700, 1050), (960, 593))
    paste_card(c, card, 60, 560, glow=True)
    y = 1200
    d = ImageDraw.Draw(c)
    pill(d, w / 2, y, "GRÁTIS PARA WINDOWS", bold(34), fill=GREEN)
    return c


def tunnel_diagram(c, w, y):
    """Seu PC -> servidor SSH -> banco de dados, as boxes and arrows."""
    d = ImageDraw.Draw(c)
    boxes = [("Seu PC", "localhost:5433", ACCENT), ("Servidor SSH", "db.example.com", ACCENT2), ("Banco de dados", "porta 5432", GREEN)]
    bw, bh, gap = 270, 130, 75
    x = (w - (bw * 3 + gap * 2)) / 2
    for i, (title, sub, col) in enumerate(boxes):
        bx = x + i * (bw + gap)
        d.rounded_rectangle((bx, y, bx + bw, y + bh), 22, fill=(24, 29, 39), outline=col, width=3)
        draw_center(d, bx + bw / 2, y + 26, title, bold(31), WHITE)
        draw_center(d, bx + bw / 2, y + 76, sub, mono(24), MUTED)
        if i < 2:
            ax = bx + bw + 12
            ay = y + bh / 2
            d.line((ax, ay, ax + gap - 24, ay), fill=MUTED, width=5)
            d.polygon([(ax + gap - 24, ay - 12), (ax + gap - 8, ay), (ax + gap - 24, ay + 12)], fill=MUTED)
    draw_center(d, w / 2, y + bh + 34, "Acesse serviços internos com segurança, pela conexão SSH.", regular(32), MUTED)
    chips = ["Local", "Remoto", "Proxy SOCKS", "Início automático"]
    f = semi(30)
    widths = [text_w(d, s, f) + 44 for s in chips]
    cx = (w - (sum(widths) + 16 * (len(chips) - 1))) / 2
    cy = y + bh + 110
    for s, cw in zip(chips, widths):
        d.rounded_rectangle((cx, cy, cx + cw, cy + 56), 28, fill=(36, 44, 60))
        d.text((cx + 22, cy + 10), s, font=f, fill=WHITE)
        cx += cw + 16


def post_feature(title, body, shot, box, w=1080, h=1350, highlight=None, tag=None, extra=None):
    c = background(w, h).copy()
    d = ImageDraw.Draw(c)
    brand_row(c, w / 2, 70, 52, 38)
    if tag:
        pill(d, w / 2, 160, tag, bold(26), fill=(36, 44, 60), fg=ACCENT, padx=22, pady=9)
    y = headline(d, w / 2, 228, title, black(76), w - 120, highlight=highlight)
    y = headline(d, w / 2, y + 18, body, regular(36), w - 170, fill=MUTED, gap=1.3)
    src = load(shot)
    l, t, r, b = box
    cw = w - 100
    ch = int(cw * (b - t) / (r - l))
    ch = min(ch, h - int(y) - 150)
    cw2 = int(ch * (r - l) / (b - t))
    card = crop_scaled(src, box, (cw2, ch))
    paste_card(c, card, (w - cw2) / 2, y + 40)
    if extra:
        extra(c, w, y + 40 + ch + 70)
    footer(c, w, h)
    return c


def post_theme(w=1080, h=1350):
    c = background(w, h).copy()
    d = ImageDraw.Draw(c)
    brand_row(c, w / 2, 70, 52, 38)
    y = headline(d, w / 2, 180, "Escuro ou claro. Você escolhe.", black(76), w - 120, highlight={"Escuro", "claro."})
    headline(d, w / 2, y + 18, "Quatro esquemas de cores e tamanho de texto ajustável.", regular(36), w - 170, fill=MUTED, gap=1.3)
    dark = load(os.path.join(SHOTS, "clip_term2", "frame_00400.png")) if os.path.exists(os.path.join(SHOTS, "clip_term2", "frame_00400.png")) else load(os.path.join(DOCS, "terminal.png"))
    light = load(os.path.join(SHOTS, "still_light.png"))
    box = (405, 105, 1300, 660)
    a = crop_scaled(dark, box, (720, 446))
    b = crop_scaled(light, box, (720, 446))
    paste_card(c, a, 70, 560)
    paste_card(c, b, 290, 800)
    footer(c, w, h)
    return c


def post_cta(w=1080, h=1350):
    c = background(w, h).copy()
    d = ImageDraw.Draw(c)
    lg = logo(190)
    c.paste(lg, (w // 2 - 95, 220), lg)
    y = headline(d, w / 2, 460, "Baixe grátis", black(110), w - 100, highlight={"grátis"})
    y = headline(d, w / 2, y + 40,"Instalador para Windows 10 e 11. Não precisa ser administrador. Também tem versão portátil.", regular(38), w - 180, fill=MUTED, gap=1.3)
    y = pill(d, w / 2, y + 60, "Link na bio", bold(40), fill=ACCENT, padx=40, pady=18)
    draw_center(d, w / 2, y + 70, URL, semi(36), WHITE)
    draw_center(d, w / 2, y + 130, f"{SITE}  ·  {HANDLE}", regular(32), MUTED)
    draw_center(d, w / 2, h - 110, "Feito em Rust 🦀 por Alexandre Souza".replace(" 🦀", ""), regular(30), MUTED)
    return c


def story(kind, w=1080, h=1920):
    c = background(w, h).copy()
    d = ImageDraw.Draw(c)
    if kind == 1:
        pill(d, w / 2, 190, "NOVO", bold(34), fill=GREEN, padx=30)
        lg = logo(170)
        c.paste(lg, (w // 2 - 85, 300), lg)
        draw_center(d, w / 2, 490, "RustTerm", black(120))
        headline(d, w / 2, 650, "Seus terminais, servidores SSH, arquivos e túneis numa janela só.", semi(48), w - 160, fill=MUTED, gap=1.25)
        shot = load(os.path.join(SHOTS, "tall_term", "frame_00440.png"))
        card = crop_scaled(shot, (0, 0, shot.size[0], shot.size[1] - 40), (760, int(760 * (shot.size[1] - 40) / shot.size[0])))
        card = card.crop((0, 0, 760, min(card.size[1], 640)))
        paste_card(c, card, (w - 760) / 2, 900, glow=True)
    else:
        lg = logo(130)
        c.paste(lg, (w // 2 - 65, 230), lg)
        y = headline(d, w / 2, 420, "Um comando. Quatro terminais.", black(96), w - 120, highlight={"Quatro"})
        headline(d, w / 2, y + 20, "MultiExec digita em todos ao mesmo tempo.", semi(46), w - 160, fill=MUTED)
        shot = load(os.path.join(SHOTS, "tall_multi", "frame_00250.png"))
        card = crop_scaled(shot, (70, 150, shot.size[0], shot.size[1] - 30), (860, int(860 * (shot.size[1] - 180) / (shot.size[0] - 70))))
        card = card.crop((0, 0, 860, min(card.size[1], 700)))
        paste_card(c, card, (w - 860) / 2, 850)
    d = ImageDraw.Draw(c)
    pill(d, w / 2, h - 300, "Baixe grátis · link na bio", bold(40), fill=ACCENT, padx=36, pady=16)
    draw_center(d, w / 2, h - 200, HANDLE, semi(34), MUTED)
    return c


def make_images():
    os.makedirs(OUT, exist_ok=True)
    home = os.path.join(DOCS, "inicio.png")
    posts = [
        post_cover(),
        post_feature("Todos os seus servidores organizados", "Salve sessões SSH em pastas e conecte com dois cliques. Ou digite usuario@servidor na conexão rápida.", home, (0, 30, 1700, 1050), highlight={"organizados"}, tag="SESSÕES SSH"),
        post_feature("Um comando, quatro terminais", "Divida a tela e ligue o MultiExec: o que você digita vai para todos de uma vez.", os.path.join(SHOTS, "clip_multi", "frame_00220.png"), (70, 105, 1700, 1010), highlight={"quatro"}, tag="MULTIEXEC"),
        post_feature("Túneis SSH em um clique", "Redirecionamento local, remoto e proxy SOCKS. Começam sozinhos quando o app abre, se você quiser.", os.path.join(SHOTS, "still_tunnels.png"), (430, 130, 1380, 364), highlight={"Túneis"}, tag="TÚNEIS", extra=tunnel_diagram),
        post_theme(),
        post_cta(),
    ]
    for i, p in enumerate(posts, 1):
        p.save(os.path.join(OUT, f"instagram-post-{i}.png"))
    for k in (1, 2):
        story(k).save(os.path.join(OUT, f"story-{k}.png"))
    print("pictures saved in", OUT)


# ---------------------------------------------------------------- video

class Video:
    def __init__(self, path, w, h, mbps=14):
        self.w, self.h = w, h
        self.proc = subprocess.Popen([ENCODER, str(w), str(h), str(FPS), path, str(mbps)], stdin=subprocess.PIPE)
        self.frames = 0

    def add(self, img):
        if img.size != (self.w, self.h):
            img = img.resize((self.w, self.h))
        self.proc.stdin.write(img.convert("RGB").tobytes())
        self.frames += 1

    def close(self):
        self.proc.stdin.close()
        self.proc.wait()


def fade_layer(canvas, layer, alpha):
    if alpha <= 0:
        return canvas
    if alpha >= 1:
        canvas.paste(layer, (0, 0), layer)
        return canvas
    a = layer.getchannel("A").point(lambda v: int(v * alpha))
    l2 = layer.copy()
    l2.putalpha(a)
    canvas.paste(l2, (0, 0), l2)
    return canvas


def caption_layer(w, h, title, sub=None, y=150, highlight=None, size=86):
    key = ("cap", w, h, title, sub, y, size)
    if key in _cache:
        return _cache[key]
    layer = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    end = headline(d, w / 2, y, title, black(size), w - 110, highlight=highlight)
    if sub:
        headline(d, w / 2, end + 14, sub, semi(int(size * 0.5)), w - 150, fill=MUTED)
    _cache[key] = layer
    return layer


def scene_intro(t, dur, w, h):
    c = background(w, h).copy()
    k = ease_out(t / 0.9)
    size = int(lerp(60, 230 if h > 1500 else 200, k))
    lg = logo(max(8, size))
    cy = h * 0.40
    c.paste(lg, (int(w / 2 - size / 2), int(cy - size / 2)), lg)
    d = ImageDraw.Draw(c)
    if t > 0.5:
        a = ease((t - 0.5) / 0.6)
        col = tuple(int(lerp(BG[i], WHITE[i], a)) for i in range(3))
        draw_center(d, w / 2, cy + size / 2 + 30, "RustTerm", black(118), col)
    if t > 1.1:
        a = ease((t - 1.1) / 0.6)
        col = tuple(int(lerp(BG[i], MUTED[i], a)) for i in range(3))
        draw_center(d, w / 2, cy + size / 2 + 180, "Terminal · SSH · SFTP · Túneis", semi(46), col)
    return c


def scene_hook(t, dur, w, h, lines):
    c = background(w, h).copy()
    d = ImageDraw.Draw(c)
    y = h * 0.30
    for i, (txt, f, col) in enumerate(lines):
        start = i * 0.55
        a = ease((t - start) / 0.45)
        if a <= 0:
            continue
        off = (1 - a) * 40
        colr = tuple(int(lerp(BG[j], col[j], a)) for j in range(3))
        y_end = headline(d, w / 2, y + off, txt, f, w - 120, fill=colr, highlight=None)
        y = y_end + 30
    return c


def scene_clip(t, dur, w, h, clip, speed, start, box_from, box_to, card_w, title, sub, cap_y, highlight=None, zoom_at=(0.0, 1.0)):
    """Plays a recorded clip inside a floating window, slowly zooming."""
    c = background(w, h).copy()
    src = clip.at(start + t * speed)
    z = ease((t / dur - zoom_at[0]) / max(0.01, zoom_at[1] - zoom_at[0]))
    box = tuple(lerp(box_from[i], box_to[i], z) for i in range(4))
    bw, bh = box[2] - box[0], box[3] - box[1]
    card_h = int(card_w * bh / bw)
    max_h = h - cap_y - 330
    if card_h > max_h:
        card_h = max_h
        cw = int(card_h * bw / bh)
    else:
        cw = card_w
    card = crop_scaled(src, box, (cw, card_h))
    a = ease_out(t / 0.5)
    y = cap_y + 30 + (1 - a) * 80
    paste_card(c, card, (w - cw) / 2, y)
    cap = caption_layer(w, h, title, sub, y=70 if h > 1500 else 40, highlight=highlight, size=82 if h > 1500 else 66)
    fade_layer(c, cap, ease(t / 0.4))
    return c


def scene_stills(t, dur, w, h, items):
    """Quick cuts between pictures, each with a short title."""
    n = len(items)
    each = dur / n
    i = min(n - 1, int(t / each))
    lt = t - i * each
    path, box, title, hl = items[i]
    c = background(w, h).copy()
    src = load(path)
    zoom = 1 + 0.06 * (lt / each)
    l, tt, r, b = box
    cx, cy = (l + r) / 2, (tt + b) / 2
    hw, hh = (r - l) / 2 / zoom, (b - tt) / 2 / zoom
    cw = w - 90
    ch = int(cw * (b - tt) / (r - l))
    card = crop_scaled(src, (cx - hw, cy - hh, cx + hw, cy + hh), (cw, ch))
    a = ease_out(lt / 0.35)
    paste_card(c, card, (w - cw) / 2 + (1 - a) * 120, h * 0.36 if h > 1500 else h * 0.34)
    cap = caption_layer(w, h, title, None, y=h * 0.17 if h > 1500 else 70, highlight=hl, size=88 if h > 1500 else 70)
    fade_layer(c, cap, ease(lt / 0.3))
    return c


def scene_cta(t, dur, w, h):
    c = background(w, h).copy()
    d = ImageDraw.Draw(c)
    tall = h > 1500
    k = ease_out(t / 0.6)
    size = int(lerp(100, 170 if tall else 140, k))
    lg = logo(size)
    top = h * (0.17 if tall else 0.10)
    c.paste(lg, (int(w / 2 - size / 2), int(top)), lg)
    y = top + (190 if tall else 160)
    y = headline(d, w / 2, y, "Baixe grátis", black(118 if tall else 100), w - 100, highlight={"grátis"})
    y = headline(d, w / 2, y + 6, "Para Windows 10 e 11", semi(48), w - 140, fill=MUTED)
    pulse = 1 + 0.04 * math.sin(t * 6)
    f = bold(int(46 * pulse))
    y = pill(d, w / 2, y + 60, "Link na bio", f, fill=ACCENT, padx=44, pady=20)
    draw_center(d, w / 2, y + 60, URL, semi(38), WHITE)
    draw_center(d, w / 2, y + 125, HANDLE, semi(36), MUTED)
    draw_center(d, w / 2, y + 180, SITE, regular(34), MUTED)
    return c


def crossfade(a, b, k):
    return Image.blend(a, b, ease(k))


def render(path, w, h, scenes, fade=0.35):
    v = Video(path, w, h)
    prev_last = None
    for dur, fn in scenes:
        n = int(round(dur * FPS))
        for i in range(n):
            t = i / FPS
            img = fn(t, dur, w, h)
            if prev_last is not None and t < fade:
                img = crossfade(prev_last, img, t / fade)
            v.add(img)
            last = img
        prev_last = last
    v.close()
    print(f"{path}: {v.frames} frames ({v.frames / FPS:.1f} s)")


def make_videos():
    os.makedirs(OUT, exist_ok=True)
    term = Clip("tall_term")
    multi = Clip("tall_multi")
    W, H = 1080, 1920
    tw, th = term.at(0).size
    full_t = (0, 0, tw, th - 40)
    zoom_t = (60, 140, tw - 10, int(140 + (tw - 70) * 0.82))
    mw, mh = multi.at(0).size
    full_m = (0, 0, mw, mh - 40)
    zoom_m = (70, 150, mw, mh - 40)
    hook = [
        ("Ainda usando 5 janelas", black(92), WHITE),
        ("para falar com seus servidores?", black(76), MUTED),
        ("Conheça o RustTerm.", black(92), ACCENT),
    ]
    stills = [
        (os.path.join(DOCS, "inicio.png"), (0, 105, 860, 1015), "Sessões SSH organizadas", {"organizadas"}),
        (os.path.join(SHOTS, "still_tunnels.png"), (430, 130, 1380, 364), "Túneis SSH em um clique", {"Túneis"}),
        (os.path.join(SHOTS, "still_light.png"), (405, 105, 1300, 760), "Tema claro ou escuro", {"claro", "escuro"}),
        (os.path.join(SHOTS, "still_settings.png"), (425, 125, 870, 545), "Em português", {"português"}),
    ]
    scenes = [
        (2.6, scene_intro),
        (3.0, lambda t, d, w, h: scene_hook(t, d, w, h, hook)),
        (8.5, lambda t, d, w, h: scene_clip(t, d, w, h, term, 2.4, 2.0, full_t, zoom_t, 980, "Um terminal de verdade", "PowerShell, CMD, WSL, Git Bash e SSH", 300, {"verdade"}, (0.2, 0.7))),
        (6.0, lambda t, d, w, h: scene_clip(t, d, w, h, multi, 1.9, 2.0, full_m, zoom_m, 980, "Um comando, quatro terminais", "MultiExec", 300, {"quatro"}, (0.1, 0.6))),
        (6.0, lambda t, d, w, h: scene_stills(t, d, w, h, stills)),
        (4.0, scene_cta),
    ]
    render(os.path.join(OUT, "reels-tiktok.mp4"), W, H, scenes)

    W, H = 1080, 1350
    scenes = [
        (2.4, scene_intro),
        (7.0, lambda t, d, w, h: scene_clip(t, d, w, h, term, 2.8, 2.0, full_t, zoom_t, 760, "Um terminal de verdade", None, 180, {"verdade"}, (0.2, 0.7))),
        (5.0, lambda t, d, w, h: scene_clip(t, d, w, h, multi, 2.2, 2.0, full_m, zoom_m, 760, "Um comando, quatro terminais", None, 180, {"quatro"}, (0.1, 0.6))),
        (4.5, lambda t, d, w, h: scene_stills(t, d, w, h, stills[:3])),
        (3.5, scene_cta),
    ]
    render(os.path.join(OUT, "instagram-feed.mp4"), W, H, scenes)


CAPTIONS = """LEGENDAS SUGERIDAS
==================

Post / carrossel (Instagram)
----------------------------
Apresento o RustTerm 🚀
Terminal, SSH, transferência de arquivos (SFTP) e túneis SSH em uma só janela, feito em Rust ⚡

✅ Sessões SSH organizadas em pastas
✅ Arquivos remotos: arraste para enviar e edite direto no servidor
✅ MultiExec: um comando em vários terminais
✅ Túneis local, remoto e SOCKS
✅ Em português, tema claro e escuro

Grátis para Windows 10 e 11, instalador sem precisar de administrador.
👉 Link na bio: github.com/alexandre-uaio/RustTerm

#RustTerm #rustlang #ssh #devops #sysadmin #terminal #programacao #desenvolvimento #linux #windows #opensource #ti #infraestrutura

Reels / TikTok
--------------
Pare de abrir 5 janelas pra falar com seus servidores 😅 O RustTerm junta terminal, SSH, SFTP e túneis num app só. Grátis! Link na bio 🔗

#RustTerm #ssh #devops #sysadmin #terminal #programacao #dev #tech #rustlang #windows #fyp #parati

Stories
-------
Story 1: "Lançamento! 🚀" + sticker de link: https://github.com/alexandre-uaio/RustTerm/releases/latest
Story 2: enquete "Quantos terminais você deixa abertos? 1 / 4+"

Dica: acrescente uma música em alta direto no app do Instagram/TikTok (os vídeos não têm som).
"""


def main():
    what = sys.argv[1] if len(sys.argv) > 1 else "all"
    os.makedirs(OUT, exist_ok=True)
    if what in ("all", "images"):
        make_images()
        with open(os.path.join(OUT, "legendas.txt"), "w", encoding="utf-8") as fh:
            fh.write(CAPTIONS)
    if what in ("all", "videos"):
        make_videos()


if __name__ == "__main__":
    main()
