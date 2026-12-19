# WaddevMusic Android — design

## Intention
Un client Android natif pour la bibliothèque WaddevMusic (serveur `music.waddev.fr`, fork de RustMusic Server, API Subsonic/OpenSubsonic 1.16.1). On écrit notre propre client parce que `larevuegeek/rustmusic-android` n'a pas de licence (copie et redistribution impossibles) et que le client de bureau n'existe pas sur Android.

## Objectifs
- Écouter sa bibliothèque depuis le téléphone, écran éteint, avec notification et commandes sur l'écran verrouillé et en Bluetooth.
- Afficher les pochettes (le serveur en renvoie toujours une).
- Durée et barre de progression toujours justes (on affiche la durée connue du catalogue quand le flux annonce une durée fausse, comme corrigé sur le bureau).
- APK compilé par GitHub Actions, installable à la main.

## Hors objectifs (v1)
Téléchargements hors ligne, Android Auto, Chromecast/DLNA, lecture bit-perfect/DSD, version iOS, Play Store, édition des tags.

## Anti-objectifs
Dépendre d'un service tiers ; stocker le mot de passe en clair ; casser la lecture quand le réseau bascule Wi-Fi/4G.

## Approches considérées
1. **Natif Kotlin (Jetpack Compose + Media3) — choisie.** Lecture en arrière-plan fiable, CI simple.
2. Flutter — rejetée : lecture en arrière-plan moins fiable, plus de colle.
3. Tauri 2 mobile — rejetée : lecture dans une page web, la moins fiable en arrière-plan.

## Choix techniques (nos choix, modifiables)
- Kotlin, Jetpack Compose (Material 3), minSdk 26, targetSdk 35.
- Lecture : AndroidX Media3 (ExoPlayer + MediaSessionService) ; flux Subsonic `stream` (`format=raw` par défaut pour recevoir le fichier tel quel, `maxBitRate` en réseau mobile).
- Réseau : Retrofit/OkHttp + kotlinx.serialization ; authentification Subsonic par jeton + sel (`t`, `s`), jamais le mot de passe en clair dans les URL.
- Pochettes : Coil, via `getCoverArt`.
- Stockage : DataStore pour les réglages ; mot de passe/jeton chiffré (EncryptedSharedPreferences/Keystore). Pas de base locale en v1 (cache mémoire + cache disque OkHttp).
- Architecture : une activité, ViewModels + StateFlow, un dépôt « SubsonicRepository ».
- Identité : nom « WaddevMusic », id `fr.waddev.music`, licence GPL-3.0 pour rester compatible avec le reste.

## Écrans v1
1. Connexion : adresse du serveur (préremplie `https://music.waddev.fr`), identifiant, mot de passe, test `ping`.
2. Accueil/bibliothèque : onglets Titres, Albums, Artistes, Playlists ; tri et défilement par lettre.
3. Recherche (`search3`).
4. Page album / artiste / playlist.
5. Lecteur plein écran + mini-lecteur persistant ; file d'attente ; aléatoire/répétition ; like (`star`/`unstar`).
6. Réglages : serveur, qualité réseau mobile, déconnexion.

## Contraintes
- Le serveur est derrière Cloudflare (HTTPS) ; les certificats doivent rester vérifiés.
- Les titres de la bibliothèque n'ont pas d'album (« Unknown ») : l'interface doit être agréable quand album et pochette sont vides.
- Build reproductible en CI (`gradle assembleDebug`), sans secret ; la signature de publication viendra plus tard.

## Laissé au constructeur
Charte graphique détaillée (couleurs WaddevMusic), icônes (à fournir), traduction (français d'abord, anglais ensuite), tests (unitaires du client Subsonic avec réponses simulées ; test instrumenté de lecture sur émulateur dans la CI quand possible).

## Livrables
Dépôt public `7cf7231322/waddevmusic-android` (GPL-3.0), workflow `Android` : APK debug en artefact à la demande et à chaque étiquette `v*`.
