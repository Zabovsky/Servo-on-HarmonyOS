/**
 * Product engine identifiers for the Harmony chrome.
 * Keep string values aligned with browser/engine-api EngineKind::as_str / parse.
 */
export type EngineKindName = 'Servo' | 'ArkWeb';

export function isServo(kind: EngineKindName): boolean {
  return kind === 'Servo';
}

export function isArkWeb(kind: EngineKindName): boolean {
  return kind === 'ArkWeb';
}

export function nextEngine(kind: EngineKindName): EngineKindName {
  return kind === 'Servo' ? 'ArkWeb' : 'Servo';
}

export function parseEngineKind(raw: string): EngineKindName {
  const key = raw.trim().toLowerCase();
  if (key === 'arkweb' || key === 'ark') {
    return 'ArkWeb';
  }
  return 'Servo';
}

export function engineBadgeLabel(kind: EngineKindName): string {
  return kind;
}
