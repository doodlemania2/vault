# Source: Product Ideas doc, as of 2026-12-03



Copied from Derek's Product Ideas doc (https://claude.ai/artifact/4cgmbo45cD2QJCzGysNfFe). The doc is the source of truth if this copy drifts. Decisions made after it are in the product brief and win over it.



## 9. A branded Vaultwarden fork 
You run stock Vaultwarden today. The upstream repo is dani-garcia/vaultwarden , a Rust reimplementation of the Bitwarden server API. The goal is to fork it, put it under your brand, and add fixes and features.
### What Vaultwarden actually is (and isn't) 
It's only the server. Users still use the official Bitwarden apps, browser extensions, desktop app and CLI, pointed at your server URL. Your brand reaches the server, the web vault , the admin page and emails, not the phone apps or extensions.
The web vault is a separate project. It's built from Bitwarden's GPL-3.0 web client plus Vaultwarden's patches, which already carry Vaultwarden branding, in bw_web_builds . Rebranding means forking that repo too.
It's healthy and keeps moving. SSO over OpenID Connect landed in 1.35.0 after years of community pressure. Releases in 2026 have been driven by keeping up with Bitwarden's clients. For example, 1.37.2 was required for clients 2026.8.0 and later. 1.37.3 (September 2026) added the option to stop SSO from creating new accounts. 1.36.0 shipped security fixes, including an SSO login CSRF.
### Licensing and trademarks 
The server is AGPL-3.0. If you run a modified version for other people over the network, you must offer them your source. That's fine for an open-source fleet project, so just publish the fork.
Bitwarden's trademark guidelines apply. No "Bitwarden" in your product name or logos. This is why bitwarden_rs was renamed Vaultwarden, and why the Vaultwarden web vault replaced Bitwarden's logo. Pick your own name and credit Vaultwarden and Bitwarden as upstream.
New in October 2026: Bitwarden announced that store builds (App Store, Google Play, browser extension stores) and bitwarden.com downloads will ship under its commercial license instead of GPLv3. GPLv3 builds stay on GitHub. Bitwarden says self-hosting is unaffected and that community servers like Vaultwarden can choose which features they support. It also says some future components will exist only in the commercial build, so the official clients and the open server may drift apart over time. That's the biggest long-term risk for any Vaultwarden-based product.
### How to fork without drowning 
A soft fork, not a hard one. Keep your changes as a small patch set rebased on each upstream release, the way OIDCWarden did for SSO, which eventually merged upstream. Send every general fix upstream so you aren't carrying it forever.
Brand through configuration and assets where possible: name, logo, colors, email templates, the admin page and a web-vault patch. Keep code changes to a minimum.
Never touch the crypto or the client protocol. The vault is decrypted on the client with the master password. A password manager is the highest-stakes thing in your fleet, so a bug here is a breach.
Follow upstream security advisories within days. Automate it: CI that rebuilds your fork on each upstream tag and runs Playwright login, create-item and Send tests, as OIDCWarden does.
Don't fork the mobile apps or extensions in the first phase. The decision is to fork them, but as phase 2, after the server and web vault are stable (see "Forking the clients" below) .
### Features and fixes worth adding 
Multi-tenant hosting: one deployment serving many isolated organizations (families, parishes, booster clubs) with per-tenant domains, admin and backups.
SSO presets for Authentik (which you already run), Entra ID and Google, with role and group-to-organization mapping.
Operations: a Helm chart for k3s, CloudNativePG Postgres, S3 attachment storage (upstream has it as experimental), automated encrypted backups and restore tests, Prometheus metrics.
Admin quality of life: a better admin UI, user lifecycle (invite, disable, offboard), and readable event and audit logs.
Family features: a guided setup for non-technical households, emergency access that's easy to configure, and a shared family vault created by default.
Push notifications: mobile push to official apps goes through Bitwarden's push relay, registered via bitwarden.com/host. Note that dependency and keep it working.
### Where it fits commercially 
On its own it's fleet work. Bitwarden's own plans are cheap, and self-hosters run stock Vaultwarden for free. It gets interesting as a bundled feature :
A family vault included in the family-safety subscription (section 5).
A staff vault for parishes and schools in the Antiphona or school-activities plans, for shared logins to Venmo, Facebook pages and vendor portals that currently live in someone's notes app.
Scope : Decided (December 2026): all of it. Fork the server, web vault, browser extensions, desktop, CLI and mobile apps, under our brand, with frequent independent audits and a strict privacy policy as the headline. The sections below plan tha t.
### Forking the clients 
Upstream repo
What it is
License
Notes
bitwarden/clients
Web vault, browser extensions, desktop (Electron), CLI, in one TypeScript monorepo
GPL-3.0, plus a bitwarden_license folder under Bitwarden's commercial license
Build only the GPL parts. Strip anything under bitwarden_license
bitwarden/android
Native Kotlin Password Manager and Authenticator
GPL-3.0 (verify per repo)
Already ships on F-Droid, so GPL distribution on Android is proven
bitwarden/ios
Native Swift Password Manager and Authenticator
GPL-3.0 (verify per repo)
See the App Store license issue below
bitwarden/sdk-internal
Rust crypto and vault core shared by all clients
GPL-3.0 since late 2024
The most security-critical piece. Change it least
Rebranding is more than a logo. Names, icons, bundle and package IDs, the default server URL, the autofill and passkey provider names, store listings, help links and every user-facing "Bitwarden" string. Bitwarden's trademark guidelines require all of it.
The Apple problem: GPL-3.0 on the iOS App Store. Bitwarden can ship its GPL code to the App Store because it owns the copyright. A third party distributing someone else's GPL-3.0 code through the App Store runs into a long-standing conflict between Apple's terms and the GPL (the reason VLC was pulled in 2011). Get a lawyer's opinion before planning an iOS release. Options include TestFlight or enterprise distribution, EU alternative app marketplaces, or a clean-room iOS client.
Keyguard can't be used as a base. It's the best independent Bitwarden-compatible client, but its source is licensed for personal use only.
Upstream will drift. With Bitwarden's store builds moving to its commercial license and some future features commercial-only, merges will get harder over time. Plan for the fork to eventually own its own roadmap.
Release cadence: Bitwarden ships clients roughly monthly. Each upstream release means merge, rebrand, build, test, audit diff, store submission, on four codebases. Realistically that's at least one full-time engineer just to keep pace, before new features.
### Audits and the privacy policy as the product 
The pitch is "the password manager you can verify." That only works if the evidence is public and regular.
Audit program:
An annual full independent audit of server, web vault, extensions, desktop and mobile by a firm known for password-manager work (Cure53 audited Proton Pass across its mobile apps, browser extensions and API, for example). Publish the full report, not a summary.
A scoped audit or review of every release that touches crypto, auth, sync or autofill.
Continuous checks: static analysis, dependency and supply-chain scanning, fuzzing of the import and parsing code, and secret scanning in CI.
Reproducible builds and signed releases, with a published software bill of materials (SBOM), so anyone can check that the store app matches the source.
A public bug bounty and a security.txt with a disclosure policy and response-time commitments.
Later, for business customers: SOC 2 Type II.
Cost: audits are quote-based. Budget tens of thousands of dollars per full-stack audit (an estimate; get quotes). Open-source security funds such as OSTIF can sometimes underwrite audits.
Privacy policy commitments (plain language, versioned in git, every change announced):
Zero knowledge. The server never sees master passwords or vault contents, and the policy explains exactly what the server can see (email, account metadata, encrypted blobs, IP addresses at login).
No telemetry by default. No analytics or crash SDKs from third parties, no ad or marketing trackers, in any app or on the website. Crash reports opt-in only.
Data minimization and retention limits: IP logs kept for a published, short window. Deleted accounts purged on a stated schedule, backups included.
No sale, no sharing, no AI training. Never, for any purpose.
Where data lives: named hosting locations and subprocessors, with notice before changes.
Law-enforcement requests: a published process and a regular transparency report. (A warrant canary has limited legal value; a lawyer should decide whether to use one.)
Breach notification: a commitment to notify within a fixed number of hours, not just "as required by law."
### Open source by default 
The licenses already require it. The Vaultwarden server is AGPL-3.0 and the Bitwarden client code is GPL-3.0, so anything you distribute or run for others has to ship with source anyway. The real choice is how openly you develop it , and fully open is the stronger play:
Develop in public: public repos, public issue tracker, public roadmap, and audit reports published next to the code. "Open code + published audits + strict privacy policy" is a pitch neither Bitwarden (moving store builds to a commercial license) nor Keyguard (personal-use-only source) can match.
Governance from day one: a CONTRIBUTING guide, a code of conduct, a security policy, and a developer certificate of origin (DCO) on commits. Don't use a contributor license agreement (CLA) that allows relicensing. Promising the code can never go proprietary is the trust signal.
The business model can't be open core. Code derived from GPL/AGPL can't have proprietary add-ons. Money comes from hosting (managed family and organization vaults), support and onboarding , bundling into the family-safety and school plans, and grants : open-source security funds such as OSTIF for audits, and public-interest tech funds for development.
Contributors help with the hardest part, tracking monthly upstream releases. Merging upstream changes is exactly the kind of work outside contributors pick up when the project is public and well run.
Open source doesn't fix the iOS App Store question. It's still a GPL distribution issue, so the legal opinion is still needed.
### Phasing 
Server + web vault: soft fork, rebrand, multi-tenant, operations tooling, first audit. Use the official Bitwarden apps meanwhile.
Browser extensions + desktop + CLI from the clients monorepo, GPL build only.
Android: F-Droid, Google Play and direct download.
iOS: only after the legal opinion on App Store distribution.
The honest trade-off: a full-stack password manager fork is a serious, ongoing engineering and security commitment. It competes for the same hours as Antiphona and the school platform. Only commit to phases 2–4 if it's funded (paid family and organization plans, a grant, or a partner) or if you hire for it.

## Bottom line 
O f the original five, only two can make real money (the InfoPath idea added in section 6 is a third, and the strongest business-to-business case) : family safety (DNS + MDM) and the team app , and the team app only with an organization tier. The three fediverse projects are worth doing as open-source fleet and reputation work, and they share one foundation (Fedify), but they won't move the Doodle Project's $30k/month goal.
Idea
Revenue ceiling
Effort
Verdict
5. Family safety (DNS + MDM)
High: competitors charge $55–$110 a family a year
High: Apple and Google gate the hard parts
Best commercial bet. Ship DNS + a Screen Time API app first, MDM lockdown second
1. TeamSnap/BAND replacement
Medium, but only with org pricing
Medium-high
Real pain. $1/team/year alone can't fund it. Lead with Catholic schools and CYO through Antiphona
3. Federated Journalists (federatedjournalists.com)
Low (grants, newsroom dashboards)
Medium
Good reputation project. Domain secured: federatedjournalists.com
4. Relay rewrite
None
Low: days, not weeks
Quick win, and the delivery layer for #3
2. Incarnator
Low unless sold as hosted handles
Medium-high
It isn't dead. Contribute upstream rather than fork, unless you want "@you@yourparish.org" as a product
6. InfoPath / InfoPath Forms Server recreation
High: B2B, stranded enterprises and governments, priced per organization
High: rules engine, data connections, many edge cases
Strongest B2B fit with your Microsoft and SharePoint skills
7. School ticketing (vs. HomeTown, GoFan, Hudl)
Medium: per-ticket fees, with margins squeezed by rebates
Medium: you already have a ticketing module in Antiphona
Don't sell it as a standalone product. Bundle it with the team app as household-aware passes
8. Band, PTA and booster support (vs. BAND, Charms, Givebacks)
Medium: boosters already pay $500–$600 a year for tools they dislike
Medium: mostly the team app's roster, roles and messaging, reused
Strongest wedge for the team app. Trip-day operations are a gap nobody owns
1 + 7 + 8 combined: school activities platform
Highest of the school ideas: subscriptions + ticket fees + payments
High, but phased. Reuses Antiphona's ticketing and payments
Main bet. Free communication as the loss leader, trip day as the paid hook
9. Branded Vaultwarden fork
Low on its own. Better as a bundled feature (family plan, parish staff vault)
High: four upstream codebases, monthly releases, app-store review, and paid audits
Full stack: server, web vault, browser extensions, desktop, CLI and mobile, with public audits and a strict privacy policy. A real product, but staff it like one
10. TDPdf engine: KillerPDF vs ArtCraft PdfCraft
Indirect: cross-platform TDPdf, shared engine
Medium, once PdfCraft matures
Replace KillerPDF entirely with a PdfCraft-based TDPdf. Ship Mac, Linux and web first, Windows when the checklist passes
11. Resurrecting Microsoft (Office) Groove
Medium: paid relays and org admin, the Groove Server role
High: CRDT sync, group encryption, key recovery
Don't build a general Anytype rival. Build the offline, cross-organization workspace layer for the InfoPath forms and workflow product
Suggested order (updated): the combined school activities platform (1 + 7 + 8, see the next section) is the main bet alongside Antiphona, since it reuses Antiphona's ticketing and payments engine. The relay is a small side project. Family DNS is the second commercial bet. InfoPath is a strong B2B option for after the school platform launches . Verified journalist and Incarnator are community work for later .
The math on $1/team/year: $30k a month is $360k a year, which would take 360,000 paying teams. TeamSnap's own press materials claim about 2 million teams in total. That's why the team app needs a per-school, per-league or per-diocese price.
Game plan: the ideas here are now sequenced into a month-by-month plan through November 2027 in Doodle Project Game Plan . It covers work lanes, a WIP rule, revenue mix, kill criteria and a week-1 checklist.

### Two stacks, not five 
The fediverse stack (TypeScript on Fedify): the relay (#4) first, then verified journalist (#3), whose news feed rides on the same service-actor and delivery code, and possibly hosted handles (#2).
The family stack (Go + Postgres on k3s): the DNS data plane, the control plane, NanoMDM, and the apps.
The team app (#1) belongs in the Antiphona codebase as a module, with its own brand for non-parish customers.
