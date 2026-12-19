import { fileIo as fs } from '@kit.CoreFileKit';
import { ensureProductLayout } from './ProductPaths';

export interface AiSettingsState {
  enabled: boolean;
  backend: string;
  ollamaBase: string;
  lmstudioBase: string;
  defaultModel: string;
  llamaPath: string;
  allowRemote: boolean;
}

const DEFAULT_OLLAMA = 'http://127.0.0.1:11434';
const DEFAULT_LMSTUDIO = 'http://127.0.0.1:1234';

export function defaultAiSettings(): AiSettingsState {
  return {
    enabled: false,
    backend: 'ollama',
    ollamaBase: DEFAULT_OLLAMA,
    lmstudioBase: DEFAULT_LMSTUDIO,
    defaultModel: '',
    llamaPath: '',
    allowRemote: false,
  };
}

function asString(value: string | boolean | number | null | undefined, fallback: string): string {
  if (value === undefined || value === null) {
    return fallback;
  }
  const text = String(value).trim();
  return text.length > 0 ? text : fallback;
}

function asBool(value: string | boolean | number | null | undefined, fallback: boolean): boolean {
  if (typeof value === 'boolean') {
    return value;
  }
  if (typeof value === 'string') {
    const key = value.trim().toLowerCase();
    if (key === 'true' || key === '1') {
      return true;
    }
    if (key === 'false' || key === '0') {
      return false;
    }
  }
  return fallback;
}

interface AiConfigJson {
  enabled?: boolean;
  preferred_backend?: string;
  backend?: string;
  ollama_base?: string;
  lmstudio_base?: string;
  default_model?: string;
  llama_model_path?: string;
  allow_remote?: boolean;
}

export function loadAiSettings(filesDir: string): AiSettingsState {
  const layout = ensureProductLayout(filesDir);
  const state = defaultAiSettings();
  try {
    const raw = fs.readTextSync(layout.aiConfig);
    const parsed = JSON.parse(raw) as AiConfigJson;
    state.enabled = asBool(parsed.enabled, false);
    const backend = parsed.preferred_backend ?? parsed.backend;
    state.backend = asString(backend, 'ollama');
    state.ollamaBase = asString(parsed.ollama_base, DEFAULT_OLLAMA);
    state.lmstudioBase = asString(parsed.lmstudio_base, DEFAULT_LMSTUDIO);
    state.defaultModel = asString(parsed.default_model, '');
    state.llamaPath = asString(parsed.llama_model_path, '');
    state.allowRemote = asBool(parsed.allow_remote, false);
  } catch (_e) {
    // Missing or unreadable config → safe defaults.
  }
  return state;
}

export function saveAiSettings(filesDir: string, state: AiSettingsState): void {
  const layout = ensureProductLayout(filesDir);
  const payload =
    '{\n' +
    '  "enabled": ' + (state.enabled ? 'true' : 'false') + ',\n' +
    '  "preferred_backend": "' + state.backend.replace(/"/g, '') + '",\n' +
    '  "ollama_base": "' + state.ollamaBase.replace(/"/g, '') + '",\n' +
    '  "lmstudio_base": "' + state.lmstudioBase.replace(/"/g, '') + '",\n' +
    '  "allow_remote": ' + (state.allowRemote ? 'true' : 'false') + ',\n' +
    '  "default_model": ' + (state.defaultModel.trim().length > 0
      ? '"' + state.defaultModel.trim().replace(/"/g, '') + '"'
      : 'null') + ',\n' +
    '  "llama_model_path": ' + (state.llamaPath.trim().length > 0
      ? '"' + state.llamaPath.trim().replace(/\\/g, '\\\\').replace(/"/g, '') + '"'
      : 'null') + ',\n' +
    '  "connect_timeout_ms": 3000,\n' +
    '  "read_timeout_ms": 120000\n' +
    '}\n';
  const file = fs.openSync(layout.aiConfig, fs.OpenMode.READ_WRITE | fs.OpenMode.CREATE | fs.OpenMode.TRUNC);
  try {
    fs.writeSync(file.fd, payload);
  } finally {
    fs.closeSync(file);
  }
}
