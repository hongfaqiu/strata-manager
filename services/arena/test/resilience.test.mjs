import test from 'node:test';
import assert from 'node:assert/strict';
import worker, { recompute } from '../src/index.js';
import { createD1 } from './d1-shim.mjs';
import { APP_KEY, Install, officialEvidenceFor, officialSubmission } from './fixtures.mjs';

const envOf = (db = createD1()) => ({
  DB: db,
  ARENA_APP_KEYS: APP_KEY,
  IP_SALT: 'salt',
  SEED_TOKEN: 'seed-secret',
  POW_SECRET: 'pow-secret',
  POW_BITS: '8',
  ADMIN_TOKEN: 'admin-secret',
});
const call = (env, req) => worker.fetch(req, env, { waitUntil() {} });
const get = (env, path) => call(env, new Request('https://arena.test' + path));

test('transient D1 aggregate read error succeeds on retry without returning 500', async () => {
  const env = envOf();
  await recompute(env, Date.now());
  const realPrepare = env.DB.prepare.bind(env.DB);
  let failures = 1;
  const flakyEnv = {
    ...env,
    DB: {
      batch: stmts => env.DB.batch(stmts),
      prepare(sql) {
        const stmt = realPrepare(sql);
        if (sql.includes('FROM aggregates')) {
          return {
            bind(...args) {
              const bound = stmt.bind(...args);
              return {
                ...bound,
                async first() {
                  if (failures-- > 0) throw new Error('transient D1 error');
                  return bound.first();
                },
              };
            },
          };
        }
        return stmt;
      },
    },
  };
  const res = await get(flakyEnv, '/v1/official');
  assert.equal(res.status, 200);
  const body = await res.json();
  assert.ok(Array.isArray(body.groups));
});

test('persistent D1 aggregate read error returns stale isolate cache when warm, and 503 db_unavailable when cold', async () => {
  const coldEnv = envOf();
  const coldReal = coldEnv.DB.prepare.bind(coldEnv.DB);
  const brokenCold = {
    ...coldEnv,
    DB: {
      batch: stmts => coldEnv.DB.batch(stmts),
      prepare(sql) {
        const stmt = coldReal(sql);
        if (sql.includes('FROM aggregates')) {
          return {
            bind: () => ({
              async first() { throw new Error('D1 down'); },
            }),
          };
        }
        return stmt;
      },
    },
  };
  const coldRes = await worker.fetch(new Request('https://arena.example/v1/official'), brokenCold, {});
  assert.equal(coldRes.status, 503);
  assert.deepEqual(await coldRes.json(), { error: 'db_unavailable', message: 'db_unavailable' });

  // Warm the isolate cache on a DB object, then force all subsequent aggregate reads to throw past TTL.
  const warmEnv = envOf();
  await recompute(warmEnv, Date.now());
  const warmReal = warmEnv.DB.prepare.bind(warmEnv.DB);
  let failReads = false;
  const db = {
    batch: stmts => warmEnv.DB.batch(stmts),
    prepare(sql) {
      const stmt = warmReal(sql);
      if (sql.includes('FROM aggregates')) {
        return {
          bind(...args) {
            const bound = stmt.bind(...args);
            return {
              ...bound,
              async first() {
                if (failReads) throw new Error('D1 unavailable');
                return bound.first();
              },
            };
          },
        };
      }
      return stmt;
    },
  };
  const sharedEnv = { ...warmEnv, DB: db };
  const first = await get(sharedEnv, '/v1/official');
  assert.equal(first.status, 200);
  const firstBody = await first.json();

  failReads = true;
  const realNow = Date.now;
  Date.now = () => realNow() + 60_000;
  try {
    const stale = await get(sharedEnv, '/v1/official');
    assert.equal(stale.status, 200);
    const staleBody = await stale.json();
    assert.equal(staleBody.computedAt, firstBody.computedAt);
  } finally {
    Date.now = realNow;
  }
});

test('recompute invalidates isolate cache and uses upsert so fresh submissions show immediately', async () => {
  const env = envOf();
  const before = await (await get(env, '/v1/official')).json();
  assert.equal(before.runs, 0);
  const inst = await Install.create();
  assert.equal((await inst.register(call, env, { ip: '198.51.100.1' })).status, 201);
  const payload = officialSubmission({ model: { family: 'qwen', quant: 'IQ3_S' } });
  const { installId: _ignored, ...rest } = payload;
  const attach = await inst.evidence(officialEvidenceFor(rest));
  const res = await call(env, await inst.request('POST', '/v1/submit', { ...rest, ...attach }, { ip: '198.51.100.1' }));
  assert.equal(res.status, 201);
  const after = await (await get(env, '/v1/official?group=qwen:IQ3_S')).json();
  assert.equal(after.runs, 1);
});
