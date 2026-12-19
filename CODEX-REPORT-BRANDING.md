# Rapport de branding WaddevMusic

## Changements

- Nom Tauri, fenêtre, binaire et textes de l'interface en cinq langues : WaddevMusic. Les mentions de copyright originales et `LICENSE` sont conservés. L'écran À propos et les README mentionnent « basé sur RustMusic de larevuegeek ».
- Identifiant Tauri **conservé** : `com.larevuegeek.rustmusic`. Le code utilise directement cet identifiant pour retrouver `rustmusic.db`, les caches, les profils et les journaux. Le changer sans migration empêcherait la lecture des données existantes.
- Mise à jour intégrée désactivée : suppression de l'endpoint et de l'ancienne clé publique dans `tauri.conf.json`, arrêt de la vérification au démarrage, masquage du bouton dans À propos et désactivation de la création d'artefacts updater. Pour la réactiver, générer une paire de clés de signature propre au fork, configurer la clé publique et un endpoint de releases signé, puis réactiver ces trois points. Aucune clé n'a été générée.
- L'accueil sans bibliothèque propose l'ajout facultatif de `https://music.waddev.fr` sous le nom WaddevMusic. L'utilisateur garde le choix de se connecter et de choisir ses bibliothèques.
- Les liens de dons vers larevuegeek ont été retirés de l'écran À propos. Les URL de marque utilisées par les clients réseau ont été remplacées par le dépôt du fork ; les clients Deezer et LRCLIB restent présents. Les liens README, métadonnées des manifests et signalement de bug pointent vers le dépôt du fork.

## Vérification et limites

- `cargo check` a été lancé dans `src-tauri` mais s'est arrêté sur le téléchargement de `audioadapter-buffers` : crates.io est inaccessible. La tentative de relance avec accès réseau a été rejetée par le contrôle d'approbation. La compilation Rust n'a donc pas été confirmée.
- Vérification front impossible ici : `node_modules` est absent et la commande `npm` locale échoue avant l'exécution.
- Les fichiers `CHANGELOG.md`, archives de packaging et mentions historiques ne sont pas réécrits : ils décrivent les versions et droits du projet d'origine. Les fichiers d'icônes existants ne sont pas modifiés.
- Des modifications antérieures à cette tâche existaient dans `sync_service.rs`, `LibraryTrackRow.svelte`, `Player.svelte`, `player.service.ts` et `CODEX-REPORT.md` ; elles n'ont pas été touchées.

## Icônes à fournir

Dans `src-tauri/icons/` : `icon-source.svg`, `icon.png`, `icon.ico`, `icon.icns`, `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`, `icon-1024.png`, `icon-macos.png`, `tray-icon.svg`, `tray-32x32.png`, les fichiers `Square*Logo.png`, `StoreLogo.png`, ainsi que les variantes des sous-dossiers `android/` et `ios/` si ces plateformes sont utilisées.
