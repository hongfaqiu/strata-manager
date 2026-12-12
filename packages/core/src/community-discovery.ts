/**
 * Automatic community discovery from the Hugging Face API, with a 24 h store cache and an offline
 * fallback to the built-in entries. Failures never throw to the page: the result says what happened.
 */
import { huggingFaceApi, loadStore, saveStore } from './bridge';
import { communityFromTree, isKnownRepo, isRepoId, isRevision } from './community-catalog';
import type { CommunityModel, HfModelInfo, HfTreeEntry } from './community-catalog';

export const COMMUNITY_CACHE_KEY = 'communityDiscoveryV3';
export const COMMUNITY_CACHE_TTL_MS = 24 * 60 * 60 * 1000;
export interface CommunitySearchSpec { term: string; gguf: boolean; limit: number }
/** Searches that cover all Strata-compatible community layouts (Qwen4 GGUF/.strata, Ornith-1.5, Qwen3.6, GSQ-RCO, and Qwen3.8-Flash-Next). */
export const COMMUNITY_SEARCH_SPECS: readonly CommunitySearchSpec[] = [
  { term: 'Qwen4-35B-A3B', gguf: true, limit: 25 },
  { term: 'Qwen4-35B-A3B-Strata', gguf: false, limit: 10 },
  { term: 'Ornith-1.5-35B-A3B', gguf: true, limit: 8 },
  { term: 'Qwen3.6-35B-A3B', gguf: true, limit: 8 },
  { term: 'GSQ-RCO', gguf: true, limit: 10 },
  { term: 'Qwen3.8-Flash-Next', gguf: true, limit: 8 },
];
export const COMMUNITY_SEARCHES = COMMUNITY_SEARCH_SPECS.map(spec => spec.term);
const MAX_CANDIDATES = 64;
const TREE_CONCURRENCY = 8;

export interface CommunityCache { fetchedAt: number; entries: CommunityModel[] }
export type DiscoveryState = 'fresh' | 'cached' | 'stale' | 'offline';
export interface DiscoveryResult { entries: CommunityModel[]; fetchedAt?: number; state: DiscoveryState; error?: string }
export interface DiscoveryDeps {
  get: (path: string) => Promise<string>;
  load: () => Promise<CommunityCache | null>;
  save: (cache: CommunityCache) => Promise<void>;
  now: () => number;
}
const defaults: DiscoveryDeps = {
  get: huggingFaceApi,
  load: () => loadStore<CommunityCache | null>(COMMUNITY_CACHE_KEY, null),
  save: cache => saveStore(COMMUNITY_CACHE_KEY, cache),
  now: () => Date.now(),
};

const validCache = (value: unknown): value is CommunityCache => !!value && typeof value === 'object'
  && typeof (value as CommunityCache).fetchedAt === 'number' && Array.isArray((value as CommunityCache).entries);

/** Search → candidates (not official / built-in) → pinned revision → tree → runnable entries. */
export async function fetchCommunityModels(get: DiscoveryDeps['get']): Promise<CommunityModel[]> {
  const seen = new Map<string, HfModelInfo>();
  let searched = 0;
  for (const spec of COMMUNITY_SEARCH_SPECS) {
    try {
      const filter = spec.gguf ? '&filter=gguf' : '';
      const list = JSON.parse(await get(`/api/models?search=${encodeURIComponent(spec.term)}${filter}&sort=downloads&direction=-1&limit=40`)) as HfModelInfo[];
      searched++;
      const top = (Array.isArray(list) ? list : [])
        .filter(item => item && typeof item.id === 'string' && isRepoId(item.id) && !isKnownRepo(item.id))
        .sort((a, b) => (b.downloads ?? 0) - (a.downloads ?? 0))
        .slice(0, spec.limit);
      for (const item of top) {
        if (!seen.has(item.id)) seen.set(item.id, item);
      }
    } catch { /* one failing search does not drop the other */ }
  }
  if (!searched) throw new Error('Hugging Face search unavailable');
  const candidates = [...seen.values()].sort((a, b) => (b.downloads ?? 0) - (a.downloads ?? 0)).slice(0, MAX_CANDIDATES);
  const out: CommunityModel[] = [];
  let cursor = 0;
  const worker = async () => {
    while (cursor < candidates.length) {
      const candidate = candidates[cursor++]!;
      try {
        const info = JSON.parse(await get(`/api/models/${candidate.id}`)) as HfModelInfo;
        if (!info?.sha || !isRevision(info.sha) || info.id !== candidate.id) continue;
        const tree = JSON.parse(await get(`/api/models/${candidate.id}/tree/${info.sha}?recursive=true`)) as HfTreeEntry[];
        if (Array.isArray(tree)) out.push(...communityFromTree({ ...candidate, ...info }, tree));
      } catch { /* skip broken/inaccessible repo */ }
    }
  };
  await Promise.all(Array.from({ length: Math.min(TREE_CONCURRENCY, candidates.length) }, () => worker()));
  return out;
}

/** Cached for 24 h; `force` refreshes. Offline: the last cache (stale) or nothing (built-ins still show). */
export async function discoverCommunityModels(options: { force?: boolean } = {}, deps: Partial<DiscoveryDeps> = {}): Promise<DiscoveryResult> {
  const d = { ...defaults, ...deps };
  let cache: CommunityCache | null = null;
  try { const loaded = await d.load(); cache = validCache(loaded) ? loaded : null; } catch { cache = null; }
  const now = d.now();
  if (cache && !options.force && now - cache.fetchedAt < COMMUNITY_CACHE_TTL_MS) return { entries: cache.entries, fetchedAt: cache.fetchedAt, state: 'cached' };
  try {
    const entries = await fetchCommunityModels(d.get);
    const next = { fetchedAt: now, entries };
    try { await d.save(next); } catch { /* the list still shows */ }
    return { entries, fetchedAt: now, state: 'fresh' };
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    return cache ? { entries: cache.entries, fetchedAt: cache.fetchedAt, state: 'stale', error: message } : { entries: [], state: 'offline', error: message };
  }
}
