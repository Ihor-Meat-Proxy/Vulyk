import { isTextInputTarget } from './platform'

/** True when `?` should open the shortcut cheat sheet (not while typing). */
export function shouldOpenShortcutCheatSheet(
  e: Pick<
    KeyboardEvent,
    'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'repeat'
  > & {
    target: EventTarget | null
  },
): boolean {
  if (e.repeat) return false
  if (e.key !== '?') return false
  if (e.metaKey || e.ctrlKey || e.altKey) return false
  if (isTextInputTarget(e.target)) return false
  return true
}
