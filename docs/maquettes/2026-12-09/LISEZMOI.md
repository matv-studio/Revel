# Maquettes du 09/12/2026 — outils d'Eyecandy, repère des composants, référencement (D-216, à valider)

Interface réelle retouchée dans la page avant capture (`tools/maquettes/lot-d216.mjs`), site Eyecandy
(modèle, anglais) et copie du portfolio MATV. Captures en thème sombre et clair (`-dark`, `-light`).

| Capture | Objet | À valider |
|---|---|---|
| `ticker-1` | **Ticker** en un seul menu | Calque « Ticker » replié (aperçu des textes), plus de sous-calques à ouvrir ; liste des éléments (texte, image, icône) avec saisie sur place ; **séparateur** posé par l'outil entre les éléments (aucun, texte ou icône, écart), sans calque ; « Edit items » et « Edit separator » choisissent tous les éléments (style commun) ; champ Text du conteneur retiré. |
| `clock-2`, `clock-2b` | **Clock** | Calque nommé « Clock » avec son icône et son réglage en aperçu ; valeur actuelle en tête ; Shows : Time, Date, Both, **Year** (année seule, pour « © 2026 ») ; secondes, 12 h ; **fuseau** (celui du visiteur ou une ville) ; langue ; texte sans script. |
| `hscroll-3` | Nouvel outil **Horizontal scroll** (Insert › Interactive) | Un seul calque à la place des quatre (section de 460vh, cadre collant, fenêtre et piste à défilement personnalisé) ; direction, longueur (largeur du contenu ou hauteur choisie), position épinglée, lissage, arrêt sur les éléments, barre de progression, téléphones (même, balayage, empilés), écart. |
| `dragzone-4`, `dragzone-4b` | Nouvel outil **Drag zone** (Insert › Interactive) | Zone qui règle le glisser de tous ses éléments (axe, bord élastique, élan, collisions, retour, premier plan, inclinaison au hasard) ; liste des éléments ; un élément ajouté hérite des réglages ; dans Effects › Drag d'un élément, valeurs héritées en orange, changeables sur lui (bleu). |
| `specimen-5` | **Tabs** (spécimen de mouvement) | Calques nommés d'après leur rôle : « Tab bar », « Panel · Appear »… ; un cadre sans nom prend le texte de son premier texte (« Tile · pop »). |
| `component-6`, `component-6b` | **Repère des composants** | Chaque utilisation a un champ **Label** (vide : les variables choisies dans le composant, « Four moments. ») montré à côté du nom dans Layers ; dans le composant, « Label from » (une ou plusieurs variables) ; un composant sans variable (Contact) a aussi son Label. |
| `seo-7`, `seo-7b` | Référencement d'une page | Longueur du titre et de la description (orange au-delà de ce que Google montre) ; image de partage en vignette (héritée du site en orange), plus de champ d'adresse à exemple trompeur ; aperçu **Google** fidèle (icône, nom du site, adresse, titre, description ; ordinateur ou téléphone) ou **lien partagé** (image 1,91:1, domaine, titre, description). |
| `seo-8` | Paramètres › SEO | Partie **Preview** en tête : page choisie, aperçu Google et lien partagé côte à côte, « Edit in page settings ». |
| `tabs-9`, `tabs-9b` | Paramètres de Revel › Editor | Interrupteur **Separate asset tabs** (le même réglage que « Individual assets » du menu des panneaux, pas un second) ; séparé, l'onglet des fichiers s'appelle **Media**. |
| `delete-10` | Suppression d'un site sans corbeille | Disque sans corbeille (clé USB, dossier réseau) : Cancel, Show folder, **Delete permanently** (rouge) ; explication en info-bulle du titre. Le cas « fichier ouvert ailleurs » est corrigé sans maquette (message d'erreur, D-216). |
