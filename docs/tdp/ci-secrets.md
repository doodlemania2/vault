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

Caveat: this stops accidental exposure of the write token to pull-request jobs. It is not a hard boundary. A same-repo
pull request can edit the workflow itself and reference the secret directly. The real protection is that only trusted
writers can open pull requests that receive secrets, and that K3s scopes the write token to what the push step needs.

The image job uses a per-job `DOCKER_CONFIG` directory under `$RUNNER_TEMP` and ends with an `always()` step that runs
`docker logout` and deletes that directory, so the token is not left in the runner's docker config.
