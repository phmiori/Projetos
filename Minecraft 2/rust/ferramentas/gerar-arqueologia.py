"""Texturas da arqueologia (Grande Atualização, fase 4): a areia antiga e o cascalho antigo nos 4 estágios do pincel
(o achado vai aparecendo), os 6 vasos decorados e os ícones do pincel, dos cacos e dos moldes de forja.
Rode na pasta do jogo: python rust/ferramentas/gerar-arqueologia.py
"""
import numpy as np
from PIL import Image, ImageDraw

T = "textures/"
I = T + "itens/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]
SIDES = [(0, 64), (64, 64), (128, 64), (192, 64)]
CLAY, CLAY_D, CLAY_L, INK = (176, 92, 58), (128, 62, 40), (206, 124, 84), (58, 30, 22)

# desenhos dos cacos e dos vasos, em 9x9 (# = traço)
DESIGNS = {
    "sol": ["....#....", ".#..#..#.", "..#####..", "..#...#..", "###...###", "..#...#..", "..#####..", ".#..#..#.", "....#...."],
    "onda": [".........", "..##.....", ".#..#....", "#....#..#", ".......#.", "..##.....", ".#..#....", "#....#..#", ".......#."],
    "peixe": [".........", "....###..", "#..#...#.", "##.#.#..#", "####....#", "##.#....#", "#..#...#.", "....###..", "........."],
    "folha": ["....#....", "...###...", "..#.#.#..", ".#..#..#.", ".#.###.#.", ".##.#.##.", "..#.#.#..", "...###...", "....#...."],
    "olho": [".........", "..#####..", ".#.....#.", "#..###..#", "#..#.#..#", "#..###..#", ".#.....#.", "..#####..", "........."],
    "estrela": ["....#....", "....#....", "...###...", "#########", ".#######.", "..#####..", "..##.##..", ".##...##.", ".#.....#."],
}


def grid(design, size, fill, img=None, at=(0, 0)):
    """Desenha o padrão 9x9 com quadradinhos de `size` px."""
    img = img or Image.new("RGBA", (9 * size, 9 * size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    for y, row in enumerate(DESIGNS[design]):
        for x, ch in enumerate(row):
            if ch == "#":
                d.rectangle([at[0] + x * size, at[1] + y * size, at[0] + (x + 1) * size - 1, at[1] + (y + 1) * size - 1], fill=fill)
    return img


def save_tex(arr, name):
    Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8)).save(T + name + ".png")


def ancient(base_name, out_name, find_col):
    """A areia (ou o cascalho) com marcas de mexido; a cada estágio o pó sai e aparece mais do achado no meio."""
    base = np.asarray(Image.open(T + base_name + ".png").convert("RGBA")).astype(float)
    rng = np.random.default_rng(11)
    for stage in range(4):
        out = base.copy()
        for fx, fy in FACES:
            f = out[fy:fy + 64, fx:fx + 64]
            yy, xx = np.mgrid[0:64, 0:64]
            # riscos finos em diagonal: a areia foi mexida (é como dá para achar o bloco)
            streak = (np.abs((xx + yy) % 16 - 8) < 1.0) & ((xx // 8 + yy // 8) % 3 == 0)
            f[streak, :3] *= 0.84
            # mancha limpa no meio, maior a cada estágio, com o achado (desenhado: contorno escuro e luz em cima)
            r = [0, 12, 18, 24][stage]
            if r:
                d = np.hypot(xx - 31.5, yy - 31.5)
                clean = d < r
                f[clean, :3] = f[clean, :3] * 0.7 + np.array([235, 220, 180]) * 0.3
                f[(d >= r) & (d < r + 1.2), :3] *= 0.8
                # o achado: um caco (losango torto) que cresce
                s = [0, 5, 8, 11][stage]
                k = abs(xx - 31.5) + abs(yy - 33.5) * 1.3
                shard = (k < s * 1.6) & clean
                f[shard, :3] = find_col
                f[shard & (xx + yy < 62) & (k > s * 1.6 - 3), :3] = np.minimum(255, np.array(find_col) * 1.25)
                edge = (k >= s * 1.6) & (k < s * 1.6 + 1.5) & clean
                f[edge, :3] = np.array(find_col) * 0.5
            out[fy:fy + 64, fx:fx + 64] = f
        save_tex(out, out_name + ("" if stage == 0 else f"_{stage}"))


def pot(design):
    """Vaso de barro: o desenho nos 4 lados, a boca escura em cima."""
    rng = np.random.default_rng(5)
    im = Image.new("RGBA", (256, 192), (0, 0, 0, 0))
    for fx, fy in FACES:
        n = rng.integers(-10, 10, (16, 16, 1))
        face = np.clip(np.array(CLAY)[None, None] + n, 0, 255)
        face = np.repeat(np.repeat(face, 4, 0), 4, 1)
        alpha = np.full((64, 64, 1), 255)
        tile = Image.fromarray(np.concatenate([face, alpha], 2).astype(np.uint8))
        d = ImageDraw.Draw(tile)
        if (fx, fy) in SIDES:
            # faixas claras em cima e embaixo do desenho; o desenho no meio do bojo
            d.rectangle([0, 18, 63, 21], fill=CLAY_L)
            d.rectangle([0, 58, 63, 61], fill=CLAY_D)
            grid(design, 4, INK, tile, (14, 23))
        else:
            d.rectangle([16, 16, 47, 47], fill=CLAY_D)
            d.rectangle([20, 20, 43, 43], fill=(40, 22, 16))
        im.paste(tile, (fx, fy))
    im.save(T + f"vaso_{design}.png")


def icon(name, draw):
    im = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    draw(im, ImageDraw.Draw(im))
    im.save(I + name + ".png")


def brush(im, d):
    d.line([4, 28, 15, 17], fill=(110, 74, 40), width=3)  # cabo
    d.line([5, 28, 15, 18], fill=(150, 104, 60), width=1)
    d.polygon([(14, 14), (18, 18), (16, 20), (12, 16)], fill=(216, 122, 69), outline=(140, 70, 40))  # anel de cobre
    d.polygon([(16, 12), (20, 16), (29, 5), (26, 2)], fill=(240, 236, 226), outline=(170, 160, 150))  # pena
    d.line([18, 14, 27, 4], fill=(190, 180, 170))


def shard(design):
    def f(im, d):
        d.polygon([(4, 9), (15, 3), (28, 8), (27, 22), (17, 29), (5, 24)], fill=CLAY, outline=CLAY_D)
        d.line([6, 23, 16, 28], fill=CLAY_D)
        grid(design, 2, INK, im, (7, 7))
    return f


def template(kind):
    def f(im, d):
        d.rectangle([5, 3, 26, 28], fill=(70, 78, 86), outline=(36, 40, 46))
        d.rectangle([7, 5, 24, 26], fill=(92, 102, 112))
        gold = (226, 176, 64)
        if kind == "faixa":
            d.rectangle([7, 13, 24, 17], fill=gold)
        elif kind == "detalhes":
            for x, y in [(10, 9), (21, 9), (10, 22), (21, 22), (15, 15)]:
                d.rectangle([x - 2, y - 2, x + 1, y + 1], fill=gold)
        else:
            d.polygon([(15, 7), (23, 15), (15, 24), (8, 15)], fill=gold)
            d.polygon([(15, 11), (19, 15), (15, 20), (12, 15)], fill=(250, 214, 120))
    return f


ancient("areia", "areia_antiga", (176, 92, 58))
ancient("cascalho", "cascalho_antigo", (150, 84, 52))
ART = {"sol": "do_sol", "onda": "da_onda", "peixe": "do_peixe", "folha": "da_folha", "olho": "do_olho", "estrela": "da_estrela"}
for k, a in ART.items():
    pot(k)
    icon("caco_" + a, shard(k))
icon("pincel", brush)
for k in ["faixa", "detalhes", "pintura"]:
    icon("molde_de_" + k, template(k))
print("ok")
