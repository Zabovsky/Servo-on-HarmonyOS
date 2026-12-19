import { fileIo as fs } from '@kit.CoreFileKit';
import hilog from '@ohos.hilog';

/**
 * On-device profile layout mirroring browser-storage ProfilePaths:
 *   filesDir/ServoBrowser/
 *     engines/servo|arkweb/
 *     translation/packs/
 *     ai/models/ + ai/config.json
 *
 * Models and language packs are user-provided; never bundled in the HAP.
 */
const PRODUCT_DIR = 'ServoBrowser';
const DOMAIN = 0xE0C3;
const TAG = 'ServoProductPaths';

export interface ProductLayout {
  root: string;
  enginesRoot: string;
  servoEngine: string;
  arkwebEngine: string;
  translationRoot: string;
  translationPacks: string;
  aiRoot: string;
  aiModels: string;
  aiConfig: string;
}

function join(base: string, child: string): string {
  if (base.endsWith('/')) {
    return base + child;
  }
  return base + '/' + child;
}

function ensureDir(path: string): void {
  try {
    fs.mkdirSync(path, true);
  } catch (_e) {
    // Already exists or transient FS error — layout prep is best-effort.
  }
}

function writeDefaultAiConfig(path: string): void {
  try {
    fs.statSync(path);
    return; // already present — do not clobber user settings
  } catch (_missing) {
    // create below
  }
  try {
    const defaults =
      '{\n  "enabled": false,\n  "preferred_backend": "ollama",\n  "ollama_base": "http://127.0.0.1:11434",\n  "lmstudio_base": "http://127.0.0.1:1234",\n  "allow_remote": false,\n  "default_model": null,\n  "llama_model_path": null,\n  "connect_timeout_ms": 3000,\n  "read_timeout_ms": 120000\n}\n';
    const file = fs.openSync(path, fs.OpenMode.READ_WRITE | fs.OpenMode.CREATE);
    fs.writeSync(file.fd, defaults);
    fs.closeSync(file);
  } catch (e) {
    hilog.warn(DOMAIN, TAG, 'ai/config.json prep failed: %{public}s', String(e));
  }
}

/**
 * Create the product directory tree under the ability filesDir.
 * Safe to call on every launch (idempotent).
 */
export function ensureProductLayout(filesDir: string): ProductLayout {
  const root = join(filesDir, PRODUCT_DIR);
  const enginesRoot = join(root, 'engines');
  const servoEngine = join(enginesRoot, 'servo');
  const arkwebEngine = join(enginesRoot, 'arkweb');
  const translationRoot = join(root, 'translation');
  const translationPacks = join(translationRoot, 'packs');
  const aiRoot = join(root, 'ai');
  const aiModels = join(aiRoot, 'models');
  const aiConfig = join(aiRoot, 'config.json');

  ensureDir(root);
  ensureDir(enginesRoot);
  ensureDir(servoEngine);
  ensureDir(arkwebEngine);
  ensureDir(translationRoot);
  ensureDir(translationPacks);
  ensureDir(aiRoot);
  ensureDir(aiModels);
  writeDefaultAiConfig(aiConfig);

  hilog.info(DOMAIN, TAG, 'Product layout ready under %{public}s', root);
  return {
    root,
    enginesRoot,
    servoEngine,
    arkwebEngine,
    translationRoot,
    translationPacks,
    aiRoot,
    aiModels,
    aiConfig,
  };
}
