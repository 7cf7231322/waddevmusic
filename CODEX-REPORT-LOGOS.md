# Logos WaddevMusic

- Logo partagé du client remplacé par le SVG WaddevMusic avec le texte « WaddevMusic » (en-tête, connexion, installation et autres usages du composant).
- Favicon ICO, icônes SVG/PNG et Apple Touch remplacés ; tailles PNG adaptées avec System.Drawing, PNG 512 copié depuis docs/images. Nom du manifeste PWA et titres de page : WaddevMusic.
- Mention « basé sur RustMusic Server (GPL-3.0) » ajoutée à la connexion, à l’installation et à la page À propos.
- Contrôles réussis : JSON du manifeste, existence des ressources, dimensions PNG, identité des copies SVG et syntaxe JavaScript de app.html ; git diff --check.
- Non vérifié : syntaxe Svelte/TypeScript complète (dépendances frontend absentes), rendu navigateur et installation PWA. Aucune compilation lourde ni installation de dépendances. Aucun commit.
