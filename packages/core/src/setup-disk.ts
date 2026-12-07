import type {
  SetupDiskPreflight,
  SetupDiskReasonCode,
  SetupDiskReasonDetail,
} from './types';

const GB = 1e9;

function formatGb(bytes: number): string {
  return (bytes / GB).toFixed(2);
}

function formatDetail(detail: SetupDiskReasonDetail, zh: boolean): string {
  switch (detail.kind) {
    case 'insufficientVolume': {
      const available = formatGb(detail.availableBytes);
      const required = formatGb(detail.requiredBytes);
      return zh
        ? `${detail.volume} 可用 ${available} GB，预计还需 ${required} GB。`
        : `${detail.volume} has ${available} GB free, ${required} GB more needed.`;
    }
    case 'unreadableVolume': {
      const target = detail.directory || detail.volume || '';
      const volumeTarget = detail.volume || detail.directory || '';
      const errnoZh = detail.errno != null ? `，错误码 ${detail.errno}` : '';
      const errnoEn = detail.errno != null ? `, errno ${detail.errno}` : '';
      switch (detail.cause) {
        case 'permissionDenied':
          return zh
            ? (target ? `无法读取目标磁盘容量（${target}，权限不足${errnoZh}）。` : `无法读取目标磁盘容量（权限不足${errnoZh}）。`)
            : (target ? `Could not read free space on ${target} (permission denied${errnoEn}).` : `Could not read free space on the target volume (permission denied${errnoEn}).`);
        case 'readOnly':
          return zh
            ? (volumeTarget ? `目标磁盘（${volumeTarget}）为只读；无法写入准备文件。` : '目标磁盘为只读；无法写入准备文件。')
            : (volumeTarget ? `Target volume ${volumeTarget} is read-only; cannot write preparation files.` : 'Target volume is read-only; cannot write preparation files.');
        case 'zeroCapacity':
          return zh
            ? (target ? `无法读取目标磁盘容量（${target}）；可能未挂载或当前用户无权限。` : '无法读取目标磁盘容量；可能未挂载或当前用户无权限。')
            : (target ? `Could not read free space on ${target} (volume reported zero capacity; it may be unmounted or inaccessible).` : 'Could not read free space on the target volume (volume reported zero capacity; it may be unmounted or inaccessible).');
        case 'noMount':
          return zh
            ? (target ? `找不到目标目录（${target}）对应的磁盘挂载。` : '找不到目标目录对应的磁盘挂载。')
            : (target ? `Could not find a mounted volume for ${target}.` : 'Could not find a mounted volume for the target directory.');
        case 'io':
          return zh
            ? (target ? `无法读取目标磁盘容量（${target}，I/O 错误${errnoZh}）。` : `无法读取目标磁盘容量（I/O 错误${errnoZh}）。`)
            : (target ? `Could not read free space on ${target} (I/O error${errnoEn}).` : `Could not read free space on the target volume (I/O error${errnoEn}).`);
      }
    }
    case 'directoryUnreadable': {
      const dir = detail.directory;
      switch (detail.cause) {
        case 'notAbsolute':
          return zh
            ? (dir ? `准备目录必须为绝对路径：${dir}。` : '准备目录必须为绝对路径。')
            : (dir ? `Preparation directory must be an absolute path: ${dir}.` : 'Preparation directory must be an absolute path.');
        case 'notDirectory':
          return zh
            ? (dir ? `准备路径不是目录：${dir}。` : '准备路径不是目录。')
            : (dir ? `Preparation path is not a directory: ${dir}.` : 'Preparation path is not a directory.');
        case 'io': {
          const errnoZh = detail.errno != null ? `（错误码 ${detail.errno}）` : '';
          const errnoEn = detail.errno != null ? ` (errno ${detail.errno})` : '';
          return zh
            ? (dir ? `无法读取准备目录 ${dir}${errnoZh}。` : `无法读取准备目录${errnoZh}。`)
            : (dir ? `Could not read preparation directory ${dir}${errnoEn}.` : `Could not read the preparation directory${errnoEn}.`);
        }
      }
    }
    case 'backends': {
      const message = detail.message.trim();
      return zh
        ? (message || '后台准备检查未通过。')
        : (message ? `Backend preflight check failed: ${message}` : 'Backend preflight check failed.');
    }
    case 'configuration': {
      const message = detail.message.trim();
      return zh
        ? (message || '运行环境或模型配置无效。')
        : (message ? `Configuration check failed: ${message}` : 'Configuration check failed.');
    }
  }
}

function formatCode(code: SetupDiskReasonCode, fallback: string, zh: boolean): string {
  switch (code) {
    case 'ready':
      return '';
    case 'insufficient':
      return zh ? '准备目录可用磁盘空间不足。' : 'Insufficient free disk space in the preparation directory.';
    case 'unreadable':
      return zh
        ? '无法读取目标磁盘容量；可能未挂载或当前用户无权限。'
        : 'Could not read free space on the target volume (permission denied or volume not mounted).';
    case 'readOnly':
      return zh ? '目标磁盘为只读；无法写入准备文件。' : 'Target volume is read-only; cannot write preparation files.';
    case 'zeroCapacity':
      return zh
        ? '无法读取目标磁盘容量；可能未挂载或当前用户无权限。'
        : 'Target volume reported zero capacity; it may be unmounted or inaccessible.';
    case 'noMount':
      return zh ? '找不到目标目录对应的磁盘挂载。' : 'Could not find a mounted volume for the target directory.';
    case 'directoryUnreadable':
      return zh ? '无法读取准备目录。' : 'Could not read the preparation directory.';
    case 'notAbsolute':
      return zh ? '准备目录必须为绝对路径。' : 'Preparation directory must be an absolute path.';
    case 'notDirectory':
      return zh ? '准备路径不是目录。' : 'Preparation path is not a directory.';
    case 'backends':
      return zh
        ? (fallback || '后台准备检查未通过。')
        : (fallback ? `Backend preflight check failed: ${fallback}` : 'Backend preflight check failed.');
    case 'configuration':
      return zh
        ? (fallback || '运行环境或模型配置无效。')
        : (fallback ? `Configuration check failed: ${fallback}` : 'Configuration check failed.');
  }
}

function uniqueNonEmpty(parts: string[]): string[] {
  const seen = new Set<string>();
  const result: string[] = [];
  for (const part of parts) {
    const trimmed = part.trim();
    if (!trimmed || seen.has(trimmed)) continue;
    seen.add(trimmed);
    result.push(trimmed);
  }
  return result;
}

export function setupDiskReasonText(
  disk: Pick<SetupDiskPreflight, 'status' | 'reason' | 'reasonCodes' | 'reasonDetails'> | undefined,
  zh: boolean,
): string {
  if (!disk || disk.status === 'ready') return '';
  const fallback = (disk.reason ?? '').trim();
  if (disk.reasonDetails && disk.reasonDetails.length > 0) {
    const rendered = uniqueNonEmpty(disk.reasonDetails.map(detail => formatDetail(detail, zh)));
    if (rendered.length > 0) return rendered.join(' ');
  }
  if (disk.reasonCodes && disk.reasonCodes.length > 0) {
    const rendered = uniqueNonEmpty(disk.reasonCodes.map(code => formatCode(code, fallback, zh)));
    if (rendered.length > 0) return rendered.join(' ');
  }
  return fallback;
}
