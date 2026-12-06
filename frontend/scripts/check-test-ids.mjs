#!/usr/bin/env node
/**
 * Static audit: fail on duplicate data-testid string literals (per-file and
 * global for non-list ids), interactive JSX missing test id wiring, suspicious
 * PII/secret literals, and TestIds values missing from
 * docs/dev/testing/test-ids.md (catalog section).
 *
 * Heuristic JSX scan (handles `=>` inside attrs). See docs/dev/testing/test-ids.md
 *
 * Flags:
 *   --write-catalog  refresh the auto-generated catalog section in the docs
 */
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const srcRoot = path.resolve(__dirname, '../src')
const repoRoot = path.resolve(__dirname, '../..')
const docsPath = path.join(repoRoot, 'docs/dev/testing/test-ids.md')
const CATALOG_BEGIN = '<!-- BEGIN:test-ids-catalog -->'
const CATALOG_END = '<!-- END:test-ids-catalog -->'
const writeCatalog = process.argv.includes('--write-catalog')

const INTERACTIVE_START = /<(button|input|select|textarea|a|NavLink|Link)\b/g

const HAS_TEST_ID =
  /data-testid=\{|data-testid="|testIdProps\(|listItemProps\(|listChildProps\(/

const SKIP_FILES = new Set(['vite-env.d.ts', 'main.tsx', 'App.tsx'])

/** Same testid allowed when used with listItemProps / entity attrs (list rows). */
const LIST_BASE_IDS = new Set([
  'case-row',
  'case-row-export-pdf',
  'folder-node',
  'folder-case-item',
  'run-row',
  'run-detail-case-row',
  'execution-node',
  'requirement-row',
  'shared-step-row',
  'dataset-row',
  'datasets-dialog-param',
  'datasets-dialog-row',
  'tag-row',
  'admin-user-row',
  'admin-project-row',
  'settings-token-row',
  'chat-message',
  'case-picker-item',
  'case-picker-folder',
  'case-picker-chip',
  'automated-suite-row',
  'case-detail-step',
  'case-detail-custom-field-input',
  'case-list-column-item',
  'case-list-column-item-checkbox',
  'case-list-column-item-move-left',
  'case-list-column-item-move-right',
  'case-list-col-sort',
  'case-list-col-custom-field',
  'case-row-custom-field',
  'header-language-item',
  'login-sso-button',
  'run-details-result-row',
  'status-badge',
  'appearance-font-size-item',
  'reports-run-summary-item',
  'reports-trend-item',
  'reports-flaky-item',
  'run-report-flaky-item',
  'reports-coverage-req',
  'reports-run-group-row',
  'reports-run-row',
  'reports-run-row-expand',
  'reports-run-row-key',
  'reports-run-row-detail',
  'reports-run-comparison',
  'reports-summary-seg-passed',
  'reports-summary-seg-failed',
  'reports-summary-seg-other',
  'reports-trend-seg-passed',
  'reports-trend-seg-failed',
  'reports-trend-seg-other',
  'runs-ci-dispatch-button',
  'runs-ci-external-link',
  'import-mapping-input',
  'settings-automation-repo-row',
  'settings-automation-project-checkbox',
  'settings-ci-token-row',
  'admin-membership-row',
  'admin-token-row',
  'admin-integration-row',
  'admin-llm-row',
  'docs-toc-heading',
  'docs-content-link',
  'docs-toc-page-',
  'admin-sso-row',
  'admin-backups-dest-row',
  'admin-backups-run-row',
  'admin-backups-dest-test',
  'admin-backups-dest-delete',
  'admin-backups-download',
  'admin-backups-restore',
  'admin-backups-run-status',
  'chat-draft-case',
  'chat-draft-requirement',
  'iteration-flaky-item',
  'iteration-slow-item',
  'app-toast',
  'case-detail-breadcrumb-folder',
  'case-list-custom-field-filter',
  'admin-list-row',
  'admin-list-item-row',
  'admin-custom-field-row',
  'admin-custom-fields-project-checkbox',
  'admin-config-project-checkbox',
  'admin-audit-row',
  'admin-audit-row-expand',
  'admin-audit-row-detail',
  'admin-invites-row',
])
function walk(dir, out = []) {
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, ent.name)
    if (ent.isDirectory()) {
      if (
        ent.name === 'testing' ||
        ent.name === 'i18n' ||
        ent.name === 'theme' ||
        ent.name === 'pwa' ||
        ent.name === 'hooks'
      ) {
        continue
      }
      walk(p, out)
    } else if (/\.tsx$/.test(ent.name) && !SKIP_FILES.has(ent.name)) {
      out.push(p)
    }
  }
  return out
}

function stripComments(src) {
  return src.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:])\/\/.*$/gm, '$1')
}

/** Find end index of a JSX opening tag, ignoring `>` inside `{...}` and `=>`. */
function findOpenTagEnd(src, start) {
  let i = start
  let brace = 0
  let quote = null
  while (i < src.length) {
    const ch = src[i]
    if (quote) {
      if (ch === '\\' && quote !== '`') {
        i += 2
        continue
      }
      if (ch === quote) quote = null
      i++
      continue
    }
    if (ch === '"' || ch === "'" || ch === '`') {
      quote = ch
      i++
      continue
    }
    if (ch === '{') {
      brace++
      i++
      continue
    }
    if (ch === '}') {
      brace = Math.max(0, brace - 1)
      i++
      continue
    }
    if (ch === '>' && brace === 0) {
      if (i > 0 && src[i - 1] === '=') {
        i++
        continue
      }
      return i
    }
    i++
  }
  return -1
}

function extractLiteralTestIds(src) {
  const ids = []
  const dataRe = /data-testid=["']([a-z0-9-]+)["']/g
  let m
  while ((m = dataRe.exec(src))) ids.push({ id: m[1], via: 'attr' })
  const litProps = /(?:testIdProps|listItemProps)\(\s*['"]([a-z0-9-]+)['"]/g
  while ((m = litProps.exec(src))) ids.push({ id: m[1], via: 'helper' })
  const tmpl = /data-testid=\{`[^`]*\$\{[^`]+`\}/g
  while ((m = tmpl.exec(src))) {
    ids.push({ id: `__tmpl__${m.index}`, via: 'template', raw: m[0] })
  }
  return ids
}

function suspiciousLiteral(attr, value) {
  if (value.includes('@')) return 'contains @ (possible email / PII)'
  if (/^eyJ[A-Za-z0-9_-]+\./.test(value)) return 'looks like a JWT'
  if (/^(bearer|basic)\s/i.test(value)) {
    return 'looks like an Authorization header'
  }
  if (attr === 'data-testid') {
    if (
      /(?:^|-)[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(
        value,
      )
    ) {
      return 'data-testid embeds a UUID — use data-entity-id instead'
    }
  }
  return null
}

function checkSecurityLiterals(src, rel) {
  const errors = []
  const tmplRe = /data-testid=\{`[\s\S]*?`\}/g
  let m
  while ((m = tmplRe.exec(src))) {
    if (m[0].includes('${')) {
      const line = src.slice(0, m.index).split('\n').length
      errors.push(
        `${rel}:${line}: interpolated data-testid template (use static TestIds + data-entity-id)`,
      )
    }
  }
  const emailKey = /entityKey:\s*['"][^'"]*@[^'"]*['"]/g
  while ((m = emailKey.exec(src))) {
    const line = src.slice(0, m.index).split('\n').length
    errors.push(`${rel}:${line}: entityKey literal looks like an email (PII)`)
  }
  const piiKey =
    /entityKey:\s*(?:user|tok|token|member|u)\.(?:email|display_name|password|secret|token)\b/g
  while ((m = piiKey.exec(src))) {
    const line = src.slice(0, m.index).split('\n').length
    errors.push(
      `${rel}:${line}: entityKey must not use email/display_name/password/secret fields`,
    )
  }
  for (const attr of ['data-testid', 'data-entity-key', 'data-entity-id']) {
    const re = new RegExp(`${attr}=["']([^"']+)["']`, 'g')
    while ((m = re.exec(src))) {
      const reason = suspiciousLiteral(attr, m[1])
      if (reason) {
        const line = src.slice(0, m.index).split('\n').length
        errors.push(`${rel}:${line}: ${attr}="${m[1]}": ${reason}`)
      }
    }
  }
  return errors
}

function loadCanonicalIds() {
  const file = path.join(srcRoot, 'testing/testIds.ts')
  const src = fs.readFileSync(file, 'utf8')
  const ids = new Map()
  const re = /(\w+):\s*'([a-z0-9-]+)'/g
  let m
  while ((m = re.exec(src))) {
    ids.set(m[2], m[1])
  }
  return ids
}

function checkFile(file) {
  const rel = path.relative(srcRoot, file)
  const raw = fs.readFileSync(file, 'utf8')
  const src = stripComments(raw)
  const errors = []

  errors.push(...checkSecurityLiterals(src, rel))

  const seen = new Map()
  for (const { id, via } of extractLiteralTestIds(src)) {
    if (via === 'template') {
      errors.push(`${rel}: interpolated data-testid template is forbidden`)
      continue
    }
    if (LIST_BASE_IDS.has(id)) continue
    const n = (seen.get(id) || 0) + 1
    seen.set(id, n)
    if (n > 1) {
      errors.push(`${rel}: duplicate data-testid "${id}"`)
    }
  }

  INTERACTIVE_START.lastIndex = 0
  let match
  while ((match = INTERACTIVE_START.exec(src))) {
    const tag = match[1]
    const openStart = match.index
    const end = findOpenTagEnd(src, openStart + 1)
    if (end === -1) continue
    const full = src.slice(openStart, end + 1)

    if (/\btype=["']hidden["']/.test(full)) continue
    if (HAS_TEST_ID.test(full)) continue

    const line = src.slice(0, openStart).split('\n').length
    errors.push(
      `${rel}:${line}: <${tag}> appears to lack data-testid / testIdProps / listItemProps`,
    )
  }

  return errors
}

function buildCatalogMarkdown(canonical) {
  const ids = [...canonical.keys()].sort()
  const lines = [
    CATALOG_BEGIN,
    '',
    '## Catalog (auto-generated)',
    '',
    'Generated from `frontend/src/testing/testIds.ts`. Do not edit by hand —',
    'run `npm run check:test-ids -- --write-catalog` (from `frontend/`).',
    '',
    `| Test id | TestIds key |`,
    `| --- | --- |`,
  ]
  for (const id of ids) {
    lines.push(`| \`${id}\` | \`${canonical.get(id)}\` |`)
  }
  lines.push('', CATALOG_END, '')
  return lines.join('\n')
}

function syncDocsCatalog(canonical) {
  let docs
  try {
    docs = fs.readFileSync(docsPath, 'utf8')
  } catch (err) {
    if (err && err.code === 'ENOENT') {
      return [`missing docs catalog file: ${docsPath}`]
    }
    throw err
  }
  const catalog = buildCatalogMarkdown(canonical)
  if (!docs.includes(CATALOG_BEGIN) || !docs.includes(CATALOG_END)) {
    if (!docs.endsWith('\n')) docs += '\n'
    docs += `\n${catalog}`
  } else {
    const re = new RegExp(`${CATALOG_BEGIN}[\\s\\S]*?${CATALOG_END}\\n?`, 'm')
    docs = docs.replace(re, catalog)
  }

  if (writeCatalog) {
    fs.writeFileSync(docsPath, docs)
    console.log(
      `check-test-ids: wrote catalog (${canonical.size} ids) → docs/dev/testing/test-ids.md`,
    )
  }

  const errors = []
  for (const id of canonical.keys()) {
    // Require the id to appear as a documented token (catalog backticks or prose).
    if (!docs.includes(`\`${id}\``) && !docs.includes(id)) {
      errors.push(
        `docs/dev/testing/test-ids.md: missing test id "${id}" (run npm run check:test-ids -- --write-catalog)`,
      )
    }
  }

  const begin = docs.indexOf(CATALOG_BEGIN)
  const end = docs.indexOf(CATALOG_END)
  if (begin < 0 || end < 0) {
    errors.push(
      'docs/dev/testing/test-ids.md: missing catalog markers (BEGIN/END:test-ids-catalog)',
    )
  } else {
    const section = docs.slice(begin, end + CATALOG_END.length)
    if (section !== catalog.trimEnd() && section + '\n' !== catalog) {
      // Normalize trailing newline comparison
      if (section.replace(/\s+$/, '') !== catalog.replace(/\s+$/, '')) {
        errors.push(
          'docs/dev/testing/test-ids.md: catalog section out of date (run npm run check:test-ids -- --write-catalog)',
        )
      }
    }
  }
  return errors
}

function checkGlobalDuplicates(files) {
  const errors = []
  const locations = new Map()
  for (const file of files) {
    const rel = path.relative(srcRoot, file)
    const src = stripComments(fs.readFileSync(file, 'utf8'))
    for (const { id, via } of extractLiteralTestIds(src)) {
      if (via === 'template' || LIST_BASE_IDS.has(id)) continue
      if (!locations.has(id)) locations.set(id, [])
      locations.get(id).push(rel)
    }
  }
  for (const [id, locs] of locations) {
    const uniqueFiles = [...new Set(locs)]
    if (uniqueFiles.length > 1) {
      errors.push(
        `duplicate data-testid "${id}" across files: ${uniqueFiles.join(', ')}`,
      )
    }
  }
  return errors
}

function main() {
  const canonical = loadCanonicalIds()
  const valueToKeys = new Map()
  for (const [id, key] of canonical) {
    if (!valueToKeys.has(id)) valueToKeys.set(id, [])
    valueToKeys.get(id).push(key)
  }
  const moduleDupes = []
  for (const [id, keys] of valueToKeys) {
    if (keys.length > 1) {
      moduleDupes.push(
        `testing/testIds.ts: duplicate TestIds value "${id}" on keys ${keys.join(', ')}`,
      )
    }
  }

  const files = walk(srcRoot)
  const errors = [...moduleDupes]
  for (const f of files) {
    errors.push(...checkFile(f))
  }
  errors.push(...checkGlobalDuplicates(files))
  errors.push(...syncDocsCatalog(canonical))

  if (errors.length) {
    console.error(`check-test-ids: ${errors.length} issue(s)\n`)
    for (const e of errors.slice(0, 200)) console.error(`  ${e}`)
    if (errors.length > 200) {
      console.error(`  …and ${errors.length - 200} more`)
    }
    process.exit(1)
  }
  console.log(
    `check-test-ids: ok (${files.length} files, ${canonical.size} canonical ids, docs catalog in sync)`,
  )
}

main()
