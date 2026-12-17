import { appTasks, OhosAppContext, OhosPluginId } from '@ohos/hvigor-ohos-plugin';
import { HvigorNode, HvigorPlugin } from '@ohos/hvigor';
import * as fs from 'fs';
import * as path from 'path';

// Do not call getNode(__filename) at module top level — newer DevEco/hvigor
// evaluates this file before _hvigorNodeTree exists (findNodeByKeyBFS crash).
// Inject via plugin.apply(node) instead.
function injectSigningConfig(): HvigorPlugin {
    return {
        pluginId: 'servoInjectSigningConfig',
        apply(node: HvigorNode) {
            node.afterNodeEvaluate((evaluatedNode: HvigorNode) => {
                const appContext = evaluatedNode.getContext(OhosPluginId.OHOS_APP_PLUGIN) as OhosAppContext;
                if (!appContext) {
                    return;
                }
                const buildProfileOpt = appContext.getBuildProfileOpt();
                const signingConfigsPath = process.env['SERVO_OHOS_SIGNING_CONFIG'];
                if (signingConfigsPath) {
                    if (!fs.existsSync(signingConfigsPath)) {
                        console.error('File referenced by SERVO_OHOS_SIGNING_CONFIG does not exist!');
                        return;
                    }
                    const basePath = path.dirname(signingConfigsPath);
                    const signingConfigs = JSON.parse(fs.readFileSync(signingConfigsPath, 'utf-8'));
                    for (const config of signingConfigs) {
                        config.material.certpath = path.resolve(basePath, config.material.certpath);
                        config.material.profile = path.resolve(basePath, config.material.profile);
                        config.material.storeFile = path.resolve(basePath, config.material.storeFile);
                    }
                    buildProfileOpt['app']['signingConfigs'] = signingConfigs;
                } else {
                    console.log(
                        'Signing config not found in environment. hvigor will fallback to build-profile.json5.'
                    );
                }
                appContext.setBuildProfileOpt(buildProfileOpt);
            });
        },
    };
}

export default {
    system: appTasks /* Built-in plugin of Hvigor. It cannot be modified. */,
    plugins: [injectSigningConfig()] /* Custom plugin to extend the functionality of Hvigor. */,
};
