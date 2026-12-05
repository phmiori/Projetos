"""Texturas da fase 4, parte 2: a estante com nichos (tábuas com 6 nichos escuros na frente; os livros são caixas
desenhadas pelo jogo) e os ícones da sacola, do papel e do livro. Rode na pasta do jogo:
python rust/ferramentas/gerar-sacola-estante.py
"""
from PIL import Image, ImageDraw

T = "textures/"
I = T + "itens/"

im = Image.open(T + "tabuas.png").convert("RGBA")
front = im.crop((64, 64, 128, 128))
d = ImageDraw.Draw(front)
d.rectangle([0, 0, 63, 63], outline=(92, 62, 34))
d.rectangle([1, 1, 62, 62], outline=(92, 62, 34))
# 2 fileiras de 3 nichos: em 1/16 do bloco, x 1-5, 6-10, 11-15 (4 de largura, 1 de divisória); y (de baixo) 9-15 e 1-7
for col in range(3):
    for top, bottom in [(4, 28), (36, 60)]:
        x0 = (col * 5 + 1) * 4
        d.rectangle([x0, top, x0 + 15, bottom - 1], fill=(48, 30, 16))
        d.rectangle([x0, top, x0 + 15, top + 3], fill=(30, 18, 10))  # sombra em cima
        d.rectangle([x0, bottom - 2, x0 + 15, bottom - 1], fill=(122, 86, 50))  # prateleira
im.paste(front, (64, 64))
# as tábuas de cima e de baixo com uma borda mais escura, como um móvel
for fx, fy in [(64, 0), (64, 128)]:
    face = im.crop((fx, fy, fx + 64, fy + 64))
    ImageDraw.Draw(face).rectangle([0, 0, 63, 63], outline=(92, 62, 34), width=3)
    im.paste(face, (fx, fy))
im.save(T + "estante_nichos.png")


def icon(name, draw):
    ic = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    draw(ImageDraw.Draw(ic))
    ic.save(I + name + ".png")


def bag(d):
    d.ellipse([5, 10, 27, 30], fill=(150, 96, 52), outline=(86, 52, 26))
    d.ellipse([9, 14, 19, 22], fill=(176, 118, 68))
    d.polygon([(11, 11), (21, 11), (24, 5), (8, 5)], fill=(150, 96, 52), outline=(86, 52, 26))
    d.line([10, 10, 22, 10], fill=(240, 232, 220), width=2)  # o cordão
    d.line([22, 10, 26, 14], fill=(240, 232, 220), width=1)


def paper(d):
    d.polygon([(7, 4), (24, 4), (26, 28), (6, 28)], fill=(244, 240, 226), outline=(180, 172, 150))
    for y in range(9, 26, 4):
        d.line([10, y, 22, y], fill=(200, 194, 176))


def book(d):
    d.rectangle([6, 5, 26, 27], fill=(150, 40, 36), outline=(84, 20, 18))
    d.rectangle([8, 24, 26, 27], fill=(240, 234, 218))  # as folhas
    d.rectangle([6, 5, 9, 27], fill=(110, 28, 26))  # a lombada
    d.rectangle([13, 10, 22, 13], fill=(226, 176, 64))  # o título dourado


icon("sacola", bag)
icon("papel", paper)
icon("livro", book)
print("ok")
