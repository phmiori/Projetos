"""Texturas da energia (Grande Atualização, fase 3): o minério de energia (ardósia-abismo com cristais roxos) e
os desenhos planos que servem de ícone das peças (pó, alavanca, botão, placa de pressão e tocha de energia; no
mundo elas são modelos de caixas, em src/energy.rs). Rode na pasta do jogo: python rust/ferramentas/gerar-energia.py
"""
import numpy as np
from PIL import Image, ImageDraw

T = "textures/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]
ON, MID, DARK = (206, 120, 255), (150, 70, 214), (72, 26, 92)
STONE, STONE_D, WOOD = (138, 138, 134), (98, 98, 96), (122, 86, 50)


def ore():
    im = Image.open(T + "ardosiabismo.png").convert("RGBA")
    d = ImageDraw.Draw(im)
    rng = np.random.default_rng(31)
    for fx, fy in FACES:
        for _ in range(6):
            x, y = fx + int(rng.integers(6, 52)), fy + int(rng.integers(6, 52))
            s = int(rng.integers(5, 9))
            d.polygon([(x, y + s), (x + s, y), (x + 2 * s, y + s), (x + s, y + 2 * s)], fill=MID, outline=DARK)
            d.rectangle([x + s - 1, y + s - 2, x + s + 1, y + s], fill=ON)
    im.save(T + "minerio_energia.png")


def sprite(name, draw):
    """Um desenho de 64x64 repetido em todas as faces (é o que aparece como ícone)."""
    face = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    draw(ImageDraw.Draw(face))
    im = Image.new("RGBA", (256, 192), (0, 0, 0, 0))
    for f in FACES:
        im.paste(face, f)
    im.save(T + name + ".png")


def dust(d):
    for x, y in [(14, 34), (26, 26), (38, 34), (30, 40), (22, 40), (34, 22), (44, 42), (18, 24)]:
        d.ellipse([x - 5, y - 4, x + 5, y + 4], fill=MID, outline=DARK)
        d.rectangle([x - 2, y - 2, x, y], fill=ON)


def lever(d):
    d.rectangle([14, 44, 50, 56], fill=STONE, outline=STONE_D)
    d.line([32, 46, 44, 12], fill=WOOD, width=6)
    d.ellipse([39, 6, 51, 18], fill=ON, outline=DARK)


def button(d):
    d.rectangle([18, 20, 46, 44], fill=STONE_D, outline=(70, 70, 68))
    d.rectangle([22, 24, 42, 30], fill=STONE)


def plate(d):
    d.rectangle([6, 36, 58, 48], fill=STONE, outline=STONE_D)
    d.line([8, 37, 56, 37], fill=(170, 170, 166), width=2)


def torch(d):
    d.rectangle([28, 22, 36, 58], fill=WOOD)
    d.rectangle([26, 10, 38, 24], fill=ON, outline=DARK)
    d.rectangle([29, 6, 35, 10], fill=MID)


ore()
sprite("po_energia", dust)
sprite("alavanca", lever)
sprite("botao_energia", button)
sprite("placa_pressao", plate)
sprite("tocha_energia", torch)
print("ok")
