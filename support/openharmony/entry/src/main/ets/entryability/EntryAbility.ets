import AbilityConstant from '@ohos.app.ability.AbilityConstant';
import hilog from '@ohos.hilog';
import UIAbility from '@ohos.app.ability.UIAbility';
import Want from '@ohos.app.ability.Want';
import window from '@ohos.window';
import servoshell, { InitOpts } from 'libservoshell.so';
import { ensureProductLayout, ProductLayout } from '../common/ProductPaths';

const WRONG_COMMAND_ARRAY = ["tracing", "devtools", "force_ipc", "multiprocess", "webdriver"];

export default class EntryAbility extends UIAbility {
  init_params: LocalStorage = new LocalStorage();
  productLayout: ProductLayout | null = null;

  onCreate(want: Want, launchParam: AbilityConstant.LaunchParam) {
    if (servoshell === undefined) {
      hilog.fatal(0xE0C3, "Servo EntryAbility", "Failed to load libservoshell.so! Search hilog for the reason.");
      throw new Error("Failed to load libservoshell.so");
    }

    // Prep on-device AI / translation / per-engine profile dirs (no models bundled).
    try {
      this.productLayout = ensureProductLayout(this.context.filesDir);
      this.init_params.setOrCreate('productRoot', this.productLayout.root);
      if (typeof servoshell.notifyProductPaths === 'function') {
        try {
          servoshell.notifyProductPaths(
            this.productLayout.root,
            this.productLayout.aiModels,
            this.productLayout.translationPacks
          );
        } catch (e) {
          hilog.warn(0xE0C3, "Servo EntryAbility", "notifyProductPaths failed: %{public}s", String(e));
        }
      } else {
        hilog.warn(0xE0C3, "Servo EntryAbility", "notifyProductPaths missing on libservoshell.so");
      }
    } catch (e) {
      hilog.warn(0xE0C3, "Servo EntryAbility", "Product layout prep failed: %{public}s", String(e));
    }

    // Default startpage: lightweight Chrome-like NTP, same as desktop new tab.
    let uri: string = want.uri || "servo:newtab"
    let params: string[] = []
    if (typeof want.parameters !== "undefined") {
      Object.entries(want.parameters).forEach((entry) => {
        let key = entry[0]
        // The commandline parameters we are interested in all start with `--`.
        // OpenHarmony also adds quite a few default parameters to the wants.parameters
        // dictionary, and servo currently fails with an error if it receives unknown
        // options.
        // On the commandline you can pass parameters via the `aa` tool.
        // ```
        // aa start -a EntryAbility -b org.servo.servoshell --ps=--screen-size 505x413
        // ```
        // Use `--ps=--arg_name value` for key-value parameters. Please note that
        // `--ps` and `--<arg_name>` must be connected by an `=` and may not be seperated.
        // the value must be space seperated, since `aa start` will expect it as a second parameter.
        // Use `--psn=--arg_name` for flags that do not have a value.
        // See the aa tool documentation for more details:
        // https://docs.openharmony.cn/pages/v5.0/en/application-dev/tools/aa-tool.md
        if (key.startsWith("--")) {
          let value = entry[1].toString()
          params.push(key)
          if (value) {
            params.push(value)
          }
        } else if (WRONG_COMMAND_ARRAY.some(value => key.startsWith(value))) {
          hilog.error(0xE0C3, "Servo EntryAbility", "-------------------------------------------------------------------------------------------------");
          hilog.error(0xE0C3, "Servo EntryAbility", "\n\nYou probably meant to add -- infront of your argument, i.e., --psn=--tracing vs --psn=tracing. You used " + entry);
          hilog.error(0xE0C3, "Servo EntryAbility", "-------------------------------------------------------------------------------------------------");
          return;
        }
      })
    }
    let servoshell_params = params.join("\u{001f}")
    hilog.debug(0x0000, 'Servo EntryAbility', 'Servoshell parameters: %{public}s', servoshell_params);

    let resource_dir: string = this.context.resourceDir;
    console.debug("resourceDir: ", resource_dir);
    let init_options: InitOpts = {
      url: uri,
      resourceDir: resource_dir,
      commandlineArgs: servoshell_params,
    }
    if (typeof servoshell.initServo !== 'function') {
      hilog.fatal(0xE0C3, "Servo EntryAbility",
        "libservoshell.so initServo is not callable. Release builds must keep NAPI names in obfuscation-rules.txt.");
      throw new Error("libservoshell.so initServo is not callable");
    }
    servoshell.initServo(init_options)
  }

  onDestroy() {
    hilog.info(0x0000, 'testTag', '%{public}s', 'Ability onDestroy');
  }

  onWindowStageCreate(windowStage: window.WindowStage) {
    // Main window is created, set main page for this ability
    hilog.info(0x0000, 'testTag', '%{public}s', 'Ability onWindowStageCreate');

    // MatePad Edge (3120×2080 OLED): match system bars to tablet chrome.
    windowStage.getMainWindow().then((win: window.Window) => {
      try {
        win.setWindowSystemBarProperties({
          statusBarColor: '#1C1B22',
          navigationBarColor: '#1C1B22',
          statusBarContentColor: '#F9F9FA',
          navigationBarContentColor: '#F9F9FA',
        });
      } catch (e) {
        hilog.warn(0xE0C3, "Servo EntryAbility", "setWindowSystemBarProperties: %{public}s", String(e));
      }
      try {
        // Prefer landscape on large tablets; still allow portrait rotation.
        win.setPreferredOrientation(window.Orientation.AUTO_ROTATION);
      } catch (e) {
        hilog.warn(0xE0C3, "Servo EntryAbility", "setPreferredOrientation: %{public}s", String(e));
      }
    }).catch((e: Error) => {
      hilog.warn(0xE0C3, "Servo EntryAbility", "getMainWindow failed: %{public}s", String(e));
    });

    windowStage.loadContent('pages/Index', this.init_params, (err, data) => {
      if (err.code) {
        hilog.error(0x0000, 'testTag', 'Failed to load the content. Cause: %{public}s', JSON.stringify(err) ?? '');
        return;
      }
      hilog.info(0x0000, 'testTag', 'Succeeded in loading the content. Data: %{public}s', JSON.stringify(data) ?? '');
    });
  }

  onWindowStageDestroy() {
    // Main window is destroyed, release UI related resources
    hilog.info(0x0000, 'testTag', '%{public}s', 'Ability onWindowStageDestroy');
  }

  onForeground() {
    // Ability has brought to foreground
    hilog.info(0x0000, 'testTag', '%{public}s', 'Ability onForeground');
  }

  onBackground() {
    // Ability has back to background
    hilog.info(0x0000, 'testTag', '%{public}s', 'Ability onBackground');
    servoshell.onBackground();
  }
};
