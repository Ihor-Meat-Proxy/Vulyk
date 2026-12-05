import { useEffect, useMemo, useRef, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'
import { Dialog } from './Dialog'

export type CommandPaletteItem = {
  id: string
  label: string
  path: string
}

export type CommandPaletteProps = {
  open: boolean
  onClose: () => void
  items: CommandPaletteItem[]
}

export function CommandPalette({ open, onClose, items }: CommandPaletteProps) {
  const { t } = useI18n()
  const navigate = useNavigate()
  const inputRef = useRef<HTMLInputElement>(null)
  const [query, setQuery] = useState('')
  const [active, setActive] = useState(0)

  useEffect(() => {
    if (!open) return
    setQuery('')
    setActive(0)
  }, [open])

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    if (!q) return items
    return items.filter((item) => item.label.toLowerCase().includes(q))
  }, [items, query])

  useEffect(() => {
    setActive((i) =>
      filtered.length === 0 ? 0 : Math.min(i, filtered.length - 1),
    )
  }, [filtered])

  const runItem = (item: CommandPaletteItem) => {
    onClose()
    navigate(item.path)
  }

  return (
    <Dialog
      open={open}
      title={t('commandPalette.title')}
      description={t('commandPalette.description')}
      onClose={onClose}
      className="command-palette"
      panelTestId={TestIds.commandPalette}
      initialFocusRef={inputRef}
    >
      <label className="command-palette-search-label">
        <span className="sr-only">{t('commandPalette.search')}</span>
        <input
          ref={inputRef}
          type="search"
          className="command-palette-search"
          value={query}
          placeholder={t('commandPalette.searchPlaceholder')}
          autoComplete="off"
          onChange={(e) => {
            setQuery(e.target.value)
            setActive(0)
          }}
          onKeyDown={(e) => {
            if (e.key === 'ArrowDown') {
              e.preventDefault()
              if (filtered.length === 0) return
              setActive((i) => (i + 1) % filtered.length)
              return
            }
            if (e.key === 'ArrowUp') {
              e.preventDefault()
              if (filtered.length === 0) return
              setActive((i) => (i - 1 + filtered.length) % filtered.length)
              return
            }
            if (e.key === 'Enter') {
              e.preventDefault()
              const item = filtered[active]
              if (item) runItem(item)
            }
          }}
          {...testIdProps(TestIds.commandPaletteSearch)}
        />
      </label>
      <ul
        className="command-palette-list"
        role="listbox"
        aria-label={t('commandPalette.results')}
        {...testIdProps(TestIds.commandPaletteList)}
      >
        {filtered.length === 0 ? (
          <li className="command-palette-empty muted">
            {t('commandPalette.empty')}
          </li>
        ) : (
          filtered.map((item, index) => (
            <li key={item.id}>
              <button
                type="button"
                role="option"
                aria-selected={index === active}
                className={
                  index === active
                    ? 'command-palette-item active'
                    : 'command-palette-item'
                }
                onMouseEnter={() => setActive(index)}
                onClick={() => runItem(item)}
                {...testIdProps(TestIds.commandPaletteItem)}
                data-command-id={item.id}
              >
                {item.label}
              </button>
            </li>
          ))
        )}
      </ul>
    </Dialog>
  )
}
