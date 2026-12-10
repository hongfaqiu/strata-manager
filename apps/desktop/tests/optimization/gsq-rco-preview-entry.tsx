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

// Isolated preview fixture for Qwen4-35B-A3B GSQ-RCO builds inside the real ModelDownloadPage component:
// `?case=list|too-old|intel` and `&en` for English UI.
// Preview only: file sizes use exact upstream v0.2.29 (c9eea967) byte counts; no local hardware measurements.
const params = new URLSearchParams(location.search);
const language = params.has('en') ? 'en' : 'zh-CN';
const scenario = params.get('case') || 'list';
void i18n.changeLanguage(language);
document.documentElement.lang = language;

const GB = 1_000_000_000;
const QWEN4_BYTES: Record<string, { download: number; extra: number }> = {
  Compact: { download: 11_489_329_152 + 11_520_226_288 + 375_226_368 + 893_190_144, extra: 0 },
  Balanced: { download: 22_636_199_936 + 11_520_226_288 + 375_226_368 + 893_190_144, extra: 0 },
  Ultra: { download: 28_078_309_376 + 11_520_226_288 + 375_226_368 + 893_190_144, extra: 0 },
  'UD-Q4_K_XL': { download: 24_719_106_144 + 11_520_258_240 + 902_822_144, extra: 27 * GB },
  'UD-IQ4_XS': { download: 20_516_282_464 + 11_520_258_240 + 902_822_144, extra: 23 * GB },
  'UD-IQ3_XXS': { download: 17_214_963_808 + 11_520_258_240 + 902_822_144, extra: 19.5 * GB },
  'GSQ-RCO-IQ2_S': { download: 13_386_391_840 + 21_760_487_616 + 902_822_144, extra: 15.5 * GB },
  'GSQ-RCO-IQ3_XXS': { download: 15_537_914_144 + 21_760_487_616 + 902_822_144, extra: 17.5 * GB },
  'GSQ-RCO-IQ3_S': { download: 16_613_949_728 + 21_760_487_616 + 902_822_144, extra: 19.5 * GB },
};

const shapeVersion = scenario === 'too-old' ? '0.1.75.1' : '0.1.76';
const gpus = scenario === 'intel'
  ? ['Intel(R) Arc(TM) A770']
  : ['NVIDIA GeForce RTX 5090, 581.15, 32607 MiB'];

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
    async invoke(command: string, args?: Record<string, unknown>) {
      if (command === 'shape_engine_status') {
        return {
          shape: 'q4_lite',
          componentId: 'strata-q4-lite',
          platform: 'windows-x86_64',
          installedVersion: shapeVersion,
          installedBackend: scenario === 'intel' ? 'sycl' : 'cuda',
          installedExe: `C:\\Users\\me\\AppData\\Local\\Strata\\components\\shapes\\q4_lite\\engine\\${shapeVersion}-windows-x86_64\\strata.exe`,
          available: true,
          variants: [],
          unavailableReason: null,
          task: null,
        };
      }
      if (command === 'find_downloaded_models' || command === 'list_local_models' || command === 'list_tasks') return [];
      if (command === 'setup_disk_preflight') {
        const quant = String(args?.quant ?? 'Compact');
        const entry = QWEN4_BYTES[quant] ?? QWEN4_BYTES.Compact;
        const folderNeed = entry.download + entry.extra;
        const additional = folderNeed + 2 * GB;
        return {
          status: 'ready',
          dataDirectory: data,
          modelDirectory: `${data}\\models\\qwen4-35b-a3b`,
          modelDownloadBytesEstimate: entry.download,
          reusableModelBytes: 0,
          additionalBytesEstimate: additional,
          estimate: true,
          volumes: [{ directory: `${data}\\models\\qwen4-35b-a3b`, mountPoint: 'D:\\', availableBytes: 512 * GB, requiredAdditionalBytesEstimate: folderNeed }],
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
          gpus={gpus}
          fallbackRuntime={profile}
          runtimes={[profile]}
          runtimeVersions={[{
            installDir: profile.installDir,
            runtimeVersion: shapeVersion,
            releaseVersion: '0.2.29',
            shapeEngineVersions: { q4_lite: shapeVersion },
          }]}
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
