/**
 * Chrome layout tokens for HUAWEI MatePad Edge (QXS-W00).
 *
 * Physical reference: 14.2" OLED, 3120×2080, 264 PPI, 3:2, P3 / 1.07B colors.
 * ArkUI uses vp; at ~264 PPI the landscape canvas is roughly 1890×1260 vp.
 * Metrics follow the current window so tab strip, toolbar, and omnibox
 * stay usable in fullscreen, split, and freeform sizes.
 */

export interface MatePadEdgeDisplayInfo {
  model: string;
  name: string;
  diagonalInches: number;
  physicalWidthPx: number;
  physicalHeightPx: number;
  ppi: number;
  aspectW: number;
  aspectH: number;
  /** Approximate landscape width in vp (px / (ppi/160)). */
  landscapeWidthVp: number;
  /** Approximate landscape height in vp. */
  landscapeHeightVp: number;
  /** Shortest side ≥ this → tablet chrome. */
  tabletShortSideVp: number;
}

export const MatePadEdgeDisplay: MatePadEdgeDisplayInfo = {
  model: 'QXS-W00',
  name: 'HUAWEI MatePad Edge',
  diagonalInches: 14.2,
  physicalWidthPx: 3120,
  physicalHeightPx: 2080,
  ppi: 264,
  aspectW: 3,
  aspectH: 2,
  landscapeWidthVp: 1891,
  landscapeHeightVp: 1261,
  tabletShortSideVp: 720,
};

export class ChromeMetrics {
  readonly isTablet: boolean;
  readonly isLandscape: boolean;
  readonly isCompact: boolean;
  readonly isNarrow: boolean;
  readonly widthVp: number;
  readonly heightVp: number;

  readonly tabStripHeight: number;
  readonly toolbarHeight: number;
  readonly separatorHeight: number;
  readonly tabWidth: number;
  readonly tabMinWidth: number;
  readonly tabHeight: number;
  readonly tabRadius: number;
  readonly navButtonSize: number;
  readonly navButtonFont: number;
  readonly navButtonRadius: number;
  readonly newTabButtonSize: number;
  readonly closeTabSize: number;
  readonly omniboxHeight: number;
  readonly omniboxFont: number;
  readonly omniboxRadius: number;
  readonly engineBadgeHeight: number;
  readonly engineBadgeFont: number;
  readonly tabTitleFont: number;
  readonly chromePadH: number;
  readonly chromePadV: number;
  readonly tabListSpace: number;

  constructor(widthVp: number, heightVp: number) {
    this.widthVp = widthVp;
    this.heightVp = heightVp;
    this.isLandscape = widthVp >= heightVp;
    const shortSide = Math.min(widthVp, heightVp);
    this.isTablet = shortSide >= MatePadEdgeDisplay.tabletShortSideVp ||
      this.nearMatePadPhysical(widthVp, heightVp);
    this.isNarrow = widthVp < 640;
    this.isCompact = widthVp < 900 || shortSide < 640;

    if (this.isNarrow) {
      this.tabStripHeight = 42;
      this.toolbarHeight = 48;
      this.separatorHeight = 1;
      this.tabWidth = 148;
      this.tabMinWidth = 64;
      this.tabHeight = 34;
      this.tabRadius = 5;
      this.navButtonSize = 36;
      this.navButtonFont = 18;
      this.navButtonRadius = 6;
      this.newTabButtonSize = 32;
      this.closeTabSize = 22;
      this.omniboxHeight = 34;
      this.omniboxFont = 15;
      this.omniboxRadius = 6;
      this.engineBadgeHeight = 32;
      this.engineBadgeFont = 12;
      this.tabTitleFont = 13;
      this.chromePadH = 6;
      this.chromePadV = 4;
      this.tabListSpace = 3;
    } else if (this.isCompact) {
      this.tabStripHeight = 46;
      this.toolbarHeight = 52;
      this.separatorHeight = 1;
      this.tabWidth = 176;
      this.tabMinWidth = 80;
      this.tabHeight = 36;
      this.tabRadius = 5;
      this.navButtonSize = 40;
      this.navButtonFont = 20;
      this.navButtonRadius = 6;
      this.newTabButtonSize = 34;
      this.closeTabSize = 24;
      this.omniboxHeight = 38;
      this.omniboxFont = 16;
      this.omniboxRadius = 6;
      this.engineBadgeHeight = 34;
      this.engineBadgeFont = 13;
      this.tabTitleFont = 14;
      this.chromePadH = 8;
      this.chromePadV = 5;
      this.tabListSpace = 4;
    } else {
      this.tabStripHeight = 48;
      this.toolbarHeight = 52;
      this.separatorHeight = 1;
      this.tabWidth = this.isLandscape ? 220 : 188;
      this.tabMinWidth = 96;
      this.tabHeight = 36;
      this.tabRadius = 5;
      this.navButtonSize = 40;
      this.navButtonFont = 20;
      this.navButtonRadius = 6;
      this.newTabButtonSize = 34;
      this.closeTabSize = 24;
      this.omniboxHeight = 36;
      this.omniboxFont = 16;
      this.omniboxRadius = 6;
      this.engineBadgeHeight = 32;
      this.engineBadgeFont = 13;
      this.tabTitleFont = 14;
      this.chromePadH = this.isLandscape ? 10 : 8;
      this.chromePadV = 6;
      this.tabListSpace = 4;
    }
  }

  private nearMatePadPhysical(widthVp: number, heightVp: number): boolean {
    const longSide = Math.max(widthVp, heightVp);
    // MatePad Edge landscape ~1890 vp; allow foldables / DPI variance.
    return longSide >= 1600 && longSide <= 2200;
  }

  static fromWindow(widthVp: number, heightVp: number): ChromeMetrics {
    const w = widthVp > 0 ? widthVp : MatePadEdgeDisplay.landscapeWidthVp;
    const h = heightVp > 0 ? heightVp : MatePadEdgeDisplay.landscapeHeightVp;
    return new ChromeMetrics(w, h);
  }
}
