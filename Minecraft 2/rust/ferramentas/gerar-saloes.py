"""Texturas dos Salões de Cobre (Grande Atualização, fase 5, parte 1): o tufo (comum, polido, tijolos e talhado),
o gerador de desafio (gaiola vazada nos 3 estados: esperando, ativo e esgotado), o cofre e o ícone da chave do
desafio. Rode na pasta do jogo: python rust/ferramentas/gerar-saloes.py
"""
import numpy as np
from PIL import Image, ImageDraw

T = "textures/"
I = T + "itens/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]
TUFF = np.array([108, 112, 100], float)
yy, xx = np.mgrid[0:64, 0:64]


def lum(name):
    """Luz (0..1, média 0.5) de uma textura que já existe, face da frente: a forma vem dela, a cor é do tufo."""
    a = np.asarray(Image.open(T + name + ".png").convert("RGB")).astype(float)[64:128, 64:128]
    l = a @ np.array([0.3, 0.55, 0.15])
    return (l - l.mean()) / max(l.std(), 1) * 0.12 + 0.5


def blocky(f):
    return f[(yy // 4) * 4, (xx // 4) * 4]


def tint(l, col=TUFF):
    return np.clip(col[None, None] * (l[..., None] * 2.0), 0, 255)


def cube(face_fn, name):
    im = np.zeros((192, 256, 4))
    for i, (fx, fy) in enumerate(FACES):
        im[fy:fy + 64, fx:fx + 64, :3] = face_fn(i)
        im[fy:fy + 64, fx:fx + 64, 3] = 255
    Image.fromarray(np.clip(im, 0, 255).astype(np.uint8)).save(T + name + ".png")


rng = np.random.default_rng(21)


def smooth(seed, cells=((16, 0.6), (8, 0.3), (4, 0.1))):
    """Ruído suave (média 0.5) que se repete a cada 64 px."""
    r = np.random.default_rng(seed)
    n = np.zeros((64, 64))
    for cell, w in cells:
        k = 64 // cell
        g = r.random((k, k))
        fy, fx = yy / cell, xx / cell
        y0, x0 = fy.astype(int), fx.astype(int)
        ty, tx = fy - y0, fx - x0
        ty, tx = ty * ty * (3 - 2 * ty), tx * tx * (3 - 2 * tx)
        a, b = g[y0 % k, x0 % k], g[y0 % k, (x0 + 1) % k]
        c, e = g[(y0 + 1) % k, x0 % k], g[(y0 + 1) % k, (x0 + 1) % k]
        n += w * ((a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + e * tx) * ty)
    n = blocky(n)
    return (n - n.mean()) / n.std()


# tufo, no estilo desenhado das texturas antigas (estilo_desenhado.py): rocha de cinza vulcânica cinza-esverdeada
import estilo_desenhado as S

TUFF01 = S.c01(TUFF) * 1.12
tuff_faces = [S.blobs(S.stone(S.rng_for("tufo", i), TUFF01), S.rng_for("tufo", i, "p"), 14, 0.9, 1.6,
                      [TUFF01 * 1.25, TUFF01 * 0.72], outline=0.85, highlight=1.1) for i in range(6)]
cube(lambda i: S.face255(tuff_faces[i]), "tufo")

# polido: placa lisa com moldura
pol = S.face255(S.slab(TUFF01 * 1.05, rng=S.rng_for("tufo_polido")))
cube(lambda i: pol, "tufo_polido")

# tijolos: 4 fileiras de 2 tijolos desencontrados, juntas escuras
brick = S.face255(S.bricks(S.rng_for("tijolos_tufo"), TUFF01 * 1.02, 4, 2, TUFF01 * 0.45, bevel=0.15))
cube(lambda i: brick, "tijolos_tufo")

# talhado: polido com um quadrado entalhado e um losango no meio (em cima e embaixo, só a moldura)
carved = S.slab(TUFF01 * 1.05, rng=S.rng_for("tufo_talhado"))
d = np.maximum(abs(xx - 31.5), abs(yy - 31.5))
dia = abs(xx - 31.5) + abs(yy - 31.5)
B = TUFF01 * 1.05
carved[(d > 18) & (d < 23)] = B * 0.82
carved[(d > 18) & (d < 23) & (xx + yy > 63)] = B * 0.92  # o fundo do entalhe pega luz embaixo/direita
carved[(d >= 17.5) & (d <= 18.5)] = B * 0.6
carved[(d >= 23) & (d < 24)] = B * 1.12
carved[(dia < 11) & (dia > 6)] = B * 0.8
carved[(dia >= 10) & (dia < 11)] = B * 0.6
carved[dia <= 6] = B * 1.12
carved = S.face255(carved)
cube(lambda i: carved if i in (1, 2, 3, 4) else pol, "tufo_talhado")


# ---------------------------------------------------------------- gerador de desafio (gaiola vazada, recorte)
def spawner(name, bar, core):
    im = Image.new("RGBA", (256, 192), (0, 0, 0, 0))
    for (fx, fy) in FACES:
        f = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
        d = ImageDraw.Draw(f)
        # grades: 4 barras em pé e 2 deitadas
        for x in (16, 28, 40):
            d.rectangle([x, 0, x + 7, 63], fill=bar)
            d.rectangle([x, 0, x + 1, 63], fill=tuple(min(255, c + 30) for c in bar[:3]) + (255,))
        for y in (24, 36):
            d.rectangle([0, y, 63, y + 3], fill=bar)
        # moldura de tufo polido com cantos de cobre
        d.rectangle([0, 0, 63, 63], outline=(70, 74, 66), width=8)
        d.rectangle([0, 0, 63, 63], outline=(96, 100, 90), width=4)
        for cx, cy in [(0, 0), (52, 0), (0, 52), (52, 52)]:
            d.rectangle([cx, cy, cx + 11, cy + 11], fill=(186, 102, 58))
            d.rectangle([cx + 4, cy + 4, cx + 7, cy + 7], fill=(120, 60, 34))
        if core:
            # brilho no meio das grades (o ativo)
            d.rectangle([24, 20, 39, 43], fill=core)
        im.paste(f, (fx, fy))
    im.save(T + name + ".png")


spawner("gerador_desafio", (64, 70, 76, 255), None)
spawner("gerador_desafio_ativo", (236, 136, 46, 255), (255, 214, 120, 255))
spawner("gerador_desafio_esgotado", (44, 46, 50, 255), None)


# ---------------------------------------------------------------- cofre (frente com a fechadura)
def vault_face(i):
    g = S.face255(S.slab(S.c01((72, 78, 86)), rng=S.rng_for("cofre", i)))
    img = Image.fromarray(g.astype(np.uint8))
    d = ImageDraw.Draw(img)
    d.rectangle([0, 0, 63, 63], outline=(186, 102, 58), width=4)
    d.rectangle([4, 4, 59, 59], outline=(40, 42, 48), width=2)
    if i == 2:
        # a fechadura acesa e as dobradiças
        d.ellipse([22, 14, 41, 33], fill=(36, 30, 26))
        d.ellipse([25, 17, 38, 30], fill=(255, 190, 90))
        d.polygon([(28, 28), (35, 28), (38, 48), (25, 48)], fill=(255, 190, 90))
        d.polygon([(30, 30), (33, 30), (34, 44), (29, 44)], fill=(255, 238, 180))
        for y in (12, 46):
            d.rectangle([6, y, 13, y + 5], fill=(210, 128, 72))
    elif i in (0, 5):
        for k in range(12, 56, 8):
            d.rectangle([12, k, 51, k + 3], fill=(40, 42, 48))
    else:
        d.rectangle([16, 16, 47, 47], outline=(150, 82, 46), width=3)
        d.rectangle([28, 28, 35, 35], fill=(186, 102, 58))
    return np.asarray(img).astype(float)


cube(vault_face, "cofre")


# ---------------------------------------------------------------- ícone da chave do desafio
def key_icon(d):
    gold, dark, light = (232, 150, 64), (128, 70, 34), (255, 214, 140)
    d.ellipse([3, 3, 15, 15], fill=gold, outline=dark)
    d.ellipse([7, 7, 11, 11], fill=(0, 0, 0, 0), outline=dark)
    d.line([13, 13, 27, 27], fill=dark, width=5)
    d.line([13, 13, 27, 27], fill=gold, width=3)
    d.line([12, 11, 26, 25], fill=light, width=1)
    for a in (19, 24):
        d.line([a, a, a + 4, a - 4], fill=dark, width=3)
        d.line([a, a, a + 3, a - 3], fill=gold, width=1)


ic = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
key_icon(ImageDraw.Draw(ic))
ic.save(I + "chave_do_desafio.png")
print("ok")
