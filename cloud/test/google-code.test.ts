// The desktop app's Google code traded by the service (auth.ts tradeCode): Google's keys and token endpoint stood in for.
import { SignJWT, createLocalJWKSet, exportJWK, generateKeyPair } from "jose";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import api from "../api/src/index";
import { standInGoogle } from "../api/src/auth";
import { E, call } from "./helpers";

const DESKTOP = "314653000605-sa5f21o0eo34oc9js7s5qv3qeotsgqf3.apps.googleusercontent.com";
let signer: CryptoKey;
const sent: URLSearchParams[] = [];
let answer: (b: URLSearchParams) => Promise<Response>;

beforeAll(async () => {
  const pair = await generateKeyPair("RS256", { extractable: true });
  signer = pair.privateKey as CryptoKey;
  const jwk = { ...(await exportJWK(pair.publicKey)), kid: "google-test", alg: "RS256" };
  standInGoogle(createLocalJWKSet({ keys: [jwk] }), async (input, init) => {
    expect(String(input)).toBe("https://oauth2.googleapis.com/token");
    const b = new URLSearchParams(String(init?.body ?? ""));
    sent.push(b);
    return answer(b);
  });
});
afterAll(() => standInGoogle(null, null));
afterEach(() => { sent.length = 0; });

const idToken = (claims: Record<string, unknown>) => new SignJWT({ email_verified: true, ...claims }).setProtectedHeader({ alg: "RS256", kid: "google-test" })
  .setIssuer("https://accounts.google.com").setAudience(DESKTOP).setIssuedAt().setExpirationTime("5m").sign(signer);
const ctx = () => ({ waitUntil() {}, passThroughOnException() {}, props: {} }) as unknown as ExecutionContext;
const withSecret = { ...E, ENVIRONMENT: "prod", GOOGLE_DESKTOP_CLIENT_ID: DESKTOP, GOOGLE_DESKTOP_CLIENT_SECRET: "s3cret", SIGNUP: "open" };
const post = (env: any, path: string, b: Record<string, unknown>, token?: string) => api.fetch(new Request(`https://api.test${path}`, {
  method: "POST", headers: { "Quiet-Protocol": "1", "Content-Type": "application/json", ...(token ? { Authorization: `Bearer ${token}` } : {}) },
  body: JSON.stringify(b),
}), env, ctx());
const code = (over: Record<string, unknown> = {}) => ({ code: "4/0Ab", code_verifier: "v".repeat(43), redirect_uri: "http://127.0.0.1:53682", nonce: "n1", device_id: "pc", device_name: "PC", platform: "windows", ...over });

describe("Google's code, traded by the service", () => {
  it("signs in with the code: traded with the desktop client's secret, the nonce checked", async () => {
    answer = async () => Response.json({ id_token: await idToken({ sub: "g-code-1", email: "code@example.com", name: "Code", nonce: "n1" }) });
    const r = await post(withSecret, "/v1/auth/google", code());
    expect(r.status).toBe(200);
    expect(((await r.json()) as any).user.email).toBe("code@example.com");
    expect(Object.fromEntries(sent[0])).toEqual({ code: "4/0Ab", client_id: DESKTOP, client_secret: "s3cret", redirect_uri: "http://127.0.0.1:53682", grant_type: "authorization_code", code_verifier: "v".repeat(43) });
    // A token for another request's nonce is refused.
    expect((await post(withSecret, "/v1/auth/google", code({ nonce: "other" }))).status).toBe(401);
  });

  it("says what Google said when it refuses the code", async () => {
    answer = async () => Response.json({ error: "invalid_grant" }, { status: 400 });
    const r = await post(withSecret, "/v1/auth/google", code());
    expect(r.status).toBe(401);
    expect(((await r.json()) as any).error.message).toContain("invalid_grant");
  });

  it("leaves the trade to the app without the secret, and takes codes only for the loopback", async () => {
    const r = await post({ ...withSecret, GOOGLE_DESKTOP_CLIENT_SECRET: undefined }, "/v1/auth/google", code());
    expect(r.status).toBe(400);
    expect(((await r.json()) as any).error).toMatchObject({ code: "bad_request", message: "code" });
    for (const redirect_uri of ["https://evil.example/cb", "http://127.0.0.1:1/x", "http://localhost:5"])
      expect(((await (await post(withSecret, "/v1/auth/google", code({ redirect_uri }))).json()) as any).error.message).toBe("redirect_uri");
    expect(((await (await post(withSecret, "/v1/auth/google", code({ nonce: "" }))).json()) as any).error.message).toBe("code");
    // Neither a token nor a code: as before.
    expect(((await (await post(withSecret, "/v1/auth/google", { platform: "cli" })).json()) as any).error.message).toBe("id_token");
    expect(sent).toHaveLength(0);
  });

  it("adds Google as a way to sign in from a code too", async () => {
    const t = ((await (await call(null, "POST", "/v1/auth/google", { id_token: "dev:linker@example.com", device_id: "m", device_name: "Mac", platform: "macos" })).json()) as any).token;
    answer = async () => Response.json({ id_token: await idToken({ sub: "g-link-2", email: "linker2@example.com", nonce: "n1" }) });
    const r = await post({ ...withSecret, ENVIRONMENT: E.ENVIRONMENT, DEV_AUTH: E.DEV_AUTH }, "/v1/me/sign-ins", { provider: "google", ...code() }, t);
    // The dev account already has a Google sign-in (dev:): a second is refused, after the trade.
    expect(r.status).toBe(403);
    expect(sent).toHaveLength(1);
  });

  it("takes the dev sign-in as a code (tests and wrangler dev)", async () => {
    const r = await call(null, "POST", "/v1/auth/google", { code: "dev:code-dev@example.com", device_id: "d", device_name: "d", platform: "cli" });
    expect(r.status).toBe(200);
  });
});
