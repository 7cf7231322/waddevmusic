# Pochettes manquantes

## Cause

Le scan ne conservait une miniature que si le fichier avait une image intégrée ou si son dossier contenait une image reconnue. Les morceaux AAC concernés n'ont ni l'une ni l'autre. Leur album est vide ou « Unknown » ; la récupération Deezer existante cherchait seulement des albums à la demande et pouvait chercher littéralement « Unknown ». L'API Subsonic renvoyait directement `thumbnail_path` pour un morceau, puis une erreur si ce champ était vide.

## Changements

- `backend/src/controller/subsonic/subsonic_controller.rs` : repli morceau → album → artiste → recherche Deezer par artiste et titre pour un album inconnu → SVG généré ; repli album et artiste vers le SVG. Les recherches par morceau sont mémorisées sur disque, y compris les résultats vides. Les morceaux exposent désormais un identifiant `coverArt` même sans miniature locale. Tests unitaires sans réseau pour la priorité des chemins et le SVG.
- `backend/src/service/library/scan_analysis.rs` : une image intégrée vide ou impossible à sauvegarder laisse essayer la pochette du dossier.
- `backend/src/service/library/album_cover.rs` : les recherches d'album ignorent les titres vides et « Unknown ».

## Vérification incomplète

`cargo check` a été lancé, mais le registre crates.io est inaccessible dans le bac à sable. La tentative avec accès étendu a été rejetée par le mécanisme d'approbation. `cargo check --offline` échoue car `fast_image_resize` manque au cache local. Les tests ciblés n'ont donc pas pu être exécutés. Le rendu par le client RustMusic Desktop et les réponses réelles de Deezer restent à vérifier.

## Corrections après revue

- Pochette de secours en PNG 600 × 600, coloré selon l'artiste, avec `image/png` et un cache HTTP de cinq minutes.
- Pour un morceau dont l'album est vide ou « Unknown », la miniature de l'album est ignorée et la recherche Deezer précède le portrait de l'artiste. Les guillemets des termes recherchés deviennent des espaces.
- Une absence Deezer n'est mémorisée que pour une réponse valide avec `data` vide. Les images sont dans `covers/tracks`, hors du balayage des albums. Un fichier manquant invalide son marqueur, écrit par renommage d'un fichier temporaire. La lecture initiale du cache est sans verrou et le décodage est exécuté dans `spawn_blocking`.
- Tests unitaires ajustés pour le PNG, la priorité des chemins et la classification des réponses Deezer.

Vérification : `cargo check --manifest-path backend/Cargo.toml` réussi ; `cargo test --manifest-path backend/Cargo.toml cover_tests` réussi (4 tests, 0 échec).

