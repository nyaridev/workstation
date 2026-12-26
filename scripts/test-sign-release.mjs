// Tests sign-release.mjs with a made-up key. That the app takes what it signs is tested in crates/workstation-core.
// Usage: node --test scripts/test-sign-release.mjs

import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, randomBytes, scryptSync, verify } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { publicText, readKey, signRelease } from "./sign-release.mjs";

const { privateKey, publicKey } = generateKeyPairSync("ed25519");
const { d, x } = privateKey.export({ format: "jwk" });
const keys = Buffer.concat([randomBytes(8), Buffer.from(d, "base64url"), Buffer.from(x, "base64url"), randomBytes(32)]);

// A key file as minisign writes it, with limits that keep scrypt quick; without a password it isn't encrypted.
function keyFile(password) {
  const [salt, limits] = [randomBytes(32), Buffer.alloc(16)];
  limits.writeBigUInt64LE(32768n, 0);
  limits.writeBigUInt64LE(1048576n, 8);
  const mask = password === undefined ? Buffer.alloc(104) : scryptSync(password, salt, 104, { N: 1024, r: 8, p: 1 });
  const body = Buffer.from(keys.map((byte, i) => byte ^ mask[i]));
  const head = Buffer.from(password === undefined ? "Ed\0\0B2" : "EdScB2", "latin1");
  return `untrusted comment: a test key\n${Buffer.concat([head, salt, limits, body]).toString("base64")}\n`;
}

test("reads a key, plain or encrypted, as minisign or Tauri writes it", () => {
  const tauri = Buffer.from(keyFile("secret")).toString("base64");
  for (const key of [readKey(keyFile()), readKey(keyFile("")), readKey(tauri, "secret")])
    assert.equal(publicText(key), Buffer.from(x, "base64url").toString("hex"));
  assert.throws(() => readKey(tauri, "wrong"), /password is wrong/);
  assert.throws(() => readKey("nonsense"), /isn't a minisign key/);
});

test("signs the installers' hashes, and nothing else in the folder", (t) => {
  const folder = mkdtempSync(join(tmpdir(), "workstation-sign-"));
  t.after(() => rmSync(folder, { recursive: true }));
  writeFileSync(join(folder, "Workstation-2.1.0-setup.exe"), "an installer");
  writeFileSync(join(folder, "notes.txt"), "not an installer");
  const { body, signature } = signRelease(folder, "2.1.0", privateKey);
  assert.ok(verify(null, Buffer.from(body), publicKey, Buffer.from(signature.trim(), "base64")));
  const sha512 = createHash("sha512").update("an installer").digest("hex");
  assert.deepEqual(JSON.parse(body), { version: "2.1.0", files: { "Workstation-2.1.0-setup.exe": sha512 } });
});
