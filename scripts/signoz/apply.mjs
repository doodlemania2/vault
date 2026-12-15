#!/usr/bin/env node
// Applies the SigNoz alert rules in scripts/signoz/rules/ for one environment.
// Dry run by default (no network). --apply sends; needs SIGNOZ_URL and SIGNOZ_API_KEY in the environment.
//   node scripts/signoz/apply.mjs [--env staging|production] [--apply]
// Rules are matched by name and stamped managed_by; nothing is deleted; a missing channel stops the run.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const DIR = path.join(path.dirname(fileURLToPath(import.meta.url)), 'rules');
const OPS = { '>': '1', '<': '2', '=': '3' };
const MATCH = { at_least_once: '1', all_the_times: '2', on_average: '3', in_total: '4' };
const SEVERITIES = ['info', 'warning', 'critical'];

export function loadRules(dir = DIR) {
  return fs.readdirSync(dir).filter((f) => f.endsWith('.json')).sort().map((f) => {
    const rule = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'));
    validate(rule, f);
    return rule;
  });
}

export function validate(rule, file) {
  const fail = (m) => { throw new Error(`${file}: ${m}`); };
  if (`${rule.alert}.json` !== file) fail('file name must equal the alert name');
  if (!SEVERITIES.includes(rule.severity)) fail('bad severity');
  if (JSON.stringify(rule.channels) !== '["ntfy-vault"]') fail('channels must be exactly ["ntfy-vault"]');
  if (!(rule.condition?.op in OPS)) fail('bad op');
  if (!(rule.condition?.matchType in MATCH)) fail('bad matchType');
  if (typeof rule.condition?.target !== 'number') fail('target must be a number');
  if (!rule.condition?.aggregation) fail('aggregation required');
}

export function channelFor(environment) {
  return environment === 'production' ? 'ntfy-vault-prod' : 'ntfy-vault';
}

export function scopeFilter(environment) {
  return `service.name = 'vault' AND deployment.environment = '${environment}'`;
}

export function toPayload(rule, environment) {
  const c = rule.condition;
  const expression = c.filter ? `${scopeFilter(environment)} AND ${c.filter}` : scopeFilter(environment);
  return {
    schemaVersion: 'v2alpha1',
    alert: `${rule.alert}${environment === 'production' ? '' : `-${environment}`}`,
    alertType: 'TRACES_BASED_ALERT',
    ruleType: 'threshold_rule',
    disabled: false,
    condition: {
      selectedQueryName: 'A',
      compositeQuery: {
        queryType: 'builder',
        panelType: 'graph',
        queries: [{ type: 'builder_query', spec: { name: 'A', signal: 'traces', disabled: false, stepInterval: 60, aggregations: [{ expression: c.aggregation }], filter: { expression } } }],
      },
      thresholds: { kind: 'basic', spec: [{ name: rule.severity, target: c.target, targetUnit: c.targetUnit, recoveryTarget: null, matchType: MATCH[c.matchType], op: OPS[c.op], channels: [channelFor(environment)] }] },
    },
    evaluation: { kind: 'rolling', spec: { evalWindow: rule.evalWindow, frequency: rule.frequency } },
    notificationSettings: { groupBy: [], renotify: { enabled: false } },
    labels: { severity: rule.severity, managed_by: 'vault/scripts/signoz/apply.mjs', source: 'vault', environment },
    annotations: { description: rule.description, ...rule.annotations },
  };
}

async function call(env, method, p, body) {
  const res = await fetch(new URL(p, env.SIGNOZ_URL), { method, headers: { 'content-type': 'application/json', 'SIGNOZ-API-KEY': env.SIGNOZ_API_KEY }, body: body === undefined ? undefined : JSON.stringify(body) });
  if (!res.ok) throw new Error(`${method} ${p} failed with HTTP ${res.status}`);
  try { return await res.json(); } catch { throw new Error(`${method} ${p} returned a body that is not JSON`); }
}

export async function main(argv, env, log = console.log) {
  const i = argv.indexOf('--env');
  const environment = i >= 0 ? argv[i + 1] : 'staging';
  if (!['staging', 'production'].includes(environment)) { log('--env must be staging or production'); return 1; }
  const rules = loadRules();
  const payloads = rules.map((r) => toPayload(r, environment));
  log(`${rules.length} rules valid for ${environment}. Mode: ${argv.includes('--apply') ? 'apply' : 'dry run'}.`);
  if (!argv.includes('--apply')) { for (const p of payloads) log(JSON.stringify(p, null, 2)); return 0; }
  if (!env.SIGNOZ_URL || !env.SIGNOZ_API_KEY) { log('SIGNOZ_URL and SIGNOZ_API_KEY are required with --apply.'); return 1; }
  const channels = new Set(((await call(env, 'GET', '/api/v1/channels'))?.data ?? []).map((c) => c.name));
  const wanted = channelFor(environment);
  if (!channels.has(wanted)) throw new Error(`SigNoz channel "${wanted}" does not exist; ask K3s. Visible: ${[...channels].join(', ') || '(none)'}`);
  const existing = (await call(env, 'GET', '/api/v1/rules'))?.data?.rules ?? [];
  for (const p of payloads) {
    const m = existing.find((r) => (r.alert ?? r.name) === p.alert);
    await (m ? call(env, 'PUT', `/api/v1/rules/${m.id}`, p) : call(env, 'POST', '/api/v1/rules', p));
    log(`${m ? 'updated' : 'created'} ${p.alert}`);
  }
  return 0;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2), process.env).then((c) => process.exit(c), (e) => { console.error(e.message); process.exit(1); });
}
