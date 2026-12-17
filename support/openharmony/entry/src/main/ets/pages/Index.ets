import { BusinessError } from '@ohos.base';
import display from '@ohos.display';
import servoshell from 'libservoshell.so';
import { ChromeMetrics } from '../common/ChromeMetrics';
import {
  EngineKindName,
  engineBadgeLabel,
  isArkWeb,
  isServo,
  nextEngine
} from '../common/EngineKind';
import { ArkWebSessionStore, TabEngineMap } from '../engine/ArkWebSession';

@Entry({ useSharedStorage: true })
@Component
struct Index {
  @State urlToLoad: string = ""
  @State committedUrl: string = ""
  @State omniboxFocused: boolean = false
  @State tablist: Array<number> = [0];
  @State currentId: number = 0;
  @State currentEngine: EngineKindName = 'Servo';
  @State engineBadge: string = 'Servo';
  @State metrics: ChromeMetrics = ChromeMetrics.fromWindow(0, 0);
  private nextTabId: number = 1;
  private tabEngines: TabEngineMap = new TabEngineMap();
  private arkSessions: ArkWebSessionStore = new ArkWebSessionStore();

  private refreshMetrics(widthVp?: number, heightVp?: number): void {
    let w = widthVp ?? 0;
    let h = heightVp ?? 0;
    if (w <= 0 || h <= 0) {
      try {
        const d = display.getDefaultDisplaySync();
        // densityDPI → scale; width/height are physical px on OHOS display API.
        const scale = d.densityDPI > 0 ? (d.densityDPI / 160) : (264 / 160);
        w = d.width / scale;
        h = d.height / scale;
      } catch (_e) {
        w = 1891;
        h = 1261;
      }
    }
    this.metrics = ChromeMetrics.fromWindow(w, h);
  }

  private locationToUrl(raw: string): string {
    const request = raw.trim()
    if (request.length === 0) {
      return ""
    }
    if (request.includes("://") || request.startsWith("servo:") || request.startsWith("about:") ||
      request.startsWith("data:") || request.startsWith("file:")) {
      return request
    }
    if (request.startsWith("/")) {
      return "file://" + request
    }
    if (!request.includes(" ") &&
      (request.includes(".") || request === "localhost" || request.startsWith("localhost:"))) {
      return "https://" + request
    }
    return "https://duckduckgo.com/html/?q=" + encodeURIComponent(request)
  }

  private notifyNativeEngine(kind: EngineKindName): void {
    try {
      servoshell.notifyEngineKind(kind);
    } catch (e) {
      console.warn(`notifyEngineKind failed: ${String(e)}`);
    }
  }

  private refreshEngineChrome(): void {
    this.currentEngine = this.tabEngines.get(this.currentId);
    this.engineBadge = engineBadgeLabel(this.currentEngine);
    this.notifyNativeEngine(this.currentEngine);
  }

  private activeArkSession() {
    return this.arkSessions.getOrCreate(this.currentId);
  }

  private submitLocation(): void {
    const target = this.locationToUrl(this.urlToLoad)
    if (target.length === 0) {
      return
    }
    this.urlToLoad = target
    this.committedUrl = target
    if (isArkWeb(this.currentEngine)) {
      this.activeArkSession().load(target);
    } else {
      servoshell.loadURL(target)
    }
  }

  private reload(): void {
    const target = this.committedUrl.length > 0 ? this.committedUrl : this.urlToLoad
    if (isArkWeb(this.currentEngine)) {
      this.activeArkSession().reload();
      return;
    }
    if (target.length > 0) {
      servoshell.loadURL(target)
    }
  }

  private navigateBack(): void {
    if (isArkWeb(this.currentEngine)) {
      this.activeArkSession().goBack();
      return;
    }
    servoshell.goBack();
  }

  private navigateForward(): void {
    if (isArkWeb(this.currentEngine)) {
      this.activeArkSession().goForward();
      return;
    }
    servoshell.goForward();
  }

  private cycleEngine(): void {
    const next = nextEngine(this.currentEngine);
    const url = this.committedUrl.length > 0 ? this.committedUrl : this.urlToLoad;
    this.tabEngines.set(this.currentId, next);
    this.refreshEngineChrome();

    if (isArkWeb(next)) {
      if (url.length > 0) {
        this.activeArkSession().load(url);
      }
    } else if (url.length > 0) {
      servoshell.loadURL(url);
      servoshell.focusWindow(this.currentId);
    }
  }

  private closeTab(id: number): void {
    const index = this.tablist.indexOf(id)
    if (index < 0 || this.tablist.length <= 1) {
      return
    }
    const wasActive = this.currentId === id
    this.tablist.splice(index, 1)
    this.tabEngines.remove(id);
    this.arkSessions.remove(id);
    if (wasActive) {
      const nextIndex = index < this.tablist.length ? index : this.tablist.length - 1
      this.currentId = this.tablist[nextIndex]
      this.refreshEngineChrome();
      if (isServo(this.currentEngine)) {
        servoshell.focusWindow(this.currentId)
      }
    }
    servoshell.closeWindow(id)
  }

  private openTab(): void {
    const newId = this.nextTabId++
    this.tablist.push(newId)
    this.tabEngines.set(newId, 'Servo');
    this.currentId = newId
    this.refreshEngineChrome();
  }

  @Builder
  navButton(label: ResourceStr, a11y: Resource, which: number) {
    Button(label)
      .type(ButtonType.Normal)
      .fontSize(this.metrics.navButtonFont)
      .fontColor($r('app.color.chrome_icon'))
      .fontWeight(FontWeight.Medium)
      .width(this.metrics.navButtonSize)
      .height(this.metrics.navButtonSize)
      .borderRadius(this.metrics.navButtonSize / 2)
      .backgroundColor(Color.Transparent)
      .margin({ right: 4 })
      .accessibilityText(a11y)
      .onClick(() => {
        if (which === 0) {
          this.onBackPress()
        } else if (which === 1) {
          this.navigateForward()
        } else {
          this.reload()
        }
      })
  }

  @Builder
  tabBuilder(id: number) {
    Row() {
      Text($r('app.string.tab_title'))
        .fontSize(this.metrics.tabTitleFont)
        .fontColor(this.currentId === id ? $r('app.color.chrome_text') : $r('app.color.chrome_icon'))
        .maxLines(1)
        .textOverflow({ overflow: TextOverflow.Ellipsis })
        .layoutWeight(1)
        .margin({ left: 14, right: 4 })
      if (this.tablist.length > 1) {
        Button($r('app.string.btn_close_tab'))
          .type(ButtonType.Normal)
          .fontSize(this.metrics.tabTitleFont + 1)
          .fontColor($r('app.color.chrome_icon'))
          .fontWeight(FontWeight.Medium)
          .width(this.metrics.closeTabSize)
          .height(this.metrics.closeTabSize)
          .borderRadius(this.metrics.closeTabSize / 2)
          .backgroundColor(Color.Transparent)
          .margin({ right: 8 })
          .accessibilityText($r('app.string.a11y_close_tab'))
          .onClick(() => {
            this.closeTab(id)
          })
      }
    }
    .width(this.metrics.tabWidth)
    .height(this.metrics.tabHeight)
    .backgroundColor(this.currentId === id ? $r('app.color.chrome_toolbar') : Color.Transparent)
    .borderRadius({ topLeft: 12, topRight: 12, bottomLeft: 0, bottomRight: 0 })
    .alignItems(VerticalAlign.Center)
    .onClick(() => {
      this.currentId = id
      this.refreshEngineChrome();
      if (isServo(this.currentEngine)) {
        servoshell.focusWindow(id)
      }
    })
  }

  aboutToAppear(): void {
    console.info("aboutToAppear - registering callbacks!")
    this.refreshMetrics();
    this.tabEngines.set(0, 'Servo');
    this.refreshEngineChrome();
    servoshell.registerURLcallback((new_url: string) => {
      console.info('New URL from native: ', new_url)
      // Only mirror Servo URL callbacks into the omnibox when Servo is active.
      if (isServo(this.tabEngines.get(this.currentId))) {
        this.urlToLoad = new_url
        this.committedUrl = new_url
      }
    })
    const promptAction = this.getUIContext().getPromptAction();
    servoshell.registerPromptToastCallback((msg: string) => {
      try {
        promptAction.showToast({
          message: msg,
          duration: 2000
        });
      } catch (error) {
        let err = error as BusinessError;
        console.warn(`showToast failed with error code ${err.code}, message: ${err.message}`);
      }
    })
  }

  onBackPress(): boolean {
    this.navigateBack();
    return true;
  }

  build() {
    Flex({ direction: FlexDirection.Column }) {
      Row() {
        List({ space: this.metrics.tabListSpace }) {
          ForEach(this.tablist, (item: number) => {
            ListItem() {
              this.tabBuilder(item)
            }
            .backgroundColor(Color.Transparent)
          }, (item: number) => String(item))
        }
        .listDirection(Axis.Horizontal)
        .scrollBar(BarState.Off)
        .height(this.metrics.tabStripHeight)
        .layoutWeight(1)

        Button($r('app.string.btn_new_tab'))
          .type(ButtonType.Normal)
          .fontSize(this.metrics.navButtonFont + 2)
          .fontColor($r('app.color.chrome_icon'))
          .fontWeight(FontWeight.Medium)
          .width(this.metrics.newTabButtonSize)
          .height(this.metrics.newTabButtonSize)
          .borderRadius(this.metrics.newTabButtonSize / 2)
          .backgroundColor(Color.Transparent)
          .margin({ left: 6, right: 6, bottom: 4 })
          .accessibilityText($r('app.string.a11y_new_tab'))
          .onClick(() => {
            this.openTab()
          })
      }
      .width('100%')
      .height(this.metrics.tabStripHeight)
      .padding({ left: this.metrics.chromePadH, top: this.metrics.chromePadV })
      .backgroundColor($r('app.color.chrome_tab_strip'))
      .alignItems(VerticalAlign.Bottom)

      Row() {
        this.navButton($r('app.string.btn_back'), $r('app.string.a11y_back'), 0)
        this.navButton($r('app.string.btn_forward'), $r('app.string.a11y_forward'), 1)
        this.navButton($r('app.string.btn_reload'), $r('app.string.a11y_reload'), 2)

        Button(this.engineBadge)
          .type(ButtonType.Normal)
          .fontSize(this.metrics.engineBadgeFont)
          .fontColor($r('app.color.chrome_text'))
          .fontWeight(FontWeight.Medium)
          .height(this.metrics.engineBadgeHeight)
          .padding({ left: 12, right: 12 })
          .borderRadius(this.metrics.engineBadgeHeight / 2)
          .backgroundColor($r('app.color.chrome_accent_soft'))
          .margin({ right: 8 })
          .accessibilityText($r('app.string.a11y_cycle_engine'))
          .onClick(() => {
            this.cycleEngine()
          })

        TextInput({ placeholder: $r('app.string.url_placeholder'), text: $$this.urlToLoad })
          .type(InputType.Normal)
          .height(this.metrics.omniboxHeight)
          .layoutWeight(1)
          .margin({ left: 2 })
          .borderRadius(this.metrics.omniboxRadius)
          .backgroundColor(this.omniboxFocused ? $r('app.color.chrome_omnibox_focus') : $r('app.color.chrome_omnibox'))
          .border({
            width: this.omniboxFocused ? 2 : 0,
            color: this.omniboxFocused ? $r('app.color.chrome_accent') : Color.Transparent
          })
          .padding({ left: 18, right: 14 })
          .fontSize(this.metrics.omniboxFont)
          .fontColor($r('app.color.chrome_text'))
          .placeholderColor($r('app.color.chrome_icon'))
          .onFocus(() => {
            this.omniboxFocused = true
          })
          .onBlur(() => {
            this.omniboxFocused = false
          })
          .onChange((value: string) => {
            this.urlToLoad = value
          })
          .onSubmit(() => {
            this.submitLocation()
          })
      }
      .width('100%')
      .height(this.metrics.toolbarHeight)
      .padding({ left: this.metrics.chromePadH - 2, right: this.metrics.chromePadH })
      .backgroundColor($r('app.color.chrome_toolbar'))
      .alignItems(VerticalAlign.Center)

      Row()
        .width('100%')
        .height(this.metrics.separatorHeight)
        .backgroundColor($r('app.color.chrome_separator'))

      Stack() {
        ForEach(this.tablist, (item: number) => {
          XComponent({ id: 'servo-window-' + item, type: XComponentType.SURFACE, libraryname: 'servoshell' })
            .width('100%')
            .height('100%')
            .visibility(
              (this.currentId === item && isServo(this.currentEngine)) ?
                Visibility.Visible :
                Visibility.Hidden
            )
            .focusable(true)
            .focusOnTouch(true)
        }, (item: number) => 'servo-' + String(item))

        ForEach(this.tablist, (item: number) => {
          Web({
            src: this.arkSessions.getOrCreate(item).url.length > 0 ?
              this.arkSessions.getOrCreate(item).url :
              'about:blank',
            controller: this.arkSessions.getOrCreate(item).controller
          })
            .width('100%')
            .height('100%')
            .visibility(
              (this.currentId === item && isArkWeb(this.currentEngine)) ?
                Visibility.Visible :
                Visibility.Hidden
            )
            .onPageBegin((event) => {
              if (event && this.currentId === item && isArkWeb(this.currentEngine)) {
                this.urlToLoad = event.url;
              }
            })
            .onPageEnd((event) => {
              if (event && this.currentId === item && isArkWeb(this.currentEngine)) {
                this.urlToLoad = event.url;
                this.committedUrl = event.url;
                this.arkSessions.getOrCreate(item).url = event.url;
                this.arkSessions.getOrCreate(item).syncHistory();
              }
            })
            .onErrorReceive((_event) => {
              // Keep browsing usable; toast path already registered for Servo prompts.
            })
        }, (item: number) => 'arkweb-' + String(item))
      }
      .layoutWeight(1)
      .width('100%')
      .backgroundColor($r('app.color.chrome_content'))
    }
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.chrome_toolbar'))
    .onAreaChange((_oldValue: Area, newValue: Area) => {
      const w = Number(newValue.width);
      const h = Number(newValue.height);
      if (w > 0 && h > 0) {
        this.refreshMetrics(w, h);
      }
    })
  }
}
