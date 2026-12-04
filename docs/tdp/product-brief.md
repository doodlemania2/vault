# Vault: product brief

The hosted password vault in the family safety plan. A fork of Vaultwarden (the server) and its web vault, plus a
browser extension of our own.

The charter source is [charter/product-ideas-excerpt.md](charter/product-ideas-excerpt.md), copied from Derek's
Product Ideas doc. This page records the decisions made since, and wins where the two differ. The build order is
the open `epic` issues on Forgejo; the overview is issue #89.

## Decisions (Derek, 2026-12-04)

| Question | Decision |
| --- | --- |
| What it is | A **hosted service that is part of family safety** (`doodlemania2/familysafe`): a family plan includes a hosted password vault |
| What it is not | Not a home for the fleet's own secrets. OpenBao stays as it is, and no existing Vaultwarden instance moves onto the fork |
| Server | A soft fork of dani-garcia/vaultwarden, kept current with the K3s `fork-sync` skill (remote `upstream`). The web vault is a fork of dani-garcia/bw_web_builds, in its own repo |
| Browser extensions | **Our own implementation, not a fork**, compatible with the API the server speaks, in its own repo. Reason: Bitwarden's store-built extensions are now under its commercial license |
| Tenants | Families. Sign-up, checkout and billing are shared with family safety and live there; the vault holds no payment data |
| Hosting | Follows family safety's hosting (its ADR 0002, `doodlemania2/familysafe#5`); recorded here as `adr/0003` |

These replace the charter where they differ. In particular the charter's parish, school and booster-club tenants,
its SSO presets for Entra ID, Google and Authentik, customer-owned domains, and its plan to fork Bitwarden's
clients are not part of the plan now.

## Decisions (Derek, 2026-12-03)

| Question | Decision |
| --- | --- |
| Slug | `vault` (repo, Paperclip project, herdr session, ntfy topic, `service.name`) |
| Property | Its own property, a fork |
| Domain and brand | None of its own. The vault takes its name, look and hostname from the family safety brand once that exists; a working name until then |
| Visibility | Private on Forgejo now; source published when it first serves anyone (the server is AGPL-3.0). Keep CI portable to GitHub-hosted runners |

## Rules that follow

- Never change the server's crypto or the client protocol.
- Nothing is taken from a Bitwarden store build or from its `bitwarden_license` code. What may be reused from
  Bitwarden's GPL-3.0 source is a decision for Derek with a lawyer (issue #75); no extension code before it.
- No "Bitwarden" in our name, logo or product strings. Credit Vaultwarden and Bitwarden as upstream.
- Upstream security releases are adopted within days.

## Not decided yet

Each has an issue; the overview (#89) lists them as open questions.

- Stack and fork method: upstream's stack; the scaffold epic records the method as `adr/0001` (#2), including
  whether security releases are adopted without Derek picking each change.
- How families are hosted: one shared server with each family an Organization (recommended), or a server per
  family (`adr/0002`, #16).
- What the extension may reuse from Bitwarden's GPL source, and whether families may be pointed at Bitwarden's
  official apps until our own clients exist (#75). The second decides whether launch waits for the extension.
- Sign-in: with the family safety account (recommended) or separate vault accounts (#45); whether children get a
  vault.
- Bundle terms: in every family plan, an add-on or a higher tier; what happens to a vault when a plan lapses
  (#34).
- The vault's name within the family safety brand (#36).
- Phone and desktop clients: after the extension; order and shape in #82.
