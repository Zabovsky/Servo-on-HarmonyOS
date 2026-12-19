import { EngineKindName } from './EngineKind';
import { isNewTabUrl } from './NewTabPage';

/**
 * Hosts where Servo currently paints a shell or a blank page on MatePad.
 * Harmony falls back to ArkWeb unless the user locked an engine for that host.
 */
const ARKWEB_HOST_HINTS: string[] = [
  'youtube.com',
  'youtu.be',
  'youtube-nocookie.com',
  'twitch.tv',
  'netflix.com'
];

export function hostOfUrl(url: string): string {
  const trimmed = url.trim();
  if (trimmed.length === 0 || isNewTabUrl(trimmed)) {
    return '';
  }
  const noScheme = trimmed.replace(/^[a-zA-Z][a-zA-Z0-9+.-]*:\/\//, '');
  return noScheme.split('/')[0].split('?')[0].split('#')[0].split(':')[0].toLowerCase();
}

function hostMatches(host: string, hint: string): boolean {
  return host === hint || host.endsWith('.' + hint);
}

export function hintedEngineForUrl(url: string): EngineKindName | null {
  const host = hostOfUrl(url);
  if (host.length === 0) {
    return null;
  }
  for (let i = 0; i < ARKWEB_HOST_HINTS.length; i++) {
    if (hostMatches(host, ARKWEB_HOST_HINTS[i])) {
      return 'ArkWeb';
    }
  }
  return null;
}
