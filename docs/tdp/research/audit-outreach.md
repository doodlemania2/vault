# Audit outreach (issue #32)

Prepared by K3s on 2026-12-04; contacting firms is Derek's to send. Figures and quotes will be added here when they
arrive (no confidential terms).

Everything is published open source on GitHub as a read-only mirror of the Forgejo repos, which meets OSTIF's
public-repository and open-source-license requirements.

## Firms to approach

1. **Cure53** (Berlin). Has audited Bitwarden's clients and browser extension, so it knows this codebase.
2. **Radically Open Security** (Amsterdam). Non-profit consultancy that often audits open-source projects at lower
   rates.

Alternates: Trail of Bits, X41 D-Sec.

## OSTIF

Arranges and part-funds audits of open-source projects. A new fork is unlikely to be fully funded at first, but OSTIF can
manage an audit we fund and help find sponsors. Apply through its project intake once the public repo exists. Not
checked against OSTIF's current intake page; confirm when applying.

## Statement to send (same text to both firms)

> We are The Doodle Project (an LLC). We operate a free, open-source password manager service: a fork of Vaultwarden
> (Rust server, Postgres) with rebranded GPL-3.0 forks of Bitwarden's web vault and browser extensions. It is hosted on
> our own infrastructure at app.tdpvault.app (staging today; production not yet live), with sign-in through our OpenID Connect provider. Source:
> <public GitHub URL>. We ask for a quote for a security assessment covering: (1) the server's API, authentication and
> SSO integration, organisation/family sharing and access control; (2) the browser extension (autofill, messaging,
> storage of key material) and web vault; (3) our deployment: TLS, headers, backups and secret handling. Our changes
> from upstream are listed in docs/tdp/patches.md. We plan to publish the report. Please include timing, effort in days
> and price, and whether you offer reduced rates for open-source projects.
