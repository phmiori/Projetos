"""Texturas do cobre da Grande Atualização (fase 2): os 4 estágios de oxidação do bloco, do cobre cortado, da grade,
da lâmpada (apagada e acesa) e da porta. Tudo sai do bloco_cobre.png (e da porta de carvalho) recolorido, para
seguir o estilo das outras texturas. Rode na pasta do jogo: python rust/ferramentas/gerar-cobre.py
"""
import numpy as np
from PIL import Image

T = "textures/"
STAGES = ["", "_exposto", "_desgastado", "_oxidado"]
# cor do verdete (azul-esverdeado) e quanto de verdete cada estágio tem
PATINA = np.array([0.33, 0.72, 0.60])
AMOUNT = [0.0, 0.18, 0.62, 1.0]

base = np.asarray(Image.open(T + "bloco_cobre.png").convert("RGBA")).astype(float) / 255
H, W = base.shape[:2]
yy, xx = np.mgrid[0:H, 0:W]
rng = np.random.default_rng(7)


def blotches(seed):
    """Ruído suave (0..1) em pedaços de 4 px, para o verdete aparecer em manchas irregulares."""
    r = np.random.default_rng(seed)
    n = np.zeros((H, W))
    for cell, w in [(32, 0.55), (16, 0.3), (8, 0.15)]:
        g = r.random((H // cell + 2, W // cell + 2))
        fy, fx = yy / cell, xx / cell
        y0, x0 = fy.astype(int), fx.astype(int)
        ty, tx = fy - y0, fx - x0
        ty, tx = ty * ty * (3 - 2 * ty), tx * tx * (3 - 2 * tx)
        n += w * ((g[y0, x0] * (1 - tx) + g[y0, x0 + 1] * tx) * (1 - ty) + (g[y0 + 1, x0] * (1 - tx) + g[y0 + 1, x0 + 1] * tx) * ty)
    # em pedaços de 4 px, como o resto das texturas
    n = n[(yy // 4) * 4, (xx // 4) * 4]
    return (n - n.min()) / (n.max() - n.min())


SPOTS = blotches(3)


def oxidize(rgba, stage):
    """Recolore uma textura de cobre para o estágio (0 novo ... 3 oxidado)."""
    out = rgba.copy()
    rgb = out[..., :3]
    lum = rgb @ np.array([0.3, 0.55, 0.15])
    ref = np.median(lum[out[..., 3] > 0]) if (out[..., 3] > 0).any() else 0.5
    green = np.clip(PATINA[None, None, :] * (lum / ref)[..., None] * 0.95, 0, 1)
    a = AMOUNT[stage]
    if 0 < a < 1:
        # verdete nas manchas: o estágio 1 tem pouco, o 2 tem quase tudo
        # dois degraus: verdete fraco na borda da mancha e forte no meio
        cut_at = np.quantile(SPOTS, 1 - a)
        amt = (np.where(SPOTS > cut_at, 0.55, 0) + np.where(SPOTS > cut_at + 0.08, 0.4, 0))[..., None]
    else:
        amt = a
    # estágios do meio ficam mais pardos (o cobre escurece antes de esverdear)
    brown = rgb * (1 - 0.22 * min(stage, 2) / 2) + np.array([-0.02, 0.0, 0.03]) * min(stage, 2)
    out[..., :3] = np.clip(brown * (1 - amt) + green * amt, 0, 1)
    return out


def faces(fn):
    """Aplica fn(face 64x64) em cada face da cruz."""
    out = base.copy()
    for fx, fy in [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]:
        out[fy:fy + 64, fx:fx + 64] = fn(out[fy:fy + 64, fx:fx + 64].copy())
    return out


def cut(f):
    """Cobre cortado: 4 placas com emendas escuras e rebites."""
    plate = f[8:24, 8:24].mean(axis=(0, 1))
    g = np.zeros((64, 64, 4))
    g[...] = plate
    fy, fx = np.mgrid[0:64, 0:64]
    for o in (0, 32):
        for p in (0, 32):
            m = (fx >= o) & (fx < o + 32) & (fy >= p) & (fy < p + 32)
            # luz em cima à esquerda, sombra embaixo à direita de cada placa
            edge_hi = m & ((fx - o < 2) | (fy - p < 2))
            edge_lo = m & ((fx - o > 29) | (fy - p > 29))
            g[edge_hi, :3] = np.clip(plate[:3] * 1.18, 0, 1)
            g[edge_lo, :3] = plate[:3] * 0.62
            for rx, ry in [(5, 5), (26, 5), (5, 26), (26, 26)]:
                r = m & (np.hypot(fx - o - rx, fy - p - ry) <= 1.6)
                g[r, :3] = plate[:3] * 0.55
    # um brilho diagonal suave como o do bloco
    g[..., :3] = np.clip(g[..., :3] * (1 + 0.06 * np.sin((fx + fy) / 9)[..., None]), 0, 1)
    g[..., 3] = 1
    return g


def grate(f):
    """Grade: moldura e barras, com furos transparentes."""
    g = cut(f)
    fy, fx = np.mgrid[0:64, 0:64]
    holes = ((fx % 16 >= 4) & (fx % 16 < 13) & (fy % 16 >= 4) & (fy % 16 < 13))
    g[holes, 3] = 0
    # sombra dentro da borda dos furos
    rim = ((fx % 16 == 13) | (fy % 16 == 13)) & ~holes
    g[rim, :3] *= 0.7
    return g


def lamp(lit):
    def f(face):
        g = cut(face)
        fy, fx = np.mgrid[0:64, 0:64]
        inner = (fx >= 12) & (fx < 52) & (fy >= 12) & (fy < 52)
        if lit:
            d = np.hypot(fx - 31.5, fy - 31.5) / 28
            col = np.stack([np.ones_like(d), 0.92 - 0.25 * d, 0.55 - 0.4 * d], -1)
        else:
            d = np.hypot(fx - 31.5, fy - 31.5) / 28
            col = np.stack([0.34 - 0.1 * d, 0.24 - 0.08 * d, 0.18 - 0.06 * d], -1)
        g[inner, :3] = np.clip(col[inner], 0, 1)
        # grelha por cima do vidro da lâmpada
        bars = inner & ((fx % 10 == 1) | (fy % 10 == 1))
        g[bars, :3] = g[8, 8, :3] * 0.8
        return g
    return f


def save(arr, name):
    Image.fromarray((np.clip(arr, 0, 1) * 255).astype(np.uint8), ).save(T + name + ".png")


for s, suf in enumerate(STAGES):
    if s > 0:
        save(oxidize(base, s), "bloco_cobre" + suf)
    save(oxidize(faces(cut), s), "cobre_cortado" + suf)
    save(oxidize(faces(grate), s), "grade_cobre" + suf)
    # a parte acesa da lâmpada não oxida: recolore só a moldura
    for lit, nm in [(0, "lampada_cobre"), (1, "lampada_cobre_acesa")]:
        frame = oxidize(faces(lamp(lit)), s)
        glow = faces(lamp(lit))
        fy, fx = np.mgrid[0:H, 0:W]
        keep = np.zeros((H, W), bool)
        for ox, oy in [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]:
            lx, ly = fx - ox, fy - oy
            keep |= (lx >= 12) & (lx < 52) & (ly >= 12) & (ly < 52) & ((lx % 10 != 1) & (ly % 10 != 1))
        frame[keep] = glow[keep]
        save(frame, nm + suf)
    # porta: a de carvalho com as cores do cobre
    for half in ("baixo", "cima"):
        d = np.asarray(Image.open(T + f"porta_{half}.png").convert("RGBA")).astype(float) / 255
        lum = d[..., :3] @ np.array([0.3, 0.55, 0.15])
        ref = np.median(lum[d[..., 3] > 0])
        copper = np.array([0.78, 0.45, 0.30])
        d[..., :3] = np.clip(copper[None, None] * (lum / ref)[..., None], 0, 1)
        save(oxidize(d, s) if s else d, f"porta_cobre{suf}_{half}")
# baú de cobre: o baú comum com as cores do cobre novo (o metal da fechadura fica mais claro)
d = np.asarray(Image.open(T + "bau.png").convert("RGBA")).astype(float) / 255
lum = d[..., :3] @ np.array([0.3, 0.55, 0.15])
ref = np.median(lum[d[..., 3] > 0])
d[..., :3] = np.clip(np.array([0.8, 0.46, 0.3])[None, None] * (lum / ref)[..., None] ** 1.1, 0, 1)
save(d, "bau_cobre")
print("ok")
