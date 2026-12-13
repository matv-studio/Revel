# Maquettes du 13/12/2026 : édition du texte (validées le 13/12/2026, D-233)

Script : `tools/maquettes/lot-104-texte.mjs` (site Blog, titre de l'accueil).

1. `texte-1` — Canevas : lettres choisies dans un texte, barre de mise en forme au-dessus : style de
   texte, police, graisse, taille, couleur | gras, italique, souligné, lien | plus. Valeur réglée sur la
   sélection en bleu (charte § 3). Barre aux couleurs du thème de l'interface (avant : noire, quatre boutons).
2. `texte-2` — Menu « Plus » : interlettrage, casse, exposant / indice, surlignage ; barré ; « Make a
   text style… » ; « Clear formatting » (rouge, en dernier).
3. `texte-3` — Panneau Styles pendant la modification : ligne « Selection “stories” × » sous le nom du
   calque (Échap ou × : retour au calque entier) ; champ Text mis en forme avec sa barre et le nombre de
   lettres choisies ; seule la section Texte reste (réglages de bloc grisés) ; « Clear formatting »,
   « Make a text style ».
4. `texte-4` — Sélection qui couvre des parties différentes : « Mixed » (barre et panneau), taille vide,
   pastille de couleur coupée en deux.
5. `texte-5` — Calque choisi, hors modification : le champ Text montre la mise en forme réelle (plus de
   texte brut) ; la barre du champ paraît au focus.

Rangement prévu : une partie mise en forme est un `<span>` (ou `<strong>`, `<em>`) qui porte ses propres
réglages (styles par calque) ; il n'apparaît pas comme calque séparé ; « Clear formatting » le retire.
