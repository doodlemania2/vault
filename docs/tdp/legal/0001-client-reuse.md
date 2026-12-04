# Decision: we fork Bitwarden's GPL client code

- Date: 2026-12-04. Decided by Derek (issue #75). Recorded by the vault session, from K3s's reading of the repo's own
  `LICENSE.txt`. **This is not legal advice**; the lawyer review (#66) may refine it.

## Decision

Fork `bitwarden/clients` for the **web vault and the browser extension**. No clean-room rewrite: the code is published
under GPL-3.0.

## Rules that follow

1. Everything in `bitwarden/clients` is **GPL-3.0 unless a file header says otherwise**.
2. **Exclude `/bitwarden_license/`** (Bitwarden License v1.0, commercial) and anything that imports from it. A CI check
   fails the build if any file carries the Bitwarden License header.
3. **Nothing from a store build or a bitwarden.com download**: no unpacking, no decompiling, no copied assets.
4. **No trademark rights.** Rename and re-icon everything: product name, logos, store listings and every "Bitwarden"
   string in the UI. Keep only the attribution notices the GPL requires.
5. Our web vault and extension are **GPL-3.0**, and their source is public (read-only GitHub mirror, #32).
6. The server stays AGPL-3.0 as upstream.
7. **Launch waits for the extension store approvals** (Chrome, Firefox, Edge, Safari) (#73).

## iOS

Apple's App Store terms add restrictions that conflict with GPL-3.0. Bitwarden can ship its GPL app because it owns the
copyright; a fork cannot rely on that. A GPL library linked into an app makes the app GPL, so "library plus consumer app"
does not help.

- **At launch: no native iOS app.** iOS users get the web app (an installable PWA).
- **Later:** a new native iOS AutoFill provider written from scratch under our own license, talking to the server API.
  The API is a protocol, not Bitwarden code. (#82)

## Open for the lawyer (#66)

Any specific App Store arrangement; the trademark clearance of our final name (#36, #40).
