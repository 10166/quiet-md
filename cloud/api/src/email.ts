// Signing in with a code sent by email (docs/design/cloud-sync.md §4.6). `start` sends a six-digit
// code through Cloudflare Email Service (the EMAIL binding) and answers the same for every address,
// whether or not it has an account, so the API never says who has one. The code is kept only as an
// HMAC under the EMAIL_CODE_SECRET secret, works once, for ten minutes and five tries; asking for
// another replaces it. Sending is limited per address and per network (limiter.ts), so the API
// can't be used to fill someone's inbox. `check` takes a code back: each try is counted before the
// comparison, and the row is deleted by the one that matches, so a code can't be used twice even
// by two requests at once.

import { EMAIL_CODE_EXPIRED, EMAIL_CODE_WRONG, type EmailSent } from "../../shared/api";
import type { Env } from "./env";
import { fail, now } from "./http";
import { ipHash, take } from "./limiter";

export const CODE_TTL = 10 * 60_000;
export const MAX_TRIES = 5;
/** Before another code may be sent to the same address. */
export const RESEND_AFTER = 60_000;
/** Codes sent to one address, and from one network, in an hour. */
export const PER_EMAIL_PER_HOUR = 5;
export const PER_IP_PER_HOUR = 10;
const HOUR = 3_600_000;

/** `email` as kept and compared: trimmed and lowercase; `bad_request` unless it looks like an address. */
export function normalize(email: unknown): string {
  const e = typeof email === "string" ? email.trim().toLowerCase() : "";
  if (e.length > 254 || !/^[^@\s"<>,;:()\[\]\\]{1,64}@[a-z0-9](?:[a-z0-9-]*[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]*[a-z0-9])?)+$/.test(e)) fail("bad_request", "that doesn't look like an email address");
  return e;
}

/** The HMAC key; dev (`npm run dev`, the tests) has a fixed one, elsewhere without the secret this sign-in is off. */
function secret(env: Env): string {
  const s = env.EMAIL_CODE_SECRET ?? (env.ENVIRONMENT === "dev" ? "quiet-dev-email-code" : "");
  if (s.length < 16 || !env.EMAIL || !env.EMAIL_FROM) fail("unavailable", "signing in with email isn't set up");
  return s;
}

async function hmac(key: string, email: string, code: string): Promise<string> {
  const k = await crypto.subtle.importKey("raw", new TextEncoder().encode(key), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const d = new Uint8Array(await crypto.subtle.sign("HMAC", k, new TextEncoder().encode(`quiet-email-code\n${email}\n${code}`)));
  return [...d].map((b) => b.toString(16).padStart(2, "0")).join("");
}

/** Six digits, every one equally likely. */
function newCode(): string {
  const a = new Uint32Array(1);
  do crypto.getRandomValues(a); while (a[0] >= 4_294_000_000);
  return String(a[0] % 1_000_000).padStart(6, "0");
}

/** `POST /v1/auth/email/start`: a new code to `email` (normalized), whoever it belongs to. */
export async function start(env: Env, email: string, ip: string | null): Promise<EmailSent> {
  const key = secret(env);
  const t = now();
  const last = await env.DB.prepare("SELECT created_at FROM email_codes WHERE email = ?").bind(email).first<{ created_at: number }>();
  if (last && t - last.created_at < RESEND_AFTER) {
    const wait = Math.ceil((RESEND_AFTER - (t - last.created_at)) / 1000);
    fail("rate_limited", "a code was sent just now; wait a moment before asking for another", { retry_after: wait });
  }
  if (ip && !(await take(env, `email-ip:${await ipHash(ip)}`, PER_IP_PER_HOUR, HOUR))) fail("rate_limited", "too many codes from this network; try again later", { retry_after: 600 });
  if (!(await take(env, `email:${await ipHash(email)}`, PER_EMAIL_PER_HOUR, HOUR))) fail("rate_limited", "too many codes for this address; try again later", { retry_after: 600 });
  const code = newCode();
  await env.DB.prepare("INSERT INTO email_codes (email, code_hash, tries, created_at, expires_at) VALUES (?, ?, 0, ?, ?) ON CONFLICT (email) DO UPDATE SET code_hash = excluded.code_hash, tries = 0, created_at = excluded.created_at, expires_at = excluded.expires_at")
    .bind(email, await hmac(key, email, code), t, t + CODE_TTL).run();
  try {
    await env.EMAIL!.send({ to: email, from: { email: env.EMAIL_FROM!, name: "Quiet" }, subject: subject(code), text: text(code), html: html(code) });
  } catch (e) {
    console.error("email: sending failed", (e as { code?: string }).code ?? "", String(e));
    await env.DB.prepare("DELETE FROM email_codes WHERE email = ? AND created_at = ?").bind(email, t).run();
    fail("unavailable", "the email couldn't be sent; try again in a moment");
  }
  return { sent: true, resend_after: RESEND_AFTER / 1000, expires_in: CODE_TTL / 1000 };
}

/**
 * The code sent to `email` (normalized), taken back: used up if right. Fails `unauthorized` with
 * EMAIL_CODE_WRONG (tries are left) or EMAIL_CODE_EXPIRED (none waiting, expired, or the last try spent).
 */
export async function check(env: Env, email: string, code: unknown): Promise<void> {
  const key = secret(env);
  // Full-width digits (a Chinese input method), spaces and dashes pasted along are the same code.
  const c = typeof code === "string" ? code.normalize("NFKC").replace(/[\s-]+/g, "") : "";
  const t = now();
  // The try is spent first, so tries in parallel can't go past MAX_TRIES.
  const row = await env.DB.prepare("UPDATE email_codes SET tries = tries + 1 WHERE email = ? AND tries < ? AND expires_at > ? RETURNING code_hash, tries").bind(email, MAX_TRIES, t).first<{ code_hash: string; tries: number }>();
  if (!row) {
    await env.DB.prepare("DELETE FROM email_codes WHERE email = ? AND (expires_at <= ? OR tries >= ?)").bind(email, t, MAX_TRIES).run();
    fail("unauthorized", EMAIL_CODE_EXPIRED);
  }
  const given = /^\d{6}$/.test(c) ? await hmac(key, email, c) : "";
  const enc = new TextEncoder();
  const right = given.length === row!.code_hash.length && crypto.subtle.timingSafeEqual(enc.encode(given), enc.encode(row!.code_hash));
  if (right) {
    // Only the request that deletes it signs in: the same code twice at once gets one session.
    const used = await env.DB.prepare("DELETE FROM email_codes WHERE email = ? AND code_hash = ? RETURNING email").bind(email, row!.code_hash).first();
    if (used) return;
    fail("unauthorized", EMAIL_CODE_EXPIRED);
  }
  if (row!.tries >= MAX_TRIES) {
    await env.DB.prepare("DELETE FROM email_codes WHERE email = ? AND code_hash = ?").bind(email, row!.code_hash).run();
    fail("unauthorized", EMAIL_CODE_EXPIRED);
  }
  fail("unauthorized", EMAIL_CODE_WRONG);
}

// ---- The email: Chinese, then English; the code in the subject too, for a phone's notification ----

const subject = (code: string) => `${code} 是你的 Quiet 验证码 · Your Quiet code`;

const text = (code: string) => `你的 Quiet 登录验证码：

    ${code}

10 分钟内有效，只能用一次。如果不是你本人在登录，忽略这封邮件即可。

Your Quiet sign-in code:

    ${code}

It works once, for 10 minutes. If you didn't try to sign in, you can ignore this email.

Quiet · https://quiet.md
`;

const html = (code: string) => `<!DOCTYPE html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta name="color-scheme" content="light dark"></head>
<body style="margin:0;padding:0;background:#ffffff">
<div style="max-width:480px;margin:0 auto;padding:40px 24px;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI','PingFang SC','Microsoft YaHei',sans-serif;color:#1f2329;font-size:15px;line-height:1.6">
<p style="margin:0 0 4px">你的 Quiet 登录验证码</p>
<p style="margin:0 0 20px;color:#646a73">Your Quiet sign-in code</p>
<p style="margin:0 0 24px;font-size:32px;line-height:1.2;font-weight:600;letter-spacing:6px;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace">${code}</p>
<p style="margin:0 0 4px">10 分钟内有效，只能用一次。如果不是你本人在登录，忽略这封邮件即可。</p>
<p style="margin:0 0 32px;color:#646a73">It works once, for 10 minutes. If you didn't try to sign in, you can ignore this email.</p>
<p style="margin:0;font-size:13px;color:#8f959e"><a href="https://quiet.md" style="color:#8f959e">Quiet</a></p>
</div></body></html>`;
