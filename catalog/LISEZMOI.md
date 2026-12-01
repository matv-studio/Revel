# Catalogue des modèles de Revel (D-214)

Revel lit ce dossier en ligne (`raw.githubusercontent.com/matv-studio/Revel/HEAD/catalog/`) et en garde
une copie sur l'ordinateur : un modèle ajouté, changé ou retiré ici arrive chez les utilisateurs sans
nouvelle version de Revel (D-194).

- Un modèle = un dossier `<id>/` : `site.revel.json` (document Revel, styles par calque, textes dans les
  deux langues `[[français||English]]`), `template.json` (nom, catégorie, description, vignette, polices),
  `files/` (contenus d'exemple). `photos.json` : photos des modèles.
- Produit par `revel templates-compile templates catalog` depuis les sources de `../templates/` ;
  retouche directe possible, puis `revel templates-index catalog` (un essai contrôle l'index).
- Classes activées dans Revel : le modèle passe aux classes à la création (calques aux mêmes valeurs
  regroupés).
