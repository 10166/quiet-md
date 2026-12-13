// Signing in with an email code (api/src/email.ts): the EMAIL binding stood in for by one that keeps what it was asked to send.
import { describe, expect, it } from "vitest";
import api from "../api/src/index";
import { internalApi } from "../api/src/ops";
import { EMAIL_CODE_EXPIRED, EMAIL_CODE_WRONG } from "../shared/api";
import { E, call, signIn, userOf } from "./helpers";

type Sent = { to: string; from: { email: string; name: string }; subject: string; text: string; html: string };
const ctx = () => ({ waitUntil() {}, passThroughOnException() {}, props: {} }) as unknown as ExecutionContext;

function mailer(fail = false) {
  const sent: Sent[] = [];
  const env = { ...E, EMAIL: { async send(m: Sent) { if (fail) throw Object.assign(new Error("nope"), { code: "E_SENDER_NOT_VERIFIED" }); sent.push(m); return { messageId: "m" }; } } };
  return { env, sent, last: () => sent.at(-1)!.subject.match(/^(\d{6}) /)![1] };
}

let n = 0;
const ip = () => `100.64.0.${++n}`;
const post = (env: any, path: string, b: unknown, from = ip()) => api.fetch(new Request(`https://api.test${path}`, { method: "POST", headers: { "Quiet-Protocol": "1", "Content-Type": "application/json", "CF-Connecting-IP": from }, body: JSON.stringify(b) }), env, ctx());
const start = (env: any, email: string, from?: string) => post(env, "/v1/auth/email/start", { email }, from);
const verify = (env: any, email: string, code: string, from?: string) => post(env, "/v1/auth/email/verify", { email, code, device_id: "d-email", device_name: "Mac", platform: "macos" }, from);
const message = async (r: Response) => ((await r.json()) as any).error?.message;

describe("signing in with an email code", () => {
  it("sends a six-digit code, keeps only its HMAC, and signs in with it once", async () => {
    const m = mailer();
    const r = await start(m.env, "  New.Person@Example.com ");
    expect(r.status).toBe(200);
    expect(await r.json()).toEqual({ sent: true, resend_after: 60, expires_in: 600 });
    expect(m.sent).toHaveLength(1);
    const code = m.last();
    expect(m.sent[0].to).toBe("new.person@example.com");
    expect(m.sent[0].from).toEqual({ email: "no-reply@quiet.md", name: "Quiet" });
    expect(m.sent[0].text).toContain(code);
    expect(m.sent[0].html).toContain(code);
    expect(m.sent[0].text).toContain("验证码");
    expect(m.sent[0].text).toContain("sign-in code");
    const row = await E.DB.prepare("SELECT * FROM email_codes WHERE email = 'new.person@example.com'").first();
    expect(row.code_hash).toMatch(/^[0-9a-f]{64}$/);
    expect(JSON.stringify(row)).not.toContain(code);
    expect(row.expires_at - row.created_at).toBe(600_000);

    const ok = await verify(m.env, "NEW.PERSON@example.com", code);
    expect(ok.status).toBe(200);
    const j = (await ok.json()) as any;
    expect(j.token).toMatch(/^qs_/);
    expect(j.user).toMatchObject({ email: "new.person@example.com", name: "new.person" });
    expect((await call(j.token, "GET", "/v1/me")).status).toBe(200);
    const id = await E.DB.prepare("SELECT provider, subject FROM identities WHERE user_id = ?").bind(j.user.id).first();
    expect(id).toEqual({ provider: "email", subject: "new.person@example.com" });
    // Used once: gone.
    const again = await verify(m.env, "new.person@example.com", code);
    expect(again.status).toBe(401);
    expect(await message(again)).toBe(EMAIL_CODE_EXPIRED);
    expect(await E.DB.prepare("SELECT 1 FROM email_codes WHERE email = 'new.person@example.com'").first()).toBeNull();
  });

  it("answers the same whether the address has an account or not", async () => {
    const m = mailer();
    await signIn("has-account@example.com");
    const a = await start(m.env, "has-account@example.com");
    const b = await start(m.env, "no-account@example.com");
    expect(a.status).toBe(b.status);
    expect(await a.json()).toEqual(await b.json());
    expect([...a.headers]).toEqual([...b.headers]);
    // Both get an email, worded the same.
    expect(m.sent.map((s) => s.to)).toEqual(["has-account@example.com", "no-account@example.com"]);
    expect(m.sent[0].text.replace(/\d{6}/g, "")).toBe(m.sent[1].text.replace(/\d{6}/g, ""));
    // A wrong code says the same for both too.
    expect(await message(await verify(m.env, "has-account@example.com", "000000"))).toBe(await message(await verify(m.env, "no-account@example.com", "000000")));
    // And so does an address with no code waiting.
    expect(await message(await verify(m.env, "never-asked@example.com", "123456"))).toBe(EMAIL_CODE_EXPIRED);
  });

  it("refuses a code after ten minutes", async () => {
    const m = mailer();
    await start(m.env, "late@example.com");
    const code = m.last();
    await E.DB.prepare("UPDATE email_codes SET expires_at = ? WHERE email = 'late@example.com'").bind(Date.now() - 1).run();
    const r = await verify(m.env, "late@example.com", code);
    expect(r.status).toBe(401);
    expect(await message(r)).toBe(EMAIL_CODE_EXPIRED);
    expect(await E.DB.prepare("SELECT 1 FROM email_codes WHERE email = 'late@example.com'").first()).toBeNull();
  });

  it("allows five tries, then the code is spent even if the sixth is right", async () => {
    const m = mailer();
    await start(m.env, "guess@example.com");
    const code = m.last();
    const wrong = code === "111111" ? "222222" : "111111";
    for (let i = 0; i < 4; i++) expect(await message(await verify(m.env, "guess@example.com", wrong))).toBe(EMAIL_CODE_WRONG);
    expect(await message(await verify(m.env, "guess@example.com", wrong))).toBe(EMAIL_CODE_EXPIRED);
    const r = await verify(m.env, "guess@example.com", code);
    expect(r.status).toBe(401);
    expect(await message(r)).toBe(EMAIL_CODE_EXPIRED);
  });

  it("takes a right code after wrong ones, with spaces in it, and a new code replaces the old", async () => {
    const m = mailer();
    await start(m.env, "retry@example.com");
    const first = m.last();
    await E.DB.prepare("UPDATE email_codes SET created_at = created_at - 61000 WHERE email = 'retry@example.com'").run();
    await start(m.env, "retry@example.com");
    const second = m.last();
    if (first !== second) expect(await message(await verify(m.env, "retry@example.com", first))).toBe(EMAIL_CODE_WRONG);
    expect(await message(await verify(m.env, "retry@example.com", "12345"))).toBe(EMAIL_CODE_WRONG);
    // As pasted from the email with a space, or typed full-width by a Chinese input method.
    const wide = [...second].map((d) => String.fromCharCode(0xff10 + Number(d))).join("");
    expect((await verify(m.env, "retry@example.com", `${wide.slice(0, 3)} ${wide.slice(3)}`)).status).toBe(200);
  });

  it("signs in once when the same code comes twice at once", async () => {
    const m = mailer();
    await start(m.env, "race@example.com");
    const code = m.last();
    const rs = await Promise.all([verify(m.env, "race@example.com", code), verify(m.env, "race@example.com", code), verify(m.env, "race@example.com", code)]);
    expect(rs.map((r) => r.status).sort()).toEqual([200, 401, 401]);
  });

  it("waits a minute between codes to one address, and five an hour", async () => {
    const m = mailer();
    expect((await start(m.env, "busy@example.com")).status).toBe(200);
    const soon = await start(m.env, "busy@example.com");
    expect(soon.status).toBe(429);
    const retry = Number(soon.headers.get("Retry-After"));
    expect(retry).toBeGreaterThan(0);
    expect(retry).toBeLessThanOrEqual(60);
    for (let i = 0; i < 4; i++) {
      await E.DB.prepare("UPDATE email_codes SET created_at = created_at - 61000 WHERE email = 'busy@example.com'").run();
      expect((await start(m.env, "busy@example.com")).status).toBe(200);
    }
    await E.DB.prepare("UPDATE email_codes SET created_at = created_at - 61000 WHERE email = 'busy@example.com'").run();
    const sixth = await start(m.env, "Busy@Example.com");
    expect(sixth.status).toBe(429);
    expect(m.sent).toHaveLength(5);
  });

  it("limits codes from one network to ten an hour, whatever the addresses", async () => {
    const m = mailer();
    const from = "100.64.1.77";
    for (let i = 0; i < 10; i++) expect((await start(m.env, `net-${i}@example.com`, from)).status).toBe(200);
    expect((await start(m.env, "net-10@example.com", from)).status).toBe(429);
    expect((await start(m.env, "net-10@example.com", "100.64.1.78")).status).toBe(200);
    expect(m.sent).toHaveLength(11);
  });

  it("turns away what isn't an address, and says when it couldn't send", async () => {
    const m = mailer();
    for (const bad of ["", "no-at-sign", "a@b", "a b@example.com", "x@-example.com", 42]) expect((await start(m.env, bad as string)).status).toBe(400);
    const broken = mailer(true);
    const r = await start(broken.env, "unsent@example.com");
    expect(r.status).toBe(503);
    expect(await E.DB.prepare("SELECT 1 FROM email_codes WHERE email = 'unsent@example.com'").first()).toBeNull();
    // Without the binding (or, outside dev, the secret) it's off.
    expect((await start({ ...E, EMAIL: undefined }, "off@example.com")).status).toBe(503);
    expect((await start({ ...m.env, ENVIRONMENT: "staging", EMAIL_CODE_SECRET: undefined }, "off@example.com")).status).toBe(503);
  });

  it("joins the account the address already signs in to with Google, and Google joins one made with email", async () => {
    const m = mailer();
    const google = await signIn("both@example.com");
    const user = await userOf(google);
    await start(m.env, "Both@example.com");
    const r = (await (await verify(m.env, "both@example.com", m.last())).json()) as any;
    expect(r.user.id).toBe(user);
    const me = (await (await call(r.token, "GET", "/v1/me")).json()) as any;
    expect(me.sign_ins).toEqual([{ provider: "google", email: "both@example.com" }, { provider: "email", email: "both@example.com" }]);

    await start(m.env, "email-first@example.com");
    const e = (await (await verify(m.env, "email-first@example.com", m.last())).json()) as any;
    expect(await userOf(await signIn("email-first@example.com"))).toBe(e.user.id);
  });

  it("adds and removes email as a way to sign in", async () => {
    const m = mailer();
    const token = await signIn("linker@example.com");
    const user = await userOf(token);
    await start(m.env, "other-address@example.com");
    const code = m.last();
    const link = (b: unknown) => api.fetch(new Request("https://api.test/v1/me/sign-ins", { method: "POST", headers: { "Quiet-Protocol": "1", Authorization: `Bearer ${token}` }, body: JSON.stringify(b) }), m.env, ctx());
    const wrong = await link({ provider: "email", email: "other-address@example.com", code: code === "000000" ? "111111" : "000000" });
    expect(wrong.status).toBe(401);
    const ok = await link({ provider: "email", email: "Other-Address@example.com", code });
    expect(ok.status).toBe(200);
    expect(((await ok.json()) as any).sign_ins).toEqual([{ provider: "google", email: "linker@example.com" }, { provider: "email", email: "other-address@example.com" }]);
    // Now the other address signs in to this account.
    await start(m.env, "other-address@example.com");
    expect(((await (await verify(m.env, "other-address@example.com", m.last())).json()) as any).user.id).toBe(user);
    const gone = await call(token, "DELETE", "/v1/me/sign-ins/email");
    expect(((await gone.json()) as any).sign_ins).toEqual([{ provider: "google", email: "linker@example.com" }]);
  });

  it("works for the web Worker through Internal", async () => {
    const m = mailer();
    const i = internalApi(m.env);
    const s = await i.emailStart("Web@Example.com", "100.64.2.9");
    expect(s).toEqual({ ok: true, value: { sent: true, resend_after: 60, expires_in: 600 } });
    const bad = await i.signInEmail("web@example.com", "abc", "Chrome on macOS", "100.64.2.9");
    expect(bad).toMatchObject({ ok: false, code: "unauthorized", message: EMAIL_CODE_WRONG });
    const ok = await i.signInEmail("web@example.com", m.last(), "Chrome on macOS", "100.64.2.9");
    expect(ok.ok).toBe(true);
    const kind = await E.DB.prepare("SELECT kind FROM sessions WHERE user_id = ?").bind((ok as any).value.user.id).first();
    expect(kind.kind).toBe("web");
  });
});
