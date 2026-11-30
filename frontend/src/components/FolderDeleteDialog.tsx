import { useEffect, useId, useState } from 'react'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'
import { Dialog } from './Dialog'

export type FolderDeleteStrategy = 'move_to_parent' | 'delete_cases'
export type RequirementFolderDeleteStrategy =
  'move_to_parent' | 'delete_requirements'

export type FolderDeleteDialogProps = {
  open: boolean
  folderName: string
  caseCount: number
  childFolderCount?: number
  canDeleteCases: boolean
  busy?: boolean
  /** Defaults to case-suite wording; use `requirements` for requirement folders. */
  contentKind?: 'cases' | 'requirements'
  onConfirm: (
    strategy: FolderDeleteStrategy | RequirementFolderDeleteStrategy,
  ) => void
  onCancel: () => void
}

export function FolderDeleteDialog({
  open,
  folderName,
  caseCount,
  childFolderCount = 0,
  canDeleteCases,
  busy = false,
  contentKind = 'cases',
  onConfirm,
  onCancel,
}: FolderDeleteDialogProps) {
  const { t } = useI18n()
  const groupId = useId()
  const destructiveValue =
    contentKind === 'requirements' ? 'delete_requirements' : 'delete_cases'
  const [strategy, setStrategy] = useState<
    FolderDeleteStrategy | RequirementFolderDeleteStrategy
  >('move_to_parent')

  useEffect(() => {
    if (open) setStrategy('move_to_parent')
  }, [open])

  const moveLabel =
    contentKind === 'requirements'
      ? childFolderCount > 0
        ? t('requirements.folders.deleteMoveToParentWithFolders', {
            count: caseCount,
            folders: childFolderCount,
          })
        : t('requirements.folders.deleteMoveToParent', { count: caseCount })
      : childFolderCount > 0
        ? t('folders.deleteMoveToParentWithFolders', {
            count: caseCount,
            folders: childFolderCount,
          })
        : t('folders.deleteMoveToParent', { count: caseCount })

  const deleteLabel =
    contentKind === 'requirements'
      ? childFolderCount > 0
        ? t('requirements.folders.deleteRequirementsWithFolders', {
            count: caseCount,
            folders: childFolderCount,
          })
        : t('requirements.folders.deleteRequirements', { count: caseCount })
      : childFolderCount > 0
        ? t('folders.deleteCasesWithFolders', {
            count: caseCount,
            folders: childFolderCount,
          })
        : t('folders.deleteCases', { count: caseCount })

  const helpKey =
    contentKind === 'requirements'
      ? 'requirements.folders.deleteNonemptyHelp'
      : 'folders.deleteNonemptyHelp'
  const forbiddenKey =
    contentKind === 'requirements'
      ? 'requirements.folders.deleteRequirementsForbidden'
      : 'folders.deleteCasesForbidden'

  return (
    <Dialog
      open={open}
      title={t('folders.delete')}
      description={t(helpKey, { name: folderName })}
      onClose={onCancel}
      asForm
      onSubmit={() => {
        if (!busy) onConfirm(strategy)
      }}
      panelTestId={TestIds.folderDeleteDialogPanel}
      footer={
        <>
          <button
            type="button"
            className="btn secondary"
            onClick={onCancel}
            disabled={busy}
            {...testIdProps(TestIds.folderDeleteDialogCancel)}
          >
            {t('common.cancel')}
          </button>
          <button
            type="submit"
            className="btn danger"
            disabled={
              busy || (strategy === destructiveValue && !canDeleteCases)
            }
            {...testIdProps(TestIds.folderDeleteDialogConfirm)}
          >
            {t('common.delete')}
          </button>
        </>
      }
    >
      <fieldset
        className="app-dialog-fieldset"
        {...testIdProps(TestIds.folderDeleteDialogOptions)}
      >
        <legend className="sr-only">{t('folders.deleteStrategy')}</legend>
        <label className="app-dialog-radio">
          <input
            type="radio"
            name={groupId}
            value="move_to_parent"
            checked={strategy === 'move_to_parent'}
            onChange={() => setStrategy('move_to_parent')}
            {...testIdProps(TestIds.folderDeleteDialogMoveOption)}
          />
          <span {...testIdProps(TestIds.folderDeleteDialogMoveLabel)}>
            {moveLabel}
          </span>
        </label>
        <label className="app-dialog-radio">
          <input
            type="radio"
            name={groupId}
            value={destructiveValue}
            checked={strategy === destructiveValue}
            disabled={!canDeleteCases}
            onChange={() =>
              setStrategy(
                destructiveValue as
                  FolderDeleteStrategy | RequirementFolderDeleteStrategy,
              )
            }
            {...testIdProps(TestIds.folderDeleteDialogDeleteCasesOption)}
          />
          <span {...testIdProps(TestIds.folderDeleteDialogDeleteLabel)}>
            {deleteLabel}
          </span>
        </label>
        {!canDeleteCases ? (
          <p className="muted app-dialog-hint">{t(forbiddenKey)}</p>
        ) : null}
      </fieldset>
    </Dialog>
  )
}
