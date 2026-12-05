import { useEffect, useMemo, useRef, useState } from 'react'
import { api, type Suite, type TestCase } from '../api'
import { useI18n } from '../i18n'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'

export type PickedCase = { id: string; key: string; title: string }

type Props = {
  projectId: string
  selected: PickedCase[]
  onChange: (next: PickedCase[]) => void
  /** Root test id when multiple pickers share a page (defaults to casePicker). */
  rootTestId?: string
}

type SuiteNode = Suite & { children: SuiteNode[] }

type PickerTestIds = {
  chips: string
  chip: string
  search: string
  truncated: string
  folders: string
  allFolders: string
  folder: string
  list: string
  item: string
  empty: string
  emptyCta: string
}

function buildTree(suites: Suite[]): SuiteNode[] {
  const map = new Map<string, SuiteNode>()
  suites.forEach((s) => map.set(s.id, { ...s, children: [] }))
  const roots: SuiteNode[] = []
  map.forEach((node) => {
    if (node.parent_id && map.has(node.parent_id)) {
      map.get(node.parent_id)!.children.push(node)
    } else {
      roots.push(node)
    }
  })
  return roots
}

function pickerTestIds(rootTestId: string): PickerTestIds {
  if (rootTestId === TestIds.casePicker) {
    return {
      chips: TestIds.casePickerChips,
      chip: TestIds.casePickerChip,
      search: TestIds.casePickerSearchInput,
      truncated: TestIds.casePickerTruncatedNotice,
      folders: TestIds.casePickerFolders,
      allFolders: TestIds.casePickerAllFolders,
      folder: TestIds.casePickerFolder,
      list: TestIds.casePickerList,
      item: TestIds.casePickerItem,
      empty: TestIds.casePickerEmpty,
      emptyCta: TestIds.casePickerEmptyCta,
    }
  }
  return {
    chips: `${rootTestId}-chips`,
    chip: `${rootTestId}-chip`,
    search: `${rootTestId}-search`,
    truncated: `${rootTestId}-truncated`,
    folders: `${rootTestId}-folders`,
    allFolders: `${rootTestId}-all-folders`,
    folder: `${rootTestId}-folder`,
    list: `${rootTestId}-list`,
    item: `${rootTestId}-item`,
    empty: `${rootTestId}-empty`,
    emptyCta: `${rootTestId}-empty-cta`,
  }
}

/** Soft cap for the in-memory picker list (matches previous silent limit). */
export const CASE_PICKER_LIMIT = 500

export function CasePicker({
  projectId,
  selected,
  onChange,
  rootTestId = TestIds.casePicker,
}: Props) {
  const { t } = useI18n()
  const ids = useMemo(() => pickerTestIds(rootTestId), [rootTestId])
  const searchRef = useRef<HTMLInputElement>(null)
  const [suites, setSuites] = useState<Suite[]>([])
  const [cases, setCases] = useState<TestCase[]>([])
  const [caseTotal, setCaseTotal] = useState(0)
  const [search, setSearch] = useState('')
  const [activeSuite, setActiveSuite] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)

  const focusCasePicker = () => {
    const el = searchRef.current
    if (!el) return
    el.scrollIntoView({ block: 'nearest' })
    el.focus()
  }

  useEffect(() => {
    let cancelled = false
    setLoading(true)
    void (async () => {
      try {
        const [s, page] = await Promise.all([
          api.listSuites(projectId),
          api.listCases(projectId, { limit: CASE_PICKER_LIMIT }),
        ])
        if (cancelled) return
        setSuites(s)
        setCases(page.items)
        setCaseTotal(page.total)
        setError(null)
      } catch (err) {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : String(err))
        }
      } finally {
        if (!cancelled) setLoading(false)
      }
    })()
    return () => {
      cancelled = true
    }
  }, [projectId])

  const truncated = caseTotal > cases.length

  const tree = useMemo(() => buildTree(suites), [suites])
  const selectedIds = useMemo(
    () => new Set(selected.map((c) => c.id)),
    [selected],
  )

  const visibleCases = useMemo(() => {
    const q = search.trim().toLowerCase()
    return cases.filter((c) => {
      if (activeSuite && c.suite_id !== activeSuite) return false
      if (!q) return true
      return (
        c.key.toLowerCase().includes(q) ||
        c.title.toLowerCase().includes(q) ||
        c.description.toLowerCase().includes(q)
      )
    })
  }, [cases, search, activeSuite])

  const toggle = (c: TestCase) => {
    if (selectedIds.has(c.id)) {
      onChange(selected.filter((x) => x.id !== c.id))
    } else {
      onChange([...selected, { id: c.id, key: c.key, title: c.title }])
    }
  }

  const selectFolder = (suiteId: string) => {
    const inFolder = cases.filter((c) => c.suite_id === suiteId)
    const next = new Map(selected.map((c) => [c.id, c]))
    for (const c of inFolder) {
      next.set(c.id, { id: c.id, key: c.key, title: c.title })
    }
    onChange([...next.values()])
  }

  const removeChip = (id: string) => {
    onChange(selected.filter((c) => c.id !== id))
  }

  const folderLabel = (node: SuiteNode) => {
    const name = node.name?.trim()
    return name || t('generate.untitledFolder')
  }

  const renderNode = (node: SuiteNode, depth: number, index: number) => {
    const label = folderLabel(node)
    const selectedFolder = activeSuite === node.id
    return (
      <li key={node.id} style={{ marginLeft: depth * 12 }}>
        <div className="picker-folder-row">
          <button
            type="button"
            className={selectedFolder ? 'linkish active' : 'linkish'}
            onClick={() =>
              setActiveSuite((cur) => (cur === node.id ? null : node.id))
            }
            aria-pressed={selectedFolder}
            aria-label={t('a11y.filterFolder', { folder: label })}
            {...listItemProps(ids.folder, {
              entityId: node.id,
              index,
              depth,
            })}
          >
            {label}
            {typeof node.case_count === 'number' ? ` (${node.case_count})` : ''}
          </button>
          <button
            type="button"
            className="btn secondary tiny"
            onClick={() => selectFolder(node.id)}
            title={t('generate.selectFolder')}
            aria-label={t('a11y.selectAllInFolder', { folder: label })}
            {...listChildProps(ids.folder, 'select')}
          >
            {t('generate.selectFolder')}
          </button>
        </div>
        {node.children.length > 0 && (
          <ul className="plain-list picker-tree">
            {node.children.map((ch, childIndex) =>
              renderNode(ch, depth + 1, childIndex),
            )}
          </ul>
        )}
      </li>
    )
  }

  const chips = selected.filter((c) => c.id && (c.key || c.title).trim())

  return (
    <div className="case-picker" {...testIdProps(rootTestId)}>
      <div
        className="case-picker-chips"
        role="group"
        aria-label={t('a11y.casePickerSelected')}
        aria-live="polite"
        {...testIdProps(ids.chips)}
      >
        {chips.length === 0 ? (
          <>
            <span className="muted">{t('generate.noCasesSelected')}</span>
            <button
              type="button"
              className="btn secondary tiny"
              onClick={focusCasePicker}
              {...testIdProps(ids.emptyCta)}
            >
              {t('generate.selectCasesCta')}
            </button>
          </>
        ) : (
          chips.map((c, index) => {
            const chipLabel = c.key || c.title
            return (
              <button
                key={c.id}
                type="button"
                className="chip"
                onClick={() => removeChip(c.id)}
                title={c.title}
                aria-label={t('a11y.removeSelectedCase', { key: chipLabel })}
                {...listItemProps(ids.chip, {
                  entityId: c.id,
                  entityKey: c.key,
                  index,
                })}
              >
                <span className="badge">{chipLabel}</span>
                <span aria-hidden="true"> ×</span>
              </button>
            )
          })
        )}
      </div>

      <label className="field">
        <span>{t('generate.searchCases')}</span>
        <input
          ref={searchRef}
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder={t('generate.searchCasesPlaceholder')}
          aria-label={t('generate.searchCases')}
          {...testIdProps(ids.search)}
        />
      </label>

      {error && (
        <p className="error" role="alert" aria-live="assertive">
          {error}
        </p>
      )}
      {loading && <p className="muted">{t('common.loading')}</p>}
      {truncated && !loading && (
        <p
          className="notice"
          role="status"
          aria-live="polite"
          {...testIdProps(ids.truncated)}
        >
          {t('generate.casesTruncated', {
            shown: cases.length,
            total: caseTotal,
            limit: CASE_PICKER_LIMIT,
          })}
        </p>
      )}

      <div className="case-picker-grid">
        <div
          className="case-picker-folders"
          role="navigation"
          aria-label={t('a11y.casePickerFolders')}
          {...testIdProps(ids.folders)}
        >
          <h4>{t('generate.folders')}</h4>
          <ul className="plain-list picker-tree">
            <li>
              <button
                type="button"
                className={activeSuite == null ? 'linkish active' : 'linkish'}
                onClick={() => setActiveSuite(null)}
                aria-pressed={activeSuite == null}
                aria-label={t('a11y.filterAllFolders')}
                {...testIdProps(ids.allFolders)}
              >
                {t('generate.allFolders')}
              </button>
            </li>
            {tree.map((n, index) => renderNode(n, 0, index))}
          </ul>
        </div>
        <div
          className="case-picker-list"
          role="group"
          aria-label={t('a11y.casePickerCases')}
          {...testIdProps(ids.list)}
        >
          <h4>{t('generate.cases')}</h4>
          <ul className="plain-list">
            {visibleCases.map((c, index) => (
              <li
                key={c.id}
                {...listItemProps(ids.item, {
                  entityId: c.id,
                  entityKey: c.key,
                  index,
                })}
              >
                <label className="check">
                  <input
                    type="checkbox"
                    checked={selectedIds.has(c.id)}
                    onChange={() => toggle(c)}
                    aria-label={t('a11y.selectCase', {
                      key: c.key,
                      title: c.title,
                    })}
                    {...listChildProps(ids.item, 'checkbox')}
                  />
                  <span className="badge" aria-hidden="true">
                    {c.key}
                  </span>{' '}
                  <span aria-hidden="true">{c.title}</span>
                </label>
              </li>
            ))}
            {visibleCases.length === 0 && (
              <li className="muted" {...testIdProps(ids.empty)}>
                {t('cases.empty')}
              </li>
            )}
          </ul>
        </div>
      </div>
    </div>
  )
}
