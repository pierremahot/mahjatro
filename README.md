# Mahjatro

**Mahjatro** est un jeu de **Mahjong Solitaire en 2,5D** développé en **Rust** avec **macroquad**, compilé en **WebAssembly** et installable en **PWA hors ligne** (idéal sur Chromebook en écran paysage).

Inspiré par l'esthétique zen japonaise, les combos explosifs de *Balatro* et les modificateurs de règles de *Cursed Words*, Mahjatro est conçu pour être **lisible, accessible et 100 % open source** (licence MIT).

## Fonctionnalités

### Mode Classique (Zen & Progression)
- **12 plateaux solvables** de tailles croissantes (de 40 tuiles à la *Grande Muraille* de 192 tuiles, dont *Tours Jumelles*, *Spirale du Lotus* et *Étoile Impériale*).
- **Parcours Infini** avec feuille de route visuelle et blocs de béton (`Stone`) garantis solvables sans mélange.
- **Défi du Jour** unique avec suivi de série quotidienne.
- **Chronomètre & records personnels** (`MM:SS`) sauvegardés localement par plateau.
- **Étoile Puriste** si le plateau est terminé sans mélange et sans indice.

### Mode Ascension (Roguelite)
- **5 sets de départ** déblocables (dont *Architecte*, un mode inversé où l'on pose ses tuiles sur une cour 6×4).
- **20 Talismans passifs** (Niv. 1 à 3) classés en **4 raretés** (`Commun`, `Rare`, `Epique`, `Legendaire`) et **6 catégories**, illustrés comme de véritables tuiles de Mahjong.
- **8 Sceaux de Règle** transformant profondément le plateau (*Sommet*, *Harmonie*, *Miroir*, *Trio*, *Cascade*, *Souverain*, *Alchimie*, *Echo du Joker*).
- **Ordre gauche → droite façon Balatro** : réorganisez vos Talismans et Sceaux par glisser-déposer (`drag & drop`) — placez vos `+Base` / `+Mult` à gauche de vos `×Mult` pour maximiser le score !
- **Séquence d'activation animée** : chaque tuile pouvoir s'illumine et applique son bonus l'une après l'autre lors du décompte.
- **Vente & remplacement** en Boutique pour adapter votre build face aux contraintes d'accumulation (max 4 Talismans, 2 Sceaux, 4 Jokers dans le sac).
- **6 Boss incarnés** avec portrait animé, barre de PV, bulle de dialogue réactive et effets d'ambiance.
- **Codex & 10 Défis Unlock** sauvegardés automatiquement dans le navigateur (`localStorage`).

### Audio & Accessibilité
- **Synthèse audio procédurale** intégrée (clacs de tuiles, gamme pentatonique de combo, tics de score progressifs, gong de victoire).
- **5 stations de radio** intégrées (*Jardin Koto*, *Pluie Lo-Fi*, *Temple Zen*, *Fever Zen*, *Nuit Sakura*).
- **Paramètres de lisibilité** : taille des chiffres (`Normal`, `Grand`, `Tres Grand`) et contraste renforcé des tuiles bloquées.

## Contrôles
- **Clic gauche** : sélectionner / associer les tuiles, cliquer les boutons.
- **Glisser-déposer (barre du haut / Boutique)** : réordonner vos Talismans et Sceaux de gauche à droite.
- **Molette souris** : zoomer / dézoomer (`45%` à `240%`) centré sur le curseur.
- **Clic molette (glisser)** ou **flèches clavier** : déplacer la caméra sur les grands plateaux.

## Compiler et tester en local

Prérequis : [Rust](https://rustup.rs/) et la cible WebAssembly :

```bash
rustup target add wasm32-unknown-unknown
```

Vérifier, tester et compiler :

```bash
cargo test
cargo check
cargo build --target wasm32-unknown-unknown --release
```

Lancer un serveur local pour jouer dans le navigateur :

```bash
python3 -m http.server 8080
```

Puis ouvrir `http://localhost:8080`.

## Déploiement automatique sur GitHub Pages

Le workflow [.github/workflows/deploy-pages.yml](.github/workflows/deploy-pages.yml) compile automatiquement le projet en WebAssembly et publie le dossier `dist/` sur **GitHub Pages** à chaque `push` sur la branche `main` (ou manuellement via *Actions*).

Pour l'activer sur votre dépôt GitHub :
1. Poussez ce dépôt sur GitHub (branche `main`).
2. Allez dans **Settings → Pages**.
3. Dans **Build and deployment → Source**, choisissez **GitHub Actions**.
4. Une fois le workflow vert, le jeu sera accessible à l'adresse `https://<utilisateur>.github.io/<nom-du-depot>/`.

### Installer en PWA sur Chromebook (hors ligne)
1. Ouvrez l'URL GitHub Pages dans **Chrome**.
2. Cliquez sur l'icône **Installer Mahjatro** dans la barre d'adresse (ou menu `⋮ → Enregistrer et partager → Installer Mahjatro`).
3. Le Service Worker met en cache l'interface et le fichier `.wasm` pour jouer hors ligne.

## Licence
Distribué sous licence [MIT](LICENSE).
