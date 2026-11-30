#!/usr/bin/env python3
"""Icônes de l'application et images des installateurs, produites depuis les deux logos de Revel
(`apps/revel-app/logo/revel-sombre.svg` et `revel-clair.svg`, fournis par l'utilisateur le 30/11/2026).

Version claire partout (charte des apps, section 5) :
- Icône du système : rendue à chaque taille (pas de réduction d'une grande image : les petites tailles
  restent nettes) ; Windows et Linux à pleine taille, macOS sur le gabarit d'Apple (824 px sur 1024).
- Installateur Windows : bandeau du haut et colonne de gauche (logo et nom).
- Interface : marque de la barre du haut (claire, ou sombre si choisie dans Paramètres) et icône de
  l'onglet.

Usage : python3 tools/app-icons.py   (rsvg-convert et Pillow requis)
"""
import io
import pathlib
import subprocess

from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT / 'apps/revel-app'
UI = ROOT / 'apps/revel-ui'
SRC = {'sombre': APP / 'logo/revel-sombre.svg', 'clair': APP / 'logo/revel-clair.svg'}


def render(which, size):
    png = subprocess.run(['rsvg-convert', '-w', str(size), '-h', str(size), str(SRC[which])],
                         check=True, capture_output=True).stdout
    return Image.open(io.BytesIO(png)).convert('RGBA')


ICON = 'clair'


def mac(size):
    # Gabarit d'Apple : support de 824 px sur 1024 (le logo occupe 96 % de son canevas, ombre comprise).
    canvas = Image.new('RGBA', (size, size), (0, 0, 0, 0))
    inner = round(size * 824 / 1024 / 0.96)
    canvas.alpha_composite(render(ICON, inner), ((size - inner) // 2, (size - inner) // 2))
    return canvas


def icons():
    render(ICON, 1024).save(APP / 'app-icon.png', optimize=True)
    for name, size in [('32x32', 32), ('64x64', 64), ('128x128', 128), ('128x128@2x', 256), ('icon', 512)]:
        render(ICON, size).save(APP / f'icons/{name}.png', optimize=True)
    ico = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
    imgs = [render(ICON, s) for s in ico]
    imgs[-1].save(APP / 'icons/icon.ico', format='ICO', sizes=[(s, s) for s in ico], append_images=imgs[:-1])
    icns = [16, 32, 64, 128, 256, 512, 1024]
    big = [mac(s) for s in icns]
    big[-1].save(APP / 'icons/icon.icns', format='ICNS', append_images=big[:-1])


def installer():
    font = ImageFont.truetype(str(UI / 'fonts/geist-latin-wght-normal.woff2'), 24)
    font.set_variation_by_axes([600])
    # Colonne de gauche (164 × 314) : fond sombre, logo, nom.
    side = Image.new('RGBA', (164, 314), (20, 20, 20, 255))
    logo = render(ICON, 82)
    side.alpha_composite(logo, ((164 - 82) // 2, 92))
    d = ImageDraw.Draw(side)
    w = d.textlength('Revel', font=font)
    d.text(((164 - w) / 2, 196), 'Revel', font=font, fill=(250, 250, 250, 255))
    side.convert('RGB').save(APP / 'windows/installer-sidebar.bmp')
    # Bandeau du haut (150 × 57) : fond blanc, logo à droite.
    head = Image.new('RGBA', (150, 57), (255, 255, 255, 255))
    head.alpha_composite(render(ICON, 42), (99, 7))
    head.convert('RGB').save(APP / 'windows/installer-header.bmp')


def interface():
    (UI / 'brand').mkdir(exist_ok=True)
    for which in SRC:
        # Marque de la barre du haut et vignette du réglage (24 px affichés, jusqu'à 4 × la densité).
        render(which, 96).save(UI / f'brand/revel-{which}.png', optimize=True)
    render(ICON, 32).save(UI / 'brand/favicon-clair.png', optimize=True)


if __name__ == '__main__':
    icons()
    installer()
    interface()
    print('icônes, installateur et interface produits')
