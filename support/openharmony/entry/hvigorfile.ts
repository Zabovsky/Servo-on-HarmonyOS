import { hapTasks } from '@ohos/hvigor-ohos-plugin';
import { HvigorNode, HvigorPlugin } from '@ohos/hvigor';
import * as fs from 'fs';
import * as path from 'path';

// Fail early if libservoshell.so was not produced by `mach build/package --ohos`.
// Building only from DevEco packages ArkTS/resources and crashes at runtime with:
//   "Failed to load libservoshell.so" / "app lib path not registered in namespace 'default'"
// MatePad Edge is arm64-v8a only — do not call getNode() at top level (DevEco crash).
function requireNativeLib(): HvigorPlugin {
    return {
        pluginId: 'servoRequireNativeLib',
        apply(node: HvigorNode) {
            node.afterNodeEvaluate(() => {
                const soPath = path.join(__dirname, 'libs', 'arm64-v8a', 'libservoshell.so');
                if (!fs.existsSync(soPath)) {
                    throw new Error(
                        'Missing libservoshell.so under entry/libs/arm64-v8a/. ' +
                            'Build and package with mach first, e.g.:\n' +
                            '  docs\\browser\\scripts\\build.bat ohos\n' +
                            'Or: mach build/package --ohos --flavor=harmonyos'
                    );
                }
                console.log(`Found native library: ${soPath}`);
            });
        },
    };
}

export default {
    system: hapTasks /* Built-in plugin of Hvigor. It cannot be modified. */,
    plugins: [requireNativeLib()] /* Custom plugin to extend the functionality of Hvigor. */,
};
