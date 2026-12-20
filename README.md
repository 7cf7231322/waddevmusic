<p align="center"><img src="docs/logo.png" alt="WaddevMusic" width="128"></p>

﻿# WaddevMusic

Un seul dépôt, une branche par composant :

| Branche | Contenu | Base |
|---|---|---|
| [`server`](../../tree/server) | Serveur de musique (Rust, API Subsonic), pochettes toujours présentes | fork de [rustmusic-server](https://github.com/larevuegeek/rustmusic-server) (GPL-3.0) |
| [`desktop`](../../tree/desktop) | Client Windows / macOS / Linux (Tauri 2 + Svelte) | fork de [rustmusic-desktop](https://github.com/larevuegeek/rustmusic-desktop) (GPL-3.0) |
| [`android`](../../tree/android) | Client Android natif (Kotlin, Compose, Media3) | écrit pour WaddevMusic |

Chaque branche a son historique et sa CI GitHub Actions (onglet **Actions**) : un push sur la branche lance la compilation.

- `server` : image Docker `ghcr.io/7cf7231322/waddevmusic-server:server`
- `desktop` : installeur Windows en artefact
- `android` : APK debug en artefact

Licence : GPL-3.0 (voir la branche de chaque composant).
