<p align="center"><img src="docs/images/waddevmusic-logo.png" alt="WaddevMusic" width="128"></p>

# WaddevMusic pour Android

Client Android natif pour la bibliothèque WaddevMusic, accessible par l’API Subsonic/OpenSubsonic. Le projet est basé sur l'écosystème RustMusic de larevuegeek.

Ce dépôt contient pour l’instant le squelette de l’application : une activité Jetpack Compose affichant le nom de l’application. La connexion et la lecture seront ajoutées dans les tâches suivantes.

## Compilation en CI

Le workflow GitHub Actions **Android** exécute les tests et construit un APK debug sur chaque push vers `main`, sur les tags `v*` et à la demande (`workflow_dispatch`). Il installe JDK 17, le SDK Android 35 et Gradle 8.11.1, puis lance `gradle testDebugUnitTest` et `gradle assembleDebug`. Aucun secret n’est requis.

Récupérez l’artefact **WaddevMusic-debug** dans la page du workflow. Un tag `v*` crée aussi une release brouillon contenant cet APK.

## Installation de l’APK

Téléchargez l’artefact, extrayez `app-debug.apk`, puis ouvrez le fichier sur votre appareil Android (version 8.0 ou ultérieure). Autorisez l’installation depuis cette source si Android le demande. L’APK debug n’est pas destiné au Play Store.

## Licence

GPL-3.0. Voir [LICENSE](LICENSE).
