// Liens de soutien du projet : section « Soutenir » d'À propos et message après une mise à jour.
export const SUPPORT_LINKS = {
  patreon: "https://github.com/7cf7231322/waddevmusic-desktop",
  kofi: "https://github.com/7cf7231322/waddevmusic-desktop",
  paypal: "https://github.com/7cf7231322/waddevmusic-desktop",
  github: "https://github.com/7cf7231322/waddevmusic-desktop",
} as const;

/** Section « Soutenir » du site, dans la langue de l'appli (objectif de dons et moyens de soutien). */
export function supportPageUrl(locale: string): string {
  void locale;
  return `https://github.com/7cf7231322/waddevmusic-desktop`;
}
