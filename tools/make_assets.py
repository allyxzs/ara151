
#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (PIL) refletindo a UI escura."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BG, CARD, ROXO, CLARO, SUAVE = (7, 3, 15), (26, 16, 44), (168, 85, 247), (243, 232, 255), (205, 184, 232)
FB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FR = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
NOMES = ["Dó", "Ré", "Mi", "Fá", "Sol", "Lá", "Si"] * 2


def fonte(tam, bold=False):
    return ImageFont.truetype(FB if bold else FR, tam)


def piano(d, x0, y0, largura, altura, tocando=4):
    n = 14
    w = largura / n
    for i in range(n):
        x = x0 + i * w
        cor = (192, 132, 252) if i == tocando else (244, 240, 252)
        d.rounded_rectangle([x + 1, y0, x + w - 1, y0 + altura], 8, fill=cor)
        d.text((x + w / 2 - 14, y0 + altura - 34), NOMES[i], font=fonte(16, True), fill=(59, 7, 100))
    for i in range(n - 1):
        if NOMES[i] in ("Mi", "Si"):
            continue
        x = x0 + (i + 1) * w
        d.rounded_rectangle([x - w * 0.3, y0, x + w * 0.3, y0 + altura * 0.62], 6, fill=(16, 8, 30))


def cena(tocando=4, nota="Sol4 · 392,0 Hz"):
    img = Image.new("RGB", (1280, 800), BG)
    d = ImageDraw.Draw(img, "RGBA")
    for r in range(420, 0, -30):
        d.ellipse([1280 - r, -r // 2, 1280 + r, r], fill=(168, 85, 247, 8))
    d.text((48, 36), "ARA 151 · Música do Zero", font=fonte(30, True), fill=CLARO)
    for i, pill in enumerate(["Piano", "Ouvido", "Ritmo"]):
        x = 880 + i * 122
        d.rounded_rectangle([x, 32, x + 110, 76], 22, fill=ROXO if i == 0 else (36, 22, 58))
        d.text((x + 24, 43), pill, font=fonte(17, i == 0), fill=(22, 6, 38) if i == 0 else CLARO)
    d.rounded_rectangle([48, 104, 1232, 560], 30, fill=CARD, outline=(255, 255, 255, 36))
    d.text((84, 132), "Toque. Ouça. ", font=fonte(46, True), fill=CLARO)
    d.text((84 + 330, 132), "Entenda.", font=fonte(46, True), fill=(192, 132, 252))
    d.text((84, 196), "Ritmo, notas e ouvido musical para quem está começando do zero.",
           font=fonte(19), fill=SUAVE)
    piano(d, 84, 252, 1112, 220, tocando)
    d.rounded_rectangle([84, 492, 330, 540], 24, fill=ROXO)
    d.text((112, 503), "▶ Tocar a escala", font=fonte(18, True), fill=(22, 6, 38))
    d.rounded_rectangle([352, 492, 620, 540], 24, fill=(168, 85, 247, 40))
    d.text((378, 503), nota, font=fonte(18), fill=(216, 180, 254))
    for i, (titulo, valor) in enumerate([("Treino", "Dó maior · 90 BPM"),
                                          ("Ritmo", "1 tempo = 666 ms"),
                                          ("Ouvido", "que intervalo é esse?")]):
        x = 48 + i * 400
        d.rounded_rectangle([x, 588, x + 384, 752], 26, fill=CARD, outline=(255, 255, 255, 36))
        d.text((x + 32, 616), titulo, font=fonte(24, True), fill=CLARO)
        d.text((x + 32, 664), valor, font=fonte(20), fill=(216, 180, 254))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena().save(os.path.join(RAIZ, "assets", "print.png"))
    notas = [("Dó4 · 261,6 Hz", 0), ("Ré4 · 293,7 Hz", 1), ("Mi4 · 329,6 Hz", 2),
             ("Fá4 · 349,2 Hz", 3), ("Sol4 · 392,0 Hz", 4), ("Lá4 · 440,0 Hz", 5),
             ("Si4 · 493,9 Hz", 6), ("Dó5 · 523,3 Hz", 7)]
    quadros = [cena(t, n).resize((960, 600)) for n, t in notas]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=480, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
