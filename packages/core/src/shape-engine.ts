import type { TaskStatus } from './types';
import { runtimeBilingualText } from './runtime-download';

/** One selectable `strata-q4-lite` package variant offered by the signed feed for this platform. */
export interface ShapeEngineVariant {
  assetName: string;
  version: string;
  platform: string;
  backend: string;
  variant: string;
  size: number;
  installedBytes?: number;
  archs?: string[];
  nvidiaMinDriver?: string;
  recommended: boolean;
  compatible?: boolean | null;
}

/** Discovery and installation status of `strata-q4-lite` on this computer. */
export interface ShapeEngineStatus {
  shape: string;
  componentId: string;
  platform: string;
  installedVersion?: string | null;
  installedBackend?: string | null;
  installedExe?: string | null;
  available: boolean;
  variants: ShapeEngineVariant[];
  unavailableReason?: string | null;
  task?: TaskStatus | null;
}

export type ShapeEnginePhase = 'idle' | 'running' | 'installed' | 'failed' | 'cancelled' | 'unavailable';

export function shapeEnginePhase(status: ShapeEngineStatus | undefined): ShapeEnginePhase {
  if (!status) return 'idle';
  if (status.task?.state === 'running') return 'running';
  if (status.installedVersion) return 'installed';
  if (!status.available || status.variants.length === 0) return 'unavailable';
  // Packages exist but none is safe to install here (another Intel chip, or a runtime too old).
  // Show the upstream guidance instead of a button that would only fail.
  if (!status.variants.some(item => item.compatible === true)) return 'unavailable';
  if (status.task?.state === 'failed') return 'failed';
  if (status.task?.state === 'cancelled') return 'cancelled';
  return 'idle';
}

/** Percent from a backend progress message such as `下载进度：12.3 MB / 24.0 MB（51%）`. */
export function shapeEngineProgress(message: string | undefined): number | undefined {
  const match = message?.match(/[（(](\d{1,3})%[）)]/);
  return match ? Math.min(100, Number(match[1])) : undefined;
}

/** Pick the default selectable variant (recommended first, then compatible, then first listed). */
export function defaultShapeEngineVariant(status: ShapeEngineStatus | undefined): ShapeEngineVariant | undefined {
  if (!status?.variants.length) return undefined;
  return (
    status.variants.find(item => item.recommended && item.compatible === true)
    ?? status.variants.find(item => item.compatible === true)
    // A host with no known GPU (`compatible` all `null`) still gets a pick; a host whose GPU is
    // known but unmatched (`false`) gets none, so the panel shows upstream guidance.
    ?? (status.variants.some(item => item.compatible === false) ? undefined : status.variants[0])
  );
}

/** Format bytes into compact human-readable size (GB / MB). */
export function formatShapeEngineBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '—';
  if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(2)} GB`;
  if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(1)} MB`;
  return `${Math.max(1, Math.round(bytes / 1e3))} KB`;
}

/** Readable label for a backend/variant choice in the selector. */
export function formatShapeEngineVariantLabel(variant: ShapeEngineVariant, zh: boolean): string {
  const backendMap: Record<string, string> = {
    metal: 'Apple Metal',
    cuda: 'NVIDIA CUDA',
    hip: 'AMD HIP',
    sycl: 'Intel SYCL',
  };
  const variantMap: Record<string, { zh: string; en: string }> = {
    cuda13: { zh: 'CUDA 13', en: 'CUDA 13' },
    cuda12: { zh: 'CUDA 12', en: 'CUDA 12' },
    rx9070: { zh: 'RX 9000 / R9700', en: 'RX 9000 / R9700' },
    rdna3: { zh: 'RX 7000 / Strix Halo', en: 'RX 7000 / Strix Halo' },
    rx7900: { zh: 'RX 7000', en: 'RX 7000' },
    halo: { zh: 'Strix Halo', en: 'Strix Halo' },
    rx6000: { zh: 'RX 6000', en: 'RX 6000' },
    rdna2: { zh: 'RX 6000 (RDNA2)', en: 'RX 6000 (RDNA2)' },
    port: { zh: 'Portable', en: 'Portable' },
  };
  const base = backendMap[variant.backend] ?? variant.backend.toUpperCase();
  const detail = variant.variant ? (variantMap[variant.variant]?.[zh ? 'zh' : 'en'] ?? variant.variant) : '';
  const head = detail ? `${base} · ${detail}` : base;
  const size = formatShapeEngineBytes(variant.size);
  const rec = variant.recommended ? (zh ? '（推荐）' : ' (Recommended)') : '';
  return `${head} · v${variant.version} · ${size}${rec}`;
}

const CJK = /[\u3400-\u9fff\uff00-\uffef\u3000-\u303f]/;

/**
 * Localizes backend task / status messages for the shape engine UI.
 * Guarantees zero CJK characters in English (`zh === false`).
 */
export function shapeEngineLocalizedMessage(message: string | null | undefined, zh: boolean, fallbackEn: string): string {
  if (!message?.trim()) return zh ? '' : fallbackEn;
  const picked = runtimeBilingualText(message.trim(), zh);
  if (zh || !CJK.test(picked)) return picked;

  // Translate common Chinese-only download progress strings from `installation/download.rs`.
  const dlMatch = picked.match(/下载进度[：:]\s*([^\n]+)/);
  if (dlMatch) {
    const clean = dlMatch[1]!.replace(/（/g, ' (').replace(/）/g, ')').replace(/，/g, ', ').replace(/[\u3400-\u9fff\u3000-\u303f]+/g, '').replace(/\s+/g, ' ').trim();
    return clean ? `Downloading: ${clean}` : 'Downloading…';
  }
  if (picked.includes('SHA256 校验通过')) return 'SHA-256 verified, extracting…';
  if (picked.includes('SHA256 不符')) return 'Downloaded archive SHA-256 mismatch; partial file removed.';
  if (picked.includes('已复用经过 SHA256 校验的下载缓存')) return 'Reusing verified download cache…';
  if (picked.includes('相同官方包正在下载')) return 'Waiting for an in-progress download of the same package…';
  if (picked.includes('任务已取消')) return 'Installation cancelled; partial download kept for resume.';
  if (picked.includes('磁盘写入失败')) return 'Failed to write downloaded archive to disk.';
  if (picked.includes('网络连续')) return 'Network timed out without response.';
  if (picked.includes('没有下载') || picked.includes('没能下载')) return 'Failed to download the strata-q4-lite package from available sources.';

  return fallbackEn;
}
