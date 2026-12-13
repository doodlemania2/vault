# CI registry credentials (audit M6)

Pull-request jobs must not receive the fleet registry write token (`fleet-builder`, `write:package`).

| Event | Secret used by `.forgejo/workflows/image.yml` | Purpose |
| --- | --- | --- |
| `pull_request` | `FLEET_REGISTRY_READ_USERNAME`, `FLEET_REGISTRY_READ_TOKEN` (read-only, `read:package`) | Pull our web vault image for the build context |
| `push` to main, `workflow_dispatch` | `FLEET_REGISTRY_USERNAME`, `FLEET_REGISTRY_TOKEN` (write) | Build with our web vault, then push the image |

The expressions in the workflow are empty for the other event type, so a missing read secret never falls back to the
write token. Without the read secret a pull-request build skips the login and builds with upstream's web vault.

TODO for K3s: create the two read-only secrets as repo secrets on `doodlemania2/vault`, and scope the write token down
to what the push step needs. Every other workflow here (`ci`, `quality`, `release-signals`, `signoz-rules`) either has
no registry login or runs only on `push` to main or manual dispatch; `ci` and `quality` use no secrets.
