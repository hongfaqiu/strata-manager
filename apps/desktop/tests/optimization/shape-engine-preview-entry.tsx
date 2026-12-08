import React from 'react';
import { createRoot } from 'react-dom/client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import i18n from '../../src/i18n';
import { ModelDownloadPage } from '../../src/pages/ModelDownloadPage';
import '../../src/styles.css';
import '../../src/official/tokens.css';
import '../../src/official/components.css';
import '../../src/official-controls.css';
import '../../src/official-pages.css';
import '../../src/official-alignment.css';

// Isolated fixture for `strata-q4-lite` shape engine install states inside ModelDownloadPage -> Qwen4Panel:
// `?state=downloadable|downloading|installed|unavailable` and `&en` for English UI.
const params = new URLSearchParams(location.search);
const language = params.has('en') ? 'en' : 'zh-CN';
const state = params.get('state') || 'downloadable';
void i18n.changeLanguage(language);
document.documentElement.lang = language;

const windowsVariants = [
  {
    assetName: 'strata-q4-lite-0.1.77-windows-x86_64-cuda-cuda13.tar.gz',
    version: '0.1.77',
    platform: 'windows-x86_64',
    backend: 'cuda',
    variant: 'cuda13',
    size: 694_765_674,
    installedBytes: 1_162_983_976,
    archs: ['sm_75', 'sm_86', 'sm_89', 'sm_120', 'compute_120'],
    nvidiaMinDriver: '580.65',
    recommended: true,
    compatible: true,
  },
  {
    assetName: 'strata-q4-lite-0.1.77-windows-x86_64-cuda-cuda12.tar.gz',
    version: '0.1.77',
    platform: 'windows-x86_64',
    backend: 'cuda',
    variant: 'cuda12',
    size: 1_165_028_368,
    installedBytes: 2_077_416_496,
    archs: ['sm_60', 'sm_61', 'sm_70', 'sm_75', 'sm_80', 'sm_86', 'sm_89', 'sm_120'],
    nvidiaMinDriver: '576.02',
    recommended: false,
    compatible: true,
  },
  {
    assetName: 'strata-q4-lite-0.1.76-windows-x86_64-hip-rx9070.tar.gz',
    version: '0.1.76',
    platform: 'windows-x86_64',
    backend: 'hip',
    variant: 'rx9070',
    size: 549_324_822,
    installedBytes: 894_864_761,
    archs: ['gfx1200', 'gfx1201'],
    recommended: false,
    compatible: false,
  },
  {
    assetName: 'strata-q4-lite-0.1.78-windows-x86_64-sycl-port.tar.gz',
    version: '0.1.78',
    platform: 'windows-x86_64',
    backend: 'sycl',
    variant: 'port',
    size: 66_768_826,
    installedBytes: 231_414_201,
    archs: ['bmg-g31'],
    recommended: false,
    compatible: false,
  },
];

const shapeStatusByState: Record<string, unknown> = {
  downloadable: {
    shape: 'q4_lite',
    componentId: 'strata-q4-lite',
    platform: 'windows-x86_64',
    installedVersion: null,
    installedBackend: null,
    installedExe: null,
    available: true,
    variants: windowsVariants,
    unavailableReason: null,
    task: null,
  },
  downloading: {
    shape: 'q4_lite',
    componentId: 'strata-q4-lite',
    platform: 'windows-x86_64',
    installedVersion: null,
    installedBackend: null,
    installedExe: null,
    available: true,
    variants: windowsVariants,
    unavailableReason: null,
    task: {
      id: 'shape-dl-1',
      kind: 'install-shape-engine',
      state: 'running',
      message: '下载进度：361.3 MB / 694.8 MB（52%）',
      startedAt: Date.now() - 15_000,
    },
  },
  installed: {
    shape: 'q4_lite',
    componentId: 'strata-q4-lite',
    platform: 'windows-x86_64',
    installedVersion: '0.1.77',
    installedBackend: 'cuda',
    installedExe: 'C:\\Users\\me\\AppData\\Local\\Strata\\components\\shapes\\q4_lite\\engine\\0.1.77-windows-x86_64-cuda-cuda13\\strata.exe',
    available: true,
    variants: windowsVariants,
    unavailableReason: null,
    task: null,
  },
  unavailable: {
    shape: 'q4_lite',
    componentId: 'strata-q4-lite',
    platform: 'linux-riscv64',
    installedVersion: null,
    installedBackend: null,
    installedExe: null,
    available: false,
    variants: [],
    unavailableReason: '此平台（linux-riscv64）暂无 strata-q4-lite 官方包 / No official strata-q4-lite package for this platform (linux-riscv64)',
    task: null,
  },
};

const data = 'D:\\Strata-data';
const profile = {
  id: 'rt',
  name: 'Strata',
  baseUrl: 'http://127.0.0.1:8080',
  installDir: 'C:\\Users\\me\\AppData\\Local\\Programs\\Strata\\control',
  pythonPath: '',
  configPath: '',
  managed: true,
};

Object.assign(window, {
  __TAURI_INTERNALS__: {
    async invoke(command: string) {
      if (command === 'shape_engine_status') return structuredClone(shapeStatusByState[state] ?? shapeStatusByState.downloadable);
      if (command === 'install_shape_engine') return structuredClone((shapeStatusByState.downloading as { task: unknown }).task);
      if (command === 'find_downloaded_models' || command === 'list_local_models' || command === 'list_tasks') return [];
      if (command === 'setup_disk_preflight') {
        return {
          status: 'ready',
          dataDirectory: data,
          modelDirectory: `${data}\\models`,
          modelDownloadBytesEstimate: 24e9,
          reusableModelBytes: 0,
          additionalBytesEstimate: 28e9,
          estimate: true,
          volumes: [{ directory: data, mountPoint: 'D:\\', availableBytes: 512e9, requiredAdditionalBytesEstimate: 28e9 }],
          reason: '',
          source: 'fixture',
        };
      }
      if (command === 'read_config' || command === 'store_get' || command === 'store_set' || command.startsWith('plugin:')) return null;
      return null;
    },
  },
});

const query = new QueryClient({ defaultOptions: { queries: { retry: false, refetchOnWindowFocus: false } } });
const noop = async () => undefined;
createRoot(document.getElementById('root')!).render(
  <QueryClientProvider client={query}>
    <div className="manager-workspace">
      <main className="main-content">
        <ModelDownloadPage
          language={language}
          desktop
          machineMemoryGB={64}
          platform="windows"
          gpus={['NVIDIA GeForce RTX 5090, 581.15, 32607 MiB']}
          fallbackRuntime={profile}
          runtimes={[profile]}
          runtimeVersions={[{ installDir: profile.installDir, runtimeVersion: '0.1.77', releaseVersion: '0.2.29' }]}
          windows
          busy={false}
          tasks={[]}
          onRuntimeChange={() => undefined}
          onChooseDirectory={async () => null}
          onChooseFile={async () => null}
          onPrepare={noop}
          onLocalSetup={noop}
          onImportConfig={noop}
          onOrcaImport={noop}
          onTasks={() => undefined}
          onEnvironment={() => undefined}
        />
      </main>
    </div>
  </QueryClientProvider>,
);
