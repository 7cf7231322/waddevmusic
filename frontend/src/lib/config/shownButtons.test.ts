import { describe, expect, it } from "vitest";
import { collapsedSidebarEmpty, hiddenButtons, isButtonChecked, isButtonShown, toggleButton, toggleShown } from "./shownButtons";

describe("hiddenButtons", () => {
  it("ne retient que les clés connues", () => {
    expect([...hiddenButtons('["player_like","inconnu"]')]).toEqual(["player_like"]);
    expect(hiddenButtons("pas du json").size).toBe(0);
    expect(hiddenButtons(null).size).toBe(0);
  });

  it("masque puis réaffiche", () => {
    const masque = toggleButton("[]", "topbar_mini");
    expect(masque).toBe('["topbar_mini"]');
    expect(toggleButton(masque, "topbar_mini")).toBe("[]");
  });
});

describe("isButtonShown", () => {
  const s = (hidden: string[], extra: Record<string, string> = {}) => ({ hidden_buttons: JSON.stringify(hidden), ...extra });

  it("lit l'ancien réglage des boutons qui en ont un", () => {
    expect(isButtonShown(s([], { show_sleep_timer: "false" }), "topbar_sleep")).toBe(false);
    expect(toggleShown(s([], { show_sleep_timer: "false" }), "topbar_sleep")).toEqual(["show_sleep_timer", "true"]);
    expect(toggleShown(s([]), "topbar_search")).toEqual(["hidden_buttons", '["topbar_search"]']);
  });

  it("garde toujours l'accès aux réglages", () => {
    expect(isButtonShown(s(["topbar_profile"]), "topbar_profile")).toBe(true);
    expect(toggleShown(s([]), "topbar_profile")).toBeNull();
  });

  it("masque les boutons du pied avec lui, sans oublier leur choix", () => {
    const pied = s(["expanded_footer"]);
    expect(isButtonShown(pied, "expanded_rescan")).toBe(false);
    expect(isButtonChecked(pied, "expanded_rescan")).toBe(true);
    expect(isButtonShown(s([]), "expanded_rescan")).toBe(true);
  });
});

describe("collapsedSidebarEmpty", () => {
  const tous = ["collapsed_library", "collapsed_folders", "collapsed_rescan", "collapsed_profile"];
  const s = (hidden: string[]) => ({ hidden_buttons: JSON.stringify(hidden) });
  const rien = { tiles: false, newLibrary: false, library: true, sectionRows: 0 };

  it("disparaît quand plus rien n'est à montrer", () => {
    expect(collapsedSidebarEmpty(s(tous), rien)).toBe(true);
  });

  it("reste dès qu'il y a quelque chose", () => {
    expect(collapsedSidebarEmpty(s([]), rien)).toBe(false);
    expect(collapsedSidebarEmpty(s(tous.filter((b) => b !== "collapsed_rescan")), rien)).toBe(false);
    expect(collapsedSidebarEmpty(s(tous), { ...rien, tiles: true })).toBe(false);
    expect(collapsedSidebarEmpty(s(tous), { ...rien, sectionRows: 1 })).toBe(false);
    expect(collapsedSidebarEmpty(s(tous), { ...rien, library: false, newLibrary: true })).toBe(false);
  });

  it("garde la colonne quand le bouton du haut y est rangé (#89)", () => {
    expect(collapsedSidebarEmpty(s([...tous, "topbar_sidebar"]), rien)).toBe(false);
  });

  it("sans bibliothèque, dossiers et rescan ne comptent pas", () => {
    expect(collapsedSidebarEmpty(s(["collapsed_profile"]), { ...rien, library: false })).toBe(true);
  });
});
