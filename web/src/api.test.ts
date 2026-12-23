import { afterEach, describe, expect, it, vi } from "vitest";
import { api, ApiError, onTeacherSessionExpired } from "./api";

function reply(status: number, body: unknown) {
  return vi.fn(async () => new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } }));
}

describe("phiên giáo viên", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("đường giáo viên gửi phiên và đúng lớp", async () => {
    const fetch = reply(200, { nickname: "Mai", deleted_submissions: 3 });
    vi.stubGlobal("fetch", fetch);
    const out = await api.deleteMember("phien", "lop-1", "hs-2");
    expect(out.deleted_submissions).toBe(3);
    const [path, init] = fetch.mock.calls[0] as unknown as [string, RequestInit];
    expect(path).toBe("/api/teacher/classes/lop-1/members/hs-2");
    expect(init.method).toBe("DELETE");
    expect((init.headers as Record<string, string>).authorization).toBe("Bearer phien");
  });

  it("401 kèm phiên thì báo hết phiên, 401 của học sinh thì không", async () => {
    const expired = vi.fn();
    const off = onTeacherSessionExpired(expired);
    vi.stubGlobal("fetch", reply(401, { error: "Mã truy cập không đúng hoặc đã hết hiệu lực." }));
    await expect(api.teacherClasses("cu")).rejects.toBeInstanceOf(ApiError);
    expect(expired).toHaveBeenCalledTimes(1);
    await expect(api.me("the-hoc-sinh")).rejects.toMatchObject({ status: 401 });
    expect(expired).toHaveBeenCalledTimes(1);
    off();
    await expect(api.teacherClasses("cu")).rejects.toBeInstanceOf(ApiError);
    expect(expired).toHaveBeenCalledTimes(1);
  });
});
