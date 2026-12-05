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


def hopper():
    """Funil: ferro escuro com rebites e a borda clara em cima."""
    face = Image.new("RGBA", (64, 64), (74, 74, 78, 255))
    d = ImageDraw.Draw(face)
    d.rectangle([0, 0, 63, 63], outline=(44, 44, 48))
    d.rectangle([2, 2, 61, 5], fill=(112, 112, 118))
    for x, y in [(8, 10), (55, 10), (8, 55), (55, 55)]:
        d.ellipse([x - 2, y - 2, x + 2, y + 2], fill=(46, 46, 50))
    for y in range(14, 60, 9):
        d.line([6, y, 57, y], fill=(66, 66, 70))
    top = face.copy()
    ImageDraw.Draw(top).rectangle([12, 12, 51, 51], fill=(28, 28, 30), outline=(50, 50, 54))
    im = Image.new("RGBA", (256, 192), (0, 0, 0, 0))
    for f in FACES:
        im.paste(top if f == (64, 0) else face, f)
    im.save(T + "funil.png")


def crafter():
    """Bancada automática: a bancada com ferro e veios de energia; a frente (meio da cruz) tem a boca de saída."""
    src = np.asarray(Image.open(T + "bancada.png").convert("RGBA")).astype(float)
    lum = src[..., :3] @ np.array([0.3, 0.55, 0.15])
    iron = np.stack([lum * 0.62, lum * 0.62, lum * 0.68], -1)
    src[..., :3] = np.clip(src[..., :3] * 0.45 + iron * 0.55, 0, 255)
    im = Image.fromarray(src.astype(np.uint8))
    d = ImageDraw.Draw(im)
    for fx, fy in FACES:
        d.rectangle([fx, fy, fx + 63, fy + 63], outline=(40, 40, 44))
        d.line([fx + 4, fy + 60, fx + 59, fy + 60], fill=MID, width=2)
    fx, fy = 64, 64
    d.rectangle([fx + 18, fy + 20, fx + 45, fy + 43], fill=(24, 24, 26), outline=DARK)
    d.rectangle([fx + 26, fy + 8, fx + 37, fy + 13], fill=ON)
    im.save(T + "bancada_automatica.png")


ore()
hopper()
crafter()
sprite("po_energia", dust)
sprite("alavanca", lever)
sprite("botao_energia", button)
sprite("placa_pressao", plate)
sprite("tocha_energia", torch)
print("ok")
