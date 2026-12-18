import { hapTasks } from '@ohos/hvigor-ohos-plugin';

// Stock module hvigorfile. Native lib presence is enforced by `mach package --ohos`
// (copies libservoshell.so into entry/libs/arm64-v8a before assembleHap).
export default {
    system: hapTasks /* Built-in plugin of Hvigor. It cannot be modified. */,
    plugins: [] /* Custom plugin to extend the functionality of Hvigor. */,
};
