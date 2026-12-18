/**
 * Chrome layout tokens for HUAWEI MatePad Edge (QXS-W00).
 *
 * Physical reference: 14.2" OLED, 3120×2080, 264 PPI, 3:2, P3 / 1.07B colors.
 * ArkUI uses vp; at ~264 PPI the landscape canvas is roughly 1890×1260 vp.
 * Metrics stay tablet-first and scale down only for narrow (phone) windows.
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
  readonly widthVp: number;
  readonly heightVp: number;

  readonly tabStripHeight: number;
  readonly toolbarHeight: number;
  readonly separatorHeight: number;
  readonly tabWidth: number;
  readonly tabHeight: number;
  readonly navButtonSize: number;
  readonly navButtonFont: number;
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

    if (this.isTablet) {
      // Sized for ~14" arm's-length use on 3120×2080 / 3:2.
      this.tabStripHeight = 48;
      this.toolbarHeight = 56;
      this.separatorHeight = 1;
      this.tabWidth = this.isLandscape ? 240 : 200;
      this.tabHeight = 40;
      this.navButtonSize = 44;
      this.navButtonFont = 20;
      this.newTabButtonSize = 36;
      this.closeTabSize = 32;
      this.omniboxHeight = 44;
      this.omniboxFont = 16;
      this.omniboxRadius = 22;
      this.engineBadgeHeight = 36;
      this.engineBadgeFont = 12;
      this.tabTitleFont = 14;
      this.chromePadH = this.isLandscape ? 20 : 14;
      this.chromePadV = 8;
      this.tabListSpace = 4;
    } else {
      this.tabStripHeight = 40;
      this.toolbarHeight = 52;
      this.separatorHeight = 1;
      this.tabWidth = 180;
      this.tabHeight = 34;
      this.navButtonSize = 36;
      this.navButtonFont = 18;
      this.newTabButtonSize = 32;
      this.closeTabSize = 22;
      this.omniboxHeight = 36;
      this.omniboxFont = 15;
      this.omniboxRadius = 18;
      this.engineBadgeHeight = 32;
      this.engineBadgeFont = 11;
      this.tabTitleFont = 13;
      this.chromePadH = 8;
      this.chromePadV = 6;
      this.tabListSpace = 2;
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
