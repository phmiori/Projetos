"""Salões de Cobre, parte 2 (Grande Atualização, fase 5): os lançadores das armadilhas (de flechas e de vento,
tijolos de tufo com a boca na frente) e os ícones da rajada de vento, da haste de vento, do núcleo pesado e do
martelo de queda. Rode na pasta do jogo: python rust/ferramentas/gerar-vento.py
"""
import numpy as np
from PIL import Image, ImageDraw

T = "textures/"
I = T + "itens/"
FACES = [(64, 0), (0, 64), (64, 64), (128, 64), (192, 64), (64, 128)]

base = Image.open(T + "tijolos_tufo.png").convert("RGBA")
brick = base.crop((64, 64, 128, 128))
pol = Image.open(T + "tufo_polido.png").convert("RGBA").crop((64, 64, 128, 128))


def launcher(name, mouth):
    im = Image.new("RGBA", (256, 192))
    for i, (fx, fy) in enumerate(FACES):
        f = (brick if i != 2 else pol).copy()
        if i == 2:
            mouth(ImageDraw.Draw(f))
        im.paste(f, (fx, fy))
    im.save(T + name + ".png")


def arrow_mouth(d):
    d.rectangle([0, 0, 63, 63], outline=(186, 102, 58), width=4)
    d.rectangle([14, 14, 49, 49], fill=(52, 54, 50), outline=(40, 42, 38), width=2)
    d.ellipse([22, 22, 41, 41], fill=(14, 14, 16))
    d.ellipse([27, 27, 36, 36], fill=(4, 4, 6))
    for a, b in [(14, 14), (45, 14), (14, 45), (45, 45)]:
        d.rectangle([a, b, a + 4, b + 4], fill=(210, 128, 72))


def wind_mouth(d):
    d.rectangle([0, 0, 63, 63], outline=(186, 102, 58), width=4)
    d.ellipse([12, 12, 51, 51], fill=(46, 50, 58), outline=(120, 150, 200), width=3)
    for r, c in [(14, (150, 190, 240)), (9, (190, 220, 255)), (4, (235, 245, 255))]:
        d.arc([31.5 - r, 31.5 - r, 31.5 + r, 31.5 + r], 30, 300, fill=c, width=3)


launcher("lancador_flechas", arrow_mouth)
launcher("lancador_vento", wind_mouth)


def icon(name, draw):
    ic = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    draw(ImageDraw.Draw(ic))
    ic.save(I + name + ".png")


def charge(d):
    # bolinha de vento em espiral
    d.ellipse([5, 5, 26, 26], fill=(150, 190, 235), outline=(70, 100, 160))
    d.arc([8, 8, 23, 23], 0, 270, fill=(235, 245, 255), width=2)
    d.arc([12, 12, 19, 19], 90, 360, fill=(255, 255, 255), width=2)
    d.point([(9, 10), (21, 22)], fill=(255, 255, 255))


def rod(d):
    d.line([7, 25, 25, 7], fill=(60, 80, 120), width=5)
    d.line([7, 25, 25, 7], fill=(150, 190, 235), width=3)
    d.line([8, 23, 23, 8], fill=(225, 240, 255), width=1)
    for c in [(11, 21), (16, 16), (21, 11)]:
        d.ellipse([c[0] - 3, c[1] - 3, c[0] + 3, c[1] + 3], outline=(200, 225, 255))


def core(d):
    d.rectangle([7, 7, 24, 24], fill=(70, 72, 80), outline=(30, 30, 36))
    d.rectangle([9, 9, 22, 22], outline=(110, 112, 122))
    d.rectangle([13, 13, 18, 18], fill=(40, 42, 48))
    d.line([9, 9, 22, 22], fill=(56, 58, 64))
    d.line([22, 9, 9, 22], fill=(56, 58, 64))
    d.point([(11, 11), (12, 11), (11, 12)], fill=(170, 172, 182))


def hammer(d):
    d.line([8, 28, 19, 15], fill=(70, 46, 30), width=4)
    d.line([8, 28, 19, 15], fill=(140, 98, 60), width=2)
    d.polygon([(13, 8), (23, 2), (30, 13), (20, 19)], fill=(70, 72, 80), outline=(30, 30, 36))
    d.polygon([(15, 9), (22, 5), (27, 12), (20, 16)], fill=(108, 110, 120))
    d.line([16, 9, 22, 5], fill=(170, 172, 182))
    d.ellipse([18, 8, 22, 12], fill=(150, 190, 235))


icon("rajada_de_vento", charge)
icon("haste_de_vento", rod)
icon("nucleo_pesado", core)
icon("martelo_de_queda", hammer)
print("ok")
