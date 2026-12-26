#!/usr/bin/env node
// Checks on a real server that SSO_ONLY refuses password, passkey and personal API key sign-in, renewing a password session
// and registering with a password (docs/tdp/adr/0003-sso-only.md). It has no provider, so it does not test an SSO session.
// Starts the given binary twice on a throwaway SQLite folder: SSO_ONLY off (every door must open), then on.
// Usage: cargo build --features sqlite && node scripts/tdp/sso-only-check.mjs <path/to/vaultwarden>
// The keys it registers are fake: the server stores them but never uses them.
import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const bin = resolve(process.argv[2] ?? "target/debug/vaultwarden");
const dir = mkdtempSync(join(tmpdir(), "sso-only-"));
const email = "sso-only@test.invalid";
const hash = "fake-hash";
const enc = "2.AAAAAAAAAAAAAAAAAAAAAA==|AAAAAAAAAAAAAAAAAAAAAA==|AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
const port = await new Promise((ok) => {
  const s = createServer().listen(0, "127.0.0.1", () => {
    const { port } = s.address();
    s.close(() => ok(port));
  });
});
const url = `http://localhost:${port}`;
let failed = 0;
let child;
let log = "";
// The server's output can reach us just after its answer
async function logged(text) {
  for (let i = 0; i < 20 && !log.includes(text); i++) await new Promise((r) => setTimeout(r, 50));
  return log.includes(text);
}

const check = (name, good, detail) => {
  if (!good) failed++;
  console.log(`${good ? "ok  " : "FAIL"} ${name}${detail ? `: ${detail}` : ""}`);
};

async function start(ssoOnly, extra = {}) {
  child = spawn(bin, {
    cwd: dir,
    stdio: ["ignore", "pipe", "inherit"],
    env: {
      PATH: process.env.PATH,
      // set by scripts/tdp/quality/coverage.sh
      ...(process.env.LLVM_PROFILE_FILE && { LLVM_PROFILE_FILE: process.env.LLVM_PROFILE_FILE }),
      ROCKET_ADDRESS: "127.0.0.1",
      ROCKET_PORT: String(port),
      DOMAIN: url,
      DATA_FOLDER: dir,
      DATABASE_URL: `sqlite://${join(dir, "db.sqlite3")}`,
      WEB_VAULT_ENABLED: "false",
      LOGIN_RATELIMIT_MAX_BURST: "100",
      SSO_ENABLED: "true",
      SSO_ONLY: String(ssoOnly),
      SSO_AUTHORITY: "http://127.0.0.1:9/none",
      SSO_CLIENT_ID: "test",
      SSO_CLIENT_SECRET: "test",
      ...extra,
    },
  });
  log = "";
  child.stdout.on("data", (d) => (log = (log + d).slice(-20000)));
  for (let i = 0; i < 100; i++) {
    if (child.exitCode !== null) throw new Error(`server exited with ${child.exitCode}`);
    if (await fetch(`${url}/alive`).then((r) => r.ok, () => false)) return;
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error("server did not start");
}

const stop = () =>
  new Promise((ok) => {
    if (!child || child.exitCode !== null) return ok();
    child.once("exit", ok);
    child.kill("SIGTERM");
  });

async function call(path, body, bearer) {
  const form = body instanceof URLSearchParams;
  const res = await fetch(url + path, {
    method: body ? "POST" : "GET",
    headers: {
      accept: "application/json",
      "device-type": "8",
      "bitwarden-client-version": "2026.11.0",
      ...(body && !form ? { "content-type": "application/json" } : {}),
      ...(bearer ? { authorization: `Bearer ${bearer}` } : {}),
    },
    body: form ? body : body && JSON.stringify(body),
  });
  const text = await res.text();
  let json;
  try {
    json = JSON.parse(text);
  } catch {
    json = undefined;
  }
  return { status: res.status, text, json };
}

async function adminSession(token) {
  const login = await fetch(`${url}/admin`, { method: "POST", body: new URLSearchParams({ token }), redirect: "manual" });
  const cookie = (login.headers.get("set-cookie") ?? "").split(";")[0];
  return (path, body) =>
    fetch(`${url}/admin${path}`, { method: "POST", headers: { cookie, "content-type": "application/json" }, body: JSON.stringify(body) });
}

const device = { device_identifier: randomUUID(), device_name: "check", device_type: "8" };
const token = (fields) => call("/identity/connect/token", new URLSearchParams(fields));
const password = () =>
  token({ grant_type: "password", username: email, password: hash, scope: "api offline_access", client_id: "cli", ...device });
const passkey = () => token({ grant_type: "webauthn", token: "x", device_response: "{}", scope: "api offline_access", client_id: "web", ...device });
const refresh = (refresh_token) => token({ grant_type: "refresh_token", refresh_token, client_id: "cli" });
const apiKey = (id, client_secret, scope = "api") =>
  token({ grant_type: "client_credentials", client_id: `user.${id}`, client_secret, scope, ...device });
const orgKey = (id, client_secret) =>
  token({ grant_type: "client_credentials", client_id: `organization.${id}`, client_secret, scope: "api.organization" });
async function register(email) {
  const emailVerificationToken = must(
    await call("/identity/accounts/register/send-verification-email", { email, name: "Test" }),
    "verification token",
  );
  return call("/identity/accounts/register/finish", {
    email,
    emailVerificationToken,
    masterPasswordHash: hash,
    masterPasswordHint: null,
    userSymmetricKey: enc,
    userAsymmetricKeys: { publicKey: "pub", encryptedPrivateKey: enc },
    kdf: 0,
    kdfIterations: 600000,
  });
}
const opened = (r) => r.status === 200 && !!r.json?.access_token;
const refused = (r) => r.status === 400 && r.text.includes("SSO sign-in is required") && !r.json?.access_token;
const must = (r, what) => {
  if (r.status !== 200) throw new Error(`${what}: ${r.status} ${r.text.slice(0, 300)}`);
  return r.json;
};

try {
  await start(false);
  must(await register(email), "register");
  const clientSetting = async () => (await call("/api/config")).json?.settings?.tdpSsoOnly;
  check("clients are told SSO_ONLY is off", (await clientSetting()) === false);
  const session = must(await password(), "password sign-in");
  const { id } = must(await call("/api/accounts/profile", undefined, session.access_token), "profile");
  const key = must(await call("/api/accounts/api-key", { masterPasswordHash: hash }, session.access_token), "API key").apiKey;
  const org = must(
    await call(
      "/api/organizations",
      { name: "Org", billingEmail: email, collectionName: enc, key: enc, keys: { publicKey: "pub", encryptedPrivateKey: enc }, planType: 0 },
      session.access_token,
    ),
    "organization",
  );
  // The new owner membership is only in a session made after it
  const owner = must(await password(), "password sign-in").access_token;
  const keyOfOrg = must(await call(`/api/organizations/${org.id}/api-key`, { masterPasswordHash: hash }, owner), "organization key").apiKey;

  console.log("SSO_ONLY=false: every door opens, so the refusals below mean something");
  const before = await password();
  check("password", opened(before));
  check("renewing a password session", opened(await refresh(before.json?.refresh_token)));
  check("personal API key", opened(await apiKey(id, key)));
  check("organization API key", opened(await orgKey(org.id, keyOfOrg)));
  await stop();

  await start(true);
  console.log("SSO_ONLY=true");
  check("clients are told SSO_ONLY is on", (await clientSetting()) === true);
  const show = (r) => `${r.status} ${r.json?.access_token ? "GOT A TOKEN" : (r.json?.message ?? r.json?.error ?? "")}`;
  for (const [name, r] of [
    ["password refused", await password()],
    ["passkey refused", await passkey()],
    ["personal API key refused", await apiKey(id, key)],
    ["personal API key with another scope refused", await apiKey(id, key, "api offline_access")],
  ])
    check(name, refused(r), show(r));
  const renewed = await refresh(before.json?.refresh_token);
  check("renewing a password session refused", renewed.status === 400 && renewed.json?.error === "invalid_grant" && (await logged("SSO is now required")), show(renewed));
  check("organization API key still works", opened(await orgKey(org.id, keyOfOrg)));
  const old = await call("/api/accounts/profile", undefined, before.json?.access_token);
  check("known limit: a token issued before the switch works until it ends", old.status === 200, String(old.status));
  await stop();

  console.log("SSO_AUTH_ONLY_NOT_SESSION=true: sessions would renew without the provider");
  const both = { SSO_AUTH_ONLY_NOT_SESSION: "true", ADMIN_TOKEN: "check-admin-token" };
  const reason = "`SSO_AUTH_ONLY_NOT_SESSION` must be false";
  await start(false, both);
  check("server starts with it while SSO_ONLY is off", true);
  await stop();
  const started = await start(true, both).then(() => true, () => false);
  check("server refuses to start with both on", !started && (await logged(reason)));
  await stop();

  // A saved admin config that turns it off lets the server start; deleting or changing that config must not turn it on
  const saved = join(dir, "config.json");
  writeFileSync(saved, JSON.stringify({ sso_auth_only_not_session: false }));
  await start(true, both);
  let admin = await adminSession(both.ADMIN_TOKEN);
  const same = await admin("/config", { sso_auth_only_not_session: false });
  check("admin page can save safe settings", same.status === 200, String(same.status));
  const save = await admin("/config", { sso_auth_only_not_session: true });
  check("admin page refuses to save both on", save.status === 400 && (await save.text()).includes(reason), String(save.status));
  const del = await admin("/config/delete", {});
  check("admin page refuses to delete the settings that keep it off", del.status === 400 && existsSync(saved), String(del.status));
  await stop();

  await start(true, { ADMIN_TOKEN: both.ADMIN_TOKEN });
  admin = await adminSession(both.ADMIN_TOKEN);
  const gone = await admin("/config/delete", {});
  check("admin page can delete saved settings when that is safe", gone.status === 200 && !existsSync(saved), String(gone.status));
  check("password still refused after that", refused(await password()));

  console.log("Someone invited, with sign-up closed: a password would keep them out of the provider's sign-in for good");
  await stop();
  const invited = "invited@test.invalid";
  const closed = { ADMIN_TOKEN: both.ADMIN_TOKEN, SIGNUPS_ALLOWED: "false" };
  await start(true, closed);
  admin = await adminSession(both.ADMIN_TOKEN);
  const invite = await admin("/invite", { email: invited });
  check("admin can invite", invite.status === 200, String(invite.status));
  const closedDoor = await register(invited);
  check("registering with a password refused", refused(closedDoor), show(closedDoor));
  await stop();
  await start(false, closed);
  const openDoor = await register(invited);
  check("the invitation was not used up: it still works with SSO_ONLY off", openDoor.status === 200, show(openDoor));
} catch (e) {
  failed++;
  console.log(`FAIL ${e.message}\n${log.slice(-1500)}`);
} finally {
  await stop();
  rmSync(dir, { recursive: true, force: true });
}
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
