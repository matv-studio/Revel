# Sources des modèles de site de Revel

Ce dossier contient les **sources** des modèles (Nunjucks et feuilles de style, en classes). Depuis D-214,
Revel lit le catalogue **compilé** `../catalog/` : chaque modèle y est un document Revel écrit par calque
(`site.revel.json`), dans les deux langues (`[[français||English]]`), passé aux classes à la création
seulement si les classes sont activées. Ce dossier reste lu par les versions de Revel d'avant 0.9.

- Après un changement ici : `revel templates-compile templates catalog` (sources construites dans les deux
  langues, mises à plat, passées aux calques, couleurs et tailles répétées en variables), puis
  `revel templates-index templates` pour les anciennes versions.
- Un modèle peut aussi se retoucher directement dans `catalog/<id>/site.revel.json` (ouvert dans Revel) ;
  refaire alors `revel templates-index catalog`. Une compilation suivante écrase cette retouche.

- Un modèle = un dossier `<identifiant>/` (`template.json`, `site.css`, `pages/`, `components/`, `layouts/`,
  `files/`). `_kit/` : composants et styles communs. `photos.json` : photos des modèles.
- Textes en deux langues : `[[français||English]]`.
- **Après tout changement** : `revel templates-index templates` refait `index.json` (liste des fichiers et
  révision). Sans cela l'application ne voit pas le changement ; un essai de `revel-core` le contrôle.
- Retirer un modèle : supprimer son dossier, refaire l'index.
- Essayer un dossier local : variable d'environnement `REVEL_TEMPLATES_DIR`.
