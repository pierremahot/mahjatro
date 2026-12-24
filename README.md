# Mahjatro

**Mahjatro** est un jeu de **Mahjong Solitaire en 2,5D** développé en **Rust** avec **macroquad**, compilé en **WebAssembly** et installable en **PWA hors ligne** (sur Chromebook, ordinateur, tablette et mobile portrait/paysage).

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

### Installation rapide et idempotente

Le dépôt inclut un fichier [rust-toolchain.toml](rust-toolchain.toml) (canal `stable`, `rustfmt`, `clippy` et cible `wasm32-unknown-unknown`) ainsi qu'un script [scripts/setup-dev.sh](scripts/setup-dev.sh) relançable sans effet de bord :

```bash
make setup
# ou sans make :
./scripts/setup-dev.sh
```

Sur Linux sans `sudo` ni `gcc` (ex. environnement confiné / snap), utilisez la variante rootless qui installe Zig `0.17.1` (vérifié SHA-256) comme wrapper `cc` :

```bash
make setup-zig
# ou :
./scripts/setup-dev.sh --zig-cc
```

Ajoutez `--verify` pour lancer automatiquement `cargo test`, `cargo check` et le build WebAssembly release à la fin de l'installation.

### Commandes de développement

Avec `make` (`make help` pour la liste complète) :

```bash
make test       # Tests unitaires
make check      # Verification rapide de compilation
make wasm       # Build WebAssembly release
make serve      # Compile en WASM et sert sur http://127.0.0.1:8080
make dist       # Prepare dist/ a l'identique du workflow GitHub Pages
make fmt        # Formate le code (rustfmt)
make lint       # Analyse statique (clippy)
```

Équivalents directs sans `make` :

```bash
cargo test
cargo check
cargo build --target wasm32-unknown-unknown --release
python3 -m http.server 8080 --bind 127.0.0.1
```

### Tester sur un téléphone (même Wi-Fi)

```bash
make serve HOST=0.0.0.0 PORT=8080
```

Puis ouvrez `http://<ip-locale-de-votre-machine>:8080` dans le navigateur du téléphone.

### Rappel de versionnement PWA

À chaque nouvelle version déployée, pensez à incrémenter `CACHE_NAME` dans [sw.js](sw.js) et `APP_VERSION` dans [src/main.rs](src/main.rs) afin de déclencher la bannière de mise à jour PWA.

## Déploiement automatique sur GitHub Pages

Le workflow [.github/workflows/deploy-pages.yml](.github/workflows/deploy-pages.yml) compile automatiquement le projet en WebAssembly et publie le dossier `dist/` sur **GitHub Pages** uniquement lorsqu'un push sur `main` modifie des fichiers applicatifs/WASM (`src/`, `assets/`, `Cargo.toml`, `Cargo.lock`, `.cargo/`, `index.html`, `manifest.json`, `sw.js`, `icon.svg`, `mq_js_bundle.js`) — ou manuellement via *Actions*. Les commits touchant uniquement la doc ou l'outillage dev (`README.md`, `Makefile`, `scripts/`, `rust-toolchain.toml`, `.gitignore`, `.github/`) ne déclenchent donc pas de nouvelle release (et `[skip ci]` dans un message de commit permet aussi d'ignorer le déploiement).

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
