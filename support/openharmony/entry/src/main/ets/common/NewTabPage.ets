/** Shared new-tab helpers for Servo (`servo:newtab`) and ArkWeb (`$rawfile`). */

export const NEW_TAB_URL: string = 'servo:newtab';

export function isNewTabUrl(url: string): boolean {
  if (url.length === 0 || url === 'about:blank') {
    return true;
  }
  if (url.startsWith('servo:newtab') || url.indexOf('nighttab/') >= 0) {
    return true;
  }
  // ArkWeb rawfile loads of the bundled start page.
  if (url.indexOf('rawfile') >= 0 && url.indexOf('newtab.html') >= 0) {
    return true;
  }
  return false;
}
