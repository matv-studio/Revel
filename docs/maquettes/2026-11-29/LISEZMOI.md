# Maquettes validées : styles par calque, styles du site, thèmes (Revel, 29/11/2026)

Source : audit 1.0 (§ 3, § 10.1, P4), décision D-207 de `docs/DECISIONS.md`. Captures en anglais, thème
sombre, faites dans l'interface réelle sur un site du modèle Vitrine. Validées par l'utilisateur le 29/11.

## Styles par calque

- `calques-1-etats.png` : état du calque (Default, Hover, Pressed, Keyboard focus, Disabled ; Current page
  sur un lien) à droite de son nom dans Styles, sans les classes. **Exigence** : fonctionner avec
  Interactions, les composants et tout ce qui change un état (fonction cassée auparavant).
- `calques-2-survol.png` : bouton au survol, valeurs propres au calque, état montré dans le canevas ;
  « CSS code (advanced) » retiré sans les classes.
- `calques-3-style-de-texte.png`, `calques-4-style-de-texte-menu.png` : rangée « Text style » en tête de
  Texte (détacher, valeurs du style en couleur « réglé ») ; menu des styles du site avec tailles par point
  de rupture, « New text style from this layer… », « Manage text styles… ».
- `calques-5-styles-du-site.png` : édition d'un style de texte dans Styles (cible « Text style · Body
  large », nombre de calques). **Emplacement retenu** : Settings › Styles (pas d'onglet à gauche).
- `calques-6-conversion-vers-calques.png`, `calques-7-conversion-vers-classes.png` : conversions classes ↔
  calques (une étape d'annulation, site publié comparé).
- `calques-8-cible-par-calque.png` : cible d'une action choisie parmi les calques par leur nom.

## Settings › Styles (rubrique sous General)

- `styles-9-settings-text-styles.png` : styles de texte (aperçu, tailles par point de rupture, calques ;
  ligne dépliée pour l'édition).
- `styles-12-settings-themes.png` : Colors avec une sous-partie « Themes » (bande de couleurs, luminance,
  contraste, quand les visiteurs le voient ; « New theme » ; « Visitors see ») puis le tableau des couleurs,
  une colonne par thème. **« Sizes » masqué** (aucun site n'en avait).
- `styles-13-theme-new.png` : nouveau thème (nom, départ clair ou sombre, teinte, intensité, couleur
  principale, luminance, palette calculée, aperçu, contrastes). **Condition de validation** : cliquer une
  couleur de la palette l'édite, une par une.
- `styles-14-theme-switch.png` : l'outil « Light / dark switch » devient un sélecteur de thème (bouton,
  menu ou icônes ; thèmes proposés ; noms ; choix gardé).

## Décisions de l'utilisateur (29/11)

1. Styles de texte, couleurs, polices dans Settings › Styles (rubrique à part entière sous General).
2. Changer une valeur d'un calque qui suit un style de texte ne change que ce calque ; le menu propose
   « Update <style> with these values ».
3. Préréglages d'Interactions › Survol et Appui gardés comme raccourcis écrits dans l'état du calque.
4. Conversion vers les calques proposée une fois à l'ouverture d'un site à classes quand les classes sont
   désactivées dans les réglages de Revel, et toujours dans les réglages.
