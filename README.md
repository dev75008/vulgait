# SOS Camille

Page unique de vulgarisation de l'infrastructure on-premise : systèmes
d'exploitation, virtualisation, sauvegarde, cloud, supervision, conteneurisation, réseau et sécurité. Aucun formulaire, aucun
JavaScript, aucune dépendance réseau.

Les dessins sont ceux du site [FullInfra](https://fullinfra.duckdns.org) :
icônes officielles Microsoft (Azure, Sauvegarde), dessin maison « Windows
Server » et pictogrammes Lucide (licence ISC, v0.468).

## Fonctionnement

`index.html` est généré par un binaire Rust. Les icônes officielles sont
embarquées à la compilation (`include_str!`), donc la page produite est
autonome : CSS en ligne, SVG en ligne, rien à télécharger.

## Générer la page

```sh
cargo run --release -- index.html
```

Le rendu est déterministe : aucune date insérée, aucun faux diff.

## Vérifier

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Les tests contrôlent les quatre familles et les trente et une technologies,
l'absence de formulaire, de champ et de script, la présence des icônes reprises
de FullInfra, les liens de navigation et l'absence de ressource externe.

## Structure

```
index.html            page générée (à committer, c'est le site)
src/main.rs           contenu, mise en page, styles, tests
src/icons.rs          icônes SVG (Microsoft Fluent, Lucide, dessin FullInfra)
assets/icons/         azure.svg, backup.svg — nécessaires à la compilation
Cargo.toml
```

## Modifier

- Technologies et familles : constante `FAMILIES` dans `src/main.rs`.
- Icônes : constantes de `src/icons.rs`, ou fichiers de `assets/icons/`.
- Couleurs et typographie : bloc `CSS` de `src/main.rs`, aligné sur FullInfra
  (`#0067b8`, Segoe UI, cartes à bordure fine).
- Après modification : `cargo test`, puis régénérer `index.html`.

## Publier sur GitHub Pages

1. Committer `index.html` à la racine du dépôt.
2. Settings → Pages → Source « Deploy from a branch ».
3. Branche `main`, dossier `/ (root)`, puis Save.
4. Le site apparaît sur `https://dev75008.github.io/vulgait/`.

## Crédits

- Icônes Microsoft Azure et Sauvegarde : jeu d'icônes officiel Microsoft,
  repris du dépôt FullInfra.
- Pictogrammes génériques : [Lucide](https://lucide.dev), licence ISC.
- Dessin « Windows Server » : FullInfra.
