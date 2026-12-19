# WaddevMusic Android Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un client Android natif qui lit la bibliothèque de `music.waddev.fr` (API Subsonic) avec lecture en arrière-plan, pochettes et durées justes, livré en APK par la CI GitHub.

**Architecture:** Une activité Compose, des ViewModels exposant des `StateFlow`, un `SubsonicRepository` au-dessus d'un client Retrofit/OkHttp, et un `PlaybackService` (Media3 `MediaSessionService`) qui possède le lecteur. Les identifiants sont chiffrés avec le Keystore.

**Tech Stack:** Kotlin 2.x, Jetpack Compose (Material 3), Media3 (ExoPlayer + session), Retrofit + OkHttp + kotlinx.serialization, Coil, DataStore, JUnit5/MockK/Turbine + OkHttp MockWebServer, Gradle (Kotlin DSL), GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-20-waddevmusic-android-design.md`

## Global Constraints

- Package et applicationId : `fr.waddev.music` ; nom affiché « WaddevMusic » ; licence GPL-3.0 (fichier `LICENSE`).
- minSdk 26, targetSdk 35, compileSdk 35 ; Kotlin + Jetpack Compose Material 3 uniquement (pas de vues XML sauf manifeste/thème).
- API Subsonic/OpenSubsonic 1.16.1 ; authentification par jeton : `t = md5(motdepasse + sel)`, `s = sel` aléatoire à chaque requête, `u`, `v=1.16.1`, `c=WaddevMusic`, `f=json`. Le mot de passe n'apparaît jamais dans une URL ni dans un log.
- Mot de passe stocké chiffré (Keystore) ; aucun mot de passe ou jeton dans les logs ; HTTPS vérifié (pas de TrustManager permissif).
- Serveur par défaut préremplie : `https://music.waddev.fr` (modifiable).
- Durée affichée = durée du catalogue (`duration` de `song`) quand celle du lecteur est nulle, inférieure à la position courante, ou éloignée de plus de 10 % (et de plus de 5 s) de celle du catalogue.
- Les morceaux peuvent n'avoir ni album (« Unknown »), ni pochette, ni année : jamais de crash ni de texte « null ».
- Interface en français d'abord (ressources `values/` = français, `values-en/` = anglais).
- La CI ne dépend d'aucun secret ; APK debug uniquement.

## Review Focus

- Mot de passe avec `&`, `%`, espaces ou accents : le jeton reste valide, rien d'exposé dans l'URL.
- Réponse Subsonic `status:"failed"` (code 40 mauvais identifiants, 70 introuvable) ou JSON invalide : message clair, pas de crash.
- Titre sans album, sans artiste, sans pochette, durée 0 : la liste, le lecteur et la notification restent lisibles.
- Perte réseau ou bascule Wi-Fi/4G pendant la lecture : la lecture reprend ou affiche une erreur, sans bloquer la file.
- Très grande bibliothèque (plusieurs milliers de titres) : listes paginées/virtualisées, pas de chargement total en mémoire.

---

### Task 1: Squelette Gradle et CI Android

**Files:**
- Create: `settings.gradle.kts`, `build.gradle.kts`, `gradle/libs.versions.toml`, `app/build.gradle.kts`, `app/src/main/AndroidManifest.xml`, `app/src/main/java/fr/waddev/music/MainActivity.kt`, `app/src/main/res/values/strings.xml`, `app/src/main/res/values-en/strings.xml`, `.github/workflows/android.yml`, `LICENSE` (GPL-3.0), `README.md`, `.gitignore`, `gradlew` + wrapper
- Test: `app/src/test/java/fr/waddev/music/SmokeTest.kt`

**Interfaces:**
- Produces: module `app` ; `MainActivity : ComponentActivity` affichant un `Text("WaddevMusic")` ; catalogue de versions `libs` (compose-bom, media3, retrofit, okhttp, coil, datastore, kotlinx-serialization, junit5, mockk, turbine, mockwebserver).

- [ ] **Step 1:** Écrire `SmokeTest.appId` : `assertEquals("fr.waddev.music", BuildConfig.APPLICATION_ID)`.
- [ ] **Step 2:** Lancer `./gradlew :app:testDebugUnitTest` → échec (projet absent).
- [ ] **Step 3:** Créer le projet Gradle (Kotlin DSL, wrapper 8.x, AGP 8.x, Compose compiler plugin) avec les dépendances du catalogue ; `MainActivity` minimal.
- [ ] **Step 4:** `./gradlew :app:testDebugUnitTest :app:assembleDebug` → réussite ; APK dans `app/build/outputs/apk/debug/`.
- [ ] **Step 5:** Workflow `android.yml` (déclencheurs `workflow_dispatch` et tags `v*`) : JDK 17, `gradle/actions/setup-gradle`, `./gradlew testDebugUnitTest assembleDebug`, `upload-artifact` de l'APK nommé `WaddevMusic-debug` ; sur tag, joindre l'APK à une release brouillon.
- [ ] **Step 6:** Commit `chore: squelette Gradle, CI Android`.

### Task 2: Client Subsonic

**Files:**
- Create: `app/src/main/java/fr/waddev/music/data/subsonic/SubsonicAuth.kt`, `SubsonicApi.kt`, `SubsonicModels.kt`, `SubsonicClient.kt`, `SubsonicException.kt`
- Test: `app/src/test/java/fr/waddev/music/data/subsonic/SubsonicAuthTest.kt`, `SubsonicClientTest.kt`

**Interfaces:**
- Produces:
  - `class SubsonicAuth(user: String, password: String, random: () -> String)` avec `fun params(): Map<String,String>` → `u, t, s, v, c, f`.
  - Modèles `@Serializable` : `Song(id, title, artist?, album?, albumId?, artistId?, duration: Int?, coverArt?, track?, year?, starred?: String?, suffix?, bitRate?)`, `Album(id, name, artist?, coverArt?, songCount?, year?)`, `Artist(id, name, coverArt?, albumCount?)`, `Playlist(id, name, songCount, coverArt?)`.
  - `class SubsonicClient(baseUrl: HttpUrl, auth: SubsonicAuth, http: OkHttpClient)` avec `suspend fun ping(): Unit`, `suspend fun albums(type: String, offset: Int, size: Int): List<Album>`, `suspend fun artists(): List<Artist>`, `suspend fun artist(id): List<Album>`, `suspend fun album(id): Pair<Album,List<Song>>`, `suspend fun search(query: String): SearchResult(artists, albums, songs)`, `suspend fun randomSongs(size: Int): List<Song>`, `suspend fun playlists(): List<Playlist>`, `suspend fun playlist(id): List<Song>`, `suspend fun star(id)`, `suspend fun unstar(id)`, `fun streamUrl(id, maxBitRate: Int?): HttpUrl`, `fun coverUrl(id, size: Int): HttpUrl`.
  - `class SubsonicException(val code: Int, message: String)`.

- [ ] **Step 1:** Tests `SubsonicAuthTest` : avec sel `"abc"` et mot de passe `"sesame"`, `t == md5("sesameabc")` en hexadécimal minuscules ; le mot de passe `"p&ss %é"` ne figure pas dans `params().values` ; deux appels donnent deux sels différents avec le générateur par défaut.
- [ ] **Step 2:** Tests `SubsonicClientTest` avec `MockWebServer` : `ping()` sur `{"subsonic-response":{"status":"ok"}}` réussit ; réponse `status:"failed"` code 40 lève `SubsonicException(40, …)` ; `album()` désérialise un morceau sans `album`, sans `coverArt` ni `duration` ; `streamUrl("tr-1", 128)` contient `maxBitRate=128` et ne contient pas le mot de passe ; JSON invalide lève `SubsonicException(0, …)`.
- [ ] **Step 3:** Lancer `./gradlew :app:testDebugUnitTest --tests "*Subsonic*"` → échec.
- [ ] **Step 4:** Implémenter ; OkHttp avec `Json { ignoreUnknownKeys = true; isLenient = true }` ; les erreurs réseau deviennent `SubsonicException(-1, …)` ; `star` ajoute `id=`.
- [ ] **Step 5:** Relancer les tests → réussite.
- [ ] **Step 6:** Commit `feat: client Subsonic (jeton + sel)`.

### Task 3: Identifiants chiffrés et écran de connexion

**Files:**
- Create: `data/settings/CredentialStore.kt`, `data/settings/SettingsRepository.kt`, `ui/login/LoginScreen.kt`, `ui/login/LoginViewModel.kt`, `ui/AppNav.kt`
- Modify: `MainActivity.kt`
- Test: `ui/login/LoginViewModelTest.kt`

**Interfaces:**
- Consumes: `SubsonicClient.ping()`, `SubsonicAuth`.
- Produces: `interface CredentialStore { fun load(): Credentials?; fun save(c: Credentials); fun clear() }` avec `data class Credentials(serverUrl: String, user: String, password: String)` ; `class LoginViewModel(clientFactory: (Credentials)->SubsonicClient, store: CredentialStore)` avec `val state: StateFlow<LoginState>` (`Idle | Loading | Error(message: String) | Success`) et `fun submit(url, user, password)`.

- [ ] **Step 1:** Tests : URL sans schéma (`music.waddev.fr`) normalisée en `https://music.waddev.fr/` ; mauvais identifiants (exception code 40) → `Error("Identifiants incorrects")` et rien n'est sauvegardé ; succès → `store.save` appelé une fois puis `Success` ; URL invalide → `Error` sans appel réseau.
- [ ] **Step 2:** Lancer les tests → échec.
- [ ] **Step 3:** Implémenter `EncryptedCredentialStore` (EncryptedSharedPreferences ou AES-GCM Keystore + DataStore) ; l'écran prérempli avec `https://music.waddev.fr` ; navigation : connecté → bibliothèque, sinon → connexion.
- [ ] **Step 4:** Tests → réussite ; `assembleDebug` OK.
- [ ] **Step 5:** Commit `feat: connexion et stockage chiffré`.

### Task 4: Bibliothèque (Titres, Albums, Artistes, Playlists) et pages détail

**Files:**
- Create: `data/SubsonicRepository.kt`, `ui/library/LibraryScreen.kt`, `LibraryViewModel.kt`, `ui/detail/AlbumScreen.kt`, `ArtistScreen.kt`, `PlaylistScreen.kt`, `ui/common/Cover.kt`, `ui/common/Format.kt`
- Test: `data/SubsonicRepositoryTest.kt`, `ui/common/FormatTest.kt`

**Interfaces:**
- Consumes: `SubsonicClient` (Task 2).
- Produces: `class SubsonicRepository(client: SubsonicClient)` avec `fun albumsPaged(): Flow<PagingData<Album>>` (pages de 50 via `getAlbumList2 type=alphabeticalByName`), `suspend fun allSongsRandom(size)`, `artists()`, etc. ; `fun formatDuration(seconds: Int?): String` (`null`/0 → `"–:––"`, 106 → `"1:46"`, 3725 → `"1:02:05"`) ; `@Composable Cover(coverArt: String?, size: Dp, fallbackName: String?)` (Coil ; repli = dégradé + initiale si l'image échoue).

- [ ] **Step 1:** Tests `FormatTest` (valeurs ci-dessus) ; test dépôt : `albumsPaged` demande `offset=0,size=50` puis `offset=50` ; un album sans nom d'artiste produit un libellé `"Artiste inconnu"` (pas « null »).
- [ ] **Step 2:** Tests → échec ; **Step 3:** implémenter (Paging 3 + `LazyColumn`/`LazyVerticalGrid`) ; onglets Titres (liste aléatoire/alphabétique via `search3` vide), Albums, Artistes, Playlists ; pages détail avec pochette, liste des morceaux, bouton « Tout lire ».
- [ ] **Step 4:** Tests → réussite ; **Step 5:** commit `feat: bibliothèque et pages détail`.

### Task 5: Recherche

**Files:** Create `ui/search/SearchScreen.kt`, `SearchViewModel.kt` ; Test `ui/search/SearchViewModelTest.kt`
**Interfaces:** Consumes `SubsonicClient.search`. Produces `SearchViewModel(client)` avec `val results: StateFlow<SearchState>` et `fun onQuery(q: String)` (anti-rebond 300 ms, requête vide → `SearchState.Empty` sans appel réseau).

- [ ] **Step 1:** Tests Turbine : trois frappes rapides n'émettent qu'une requête (temps virtuel) ; requête vide ne fait aucun appel ; erreur réseau → `SearchState.Error`.
- [ ] **Step 2–4:** échec, implémentation, réussite ; **Step 5:** commit `feat: recherche`.

### Task 6: Service de lecture (Media3)

**Files:**
- Create: `playback/PlaybackService.kt`, `playback/PlaybackController.kt`, `playback/MediaItems.kt`, `playback/DurationFix.kt`
- Modify: `AndroidManifest.xml` (service `foregroundServiceType="mediaPlayback"`, permissions `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, `POST_NOTIFICATIONS`)
- Test: `playback/DurationFixTest.kt`, `playback/MediaItemsTest.kt`

**Interfaces:**
- Consumes: `SubsonicClient.streamUrl/coverUrl`, `Song`.
- Produces: `fun Song.toMediaItem(client: SubsonicClient, maxBitRate: Int?): MediaItem` (id, URI de flux, métadonnées titre/artiste/album/artworkUri, `durationMs` du catalogue en extras) ; `fun effectiveDurationMs(playerMs: Long, catalogMs: Long?, positionMs: Long): Long` appliquant la règle de durée des contraintes globales ; `class PlaybackController(context)` exposant `val state: StateFlow<PlayerUiState>` (`current: Song?`, `isPlaying`, `positionMs`, `durationMs` corrigée, `shuffle`, `repeat`) et `play(songs: List<Song>, startIndex: Int)`, `pause()`, `next()`, `previous()`, `seekTo(ms)`, `toggleShuffle()`, `cycleRepeat()`.

- [ ] **Step 1:** Tests `DurationFixTest` : `(10_000, 106_760, 14_000)` → `106_760` (cas réel : 0:14 / 0:10) ; `(106_000, 106_760, 5_000)` → `106_000` ; `(0, null, 3_000)` → `0` ; `(0, 190_000, 3_000)` → `190_000` ; `MediaItemsTest` : un morceau sans album ni pochette produit un `MediaItem` sans exception, avec album vide et sans `artworkUri` nul.
- [ ] **Step 2:** Tests → échec ; **Step 3:** implémenter ; le service garde un `ExoPlayer` avec `setHandleAudioBecomingNoisy(true)`, `AudioAttributes` musique, reprise après perte de réseau (`setLoadControl` par défaut + `onPlayerError` → nouvelle tentative une fois) ; `maxBitRate` pris du réglage « réseau mobile » (Task 9) via `ConnectivityManager`.
- [ ] **Step 4:** Tests → réussite ; `assembleDebug` OK ; **Step 5:** commit `feat: lecture en arrière-plan (Media3)`.

### Task 7: Lecteur (plein écran + mini) et likes

**Files:** Create `ui/player/NowPlayingScreen.kt`, `MiniPlayer.kt`, `QueueSheet.kt`, `PlayerViewModel.kt` ; Test `ui/player/PlayerViewModelTest.kt`
**Interfaces:** Consumes `PlaybackController`, `SubsonicClient.star/unstar`. Produces `PlayerViewModel` avec `fun toggleLike()` (met à jour l'état localement avant l'appel réseau, annule en cas d'échec) et `val state`.

- [ ] **Step 1:** Tests : `toggleLike` bascule l'état puis revient en arrière si `star` lève `SubsonicException` ; la barre de progression ne dépasse jamais 100 % même si position > durée ; affichage `formatDuration(durationMs/1000)` jamais « 0:00 » quand le catalogue connaît la durée.
- [ ] **Step 2–4:** échec, implémentation (mini-lecteur persistant au-dessus de la barre de navigation, glisser pour ouvrir le plein écran), réussite ; **Step 5:** commit `feat: lecteur et likes`.

### Task 8: Pochettes et listes sans métadonnées

**Files:** Modify `ui/common/Cover.kt`, listes ; Test `ui/common/CoverFallbackTest.kt`
**Interfaces:** Produces `fun fallbackColor(name: String?): Color` (teinte HSL déterministe, sombre) et `fun fallbackInitial(name: String?): String` (premier caractère alphanumérique en majuscule, `"♪"` si aucun).

- [ ] **Step 1:** Tests : même nom → même couleur ; `null` et `""` → `"♪"` ; `"édith"` → `"É"` ; un nom d'émoji ne plante pas.
- [ ] **Step 2–4:** échec, implémentation, réussite ; cache disque Coil 100 Mo ; **Step 5:** commit `feat: pochettes de repli`.

### Task 9: Réglages

**Files:** Create `ui/settings/SettingsScreen.kt`, `SettingsViewModel.kt` ; Modify `SettingsRepository.kt` ; Test `ui/settings/SettingsViewModelTest.kt`
**Interfaces:** Produces `SettingsRepository.mobileMaxBitRate: Flow<Int?>` (défaut 128, `null` = original) ; `SettingsViewModel.logout()` efface `CredentialStore` et la file de lecture.

- [ ] **Step 1:** Tests : changer le débit émet la nouvelle valeur ; `logout()` appelle `store.clear()` et arrête la lecture.
- [ ] **Step 2–4:** échec, implémentation (serveur affiché, qualité réseau mobile, déconnexion, version, mention « basé sur RustMusic de larevuegeek » + licence GPL-3.0), réussite ; **Step 5:** commit `feat: réglages`.

### Task 10: Publication

**Files:** Modify `README.md`, `.github/workflows/android.yml` ; Create `CONTRIBUTING.md` court.

- [ ] **Step 1:** README en français : description, captures à venir, compilation locale, installation de l'APK, lien vers le serveur WaddevMusic, licence.
- [ ] **Step 2:** `gh repo create 7cf7231322/waddevmusic-android --public --source . --push` (dépôt public décidé avec l'utilisateur).
- [ ] **Step 3:** Lancer le workflow `Android` via `gh workflow run android.yml` ; attendre la fin avec `gh run watch` ; télécharger l'artefact `WaddevMusic-debug` ; vérifier que l'APK existe et que `aapt dump badging` indique `fr.waddev.music`.
- [ ] **Step 4:** Commit `docs: README et publication`.
