// #260 preview data over native-fixture.js: a layered engine configuration (args + args_written written by an upstream
// setup, user_args added by an earlier edit). Synthetic values only; no service is started and no file is written.
(() => {
  const previous = window.__TAURI_INTERNALS__.invoke;
  const fixture = window.__fixture;
  // The fixture keeps its own module-local config store; this page holds the configuration and answers its RPCs.
  fixture.configsRead = () => fixture.lastRead ?? fixture.configs.a;
  fixture.configs.a = {
    exe: 'engine/strata.exe', cwd: 'C:\\fixture\\Strata', model_name: 'qwen3.8-flash-next-iq3_s', port: 19001,
    args: ['--model', 'models\\Qwen3.8-Flash-Next-IQ3_S-00001-of-00002.gguf', '--max-context', '163840', '--kv', 'int8', '--pcie-frac', '0.4', '--control-vector', 'vectors\\style.gguf'],
    args_written: ['--model', 'models\\Qwen3.8-Flash-Next-IQ3_S-00001-of-00002.gguf', '--max-context', '163840', '--kv', 'int8', '--pcie-frac', '0.4', '--control-vector', 'vectors\\style.gguf'],
    user_args: ['--pool-workers', '6'],
  };
  window.__TAURI_INTERNALS__.invoke = async (command, args = {}) => {
    if (command === 'discover_local_configs') return structuredClone(fixture.profiles);
    if (command === 'engine_help_flags') throw Error('fixture: engine --help is not run');
    if (command === 'environment_info') return { os: 'Windows 11 Pro', arch: 'x86_64', cpuName: 'fixture CPU', totalMemory: 128 * 2 ** 30, availableMemory: 96 * 2 ** 30, gpus: ['NVIDIA GeForce RTX 4090, 560.94, 24564 MiB'], python: null, git: null, appVersion: '0.2.60' };
    const profile = fixture.profiles.find(item => item.id === (args.profile?.id ?? fixture.store.activeProfile)) ?? fixture.profiles[0];
    if (command === 'read_config_snapshot') {
      const config = structuredClone(fixture.lastRead ?? fixture.configs[profile.id]);
      return { config, revision: JSON.stringify(config) };
    }
    if (command === 'write_config') {
      // The real backend persists the draft; this page keeps the result in memory instead of touching a file.
      const current = JSON.stringify(fixture.lastRead ?? fixture.configs[profile.id]);
      if (args.expectedRevision !== current) {
        if (fixture.lastRead && args.expectedRevision === JSON.stringify(fixture.configs[profile.id])) { fixture.lastRead = structuredClone(args.config); return { revision: JSON.stringify(fixture.lastRead) }; }
        throw Error('CONFIG_REVISION_CONFLICT: fixture');
      }
      fixture.lastRead = structuredClone(args.config);
      return { revision: JSON.stringify(fixture.lastRead) };
    }
    return previous(command, args);
  };
})();
