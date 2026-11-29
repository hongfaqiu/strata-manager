import { afterEach, describe, expect, it, vi } from 'vitest';
import type { ChatDelta, ServiceProfile } from '../src';

function makeSessionStore() {
  const store = new Map<string, string>();
  return {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => { store.set(k, v); },
    removeItem: (k: string) => { store.delete(k); },
  };
}

describe('server transport helpers', () => {
  afterEach(() => {
    vi.resetModules();
    vi.unstubAllGlobals();
  });

  it('detects server mode from bootstrap and routes RPC', async () => {
    const fetchMock = vi.fn(async () =>
      new Response(JSON.stringify({ ok: true, result: { running: true } }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      }),
    );
    vi.stubGlobal('fetch', fetchMock);
    const sessionStorage = makeSessionStore();
    vi.stubGlobal('sessionStorage', sessionStorage);
    vi.stubGlobal('window', {
      __STRATA_MANAGER_SERVER__: { apiBase: '/api/v1', version: '0.2.6' },
      location: { search: '', href: 'http://127.0.0.1:8787/', pathname: '/', hash: '' },
      history: { replaceState() {} },
      sessionStorage,
    });
    const bridge = await import('../src/bridge');
    expect(bridge.isServerMode()).toBe(true);
    expect(bridge.isTauri()).toBe(false);
    expect(bridge.isDesktop()).toBe(true);
    bridge.setServerToken('test-token-1234567890');
    const status = await bridge.serviceStatus('p1');
    expect(status).toEqual({ running: true });
    expect(fetchMock).toHaveBeenCalledOnce();
    const call = fetchMock.mock.calls[0] as unknown as [string, RequestInit];
    expect(call[0]).toBe('/api/v1/rpc');
    expect(call[1].headers).toMatchObject({
      Authorization: 'Bearer test-token-1234567890',
    });
  });

  it('requires a token before RPC', async () => {
    const sessionStorage = makeSessionStore();
    vi.stubGlobal('sessionStorage', sessionStorage);
    vi.stubGlobal('window', {
      __STRATA_MANAGER_SERVER__: { apiBase: '/api/v1', version: '0.2.6' },
      location: { search: '', href: 'http://127.0.0.1:8787/', pathname: '/', hash: '' },
      history: { replaceState() {} },
      sessionStorage,
    });
    const bridge = await import('../src/bridge');
    await expect(bridge.environmentInfo()).rejects.toMatchObject({ code: 'AUTH_REQUIRED' });
  });

  it('routes streamChat through non-streaming strata_request in server mode and preserves full ChatDelta metadata', async () => {
    const toolCall = {
      id: 'call_1',
      type: 'function',
      function: { name: 'get_weather', arguments: '{"city":"Beijing"}' },
    };
    const completion = {
      id: 'chatcmpl-server-1',
      request_id: 'req-server-1',
      choices: [
        {
          index: 0,
          message: {
            role: 'assistant',
            reasoning_content: '先想一下',
            content: '最终回答',
            tool_calls: [toolCall],
          },
          finish_reason: 'tool_calls',
        },
      ],
      usage: { prompt_tokens: 12, completion_tokens: 8, total_tokens: 20 },
      timings: { prompt_per_second: 512.5, predicted_per_second: 48.2 },
    };
    const fetchMock = vi.fn(async () =>
      new Response(JSON.stringify({ ok: true, result: completion }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      }),
    );
    vi.stubGlobal('fetch', fetchMock);
    const sessionStorage = makeSessionStore();
    vi.stubGlobal('sessionStorage', sessionStorage);
    vi.stubGlobal('window', {
      __STRATA_MANAGER_SERVER__: { apiBase: '/api/v1', version: '0.2.54' },
      location: { search: '', href: 'http://127.0.0.1:8787/', pathname: '/', hash: '' },
      history: { replaceState() {} },
      sessionStorage,
    });
    const bridge = await import('../src/bridge');
    expect(bridge.isServerMode()).toBe(true);
    expect(bridge.isTauri()).toBe(false);
    expect(bridge.isDesktop()).toBe(true);
    bridge.setServerToken('test-token-1234567890');

    const profile: ServiceProfile = {
      id: 'p1',
      name: 'server-local',
      baseUrl: 'http://127.0.0.1:8080',
      installDir: '',
      configPath: '',
      pythonPath: '',
      managed: true,
    };
    const deltas: ChatDelta[] = [];
    await bridge.streamChat(
      profile,
      { model: 'strata-test', messages: [{ role: 'user', content: '你好' }], stream: true },
      delta => deltas.push(delta),
    );

    expect(fetchMock).toHaveBeenCalledOnce();
    const [url, init] = fetchMock.mock.calls[0] as unknown as [string, RequestInit];
    expect(url).toBe('/api/v1/rpc');
    const rpcPayload = JSON.parse(String(init.body));
    expect(rpcPayload).toMatchObject({
      method: 'strata_request',
      params: {
        path: '/v1/chat/completions',
        method: 'POST',
        body: {
          model: 'strata-test',
          stream: false,
        },
      },
    });

    expect(deltas).toEqual([
      { responseId: 'chatcmpl-server-1', serviceRequestId: 'req-server-1' },
      { reasoning: '先想一下' },
      { content: '最终回答' },
      {
        tool: {
          id: 'call_1',
          name: 'get_weather',
          status: 'writing',
          content: '{"city":"Beijing"}',
          at: 4,
          raw: toolCall,
        },
      },
      { usage: { prompt_tokens: 12, completion_tokens: 8, total_tokens: 20 } },
      { timings: { prompt_per_second: 512.5, predicted_per_second: 48.2 } },
      { finishReason: 'tool_calls' },
      { done: true },
    ]);
  });
});
