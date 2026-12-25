// Release: checks that an update is one the owner made. Each GitHub release holds `release.json` (its version and each
// installer's SHA-512) and `release.json.sig`, the owner's Ed25519 signature of it (`scripts/sign-release.mjs`). GitHub
// alone isn't trusted: without the key nobody can pass off a changed installer, or an old one under a new number.

import { createPublicKey, verify } from "node:crypto";
import { isObject } from "./files";

// ── Constants ─────────────────────────────
/** The owner's public key. The private half is the release workflow's secret and a file the owner keeps. */
export const OWNER_KEY = "XPV6VsQ7wPb49h7stsrISBed/IlHf2WTl7zgWX25vpg=";

// ── Types ─────────────────────────────────
/** What an update says about itself (electron-updater's `UpdateInfo`, as far as it's checked). */
export interface Offer {
  version: string;
  files: { url: string; sha512: string }[];
}

// ── Public API ────────────────────────────
/** Throws unless `body` (the text of `release.json`) is signed by `key` and names this offer's version and files. */
export function checkRelease(body: string, signature: string, offer: Offer, key = OWNER_KEY): void {
  const x = Buffer.from(key, "base64").toString("base64url");
  const publicKey = createPublicKey({ key: { kty: "OKP", crv: "Ed25519", x }, format: "jwk" });
  if (!verify(null, Buffer.from(body), publicKey, Buffer.from(signature.trim(), "base64")))
    throw new Error("its signature isn't the owner's");
  const release: unknown = JSON.parse(body);
  if (!isObject(release) || release.version !== offer.version || !isObject(release.files))
    throw new Error("its signature is for another version");
  const signed = release.files;
  if (offer.files.length === 0 || !offer.files.every(({ url, sha512 }) => sha512 && signed[url] === sha512))
    throw new Error("an installer isn't the one that was signed");
}
