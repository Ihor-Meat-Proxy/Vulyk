import { isApplePlatform } from './platform'

/** True when Ctrl/Cmd+K should open the command palette. */
export function shouldOpenCommandPalette(
  e: Pick<
    KeyboardEvent,
    'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'repeat'
  >,
  apple = isApplePlatform(),
): boolean {
  if (e.repeat) return false
  if (e.key !== 'k' && e.key !== 'K') return false
  if (e.altKey || e.shiftKey) return false
  if (apple) return Boolean(e.metaKey) && !e.ctrlKey
  return Boolean(e.ctrlKey) && !e.metaKey
}
