# TDPVault browser extension: store listing copy (draft, paste from here)

Status: DRAFT. The extension is not yet upload-ready; see "Blockers". No claims of audit, launch, download counts or price.

## Common fields

- Name: TDPVault
- Short description (under 132 chars, Chrome): Save and fill your passwords from your own TDPVault server.
- Category: Productivity (Chrome, Edge); Privacy & Security (Firefox)
- Publisher: The Doodle Project, LLC
- Privacy policy URL: https://tdpvault.app/privacy/
- Support / homepage URL: https://tdpvault.app/
- Support email: the contact address on https://tdpvault.app/privacy/
- Server URL users enter: https://app.tdpvault.app (production, routed when production goes up; staging is https://pw-staging.thedoodleproject.com)
- Source code: https://github.com/doodlemania2/vault-clients (read-only mirror, GPL-3.0)

## Long description

TDPVault is a password manager that works with a TDPVault server.

Save logins as you sign in, fill them on your next visit, and generate strong passwords. Your vault is encrypted on your device before it syncs, so the server only stores encrypted data.

Sign in with your email and master password, or with single sign-on if your server offers it.

TDPVault is a project of The Doodle Project. It is based on the open source Bitwarden clients and the Vaultwarden server (GPL-3.0 and AGPL-3.0); see the About page in the extension for credits.

## Permission justifications (Chrome review form)

- Host permissions (all sites): detect login forms and fill saved credentials on sites you choose.
- storage / unlimitedStorage: keep the encrypted vault cache and settings on the device.
- clipboardWrite: copy a password or code, cleared after a delay.
- contextMenus: right-click fill and generate.
- notifications / alarms: lock timer and save prompts.
- webRequest (auth): fill HTTP basic-auth prompts.
- Single purpose: manage and fill saved credentials.

## Screenshots

Chrome and Edge: 1280x800 or 640x400, up to 5. Firefox: 3 or more. None captured yet.

## Blockers

1. Default server URLs in `libs/` still point at upstream hosts; switch to our server (see `apps/browser/TDP.md`).
2. Phishing blocklist downloads from assets.bitwarden.com; host it or disable it.
3. Firefox gecko id is upstream's; generate our own before AMO.
4. Popup logos (`src/popup/images/logo-*`) and store art/screenshots not replaced; toolbar icons are done.
5. Premium/billing UI still visible; decide whether to hide it.
6. Safari needs the Apple Developer account, a Mac wrapper build and bundle ids; not started.
7. No extension CI build yet; zips cannot be produced on m4 (CI only).
