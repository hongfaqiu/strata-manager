import { describe, expect, it } from 'vitest';
import { localizeTotalPowerNote, modelTelemetry, normalizeMetrics } from '../src/metrics';

describe('CPU power and total system power metrics', () => {
  it('normalizes cpu_power, total_power and total_power_note from hardware', () => {
    const metric = normalizeMetrics({
      live: { state: 'generating', tok_s: 42 },
      hardware: {
        gpu_power: 245.5,
        cpu_power: 68.2,
        total_power: 313.7,
        total_power_note: '整机功率 = GPU + CPU（Linux RAPL）',
      },
    });
    expect(metric.gpuPower).toBe(245.5);
    expect(metric.cpuPower).toBe(68.2);
    expect(metric.totalPower).toBe(313.7);
    expect(metric.totalPowerNote).toBe('整机功率 = GPU + CPU（Linux RAPL）');
    expect(modelTelemetry(metric, false)).toMatchObject({
      gpuPower: 245.5,
      cpuPower: 68.2,
      totalPower: 313.7,
      totalPowerNote: '整机功率 = GPU + CPU（Linux RAPL）',
    });
  });

  it('keeps missing, negative or non-finite power values as null without inventing totalPower', () => {
    const unavailable = normalizeMetrics({
      hardware: {
        gpu_power: 190,
        cpu_power: null,
        total_power: null,
        total_power_note: '此平台无免权限 CPU 功耗接口',
      },
    });
    expect(unavailable.gpuPower).toBe(190);
    expect(unavailable.cpuPower).toBeNull();
    expect(unavailable.totalPower).toBeNull();
    expect(unavailable.totalPowerNote).toBe('此平台无免权限 CPU 功耗接口');

    const malformed = normalizeMetrics({
      hardware: {
        cpu_power: -5,
        total_power: Number.NaN,
        total_power_note: '   ',
      },
    });
    expect(malformed.cpuPower).toBeNull();
    expect(malformed.totalPower).toBeNull();
    expect(malformed.totalPowerNote).toBeNull();

    const zero = normalizeMetrics({
      hardware: { gpu_power: 0, cpu_power: 0, total_power: 0 },
    });
    expect(zero.cpuPower).toBe(0);
    expect(zero.totalPower).toBe(0);
  });

  it('localizes standard manager total power notes for English while keeping custom notes verbatim', () => {
    expect(localizeTotalPowerNote('此平台无免权限 CPU 功耗接口', true)).toBe('此平台无免权限 CPU 功耗接口');
    expect(localizeTotalPowerNote('此平台无免权限 CPU 功耗接口', false)).toBe('No unprivileged CPU power API on this platform');
    expect(localizeTotalPowerNote('CPU 功耗不可读（Linux 需放行 RAPL 计数器）', false)).toBe(
      'CPU power unreadable (Linux requires readable RAPL counters)',
    );
    expect(localizeTotalPowerNote('缺少 GPU 功耗，且此平台无免权限 CPU 功耗接口', false)).toBe(
      'GPU power missing; No unprivileged CPU power API on this platform',
    );
    expect(localizeTotalPowerNote('custom engine note', false)).toBe('custom engine note');
    expect(localizeTotalPowerNote('  ', false)).toBeNull();
    expect(localizeTotalPowerNote(null, true)).toBeNull();
  });
});
