import { generateKeyPairSync, sign } from "node:crypto";
import { expect, it } from "vitest";
import { checkRelease, OWNER_KEY } from "./release";

const { publicKey, privateKey } = generateKeyPairSync("ed25519");
const key = Buffer.from(publicKey.export({ format: "jwk" }).x as string, "base64url").toString("base64");
const signed = (body: string) => sign(null, Buffer.from(body), privateKey).toString("base64");

const OFFER = { version: "2.1.0", files: [{ url: "Workstation-2.1.0-setup.exe", sha512: "abc" }] };
const BODY = JSON.stringify({ version: "2.1.0", files: { "Workstation-2.1.0-setup.exe": "abc", "other.dmg": "def" } });

it("accepts what the owner signed", () => {
  expect(() => checkRelease(BODY, `${signed(BODY)}\n`, OFFER, key)).not.toThrow();
});

it("refuses anything else", () => {
  const refuses = (body: string, signature: string, offer = OFFER, by = key) =>
    expect(() => checkRelease(body, signature, offer, by));
  refuses(BODY.replace("abc", "evil"), signed(BODY)).toThrow("isn't the owner's");
  refuses(BODY, signed(BODY), OFFER, OWNER_KEY).toThrow("isn't the owner's");
  refuses(BODY, "").toThrow("isn't the owner's");
  refuses(BODY, signed(BODY), { ...OFFER, version: "2.2.0" }).toThrow("another version");
  for (const files of [
    [],
    [{ url: "Workstation-2.1.0-setup.exe", sha512: "evil" }],
    [{ url: "Workstation-2.1.0-setup.exe", sha512: "" }],
    [...OFFER.files, { url: "extra.exe", sha512: "abc" }],
  ])
    refuses(BODY, signed(BODY), { ...OFFER, files }).toThrow("isn't the one that was signed");
});
