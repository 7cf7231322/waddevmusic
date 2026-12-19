# Rapport Android — tâches 2 à 5

## Réalisé

- Tâche 2 : authentification Subsonic par MD5 du mot de passe UTF-8 suivi d'un sel aléatoire par requête ; client OkHttp, modèles sérialisables, erreurs Subsonic et tests MockWebServer.
- Tâche 3 : stockage des identifiants avec `EncryptedSharedPreferences` et clé Keystore ; connexion HTTPS, normalisation d'adresse, écran français/anglais, tests du ViewModel.
- Tâche 4 : dépôt, albums paginés par lots de 50, listes Compose virtualisées, pages album/artiste/playlist, format de durée et tests.
- Tâche 5 : recherche `search3` avec anti-rebond de 300 ms, écran de résultats et tests à temps virtuel.
- Catalogue complété pour Paging 3, Lifecycle ViewModel Compose, Navigation Compose, Security Crypto et coroutines-test.

## Choix et limites

- L'écran Titres utilise actuellement `getRandomSongs(100)` ; l'API du plan ne fournit pas de pagination des titres. Les artistes et playlists sont chargés en une fois puis affichés dans `LazyColumn`.
- Les boutons « Tout lire » sont visibles mais désactivés : le contrôleur de lecture appartient à la tâche 6.
- Les messages d'erreur issus du ViewModel sont en français en dur ; les libellés de l'interface ont des ressources françaises et anglaises.

## Vérification en attente

- Aucune compilation ni aucun test local n'a été lancé, conformément à la consigne. Les imports, signatures et appels d'API doivent être confirmés par la CI après push.
- Les quatre commits locaux demandés n'ont pas pu être créés : `.git/index.lock` est inaccessible depuis le bac à sable et la demande d'élévation a échoué. Les changements restent dans l'arbre de travail, non indexés.
