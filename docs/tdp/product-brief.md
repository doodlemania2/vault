# Branded Vaultwarden fork: product brief

The charter source is [charter/product-ideas-excerpt.md](charter/product-ideas-excerpt.md), copied from Derek's
Product Ideas doc. This page records the decisions made since, and wins where the two differ.

## Decisions (Derek, 2026-12-03)

| Question | Decision |
| --- | --- |
| Slug | `vault` (repo, Paperclip project, herdr session, ntfy topic, `service.name`) |
| Property | Its own property (Derek, 2026-12-03); **a fork** of dani-garcia/vaultwarden, kept current with the K3s `fork-sync` skill (remote `upstream`) |
| Domain and brand | None yet. Working name only. A marketing `-site` repo is created when there is a brand and a domain |
| Visibility | Private on Forgejo now; open-sourced (or source published, for AGPL code) when it first serves anyone. Keep CI portable to GitHub-hosted runners |

## Not decided yet

- Stack: follow the charter's recommendation; the scaffold epic records the choice as `adr/0001`.
- Sign-in (Claviger by default), data shape and hosting: per the K3s `new-property` skill unless the charter says
  otherwise.
- Everything the charter lists as an open question.
