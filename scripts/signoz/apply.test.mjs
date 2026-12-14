import test from 'node:test';
import assert from 'node:assert/strict';
import { loadRules, toPayload, validate, main, channelFor } from './apply.mjs';

test('every rule file validates and scopes to service vault', () => {
  const rules = loadRules();
  assert.equal(rules.length, 3);
  for (const r of rules) {
    const p = toPayload(r, 'staging');
    const f = p.condition.compositeQuery.queries[0].spec.filter.expression;
    assert.match(f, /service\.name = 'vault' AND deployment\.environment = 'staging'/);
    assert.deepEqual(p.condition.thresholds.spec[0].channels, ['ntfy-vault']);
    assert.equal(p.labels.managed_by, 'vault/scripts/signoz/apply.mjs');
  }
});

test('production keeps the plain alert name, staging gets a suffix', () => {
  const [r] = loadRules();
  assert.equal(toPayload(r, 'production').alert, r.alert);
  assert.equal(toPayload(r, 'staging').alert, `${r.alert}-staging`);
});

test('a rule on another channel is rejected', () => {
  const [r] = loadRules();
  assert.throws(() => validate({ ...r, channels: ['ntfy-other'] }, `${r.alert}.json`), /channels/);
});

test('dry run sends nothing and --apply without keys fails', async () => {
  const out = [];
  assert.equal(await main([], {}, (m) => out.push(m)), 0);
  assert.equal(await main(['--apply'], {}, (m) => out.push(m)), 1);
});

test('production rules go to ntfy-vault-prod, staging to ntfy-vault', () => {
  assert.equal(channelFor('production'), 'ntfy-vault-prod');
  assert.equal(channelFor('staging'), 'ntfy-vault');
  for (const r of loadRules()) {
    assert.deepEqual(toPayload(r, 'production').condition.thresholds.spec[0].channels, ['ntfy-vault-prod']);
  }
});
