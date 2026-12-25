# BLOCK GAMES

## Cahier des charges fonctionnel, règles des jeux et architecture technique

**Version documentaire : 0.2 — proposition détaillée à valider**  
**Produit : console de jeux locale pour ordinateur**  
**Périmètre : console, Snake, Tank, Blockfall et meilleurs scores SQLite**

> Ce document remplace la proposition précédente. Une seule grille verticale est désormais obligatoire pour les trois jeux. Les règles proposées ci-dessous forment un ensemble cohérent, suffisamment précis pour servir de référence lors de l'implémentation. Les trois niveaux de difficulté, les records distincts par difficulté, la taille minimale de fenêtre, les deux matrices de chars et l'avantage de vitesse des projectiles du joueur sont des exigences ajoutées par le porteur du projet. Les dimensions chiffrées, les barèmes de vitesses, les autres règles de Tank et de Blockfall et les choix d'architecture qui n'ont pas encore été expressément validés restent des propositions, et non des décisions déjà approuvées.
>
> Dans ce document, **Blockfall** est le nom de travail d'un jeu original de la famille des jeux de pièces tombantes que le porteur du projet appelle Tetris. Ses pièces, son mécanisme de cascades et sa progression sont définis ici, sans reproduire un jeu existant à l'identique.

## Sommaire

1. [Vision et périmètre](#1-vision-et-périmètre)
2. [Terrain commun](#2-terrain-commun)
3. [Expérience de console, écrans et navigation](#3-expérience-de-console-écrans-et-navigation)
4. [Interface graphique](#4-interface-graphique)
5. [Clavier et gestion des entrées](#5-clavier-et-gestion-des-entrées)
6. [Cycle de vie des parties et temps de simulation](#6-cycle-de-vie-des-parties-et-temps-de-simulation)
7. [Snake](#7-snake)
8. [Tank](#8-tank)
9. [Blockfall — blocs tombants](#9-blockfall--blocs-tombants)
10. [Contrats communs des jeux](#10-contrats-communs-des-jeux)
11. [Architecture Rust et Tauri](#11-architecture-rust-et-tauri)
12. [Frontend TypeScript et Canvas](#12-frontend-typescript-et-canvas)
13. [Communication entre Rust et le frontend](#13-communication-entre-rust-et-le-frontend)
14. [SQLite et meilleurs scores](#14-sqlite-et-meilleurs-scores)
15. [Robustesse et exigences non fonctionnelles](#15-robustesse-et-exigences-non-fonctionnelles)
16. [Tests et critères d'acceptation](#16-tests-et-critères-dacceptation)
17. [Ordre de réalisation et extensibilité](#17-ordre-de-réalisation-et-extensibilité)
18. [Références et décisions à confirmer](#18-références-et-décisions-à-confirmer)

---

## 1. Vision et périmètre

### 1.1 Définition du produit

Block Games est une console de jeux virtuelle pour ordinateur, inspirée de l'esthétique des anciennes consoles à blocs. Il ne s'agit ni d'un terminal en ligne de commande, ni d'un site web classique, ni d'un ensemble de trois applications indépendantes.

Une seule fenêtre contient une interface cohérente, un écran de jeu vertical, un panneau d'informations et un système de commandes au clavier. Le joueur ouvre la console, choisit un jeu et joue sans changer d'application et sans utiliser la souris.

### 1.2 Objectifs

- Fournir un produit desktop autonome, utilisable localement et sans connexion Internet pour jouer.
- Offrir une expérience uniforme : même terrain, mêmes proportions, même identité visuelle, mêmes conventions de navigation et même système de records.
- Intégrer progressivement trois jeux originaux fondés sur des règles de grille : Snake, Tank et Blockfall.
- Maintenir la logique de simulation en Rust et le rendu en HTML Canvas.
- Pouvoir ajouter d'autres jeux sans reconstruire la console et sans modifier les règles des jeux déjà intégrés.
- Assurer la conservation des meilleurs scores par jeu et par difficulté après la fermeture de l'application, avec un meilleur score global par jeu calculable à titre informatif.

### 1.3 Acteurs

- **Joueur** : utilise la console, sélectionne un jeu, joue, consulte ses scores, recommence ou revient au menu. Aucune authentification.
- **Développeur** : implémente et intègre les jeux, définit leurs règles et maintient l'application. Dans le périmètre actuel, son rôle s'exerce dans le code source, pas dans une interface de gestion.

### 1.4 Périmètre initial et futur

| Inclus dans la version de base | Hors périmètre, pour une phase ultérieure |
|---|---|
| Menu et navigation au clavier | Game Builder réservé aux développeurs |
| Terrain commun et rendu en blocs | Création de terrains et formes personnalisés |
| Snake, Tank et Blockfall | Publication des configurations et contenus de jeux |
| Une partie locale à la fois ; trois difficultés par jeu | Comptes, profils, synchronisation Internet, multijoueur |
| Meilleur score local par jeu et difficulté | Historique exhaustif de parties, classements publics |
| Pause, fin de partie, nouvelle partie | Sauvegarde d'une partie en cours, reprise après redémarrage |

Un jeu « de base » ne présente aucun obstacle intérieur ni décor de niveau personnalisé. Il contient toutefois les éléments indispensables à ses règles : serpent, nourriture, chars, projectiles, blocs mobiles et blocs fixés. Le terrain commun n'implique pas que chaque jeu partage le même contenu ou la même structure d'état.

### 1.5 Développement progressif

L'ordre d'intégration est **console commune → Snake et persistance → Tank → Blockfall**. Les règles des trois jeux sont spécifiées dès maintenant, mais aucun module de jeu inachevé ne sera proposé comme jouable. L'intégration du suivant intervient après validation du précédent.

## 2. Terrain commun

### 2.1 Dimensions retenues pour cette proposition

| Paramètre | Valeur |
|---|---:|
| Largeur logique (`GRID_WIDTH`) | 12 colonnes |
| Hauteur logique (`GRID_HEIGHT`) | 24 lignes |
| Capacité | 288 cases |
| Rapport largeur / hauteur | 1:2 |
| Cellule nominale (`CELL_SIZE`) | 20 × 20 pixels CSS |
| Largeur nominale du terrain, hors bordures | 240 pixels |
| Hauteur nominale du terrain, hors bordures | 480 pixels |

La grille logique est identique et invariable dans Snake, Tank et Blockfall. Le terrain précédent de Serpent (30 × 20) n'est donc plus utilisé dans Block Games. La grille de 12 × 24 donne un espace vertical favorable à la descente des pièces et suffisamment étendu pour les déplacements de Snake et de Tank.

Les dimensions en pixels sont purement visuelles ; elles peuvent changer lors du redimensionnement. Les dimensions logiques en cases ne changent jamais pendant une partie ou lorsqu'on sélectionne un autre jeu. La fenêtre, les cadres et le panneau de score ne font pas partie des 288 cases.

### 2.2 Système de coordonnées

- L'origine est la case supérieure gauche `(0, 0)`.
- L'axe `x` augmente de gauche à droite ; l'axe `y` augmente de haut en bas.
- La case inférieure droite est `(11, 23)`.
- Une position valide vérifie `0 <= x < 12` et `0 <= y < 24`.
- Une case est identifiée par sa position et non par une coordonnée en pixels.
- L'index linéaire d'une position valide est `y * GRID_WIDTH + x` (ordre par lignes).
- Un déplacement cardinal est exactement d'une case ; aucune diagonale ni déplacement fractionnaire.
- Les quatre vecteurs sont : haut `(0,-1)`, bas `(0,1)`, gauche `(-1,0)`, droite `(1,0)`.

```text
         x → 0 1 2 ... 10 11
     y 0     · · · ...  ·  ·
     ↓ 1     · · · ...  ·  ·
       2     · · · ...  ·  ·
       ⋮            ⋮
      22     · · · ...  ·  ·
      23     · · · ...  ·  ·
```

Les positions intermédiaires utilisent des entiers signés en Rust afin qu'un déplacement vers `(-1, y)` ou `(x, -1)` puisse être contrôlé sans sous-dépassement arithmétique. Le terrain ne comporte ni passage d'un bord à l'autre, ni zone jouable cachée, ni cases ajoutées en dehors de ses limites. Le traitement d'une tentative de sortie appartient au jeu concerné : défaite pour Snake, blocage du déplacement pour Tank, refus d'un déplacement ou d'une rotation pour Blockfall.

### 2.3 Occupation et séparation de la logique

La grille est un espace commun, pas un moteur métier universel. Les règles qui disent si une case est occupée, traversable, dangereuse ou libre appartiennent à chaque jeu.

- Snake : corps du serpent et nourriture.
- Tank : chars et projectiles ; plusieurs projectiles peuvent partager une position, les chars ne le peuvent jamais.
- Blockfall : blocs fixés et pièce active, avec interdiction de chevauchement entre ces deux ensembles.

L'état logique reste dans Rust. Un état d'affichage ramène les éléments à une représentation visuelle de cellules, sans perdre leurs invariants métier. Le frontend n'utilise jamais les couleurs du Canvas pour déduire une collision.

### 2.4 Invariants partagés

1. Le terrain contient toujours 12 × 24 cases jouables.
2. Aucune cellule affichée comme élément de jeu ne se situe hors du terrain.
3. Les cadres physiques du rendu ne sont pas des cases jouables.
4. Un jeu ne modifie pas les dimensions de la grille.
5. Toute conversion d'une coordonnée logique vers un indice ou un pixel se fait après validation de sa position.
6. L'ajout futur d'une autre dimension constituerait une évolution de la spécification commune, pas un réglage libre de la version de base.

## 3. Expérience de console, écrans et navigation

### 3.1 Structure permanente de la fenêtre

La fenêtre utilise un seul habillage. Elle présente :

- une zone de titre `BLOCK GAMES` ;
- un emplacement central fixe pour le terrain vertical ;
- un panneau d'information comportant le jeu sélectionné, le score, le record et les informations propres au jeu ;
- une ligne de commandes utiles au contexte courant.

Le menu, le choix de difficulté, la partie, les messages de pause et les confirmations réutilisent ce même habillage. Le passage d'un jeu à un autre ne redimensionne pas la fenêtre ni ne crée une autre fenêtre.

### 3.2 Menu principal

À chaque démarrage, l'écran est le menu principal. Le premier jeu installé dans l'ordre `Snake → Tank → Blockfall` est sélectionné par défaut. La console conserve la sélection lorsqu'on revient du jeu au menu pendant la même exécution ; elle ne la stocke pas dans SQLite.

Le terrain vertical peut rester visible comme fond quadrillé du menu. Le menu ne lance aucune simulation et ne contient pas d'ennemis, de nourriture ou de pièce active animée. Les titres des jeux intégrés sont affichés sous forme de liste verticale. Un bloc lumineux ou un cadre de sélection indique l'entrée active. Le panneau latéral affiche le nom et le record global (toutes difficultés confondues) du jeu sélectionné, avec la difficulté correspondante si un record existe ; le score courant n'est pas applicable (`—`).

- `↑` sélectionne l'entrée précédente ; `↓` sélectionne la suivante.
- La sélection ne boucle pas : en haut, `↑` ne change rien ; en bas, `↓` ne change rien.
- `Enter` ouvre la sélection de difficulté du jeu sélectionné, sans créer ni démarrer de session.
- `←`, `→`, `Space` et `P` n'ont pas d'effet sur le menu.
- `Esc` ouvre la confirmation de sortie de l'application.
- Si un jeu n'est pas encore livré, il n'apparait pas dans le catalogue jouable. En cas d'absence de jeux, afficher « Aucun jeu disponible », sans sélection ; Entrée est ignorée.

Exemple du menu lorsque les trois jeux sont disponibles :

```text
┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃             BLOCK GAMES          ┃
┣━━━━━━━━━━━━━━━━━━━━┳━━━━━━━━━━━━━┫
┃                    ┃ JEU         ┃
┃  ■ SNAKE           ┃ SNAKE       ┃
┃    TANK            ┃             ┃
┃    BLOCKFALL       ┃ RECORD      ┃
┃                    ┃ 000024      ┃
┃  · · · · · · · ·   ┃             ┃
┃  · · · · · · · ·   ┃ SCORE       ┃
┃  · · · · · · · ·   ┃ —           ┃
┣━━━━━━━━━━━━━━━━━━━━┻━━━━━━━━━━━━━┫
┃ ↑ ↓ CHOISIR   ENTER JOUER        ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛
```

Schéma conceptuel uniquement : dans l'interface réelle, la surface du terrain respecte intégralement les 12 × 24 cases ; les étiquettes du menu peuvent se superposer à ce fond sans devenir des cases de jeu.

### 3.3 Choix de la difficulté

Les trois niveaux disponibles pour chacun des trois jeux sont `Easy` (Facile), `Normal` (Normal) et `Hard` (Difficile). Il s'agit de difficultés sélectionnables, et non de niveaux que le joueur franchit au cours d'une même partie. Le jeu conserve le même terrain, les mêmes éléments, les mêmes règles et le même barème de score à toutes les difficultés. Seules les cadences décrites dans son tableau de vitesses changent.

Après sélection du jeu, un écran imbriqué dans le même châssis affiche `FACILE`, `NORMAL`, `DIFFICILE` dans cet ordre ; `NORMAL` est présélectionné à chaque ouverture de cet écran. Les flèches verticales choisissent le niveau sans boucle et `Enter` confirme. Le panneau affiche le record de la difficulté sélectionnée ainsi que la caractéristique de vitesse pertinente. `Esc` revient à la liste des jeux. `R` réessaie le chargement des records si une erreur de lecture est affichée. Les autres touches de jeu ne démarrent pas de partie depuis cet écran. Si le joueur recommence après la fin, il garde la même difficulté ; pour changer, il revient au menu et choisit à nouveau son jeu.

La difficulté est fixée dès la création de la session et ne peut pas être modifiée pendant celle-ci, y compris en pause. Une modification ultérieure des barèmes après publication devra être étudiée pour ne pas rendre les records incomparables. Les niveaux ne renouvellent pas le terrain et n'ajoutent aucun obstacle.

### 3.4 Écran de jeu

Quand le joueur confirme la difficulté d'un jeu, la console charge ses règles, initialise une partie neuve et affiche les éléments initiaux. Elle ne démarre pas de mouvement automatique avant l'action de démarrage prévue par le jeu.

Le panneau affiche en permanence : nom du jeu, difficulté, score courant, meilleur score de cette difficulté, état de la partie et informations propres au jeu. Le record est lu au démarrage de l'application, puis actualisé après une écriture confirmée. Un score supérieur au record pendant une partie peut être signalé visuellement comme « Record possible », mais n'est pas encore enregistré.

Les messages d'attente, de pause, de victoire ou de défaite se superposent au terrain, sans redimensionner la grille. Le dernier état de la partie reste visible derrière les messages, figé. Le message de fin comporte le score final et le statut du record (`Nouveau record enregistré`, `Record inchangé` ou notification d'erreur).

### 3.5 Pause, retour et quitter

- `P` suspend une partie en cours. Une nouvelle pression distincte sur `P` la reprend. Pendant la pause, les commandes métier du jeu sont ignorées.
- `Esc` depuis l'attente retourne immédiatement au menu.
- `Esc` depuis une partie en cours ou en pause ouvre une confirmation « Abandonner cette partie ? ». La simulation est alors suspendue. Les choix `NON` et `OUI` sont navigables par `←`/`→` et `↑`/`↓`, avec `NON` sélectionné par défaut. Entrée valide ; Échap annule ; Espace n'agit pas. Si le joueur confirme, la session est détruite, sans sauvegarde du score d'abandon, puis le menu réapparait. S'il annule, la phase antérieure est restaurée, sauf si une perte de focus a imposé une pause entre-temps.
- À la fin normale d'une partie, `Enter` recrée une session du même jeu et de même difficulté, en attente, avec un score initial de zéro ; `Esc` retourne au menu. Pour Snake, `Space` est aussi accepté pour rejouer, afin de garder l'usage du projet précédent.
- Si l'enregistrement d'un record de fin a échoué, le départ de l'écran de fin nécessite une confirmation supplémentaire et explicite du risque de perdre ce record (voir section 14). `R` réessaie l'enregistrement avant de partir.
- Au menu, `Esc` affiche « Quitter Block Games ? », avec `NON` par défaut et le même fonctionnement. En validant `OUI`, l'application ferme sa fenêtre normalement.

Une fermeture imposée par le système, telle que le raccourci de fermeture de la fenêtre, n'est pas une fin de partie normale ; seules les écritures SQLite déjà réussies sont garanties conservées. Les raccourcis du système et son contrôle de fenêtre ne font pas partie des commandes du jeu.

## 4. Interface graphique

### 4.1 Direction artistique

L'objectif est que l'utilisateur ait la sensation d'utiliser une véritable console à blocs, et non une application de gestion avec des boutons arrondis et des cartes. Les visuels sont géométriques, sobres, stables et directement liés à leur fonction.

- Terrain sombre quadrillé, blocs carrés, gabarits et espacements alignés sur une unité commune.
- Cadres rectangulaires, angles droits ou très légèrement arrondis ; pas de bordures décoratives complexes.
- Typographie monospace ou pixel lisible. La différence de taille entre titre, chiffres, instructions et texte de pause reste nette.
- Palette limitée et contrastée, sans textures réalistes ni images externes nécessaires au jeu.
- Les éléments ne sont jamais représentés par une animation déformante : leur position graphique correspond toujours à une case logique.
- Une indication de sélection, de pause ou de focus est visible au clavier. Pas d'action dépendant d'un clic ou d'un survol.
- Le pointeur de souris est masqué dans la surface de la console. Les éléments affichés comme contrôles sont actionnables par clavier, jamais uniquement par souris.

### 4.2 Palette initiale proposée

Ces couleurs reprennent l'intention visuelle de Serpent sans imposer de reproduire son style pixel pour pixel. Elles sont centralisées dans un thème CSS/TypeScript et ne font jamais partie des règles de Rust.

| Rôle | Couleur proposée |
|---|---|
| Châssis et fond extérieur | `#0B1015` |
| Fond du terrain | `#111827` |
| Grille / case vide | `#1B2432` |
| Cadres | `#435062` |
| Texte principal | `#E5E7EB` |
| Texte secondaire | `#9CA3AF` |
| Sélection active et succès | `#86EFAC` |
| Alerte / défaite | `#EF4444` |
| Snake : tête / corps / nourriture | `#86EFAC` / `#22C55E` / `#EF4444` |
| Tank : joueur / adversaires | `#60A5FA` / `#F97316` |
| Tank : projectile joueur / adverse | `#E0F2FE` / `#FCD34D` |
| Blockfall : pièces actives et blocs fixés | Palette par type, détaillée en section 9 |

Les différences entre tête et corps, joueur et adversaire, pièce mobile et bloc fixé doivent être perceptibles aussi par leur motif ou leur contraste, pas uniquement par la couleur. Les textes affichent les actions et états sans dépendre d'une couleur pour les comprendre.

### 4.3 Gabarit de l'écran en jeu

Les schémas ci-dessous illustrent l'aménagement, pas une reproduction d'un écran existant. L'espace central est strictement le même dans les trois vues.

```text
┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃ BLOCK GAMES             SNAKE     ┃
┣━━━━━━━━━━━━━━━━━━━━┳━━━━━━━━━━━━━━┫
┃ · · · · · · · · ·  ┃ SCORE        ┃
┃ · · · · · · · · ·  ┃ 000008       ┃
┃ · · · · · · · · ·  ┃              ┃
┃ · · · · · · · · ·  ┃ RECORD       ┃
┃ · · · · · · · · ·  ┃ 000024       ┃
┃ · · · ■ ■ · · · ·  ┃              ┃
┃ · · · ■ · · · · ·  ┃ ÉTAT         ┃
┃ · · · ■ · · · · ·  ┃ EN COURS     ┃
┃ · · · ■ · · · · ·  ┃              ┃
┃ · · · · · · · · ·  ┃              ┃
┃ · · · · · ▣ · · ·  ┃              ┃
┃ · · · · · · · · ·  ┃              ┃
┃ · · · · · · · · ·  ┃              ┃
┣━━━━━━━━━━━━━━━━━━━━┻━━━━━━━━━━━━━━┫
┃ ↑ ↓ ← → DIR.   P PAUSE   ESC MENU ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛
```

En plus de la difficulté commune, le panneau Tank ajoute les vies et la vague ; celui de Blockfall ajoute le nombre de lignes cumulées et le type de la prochaine pièce. Aucun panneau spécifique n'altère les dimensions du terrain. La prévisualisation d'une pièce, si affichée avec une petite grille, est dans le panneau et n'est jamais une seconde zone jouable.

### 4.4 Rendu des cellules et adaptation à la fenêtre

À l'échelle nominale, une cellule est un carré de 20 pixels CSS. On propose un retrait de 1 pixel sur chacun de ses côtés pour les blocs colorés, avec des angles droits : le bloc peint a donc une surface de 18 × 18 pixels à cette échelle. À d'autres échelles, le retrait s'ajuste proportionnellement en conservant au moins un pixel CSS si la taille le permet.

Le facteur d'échelle est le même sur les deux axes. L'algorithme utilise la place disponible pour la grille, après réservation du titre, du panneau et des marges :

```text
cell_size = floor(min(available_width / 12, available_height / 24))
board_width  = 12 * cell_size
board_height = 24 * cell_size
```

La fenêtre doit posséder une **taille minimale réellement adaptée au jeu**. Les valeurs proposées sont des dimensions intérieures en pixels logiques (hors décorations du système) :

| Élément | Dimension / espace réservé |
|---|---:|
| Terrain nominal | 240 × 480 |
| Panneau latéral minimal | 224 px de large |
| Marges latérales | 16 px de chaque côté |
| Espacement horizontal | 16 px |
| Titre | 36 px de haut |
| Ligne de commandes | 48 px de haut |
| Marges verticales | 16 px de chaque côté |
| Espacements verticaux | 12 px avant/après le terrain |
| Taille intérieure minimale | **520 × 640 px** |
| Taille intérieure initiale | **560 × 680 px** |

Le calcul réserve horizontalement 240 + 224 + 32 + 16 = 512 px ; verticalement 480 + 36 + 48 + 32 + 24 = 620 px. Le reste, 8 px en largeur et 20 px en hauteur à la taille minimale, est disponible pour les bordures et leur ajustement. Le cadre doit être inclus dans ces dimensions. Le minimum garantit au moins 20 px par cellule avec le panneau et les commandes visibles. La fenêtre est redimensionnable vers le haut ; l'essentiel du jeu reste centré et le panneau garde sa lisibilité. La contrainte minimale est appliquée dans la configuration de la fenêtre Tauri et le CSS respecte la même géométrie.

Si, exceptionnellement, le système ou le niveau de mise à l'échelle ne permet pas d'atteindre cette surface intérieure, l'interface affiche une indication d'agrandissement et suspend la partie plutôt que de couper le terrain. La reprise est manuelle avec `P` dès que la surface redevient suffisante. La contrainte devra être testée sur Windows, notamment avec une mise à l'échelle de l'écran supérieure à 100 %.

Le Canvas utilise un backing store adapté à la densité de pixels (`devicePixelRatio`) et un système de coordonnées CSS cohérent. La transformation du rendu est recalculée lors d'un changement de taille ou de densité. Les bords de cellules sont alignés pour éviter le flou. On redessine le fond, puis la grille, puis les cellules occupées, puis les motifs utiles (tête, orientation, type). Les messages et panneaux lisibles peuvent être des éléments HTML/CSS superposés, afin de garder un style unifié sans texturer de manière complexe le modèle métier.

## 5. Clavier et gestion des entrées

### 5.1 Tableau des commandes

| Touche | Menu / difficulté / dialogue | Snake | Tank | Blockfall |
|---|---|---|---|---|
| `↑` | Sélection précédente | Haut | Se déplacer/viser vers le haut | Rotation horaire |
| `↓` | Sélection suivante | Bas | Se déplacer/viser vers le bas | Descente accélérée |
| `←` | Changer le choix d'un dialogue | Gauche | Se déplacer/viser à gauche | Translation à gauche |
| `→` | Changer le choix d'un dialogue | Droite | Se déplacer/viser à droite | Translation à droite |
| `Enter` | Ouvrir / choisir / confirmer | Nouvelle partie après la fin | Démarrer / rejouer après la fin | Démarrer / rejouer après la fin |
| `Space` | Aucune action | Rejouer après la fin | Tir | Chute instantanée de la pièce |
| `P` | Aucune action | Pause / reprise | Pause / reprise | Pause / reprise |
| `Esc` | Retour / annuler / quitter | Retour ou abandon | Retour ou abandon | Retour ou abandon |
| `R` | Réessayer la lecture des records si une erreur est affichée | Réessayer la sauvegarde échouée en fin de partie | Idem | Idem |

Les commandes de jeu n'ont aucun effet tant qu'un dialogue est ouvert. Durant l'attente, seul le mode de démarrage du jeu, le retour au menu et `R` lorsqu'une erreur de lecture est affichée sont utiles. Les autres touches de jeu sont ignorées jusqu'à l'état `Running`. Pendant la pause et après la fin, les seules actions admises sont celles prévues par la console dans ces états.

### 5.2 Nature des entrées

L'interface capture `keydown`, `keyup` et la perte de focus. Elle reconnait les touches par `KeyboardEvent.code` (`ArrowUp`, `Enter`, `Space`, `KeyP`, etc.), empêche le comportement par défaut des commandes de jeu dans la console (défilement notamment) et ignore les répétitions automatiques du système (`event.repeat`, ou touche déjà considérée pressée).

Le code TypeScript traduit le clavier physique en enum logique `Key`, sans mélanger cette traduction avec le traitement de Snake, Tank ou Blockfall. La signification d'une touche dépend de la vue, de la phase et du jeu actif ; cette résolution appartient à Rust.

Deux modes de traitement sont nécessaires :

- **Action ponctuelle** : une pression distincte déclenche au maximum une action. C'est le cas de la sélection du menu, de la pause, des confirmations, des rotations de Blockfall et des changements de direction de Snake. Une touche doit être relâchée avant d'être réutilisée pour ces actions.
- **Action maintenue** : une pression établit un état « enfoncé » jusqu'au relâchement. Tank peut avancer et tirer à une cadence réglée par Rust ; les translations et la descente accélérée de Blockfall peuvent se répéter à cadence fixe. La vitesse ne dépend jamais des paramètres de répétition du clavier du système.

Les pressions courtes admises par le jeu sont mémorisées dans des tampons bornés propres à l'action jusqu'au prochain instant éligible ; les règles détaillées sont définies dans chaque jeu. Il n'est pas nécessaire d'enregistrer une liste non bornée d'événements physiques.

### 5.3 Changements de contexte et perte de focus

La console vide les entrées maintenues et les tampons lors d'un changement de partie, d'un retour au menu, d'une pause ou de l'ouverture d'un dialogue. Les touches maintenues à travers une transition ne déclenchent pas une action de la nouvelle vue avant un relâchement et une nouvelle pression physique (géré côté capture et confirmé côté domaine). Les pressions antérieures à l'ouverture de la vue ne peuvent pas contrôler une nouvelle session.

Si la fenêtre perd le focus ou devient invisible/minimisée, les touches enregistrées comme enfoncées sont relâchées logiquement et toute partie en cours est mise en pause. Le retour du focus ne relance jamais automatiquement le jeu. Les dialogues restent ouverts. Les événements venant d'une ancienne session ou d'une ancienne vue sont ignorés sans effet.

## 6. Cycle de vie des parties et temps de simulation

### 6.1 États de la console et états d'un jeu

La console distingue son écran (`Menu`, `DifficultySelect` ou `Game`) de l'état du jeu. Un dialogue modal peut s'ajouter à l'un ou à l'autre. La session de jeu possède les phases suivantes :

| Phase | Définition |
|---|---|
| `Waiting` | État initial préparé ; aucune simulation. |
| `Running` | Partie active ; la simulation peut avancer. |
| `Paused` | Partie suspendue ; l'état de jeu est figé. |
| `Finished` | Partie terminée ; le résultat est `Won` ou `Lost`. |

Tank et Blockfall ont une progression sans limite normale de vagues/niveaux et ne produisent donc qu'un résultat `Lost` dans cette version. Snake produit `Won` lorsqu'il remplit la grille ou `Lost` en cas de collision. L'abandon n'est pas un `Lost` : il détruit la session et ne crée pas de record.

### 6.2 Transitions normatives

| Origine | Événement | Destination / effet |
|---|---|---|
| Menu | Jeu sélectionné, Entrée | Écran `DifficultySelect` |
| DifficultySelect | Échap | Menu, sans session |
| DifficultySelect | Difficulté sélectionnée, Entrée | Nouvelle session `Waiting` |
| Waiting | Touche de démarrage autorisée, fenêtre visible, focus et dimensions suffisantes | `Running`, horloge initialisée |
| Waiting | Échap | Menu, session supprimée |
| Running | `P`, perte de focus ou écran trop petit | `Paused`, horloge suspendue |
| Paused | `P` si fenêtre apte au jeu et aucun dialogue | `Running`, reprise de la cadence restante |
| Running / Paused | Échap | Dialogue d'abandon, simulation suspendue |
| Dialogue d'abandon | Annuler | Retour à la phase précédente ou `Paused` si focus perdu |
| Dialogue d'abandon | Confirmer | Menu, session supprimée, aucun record |
| Running | Condition de victoire/défaite | `Finished`, arrêt immédiat, tentative de sauvegarde |
| Finished | Entrée (ou Espace pour Snake) | Nouvelle session `Waiting` avec la même difficulté, sauf confirmation d'un record non sauvegardé |
| Finished | Échap | Menu, sous réserve de l'avertissement de score non sauvegardé |
| Menu | Échap, puis confirmer la sortie | Fermeture de l'application |

Toute transition non définie est ignorée, sans modifier le score ni l'état du moteur. Il n'y a qu'une session active à la fois. Le passage en `Finished` a lieu une seule fois par session ; les ticks suivants sont sans effet. Un nouvel identifiant de session est créé à chaque tentative, même si le jeu est identique.

### 6.3 Pas de temps commun

Le temps de simulation est déterministe et discret. La console propose un pas logique global de **25 ms**, soit 40 ticks de simulation par seconde de jeu actif. Les jeux ne sont pas obligés de réaliser un déplacement à chaque tick : ils possèdent leurs cadences, exprimées en nombres entiers de ticks. La difficulté sélectionnée fixe les cadences pour toute la session.

| Jeu / action | Facile | Normal | Difficile |
|---|---:|---:|---:|
| Snake, déplacement | 200 ms (8 ticks) | 150 ms (6) | 100 ms (4) |
| Tank, déplacement joueur | 150 ms (6) | 150 ms (6) | 150 ms (6) |
| Tank, projectile joueur | 125 ms (5) | 125 ms (5) | 125 ms (5) |
| Tank, temps minimal entre tirs joueur | 300 ms (12) | 300 ms (12) | 300 ms (12) |
| Tank, déplacement adverse | 650 ms (26) | 600 ms (24) | 550 ms (22) |
| Tank, temps minimal entre tirs adverses | 1 250 ms (50) | 1 200 ms (48) | 1 150 ms (46) |
| Tank, projectile adverse | 200 ms (8) | 175 ms (7) | 150 ms (6) |
| Blockfall, descente naturelle | 900 ms (36) | 700 ms (28) | 500 ms (20) |

Ces barèmes sont proposés pour validation. L'écart de réaction des chars adverses est volontairement modéré (50 ms entre difficultés pour leurs délais de déplacement et de tir) ; le changement de vitesse de leurs projectiles est distinct. Le projectile du joueur se déplace toujours plus rapidement que celui d'un adversaire. Le pas de 25 ms permet des écarts de vitesse modérés entre ces projectiles sans introduire de déplacements fractionnaires.

La cadence est un paramètre du moteur Rust, non du rendu. Il est possible d'afficher à une fréquence différente sans modifier la vitesse du jeu.

### 6.4 Horloge, ordonnanceur et ralentissements

Le domaine Rust possède un compteur de ticks de session et reçoit des ticks d'un adaptateur d'horloge. Ce compteur n'avance que lors d'une partie `Running`. Les fonctions métier n'accèdent pas directement à l'horloge ni à la WebView ; un test peut exécuter un tick à la fois avec des données contrôlées.

L'adaptateur Tauri utilise une horloge monotone côté Rust. Le frontend sollicite une actualisation environ toutes les 25 ms uniquement lorsqu'une simulation est active. Rust accumule le temps de jeu écoulé et le transforme en ticks de 25 ms. Un appel peut produire zéro, un ou plusieurs ticks. Il traite au maximum 10 ticks par appel (250 ms) ; en cas de blocage plus long, le surplus de temps réel est abandonné pour éviter un rattrapage massif ou une partie perdue à cause d'un gel de l'interface. Un reliquat inférieur à 25 ms est conservé. La partie évolue donc selon le temps réellement simulé, pas le temps mural.

Au démarrage, la référence temporelle est initialisée et le premier pas se produit après 25 ms de temps actif. À la pause, à la perte de focus ou à l'ouverture d'un dialogue, la fraction déjà accumulée est gelée ; la durée de suspension n'est pas comptée. À la reprise, l'horloge de référence est recalée. Un tick qui termine la partie arrête immédiatement la boucle même si d'autres ticks étaient dus.

Les commandes d'entrée et d'actualisation sont ordonnées et non concurrentes au niveau logique. Une pression reçue entre deux actualisations sera prise en compte par la prochaine étape applicable. Lorsque des ticks ont déjà été dus avant réception d'une nouvelle commande d'entrée, l'adaptateur avance d'abord la simulation jusqu'au moment de sa réception (dans la limite de rattrapage), puis applique l'entrée ; cela évite d'appliquer une touche à un instant simulé antérieur à sa réception. Une pression suivie d’un relâchement bref est gérée selon les tampons propres à chaque jeu.

### 6.5 Score commun

Tous les jeux commencent à zéro. Le score ne diminue jamais pendant une session ; seuls les événements décrits dans les règles du jeu l'augmentent. Le moteur calcule les scores avec des opérations sûres et les plafonne à `4_294_967_295` (`u32::MAX`). Ce plafond est commun, compatible avec les entiers SQLite et avec la représentation exacte des nombres JavaScript. Le dépassement du plafond ne met pas fin au jeu : le score reste au maximum. Il n'existe pas de score global additionnant les trois jeux.

Les scores sont formatés visuellement avec au moins six chiffres (`000024`), sans tronquer une valeur plus longue. Le record de la difficulté courante est séparé du score courant et n'est annoncé comme sauvegardé qu'après succès de la persistance. Le meilleur score global d'un jeu est dérivé de ses trois records ; aucun score provenant d'une difficulté n'écrase celui d'une autre difficulté.

## 7. Snake

### 7.1 Principe et objectif

Snake est un jeu de survie et de croissance. Le joueur dirige un serpent qui avance continuellement sur le terrain. Il doit consommer la nourriture, accroître sa longueur et éviter les collisions. La victoire est obtenue lorsqu'il n'existe plus de case libre, car le serpent occupe tout le terrain.

Les règles éprouvées du projet Serpent sont conservées, à l'exception des dimensions, de la difficulté et de l'intégration au cycle de vie de la console. La grille commune contient 288 cases, ce qui change le score maximal du jeu.

### 7.2 Paramètres et état initial

| Paramètre | Valeur |
|---|---|
| Terrain | 12 × 24, sans obstacle |
| Longueur initiale | 3 cases |
| Tête initiale | `(6, 12)` |
| Segments suivants, de la tête vers la queue | `(5, 12)`, `(4, 12)` |
| Direction initiale | Droite |
| Nombre de nourritures | Une, sauf après victoire |
| Score initial | 0 |
| Points par nourriture | 1 |
| Score maximal | 285 (288 − 3) |

| Difficulté | Temps entre déplacements | Vitesse en cases/seconde (environ) |
|---|---:|---:|
| Facile | 200 ms = 8 ticks | 5 |
| Normal | 150 ms = 6 ticks | 6,67 |
| Difficile | 100 ms = 4 ticks | 10 |

La vitesse choisie reste strictement constante, indépendamment du score et de la longueur. Les règles des trois difficultés sont identiques et le score maximal de chacune est 285.

### 7.3 Modèle de données

L'état de Snake contient au minimum le corps ordonné de la tête à la queue, la direction effectivement utilisée lors du dernier déplacement (ou droite au départ), une éventuelle direction en attente, la nourriture optionnelle, le score, la cadence de déplacement correspondant à la difficulté et le temps simulé depuis le dernier déplacement.

Une représentation `VecDeque<Position>` convient au corps : insertion à l'avant et retrait à l'arrière. Les positions du corps sont distinctes et valides. Une cellule du corps doit être orthogonalement adjacente à la suivante. La nourriture est une `Option<Position>` et n'occupe jamais une position du corps. Avec un terrain de 288 cases, une recherche dans le corps est acceptable ; une table d'occupation supplémentaire n'est pas imposée.

### 7.4 Initialisation et démarrage

Lorsque la difficulté est confirmée : état `Waiting`, serpent initial, score zéro et nourriture générée parmi les cases libres. Le serpent est visible, immobile. Le joueur démarre par une flèche valide : `↑`, `↓` ou `→` à partir de l'orientation initiale. Une première pression sur `←` est ignorée car elle serait un demi-tour. Entrée n'est pas nécessaire au démarrage de Snake, le comportement du jeu précédent est conservé.

Une direction de démarrage valide devient la direction en attente du premier déplacement. La session passe en `Running`. Le premier mouvement a lieu après la cadence de la difficulté sélectionnée ; aucune case n'est parcourue instantanément au seul appui de la touche.

### 7.5 Gestion des directions

Lorsqu'un tick de déplacement arrive, le serpent avance exactement d'une case. Une direction peut être changée entre deux déplacements, mais au plus un virage valide est accepté par intervalle de déplacement. Une commande égale à la direction courante est sans effet en cours de partie et n'occupe pas le tampon ; la direction opposée à la direction du dernier mouvement est refusée. La première direction perpendiculaire valide est mémorisée jusqu'au prochain mouvement ; les autres virages reçus durant cet intervalle sont ignorés. Après le mouvement, le tampon est vidé.

Exemple : le serpent avance à droite. `↑` est accepté ; `←` appuyé avant le prochain déplacement ne remplace pas ce virage. Le serpent effectue d'abord un mouvement vers le haut ; un `←` reçu après ce mouvement peut alors être accepté.

Maintenir une flèche ne change pas la cadence. Une pression sur `P` gèle le jeu ; aucun changement de direction en pause ne peut être mémorisé. Une direction déjà en attente est supprimée à l'entrée en pause conformément aux règles de gestion des entrées communes. À la reprise, le serpent continue avec sa direction effectivement utilisée avant la pause. L'intervalle de temps restant avant le prochain déplacement est conservé.

### 7.6 Algorithme d'un déplacement

À chaque échéance de déplacement, le moteur réalise les opérations suivantes dans cet ordre :

1. Employer la direction en attente s'il en existe une ; sinon garder la direction courante. Vider le tampon.
2. Calculer la position `next_head = head + direction` à l'aide de coordonnées signées.
3. Si `next_head` est hors du terrain, déclencher `Lost`. Ne pas déplacer le corps, ne pas changer le score ou générer de nourriture.
4. Déterminer si `next_head` est la nourriture.
5. Vérifier la collision avec le corps. Si la nourriture n'est pas consommée, la case occupée par la queue actuelle est exclue du test : elle sera libérée lors de ce même déplacement. Si le serpent doit grandir, la queue ne se libère pas. Toute collision interdite déclenche `Lost`, sans déplacer le corps.
6. Insérer la nouvelle tête. Si aucune nourriture n'est consommée, retirer la dernière case du corps (ancienne queue) et conserver le score.
7. Si la nourriture est consommée, garder la queue, incrémenter le score de 1 et supprimer l'ancienne nourriture.
8. Si la longueur atteint 288, déclencher `Won` : la nourriture reste absente, le score final est 285.
9. Sinon, après consommation seulement, générer une nouvelle nourriture parmi les cases libres.

Le jeu ne tolère ni franchissement d'une bordure, ni téléportation. La récompense est calculée uniquement à la suite d'un déplacement légal. Lorsque la partie est terminée, conserver à l'écran la dernière position valide du serpent ; ne pas dessiner de tête hors terrain.

### 7.7 Nourriture et aléatoire

La nourriture occupe une seule case. Elle est générée à partir de la liste exhaustive des cases valides non occupées par le corps, avec une sélection uniforme. Cette liste est parcourue en ordre ligne/colonne avant le tirage ; la génération est reproductible dans les tests lorsque la source pseudo-aléatoire est contrôlée. Cette méthode évite une boucle de recherche aléatoire qui pourrait devenir très longue lorsque le serpent couvre presque tout le terrain.

Une nourriture n'expire pas et ne change pas spontanément de position. Elle ne disparait qu'à sa consommation, à l'initialisation d'une autre partie ou en cas de victoire.

### 7.8 Fin et affichage

- Défaite : la tête tenterait de sortir ou de rencontrer une partie interdite du corps.
- Victoire : 288 cases occupées par le serpent ; exactement 285 nourritures ont été consommées.
- Invariant en cours de partie et fin normale : `body.len() == 3 + score`.

La tête est un bloc vert clair, le corps est composé de blocs verts (une alternance légère de teintes est possible), la nourriture est rouge et comporte un motif distinct. Le panneau n'ajoute aucun compteur obligatoire propre à Snake : difficulté, score, record et état suffisent. Après une victoire ou une défaite, le score final est conservé selon les règles SQLite de la difficulté jouée. Entrée ou Espace recrée la position initiale avec une nouvelle nourriture et un score zéro, sans effacer le record.

## 8. Tank

### 8.1 Principe et objectif

Tank est un jeu d'arcade sur grille dans lequel un char principal affronte des chars adverses qui se déplacent et tirent. Le joueur peut pivoter dans quatre directions, se déplacer et tirer. Il doit détruire les adversaires de chaque vague et survivre aux vagues successives pour obtenir le score le plus élevé.

La version de base n'introduit ni murs intérieurs, ni briques destructibles, ni cartes préconçues, ni boss, ni objets bonus. Les adversaires, les projectiles et le char du joueur constituent les éléments dynamiques du terrain. Les vagues sont une succession de groupes d'adversaires, pas des niveaux de difficulté : la difficulté est sélectionnée avant la partie et fixe les vitesses pour toute sa durée. La progression des vagues est identique aux trois difficultés.

### 8.2 Silhouettes des chars — exigence du porteur du projet

Chaque char est défini par une matrice binaire de 3 × 3 cellules. `1` signifie qu'une cellule appartient à la silhouette et est occupée ; `0` signifie que la cellule est vide et n'appartient pas au char. Les matrices de référence sont orientées vers le haut :

| Char principal (joueur) | Char secondaire (adversaire) |
|---|---|
| `010` | `010` |
| `111` | `111` |
| `111` | `101` |

```text
JOUEUR — HAUT             ADVERSAIRE — HAUT
. # .                    . # .
# @ #                    # @ #
# # #                    # . #
```

`@` représente le centre occupé (ancre), `#` une autre cellule occupée et `.` une cellule absente. Le char principal occupe exactement 7 cases ; le char secondaire exactement 6 cases. L'ancre `(x, y)` du char correspond au centre `(1, 1)` de sa matrice. Les offsets par rapport à cette ancre sont :

```text
Principal, haut :   (0,-1), (-1,0), (0,0), (1,0), (-1,1), (0,1), (1,1)
Secondaire, haut :  (0,-1), (-1,0), (0,0), (1,0), (-1,1),        (1,1)
```

Les autres orientations sont obtenues par rotation de la matrice autour de l'ancre, par multiples de 90 degrés. Dans le repère où `y` augmente vers le bas, une rotation horaire d'un offset `(dx,dy)` renvoie `(-dy,dx)`. L'ordre d'orientations horaire est `Up → Right → Down → Left → Up`. Les matrices pour chaque direction sont les suivantes :

| Orientation | Joueur | Adversaire |
|---|---|---|
| Haut | `010 / 111 / 111` | `010 / 111 / 101` |
| Droite | `110 / 111 / 110` | `110 / 011 / 110` |
| Bas | `111 / 111 / 010` | `101 / 111 / 010` |
| Gauche | `011 / 111 / 011` | `011 / 110 / 011` |

Le rendu doit respecter la matrice, et les collisions aussi : une position de la matrice portant `0` n'est pas une case du char. Toutes les cases portant `1` doivent se trouver dans le terrain. Dans chaque orientation, la silhouette s'étend d'une case de part et d'autre de son centre sur les deux axes : une ancre valide se situe donc dans `1 <= x <= 10` et `1 <= y <= 22`, sous réserve des chars voisins. Deux chars ne peuvent jamais partager une cellule occupée ; leurs rectangles englobants peuvent se chevaucher uniquement si aucune cellule portant `1` n'est commune. Il n'existe aucune collision invisible dans une case portant `0`.

### 8.3 Paramètres initiaux et vitesses

| Propriété | Valeur commune |
|---|---|
| Vies initiales du joueur | 3 |
| Ancre initiale du joueur | `(6, 22)` |
| Orientation initiale du joueur | Haut |
| Taille logique d'un char | Matrice 3 × 3, déplacement de l'ancre de 1 case |
| Nombre de vies d'un adversaire | 1 impact hostile |
| Vague initiale | 1 |
| Adversaires dans la première vague | 3 |
| Adversaires maximum dans une vague | 8 |
| Longueur d'un projectile | 1 cellule |
| Mouvement du joueur | 150 ms = 6 ticks |
| Intervalle minimal entre tirs du joueur | 300 ms = 12 ticks |
| Déplacement d'un projectile du joueur | 125 ms = 5 ticks |
| Protection du joueur après un impact | 1 000 ms = 40 ticks |
| Récompense par adversaire détruit | 100 points |
| Récompense par vague terminée | 250 points |

| Cadence adverse | Facile | Normal | Difficile |
|---|---:|---:|---:|
| Déplacement (réaction) | 650 ms (26 ticks) | 600 ms (24) | 550 ms (22) |
| Intervalle minimal entre tirs (réaction) | 1 250 ms (50 ticks) | 1 200 ms (48) | 1 150 ms (46) |
| Déplacement de leurs projectiles | 200 ms (8 ticks) | 175 ms (7) | 150 ms (6) |

Ces différences de réaction sont volontairement modérées. La vitesse des projectiles du joueur reste de 8 cases/seconde dans tous les niveaux, donc supérieure à celle des adversaires (5, 5,71 et 6,67 cases/seconde environ). Les valeurs exactes sont proposées ; aucune difficulté n'égalise ou n'inverse cet avantage. Les nombres d'adversaires, vies, positions, règles de tir et points sont identiques selon la difficulté. Les cadences ne s'accélèrent pas avec les vagues.

### 8.4 Initialisation, adversaires et vagues

À l'ouverture du jeu, en `Waiting`, le terrain contient le joueur et les adversaires de la vague 1. Aucun mouvement ni tir automatique. Seule une pression distincte d'Entrée la démarre.

Pour chaque vague de numéro `w`, le nombre d'adversaires est `min(2 + w, 8)` (calcul borné avant addition pour éviter tout dépassement). Les positions d'apparition, prises dans cet ordre jusqu'au nombre nécessaire, sont :

```text
(1,1) (4,1) (7,1) (10,1)
(1,5) (4,5) (7,5) (10,5)
```

Chaque adversaire commence orienté vers le bas. Ces positions respectent les silhouettes 3 × 3 et ne recouvrent jamais le joueur. Les adversaires sont identifiés par un entier stable dans la vague, de 1 au nombre d'adversaires. Le premier adversaire utilise la première position, et ainsi de suite. Les tableaux d'échéances du joueur et des adversaires sont initialisés avec les valeurs de leur cadence ; le joueur peut effectuer sa première action dès le premier tick actif (ses deux échéances initiales sont 1), alors que les adversaires attendent leur cadence initiale précisée aux sections 8.6 et 8.7. Les chars adverses sont identiques en apparence et en comportement ; aucun type supplémentaire n'est introduit.

Un compteur de ticks propre à la vague démarre à zéro. À la fin d'une vague gagnée :

1. Ajouter les 250 points de vague, une seule fois.
2. Incrémenter le numéro de vague (compteur entier saturant).
3. Supprimer tous les projectiles restants de la vague précédente.
4. Replacer le joueur en `(6,22)`, orienté vers le haut, conserver ses vies et son score.
5. Créer les adversaires de la nouvelle vague dans les positions définies ; réinitialiser les échéances des actions et la protection de dommage.
6. Continuer en `Running` ; aucune autre action n'est traitée dans le tick qui vient de terminer la vague. La simulation reprend avec le premier tick de la nouvelle vague.

Il n'existe pas de dernière vague. À partir de la vague 6, le nombre d'adversaires reste 8 et toutes les cadences restent celles de la difficulté sélectionnée. Le principe est la survie et le record, non un ensemble de niveaux préconçus. Les vies ne sont jamais rechargées automatiquement entre les vagues. Les compteurs de vague et de score sont saturants ; une saturation exceptionnelle n'interrompt pas la partie.

### 8.5 Déplacement et orientation du joueur

Le joueur avance d'une case dans l'une des quatre directions ; il ne peut ni aller en diagonale, ni reculer sans changer l'orientation du char. Une pression directionnelle fournit un ordre de déplacement et d'orientation. Si plusieurs flèches sont maintenues, la dernière pressée parmi celles encore maintenues est prioritaire. Une pression brève non encore exécutée est mémorisée (la plus récente remplace la précédente) jusqu'à la prochaine échéance de mouvement ; si un nouvel appui survient, il l'emporte sur une touche plus ancienne. Une fois consommé, le tampon est vidé ; les touches encore maintenues peuvent continuer à déplacer le char aux échéances suivantes.

La première tentative peut être réalisée au premier tick après un appui si le délai depuis la précédente tentative le permet. Toute tentative, réussite ou blocage, fixe la prochaine échéance à `tick_actuel + 6`. En absence d'ordre et de touche maintenue, le char reste immobile et l'échéance ne change pas.

L'opération `try_turn_and_move` est définie ainsi :

1. Calculer la silhouette dans la direction demandée, à l'ancre actuelle.
2. Si la rotation ferait sortir une cellule ou chevaucher une cellule d'un autre char, refuser complètement cette tentative ; ne changer ni l'orientation ni l'ancre.
3. Sinon, adopter la nouvelle orientation sans déplacer l'ancre ; traiter immédiatement les projectiles superposés à la nouvelle silhouette.
4. Si le char est encore présent et la partie active, calculer l'ancre cible à une case dans la direction demandée.
5. Si l'empreinte cible est hors du terrain ou intersecte celle d'un autre char, conserver la nouvelle orientation mais ne pas translater. Le joueur peut ainsi viser un bord ou un adversaire devant lui sans passer à travers.
6. Sinon, déplacer l'ancre et résoudre les contacts immédiats avec les projectiles à cette nouvelle position.

Les projectiles ne bloquent ni le pivotement ni le déplacement : ils sont traités comme des impacts s'ils rencontrent une case occupée. Le contact entre deux chars bloque le mouvement ; il ne retire aucune vie. En bordure, le joueur est simplement bloqué, contrairement à Snake.

### 8.6 Déplacement et réaction des adversaires

Le moteur adverse repose sur un comportement déterministe simple, sans modèle externe. Son objectif est de se rapprocher de l'ancre du joueur et de tirer lorsque celui-ci est dans sa ligne de visée.

- Chaque adversaire devient éligible à son premier déplacement après la cadence de mouvement de la difficulté. Ses prochaines tentatives sont séparées par la même cadence, même s'il est bloqué.
- Les adversaires traités dans un même tick sont parcourus par identifiant croissant. Ils tiennent compte des positions déjà adoptées par les chars traités avant eux ; les échanges simultanés de positions ne sont pas autorisés.
- Déterminer `dx = player.x - enemy.x` et `dy = player.y - enemy.y`. Choisir d'abord une direction qui réduit l'écart absolu le plus grand (priorité à l'axe vertical en cas d'égalité, s'il est non nul). Si le déplacement n'est pas possible avec la rotation et l'empreinte requises, examiner l'autre axe s'il permet aussi de réduire la distance de Manhattan. Si aucun déplacement n'est légal, rester en place et pivoter vers la première direction à condition que la rotation soit autorisée. Les candidats sont examinés sans modifier l'état ; appliquer une seule action réelle, puis résoudre les impacts liés à cette action.
- Un adversaire peut rester immobile s'il est entouré. Il n'y a ni téléportation, ni traversée d'un autre char, ni contournement global complexe. Le tir peut libérer une situation bloquée.

Le délai de tir adverse est son temps minimal entre deux tirs. Le premier tir peut être tenté après `intervalle_de_tir + (id − 1)` ticks depuis le début de la vague, ce léger décalage évitant que tous les adversaires tirent au même instant. Ensuite, lorsqu'un adversaire a tiré, sa nouvelle échéance est `tick_actuel + intervalle_de_tir`. S'il ne possède pas de cible valide à une échéance, il reste prêt et réévalue sa ligne de visée aux ticks suivants jusqu'à ce qu'elle devienne valide. Cette évaluation ne change pas les délais de déplacement.

Une ligne de visée est un rayon cardinal partant de la cellule immédiatement devant le canon dans la direction considérée. La direction doit être légalement atteignable par rotation sur place ; examiner d'abord l'orientation courante, puis les autres dans l'ordre `Up`, `Right`, `Down`, `Left`. La première case de char rencontrée sur ce rayon doit appartenir au joueur ; les cases vides et projectiles ne bloquent pas la visée. Si un char allié se trouve entre l'adversaire et le joueur, ce rayon n'est pas valide. Si un rayon est valide, pivoter sans translater, résoudre un éventuel impact dû à la rotation, puis tirer si l'adversaire existe toujours et la partie est active. La ligne de visée est calculée sur l'état réel de la grille à cette phase du tick.

### 8.7 Tirs et projectiles

Une pression sur `Space` commande un tir dans la direction actuelle du joueur ; le maintien de cette touche permet de tirer à cadence fixe. Une pression brève est mémorisée jusqu'à la prochaine échéance de tir, une seule pression étant tamponnée (aucune file de rafales). Toute tentative effective consomme l'ordre et fixe l'échéance suivante à `tick_actuel + 12`, même quand la cellule de sortie se trouve hors terrain. La direction est celle adoptée à la phase de tir, après les mouvements.

Un projectile est une entité indépendante, composée d'une seule case, avec un identifiant de création croissant, un camp (`Player` ou `Enemy`), une direction, une position et une échéance de déplacement. Il ne change jamais de direction après sa création. Un canon fait partie de la silhouette : en orientation `d`, sa case est `anchor + d`. Le projectile apparait exactement une cellule au-delà du canon, en `anchor + 2*d` :

```text
       ↑
       *    projectile créé
       #    cellule du canon
      #@#   ancre du char joueur
      ###
```

- Si la position d'apparition est en dehors du terrain, aucun projectile n'est créé (la cadence du tir reste consommée).
- Si un char occupe cette position, résoudre immédiatement l'impact et supprimer le projectile ; il n'a pas besoin d'attendre un déplacement.
- Sinon, le projectile est créé à cette position, puis son premier déplacement a lieu après sa propre cadence (5 ticks pour le joueur, 8/7/6 ticks pour les adversaires).
- À chaque échéance, le projectile avance d'une case dans sa direction. Une sortie de terrain le supprime sans effet.
- Si sa position cible appartient à un char, traiter immédiatement l'impact et supprimer le projectile ; il ne traverse pas une cellule occupée.
- Les projectiles ne se heurtent pas entre eux : deux projectiles peuvent se croiser, partager une case ou se dépasser lorsque leurs cadences diffèrent. Dans ces cas, ils continuent indépendamment. Le choix visuel de la cellule à dessiner ne change pas leur existence logique.
- Un projectile reste actif si son char tireur est détruit, jusqu'à impact, sortie ou changement de vague.

### 8.8 Collisions et vies

Le test de collision utilise l'ensemble des cellules portant `1` de la silhouette du char à sa position et dans son orientation actuelles. Toute rencontre entre un projectile et une telle cellule supprime le projectile. Le dommage dépend de son camp :

| Rencontre | Résultat |
|---|---|
| Projectile joueur → char adverse | Adversaire détruit en un impact, +100 au score |
| Projectile adverse → char principal non protégé | −1 vie au joueur |
| Projectile adverse → char principal protégé | Projectile supprimé, aucune perte de vie |
| Projectile → char du même camp | Projectile absorbé, aucun dommage ni point |
| Projectile → projectile | Aucun effet |
| Char → char | Déplacement/rotation bloqué si empreintes occupées communes |
| Char → bordure | Déplacement bloqué |
| Projectile → bordure | Projectile supprimé |

Lorsqu'un projectile hostile touche le joueur et qu'il lui reste des vies, il entre immédiatement en protection jusqu'au tick `impact_tick + 40` (protection active tant que `tick_actuel < fin_protection`). Pendant cette période, il reste à sa position, peut se déplacer et tirer normalement ; tout impact adverse est sans dommage mais consomme le projectile. Aucun autre impact du même tick ne peut retirer une deuxième vie. Lorsqu'il perd sa dernière vie, la partie devient immédiatement `Lost` et tous les traitements ultérieurs du tick cessent. Le dernier état valide reste affiché avec 0 vie ; il n'y a pas de réapparition.

Un adversaire détruit est immédiatement retiré. Les projectiles qui arrivent ensuite dans une ancienne case de ce char ne marquent pas de points supplémentaires. La protection du joueur est indiquée par un motif ou une bordure distincte (sans le faire disparaitre du terrain).

### 8.9 Ordre exact d'exécution d'un tick de Tank

Un ordre stable rend les résultats reproductibles. Pour chaque tick `t` de la vague :

1. Lire les commandes de déplacement/tir mémorisées pour ce tick. Le domaine ne traite jamais les commandes de pause/retour en tant que règles de Tank : la console les traite avant de faire avancer le jeu.
2. Si le joueur est éligible à une tentative de déplacement, effectuer son pivotement et son mouvement.
3. Pour chaque adversaire encore vivant par identifiant croissant, effectuer au plus son action de déplacement si elle est due.
4. Durant chaque rotation ou translation, résoudre immédiatement les projectiles existants intersectant l'empreinte obtenue, par identifiant de projectile croissant. Si un char est détruit ou le joueur n'a plus de vie, respecter immédiatement les conséquences décrites en 8.8.
5. Déplacer tous les projectiles préexistants dont l'échéance est atteinte, par identifiant croissant, au plus d'une case chacun à ce tick. Résoudre chaque rencontre et retirer les projectiles hors terrain ou ayant touché un char. Les autres conservent leur position. Fixer la nouvelle échéance de chaque projectile déplacé à `t + cadence_projectile`.
6. Si le joueur est encore présent et son ordre de tir est éligible, créer son projectile et résoudre son éventuel impact immédiat.
7. Pour chaque adversaire encore vivant, par identifiant croissant, si son échéance de tir est atteinte, appliquer la règle de ligne de visée, le pivotement éventuel et le tir. Résoudre les impacts immédiats. Les projectiles créés aux étapes 6 et 7 ne sont pas déplacés une deuxième fois pendant ce tick.
8. Si le joueur n'a plus de vie, le résultat `Lost` a priorité et aucun bonus de vague n'est appliqué. Sinon, si le dernier adversaire a été détruit au cours du tick, attribuer le bonus de vague et préparer la suivante. Sinon, continuer la partie.

Toute perte de la dernière vie interrompt immédiatement les phases restantes. Le score des destructions déjà effectivement résolues reste acquis. Si le dernier adverse est détruit alors qu'un projectile adverse préexistant peut encore toucher le joueur plus tard dans le même tick, ce projectile est traité avant la décision de changement de vague ; cela fixe clairement la priorité de la défaite.

### 8.10 Représentation et interface

Chaque cellule d'un char est un bloc plein de sa couleur. Le canon et l'ancre peuvent recevoir un motif plus clair, mais la forme générale doit conserver strictement la matrice. Les chars joueurs et adverses se distinguent à la fois par leur couleur et leur silhouette. Les projectiles du joueur et des adversaires sont de petits blocs contrastés au sein d'une seule cellule. Le joueur protégé porte un motif de contour distinct. Lorsque plusieurs projectiles occupent une seule case libre, le rendu affiche prioritairement un projectile adverse, puis un projectile joueur ; si plusieurs du même camp, le plus ancien est utilisé pour la représentation. Cela n'affecte pas la simulation.

Le panneau indique `TANK`, la difficulté, le score, le record de la difficulté, la vague et les vies restantes (3 blocs de vie, chacun rempli ou vide). Le texte des commandes indique flèches pour déplacement/orientation et espace pour tirer. La fin intervient exclusivement lorsque le joueur ne possède plus de vie. Les vagues continuent sans condition de victoire finale et la difficulté n'est pas modifiable pendant la partie.

## 9. Blockfall — blocs tombants

### 9.1 Principe et objectif

Blockfall est un jeu original de pièces tombantes composées de blocs de taille variable. Le joueur déplace, tourne et accélère les pièces sur le terrain commun de 12 × 24. Il cherche à remplir des lignes horizontales. Les lignes pleines disparaissent, les blocs restants se tassent **colonne par colonne**, et d'éventuelles nouvelles lignes pleines déclenchent une cascade. Le jeu se termine lorsqu'une prochaine pièce ne peut plus entrer sur le terrain.

La mécanique de gravité verticale après suppression et le catalogue de pièces de 2, 3 et 5 cases donnent à ce jeu ses propres règles, distinctes d'une reproduction exacte de Tetris. Aucun obstacle, bloc préplacé, niveau de terrain, réserve de pièces ou mouvement automatique latéral n'est introduit.

### 9.2 Terrain, conditions initiales et vitesses

| Paramètre | Valeur |
|---|---|
| Grille logique | 12 × 24, totalement visible |
| Blocs fixés avant le début | 0 |
| Nombre de pièces mobiles | Une à la fois |
| Score initial | 0 |
| Lignes éliminées initiales | 0 |
| Vitesse de translation maintenue | Une tentative toutes les 150 ms (6 ticks) |
| Descente accélérée (`↓`) | Une tentative toutes les 100 ms (4 ticks) |
| Rotation | 90° horaire, une rotation par pression distincte |
| Chute instantanée | Espace, puis fixation immédiate |

| Difficulté | Intervalle de descente naturelle | Cases/seconde (environ) |
|---|---:|---:|
| Facile | 900 ms (36 ticks) | 1,11 |
| Normal | 700 ms (28 ticks) | 1,43 |
| Difficile | 500 ms (20 ticks) | 2 |

L'intervalle de descente naturelle choisi ne change pas au fil des lignes ou du score. La descente accélérée, les translations, les rotations, les types de pièces et les valeurs des scores restent identiques aux trois difficultés. La difficulté n'ajoute pas de pièces différentes ni de blocs préplacés.

### 9.3 Catalogue des pièces original

Une pièce est un ensemble fini de positions relatives (`offsets`) occupées autour d'un pivot `(0,0)`. Le pivot est toujours une cellule réelle de la pièce. Les coordonnées sont celles de l'orientation initiale, appelée orientation zéro. `1` désigne une cellule de la pièce et `0` une absence. Le pivot est indiqué par `@` dans le dessin. Les blocs d'une pièce sont orthogonalement connexes et tous ses offsets sont distincts.

| ID interne (`PieceKind`) | Nom | Cellules | Couleur proposée |
|---|---|---:|---|
| `Domino` | Domino | 2 | `#38BDF8` |
| `Bar3` | Barre triple | 3 | `#A3E635` |
| `Corner3` | Angle court | 3 | `#FBBF24` |
| `Cross5` | Croix | 5 | `#C084FC` |
| `Stair5` | Escalier | 5 | `#F472B6` |
| `Corner5` | Grand angle | 5 | `#FB923C` |

```text
Domino      Bar3       Corner3    Cross5     Stair5     Corner5
            #          #           #         ##          #
@#          @          @#         #@#         @#         #
            #                      #           #         @##
```

Les offsets normatifs, et non les espaces du dessin, déterminent la géométrie :

| Type | Offsets de l'orientation zéro `(dx, dy)` |
|---|---|
| Domino | `(0,0), (1,0)` |
| Bar3 | `(0,-1), (0,0), (0,1)` |
| Corner3 | `(0,-1), (0,0), (1,0)` |
| Cross5 | `(0,-1), (-1,0), (0,0), (1,0), (0,1)` |
| Stair5 | `(-1,-1), (0,-1), (0,0), (1,0), (1,1)` |
| Corner5 | `(0,-2), (0,-1), (0,0), (1,0), (2,0)` |

La géométrie d'une cellule ne change jamais d'échelle à l'intérieur d'une pièce. Une pièce ne peut être ni divisée ni réfléchie manuellement ; après fixation, ses cellules deviennent des blocs indépendants dans le terrain et peuvent être séparées par une cascade.

### 9.4 Génération et prochaine pièce

Une séquence pseudo-aléatoire est générée par lots de six : chaque lot contient exactement un exemplaire de chacun des six types, mélangés uniformément. Lorsque le lot est épuisé, un nouveau lot indépendant est mélangé. Deux pièces identiques peuvent apparaître consécutivement au raccord entre deux lots. Le moteur expose le type de la prochaine pièce afin que le joueur puisse la voir dans le panneau, sans créer une seconde pièce mobile sur le terrain.

Lors de l'initialisation d'une partie, tirer la première pièce et une pièce de prévisualisation. La première est placée dans sa position de départ en état `Waiting` ; aucune gravité ne s'applique avant `Enter`. À la fixation d'une pièce, la prévisualisation devient le type suivant à faire entrer. Si cette entrée réussit, tirer une nouvelle prévisualisation. Si elle échoue, déclencher la défaite sans tirage supplémentaire. L'aléatoire se trouve en Rust ; les tests injectent un lot déterministe ou une source pseudo-aléatoire contrôlée. La difficulté ne modifie pas la distribution.

### 9.5 Placement de départ

Pour une pièce dont les offsets ont les bornes `min_x`, `max_x`, `min_y`, `max_y` :

```text
piece_width = max_x - min_x + 1
left = floor((12 - piece_width) / 2)
anchor_x = left - min_x
anchor_y = -min_y
```

Ainsi, la pièce est centrée sur les colonnes (arrondi à gauche si l'espace résiduel est impair), sa cellule la plus haute se situe en ligne 0 et toutes ses cellules sont dans le terrain. Cette position est normative : aucune nouvelle pièce ne recherche un autre emplacement si son emplacement de départ est occupé. La pièce commence toujours dans son orientation zéro, même si la pièce précédente était tournée.

Si chacune des cellules de la nouvelle pièce est valide et libre de tout bloc fixé, la pièce devient active. Sinon, déclencher `Lost`. Il n'existe pas de lignes cachées ni de pièce partiellement en dehors du terrain. Aucun bloc de la pièce refusée n'est ajouté à la grille ou dessiné hors limites.

### 9.6 Translation et rotation

Un déplacement horizontal est une translation de l'ancre de `(-1,0)` ou `(1,0)`. Une rotation horaire applique à chaque offset `(dx,dy)` la transformation `(-dy,dx)`, sans modifier l'ancre. Quatre rotations successives reconstruisent exactement la géométrie initiale. Les symétries de certaines pièces peuvent donner la même silhouette pour différentes orientations ; cela reste un comportement valide.

Les déplacements et rotations sont atomiques : toutes les cellules de la géométrie candidate doivent être dans les 12 × 24 cases et ne pas chevaucher de bloc fixé. Si une seule cellule échoue, le candidat est entièrement refusé. La position et l'orientation précédentes sont conservées. Aucun décalage automatique près des murs ou autres correction de placement n'est introduit dans cette version. Il n'y a pas de perte de points pour une tentative bloquée.

La première pression distincte de `←` ou `→` peut être exécutée au tick suivant et une touche maintenue répète la translation à une cadence de 6 ticks. Si les deux sont maintenues, la plus récente a priorité. Une pression brève est tamponnée jusqu'à son exécution (la plus récente l'emporte). Un nouvel appui distinct sur une direction rend une tentative éligible au tick suivant, même si la cadence de maintien n'est pas encore écoulée ; après une tentative, la prochaine répétition est fixée à 6 ticks. Cela permet des ajustements précis tout en bornant le traitement à une translation par tick.

Une pression distincte sur `↑` commande une rotation au tick suivant ; plusieurs pressions reçues avant le même tick sont regroupées en une seule rotation. Maintenir `↑` ne fait pas tourner en boucle. Après traitement, le tampon de rotation est vidé.

### 9.7 Descente naturelle, accélérée et instantanée

La descente naturelle est une tentative de translation de l'ancre d'une case vers le bas, à la cadence fixe de la difficulté choisie. Lorsque la partie commence, la première échéance est `tick_de_départ + intervalle_gravité`. Après chaque descente naturelle réussie, fixer la nouvelle échéance à `tick_actuel + intervalle_gravité`.

`↓` déclenche la descente accélérée. Une pression brève est mémorisée jusqu'à la prochaine tentative éligible ; une touche maintenue répète ses tentatives tous les 4 ticks. Une pression nouvelle peut déclencher la première tentative au tick suivant ; après celle-ci, la répétition attend 4 ticks. Une descente accélérée réussie remet également le délai de descente naturelle à `tick_actuel + intervalle_gravité`, afin d'éviter un double déplacement au même tick.

Une seule tentative de descente ordinaire est traitée par tick. Si gravité et descente accélérée sont simultanément dues, retenir la descente accélérée. Si une tentative de descendre d'une case est bloquée par le sol ou un bloc fixé, la pièce est fixée immédiatement dans sa dernière position valide. La pièce peut donc encore être déplacée ou tournée entre le moment où elle touche un support et le prochain essai de descente, mais il n'existe pas de délai de fixation supplémentaire ni de possibilité de repousser arbitrairement l'échéance de la gravité par des déplacements latéraux.

Une pression distincte sur `Space` commande la chute instantanée : effectuer en mémoire toutes les translations verticales valides successives jusqu'à la position la plus basse accessible. Fixer aussitôt la pièce, même si la distance de chute est nulle. Maintenir l'espace ne déclenche aucune chute sur la pièce suivante. Une chute est bornée par la hauteur de 24 cases ; elle ne nécessite pas d'animation ou de minuterie séparée.

### 9.8 Ordre de traitement d'un tick

Chaque tick de Blockfall suit l'ordre :

1. Si une rotation est demandée, essayer au plus une rotation.
2. Si une translation horizontale est éligible, essayer au plus un déplacement horizontal.
3. Si une chute instantanée est demandée, la traiter, fixer la pièce et terminer le traitement de la pièce pour ce tick.
4. Sinon, traiter au plus une tentative de descente : accélérée si éligible, sinon naturelle si échue.
5. Si la tentative de descente est bloquée, fixer la pièce et terminer le traitement de la pièce pour ce tick.
6. Lors d'une fixation, résoudre entièrement les lignes et les cascades, puis tenter l'entrée de la prochaine pièce, sans lui appliquer d'autres entrées ni de gravité dans ce même tick.

À chaque changement de pièce, vider les tampons ponctuels de rotation, translation brève, chute instantanée et descente brève. Si une direction horizontale ou `↓` reste maintenue, elle ne peut agir sur la nouvelle pièce qu'à une nouvelle échéance, respectivement 6 ou 4 ticks après sa création. Une nouvelle pression distincte est admise selon les règles normales. La prochaine échéance de gravité est toujours réinitialisée à la création de la pièce.

### 9.9 Fixation des blocs

Lorsqu'une pièce est fixée, transcrire dans la grille de blocs fixés chacune de ses cellules avec son `PieceKind`. Les cellules de la grille restent immuables, sauf suppression de ligne ou tassement lors de la cascade. Les cellules sont colorées par type d'origine ; elles ne conservent aucune obligation de rester connectées une fois fixées. La pièce active devient absente jusqu'à la création de la suivante.

Une fixation doit toujours s'effectuer à une position entièrement valide. Le moteur ajoute au score autant de points que de cellules de la pièce fixée, soit 2, 3 ou 5 points. Ce score est comptabilisé une fois par fixation. Aucune récompense n'est attribuée pour les pressions, translations, rotations ou distances de chute ; les deux modes de descente sont donc équivalents pour le score.

### 9.10 Élimination des lignes et cascades (mécanique propre à Blockfall)

Après chaque fixation, rechercher toutes les lignes contenant 12 blocs fixés. Si aucune n'est pleine, ne modifier aucune position de la grille : les vides et renfoncements sont conservés tels quels. S'il en existe une ou plusieurs, réaliser le traitement suivant en une seule opération métier :

1. Numéroter la première passe de suppression `c = 1`.
2. Déterminer l'ensemble des lignes entièrement pleines, `k` étant leur nombre. Ne pas les supprimer une par une pendant la détection.
3. Supprimer simultanément tous les blocs de ces `k` lignes. Ajouter `k` au compteur de lignes éliminées. Attribuer `10 × k² × c` points, avec le plafond de score commun.
4. Pour chacune des 12 colonnes, collecter les blocs encore présents de bas en haut. Les replacer en conservant leur ordre relatif, en commençant au bas du terrain (ligne 23), puis vers le haut. Les autres cases de cette colonne deviennent vides. Ce tassement se produit uniquement après une suppression de lignes, jamais à chaque fixation sans ligne complète.
5. Examiner de nouveau toutes les lignes. Si une ou plusieurs sont maintenant pleines grâce au tassement, augmenter `c` de 1 et répéter les étapes 2 à 4. Si aucune ne l'est, terminer la résolution.
6. Créer la prochaine pièce uniquement lorsque la résolution des cascades est complètement terminée.

Un passage de suppression retire au minimum 12 blocs et n'en crée aucun. La procédure est donc bornée par la capacité du terrain. Avec le tassement complet par colonnes, au plus une seconde passe peut être nécessaire : après cette passe, une colonne au moins est vide, donc aucune nouvelle ligne horizontale ne peut être pleine. Le moteur peut néanmoins exprimer le processus par une boucle de résolution bornée, afin de conserver une règle simple.

Exemple de score : une pièce de 3 cellules est fixée (+3), une ligne se remplit (+10), le tassement crée ensuite deux autres lignes pleines (+80, car `10 × 2² × 2`). Le score augmente de 93 au total, et trois lignes sont ajoutées au compteur. L'ensemble de cette résolution est atomique pour la logique ; une représentation visuelle de cascade, si utilisée, ne change jamais le score, les échéances ni les collisions.

Le compteur de lignes est un entier saturant. Il n'est pas utilisé pour accélérer la gravité, car la vitesse est fixée exclusivement par la difficulté sélectionnée.

### 9.11 Défaite et affichage

La partie est perdue lorsque la prochaine pièce ne peut pas être placée entièrement à sa position initiale après la résolution des lignes. Une ligne élevée ou des blocs en rangée 0 ne déclenchent pas à eux seuls une défaite tant que la prochaine pièce peut être placée. La perte s'évalue sur la géométrie du type suivant. Aucun bonus spécifique n'est ajouté à une défaite.

Il n'existe pas de condition de victoire finale ; la partie continue tant que le joueur dispose d'un emplacement initial valide pour chaque prochaine pièce.

Le terrain affiche les blocs fixés dans leur palette et la pièce active avec un contour plus clair ou un motif de remplissage distinct. La prévisualisation de la prochaine pièce se dessine hors du terrain dans un petit cadre du panneau, sans collision ni influence sur la simulation. Elle conserve sa géométrie de référence, normalisée dans son propre cadre. Le panneau contient le titre du jeu, la difficulté, le score, le record de la difficulté, le nombre total de lignes et cette prévisualisation. Entrée après la fin recrée une grille vide, un nouveau lot de pièces et un score zéro, avec la même difficulté.

## 10. Contrats communs des jeux

### 10.1 Catalogue stable

Le catalogue est défini dans le code Rust, non dans SQLite. Il contient uniquement les jeux réellement intégrés à la compilation courante. Le nom visible peut changer sans modifier l'identifiant de stockage. L'ordre est fixe.

| Identifiant stable (`GameId`) | Identifiant sérialisé | Nom affiché | Ordre |
|---|---|---|---:|
| `Snake` | `snake` | SNAKE | 1 |
| `Tank` | `tank` | TANK | 2 |
| `Blockfall` | `blockfall` | BLOCKFALL | 3 |

| Difficulté Rust | Identifiant sérialisé | Libellé |
|---|---|---|
| `Easy` | `easy` | FACILE |
| `Normal` | `normal` | NORMAL |
| `Hard` | `hard` | DIFFICILE |

Ces identifiants sont utilisés dans les vues, les commandes, les tests et SQLite. Ni les index de menu, ni les libellés traduits ne constituent des identifiants persistants. Si un jeu est retiré temporairement du catalogue, ses records ne sont pas supprimés. Un nouvel identifiant ne doit jamais être réutilisé pour un autre jeu.

### 10.2 Types métier proposés

| Type | Responsabilité |
|---|---|
| `Position { x: i16, y: i16 }` | Coordonnée discrète ; calcul des positions candidates. |
| `Direction` | `Up`, `Right`, `Down`, `Left` ; vecteur, opposé et rotation. |
| `Grid<T>` | Stockage optionnel, ordonné par lignes, de 288 cellules ; accès borné. |
| `GameId` | Identité stable des jeux. |
| `Difficulty` | Sélection stable des trois règles de vitesse. |
| `Score` | Valeur non négative `u32`, opérations d'addition saturantes. |
| `Outcome` | `Won`, `Lost`. |
| `Phase` | `Waiting`, `Running`, `Paused`, `Finished(Outcome)`. |
| `Key` | Touche logique, indépendante des événements navigateur. |
| `ActiveGame` | Enum représentative de l'instance de jeu active. |
| `Session` | Identifiant, jeu, difficulté (immuable), phase et compteur actif. |
| `ConsoleState` | Vue, catalogue, sélection, difficulté de menu, session optionnelle, dialogue et records. |
| `RenderCell` / `CellKind` | Cellule visible et catégorie sémantique, pas de données CSS. |

Les types portent leurs propres invariants. `GameId` et `Difficulty` sont des enums plutôt que des chaînes saisies librement. `Position` ne garantit pas par elle-même la validité sur le terrain, car les règles doivent pouvoir calculer et refuser une position hors grille. `Grid<T>` vérifie les indices avant lecture ou écriture ; les opérations ne convertissent une coordonnée signée en indice non signé qu'après vérification des bornes. La taille du stockage est fixe (`GRID_WIDTH * GRID_HEIGHT`), en ordre ligne/colonne ; `Grid<T>` peut être implémenté par un tableau de 288 éléments. Snake et Tank n'ont pas l'obligation d'utiliser un stockage dense pour leur état logique.

### 10.3 Contrat d'intégration d'un jeu

Chaque module de jeu fournit les opérations suivantes, avec des noms de travail à confirmer dans le code. Il ne s'agit pas encore d'une obligation d'implémenter un trait de plugin.

| Opération commune | Contrat |
|---|---|
| `new(difficulty, rng)` | Construit un état initial valide avec score zéro ; RNG seulement si nécessaire. |
| `start(key)` | Détermine si la touche de démarrage est acceptée ; prépare l'entrée initiale éventuelle. |
| `key_down(key)`, `key_up(key)` | Enregistre les actions du jeu en cours, sans accéder au système ni à SQLite. |
| `clear_input()` | Efface les touches/ordres tamponnés, sans modifier le monde. |
| `tick()` | Avance d'un pas de 25 ms en simulation, applique toutes les règles et peut retourner un résultat final. |
| `score()` | Retourne le score courant, toujours dans les bornes communes. |
| `view()` | Produit les cellules et données spécifiques nécessaires à l'affichage. |

Chaque jeu connait sa difficulté et convertit celle-ci en paramètres propres à son moteur. Une solution initiale rustique et idiomatique est un enum `ActiveGame`, contenant des variantes avec leurs états concrets (`Snake(SnakeGame)`, `Tank(TankGame)`, `Blockfall(BlockfallGame)`), et des méthodes qui délèguent par `match`. Lors de la première étape, seule la variante Snake est nécessaire. Les variantes et correspondances sont ajoutées lorsque le jeu suivant est développé.

Cette approche garde les associations explicites et contrôlées par le compilateur, sans objets dynamiques, système de plugins ou types génériques complexes. Le contrat peut être extrait en trait si l'ajout de jeux le justifie, mais l'interface de la console ne doit pas dépendre de l'implémentation interne des moteurs.

Le moteur ne possède pas une seconde phase d'application indépendante : la session coordonnée par la console est la source de vérité de `Waiting/Running/Paused/Finished`. Les jeux ne sont sollicités pour un tick que lorsque la session est `Running`. Ils indiquent un résultat final au besoin ; ils n'effectuent pas directement la navigation du menu, la sauvegarde du record ou la création d'une nouvelle session. C'est la console qui interprète le résultat, termine la session et demande la persistance.

### 10.4 Contrat du rendu

Les jeux fournissent la même dimension logique au frontend, une liste de cellules occupées et des informations de HUD. La liste finale est sans doublon de position et ordonnée par ligne puis colonne. Les éléments vides sont dessinés par le renderer commun ; ils ne sont pas transmis un à un. Les conflits visuels possibles de Tank (plusieurs projectiles dans une case) sont résolus avant création de l'état affichable selon les règles de présentation, jamais en supprimant un projectile logique.

Les catégories de cellules sont des données sémantiques distinctes, par exemple : `snake_head`, `snake_body`, `food`, `player_tank`, `enemy_tank`, `player_projectile`, `enemy_projectile`, `falling_block`, `fixed_block`. Les cellules d'un char peuvent porter une propriété `part` (`center`, `barrel`, `body`) ou un marqueur de protection ; celles de Blockfall portent leur type de pièce. Aucune couleur CSS, dimension en pixels ou instruction Canvas n'est stockée dans le moteur.

## 11. Architecture Rust et Tauri

### 11.1 Stack proposée et responsabilités

| Technologie | Rôle |
|---|---|
| Rust | Tous les modèles métier, simulation, états, catalogue, difficulté, records et accès disque. |
| Tauri | Fenêtre desktop, commandes IPC, accès aux répertoires de l'application et cycle de vie. |
| TypeScript (vanilla) | Capture clavier, communication avec Rust, adaptation de fenêtre, rendu des vues et coordination des demandes d'actualisation. |
| HTML Canvas | Dessin du terrain, des blocs occupés et de la prévisualisation de pièce. |
| HTML/CSS | Structure de la console, menu, dialogues, score, thème et mise en page. |
| SQLite / `rusqlite` | Persistance locale avec accès SQL depuis Rust uniquement. |
| `serde` | Conversion explicite des contrats Rust ↔ TypeScript. |
| Source pseudo-aléatoire Rust | Génération uniforme de nourriture et mélange des lots de pièces ; `rand` est un candidat. |

Aucune obligation de framework frontend React, Vue, Angular, ni d'ORM. Aucun serveur HTTP métier. Le frontend est un client de la logique Rust dans la même application desktop. Les versions des dépendances devront être choisies ensemble au moment de l'initialisation, compatibles avec le template Tauri installé ; elles ne sont pas inventées dans ce document.

### 11.2 Découpage en couches

```text
WINDOW / WEBVIEW
 ├─ clavier, rendu, menus et affichage TypeScript
 └─ IPC Tauri                           (adaptateur)
           │
RUST      ▼
 ├─ commands / dto                     (contrats de frontière)
 ├─ runtime                           (coordination, horloge, persistance)
 ├─ console                           (navigation et session)
 │      └─ games                      (délégation au jeu actif)
 │             ├─ snake
 │             ├─ tank
 │             └─ blockfall
 │                  └─ grid, game, input (types partagés)
 └─ storage                           (accès aux records)
        └─ SQLite
```

- `grid`, `game`, `input` et les règles des jeux ne dépendent pas de Tauri, de SQLite, de Canvas ou du système d'exploitation. Les tests peuvent les exécuter directement.
- `games` connait les moteurs concrets et applique le contrat commun.
- `console` connait le catalogue, la sélection, la difficulté et la session active. Elle ne calcule pas leurs collisions.
- `runtime` est la coordination entre l'horloge réelle, la console et le stockage. Il est responsable de déclencher une mise à jour persistante lorsque la console produit le résultat d'une session et de rendre ce résultat à l'interface.
- `storage` manipule uniquement les identifiants de jeu, les difficultés et les scores ; il ne dépend pas de l'état interne des jeux ni des commandes de clavier.
- `commands` convertit et valide la requête IPC puis délègue, sans introduire de règles métier. `dto` définit la représentation sérialisable de l'état.

Les dépendances vont de l'extérieur vers l'intérieur. Les moteurs de jeu ne font pas de `invoke`, ne manipulent pas une fenêtre et ne lancent pas de SQL. Les informations tactiles, pointeurs et événements DOM n'entrent pas dans les structures métier.

### 11.3 Arborescence cible

Cette organisation suit la convention de modules `nom.rs` accompagné d'un répertoire `nom/` pour les sous-modules. Elle est une cible à terme : créer un module seulement lorsqu'il devient utile. Il est préférable de commencer un moteur dans un seul fichier cohérent puis de séparer état, règles et présentation quand sa taille et ses responsabilités le justifient. Les dossiers vides de Tank et de Blockfall ne doivent pas être créés uniquement pour anticiper.

```text
block-games/
├── README.md
├── .gitignore
├── package.json
├── tsconfig.json
├── vite.config.ts                  # si Vite est choisi avec le template TypeScript
├── index.html
├── src/
│   ├── main.ts                     # démarrage de l'interface
│   ├── console/
│   │   ├── input.ts                # capture, relâchement, focus
│   │   ├── navigation.ts           # projection des vues, pas état métier
│   │   ├── scheduler.ts            # sollicitation de ticks / demandes IPC
│   │   └── layout.ts               # taille de fenêtre, géométrie d'affichage
│   ├── rendering/
│   │   ├── grid.ts                 # grille commune, fond et cellules
│   │   ├── theme.ts                # styles visuels des CellKind
│   │   └── hud.ts                  # projection commune des scores, états
│   ├── games/
│   │   ├── snake.ts                # présentation spécifique, si utile
│   │   ├── tank.ts                 # présentation du HUD vies / vague
│   │   └── blockfall.ts            # prévisualisation / nombre de lignes
│   ├── tauri.ts                    # client IPC, sérialisation des requêtes
│   ├── types.ts                    # contrats DTO et unions TypeScript
│   └── styles.css                  # châssis, menu, thème, mise en page
├── src-tauri/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/              # configuration générée, limitée au nécessaire
│   ├── icons/                      # icônes du produit
│   ├── migrations/
│   │   └── 0001_initial.sql        # schéma SQLite version 1
│   ├── src/
│   │   ├── main.rs                 # point d'entrée de l'exécutable
│   │   ├── lib.rs                  # montage de l'application Tauri
│   │   ├── commands.rs             # get_snapshot, dispatch
│   │   ├── dto.rs                  # contrats sérialisables IPC
│   │   ├── runtime.rs              # horloge et coordination des effets
│   │   ├── console.rs              # navigation et cycle de vie
│   │   ├── console/
│   │   │   ├── session.rs          # session et identité de tentative
│   │   │   └── catalog.rs          # catalogue et ordre des jeux
│   │   ├── game.rs                 # GameId, Difficulty, Phase, Score, Outcome
│   │   ├── grid.rs                 # Position, Direction, Grid<T>, dimensions
│   │   ├── input.rs                # touche logique et tampons communs si utiles
│   │   ├── games.rs                # ActiveGame et déclaration des moteurs
│   │   ├── games/
│   │   │   ├── snake.rs            # moteur Snake, API du module
│   │   │   ├── snake/              # optionnel après croissance du fichier
│   │   │   │   ├── state.rs
│   │   │   │   └── rules.rs
│   │   │   ├── tank.rs             # moteur Tank, API du module
│   │   │   ├── tank/
│   │   │   │   ├── shape.rs        # matrices, rotations et empreintes
│   │   │   │   ├── state.rs        # chars, projectiles, vies et vagues
│   │   │   │   ├── movement.rs     # mouvement, collisions de chars
│   │   │   │   ├── projectile.rs   # tir, déplacement et impacts
│   │   │   │   └── opponent.rs     # comportement et réaction adverse
│   │   │   ├── blockfall.rs        # moteur Blockfall, API du module
│   │   │   └── blockfall/
│   │   │       ├── piece.rs        # catalogue, offsets, rotation, lot
│   │   │       ├── state.rs        # grille fixée, pièce active et cadence
│   │   │       └── rules.rs        # descente, fixation, lignes et cascades
│   │   └── storage.rs             # API publique interne de persistance
│   │       └── storage/
│   │           ├── database.rs    # connexion, schéma, migration
│   │           └── scores.rs      # lectures et upsert des records
│   └── tests/                     # intégration avec API publique limitée
│       └── scores.rs               # test SQLite temporaire lorsque nécessaire
└── docs/
    ├── project.md                  # référence commune issue du présent document
    └── games/
        ├── snake.md
        ├── tank.md
        └── blockfall.md
```

Dans cette arborescence, le nom du dépôt et du package Cargo est proposé sous la forme `block-games`. Le nom d'un crate utilisé dans un chemin Rust ne comporte pas de tiret ; le code peut choisir explicitement un nom de bibliothèque `block_games_lib` pour le montage Tauri, avec les tests d'intégration qui importent ce même nom. Conserver le nom généré par le template si différent, à condition qu'il reste cohérent. `main.rs` ne contient que le point d'entrée et l'appel au démarrage défini dans `lib.rs`. Il n'est pas nécessaire de transformer le dépôt en workspace multi-crates dès maintenant.

Le document de référence peut être conservé d'un bloc dans le projet ChatGPT ; `docs/project.md` et les spécifications par jeu représentent une organisation documentaire future dans le dépôt. Éviter les copies divergentes : une modification de règle doit être appliquée à sa source de vérité documentaire.

### 11.4 Convention de modules et responsabilité des fichiers

En Rust, un module déclaré par `mod snake;` dans `games.rs` peut être chargé depuis `games/snake.rs`. Les sous-modules déclarés dans ce fichier se trouvent sous `games/snake/`. La forme `games/snake/mod.rs` est une autre convention valide, mais celle choisie ici est `snake.rs` et ses sous-modules. On ne crée pas simultanément `snake.rs` et `snake/mod.rs` pour le même module.

Exemple de structure de déclaration initiale, illustratif et non un code complet de l'application :

```rust
// src-tauri/src/lib.rs
mod commands;
mod console;
mod dto;
mod game;
mod games;
mod grid;
mod input;
mod runtime;
mod storage;

// src-tauri/src/games.rs, lors de l'intégration de Snake
mod snake;
// Plus tard : mod tank; mod blockfall;
```

Les fichiers ne sont ni des unités de chargement indépendantes ni des espaces de stockage dynamiques. Ils appartiennent à l'arbre des modules de la crate. Les fonctions de simulation et les règles qui changent ensemble restent proches de leur état, et les sous-modules ne sont exposés que lorsqu'un autre module doit réellement les utiliser.

### 11.5 Conventions de nommage et de style

| Élément | Convention | Exemple |
|---|---|---|
| Modules, fichiers, fonctions, méthodes, variables | `snake_case` | `move_player`, `best_score`, `next_fire_tick` |
| Structs, enums, traits, variantes | `PascalCase` | `TankGame`, `GameId`, `Hard` |
| Constantes | `SCREAMING_SNAKE_CASE` | `GRID_HEIGHT`, `TICK_MS` |
| Dépôt / package Cargo | minuscules + tirets | `block-games` |
| Champs transmis en JSON | `camelCase` pour les champs, `snake_case` pour les discriminants | `gameId`, `remainingLives`, `difficulty_select` |
| Identifiants persistants | minuscules stables | `blockfall`, `hard` |

Le code source, les identifiants et idéalement les commentaires techniques sont rédigés en anglais (convention proposée). Les libellés visibles de l'application sont en français ; les noms propres des jeux en anglais sont conservés. Les commentaires expliquent les invariants, choix difficiles ou subtilités des collisions ; ils ne paraphrasent pas systématiquement la ligne de code.

- Préférer les valeurs et types explicites aux « magic numbers ». Les constantes réellement globales vivent dans leur module partagé, les tables de vitesse et règles chiffrées appartiennent à leur jeu.
- Garder les champs privés lorsque possible ; `pub(crate)` est préférable à `pub` pour les éléments internes qui doivent être partagés. Exposer seulement ce qui est nécessaire aux autres modules et aux tests de frontière.
- Utiliser `Option` pour une absence normale (nourriture après victoire, record absent, pièce refusée, session absente) et `Result` pour une opération qui peut échouer (base de données, requête malformée, erreur d'initialisation). Une collision de jeu prévue n'est pas une erreur technique.
- Respecter le modèle de possession et d'emprunt Rust. Ne pas multiplier les `clone()` d'un état complet afin de contourner les emprunts ; les snapshots sont des projections vers des DTO et les petites valeurs peuvent être `Copy` lorsque cela convient.
- Éviter `unsafe`, `unwrap()` et `expect()` dans les chemins pouvant échouer normalement ; réserver éventuellement les assertions aux invariants démontrés ou aux tests. Aucune panique ne doit être nécessaire pour signaler une touche invalide ou une collision.
- Ne pas ajouter de bibliothèques inutiles ; chaque dépendance répond à une responsabilité claire. Pour les erreurs partagées, un enum d'erreur métier et des conversions explicites suffisent au début ; une bibliothèque d'erreurs peut être adoptée si elle apporte une valeur concrète.
- Formater via `cargo fmt`, analyser via `cargo clippy`, tester via `cargo test`. Les avertissements significatifs sont corrigés plutôt qu'ignorés globalement. `Cargo.lock` est versionné pour cette application.
- Le code doit rester compréhensible sans avoir à parcourir tous les modules de l'application pour lire une règle d'un seul jeu.

### 11.6 Possession de l'état, concurrence et horloge

L'application possède une seule instance de `Runtime`, via un état géré par l'adaptateur Tauri. Elle contient notamment la console, l'adaptateur d'horloge, le dépôt de scores et les résultats/cache nécessaires à l'affichage. Le domaine reste séquentiel. Qu'une commande IPC soit reçue depuis une autre tâche n'autorise pas deux mutations simultanées de la session.

Une solution initiale est un verrou de synchronisation sur le service Rust, avec section critique bornée, et aucune attente `await` pendant la possession d'un verrou synchrone. Les accès SQLite sont rares (démarrage, fin de partie, nouvelle tentative après erreur) et exécutés hors du rendu et du chemin normal de chaque tick. Si l'API d'intégration utilise des fonctions asynchrones, déporter les opérations SQLite bloquantes vers un contexte adapté après vérification de leurs contraintes de partage. Le traitement doit rester ordonné : un effet de fin de partie ne peut pas mettre à jour l'interface d'une autre session. Une opération de stockage porte l'identifiant de la session et sa paire `(GameId, Difficulty)`.

Le domaine n'a pas de thread autonome par jeu. La simulation ne s'exécute jamais en parallèle pour deux jeux. L'horloge et le cycle de vie appartiennent à la console/runtime ; les cadences sont paramétrées dans les moteurs. Le registre des jeux et la base ne sont pas initialisés à chaque requête IPC.

## 12. Frontend TypeScript et Canvas

### 12.1 Responsabilités

Le frontend est un renderer et un adaptateur d'entrée. Il respecte l'état renvoyé par Rust, même si aucun mouvement n'arrive lors d'un tick. Il ne crée pas de nourriture, ne génère pas de chars, ne résout pas une ligne, ne décide pas d'une collision et ne calcule pas le score. Il ne lit ni n'écrit directement SQLite.

Une structure minimale suffisante pour commencer comprend un point d'entrée, un client Tauri, des types partagés, un capteur clavier, un renderer de grille, un renderer HUD et une feuille de style. Les dossiers de présentation spécifiques sont ajoutés lorsqu'un jeu possède de vraies informations propres à mettre en forme.

### 12.2 HTML et CSS

Le DOM constitue l'habillage de la console. Un seul Canvas principal est créé et réutilisé pendant toute la durée de vie de la fenêtre ; il n'est ni remplacé à chaque jeu ni redimensionné à chaque tick. Les panneaux de score, textes et dialogues peuvent profiter du DOM pour être lisibles, stylés et accessibles au clavier. Le focus est indiqué visuellement ; les messages d'état importants peuvent être annoncés à un lecteur d'écran sans annoncer chaque mouvement de jeu.

Le layout évite les barres de défilement dans la vue normale. Les textes de commande utilisent des abréviations cohérentes ; les grands scores doivent rester visibles sans débordement. Le châssis, les espacements et couleurs sont centralisés via des variables CSS et une feuille de thème. Les couleurs du Canvas sont issues du même thème que celui du DOM ; les catégories des cellules proviennent du DTO, non de noms de classes dictés par les règles du jeu.

### 12.3 Rendu commun

Le renderer reçoit un snapshot et la taille de rendu calculée par le layout. Il efface le Canvas, peint le fond et les 12 × 24 cases, puis les cellules occupées. Un cadre commun entoure la surface. Il peut mettre en cache le fond de grille tant que taille et thème ne changent pas. Le redessin est déclenché quand un snapshot nouveau ou une modification de taille l'exige ; les appels d'affichage peuvent être regroupés avec `requestAnimationFrame`. L'affichage n'est pas une simulation supplémentaire.

Chaque jeu utilise le même mapping `pixel_x = cell.x * cell_size`, `pixel_y = cell.y * cell_size`, avec le retrait visuel du bloc. Les chars multi-cellules sont reçus comme cellules occupées ; le renderer ne recalcule pas leurs matrices. L'interface peut donner un léger effet visuel au bloc sélectionné, sans faire croire que le joueur occupe une autre case. Les animations ne bloquent pas la communication avec Rust ni les entrées. Aucun jeu n'exige un Canvas de résolution logique différente.

### 12.4 Capture, ordonnanceur et file de requêtes

À l'initialisation, appeler une seule fois la commande de récupération de l'état. Ensuite, la capture clavier transforme les événements physiques en pressions/relâchements abstraits. Le client associe chaque événement au `viewId` visible lors de sa capture. Une file petite et bornée, avec au plus une requête IPC en vol, sérialise les actions utiles. Les appels de tick sont coalescés : un seul appel d'actualisation peut attendre ; aucun empilement massif de `setInterval` ne doit se produire quand le backend tarde à répondre.

Le scheduler se met en route uniquement après réception d'un état `Running` admissible. Lorsqu'une session est suspendue, terminée ou détruite, supprimer le minuteur et toute demande de tick en attente. Le client ne réessaie pas automatiquement un événement clavier après une erreur réseau/IPC, afin de ne pas le jouer deux fois. En cas de débordement exceptionnel de la file ou d'incohérence d'entrée, vider les commandes de jeu encore en attente, transmettre une demande de suspension/nettoyage, puis exiger une reprise manuelle. Une perte de focus ou une géométrie inutilisable purge les actions de jeu en attente et transmet prioritairement l'état de fenêtre après l'appel déjà en vol. Cet événement ne doit pas faire rattraper des ticks en arrière-plan.

Le code JavaScript du jeu Serpent fourni est une référence : `invoke`, `keydown`, accès au Canvas, fond quadrillé, blocs et redessin après réponse. Dans Block Games, la coordination ne sera pas dupliquée dans trois scripts de jeu : un seul ordonnanceur, une seule capture et un seul renderer commun. TypeScript apporte des contrats typés, tout en conservant cette simplicité.

## 13. Communication entre Rust et le frontend

### 13.1 Contrat IPC initial proposé

L'API de frontière reste petite. On peut commencer avec deux commandes Tauri :

| Commande | Entrée | Sortie |
|---|---|---|
| `get_snapshot` | aucune | État complet actuel de la console, sans mutation. |
| `dispatch` | `request` (enum d'événement sérialisé) | État complet après traitement de l'événement, ou erreur d'API si la requête est invalide. |

Les noms sont des propositions de contrat à valider. Une seule commande de dispatch permet de gérer les événements de manière cohérente pour tous les jeux au lieu de multiplier `tick_snake`, `tick_tank`, `rotate_blockfall`, etc. Le mode d'initialisation de `invoke` (import du toolkit ou passerelle Tauri) sera celui du template retenu, sans imposer un accès global si ce n'est pas nécessaire.

### 13.2 Requêtes typées

La valeur `request` est une union discriminée reconnue également par les types TypeScript, avec champs `camelCase` et valeurs d'enum sérialisées en `snake_case`. La console démarre avec :

| `kind` | Données | Effet |
|---|---|---|
| `key_down` | `key`, `viewId` | Appui nouvellement reconnu ; navigation ou action du jeu actif. |
| `key_up` | `key`, `viewId` | Relâchement ; ne crée pas une action ponctuelle supplémentaire. |
| `advance` | `sessionId`, `viewId` | Demande de progression en temps réel ; Rust décide des ticks effectivement dus. |
| `window_state` | `focused`, `visible`, `layoutUsable` | État explicite de fenêtre, indépendant du token de vue. Suspend si une condition devient négative. |
| `suspend_input` | aucun | Nettoie les commandes et suspend si nécessaire après erreur ou saturation d'entrée. |

Les touches sérialisées sont `up`, `right`, `down`, `left`, `enter`, `space`, `pause`, `escape`, `retry`. Le frontend ne transmet ni un score, ni un déplacement calculé, ni un nombre de ticks arbitraire, ni une durée fournie par le clavier, ni des commandes SQL. Toutes les valeurs sont validées par désérialisation Rust. Un événement bien formé dans un contexte non applicable est ignoré, en retournant le snapshot courant plutôt qu'une erreur fatale.

`viewId` est un token opaque de contexte qui change lors d'une transition de vue, d'ouverture/fermeture de dialogue ou de phase pertinente. `sessionId` identifie une tentative et demeure inchangé pendant ses phases. Les deux identifiants sont des chaînes (par exemple des compteurs monotones sérialisés en décimal) afin d'éviter les problèmes de précision numérique du frontend et de ne pas dépendre de l'index de sélection. Tout événement d'entrée à token ancien ou tick d'une ancienne session est ignoré. Le runtime avance les ticks dus pour les requêtes d'entrée valides uniquement tant que la session est active, puis vérifie de nouveau le token : si un tick a terminé la partie et changé le contexte, l'ancienne touche ne peut pas être réinterprétée comme une demande de rejouer. Les événements de suspension/perte de focus sont traités avant tout rattrapage, en abandonnant le retard non simulé pour ne pas faire évoluer un jeu devenu inactif.

### 13.3 Snapshot commun

Un snapshot est une projection immuable, cohérente et sérialisable de l'état au moment de la réponse. Il contient au minimum :

- `revision` : identifiant de révision monotone (chaîne décimale), pour éviter d'écraser un affichage récent par une réponse ancienne ;
- `viewId`, `screen` (`menu`, `difficulty_select`, `game`) et les sélections courantes ;
- `catalog` : jeux jouables ordonnés, libellés, trois difficultés et records (ou statut de lecture) ; le record global et sa difficulté sont dérivés des records disponibles ;
- `grid` : `width = 12` et `height = 24` lorsque le jeu est affiché (la dimension ne dépend pas du jeu) ;
- `session` : facultative, avec `sessionId`, `gameId`, `difficulty`, `phase`, `outcome` facultatif en fin, `score`, `bestScore`, `scoreStorageStatus`, `cells`, `hud` ;
- `dialog` : confirmation facultative, choix courant et motif ;
- `storageStatus` : disponibilité de la persistance et message exploitable par l'interface.

Pour chaque record, l'état distingue `known` (valeur numérique), `missing` (lecture réussie mais aucune ligne) et `unavailable` (lecture impossible). Un record nul (`score = 0`) est un record valide, non une absence. Le panneau affiche `—` pour un record absent et une indication d'indisponibilité lorsque la lecture a échoué, sans les confondre. Les champs de HUD spécifiques sont des unions discriminées, par exemple `tank` avec `remainingLives` et `wave`, `blockfall` avec `clearedLines` et `nextPiece`. Les données de prévisualisation fournissent les offsets normalisés de la pièce, afin que le frontend ne duplique pas son catalogue métier.

Exemple schématique de `session` dans un snapshot, volontairement abrégé aux cellules illustrées :

```json
{
  "sessionId": "3",
  "gameId": "snake",
  "difficulty": "normal",
  "phase": "running",
  "outcome": null,
  "score": 0,
  "bestScore": { "kind": "known", "score": 24 },
  "scoreStorageStatus": "idle",
  "cells": [
    { "x": 8, "y": 5, "kind": "food" },
    { "x": 4, "y": 12, "kind": "snake_body" },
    { "x": 5, "y": 12, "kind": "snake_body" },
    { "x": 6, "y": 12, "kind": "snake_head" }
  ],
  "hud": { "kind": "snake" }
}
```

Le frontend vérifie les catégories attendues et ne fait pas circuler de données internes non nécessaires (état complet du RNG, connexion SQL, structures de verrouillage). Une erreur d'IPC réelle retourne un code stable et un message utile, par exemple `INVALID_REQUEST` ou `INTERNAL_STATE_ERROR` ; les détails internes sont journalisés côté Rust. Une indisponibilité du stockage est exprimée dans l'état normal de la console, et ne bloque pas le déplacement des jeux.

### 13.4 Ordre, stabilité et cas d'erreur

Un `dispatch` réussi ne nécessite pas un second `get_snapshot` systématique. Il renvoie directement la projection après mutation. Le frontend ne conserve pas une deuxième vérité métier basée sur des modifications anticipées ; il dessine la dernière réponse acceptée. La révision peut être comparée comme entier représenté par une chaîne (conversion exacte en `BigInt` côté rendu si nécessaire) ; jamais comme un flottant arbitraire. Une réponse d'un contexte ancien ne doit ni réactiver un scheduler arrêté, ni redessiner un jeu détruit.

Lors d'une erreur de transport ou d'état inattendue, l'interface arrête ses demandes de tick, vide ses entrées en attente, signale l'erreur et tente de synchroniser l'état par `get_snapshot` et suspension d'entrée si le backend redevient disponible. Le joueur doit reprendre manuellement ; on ne rejoue pas les anciennes commandes. Une difficulté de stockage n'est pas une telle panne de simulation (voir section 14).

## 14. SQLite et meilleurs scores

### 14.1 Règle fondamentale — confirmée par le porteur du projet

Les meilleurs scores sont enregistrés **par jeu et par difficulté**, indépendamment des autres combinaisons. Pour trois jeux avec trois difficultés chacun, il existe neuf emplacements de record possibles, mais seules les lignes effectivement enregistrées sont stockées.

| Jeu | Facile | Normal | Difficile |
|---|---|---|---|
| Snake | record `snake/easy` | record `snake/normal` | record `snake/hard` |
| Tank | record `tank/easy` | record `tank/normal` | record `tank/hard` |
| Blockfall | record `blockfall/easy` | record `blockfall/normal` | record `blockfall/hard` |

Un record de Snake en Normal n'écrase ni celui en Facile ou Difficile, ni un record de Tank ou de Blockfall. Aucun compte joueur ni numéro de partie n'entre dans cette clé. Les scores ne sont pas synchronisés entre plusieurs installations de l'application et ne sont pas des classements en ligne.

### 14.2 Emplacement et initialisation

Le stockage est une base SQLite locale proposée sous le nom `block-games.sqlite3`, dans le répertoire de données de l'application résolu par Tauri pour l'utilisateur courant. Ne pas la placer dans le répertoire `src`, dans une ressource embarquée en lecture seule, à côté du binaire installé, ni dans le dépôt Git. Préserver le même identifiant d'application lors des mises à jour pour éviter de changer involontairement de répertoire de données.

Au démarrage, le service Rust crée le répertoire de données si besoin, ouvre ou crée la base, applique les migrations requises, puis lit les records. Un temps d'attente de verrou SQLite borné (par exemple 250 ms) est proposé pour éviter un blocage prolongé en cas de base occupée. SQLite n'est pas consulté à chaque déplacement ni à chaque rafraichissement Canvas. Les tests utilisent une base en mémoire ou un fichier temporaire isolé.

La stratégie de schéma proposée utilise des migrations SQL numérotées et `PRAGMA user_version`. La première installation applique `0001_initial.sql` dans une transaction et passe la version du schéma à 1 si la migration réussit. L'application ne valide pas la migration si l'opération échoue. Une version existante reconnue n'est pas recréée. Une base de schéma inconnu ou de version supérieure doit être signalée sans effacer ses données. Le précédent schéma documentaire à une colonne d'identifiant n'est pas considéré comme une migration réellement déployée : si une ancienne base incompatible existe un jour, prévoir une migration explicite sans lui inventer des difficultés.

### 14.3 Modèle physique

```sql
CREATE TABLE high_scores (
    game_id TEXT NOT NULL CHECK (length(trim(game_id)) > 0),
    difficulty TEXT NOT NULL
        CHECK (difficulty IN ('easy', 'normal', 'hard')),
    score INTEGER NOT NULL
        CHECK (typeof(score) = 'integer' AND score BETWEEN 0 AND 4294967295),
    PRIMARY KEY (game_id, difficulty)
);
```

| Champ | Description |
|---|---|
| `game_id` | Identifiant technique stable du jeu, validé par le catalogue Rust lors d'une écriture. |
| `difficulty` | Identifiant stable d'une des trois difficultés. |
| `score` | Meilleur résultat terminé et effectivement enregistré, de 0 à `u32::MAX`. |

La clé primaire composite `(game_id, difficulty)` suffit. Aucun `id` numérique artificiel, aucun champ `created_at`, `updated_at`, `player_id`, historique de partie ou table des jeux ne sont nécessaires pour cette version. Le catalogue des jeux et les difficultés sont définis dans Rust. Les identifiants d'un ancien jeu conservés en base ne sont pas supprimés lors de la lecture, même si le jeu ne figure pas dans le catalogue courant. Les versions ultérieures pourront ajouter des champs par migration documentée, jamais en détruisant la table des scores.

### 14.4 Écriture atomique d'un record

La persistance intervient à la suite d'une victoire ou d'une défaite normale, une fois par session sauf nouvelle tentative explicitement demandée après erreur. Rust utilise le score final du moteur, l'identifiant du jeu actif et sa difficulté immuable. L'interface ne peut pas choisir elle-même les valeurs à enregistrer.

La requête paramétrée ci-dessous crée un record s'il manque, ou l'augmente seulement lorsque le score candidat le dépasse strictement :

```sql
INSERT INTO high_scores (game_id, difficulty, score)
VALUES (?1, ?2, ?3)
ON CONFLICT (game_id, difficulty) DO UPDATE
SET score = excluded.score
WHERE excluded.score > high_scores.score;
```

Le service `scores` effectue la comparaison, l'upsert et la lecture du résultat dans une transaction SQLite, de préférence une transaction d'écriture immédiate pour éviter une course entre la lecture du précédent record et sa mise à jour. Il utilise des paramètres typés et ne concatène jamais d'entrées dans le SQL. Il retourne après succès du commit : la valeur précédente éventuelle, la meilleure valeur désormais enregistrée, et une indication de nouveau record. Une écriture égale ou inférieure n'écrase pas la ligne. La première partie normalement terminée avec un score de 0 crée un record zéro, qui reste distinct d'un record absent.

Exemple : si les enregistrements `snake/easy=35`, `snake/normal=12` et `tank/normal=400` existent, finir Snake en Normal avec 27 points donne uniquement `snake/normal=27`. Finir ensuite avec 20 points laisse 27 inchangé. Aucun des deux autres records n'est affecté. En cas d'abandon avec 100 points en Snake Normal, son record reste à 27.

La mise à jour reste idempotente : réessayer le même score après une réponse interrompue ne crée pas de doublon et ne diminue jamais un record. Si la réponse de commit a été incertaine, la nouvelle tentative relit la valeur réelle. Il ne faut pas annoncer « Nouveau record » au seul motif que le score en mémoire est supérieur au cache.

### 14.5 Lecture et affichage

Pour une paire :

```sql
SELECT score FROM high_scores
WHERE game_id = ?1 AND difficulty = ?2;
```

Tous les records des jeux installés peuvent être chargés en cache au démarrage. Le service ne crée pas de lignes artificielles à zéro pendant la lecture. Une combinaison sans ligne renvoie `Missing`. Dans le menu principal, le meilleur score global éventuel d'un jeu peut être calculé à partir de ses trois lignes ; il s'agit d'un affichage dérivé, pas d'un quatrième record en base. En cas d'égalité globale, afficher la difficulté la plus élevée parmi les records ex aequo (`hard`, puis `normal`, puis `easy`). Dans le menu de difficulté et dans le jeu, afficher uniquement le record de la paire sélectionnée.

- Pendant la partie, le score courant est affiché à côté du record existant. Une amélioration possible ne modifie pas SQLite.
- Après sa fin, actualiser le cache du seul record concerné à partir du résultat réel renvoyé par SQLite. Le menu et la partie suivante reflètent immédiatement cette valeur.
- Après redémarrage, les records sont reconstruits depuis la base, pas depuis un stockage navigateur ni un objet JavaScript.
- Le meilleur score global est indisponible si la lecture des records est en échec ; ne pas traiter l'échec comme neuf lignes absentes.

### 14.6 Erreurs et nouvelle tentative

Une panne de stockage ne doit pas effacer le fichier ni rendre le moteur injouable. Si la base ne peut être initialisée ou lue, la console affiche « Records indisponibles » et permet de choisir un jeu. Une pression sur `R` dans le menu, l'écran de difficulté ou l'attente du jeu réessaie l'initialisation/lecture si une erreur est présente. En cours de partie, cette touche ne réalise aucune requête SQL. Les détails techniques éventuels restent dans les journaux de Rust.

À la fin d'une partie, le runtime tente l'écriture du score final. Le snapshot de fin reflète un statut explicite : `pending` si l'effet n'est pas encore résolu, `new_record` ou `unchanged` après commit réussi, `failed` lorsque la sauvegarde échoue ou ne peut pas être confirmée. Tant qu'une tentative est en attente, une nouvelle partie ne commence pas et les requêtes de transition sont ignorées. En `failed`, conserver le score final et l'identité immuable de la session en mémoire. `R` réessaie l'opération atomique ; si elle réussit, lever l'avertissement. Le dernier record effectivement connu peut rester visible, identifié comme non actualisé ; aucune valeur inventée n'est affichée. Si le joueur demande de rejouer ou de quitter l'écran de fin malgré l'échec, afficher une confirmation « Le score n'a pas pu être sauvegardé. Continuer ? », avec `NON` sélectionné. Annuler conserve l'état, confirmer permet de poursuivre et met fin à la possibilité de réessayer depuis cette session. Les scores déjà enregistrés dans SQLite ne sont pas perdus du fait d'une erreur sur le nouveau score.

La sauvegarde d'une partie en cours et d'un résultat non encore soumis au moment d'une fermeture système forcée n'est pas garantie. Aucun mécanisme de reconstitution de partie ou de récupération de résultats non persistants n'est prévu dans cette phase.

### 14.7 Interface du dépôt de scores

La couche `storage::scores` expose à la coordination une API de type `get(game, difficulty)`, `list()` et `save_if_higher(game, difficulty, candidate) -> Result<SaveResult, StorageError>`. Le service gère connexion, schéma, transactions et conversion sûre `u32` ↔ entier SQLite. Il ne construit aucun élément visuel, ne choisit pas une difficulté et ne connait pas la condition de victoire d'un jeu. Le détail de `rusqlite` reste derrière cette API afin de pouvoir remplacer l'adaptateur sans réécrire la console.

## 15. Robustesse et exigences non fonctionnelles

### 15.1 Contraintes de produit

- L'expérience de jeu fonctionne entièrement hors ligne. Le développement et l'installation des dépendances peuvent naturellement nécessiter Internet, mais aucune action de jeu ni lecture/écriture des records ne dépend d'un service distant.
- Une seule fenêtre de jeu, une seule session, un seul scheduler de simulation actif. Un second processus éventuel ne doit jamais écraser un meilleur record inférieur ; la transaction SQL protège cette propriété.
- Le clavier est l'unique périphérique de commande de l'expérience interne. La souris n'est ni nécessaire ni active dans les menus ou les contrôles de jeu.
- La fenêtre respecte le minimum logique défini. Le redimensionnement ne change ni coordonnées, ni état, ni vitesse.
- L'interface conserve sa réactivité pendant la simulation, les panneaux de score sont lisibles et les transitions n'affichent pas un terrain appartenant à la session précédente.
- Le frontend ne dépend pas d'une fréquence de rafraichissement précise, d'une répétition clavier choisie par Windows ou de la densité de pixels pour calculer des règles.

### 15.2 Invariants et gestion des erreurs

Les opérations publiques et internes doivent vérifier leurs préconditions. Un jeu ne doit jamais être capable de créer une cellule hors limites dans l'état affichable. Toute lecture d'indice valide la position. La détection des collisions dans les trois jeux est traitée comme un événement métier, pas une panique Rust. Une erreur de base n'a pas le droit de faire perdre une partie encore active. Les limites de score et de compteurs doivent être traitées par des opérations saturantes ou des bornes explicites ; une multiplication de score est réalisée avec une largeur suffisante avant plafonnement.

Les projectiles de Tank sont supprimés en fin de vie et à chaque changement de vague ; une cadence finie et un terrain borné empêchent leur accumulation illimitée. Les tableaux de pièces, les cases et les tampons d'entrée ont des tailles bornées. Au menu, en pause ou à la fin, aucun traitement de simulation périodique ne consomme inutilement du CPU. Aucune action d'un ancien écran ne peut accéder au nouveau jeu actif.

### 15.3 Données et frontière IPC

Les commandes acceptent uniquement les événements typés nécessaires à la console ; elles n'exposent pas de chemin arbitraire, d'accès SQL libre, de lancement de programme ou de modification du système. Si des capacités Tauri sont configurées, limiter les permissions à celles nécessaires à l'application. Les ressources de présentation du produit sont locales et chargées depuis le bundle. Aucun contenu externe n'a besoin d'accéder à la passerelle IPC.

Le fichier SQLite est un stockage local de loisir, pas un dispositif anti-triche. Le produit ne promet pas que le record est inviolable face à une modification manuelle du fichier par son propriétaire. Le moteur reste toutefois la seule source de score dans l'utilisation normale, et les contraintes SQL évitent les valeurs invalides.

### 15.4 Maintenabilité et diagnostic

Les journaux techniques doivent expliquer les erreurs d'initialisation, de persistance, de parsing des commandes et les transitions invalides significatives, sans journaliser chaque frame ou chaque tick. Le code de développement n'altère pas les règles du jeu dans la version de production. La génération pseudo-aléatoire doit être injectable dans les tests ; les échéances utilisent un compteur logique afin de ne pas dépendre de temporisations réelles lors des tests unitaires.

## 16. Tests et critères d'acceptation

Ce document définit les scénarios à couvrir. Aucun jeu n'a été implémenté ni testé dans le cadre de la rédaction de cette spécification. Les tests unitaires doivent accompagner chaque étape ; on ne reporte pas les vérifications de Snake jusqu'à la livraison des trois jeux.

### 16.1 Grille, fenêtre, menu et simulation

| ID | Scénario | Résultat attendu |
|---|---|---|
| C01 | Ouvrir les trois jeux | Même grille logique de 12 × 24 ; mêmes proportions physiques. |
| C02 | Passer de 520 × 640 à une taille plus grande | Fenêtre utilisable au minimum, score et commandes visibles ; aucune case ou coordonnée perdue après agrandissement. |
| C03 | Tenter de réduire la fenêtre sous son minimum | Contrainte appliquée ; si le système impose exceptionnellement une surface insuffisante, partie suspendue. |
| C04 | Ouvrir la console, naviguer sans souris | Sélection visible et bornée en haut/bas ; aucune dépendance au clic. |
| C05 | Entrée sur un jeu, choix de difficulté, Échap | Aucun démarrage avant confirmation ; retour à la sélection du jeu. |
| C06 | Première ouverture d'une difficulté | `Normal` sélectionné, trois choix, record correspondant au choix. |
| C07 | Choisir Facile, Normal ou Difficile | Même terrain et règles ; les valeurs de cadence correspondent au tableau du jeu. |
| C08 | Démarrer, mettre en pause pendant plusieurs secondes | Aucun compteur ni élément de jeu n'avance durant la suspension. |
| C09 | Reprendre | Temps restant conservé ; aucun rattrapage du temps passé en pause. |
| C10 | Perte de focus alors qu'une touche est maintenue | Entrées vidées, pause ; retour du focus ne relance pas la simulation. |
| C11 | Ouvrir/annuler/confirmer l'abandon | Pas de simulation pendant le dialogue ; annuler respecte la phase ; confirmer revient sans record d'abandon. |
| C12 | Tick ou touche d'une session précédente | Aucun effet sur la session courante. |
| C13 | Actualisations irrégulières, retard de 800 ms | Au plus dix ticks de rattrapage ; pas de calcul massif en une frame. |
| C14 | Rejouer depuis `Finished` | Nouvelle session, même difficulté, score zéro, terrain initial, même record. |
| C15 | Revenir au menu d'un jeu, en lancer un autre | Un seul jeu actif, pas de minuteur ni de projectile résiduel. |
| C16 | Fermer/réouvrir l'application | Menu par défaut, records persistés ; aucune partie en cours restaurée. |
| C17 | Maintenir `Enter` à travers plusieurs écrans | Une seule action ; pas de démarrage involontaire. |
| C18 | Redimensionnement et DPI différent | Cellules carrées, 24 lignes et 12 colonnes visibles, HUD lisible. |

### 16.2 Snake

| ID | Scénario | Résultat attendu |
|---|---|---|
| S01 | Nouvelle session | Corps exactement (6,12), (5,12), (4,12), score 0, une nourriture libre. |
| S02 | Attendre sans appui puis presser la flèche opposée | Corps immobile, phase Waiting ; aucune action illégale. |
| S03 | Démarrer chacun des niveaux et simuler la cadence | Premier mouvement à 8, 6 ou 4 ticks respectivement. |
| S04 | Déplacement sans nourriture | Tête insérée, queue retirée, longueur et score inchangés. |
| S05 | Nourriture sur la prochaine tête | Longueur +1, score +1, nouvelle nourriture sur une case libre. |
| S06 | Demi-tour immédiat | Direction ignorée. |
| S07 | Deux virages dans le même intervalle | Seul le premier virage valide est mémorisé. |
| S08 | Tête contre le bord | Défaite, dernier corps valide affiché, pas de point ajouté. |
| S09 | Tête contre un segment interdit | Défaite sans corruption de l'état. |
| S10 | Tête allant sur la queue libérée dans le même mouvement | Mouvement légal sans croissance. |
| S11 | 287 cases occupées, dernière nourriture consommée | 288 cases occupées, victoire, score 285, aucune nourriture. |
| S12 | Pause après un virage tamponné | Tampon vidé, pas de déplacement pendant la pause, reprise selon la direction effectivement utilisée. |
| S13 | Génération de nourriture sur un état presque plein | Tirage dans les seules cases libres, pas de boucle indéfinie. |

### 16.3 Tank

| ID | Scénario | Résultat attendu |
|---|---|---|
| T01 | Construire les matrices des deux chars | Exactement 7 et 6 cases ; chaque rotation correspond au tableau ; quatre rotations restaurent la forme initiale. |
| T02 | Créer une vague complète de huit adversaires | Toutes les empreintes et le joueur restent dans la grille, sans superposition de cases occupées. |
| T03 | Commencer une session Facile/Normal/Difficile | Même position, mêmes vies et adversaires ; réactions et vitesse des balles seules diffèrent côté adverse. |
| T04 | Maintenir une flèche | Le joueur tente un déplacement d'ancre tous les 6 ticks ; l'orientation correspond à la dernière flèche prioritaire. |
| T05 | Pivoter à côté d'un char voisin, chevauchement de cellules `1` | Rotation refusée intégralement, ancienne position et orientation préservées. |
| T06 | Rotation légale mais translation bloquée | Orientation adoptée ; ancre conservée. |
| T07 | Projectile passant par une cellule `0` sans autre occupation | Aucun impact sur ce char. |
| T08 | Projectile rencontrant une quelconque cellule `1` | Impact résolu selon le camp, projectile retiré. |
| T09 | Tir dans chaque orientation | Création en `anchor + 2*d`, hors de la silhouette du tireur. |
| T10 | Tir devant la bordure | Pas de projectile hors grille ; cadence de tir consommée. |
| T11 | Tir vers une case occupée immédiatement devant le canon | Impact dans la phase de tir, sans attente du déplacement suivant. |
| T12 | Comparer un projectile joueur et adverse dans chaque difficulté | Pas de projectile joueur à 125 ms ; adverse à 200, 175 ou 150 ms, toujours plus lent. |
| T13 | Maintenir Space | Intervalle minimal de 12 ticks entre tirs du joueur. |
| T14 | Deux chars tentent d'occuper la même case | Interdiction ; premier état légal selon l'ordre déterministe ; aucun dommage de contact. |
| T15 | Deux projectiles se croisent ou partagent une case | Les deux restent logiquement indépendants. |
| T16 | Projectile joueur détruit un adversaire, deuxième projectile dans la même ancienne cellule | Un seul +100 pour cet adversaire. |
| T17 | Plusieurs projectiles adverses touchent le joueur dans le même tick | Au maximum une vie perdue ; protection 40 ticks. |
| T18 | Dernière vie perdue | Défaite immédiate ; aucune récompense de vague postérieure. |
| T19 | Dernier adversaire détruit, jeu toujours actif après le tick | +100 de destruction, +250 de vague ; nouvelle vague, mêmes vies, projectiles retirés. |
| T20 | Passer de la vague 6 à 7 | Huit adversaires dans les deux, vitesses inchangées ; aucune nouvelle difficulté automatique. |
| T21 | Adversaire aligné mais obstrué par un autre adverse | Pas de tir par ce rayon ; aucun passage à travers une empreinte alliée lors de la visée. |
| T22 | Adversaire essaie un axe bloqué | Examiner l'autre axe rapprochant légalement ; pas de déplacement diagonal. |
| T23 | Pause et reprise avec Space maintenue | Aucune rafale en pause ou au retour sans nouvelle pression. |

### 16.4 Blockfall

| ID | Scénario | Résultat attendu |
|---|---|---|
| B01 | Initialisation | Terrain fixé vide, une pièce active valide et un type suivant ; attente, score zéro. |
| B02 | Vérifier les six géométries | Cellules uniques, pivot présent, connexion cardinale ; taille 2, 3, 3, 5, 5, 5. |
| B03 | Observer deux lots mélangés contrôlés | Chacun contient exactement les six types ; répétition possible à leur jonction. |
| B04 | Calculer le placement initial de chaque type | Centrage conforme, cellule supérieure en y=0, aucune cellule hors grille. |
| B05 | Simuler la descente dans les trois difficultés | Premiers pas après 36, 28 ou 20 ticks ; gravité inchangée après plusieurs lignes. |
| B06 | Rotation libre, quatre fois | Retour à la géométrie initiale, ancre inchangée. |
| B07 | Rotation contre la bordure ou un bloc fixé | Refus intégral, position/orientation inchangées. |
| B08 | Translation gauche ou droite bloquée | Aucun déplacement partiel, aucun point. |
| B09 | Descente accélérée et gravité dues ensemble | Au plus un déplacement vertical ordinaire, compteur de gravité réinitialisé en cas de réussite. |
| B10 | Descente due bloquée | Fixation de la dernière position valide, score + taille de la pièce. |
| B11 | Space avec une pièce juste au-dessus du sol | Chute jusqu'à la dernière position valide, fixation ; même résultat logique qu'une descente lente. |
| B12 | Space maintenue lors du changement de pièce | Pas de chute instantanée répétée sans relâchement. |
| B13 | Fixation sans ligne pleine | Pas de tassement, vides conservés, seulement score de fixation. |
| B14 | Une ligne pleine avec blocs au-dessus | Ligne éliminée, +10 de ligne, tassement colonne par colonne, ordre relatif conservé. |
| B15 | Deux lignes pleines simultanément, première passe | Suppression simultanée, +40 de ligne, compteur +2. |
| B16 | Cascade obtenue après tassement | Résoudre jusqu'à stabilité ; coefficient de passe correct, aucune nouvelle pièce avant la fin. |
| B17 | Ligne 0 partiellement occupée hors silhouette d'entrée | Partie toujours jouable si la prochaine pièce tient. |
| B18 | Une case de la position de départ est occupée | Défaite, aucun bloc de la nouvelle pièce écrit dans la grille. |
| B19 | Pause pendant un maintien de Down | Aucun mouvement en pause ; maintien vidé, reprise sans commande fantôme. |
| B20 | Rejouer après défaite | Grille vide, nouveau lot, score 0, même difficulté et record. |

### 16.5 SQLite

| ID | Scénario | Résultat attendu |
|---|---|---|
| D01 | Base neuve | Table créée, version 1, neuf combinaisons potentielles mais aucune ligne artificielle. |
| D02 | Première partie terminée avec zéro | Ligne score 0, distincte d'absence. |
| D03 | Score supérieur pour une paire | Mise à jour de cette seule paire. |
| D04 | Score inférieur ou égal | Valeur persistée inchangée. |
| D05 | Records à la même difficulté pour jeux distincts | Aucun conflit entre eux. |
| D06 | Records à difficultés distinctes pour le même jeu | Aucun conflit entre eux. |
| D07 | Enregistrer les neuf paires | Neuf lignes uniques, aucun écrasement transversal. |
| D08 | Quitter après un score élevé avant fin normale | Aucune mise à jour d'abandon. |
| D09 | Redémarrer avec une base précédemment enregistrée | Valeurs identiques au cache chargé. |
| D10 | Valeur négative, supérieure à `u32::MAX` ou clé de difficulté inconnue | Rejet par validation et/ou contrainte SQL. |
| D11 | Écriture simultanée ou répétition d'un score inférieur | Le maximum de la paire est conservé. |
| D12 | Base indisponible puis redevenue accessible | Console jouable en mode dégradé, `R` recharge ou réessaie ; annonce de sauvegarde seulement après commit réussi. |
| D13 | Plusieurs difficultés ex aequo | Record global dérivé et difficulté la plus élevée affichée selon règle de tie-break. |

### 16.6 Méthode de vérification

Les tests unitaires Rust vivent à proximité des règles dans `#[cfg(test)] mod tests`. Les cas métier avancent les ticks sans `sleep` ni dépendance à une vraie fenêtre. La génération aléatoire utilise des données contrôlées. Les tests de stockage utilisent une base temporaire ; ne jamais pointer les tests vers la base du joueur. Des tests d'intégration vérifient les contrats de navigation, de fin de partie et de persistance lorsque l'API exposée le permet. Les vérifications manuelles dans la fenêtre Tauri portent sur la lisibilité, les touches, le focus, le redimensionnement et les transitions réelles.

Les exigences de chaque phase sont acceptées uniquement après réussite des scénarios applicables, vérification de `cargo fmt --check`, de `cargo clippy`, de `cargo test` et de la compilation frontend TypeScript. Une réussite d'affichage ne suffit pas à valider la logique ; les deux doivent être cohérents.

## 17. Ordre de réalisation et extensibilité

### 17.1 Phases de travail

| Phase | Livrable fonctionnel | Condition de passage |
|---|---|---|
| 0 — Initialisation | Projet Tauri avec Rust et TypeScript, fenêtre minimum, structure minimale. | Application lance une fenêtre, build fonctionnel, nom du produit cohérent. |
| 1 — Console | Châssis, terrain 12 × 24, menu et sélection de difficulté au clavier. | Navigation, styles et dimensions validés ; pas de jeu fictif annoncé comme prêt. |
| 2 — Snake | Moteur et rendu, trois vitesses, démarrage, pause, défaite/victoire, nouvelle partie. | Tous les cas Snake pertinents vérifiés ; maximum 285. |
| 3 — Records | SQLite avec les clés jeu/difficulté, intégration au cycle de fin de Snake. | Records distincts et persistants ; erreurs traitées ; première version complète de la console avec Snake. |
| 4 — Tank | Géométries 3 × 3 définies, déplacement, tir, vagues, vie, trois vitesses adverses. | Tests de matrices et collisions réussis ; réutilisation de la console et des records sans casser Snake. |
| 5 — Blockfall | Catalogue original, gravité, rotations, placement, lignes et cascades, trois vitesses. | Tous les cas Blockfall et de non-régression des deux premiers jeux réussis ; les neuf records deviennent possibles. |
| 6 — Stabilisation | Build desktop, tests multi-jeux, UX clavier, redimensionnement et persistance. | Version de base publiable du produit, sans Game Builder. |

Les phases sont validées l'une après l'autre. Il n'est pas obligatoire de créer l'ensemble de l'arborescence au début ni de coder simultanément les moteurs. Les règles sont documentées afin d'éviter la divergence, même si l'intégration est progressive. Les ajustements de jouabilité autorisés après essai réel (notamment vitesses proposées) doivent être validés et documentés avant de modifier les références de test ou de publier des records fondés sur ces paramètres.

### 17.2 Ajouter ultérieurement un quatrième jeu

1. Identifier son nom visible et un identifiant stable inédit.
2. Définir ses règles de base, son empreinte spatiale, ses collisions, ses commandes au clavier, ses conditions de fin et son score en utilisant exactement la grille commune.
3. Déterminer les trois niveaux de vitesse et ce qu'ils modifient exclusivement.
4. Ajouter son module Rust et ses tests. Adapter le contrat de jeu commun seulement si une nécessité réelle est constatée, sans réécrire les autres moteurs.
5. Ajouter sa variante, l'entrée du catalogue et sa projection d'affichage. Si de nouveaux types de cellules ou de HUD existent, les définir dans les contrats typés et le renderer.
6. Réutiliser le dépôt de scores avec le nouvel identifiant et les trois difficultés, sans recréer la base ni modifier la clé primaire.
7. Vérifier toutes les règles du nouveau jeu et les scénarios de non-régression de la console et des autres jeux. Ne l'ajouter comme jouable qu'après validation.

### 17.3 Frontière du futur Game Builder

Le futur Game Builder sera réservé aux développeurs et permettra de construire ou configurer des formes, des contraintes ou des terrains puis de publier des configurations utilisables depuis la console. Ce document ne fixe ni son interface, ni sa structure de stockage, ni ses droits d'accès, ni le format des niveaux, ni sa publication. Le modèle de scores de base ne doit pas être supposé suffisant pour classer de futures configurations personnalisées : un identifiant de configuration ou une variante de règles devra alors être étudié pour ne pas mélanger des scores incomparables. Jusqu'à cette phase, les jeux de base sont définis en Rust sans obstacles personnalisés.

## 18. Références et décisions à confirmer

### 18.1 Références utilisées

- `Fonctionnalité-du-Jeu.txt`, fourni dans le projet : règles de Serpent (corps initial, déplacement, nourriture, croissance, collisions, score, victoire et fin de partie). Le terrain 30 × 20 de cette ancienne spécification est expressément remplacé par le terrain vertical de Block Games.
- *The Rust Programming Language*, fourni dans le projet : chapitres 7 (packages, crates, portée, visibilité et modules organisés en fichiers) et 11 (organisation des tests), pour les conventions de structure Rust.
- Code JavaScript de Serpent fourni dans la conversation : référence partielle du rendu sur Canvas et de la capture clavier, avec invocation Tauri et cellules colorées.
- Consignes du porteur du projet : un seul terrain vertical ; taille minimale de fenêtre adaptée au jeu ; usage exclusif du clavier ; intégration des trois jeux l'un après l'autre ; matrices `010/111/111` et `010/111/101` des chars orientés haut ; projectiles du joueur plus rapides que ceux des adversaires ; trois difficultés selon les vitesses ; records distincts pour chaque jeu et difficulté.

### 18.2 Exigences confirmées et choix proposés

| Sujet | Statut |
|---|---|
| Console locale, mêmes proportions et même terrain pour tous les jeux, contrôle au clavier | Exigence confirmée |
| Terrain vertical pour les trois jeux, 12 × 24 et cellule nominale de 20 px | Orientation confirmée ; dimensions chiffrées proposées |
| Taille minimale de fenêtre adaptée au jeu | Exigence confirmée ; valeur 520 × 640 proposée |
| Trois difficultés par jeu, changement de vitesse seulement ; réactions adverses peu prononcées | Exigence confirmée ; barèmes chiffrés et écran de sélection proposés |
| Silhouettes du char principal et secondaire ; projectile joueur plus rapide | Exigences confirmées ; modalités détaillées des collisions, vitesses et IA proposées |
| Persistance SQLite des records par jeu **et** difficulté | Exigence confirmée ; schéma et règles de persistance proposés |
| Règles Snake existantes (avec grille et cadence communes adaptées) | Référence de base ; extensions console et détails de reprise proposés |
| Tank : trois vies, vagues, comportement adverse, scoring et protection | Règles de conception proposées |
| Blockfall : six types originaux, fixation, cascades et scoring | Règles de conception proposées |
| Rust + Tauri + Canvas ; frontend TypeScript, `rusqlite`, architecture modulaire | Technologies de base confirmées par le projet ; bibliothèque, TypeScript et détail architectural proposés |
| Abandon sans record, sauvegarde uniquement en fin, pause et confirmations | Choix proposés |
| Game Builder et publication de configurations futurs | Hors périmètre actuel |

Les propositions sont volontairement précises pour permettre l'implémentation et les tests sans laisser le développeur improviser les règles au milieu du code. Elles restent toutefois à approuver par le porteur du projet. Toute modification doit être reportée dans cette documentation et dans les tests correspondants avant de devenir une règle de référence.
