import { Dialog } from './Dialog'
import { TestIds, listItemProps, testIdProps } from '../testing'
import type {
  ConflictChoice,
  ConflictFieldDiff,
  ConflictFieldId,
} from '../lib/caseConflict'

type Props = {
  open: boolean
  diffs: ConflictFieldDiff[]
  choices: Partial<Record<ConflictFieldId, ConflictChoice>>
  serverVersion: number
  onChoice: (id: ConflictFieldId, choice: ConflictChoice) => void
  onClose: () => void
  onReloadServer: () => void
  onKeepLocal: () => void
  onApplyMerge: () => void
  t: (key: string, vars?: Record<string, string | number>) => string
}

function fieldLabel(diff: ConflictFieldDiff, t: Props['t']): string {
  if (diff.label) return diff.label
  if (diff.labelKey) return t(diff.labelKey)
  return String(diff.id)
}

/**
 * Compare local unsaved edits with the server case after a 409 version conflict.
 */
export function CaseConflictDialog({
  open,
  diffs,
  choices,
  serverVersion,
  onChoice,
  onClose,
  onReloadServer,
  onKeepLocal,
  onApplyMerge,
  t,
}: Props) {
  return (
    <Dialog
      open={open}
      title={t('cases.conflictTitle')}
      description={t('cases.conflictHelp', { version: serverVersion })}
      onClose={onClose}
      className="case-conflict-dialog"
      panelTestId={TestIds.caseConflictDialog}
      footer={
        <>
          <button
            type="button"
            className="btn secondary"
            onClick={onClose}
            {...testIdProps(TestIds.caseConflictDismiss)}
          >
            {t('common.cancel')}
          </button>
          <button
            type="button"
            className="btn secondary"
            onClick={onReloadServer}
            {...testIdProps(TestIds.caseConflictReload)}
          >
            {t('cases.conflictReload')}
          </button>
          <button
            type="button"
            className="btn secondary"
            onClick={onKeepLocal}
            {...testIdProps(TestIds.caseConflictKeepLocal)}
          >
            {t('cases.conflictKeepLocal')}
          </button>
          <button
            type="button"
            className="btn"
            onClick={onApplyMerge}
            disabled={diffs.length === 0}
            {...testIdProps(TestIds.caseConflictApplyMerge)}
          >
            {t('cases.conflictApplyMerge')}
          </button>
        </>
      }
    >
      {diffs.length === 0 ? (
        <p className="muted">{t('cases.conflictNoFieldDiff')}</p>
      ) : (
        <ul className="case-conflict-list">
          {diffs.map((diff, index) => {
            const choice = choices[diff.id] ?? 'local'
            return (
              <li
                key={diff.id}
                className="case-conflict-row"
                {...listItemProps(TestIds.caseConflictField, {
                  entityId: String(diff.id),
                  index,
                })}
              >
                <div className="case-conflict-row-head">
                  <strong>{fieldLabel(diff, t)}</strong>
                </div>
                <div className="case-conflict-cols">
                  <label className="case-conflict-col">
                    <span className="case-conflict-choice">
                      <input
                        type="radio"
                        name={`conflict-${diff.id}`}
                        checked={choice === 'local'}
                        onChange={() => onChoice(diff.id, 'local')}
                        {...testIdProps(TestIds.caseConflictChooseLocal)}
                      />
                      {t('cases.conflictYours')}
                    </span>
                    <pre className="case-conflict-value">
                      {diff.local || '—'}
                    </pre>
                  </label>
                  <label className="case-conflict-col">
                    <span className="case-conflict-choice">
                      <input
                        type="radio"
                        name={`conflict-${diff.id}`}
                        checked={choice === 'server'}
                        onChange={() => onChoice(diff.id, 'server')}
                        {...testIdProps(TestIds.caseConflictChooseServer)}
                      />
                      {t('cases.conflictServer')}
                    </span>
                    <pre className="case-conflict-value">
                      {diff.server || '—'}
                    </pre>
                  </label>
                </div>
              </li>
            )
          })}
        </ul>
      )}
    </Dialog>
  )
}
