export interface InitOpts {
    url: string;
    resourceDir: string,
    commandlineArgs: string,
}

export const loadURL: (url: string) => void;
export const goBack: () => void;
export const goForward: () => void;
export const registerURLcallback: (callback: (url: string) => void) => void;
export const registerTerminateCallback: (callback: () => void) => void;
export const registerPromptToastCallback: (callback: (msg: string) => void) => void;
export const focusWindow:(windowId: number) => void;
export const closeWindow:(windowId: number) => void;
export const initServo:(options: InitOpts) => void;
export const onBackground: () => void;
/** Harmony chrome engine kind: "Servo" | "ArkWeb". */
export const notifyEngineKind: (kind: string) => void;
/** Product profile paths under filesDir (AI models + translation packs). */
export const notifyProductPaths: (productRoot: string, aiModels: string, translationPacks: string) => void;
