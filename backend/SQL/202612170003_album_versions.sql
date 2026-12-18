-- Album présent en plusieurs qualités : celle qu'un profil a choisie, et son fichier pour un titre.
CREATE TABLE album_version_choices (
    profil_id INTEGER  NOT NULL,
    album_id  CHAR(36) NOT NULL,
    sound     TEXT     NOT NULL,
    PRIMARY KEY (profil_id, album_id),
    FOREIGN KEY (profil_id) REFERENCES profil(id) ON DELETE CASCADE,
    FOREIGN KEY (album_id) REFERENCES library_albums(id) ON DELETE CASCADE
);

CREATE TABLE track_version_choices (
    profil_id INTEGER  NOT NULL,
    track_id  CHAR(36) NOT NULL,
    PRIMARY KEY (profil_id, track_id),
    FOREIGN KEY (profil_id) REFERENCES profil(id) ON DELETE CASCADE,
    FOREIGN KEY (track_id) REFERENCES library_tracks(id) ON DELETE CASCADE
);
