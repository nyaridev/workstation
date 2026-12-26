// Sign a release: writes release.json (the version and each installer's SHA-512) and release.json.sig, the owner's
// signature the app checks before it trusts an update (crates/workstation-core/src/release.rs). The release workflow runs it.
// The key comes from SIGNING_KEY, the text of the minisign key file Tauri made for the first versions, and
// SIGNING_KEY_PASSWORD, empty for a key without one.
// Usage: node scripts/sign-release.mjs <folder with the installers>

import { createHash, createPrivateKey, createPublicKey, scryptSync, sign } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

// ── Constants ─────────────────────────────
/** What a release holds: the installers' names, as the release workflow gives them. */
const INSTALLER = /\.(exe|dmg|zip|AppImage|deb)$/;
/** An Ed25519 key in PKCS #8 is these bytes, then its 32-byte seed. */
const PKCS8 = Buffer.from("302e020100300506032b657004220420", "hex");

// ── Private helpers ───────────────────────
// libsodium's rule for turning a minisign key's two limits into scrypt's settings, with r always 8.
function scryptSettings(ops, mem) {
  const limit = Math.max(32768, ops);
  const small = limit < mem / 32;
  const most = small ? limit / 32 : mem / 1024;
  let log = 1;
  while (log < 63 && 2 ** log <= most / 2) log++;
  const N = 2 ** log;
  return { N, r: 8, p: small ? 1 : Math.floor(Math.min(limit / 4 / N, 0x3fffffff) / 8), maxmem: 256 * 1024 * 1024 };
}

// ── Public API ────────────────────────────
/** The private key in a minisign key file's text, which Tauri wraps in base64 once more. */
export function readKey(text, password = "") {
  const file = text.includes("untrusted comment") ? text : Buffer.from(text, "base64").toString("utf8");
  const bytes = Buffer.from(file.split("\n")[1] ?? "", "base64");
  if (bytes.length !== 158 || bytes.toString("latin1", 0, 2) !== "Ed") throw new Error("this isn't a minisign key");
  // Two bytes each for the signature, the encryption and the checksum; then the salt, its two limits and the keys.
  const keys = Buffer.from(bytes.subarray(54));
  if (bytes.toString("latin1", 2, 4) === "Sc") {
    const settings = scryptSettings(Number(bytes.readBigUInt64LE(38)), Number(bytes.readBigUInt64LE(46)));
    const mask = scryptSync(password, bytes.subarray(6, 38), keys.length, settings);
    for (let i = 0; i < keys.length; i++) keys[i] ^= mask[i];
  }
  const [seed, stored] = [keys.subarray(8, 40), keys.subarray(40, 72)];
  const key = createPrivateKey({ key: Buffer.concat([PKCS8, seed]), format: "der", type: "pkcs8" });
  if (publicText(key) !== stored.toString("hex")) throw new Error("the key's password is wrong");
  return key;
}

/** The public half of `key`, as crates/workstation-core/src/release.rs writes it. */
export function publicText(key) {
  return Buffer.from(createPublicKey(key).export({ format: "jwk" }).x, "base64url").toString("hex");
}

/** The text of release.json for the installers in `folder`, and its signature. */
export function signRelease(folder, version, key) {
  const names = readdirSync(folder).filter((name) => INSTALLER.test(name));
  if (names.length === 0) throw new Error(`no installers in ${folder}`);
  const hash = (name) =>
    createHash("sha512")
      .update(readFileSync(join(folder, name)))
      .digest("hex");
  const files = Object.fromEntries(names.sort().map((name) => [name, hash(name)]));
  const body = `${JSON.stringify({ version, files }, null, 2)}\n`;
  return { body, signature: `${sign(null, Buffer.from(body), key).toString("base64")}\n`, names };
}

// ── Run ───────────────────────────────────
if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [folder] = process.argv.slice(2);
  const { SIGNING_KEY, SIGNING_KEY_PASSWORD } = process.env;
  if (!folder || !SIGNING_KEY) throw new Error("Usage: SIGNING_KEY=… node scripts/sign-release.mjs <folder>");
  const repo = join(import.meta.dirname, "..");
  const key = readKey(SIGNING_KEY, SIGNING_KEY_PASSWORD);
  const source = readFileSync(join(repo, "crates/workstation-core/src/release.rs"), "utf8");
  const [, trusted] = /None => "([0-9a-f]{64})"/.exec(source);
  // Every copy of the app would refuse a release signed by another key.
  if (publicText(key) !== trusted)
    throw new Error("this key isn't the one the app trusts (crates/workstation-core/src/release.rs)");
  const [, version] = /^version = "([^"]+)"/m.exec(readFileSync(join(repo, "Cargo.toml"), "utf8"));
  const { body, signature, names } = signRelease(folder, version, key);
  writeFileSync(join(folder, "release.json"), body);
  writeFileSync(join(folder, "release.json.sig"), signature);
  console.log(`Signed ${version}: ${names.join(", ")}`);
}
