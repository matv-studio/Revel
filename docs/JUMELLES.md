# Fonctions jumelles (règle du 13/12/2026, après D-231)

Une même fonction de l'interface existe souvent sur plusieurs sortes de nœuds. Un réglage ajouté ou
changé sur l'une est cherché sur toutes les autres, dans le même lot, et chaque ligne a son essai.
Tenir ce tableau à jour à chaque nouvelle sorte ou nouvelle fonction.

| Fonction | Sortes de nœuds | Essais |
|---|---|---|
| Valeur reliée montrée en clair (jamais `{{ … }}`), écrite là où elle est rangée (D-229, D-231) | image écrite (`src`, `alt`), image optimisée (`src`, `alt`), vidéo (`src`, `poster`), son (`src`), cadre intégré (`src`, attribut calculé), lien (`href`), attributs, lecteur vidéo (`data-revel-video`), média au survol, Lottie (`data-lottie`), modèle 3D (`data-model`, `data-model-poster`), image de fond (outil « Champ CMS »), textes (champ Text) | `sweep-e2e.mjs` (une ligne par sorte), `values-e2e.mjs` |
| Vignette des médias à la place d'un champ d'adresse (charte § 6) | image écrite, image optimisée, vidéo (source et image d'attente), lecteur vidéo relié | `parity-e2e.mjs`, `values-e2e.mjs`, `sweep-e2e.mjs` |
| Éclair « optimisée » (D-226) | image écrite, image optimisée, fichier des médias ; `<picture>` écrit : exception (sources de l'auteur) | `parity-e2e.mjs`, `editor-e2e.mjs` |
| Cadrage sans perte (D-180) | image écrite, image optimisée | `parity-e2e.mjs` |
| Au clic : agrandir, ouvrir le fichier, lien (D-222) | image écrite, image optimisée, vidéo | `d222-e2e`, `parity-e2e.mjs` |
| Allure du lecteur (D-230, D-231) | lecteur à couverture, vidéo de la page (commandes montrées) ; à voir : vidéo agrandie dans la visionneuse | `runtime-e2e.mjs`, `values-e2e.mjs` |
| Outil « Champ CMS » (forme, champ) | texte, lien, image écrite, image optimisée, vidéo, son, image de fond | `values-e2e.mjs`, `sweep-e2e.mjs` |
| Sélection dans le canevas d'un clic | tout élément ; vidéo et son à commandes, cadre intégré, objet (commandes et cadres sans effet dans le canevas, 13/12/2026) | `sweep-e2e.mjs` (« choisi ») |
| Mise en forme de lettres (D-233 : taille, police, graisse, couleur, interlettrage, casse, surlignage, gras, italique, souligné, barré, exposant, indice, lien, style de texte, effacer) | texte de la page (nœud texte) et texte déjà mis en forme (élément d'un bloc) ; barre du canevas, panneau Styles (portée « Sélection »), champ Texte (gras, italique, souligné, barré, effacer), MCP (`set_text` `parts`) ; texte riche des données : gras, italique, liens seulement ; autre langue : sans parties | `text-e2e.mjs`, `editor-e2e.mjs` (« mise en forme »), `revel-edit` `parties_mises_en_forme` |
| Référence simple : contenu désigné lu par une liste (D-245) | liste dans un composant (propriété texte ou liste qui désigne une collection), liste dans une liste (champ référence simple du contenu), propriété d'une utilisation reliée au champ (aperçu : titre désigné) | `refs-e2e.mjs`, `revel-edit` `reference_simple_dans_un_composant` |
| Étiquettes d'un contenu filtré, « Add tag if » (D-246) | élément d'une liste (champs du contenu : liste, valeur seule, oui/non), élément d'un composant (propriétés liste, texte, oui/non) | `refs-e2e.mjs`, `revel-edit` `etiquettes_ajoutees_si` |
| Fondu et points du diaporama (D-244, D-247) | diaporama d'un site importé (piste placée plus bas), carrousel et diaporama ajoutés par Revel (feuilles de base qui laissent la main aux variables `--rv-dot*`) | `refs-e2e.mjs`, `revel-render` `toolcss` |
