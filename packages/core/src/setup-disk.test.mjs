import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setupDiskReasonText } from './setup-disk.ts';

const hasCjk = /[\u4e00-\u9fff]/;

test('ready or undefined disk preflight returns empty string', () => {
  assert.equal(setupDiskReasonText(undefined, true), '');
  assert.equal(setupDiskReasonText(undefined, false), '');
  const ready = {
    status: 'ready',
    reason: '按现有分片/断点文件扣减后的空间估计通过；GGUF有效性由上游继续核验。',
    reasonCodes: [],
    reasonDetails: [],
  };
  assert.equal(setupDiskReasonText(ready, true), '');
  assert.equal(setupDiskReasonText(ready, false), '');
});

test('insufficient volumes format GB to 2 decimal places in zh and en without CJK in en', () => {
  const disk = {
    status: 'insufficient',
    reason: 'D:\\ 可用 18.20 GB，预计还需 40.50 GB。 C:\\ 可用 1.00 GB，预计还需 2.00 GB。',
    reasonCodes: ['insufficient'],
    reasonDetails: [
      { kind: 'insufficientVolume', volume: 'D:\\', availableBytes: 18_200_000_000, requiredBytes: 40_500_000_000 },
      { kind: 'insufficientVolume', volume: 'C:\\', availableBytes: 1_000_000_000, requiredBytes: 2_000_000_000 },
    ],
  };

  const en = setupDiskReasonText(disk, false);
  assert.equal(en, 'D:\\ has 18.20 GB free, 40.50 GB more needed. C:\\ has 1.00 GB free, 2.00 GB more needed.');
  assert.equal(hasCjk.test(en), false, `English text must not contain Chinese characters: ${en}`);

  const zh = setupDiskReasonText(disk, true);
  assert.equal(zh, 'D:\\ 可用 18.20 GB，预计还需 40.50 GB。 C:\\ 可用 1.00 GB，预计还需 2.00 GB。');
});

test('unreadable volume causes localize in both zh and en with no CJK in en', () => {
  const cases = [
    {
      code: 'unreadable',
      detail: { kind: 'unreadableVolume', directory: 'D:\\Strata\\data', cause: 'permissionDenied', errno: 13 },
      enPattern: /Could not read free space on D:\\Strata\\data \(permission denied, errno 13\)\./,
      zhPattern: /无法读取目标磁盘容量（D:\\Strata\\data，权限不足，错误码 13）。/,
    },
    {
      code: 'readOnly',
      detail: { kind: 'unreadableVolume', directory: '/mnt/ro/data', volume: '/mnt/ro', cause: 'readOnly' },
      enPattern: /Target volume \/mnt\/ro is read-only; cannot write preparation files\./,
      zhPattern: /目标磁盘（\/mnt\/ro）为只读；无法写入准备文件。/,
    },
    {
      code: 'zeroCapacity',
      detail: { kind: 'unreadableVolume', directory: '/mnt/zero/data', volume: '/mnt/zero', cause: 'zeroCapacity' },
      enPattern: /Could not read free space on \/mnt\/zero\/data \(volume reported zero capacity/,
      zhPattern: /无法读取目标磁盘容量（\/mnt\/zero\/data）；可能未挂载或当前用户无权限。/,
    },
    {
      code: 'noMount',
      detail: { kind: 'unreadableVolume', directory: 'Z:\\Strata\\data', cause: 'noMount' },
      enPattern: /Could not find a mounted volume for Z:\\Strata\\data\./,
      zhPattern: /找不到目标目录（Z:\\Strata\\data）对应的磁盘挂载。/,
    },
    {
      code: 'unreadable',
      detail: { kind: 'unreadableVolume', directory: '/mnt/err/data', cause: 'io', errno: 5 },
      enPattern: /Could not read free space on \/mnt\/err\/data \(I\/O error, errno 5\)\./,
      zhPattern: /无法读取目标磁盘容量（\/mnt\/err\/data，I\/O 错误，错误码 5）。/,
    },
  ];

  for (const item of cases) {
    const disk = {
      status: 'unknown',
      reason: '旧中文错误文案',
      reasonCodes: [item.code],
      reasonDetails: [item.detail],
    };
    const en = setupDiskReasonText(disk, false);
    const zh = setupDiskReasonText(disk, true);
    assert.match(en, item.enPattern, `en mismatch for ${item.detail.cause}`);
    assert.equal(hasCjk.test(en), false, `English text must not contain CJK for ${item.detail.cause}: ${en}`);
    assert.match(zh, item.zhPattern, `zh mismatch for ${item.detail.cause}`);
  }
});

test('directoryUnreadable causes (notAbsolute, notDirectory, io) localize in zh and en', () => {
  const cases = [
    {
      code: 'notAbsolute',
      detail: { kind: 'directoryUnreadable', directory: 'relative/models', cause: 'notAbsolute' },
      enPattern: /Preparation directory must be an absolute path: relative\/models\./,
      zhPattern: /准备目录必须为绝对路径：relative\/models。/,
    },
    {
      code: 'notDirectory',
      detail: { kind: 'directoryUnreadable', directory: '/tmp/not-a-dir', cause: 'notDirectory' },
      enPattern: /Preparation path is not a directory: \/tmp\/not-a-dir\./,
      zhPattern: /准备路径不是目录：\/tmp\/not-a-dir。/,
    },
    {
      code: 'directoryUnreadable',
      detail: { kind: 'directoryUnreadable', directory: '/root/secret', cause: 'io', errno: 13 },
      enPattern: /Could not read preparation directory \/root\/secret \(errno 13\)\./,
      zhPattern: /无法读取准备目录 \/root\/secret（错误码 13）。/,
    },
  ];

  for (const item of cases) {
    const disk = {
      status: 'unknown',
      reason: '旧中文目录错误',
      reasonCodes: [item.code],
      reasonDetails: [item.detail],
    };
    const en = setupDiskReasonText(disk, false);
    const zh = setupDiskReasonText(disk, true);
    assert.match(en, item.enPattern);
    assert.equal(hasCjk.test(en), false, `English text must not contain CJK: ${en}`);
    assert.match(zh, item.zhPattern);
  }
});

test('backends and configuration details keep original message with English prefix in en', () => {
  const backendDisk = {
    status: 'unknown',
    reason: '断点下载文件指向另一个目录；请核验该文件位置后重试',
    reasonCodes: ['backends'],
    reasonDetails: [{ kind: 'backends', message: '断点下载文件指向另一个目录；请核验该文件位置后重试' }],
  };
  assert.equal(
    setupDiskReasonText(backendDisk, false),
    'Backend preflight check failed: 断点下载文件指向另一个目录；请核验该文件位置后重试',
  );
  assert.equal(
    setupDiskReasonText(backendDisk, true),
    '断点下载文件指向另一个目录；请核验该文件位置后重试',
  );

  const configDisk = {
    status: 'unknown',
    reason: '模型/量化组合不被已核对的官方安装器支持',
    reasonCodes: ['configuration'],
    reasonDetails: [{ kind: 'configuration', message: '模型/量化组合不被已核对的官方安装器支持' }],
  };
  assert.equal(
    setupDiskReasonText(configDisk, false),
    'Configuration check failed: 模型/量化组合不被已核对的官方安装器支持',
  );
  assert.equal(
    setupDiskReasonText(configDisk, true),
    '模型/量化组合不被已核对的官方安装器支持',
  );
});

test('falls back to reasonCodes when reasonDetails missing, and to legacy reason when both missing', () => {
  const codeOnly = {
    status: 'unknown',
    reason: '目标磁盘为只读；无法写入准备文件',
    reasonCodes: ['readOnly'],
  };
  const enCode = setupDiskReasonText(codeOnly, false);
  assert.equal(enCode, 'Target volume is read-only; cannot write preparation files.');
  assert.equal(hasCjk.test(enCode), false);
  assert.equal(setupDiskReasonText(codeOnly, true), '目标磁盘为只读；无法写入准备文件。');

  const legacy = {
    status: 'insufficient',
    reason: 'D:\\ 可用 10.00 GB，预计还需 40.00 GB。',
  };
  assert.equal(setupDiskReasonText(legacy, true), 'D:\\ 可用 10.00 GB，预计还需 40.00 GB。');
  assert.equal(setupDiskReasonText(legacy, false), 'D:\\ 可用 10.00 GB，预计还需 40.00 GB。');
});
