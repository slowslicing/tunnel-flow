// @vitest-environment jsdom
import { expect, it, vi } from "vitest";
import { initI18n, translate, setLanguage } from "./i18n";
vi.mock("./runtime", () => ({ isWeb: true }));
it("follows the browser, honors overrides and synchronizes tabs", () => {
  const lang = vi
    .spyOn(navigator, "language", "get")
    .mockReturnValue("zh-Hans-CN");
  const stop = initI18n();
  try {
    window.dispatchEvent(new Event("languagechange"));
    expect(document.documentElement.lang).toBe("zh-CN");
    expect(translate("Connect {0}", "db{1}")).toBe("连接 db{1}");
    setLanguage("en");
    expect(translate("Connect {0}", "db")).toBe("Connect db");
    localStorage.setItem("tunnelflow.language", "auto");
    window.dispatchEvent(
      new StorageEvent("storage", { key: "tunnelflow.language" }),
    );
    expect(translate("Language")).toBe("语言");
    lang.mockReturnValue("de-DE");
    window.dispatchEvent(new Event("languagechange"));
    expect(document.documentElement.lang).toBe("en");
  } finally {
    stop();
    lang.mockRestore();
    localStorage.clear();
  }
});
