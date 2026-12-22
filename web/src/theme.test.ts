// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";

import { nextTheme, setTheme, storedTheme } from "./theme";

/** Nút Giao diện: Sáng → Tối → Theo máy, nhớ lựa chọn, đặt `data-theme` đúng cách VietSoft. */
describe("giao diện sáng / tối", () => {
  beforeEach(() => {
    localStorage.clear();
    document.documentElement.removeAttribute("data-theme");
  });

  it("mac_dinh_theo_may_va_khong_dat_data_theme", () => {
    expect(storedTheme()).toBe("system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
  });

  it("bam_lan_luot_sang_toi_theo_may", () => {
    expect(nextTheme("system")).toBe("light");
    expect(nextTheme("light")).toBe("dark");
    expect(nextTheme("dark")).toBe("system");
  });

  it("chon_sang_hay_toi_thi_nho_va_dat_data_theme_theo_may_thi_bo", () => {
    setTheme("dark");
    expect(storedTheme()).toBe("dark");
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    setTheme("light");
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
    setTheme("system");
    expect(storedTheme()).toBe("system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
  });

  it("luu_bang_khoa_rieng_cua_readclue", () => {
    setTheme("dark");
    expect(localStorage.getItem("readclue.theme")).toBe("dark");
    // Không dùng chung khoá với VietNotion: hai app cùng tên miền vẫn chọn riêng được.
    expect(localStorage.getItem("vietnotion.theme")).toBeNull();
  });

  it("gia_tri_la_trong_bo_nho_thi_quay_ve_theo_may", () => {
    localStorage.setItem("readclue.theme", "hong");
    expect(storedTheme()).toBe("system");
  });
});
