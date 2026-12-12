# Premiers pas

Revel construit un site sans écrire de code : vous placez des éléments sur la page, vous les réglez dans les panneaux, puis vous publiez. Tout se fait sur votre ordinateur ; rien n'est envoyé ailleurs sans votre accord.

## Créer ou ouvrir un site

1. Sur l'accueil de Revel, choisissez **Nouveau site**.
2. Donnez-lui un nom et choisissez un modèle : **Vide**, ou l'un des modèles de Revel (vitrine, blog, boutique, portfolio…), écrits par calque, en clair et en sombre.
3. Revel ouvre l'**Éditeur**. Vos sites récents restent sur l'accueil.

La carte de chaque site montre une image de sa page d'accueil, reprise après chaque publication et chaque synchronisation. **Vignette** (clic droit sur la carte) choisit une couleur à la place, ou reprend l'image tout de suite.

À la première installation, Revel crée **Eyecandy Demo** dans le dossier des projets : un site de démonstration (animations au défilement, glisser, 3D, surimpressions, CMS) à ouvrir, démonter et réutiliser.

Un site Revel s'ouvre avec **Ouvrir un site**, ou en déposant son dossier sur l'accueil. Un site existant se reprend avec **Importer** :

- **Dossier** : un dossier de pages HTML (fait à la main, ou export du code de Webflow décompressé) ou un projet Eleventy. Chaque page garde son adresse ; l'en-tête et le pied communs vont dans un gabarit, les styles dans le panneau Styles. Export Webflow : ajoutez les fichiers CSV des collections (CMS › collection › Export) ou un jeton de l'API de Webflow pour reprendre les contenus du CMS.
- **Lien** : l'adresse d'un site en ligne (fait avec Framer, Webflow ou autre). Revel lit ses pages et copie ses images, polices et styles dans le dossier des projets ; les animations d'apparition deviennent des animations Revel.
- **Dépôt Git** : collez l'adresse d'un dépôt (`https://github.com/compte/site`, ou celle d'un dossier : `…/tree/main/docs`). Revel le copie dans le dossier des projets, historique compris, puis l'importe. Un site à construire (SvelteKit, Next, Astro, Hugo, Jekyll…) peut être construit par Revel (**Construire** : les outils nécessaires sont téléchargés une fois, puis gardés dans **Réglages › Outils de construction**) ; vous pouvez aussi importer son site publié ou le dossier produit par sa construction. Le dépôt de votre équipe dans un dossier partagé se choisit avec **Dossier…**.
- **Figma** : le lien du fichier (Partager › Copier le lien) et un jeton personnel (Figma › Settings › Security › Personal access tokens). Choisissez les cadres : chacun devient une page, le premier est l'accueil.
- **WordPress** : le fichier d'export (Outils › Exporter › Tout le contenu). Les articles deviennent une collection, les pages gardent leur adresse, les images sont copiées depuis le site.

À la fin, la boîte montre ce qui a été repris et les points à vérifier, puis ouvre le site dans l'éditeur.

**Dans un site ouvert** : **Pages › Importer des pages…** (clic droit dans le panneau, ou bouton en bas) reprend des pages d'un autre site Revel ou de fichiers HTML ; **Composants › Importer un composant…** reprend des composants d'un site Revel, d'un fichier de composant (`.revel-component`) ou de fichiers HTML (chaque fichier devient un composant). Ce qu'ils utilisent suit (composants, styles de leurs classes, variables, images et polices) ; rien n'est écrasé dans votre site : une adresse prise reçoit `-2`, un composant ou un fichier identique est réutilisé, une classe dont les styles diffèrent est renommée. Les pages HTML importées prennent le gabarit de votre site. Depuis un site Revel, la fenêtre liste aussi ses **collections** : en cocher une l'apporte avec ses contenus, ses champs et le gabarit de ses pages ; une collection que lisent les pages choisies vient avec elles (avec « Apporter ce que ces pages utilisent »). Un nom ou un dossier de collection déjà pris reçoit `_2`. **Exporter le composant…** (clic droit sur un composant) écrit un fichier de composant à partager. Une seule annulation défait tout l'import.

## L'éditeur

- **Au centre, le canevas** : la page telle qu'elle sera publiée. Un clic sélectionne un élément ; Maj+clic en ajoute un autre à la sélection.
- **À gauche** : **Pages** (pages du site et pages des collections) et **Ressources** (composants, médias, styles de texte et couleurs du site), puis **Calques** (l'arbre de la page) et **Insérer**. **Onglets de ressources séparés** (Paramètres de Revel › Éditeur, ou menu des panneaux) : composants, médias et styles dans trois onglets à eux ; l'onglet des fichiers s'appelle alors **Médias**.
- **À droite** : **Styles** (apparence de l'élément choisi) et **Effets** (animations et actions).
- **En haut** : les écrans (ordinateur, tablette, téléphone), le zoom, l'aperçu et **Publier**.

Les panneaux se déplacent : glissez un onglet vers une autre colonne ou sur le canevas pour en faire une fenêtre.

## Insérer des éléments

1. Sélectionnez l'endroit où ajouter (une section, un bloc).
2. Dans **Insérer**, double-cliquez sur un élément, ou glissez-le sur la page. Les outils moins courants d'un groupe sont derrière « N de plus » ; la recherche les trouve tous.
3. Les **sections prêtes** (accroche, avantages, questions fréquentes, formulaire…) ajoutent une section complète. Chaque calque du bloc a ses propres réglages, et ses textes prennent les styles de texte du site (Heading 2, Body…).

Pour déplacer un élément, glissez-le sur la page ou dans les **Calques**. Alt+glisser en fait une copie.

Les éléments d'un **Ticker**, d'un **Diaporama**, d'**Onglets** ou d'un menu se règlent dans **Styles** : **Ajouter une image** (ou un onglet, un lien), remplacer, ranger, retirer. Dans un **Accordéon**, choisir un volet fermé (ou un élément qu'il contient, dans les calques ou le canevas) l'ouvre dans le canevas le temps de la sélection, sans rien changer au site ; son contenu glisse à l'ouverture et à la fermeture sur le site publié.

- **Ticker** : un seul calque, un seul menu. Ses éléments sont des textes, des images ou des icônes, saisis sur place ; le **séparateur** (aucun, un texte ou une icône, et son écart) est posé par l'outil entre les éléments. **Modifier les éléments** et **Modifier le séparateur** les choisissent tous pour les styler d'un coup.
- **Horloge** : l'heure, la date, les deux, ou l'**année** seule (pour « © 2026 ») ; secondes, 12 h, **fuseau** (celui du visiteur ou d'une ville), langue, texte montré sans script.
- **Défilement de côté** (Insérer › Interactif) : ses éléments avancent de côté pendant que la page défile, l'élément restant épinglé ; direction, longueur, position épinglée, lissage, arrêt sur un élément, barre de progression, téléphones (même chose, balayage ou empilés).
- **Zone de glisser** (Insérer › Interactif) : chaque élément dedans se glisse, avec les réglages de la zone (axe, bord élastique, élan, collisions, retour au lâcher, premier plan, inclinaison au hasard). Un élément change un réglage pour lui seul dans **Effets › Glisser** ; les valeurs de la zone y sont en orange.

## Régler l'apparence

L'apparence se règle dans **Styles**, par **calque** : régler un élément ne change que lui.

1. Sélectionnez l'élément.
2. Réglez la disposition, l'espacement, la taille, le texte, le fond, la bordure, les effets.
3. Un libellé **bleu** est réglé sur ce calque ; un libellé **orange** est hérité (d'un écran plus large ou de l'état normal) ; un libellé **violet** vient du **style de texte** du calque. Cliquez sur un libellé pour voir d'où vient la valeur ou la retirer.

**Écrans** : choisissez la tablette ou le téléphone en haut ; ce que vous réglez alors ne vaut que pour cet écran et les plus petits.

**États** : le menu à côté du nom du calque règle le survol, l'appui, le focus, ou « Page actuelle » sur un lien ; il propose aussi les états des deux calques qui l'entourent (« Survol de Carte »). Le canevas montre l'état le temps du réglage. Les modèles de **Effets › Survol** et **Appui** s'écrivent dans ces états.

**Styles de texte** : réglages de texte partagés (police, taille par écran, interligne…). La rangée **Style de texte** en tête de **Texte** en applique un, en détache le calque (son apparence est gardée), met le style à jour avec les valeurs du calque, ou en crée un d'après le calque. Une valeur réglée sur le calque ne change que lui. **Paramètres › Styles › Styles de texte** les liste, les règle, les renomme, les duplique et les supprime ; la poignée d'une ligne les range par glisser. Les tailles montrent la valeur à chaque largeur d'écran (la formule au survol).

**Couleurs et thèmes** : dans un sélecteur de couleur, **+** ajoute la couleur aux couleurs du site. **Paramètres › Styles › Couleurs** liste les thèmes (clair, sombre, et ceux que vous ajoutez, un thème rose par exemple) avec leur luminance et leur contraste, puis chaque couleur avec une colonne par thème. **Nouveau thème** construit une palette d'après une teinte et une couleur principale ; cliquez sur une couleur pour l'ajuster. **Les visiteurs voient** choisit le thème de la première visite. L'outil **Sélecteur de thème** laisse les visiteurs choisir (bouton, menu ou icônes), et le bouton lune de la barre d'outils montre le site dans chaque thème. Les polices se gèrent dans **Paramètres › Styles › Polices**.

**Maçonnerie** : le bouton de la disposition en grille range les éléments de hauteurs différentes en colonnes, sans trous ; « Colonnes à tour de rôle » les place dans l'ordre, une colonne après l'autre.

**Classes (avancé)** : **Réglages › Éditeur › Classes** ramène les styles par classe, comme dans Webflow : tous les éléments de la même classe changent ensemble, et le panneau **Classes** les liste. À l'ouverture d'un site construit avec des classes, **Passer aux styles par calque** est proposé (le site publié reste le même ; une étape d'annulation) ; **Paramètres › Styles › Classes** le propose de nouveau, et **Regrouper les calques en classes** fait le chemin inverse. Quand une règle plus forte ailleurs l'emporte sur une valeur réglée sur la classe, une alerte orange apparaît à côté de son libellé : elle nomme cette règle et propose d'y aller ou d'y mettre votre valeur.

## Textes

- **Double-cliquez** sur un texte pour l'écrire sur la page. **Entrée** valide, **Maj+Entrée** passe à la ligne, **Échap** annule.
- Sélectionnez des mots : une barre propose **gras**, *italique*, **lien** et **span** (une partie du texte à styler à part).
- Le champ **Texte** en haut de **Styles** modifie aussi le texte de l'élément choisi.

## Images et médias

1. Ajoutez une **Image**, puis **Choisir une image** dans **Styles**.
2. Importez vos fichiers dans **Ressources › Médias** (glisser-déposer). Revel produit des images légères pour chaque écran.
3. Écrivez un **texte alternatif** : il décrit l'image aux personnes qui ne la voient pas.

Les **vidéos**, les **animations Lottie** (fichier `.json` ou `.lottie`) et les documents s'ajoutent de la même façon. Dans **Médias**, une vidéo montre une image du film et sa durée ; le bouton de lecture de sa vignette la lit sur place, sans le son. Sa fiche la lit avec le son (Espace pour lire ou mettre en pause, ← → pour avancer ou reculer de 5 secondes, boucle, plein écran) et donne sa durée, ses dimensions et son format.

**Au clic** (dans **Styles**, pour une image ou une vidéo) : **Agrandir** la montre en grand par-dessus la page, fermée par Échap, un clic à côté ou ×. Elle grandit depuis sa place (**Zoom**), apparaît en fondu ou d'un coup ; la couleur du fond est au choix ; **Galerie** permet aux visiteurs de parcourir les autres médias agrandis de la même section avec les flèches, les touches ← → ou un glissement, avec la légende (texte alternatif) et le rang (« 3 / 9 »). **Ouvrir le fichier** l'ouvre à sa plus grande taille dans un nouvel onglet ; **Lien** la met dans un lien dont vous réglez ensuite l'adresse. La même action se trouve dans **Interactions** ; l'**Aperçu** la montre. Une **Image révélée** montre une seconde image au survol (croquis puis œuvre finie) : en entier, jusqu'au pointeur ou autour de lui.

**Icônes** : dans **Styles**, **Bibliothèque** choisit d'où viennent les icônes : celles de Revel, Lucide, ou d'autres bibliothèques ajoutées dans les réglages de Revel › **Bibliothèques d'icônes** (Tabler, Phosphor, Heroicons, Feather en un clic, ou tout dépôt GitHub public de fichiers SVG). Cherchez par nom ; l'icône choisie est copiée dans votre site.

## Composants

Un composant est un morceau de page réutilisé partout (en-tête, pied de page, carte, service, outil). Clic droit sur un élément dans les calques › **Créer un composant**. Modifier le composant change toutes ses utilisations ; une utilisation peut avoir ses propres textes, images et liens (ses **propriétés**, dans **Styles**) et sa variante (survol, appui…). Dans le canevas du composant, des flèches relient la variante principale aux variantes prises par un geste ; **+ › Au clic…** crée une variante prise au clic sur le composant.

**Emplacement** : dans le composant, l'interrupteur **Emplacement du contenu** d'un élément (la liste des outils d'une carte, les points d'un service) permet à chaque utilisation d'y mettre son propre contenu. Sur la page, **Modifier ici** copie le contenu du composant dans l'utilisation pour le changer à cet endroit seulement ; **Revenir au contenu du composant** l'annule.

Le CMS sert aux contenus qui ont leur propre page (projets, articles) ; les blocs d'une page, même répétés (services, outils, classements), sont des composants placés sur la page.

## Contenus (CMS)

1. Ouvrez **CMS** en haut. Créez une **collection** (Projets, Actualités…) et ses **champs** (titre, date, image, texte riche…).
2. Ajoutez des **contenus** : chacun est un fichier du site, modifiable aussi avec Pages CMS.
3. Dans l'éditeur, ajoutez une **Liste de collection** : un élément par contenu. Sélectionnez un texte ou une image de la liste et reliez-le à un champ dans **Styles › Relié au contenu**.
4. Chaque contenu a sa **page**, faite d'un modèle commun créé avec la collection : réglez-le une fois pour tous depuis **Pages**.
5. Sur ce gabarit, **Insérer › CMS › Précédent / Suivant** pose un lien vers le contenu avant ou après la page, avec son titre : choisir **Précédent** ou **Suivant**, et si le dernier mène au premier (**Boucle**). **Ordre** est l'ordre de la collection.

Une liste longue peut n'**afficher d'abord** que quelques contenus (réglage de la liste) : la suite apparaît quand le visiteur arrive en bas.

Une liste se filtre par un champ : **Filtre**, puis **Est** (valeur exacte) ou **Contient**, puis la valeur. Les champs avancés (**Code**, **Groupe de champs**, **Blocs**) sont sous **Avancé** dans le menu d'ajout d'un champ.

Une date reliée s'écrit comme vous le voulez (16 octobre 2026, 16.10.2026…) ; un élément peut n'être affiché que si un champ est rempli.

Champs **Couleur** (pastille ou code hexadécimal), **Lien** (adresse, texte, nouvel onglet) et **Galerie** (plusieurs images) : écrits sous une forme que Pages CMS lit aussi. Un champ Lien relié à la page devient un lien.

## Animations et actions

- **Effets › Animations** : choisissez un moment (apparition, texte, survol, appui, boucle, défilement), puis une animation. Réglez la durée et le délai ; le bouton ▶ la rejoue.
- **Courbe** : une courbe prête, une courbe libre (poignées ou quatre nombres) ou un **ressort** (temps et rebond, la durée vient du ressort).
- **Défilement › Libre** : chaque propriété (opacité, échelle, X, Y, rotation, flou) va d'une valeur à une autre pendant le défilement, en suivant l'élément, sa section ou la page ; X et Y se règlent en pixels ou en pourcentage de la taille de l'élément (tapez `%`, par exemple `-75%`) ; **Lissage** adoucit, **Vitesse** fait défiler plus lentement ou plus vite que la page.
- **Glisser** : **Zone** (conteneur, section ou page) où l'élément reste, **bord élastique**, **revient à sa place** au lâcher. Dans une **Zone de glisser**, les réglages de la zone sont en orange.
- **Effets › Actions** : un appui, un survol ou le défilement agit sur un élément (ouvrir un menu, rendre l'en-tête opaque, fermer un bandeau).
- **Ouvrir en surimpression** : l'élément visé s'ouvre au-dessus de la page, au centre (fenêtre, formulaire) ou à côté de ce qu'on appuie (menu, info-bulle), avec un fond, une animation, fermé par Échap, par un clic à côté ou par un bouton réglé sur **Fermer la surimpression**. **Texte une fois ouvert** et **Icône une fois ouvert** changent le bouton tant que la surimpression est ouverte (Menu → Fermer, ☰ → ✕).
- **Copier l'adresse de la page** : **Texte copié** (« Lien copié ») remplace un instant le texte du bouton.
- **Paramètres › Général › Transition entre les pages** : fondu ou glissement d'une page à l'autre.
- **Paramètres › Général › Défilement doux** : la page, ou la colonne sous le pointeur, glisse vers sa destination à la molette.
- **Insérer › Barre de progression** : se remplit avec le défilement de la colonne qui la contient, ou de la page (réglage « Suit »).
- **Suit la section affichée** (élément qui contient des liens vers des sections de la page) : le lien de la section en cours de lecture prend l'état « Actif ».
- Une action peut viser **l'élément d'une classe qui contient** celui qu'on appuie : chaque carte d'une liste s'ouvre seule.

## Langues

**Localisation** ajoute une langue au site. Les textes se traduisent à la main ou automatiquement, sur votre ordinateur (langue téléchargée dans **Réglages › Traduction automatique**). Une traduction automatique est marquée en violet tant qu'elle n'est pas relue. L'onglet **Données** liste les informations du site et les menus (adresse, libellés des liens…) : une fois traduites, elles servent partout où le même texte apparaît.

## Publier

**Paramètres › Général** : le nom, la description, l'adresse et la langue du site s'écrivent là, une seule fois. Les **Informations du site** et le **Référencement** les reprennent (bouton de lien pour revenir au champ) ; **Nom du site dans les titres** l'ajoute au titre des pages. **Paramètres › SEO › Aperçu** montre comment une page apparaît dans Google (ordinateur ou téléphone) et quand son lien est partagé ; le titre, la description et l'image de partage propres à une page sont dans ses **réglages de page**, avec leur longueur (orange au-delà de ce que Google montre). Le **Code personnalisé** ajouté à toutes les pages est aussi dans Général. Les liens d'un menu se modifient dans **Paramètres › Navigation** ou directement dans **Styles**, la barre de navigation sélectionnée.

1. **Paramètres › Publication** : ajoutez un hébergement (OVHcloud, o2switch, Infomaniak, Hostinger, IONOS, tout hébergeur SFTP, ou GitHub Pages). Revel guide chaque étape.
2. **Publier** en haut à droite envoie les pages modifiées. Une version de test peut précéder le site public.

   GitHub Pages sur la branche qui contient les sources du site (une seule branche) : le site va dans son dossier `docs` et les sources restent ; GitHub Pages est réglé pour servir `/docs`.
3. **Aperçu** ouvre le site tel qu'il sera publié, animations et liens compris.

## Annuler et versions

- **Ctrl+Z** annule, **Ctrl+Maj+Z** rétablit.
- **Paramètres › Versions** garde l'historique du site : enregistrez une version, comparez, revenez en arrière. Le détail d'une version dit en clair ce qui a changé (textes d'une page, style de texte, couleur, contenus, médias) ; fichiers et lignes sont sous **Détails techniques**.

## Travailler à plusieurs

- **Paramètres › Versions › Travail à plusieurs** : choisissez **Dossier partagé** (un dossier du réseau de l'équipe, NAS ou serveur : sans compte) ou **Dépôt en ligne** (GitHub, GitLab : utilisable partout). La fenêtre d'activation compare les deux.
- Chacun travaille sur sa copie du site puis clique **Synchroniser** : les versions des autres arrivent, les siennes partent. Les modifications faites à des endroits différents se combinent.
- Un même endroit modifié par deux personnes : choisissez **Ma version** ou **Version reçue** pour chacun, puis **Appliquer**.
- Les autres ouvrent le site avec **Importer › Dépôt Git**, en collant l'adresse copiée ou avec **Dossier…**. **Réglages › Comptes › Votre nom** inscrit le nom de chacun sur ses versions.
- Dépôt en ligne : chacun a son propre compte GitHub, invité au dépôt (Settings › Collaborators) ; GitHub interdit de partager un compte.

## Mises à jour de Revel

- À chaque lancement, Revel cherche une version plus récente ; un bouton **Version x.y.z** apparaît alors en haut à droite.
- **Réglages › Mises à jour** l'installe et relance Revel. Chaque version est vérifiée par sa signature avant d'être installée.
- **Recevoir les préversions** propose aussi les versions d'essai, publiées avant la version stable.

## Raccourcis utiles

Les touches se changent dans **Réglages › Raccourcis**.

| Action | Raccourci |
|---|---|
| Rechercher une commande | Ctrl+K |
| Annuler, rétablir | Ctrl+Z, Ctrl+Maj+Z |
| Dupliquer, supprimer | Ctrl+D, Suppr |
| Élément parent, enfant | Maj+Entrée, Entrée |
| Envelopper dans un bloc | Ctrl+G |
| Zoom ajusté, 100 % | Maj+1, Maj+0 |
| Masquer les panneaux | Ctrl+\ |

La liste complète est dans le menu **?** de la barre de l'éditeur.
