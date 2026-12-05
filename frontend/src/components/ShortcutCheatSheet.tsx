import { useI18n } from '../i18n'
import { modKeyLabel } from '../platform'
import { TestIds, testIdProps } from '../testing'
import { Dialog } from './Dialog'

export type ShortcutCheatSheetProps = {
  open: boolean
  onClose: () => void
}

type Row = { keys: string; labelKey: string }

const ROWS: Row[] = [
  { keys: '?', labelKey: 'shortcuts.openCheatSheet' },
  { keys: '{mod}+K', labelKey: 'shortcuts.commandPalette' },
  { keys: 'Backspace', labelKey: 'shortcuts.back' },
  // Placeholders for #516 / #528 (run detail + execution result keys).
  { keys: 'P', labelKey: 'shortcuts.resultPass' },
  { keys: 'F', labelKey: 'shortcuts.resultFail' },
  { keys: 'B', labelKey: 'shortcuts.resultBlocked' },
  { keys: 'S', labelKey: 'shortcuts.resultSkip' },
]

export function ShortcutCheatSheet({ open, onClose }: ShortcutCheatSheetProps) {
  const { t } = useI18n()
  const mod = modKeyLabel()

  return (
    <Dialog
      open={open}
      title={t('shortcuts.title')}
      description={t('shortcuts.description')}
      onClose={onClose}
      className="shortcut-cheat-sheet"
      panelTestId={TestIds.shortcutCheatSheet}
      footer={
        <button
          type="button"
          className="btn secondary"
          onClick={onClose}
          {...testIdProps(TestIds.shortcutCheatSheetClose)}
        >
          {t('nav.close')}
        </button>
      }
    >
      <ul
        className="shortcut-cheat-sheet-list"
        {...testIdProps(TestIds.shortcutCheatSheetList)}
      >
        {ROWS.map((row) => (
          <li key={row.labelKey} className="shortcut-cheat-sheet-row">
            <span className="shortcut-cheat-sheet-label">
              {t(row.labelKey)}
            </span>
            <kbd className="shortcut-hint">
              {row.keys.replace('{mod}', mod)}
            </kbd>
          </li>
        ))}
      </ul>
    </Dialog>
  )
}
