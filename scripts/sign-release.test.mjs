import { createHash, generateKeyPairSync, randomBytes, scryptSync } from "node:crypto";
import { expect, it } from "vitest";
import { checkRelease } from "../electron/core/release";
import { tempFolder } from "../electron/core/testing";
import { publicText, readKey, signRelease } from "./sign-release.mjs";

const { privateKey } = generateKeyPairSync("ed25519");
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

it("reads a key, plain or encrypted, as minisign or Tauri writes it", () => {
  const tauri = Buffer.from(keyFile("secret")).toString("base64");
  for (const key of [readKey(keyFile()), readKey(keyFile("")), readKey(tauri, "secret")])
    expect(publicText(key)).toBe(publicText(privateKey));
  expect(() => readKey(tauri, "wrong")).toThrow("password is wrong");
  expect(() => readKey("nonsense")).toThrow("isn't a minisign key");
});

it("signs what the app then accepts", () => {
  const temp = tempFolder();
  temp.file("Workstation-2.1.0-setup.exe", "an installer");
  temp.file("latest.yml", "not an installer");
  const { body, signature } = signRelease(temp.path, "2.1.0", privateKey);
  const sha512 = createHash("sha512").update("an installer").digest("base64");
  const offer = { version: "2.1.0", files: [{ url: "Workstation-2.1.0-setup.exe", sha512 }] };
  expect(() => checkRelease(body, signature, offer, publicText(privateKey))).not.toThrow();
  expect(Object.keys(JSON.parse(body).files)).toEqual(["Workstation-2.1.0-setup.exe"]);
});
