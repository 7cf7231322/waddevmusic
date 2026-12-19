# Rapport — tâche 1 Android

## Réalisé

- Projet Android Kotlin DSL à module `app`, activité Compose minimale, thème Material 3 dans Compose, ressources françaises et anglaises, icône adaptative vectorielle.
- Catalogue de dépendances pour les tâches suivantes et test de fumée JUnit 4 sur `BuildConfig.APPLICATION_ID`.
- Workflow GitHub Actions avec installation du SDK et de Gradle, tests, APK debug en artefact, release brouillon sur tag `v*`.
- README, `.gitignore` et texte GPL-3.0 copié depuis le dépôt `server` voisin.

## Versions

- Gradle CI 8.11.1 ; AGP 8.7.3 ; Kotlin et plugin Compose 2.0.21 ; JDK 17 ; compileSdk/targetSdk 35 ; minSdk 26.
- Compose BOM 2024.12.01 ; Activity Compose 1.9.3 ; Media3 1.5.1 ; Retrofit 2.11.0 ; OkHttp/MockWebServer 4.12.0 ; Coil 2.7.0 ; DataStore 1.1.1 ; kotlinx.serialization 1.7.3.
- JUnit 4.13.2 ; MockK 1.13.13 ; Turbine 1.2.0.

## Vérification impossible localement

Conformément à la demande, aucune compilation ni aucun test Gradle n’a été lancé : le SDK Android et Gradle ne sont pas installés ici. La résolution des dépendances, le test de fumée, la compilation de l’APK et la création de release devront être vérifiés par la CI GitHub après le push.
