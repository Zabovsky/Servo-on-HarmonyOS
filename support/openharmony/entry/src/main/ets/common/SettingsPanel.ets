import common from '@ohos.app.ability.common';
import {
  AiSettingsState,
  defaultAiSettings,
  loadAiSettings,
  saveAiSettings
} from './AiSettings';

@Component
export struct SettingsPanel {
  @Link open: boolean;
  @Prop isTablet: boolean;
  @State aiEnabled: boolean = false;
  @State backend: string = 'ollama';
  @State ollamaBase: string = 'http://127.0.0.1:11434';
  @State lmstudioBase: string = 'http://127.0.0.1:1234';
  @State defaultModel: string = '';
  @State llamaPath: string = '';
  @State allowRemote: boolean = false;
  @State status: string = '';

  aboutToAppear(): void {
    this.reloadFromDisk();
  }

  private filesDir(): string {
    const ctx = this.getUIContext().getHostContext() as common.UIAbilityContext;
    return ctx.filesDir;
  }

  private applyState(state: AiSettingsState): void {
    this.aiEnabled = state.enabled;
    this.backend = state.backend;
    this.ollamaBase = state.ollamaBase;
    this.lmstudioBase = state.lmstudioBase;
    this.defaultModel = state.defaultModel;
    this.llamaPath = state.llamaPath;
    this.allowRemote = state.allowRemote;
  }

  private snapshot(): AiSettingsState {
    const state = defaultAiSettings();
    state.enabled = this.aiEnabled;
    state.backend = this.backend;
    state.ollamaBase = this.ollamaBase;
    state.lmstudioBase = this.lmstudioBase;
    state.defaultModel = this.defaultModel;
    state.llamaPath = this.llamaPath;
    state.allowRemote = this.allowRemote;
    return state;
  }

  private reloadFromDisk(): void {
    try {
      this.applyState(loadAiSettings(this.filesDir()));
      this.status = 'Загружено из профиля';
    } catch (e) {
      this.status = 'Не удалось прочитать настройки: ' + String(e);
    }
  }

  private saveToDisk(): void {
    try {
      saveAiSettings(this.filesDir(), this.snapshot());
      this.status = 'Сохранено в ServoBrowser/ai/config.json';
    } catch (e) {
      this.status = 'Не удалось сохранить: ' + String(e);
    }
  }

  @Builder
  fieldLabel(text: string) {
    Text(text)
      .fontSize(14)
      .fontColor($r('app.color.chrome_icon'))
      .width('100%')
      .margin({ top: 10, bottom: 4 })
  }

  build() {
    Column() {
      Row() {
        Text('Настройки')
          .fontSize(22)
          .fontWeight(FontWeight.Medium)
          .fontColor($r('app.color.chrome_text'))
          .layoutWeight(1)
        Text('×')
          .fontSize(26)
          .fontColor($r('app.color.chrome_text'))
          .width(44)
          .height(44)
          .textAlign(TextAlign.Center)
          .onClick(() => {
            this.open = false;
          })
      }
      .width('100%')
      .alignItems(VerticalAlign.Center)

      Scroll() {
        Column() {
          Text('Локальный ИИ')
            .fontSize(18)
            .fontColor($r('app.color.chrome_text'))
            .width('100%')
          Text('Модели не входят в HAP. Укажите Ollama, LM Studio или путь к GGUF.')
            .fontSize(14)
            .fontColor($r('app.color.chrome_icon'))
            .width('100%')
            .margin({ top: 6, bottom: 8 })

          Row() {
            Text('Включить локальный ИИ')
              .fontSize(16)
              .fontColor($r('app.color.chrome_text'))
              .layoutWeight(1)
            Toggle({ type: ToggleType.Switch, isOn: this.aiEnabled })
              .onChange((on: boolean) => {
                this.aiEnabled = on;
              })
          }
          .width('100%')
          .height(48)

          this.fieldLabel('Бэкенд')
          Row({ space: 8 }) {
            Button('Ollama')
              .fontSize(14)
              .height(40)
              .backgroundColor(this.backend === 'ollama' ? $r('app.color.chrome_accent') : $r('app.color.chrome_hover'))
              .fontColor(this.backend === 'ollama' ? '#202124' : $r('app.color.chrome_text'))
              .onClick(() => {
                this.backend = 'ollama';
              })
            Button('LM Studio')
              .fontSize(14)
              .height(40)
              .backgroundColor(this.backend === 'lmstudio' ? $r('app.color.chrome_accent') : $r('app.color.chrome_hover'))
              .fontColor(this.backend === 'lmstudio' ? '#202124' : $r('app.color.chrome_text'))
              .onClick(() => {
                this.backend = 'lmstudio';
              })
            Button('llama.cpp')
              .fontSize(14)
              .height(40)
              .backgroundColor(this.backend === 'llama.cpp' ? $r('app.color.chrome_accent') : $r('app.color.chrome_hover'))
              .fontColor(this.backend === 'llama.cpp' ? '#202124' : $r('app.color.chrome_text'))
              .onClick(() => {
                this.backend = 'llama.cpp';
              })
          }
          .width('100%')

          this.fieldLabel('Ollama URL')
          TextInput({ text: this.ollamaBase, placeholder: 'http://127.0.0.1:11434' })
            .height(44)
            .fontSize(16)
            .fontColor($r('app.color.chrome_text'))
            .backgroundColor($r('app.color.chrome_omnibox'))
            .onChange((value: string) => {
              this.ollamaBase = value;
            })

          this.fieldLabel('LM Studio URL')
          TextInput({ text: this.lmstudioBase, placeholder: 'http://127.0.0.1:1234' })
            .height(44)
            .fontSize(16)
            .fontColor($r('app.color.chrome_text'))
            .backgroundColor($r('app.color.chrome_omnibox'))
            .onChange((value: string) => {
              this.lmstudioBase = value;
            })

          this.fieldLabel('Модель по умолчанию')
          TextInput({ text: this.defaultModel, placeholder: 'например mistral' })
            .height(44)
            .fontSize(16)
            .fontColor($r('app.color.chrome_text'))
            .backgroundColor($r('app.color.chrome_omnibox'))
            .onChange((value: string) => {
              this.defaultModel = value;
            })

          this.fieldLabel('Путь к GGUF')
          TextInput({ text: this.llamaPath, placeholder: 'ServoBrowser/ai/models/model.gguf' })
            .height(44)
            .fontSize(16)
            .fontColor($r('app.color.chrome_text'))
            .backgroundColor($r('app.color.chrome_omnibox'))
            .onChange((value: string) => {
              this.llamaPath = value;
            })

          Row() {
            Text('Разрешить не-localhost адреса')
              .fontSize(16)
              .fontColor($r('app.color.chrome_text'))
              .layoutWeight(1)
            Toggle({ type: ToggleType.Switch, isOn: this.allowRemote })
              .onChange((on: boolean) => {
                this.allowRemote = on;
              })
          }
          .width('100%')
          .height(48)
          .margin({ top: 8 })

          Row({ space: 12 }) {
            Button('Сохранить')
              .fontSize(16)
              .height(44)
              .backgroundColor($r('app.color.chrome_accent'))
              .fontColor('#202124')
              .onClick(() => {
                this.saveToDisk();
              })
            Button('Обновить')
              .fontSize(16)
              .height(44)
              .backgroundColor($r('app.color.chrome_hover'))
              .fontColor($r('app.color.chrome_text'))
              .onClick(() => {
                this.reloadFromDisk();
              })
          }
          .margin({ top: 16 })

          if (this.status.length > 0) {
            Text(this.status)
              .fontSize(14)
              .fontColor($r('app.color.chrome_icon'))
              .width('100%')
              .margin({ top: 10, bottom: 16 })
          }
        }
        .width('100%')
        .alignItems(HorizontalAlign.Start)
      }
      .layoutWeight(1)
      .scrollBar(BarState.Auto)
    }
    .width(this.isTablet ? '72%' : '94%')
    .height(this.isTablet ? '78%' : '88%')
    .padding(16)
    .borderRadius(8)
    .backgroundColor($r('app.color.chrome_toolbar'))
    .shadow({ radius: 16, color: '#66000000', offsetY: 4 })
  }
}
