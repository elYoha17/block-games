# Block Games · Feuille de route

**7 phases · 50 étapes · 7 bilans · 87 scénarios de recette**

**Point de départ** — L’état réel du dépôt reste à établir en **0.1**. Une case vide signifie que la validation reste à consigner. Les travaux déjà présents peuvent être reconnus sans être refaits.

**Pour reprendre** — Chercher la première case ouverte dans le parcours des phases. Si c’est un bilan V0 à V6, faire le contrôle de la phase avant de poursuivre. Consulter la dernière entrée du [journal](#journal). Le [registre des essais](#essais) permet de retrouver les critères associés à chaque étape.

| Phase | Étapes | Résultat à vérifier | Bilan |
|---|---|---|---|
| [0 · Initialisation](#phase-0) | 0.1 à 0.5 | Application Windows prête à démarrer | V0 |
| [1 · Console commune](#phase-1) | 1.1 à 1.9 | Navigation au clavier et terrain vertical | V1 |
| [2 · Snake](#phase-2) | 2.1 à 2.7 | Premier jeu jouable de bout en bout | V2 |
| [3 · Records SQLite](#phase-3) | 3.1 à 3.6 | Premier jeu complet avec ses trois records | V3 |
| [4 · Tank](#phase-4) | 4.1 à 4.9 | Deuxième jeu intégré sans régression de Snake | V4 |
| [5 · Blockfall](#phase-5) | 5.1 à 5.8 | Troisième jeu et catalogue complet | V5 |
| [6 · Stabilisation et livraison](#phase-6) | 6.1 à 6.6 | Version Windows prête à être évaluée | V6 |

## Mode d’emploi

Placer ce fichier dans `docs/` à côté du [cahier des charges](block-games-specifications.md). Conserver les identifiants des étapes dans les échanges avec Codex. Les numéros de section renvoient à la version 0.2 du cahier des charges. Les valeurs proposées restent à confirmer si le dépôt et les décisions du projet ne les ont pas encore fixées.

1. **Examiner** l’existant avant toute modification. Si le résultat est déjà présent, le vérifier et préserver le travail en place.
2. **Demander une seule étape** à Codex. En cas d’ambiguïté qui change le résultat, clarifier le point avant de coder la partie concernée.
3. **Contrôler** le résultat attendu et les essais de l’étape. Ajouter les tests Rust au fur et à mesure, avec temps simulé, hasard contrôlé et base de test isolée. Réserver les vérifications visuelles à la vraie fenêtre.
4. **Consigner une preuve** dans le journal. Cocher `[x]` seulement après un résultat vérifié et ta validation. Laisser `[ ]` si l’étape est à faire, en cours, bloquée ou en attente de ton essai. Si un défaut réapparaît, rouvrir les cases concernées et le bilan associé.
5. **Faire le bilan de phase** après ses étapes. Rejouer les contrôles des fonctions déjà livrées, noter les régressions et demander ta validation avant de passer à la phase suivante. L’échec d’un contrôle reste visible jusqu’à sa correction.

### Règles communes à chaque étape

- Respecter `AGENTS.md`. Garder le code et les identifiants en anglais, les textes destinés au joueur en français. Rust décide des règles, des scores et de la simulation. TypeScript gère les entrées et le rendu Canvas. Utiliser le clavier seul.
- Pour une modification de code, vérifier le formatage, Clippy, les tests et la compilation TypeScript avec les scripts du dépôt. Dans `src-tauri/`, utiliser `cargo fmt --check`, `cargo clippy` et `cargo test`. Si un outil manque ou si un contrôle Windows reste manuel, le signaler explicitement.
- En fin d’intervention, examiner `git status --short`, `git diff`, `git diff --cached` et les fichiers non suivis pertinents. Proposer un seul message en anglais au format `type(scope): short message`, portée facultative, fondé sur toutes les différences réelles. Sans changement, aucun message. Ne rien indexer, commiter ou publier sans autorisation.
- Créer les modules à mesure des besoins. Garder chaque jeu inachevé hors du catalogue jouable. Le Game Builder, la publication de configurations et l’ajout d’un quatrième jeu sont hors de ce parcours.

### Première consigne à copier dans Codex

```text
Lis AGENTS.md, docs/block-games-specifications.md et docs/block-games-roadmap.md. Réalise uniquement l’étape 0.1 en lecture seule. Pour chaque élément déjà présent, cite le fichier ou le contrôle qui le prouve. Distingue ce qui est vérifié, ce qui reste à tester et ce qui manque. Indique la première étape à reprendre et attends ma validation. Ne modifie aucun fichier.
```

### Consigne réutilisable pour une étape de développement

```text
Lis AGENTS.md, docs/block-games-specifications.md et docs/block-games-roadmap.md.
Traite uniquement l’étape <ID>. Vérifie l’existant, conserve ce qui fonctionne et réalise le travail manquant de cette étape. Exécute les contrôles associés et respecte les règles Git du projet.
Résume les changements, les preuves, les essais restant à faire et les blocages. Propose les cases à valider, puis arrête-toi. Attends mon accord pour la suite.
```

### Consigne pour le bilan d’une phase

```text
Effectue uniquement le bilan <Vn> de docs/block-games-roadmap.md. Vérifie les critères de chaque étape et les scénarios applicables de la section 16. Indique les résultats vérifiés, les échecs et les essais non exécutés avec leur raison. Signale toute régression et la première action à reprendre. Aucun correctif ni passage à la suite sans mon accord.
```

### Enregistrer une validation

```text
Je valide <ID> et les essais <ID des essais> dont les résultats ont été vérifiés. Mets à jour uniquement les cases correspondantes et le journal de docs/block-games-roadmap.md. Cite la preuve, le point de reprise et les éventuelles réserves. Ne commence pas l’étape suivante.
```

---

<a id="phase-0"></a>
## Phase 0 · Initialisation

**Application Windows prête à démarrer** · §§ 4.4, 11, 15, 17.1 et 18.2

Le démarrage maximisé et le logo ont été demandés après la v0.2. Vérifier leur présence dans le dépôt. Pour concilier les dimensions proposées avec cette demande, réserver 560 × 680 à la fenêtre restaurée et 520 × 640 au minimum intérieur. Confirmer ces chiffres si le dépôt ne les fixe pas déjà.

- [ ] **0.1 · Faire l’état des lieux en lecture seule**\
  Lire `AGENTS.md`, les spécifications et ce suivi. Examiner la branche, les fichiers suivis et non suivis, les deux diffs, les scripts, l’arborescence, les configurations et les tests existants. Ne modifier aucun fichier.\
  **Contrôle** — Pour chaque étape déjà couverte, citer un fichier et une preuve. Distinguer « présent », « vérifié », « absent » et « bloqué ». Indiquer la première action utile sans la lancer.

- [ ] **0.2 · Vérifier le socle Rust, Tauri et TypeScript**\
  Conserver le projet existant. Compléter uniquement les éléments manquants pour compiler le frontend et démarrer Tauri. Vérifier les outils, les dépendances, les fichiers de verrouillage, les chemins de compilation et le nom Block Games.\
  **Contrôle** — Le frontend compile et la fenêtre native s’ouvre depuis le dépôt. Le lancement ne dépend d’aucun chemin personnel. Les commandes réelles sont identifiées.

- [ ] **0.3 · Configurer la fenêtre principale**\
  Régler la maximisation au lancement, la barre de titre native, la restauration, le redimensionnement et la taille minimale. Conserver l’identifiant de l’application s’il existe.\
  **Contrôle** — Faire deux démarrages, dont un après fermeture en mode restauré. La fenêtre s’ouvre maximisée dans les deux cas et la taille minimale reste applicable.

- [ ] **0.4 · Intégrer le logo et les icônes**\
  Retrouver l’image originale, à l’emplacement proposé `public/branding/block-games-logo.png` si le projet le suit. Préserver la source, générer les icônes Tauri nécessaires et vérifier leur configuration. Signaler toute source absente.\
  **Contrôle** — Contrôler le rendu à petite taille, la fenêtre, la barre des tâches et le fichier exécutable. Vérifier que le logo par défaut a disparu. L’affichage dans le menu sera contrôlé en 1.8.

- [ ] **0.5 · Reproduire la compilation de départ**\
  Documenter dans le README les prérequis et les commandes réellement disponibles. Vérifier les exclusions Git, le formatage, Clippy, les tests initiaux et la compilation de production.\
  **Contrôle** — Une autre copie du projet permet de refaire la compilation. Ni les sorties de compilation ni des données personnelles ne sont ajoutées au dépôt. Conserver les éventuelles limites de vérification Windows.

- [ ] **V0 · Bilan de phase**\
  Depuis une copie de travail propre, compiler et lancer Block Games. Vérifier le nom, l’icône, la maximisation, la restauration et le minimum sur Windows. Fermer et relancer. Conserver la commande utilisée et le résultat.\
  **Décision** — Consigner le résultat et la preuve dans le journal. Cocher après validation des étapes et de leurs essais.

---

<a id="phase-1"></a>
## Phase 1 · Console commune

**Navigation au clavier et terrain vertical** · §§ 2–6, 10–13 et 16.1

Vérifier les dimensions et le pas de temps proposés. Tant qu’aucun jeu n’est prêt, garder le catalogue réel vide. Pour tester le sélecteur et les sessions, utiliser uniquement des données de test isolées. Rejouer les parcours avec Snake, puis avec les trois jeux.

- [ ] **1.1 · Définir la grille et les types Rust**\
  Centraliser dimensions, positions signées, quatre directions, identifiants de jeu et de difficulté, score et règles de bornage. Ne créer que les modules utiles à cette étape.\
  **Contrôle** — Vérifier les quatre coins, les positions hors limites et les 288 indices uniques d’une grille 12 × 24. Un dépassement de score s’arrête à `u32::MAX`.

- [ ] **1.2 · Construire le catalogue et la navigation**\
  Gérer le menu et le choix de difficulté en Rust. Respecter l’ordre des jeux disponibles, les limites sans boucle, le retour à la sélection et le choix Normal par défaut.\
  **Contrôle** — Avec zéro, un puis plusieurs jeux de test, vérifier la sélection et le retour. L’ouverture du sélecteur ne crée aucune partie. Seule la confirmation fixe la difficulté.

- [ ] **1.3 · Définir le cycle de vie d’une session**\
  Gérer attente, jeu en cours, pause, fin, reprise, abandon, sortie et nouvelle tentative. Isoler les dialogues, sélectionner Non par défaut et distinguer abandon et défaite.\
  **Contrôle** — Avec un état de test, vérifier les transitions autorisées et refusées. Une seule session peut avancer. Rejouer change son identifiant et conserve la difficulté.

- [ ] **1.4 · Isoler l’horloge de simulation**\
  Piloter le temps monotone en Rust. Appliquer le pas proposé de 25 ms, conserver la fraction restante, limiter le rattrapage à dix pas et arrêter la progression à la fin ou en pause.\
  **Contrôle** — Injecter des durées connues sans attente réelle. Une pause de plusieurs secondes ne décale pas la prochaine échéance. Un retard de 800 ms ne produit pas plus de dix pas. · [Essais](#essais) `C13`

- [ ] **1.5 · Relier Rust à TypeScript**\
  Définir les données échangées, la lecture d’état et les événements typés. Contrôler les identifiants de vue, de session et la révision. Rust garde la maîtrise des règles et des scores.\
  **Contrôle** — Un ancien événement reste sans effet, une réponse obsolète ne remplace jamais l’état courant et le frontend ne peut pas fournir son propre score. · [Essais](#essais) `C12`

- [ ] **1.6 · Dessiner le châssis et le Canvas**\
  Installer un seul terrain vertical réutilisable, la palette en blocs, le panneau de score et les indications de touches. Adapter les pixels à la fenêtre et à la densité d’écran.\
  **Contrôle** — Compter 12 colonnes et 24 lignes si ces dimensions sont retenues. Vérifier des cellules carrées, des textes lisibles et l’absence de défilement au minimum et en mode maximisé. · [Essais](#essais) `C02`, `C18`

- [ ] **1.7 · Centraliser le clavier et les mises à jour**\
  Distinguer pression, maintien et relâchement. Ignorer la répétition système pour les actions ponctuelles. Vider les entrées aux changements de contexte. Sérialiser les requêtes et regrouper les demandes de progression.\
  **Contrôle** — Une touche maintenue ne valide pas deux écrans. Une seule requête part à la fois. Aucun minuteur de simulation ne tourne au menu. Clics et survols ne commandent rien. · [Essais](#essais) `C17`

- [ ] **1.8 · Raccorder les écrans de la console**\
  Afficher le logo, le menu, le sélecteur, les dialogues et les indications en français. Masquer le pointeur dans la console. Prévoir la présentation des scores sans simuler de sauvegarde.\
  **Contrôle** — Parcourir les écrans au clavier avec des données de test. Vérifier les limites des flèches, Entrée, Échap et le retour au jeu sélectionné. Aucun jeu inachevé ne devient accessible en production. · [Essais](#essais) `C04`, `C05`

- [ ] **1.9 · Gérer les interruptions**\
  Traiter perte de focus, minimisation, taille insuffisante, surcharge d’entrées et erreur de communication. Suspendre avant tout rattrapage, vider les touches et resynchroniser l’état.\
  **Contrôle** — Simuler chaque interruption puis le retour. Aucune commande ancienne ne repart. Une partie interrompue attend une reprise manuelle. Refaire l’essai dans la fenêtre avec Snake en 2.7.

- [ ] **V1 · Bilan de phase**\
  Lancer la console avec le catalogue réel. Vérifier le message de liste vide si nécessaire, puis le dialogue de sortie au clavier. En test, atteindre la difficulté, revenir au menu et maintenir Entrée sans franchir deux écrans. Vérifier la grille au minimum et en mode maximisé.\
  **Décision** — Consigner le résultat et la preuve dans le journal. Cocher après validation des étapes et de leurs essais.

---

<a id="phase-2"></a>
## Phase 2 · Snake

**Premier jeu jouable de bout en bout** · §§ 6–7, 10, 13 et 16.2

La fiche Block Games remplace l’ancienne grille de Serpent. Avec 12 × 24 et une longueur initiale de 3, le maximum vaut 285. Les tests doivent dériver ce maximum de la capacité retenue. Les records persistants arrivent en phase 3.

- [ ] **2.1 · Initialiser le serpent et la nourriture**\
  Créer le corps ordonné, la direction droite, le score zéro et la nourriture aléatoire parmi les cases libres. Rendre le tirage contrôlable dans les tests.\
  **Contrôle** — Vérifier les trois positions de référence, l’attente immobile et la génération quand il ne reste qu’une case libre. · [Essais](#essais) `S01`, `S13`

- [ ] **2.2 · Démarrer et tourner**\
  Accepter une première flèche légale. Régler les déplacements à 200, 150 ou 100 ms selon la difficulté proposée. Refuser les demi-tours et limiter le changement à un virage valide par mouvement.\
  **Contrôle** — Un premier appui à gauche ne démarre rien. Le premier déplacement arrive après 8, 6 ou 4 pas. Deux virages rapides ne permettent pas un demi-tour. · [Essais](#essais) `S02`, `S03`, `S06`, `S07`

- [ ] **2.3 · Résoudre les déplacements et les collisions**\
  Calculer la prochaine tête avant de modifier le corps. Gérer les limites du terrain, le corps et la case libérée par la queue.\
  **Contrôle** — La longueur reste constante sans repas. La queue libérée est accessible. Une collision conserve la dernière position légale. · [Essais](#essais) `S04`, `S08`, `S09`, `S10`

- [ ] **2.4 · Gérer la croissance et la victoire**\
  Ajouter un segment et un point par nourriture, renouveler la nourriture uniquement si une case reste libre et terminer la partie dès que le terrain est couvert.\
  **Contrôle** — Vérifier `longueur = 3 + score`. Sur la grille proposée, la 285e nourriture termine la partie avec 288 cases occupées et aucune nourriture restante. · [Essais](#essais) `S05`, `S11`

- [ ] **2.5 · Brancher Snake sur les sessions**\
  Relier les commandes de Snake à la pause, à la perte de focus, aux confirmations et à la fin. Réinitialiser avec Entrée ou Espace après une fin normale.\
  **Contrôle** — Un virage en attente disparaît en pause. L’horloge conserve le délai restant. Annuler l’abandon rend la bonne phase. Une nouvelle partie repart en attente. · [Essais](#essais) `S12`, `C08`, `C09`, `C10`, `C11`

- [ ] **2.6 · Intégrer le rendu de Snake**\
  Transmettre les cellules et le panneau de jeu au rendu commun. Distinguer tête, corps et nourriture. Raccorder Snake au catalogue une fois jouable et afficher le résultat final.\
  **Contrôle** — La fenêtre montre la même position que Rust et un score non tronqué. La pause et la fin laissent le terrain visible. Les autres jeux restent masqués.

- [ ] **2.7 · Vérifier le parcours complet de Snake**\
  Parcourir le jeu au clavier sur Windows. Tester les trois cadences, le redimensionnement, le changement de fenêtre et les contrôles de fin. Rejouer les contrôles de console sur une vraie session.\
  **Contrôle** — Bloquer le redimensionnement sous le minimum ou suspendre si le système impose une surface trop petite. La reprise reste manuelle. Une seule partie avance et aucun mouvement ne subsiste au menu. · [Essais](#essais) `C03`

- [ ] **V2 · Bilan de phase**\
  Depuis le menu, jouer dans les trois difficultés. Manger, mettre en pause, reprendre, perdre puis rejouer et revenir au menu. Vérifier la victoire avec un état de test presque plein et donner le résultat du test. Aucune annonce de sauvegarde fictive.\
  **Décision** — Consigner le résultat et la preuve dans le journal. Cocher après validation des étapes et de leurs essais.

---

<a id="phase-3"></a>
## Phase 3 · Records SQLite

**Premier jeu complet avec ses trois records** · §§ 6.5, 14 et 16.5

Utiliser une base temporaire pour les essais. Les scénarios multi-jeux peuvent employer des clés de test au niveau du stockage. Leur parcours dans l’application réelle sera confirmé au fil des deux intégrations suivantes.

- [ ] **3.1 · Initialiser SQLite et la migration**\
  Ouvrir la base dans les données locales de l’utilisateur. Versionner la migration, garantir la clé composée jeu–difficulté et contrôler les valeurs. Préserver toute base incompatible.\
  **Contrôle** — Une base neuve est vide. Le deuxième démarrage ne recrée aucune donnée. Une migration interrompue ou une valeur hors limites ne corrompt pas le stockage. · [Essais](#essais) `D01`, `D10`

- [ ] **3.2 · Écrire les records de manière atomique**\
  Implémenter la lecture et l’écriture conditionnelle en Rust. Créer le premier résultat, même nul, puis conserver le maximum de chaque paire. Utiliser des requêtes paramétrées.\
  **Contrôle** — Tester zéro, égalité, score inférieur, amélioration, répétition et écritures concurrentes. Une paire n’influence aucune autre. · [Essais](#essais) `D02`, `D03`, `D04`, `D05`, `D06`, `D11`

- [ ] **3.3 · Déclencher la sauvegarde de fin**\
  Lier la sauvegarde à la seule transition de victoire ou défaite. Conserver l’identité de la tentative, du jeu et de la difficulté. Ignorer l’abandon et les actualisations de rendu.\
  **Contrôle** — Une fin ne déclenche qu’une écriture normale. Une tentative abandonnée, même avec un score supérieur, ne modifie aucun record. · [Essais](#essais) `D08`

- [ ] **3.4 · Afficher le bon record au bon endroit**\
  Charger les résultats au démarrage. Distinguer absence, zéro et lecture indisponible. Afficher le record global du jeu au menu et celui de la difficulté dans le sélecteur et la partie.\
  **Contrôle** — Tester le choix Normal, le changement des trois valeurs, les égalités départagées par difficulté et le redémarrage. Rejouer conserve le record et remet le score courant à zéro. · [Essais](#essais) `C06`, `C14`, `C16`, `D09`, `D13`

- [ ] **3.5 · Récupérer une erreur de stockage**\
  Gérer les états d’attente, de réussite et d’échec, la touche R et la confirmation avant de quitter avec un score non enregistré. Préserver la tentative tant que le joueur n’a pas décidé.\
  **Contrôle** — Une erreur de lecture permet toujours de jouer. Une erreur d’écriture reste visible. Réessayer n’abaisse jamais le maximum et une réussite est annoncée après confirmation de SQLite. · [Essais](#essais) `D12`

- [ ] **3.6 · Valider Snake avec la persistance réelle**\
  Rejouer les parcours de fin et d’abandon de Snake dans les trois difficultés, puis rouvrir la fenêtre. Comparer les valeurs affichées et la base de test.\
  **Contrôle** — Les trois records de Snake restent indépendants. La session précédente ne redémarre pas. Le bilan distingue les essais en base temporaire et ceux dans l’application.

- [ ] **V3 · Bilan de phase**\
  Enregistrer avec Snake un record dans chaque difficulté, puis un résultat inférieur et un abandon. Fermer et rouvrir l’application. Comparer les trois valeurs avant et après. Sur une base de test, provoquer un échec d’écriture et réessayer avec R.\
  **Décision** — Consigner le résultat et la preuve dans le journal. Cocher après validation des étapes et de leurs essais.

---

<a id="phase-4"></a>
## Phase 4 · Tank

**Deuxième jeu intégré sans régression de Snake** · §§ 8, 10, 14 et 16.3

Les deux matrices et les projectiles du joueur plus rapides sont imposés. Vérifier les choix encore ouverts avant de coder les vies, les vagues, les points et les vitesses. La difficulté et le numéro de vague ont des rôles distincts.

- [ ] **4.1 · Définir les silhouettes et les rotations**\
  Utiliser les matrices haut `010/111/111` et `010/111/101`. Calculer les quatre orientations autour du centre. Employer les mêmes cases pleines pour le rendu et les collisions.\
  **Contrôle** — Le joueur occupe sept cases et chaque adversaire six. Quatre rotations ramènent à l’empreinte initiale. Les zéros restent traversables pour les projectiles. · [Essais](#essais) `T01`

- [ ] **4.2 · Placer les chars et initialiser une vague**\
  Préparer le char principal, ses vies, les adversaires et leurs identifiants stables. Créer l’état d’attente sans déplacement ni tir avant Entrée.\
  **Contrôle** — Tester les emplacements initiaux et la vague de huit adversaires. Toutes les cellules pleines sont dans la grille et disjointes. · [Essais](#essais) `T02`

- [ ] **4.3 · Piloter le char principal**\
  Résoudre le pivotement puis le déplacement d’une case. Respecter les bordures, les touches maintenues et la dernière direction prioritaire. Traiter un blocage de rotation séparément d’un blocage de translation.\
  **Contrôle** — Une rotation interdite ne change rien. Si seule la translation est bloquée, le char peut viser dans la nouvelle direction. Un contact ne retire aucune vie. · [Essais](#essais) `T04`, `T05`, `T06`, `T14`

- [ ] **4.4 · Faire avancer les projectiles**\
  Créer les tirs une case après le canon, gérer les tirs immédiats, la sortie, le maintien d’Espace et l’indépendance des projectiles. Distinguer cadence de tir et vitesse de déplacement.\
  **Contrôle** — Tester les quatre orientations, les tirs en bordure, le délai entre tirs, les croisements et les deux camps. Le joueur reste plus rapide dans les trois difficultés. · [Essais](#essais) `T09`, `T10`, `T11`, `T12`, `T13`, `T15`

- [ ] **4.5 · Résoudre les impacts et les vies**\
  Traiter les impacts au déplacement, au pivotement et au tir. Appliquer les règles de camp, la destruction unique, la protection temporaire et la perte de la dernière vie.\
  **Contrôle** — Un zéro laisse passer le projectile. Un impact sur un bloc plein le consomme. Des impacts simultanés ne retirent qu’une vie. Un adversaire rapporte ses points une seule fois. · [Essais](#essais) `T07`, `T08`, `T16`, `T17`, `T18`

- [ ] **4.6 · Régler les réactions des adversaires**\
  Définir une poursuite déterministe, l’axe de repli, les orientations possibles et la ligne de visée. Faire varier modérément leurs délais d’action et ajuster la vitesse de leurs balles.\
  **Contrôle** — Tester un chemin bloqué et un allié devant le canon. Vérifier que la vie, les points, les positions et la vitesse du joueur restent identiques aux trois difficultés. · [Essais](#essais) `T03`, `T21`, `T22`

- [ ] **4.7 · Enchaîner les vagues**\
  Calculer les destructions et le bonus de vague. Retirer les projectiles résiduels, replacer le joueur, conserver sa vie et son score et réinitialiser les échéances de la vague.\
  **Contrôle** — Vérifier un seul bonus, l’absence de recharge de vies et la limite de huit adversaires aux vagues 6 et 7. La difficulté choisie reste fixe. · [Essais](#essais) `T19`, `T20`

- [ ] **4.8 · Vérifier l’ordre des actions d’un même pas**\
  Appliquer l’ordre du § 8.9. Tester la dernière destruction et le dernier impact sur le joueur au même pas, les tirs nouvellement créés et les entrées après une pause.\
  **Contrôle** — La dernière vie perdue interrompt les actions et prime sur le bonus de vague. Une balle nouvellement créée n’avance pas deux fois. Espace maintenue ne relance aucun tir après la pause. · [Essais](#essais) `T23`

- [ ] **4.9 · Intégrer Tank à la console et aux records**\
  Afficher les chars, projectiles, vies, protection et vague dans le rendu commun. Ajouter Tank au catalogue quand il est jouable, vérifier les commandes et les trois clés de record.\
  **Contrôle** — Jouer à Tank puis à Snake. Aucun tir, délai, score courant ou ordre du premier jeu ne subsiste dans le second. Vérifier les six combinaisons disponibles. · [Essais](#essais) `C15`

- [ ] **V4 · Bilan de phase**\
  Sur les trois difficultés, déplacer le char, tirer, perdre une vie et changer de vague. Vérifier les silhouettes en rotation et comparer les vitesses à pas de temps égal. Terminer une partie, consulter son record puis relancer Snake.\
  **Décision** — Consigner le résultat et la preuve dans le journal. Cocher après validation des étapes et de leurs essais.

---

<a id="phase-5"></a>
## Phase 5 · Blockfall

**Troisième jeu et catalogue complet** · §§ 9, 10, 14 et 16.4

Confirmer le catalogue de six formes, le tassement par colonne et le barème de cascades proposés dans la fiche de Blockfall. La difficulté modifie uniquement la vitesse de descente naturelle.

- [ ] **5.1 · Définir les six pièces et leurs pivots**\
  Reprendre les coordonnées du § 9.3. Conserver la géométrie logique dans Rust et produire les cellules pour la pièce active et son aperçu.\
  **Contrôle** — Vérifier les tailles 2, 3, 3, 5, 5, 5, la connexité et l’absence de doublons. Quatre rotations autour du pivot rendent la forme initiale. · [Essais](#essais) `B02`, `B06`

- [ ] **5.2 · Générer les lots et l’entrée des pièces**\
  Mélanger un exemplaire de chaque forme par lot. Initialiser un terrain fixé vide, la première pièce et l’aperçu. Centrer la pièce au sommet sans ligne cachée.\
  **Contrôle** — Tester deux lots contrôlés, les six placements, le score initial et l’absence de descente avant Entrée. · [Essais](#essais) `B01`, `B03`, `B04`

- [ ] **5.3 · Déplacer et tourner sans chevauchement**\
  Définir les flèches gauche et droite, la répétition maintenue, la rotation horaire par appui sur haut et les limites. Valider toute la forme avant de la déplacer.\
  **Contrôle** — Au bord ou contre un bloc fixé, une rotation ou une translation impossible conserve toutes les cellules et l’ancre. · [Essais](#essais) `B07`, `B08`

- [ ] **5.4 · Gérer la gravité et la descente accélérée**\
  Appliquer la cadence choisie, la flèche bas et la priorité de descente quand deux échéances coïncident. Vider les commandes lors de la pause.\
  **Contrôle** — Vérifier les intervalles de 900, 700 et 500 ms si retenus. Le score et les lignes ne changent pas la gravité. Une seule descente ordinaire est possible par pas. · [Essais](#essais) `B05`, `B09`, `B19`

- [ ] **5.5 · Fixer la pièce et traiter la chute instantanée**\
  Fixer à la dernière position valide quand la descente est bloquée ou lors d’un appui sur Espace. Ajouter une seule fois la taille de la pièce au score.\
  **Contrôle** — Comparer une chute immédiate, une chute de distance nulle et une descente lente. Maintenir Espace ne fait pas tomber la pièce suivante. · [Essais](#essais) `B10`, `B11`, `B12`

- [ ] **5.6 · Effacer les lignes et calculer les cascades**\
  Retirer simultanément les lignes pleines, tasser chaque colonne dans l’ordre puis rechercher les nouvelles lignes. Calculer les points par passe et le compteur cumulé.\
  **Contrôle** — Sans ligne, les trous restent. Dans le cas du § 9.10, trois blocs fixés, une ligne puis deux en cascade donnent 93 points et trois lignes. · [Essais](#essais) `B13`, `B14`, `B15`, `B16`

- [ ] **5.7 · Enchaîner les pièces et détecter la défaite**\
  Appliquer l’ordre rotation, translation, chute ou descente, fixation, résolution, puis entrée de la pièce suivante. Réinitialiser les échéances et filtrer les touches héritées.\
  **Contrôle** — Une rangée haute partiellement occupée peut rester jouable. La défaite n’intervient que si la prochaine forme ne peut entrer après résolution. Aucune pièce refusée ne s’ajoute à la grille. · [Essais](#essais) `B17`, `B18`

- [ ] **5.8 · Intégrer Blockfall et son aperçu**\
  Dessiner les pièces actives et les blocs fixés, l’aperçu hors terrain et les lignes. Activer le jeu prêt dans le catalogue, enregistrer les records et raccorder la fin à la console.\
  **Contrôle** — Rejouer crée un terrain fixé vide, un nouveau lot et un score nul à difficulté identique. Les deux autres jeux restent utilisables. · [Essais](#essais) `B20`

- [ ] **V5 · Bilan de phase**\
  Jouer aux trois vitesses, faire tourner une pièce contre un bord, essayer les deux descentes, provoquer une ligne et une défaite, puis rejouer. Vérifier une cascade avec un état contrôlé. Repasser par Tank et Snake.\
  **Décision** — Consigner le résultat et la preuve dans le journal. Cocher après validation des étapes et de leurs essais.

---

<a id="phase-6"></a>
## Phase 6 · Stabilisation et livraison

**Version Windows prête à être évaluée** · §§ 15–17 et ensemble du § 16

Utiliser le candidat Windows issu du dépôt et les formats de distribution retenus. La préparation d’une version ne déclenche ni publication externe ni travail sur le Game Builder.

- [ ] **6.1 · Parcourir les trois jeux et les trois difficultés**\
  Sur une même exécution, passer de Snake à Tank puis à Blockfall et revenir au premier jeu. Comparer grille, menus, clavier, états, vitesse et score à chaque changement.\
  **Contrôle** — Les trois jeux partagent une grille verticale et un seul ordonnanceur actif. Chaque difficulté change exclusivement les cadences prévues. Contrôler de nouveau C15 sur les trois jeux. · [Essais](#essais) `C01`, `C07`

- [ ] **6.2 · Vérifier les neuf records ensemble**\
  Sur un profil de test isolé, terminer une partie dans chaque combinaison jeu–difficulté. Comparer les résultats avant et après redémarrage. Tester une égalité et un abandon.\
  **Contrôle** — Obtenir neuf lignes distinctes sur la base de test après les neuf fins. Vérifier le maximum par jeu au menu et la bonne valeur dans chaque difficulté. · [Essais](#essais) `D07`

- [ ] **6.3 · Tester les interruptions sur Windows**\
  Vérifier restauration, maximisation, minimum, densités d’affichage, perte de focus, erreurs IPC, dialogues et indisponibilité de SQLite. Contrôler l’usage sans souris et les textes en français.\
  **Contrôle** — Aucune case coupée, commande fantôme, reprise automatique ou fausse annonce de sauvegarde. Les messages d’erreur permettent d’identifier l’action utile.

- [ ] **6.4 · Faire la revue technique et la régression**\
  Rejouer les cas du § 16 applicables à la version finale, vérifier les bornes, les permissions, les ressources locales et le démarrage hors ligne. Relire la séparation entre Rust, TypeScript et SQLite.\
  **Contrôle** — Le registre des 87 cas distingue les réussites, les échecs et les essais non exécutés. Pour tout échec, ouvrir une correction ciblée puis refaire les contrôles concernés.

- [ ] **6.5 · Construire et installer le candidat Windows**\
  Depuis une copie de travail propre, compiler le frontend et la version desktop de production. Installer le paquet retenu dans un environnement de test. Vérifier nom, version, icônes, chemins des ressources et indépendance du serveur de développement.\
  **Contrôle** — L’exécutable installé démarre hors ligne et se relance avec ses données. Vérifier la conservation des records lors d’une mise à jour de test si une version antérieure existe.

- [ ] **6.6 · Clôturer la recette et préparer la remise**\
  Refaire le parcours critique sur le paquet installé. Actualiser README, commandes de lancement, touches, décisions retenues, limites et notes de version. Consigner la révision et le nom du paquet testé.\
  **Contrôle** — Chaque contrôle applicable dispose d’une preuve pour la version retenue. Tout test bloqué ou échec reste visible. Attendre la décision de livraison, sans publication automatique.

- [ ] **V6 · Bilan de phase**\
  Sur la version installée, sans réseau, essayer les trois jeux et chaque difficulté, fermer puis relancer. Vérifier les neuf records, l’icône et les dimensions. Identifier la version testée et consigner les anomalies restantes avant toute décision de diffusion.\
  **Décision** — Consigner le résultat et la preuve dans le journal. Cocher après validation des étapes et de leurs essais.

---

<a id="journal"></a>
## Journal de validation

Conserver une ligne par contrôle utile, avec le nom du test, la commande et son résultat ou l’observation faite dans la fenêtre. Si un essai échoue, noter le résultat attendu, ce qui s’est produit et la prochaine correction à demander. Une ligne datée permet de reprendre après une interruption ou un changement de conversation.

| Date | Étape ou bilan | État | Preuve ou écart observé | Prochaine action |
|---|---|---|---|---|
| — | 0.1 | À vérifier | État du dépôt inconnu | Faire l’inventaire en lecture seule |

<a id="essais"></a>
## Registre des 87 scénarios

Identifiants du § 16 de la spécification v0.2. Le numéro entre parenthèses désigne l’étape où le scénario doit être vérifié une première fois. Rejouer les cas concernés après une modification, puis lors de la recette finale. Une preuve de test automatisé ou une observation dans la fenêtre est nécessaire pour cocher un essai. Pour un cas non exécuté, laisser sa case ouverte et expliquer pourquoi dans le journal.

### Console · 18 essais

- [ ] **C01** (6.1) Ouvrir les trois jeux — Même grille logique de 12 × 24. Mêmes proportions physiques.
- [ ] **C02** (1.6) Agrandir la fenêtre à partir de 520 × 640 — Le score et les commandes restent visibles. Aucune case ni coordonnée ne se perd.
- [ ] **C03** (2.7) Tenter de réduire la fenêtre sous son minimum — Contrainte appliquée. Si le système impose exceptionnellement une surface insuffisante, partie suspendue.
- [ ] **C04** (1.8) Ouvrir la console, naviguer sans souris — Sélection visible et bornée en haut/bas. Aucune dépendance au clic.
- [ ] **C05** (1.8) Entrée sur un jeu, choix de difficulté, Échap — Aucun démarrage avant confirmation. Retour à la sélection du jeu.
- [ ] **C06** (3.4) Première ouverture d'une difficulté — Normal est présélectionné. Les trois choix présentent chacun leur propre record, ou un tiret en son absence.
- [ ] **C07** (6.1) Choisir Facile, Normal ou Difficile — Même terrain et règles. Les valeurs de cadence correspondent au tableau du jeu.
- [ ] **C08** (2.5) Démarrer, mettre en pause pendant plusieurs secondes — Aucun compteur ni élément de jeu n'avance durant la suspension.
- [ ] **C09** (2.5) Reprendre — Temps restant conservé. Aucun rattrapage du temps passé en pause.
- [ ] **C10** (2.5) Perte de focus alors qu'une touche est maintenue — Entrées vidées, pause. Retour du focus ne relance pas la simulation.
- [ ] **C11** (2.5) Ouvrir/annuler/confirmer l'abandon — Pas de simulation pendant le dialogue. Annuler respecte la phase. Confirmer revient sans record d'abandon.
- [ ] **C12** (1.5) Tick ou touche d'une session précédente — Aucun effet sur la session courante.
- [ ] **C13** (1.4) Actualisations irrégulières, retard de 800 ms — Le moteur rattrape au plus dix pas de 25 ms pour une demande de progression.
- [ ] **C14** (3.4) Rejouer depuis `Finished` — Nouvelle session, même difficulté, score zéro, terrain initial, même record.
- [ ] **C15** (4.9) Revenir au menu d'un jeu, en lancer un autre — Un seul jeu actif, pas de minuteur ni de projectile résiduel.
- [ ] **C16** (3.4) Fermer/réouvrir l'application — Le menu initial réapparaît, les records sont conservés et aucune partie en cours ne reprend.
- [ ] **C17** (1.7) Maintenir Entrée à travers plusieurs écrans — Une seule action. Pas de démarrage involontaire.
- [ ] **C18** (1.6) Redimensionnement et DPI différent — Cellules carrées, 24 lignes et 12 colonnes visibles, HUD lisible.

### Snake · 13 essais

- [ ] **S01** (2.1) Nouvelle session — La tête est en (6, 12), suivie de (5, 12) puis (4, 12). Le score est nul et la nourriture occupe une case libre.
- [ ] **S02** (2.2) Attendre sans appui puis presser la flèche opposée — Corps immobile, phase Waiting. Aucune action illégale.
- [ ] **S03** (2.2) Démarrer chacun des niveaux et simuler la cadence — Premier mouvement à 8, 6 ou 4 ticks respectivement.
- [ ] **S04** (2.3) Déplacement sans nourriture — Tête insérée, queue retirée, longueur et score inchangés.
- [ ] **S05** (2.4) Nourriture sur la prochaine tête — La longueur et le score augmentent chacun de 1. Une nouvelle nourriture apparaît sur une case libre.
- [ ] **S06** (2.2) Demi-tour immédiat — Direction ignorée.
- [ ] **S07** (2.2) Deux virages dans le même intervalle — Seul le premier virage valide est mémorisé.
- [ ] **S08** (2.3) Tête contre le bord — Défaite, dernier corps valide affiché, pas de point ajouté.
- [ ] **S09** (2.3) Tête contre un segment interdit — Défaite sans corruption de l'état.
- [ ] **S10** (2.3) Tête allant sur la queue libérée dans le même mouvement — Le déplacement est autorisé et la longueur ne change pas.
- [ ] **S11** (2.4) 287 cases occupées, dernière nourriture consommée — 288 cases occupées, victoire, score 285, aucune nourriture.
- [ ] **S12** (2.5) Pause après un virage tamponné — Tampon vidé, pas de déplacement pendant la pause, reprise selon la direction effectivement utilisée.
- [ ] **S13** (2.1) Génération de nourriture sur un état presque plein — Tirage dans les seules cases libres, pas de boucle indéfinie.

### SQLite · 13 essais

- [ ] **D01** (3.1) Base neuve — Table créée, version 1, neuf combinaisons potentielles mais aucune ligne artificielle.
- [ ] **D02** (3.2) Première partie terminée avec zéro — Ligne score 0, distincte d'absence.
- [ ] **D03** (3.2) Score supérieur pour une paire — Mise à jour de cette seule paire.
- [ ] **D04** (3.2) Score inférieur ou égal — Valeur persistée inchangée.
- [ ] **D05** (3.2) Records à la même difficulté pour jeux distincts — Aucun conflit entre eux.
- [ ] **D06** (3.2) Records à difficultés distinctes pour le même jeu — Aucun conflit entre eux.
- [ ] **D07** (6.2) Enregistrer les neuf paires — Neuf lignes uniques, aucun écrasement transversal.
- [ ] **D08** (3.3) Quitter après un score élevé avant fin normale — Aucune mise à jour d'abandon.
- [ ] **D09** (3.4) Redémarrer avec une base précédemment enregistrée — Valeurs identiques au cache chargé.
- [ ] **D10** (3.1) Valeur négative, supérieure à `u32::MAX` ou clé de difficulté inconnue — Rejet par validation et/ou contrainte SQL.
- [ ] **D11** (3.2) Écriture simultanée ou répétition d'un score inférieur — Le maximum de la paire est conservé.
- [ ] **D12** (3.5) Base indisponible puis redevenue accessible — Console jouable en mode dégradé, `R` recharge ou réessaie. Annonce de sauvegarde seulement après commit réussi.
- [ ] **D13** (3.4) Plusieurs difficultés ex aequo — Le meilleur score du jeu est affiché avec la difficulté la plus élevée parmi les ex æquo.

### Tank · 23 essais

- [ ] **T01** (4.1) Construire les matrices des deux chars — Exactement 7 et 6 cases. Chaque rotation correspond au tableau. Quatre rotations restaurent la forme initiale.
- [ ] **T02** (4.2) Créer une vague complète de huit adversaires — Toutes les empreintes et le joueur restent dans la grille, sans superposition de cases occupées.
- [ ] **T03** (4.6) Commencer une session Facile/Normal/Difficile — Mêmes positions, vies et adversaires. Seuls les délais de réaction et la vitesse des projectiles adverses varient.
- [ ] **T04** (4.3) Maintenir une flèche — Le joueur tente un déplacement d'ancre tous les 6 ticks. L'orientation correspond à la dernière flèche prioritaire.
- [ ] **T05** (4.3) Pivoter à côté d'un char voisin, chevauchement de cellules `1` — Rotation refusée intégralement, ancienne position et orientation préservées.
- [ ] **T06** (4.3) Rotation légale mais translation bloquée — Orientation adoptée. Ancre conservée.
- [ ] **T07** (4.5) Projectile passant par une cellule `0` sans autre occupation — Aucun impact sur ce char.
- [ ] **T08** (4.5) Projectile rencontrant une quelconque cellule `1` — Impact résolu selon le camp, projectile retiré.
- [ ] **T09** (4.4) Tir dans chaque orientation — Le projectile apparaît en `anchor + 2*d`, hors de la silhouette du tireur.
- [ ] **T10** (4.4) Tir devant la bordure — Pas de projectile hors grille. Cadence de tir consommée.
- [ ] **T11** (4.4) Tir vers une case occupée immédiatement devant le canon — Impact dans la phase de tir, sans attente du déplacement suivant.
- [ ] **T12** (4.4) Comparer un projectile joueur et adverse dans chaque difficulté — Le projectile du joueur avance d’une case toutes les 125 ms. Celui de l’adversaire avance toutes les 200, 175 ou 150 ms selon la difficulté.
- [ ] **T13** (4.4) Maintenir Espace — Intervalle minimal de 12 ticks entre tirs du joueur.
- [ ] **T14** (4.3) Deux chars tentent d'occuper la même case — Interdiction. Premier état légal selon l'ordre déterministe. Aucun dommage de contact.
- [ ] **T15** (4.4) Deux projectiles se croisent ou partagent une case — Les deux restent logiquement indépendants.
- [ ] **T16** (4.5) Viser deux fois la même case lors de la destruction d’un adversaire — La destruction de cet adversaire ne rapporte que 100 points au total.
- [ ] **T17** (4.5) Plusieurs projectiles adverses touchent le joueur dans le même tick — Au maximum une vie perdue. Protection 40 ticks.
- [ ] **T18** (4.5) Dernière vie perdue — Défaite immédiate. Aucune récompense de vague postérieure.
- [ ] **T19** (4.7) Dernier adversaire détruit, jeu toujours actif après le tick — Ajouter 100 points pour la destruction et 250 pour la vague. Conserver les vies et retirer les projectiles avant la vague suivante.
- [ ] **T20** (4.7) Passer de la vague 6 à 7 — Huit adversaires dans les deux, vitesses inchangées. Aucune nouvelle difficulté automatique.
- [ ] **T21** (4.6) Un char allié bloque la ligne de visée de l’adversaire — L’adversaire ne tire pas dans cette direction.
- [ ] **T22** (4.6) Adversaire essaie un axe bloqué — Examiner l'autre axe rapprochant légalement. Pas de déplacement diagonal.
- [ ] **T23** (4.8) Pause et reprise avec Espace maintenue — Aucun tir pendant la pause ou après la reprise sans nouvelle pression.

### Blockfall · 20 essais

- [ ] **B01** (5.2) Initialisation — Terrain fixé vide, une pièce active valide et un type suivant. Attente, score zéro.
- [ ] **B02** (5.1) Vérifier les six géométries — Cellules uniques, pivot présent, connexion cardinale. Taille 2, 3, 3, 5, 5, 5.
- [ ] **B03** (5.2) Observer deux lots mélangés contrôlés — Chacun contient exactement les six types. Répétition possible à leur jonction.
- [ ] **B04** (5.2) Calculer le placement initial de chaque type — Centrage conforme, cellule supérieure en y=0, aucune cellule hors grille.
- [ ] **B05** (5.4) Simuler la descente dans les trois difficultés — Premiers pas après 36, 28 ou 20 ticks. Gravité inchangée après plusieurs lignes.
- [ ] **B06** (5.1) Rotation libre, quatre fois — Retour à la géométrie initiale, ancre inchangée.
- [ ] **B07** (5.3) Rotation contre la bordure ou un bloc fixé — Refus intégral, position/orientation inchangées.
- [ ] **B08** (5.3) Translation gauche ou droite bloquée — Aucun déplacement partiel, aucun point.
- [ ] **B09** (5.4) Descente accélérée et gravité dues ensemble — Au plus un déplacement vertical ordinaire, compteur de gravité réinitialisé en cas de réussite.
- [ ] **B10** (5.5) Descente due bloquée — Fixation de la dernière position valide, score + taille de la pièce.
- [ ] **B11** (5.5) Espace avec une pièce juste au-dessus du sol — Chute jusqu'à la dernière position valide, fixation. Même résultat logique qu'une descente lente.
- [ ] **B12** (5.5) Espace maintenue lors du changement de pièce — Pas de chute instantanée répétée sans relâchement.
- [ ] **B13** (5.6) Fixation sans ligne pleine — Pas de tassement, vides conservés, seulement score de fixation.
- [ ] **B14** (5.6) Une ligne pleine avec blocs au-dessus — Ligne éliminée, +10 de ligne, tassement colonne par colonne, ordre relatif conservé.
- [ ] **B15** (5.6) Deux lignes pleines simultanément, première passe — Suppression simultanée, +40 de ligne, compteur +2.
- [ ] **B16** (5.6) Cascade obtenue après tassement — Résoudre jusqu'à stabilité. Coefficient de passe correct, aucune nouvelle pièce avant la fin.
- [ ] **B17** (5.7) Ligne 0 partiellement occupée hors silhouette d'entrée — Partie toujours jouable si la prochaine pièce tient.
- [ ] **B18** (5.7) Une case de la position de départ est occupée — Défaite, aucun bloc de la nouvelle pièce écrit dans la grille.
- [ ] **B19** (5.4) Mettre en pause en maintenant la flèche bas — Aucun mouvement en pause. Maintien vidé, reprise sans commande fantôme.
- [ ] **B20** (5.8) Rejouer après défaite — Grille vide, nouveau lot, score 0, même difficulté et record.
