# Maquettes du 14/12/2026 : outil « Search » (1 à 4 validées le 14/12/2026, 5 écartée ; D-237)

Script : `tools/maquettes/lot-105-recherche.mjs` (site du modèle Docs, styles par calque). Demande de
l'utilisateur (13/12) : « la barre de recherche faite en un outil pour la prochaine version de Revel
avec les réglages qu'il lui faut (recherche dans la page, dans le site, dans une collection, boutons de
filtres pouvant être associés et changement de style etc.) ».

Repères pris chez les outils du domaine : Framer (composant Search : fenêtre « Quick menu », portée
limitée à un chemin ou une collection, index construit à la publication), Webflow (page exclue de la
recherche du site depuis ses réglages, titre et description repris dans les résultats), Pagefind (index
statique, sous-résultats par titre de section, filtres avec comptes).

1. `recherche-1` — Insertion › Interactive › **Search** (info-bulle) ; champ posé sous le sous-titre ;
   réglages, portée **Site** : pages (tout le site, une collection, une adresse), contenu lu (titres,
   intertitres, texte, descriptions, textes alternatifs), nombre de résultats, lettres avant les
   premiers résultats, sections (sous-résultats vers l'intertitre), extrait, regroupement par section,
   **boutons de filtres** (valeurs d'un champ, ou un groupe « List filters » déjà sur la page),
   raccourci (aucun, `/`, Ctrl K), mots gardés dans l'adresse (`?q=`), textes (traduits dans
   Localization), **aperçu** : mots tapés dans le canevas pour voir de vrais résultats.
2. `recherche-2` — Portée **List** : la liste du CMS de la page est filtrée pendant la frappe (cartes
   masquées), mots surlignés, boutons « List filters » associés (mots ET bouton, ou mots OU bouton),
   comptes sur les boutons.
3. `recherche-3` — Portée **This page** : comme Ctrl F, mots surlignés, compteur et précédent / suivant
   (Entrée, Maj Entrée), zone cherchée (contenu principal), casse, mots entiers, accents ignorés,
   parties fermées (accordéon, onglets) ouvertes sur une correspondance.
4. `recherche-4` — Allures **Field / Line / Pill / Window** ; « Window » : bouton dans l'en-tête, fenêtre
   au centre (Ctrl K), filtres et résultats groupés ; couleurs de surlignage et du résultat actif prises
   dans les couleurs du site ; chaque partie (champ, résultats, résultat, section, bouton de filtre,
   « aucun résultat ») est un calque à régler dans Styles comme tout élément.
5. `recherche-5` — **Écartée** par l'utilisateur : pas de réglage de plus dans les réglages de la page ;
   ce que le menu déroulant peut montrer se choisit dans l'outil (portée Site › « Pages »).

Rangement prévu (après validation) : index par langue écrit à la publication
(`/assets/search-<langue>.json` : adresse, titre, description, intertitres et texte, champs des filtres ;
en-tête, menu et pied laissés de côté), script de recherche ajouté aux seules pages qui ont l'outil,
réglages en attributs `data-revel-search*` (règle D-223), zéro relevé dans `revel audit`.
