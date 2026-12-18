import { appTasks } from '@ohos/hvigor-ohos-plugin';

// Keep this file stock. Do not import @ohos/hvigor or call getNode/getRootNode —
// that triggers DevEco 00302013 / findNodeByKeyBFS when a local node_modules
// copy of hvigor shadows the IDE toolchain.
// Signing is injected into build-profile.json5 by `mach package --ohos`
// from SERVO_OHOS_SIGNING_CONFIG before hvigor runs.
export default {
    system: appTasks /* Built-in plugin of Hvigor. It cannot be modified. */,
    plugins: [] /* Custom plugin to extend the functionality of Hvigor. */,
};
