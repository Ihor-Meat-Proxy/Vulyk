/**
 * Minimal in-memory IndexedDB polyfill for Vitest (jsdom has no IDB).
 * Covers the subset used by `src/pwa/offlineDb.ts`. Avoids adding the
 * `fake-indexeddb` npm package (supply-chain review gate).
 */

type StoreRow = Record<string, unknown>

type IndexDef = { name: string; keyPath: string }

type StoreDef = {
  keyPath: string
  indexes: Map<string, IndexDef>
  rows: Map<IDBValidKey, StoreRow>
}

type DbDef = {
  version: number
  stores: Map<string, StoreDef>
}

const databases = new Map<string, DbDef>()

function clone<T>(v: T): T {
  return structuredClone(v)
}

function keyOf(row: StoreRow, keyPath: string): IDBValidKey {
  const key = row[keyPath]
  if (key === undefined || key === null) {
    throw new Error(`missing keyPath ${keyPath}`)
  }
  return key as IDBValidKey
}

type RequestLike<T> = {
  result: T
  error: DOMException | null
  onsuccess: ((ev: Event) => unknown) | null
  onerror: ((ev: Event) => unknown) | null
  onupgradeneeded?: ((ev: Event) => unknown) | null
  _succeed: (value: T) => void
  _fail: (err: DOMException) => void
}

function makeRequest<T>(): RequestLike<T> {
  const req: RequestLike<T> = {
    result: undefined as T,
    error: null,
    onsuccess: null,
    onerror: null,
    _succeed(value: T) {
      req.result = value
      queueMicrotask(() => {
        req.onsuccess?.(new Event('success'))
      })
    },
    _fail(err: DOMException) {
      req.error = err
      queueMicrotask(() => {
        req.onerror?.(new Event('error'))
      })
    },
  }
  return req
}

type TxLike = {
  oncomplete: ((ev: Event) => unknown) | null
  onerror: ((ev: Event) => unknown) | null
  onabort: ((ev: Event) => unknown) | null
  error: DOMException | null
  objectStore: (name: string) => StoreLike
  _touch: () => void
  _fail: (err: DOMException) => void
}

type StoreLike = {
  put: (value: unknown) => RequestLike<IDBValidKey>
  get: (key: IDBValidKey) => RequestLike<unknown>
  getAll: () => RequestLike<unknown[]>
  delete: (key: IDBValidKey) => RequestLike<undefined>
  createIndex: (name: string, keyPath: string | string[]) => unknown
  index: (name: string) => { getAll: () => RequestLike<unknown[]> }
}

type DbLike = {
  name: string
  version: number
  objectStoreNames: { contains: (n: string) => boolean }
  createObjectStore: (name: string, options?: { keyPath?: string }) => StoreLike
  transaction: (storeNames: string | string[], mode?: string) => TxLike
  close: () => void
}

function makeStore(def: StoreDef, tx: TxLike): StoreLike {
  return {
    put(value: unknown) {
      const req = makeRequest<IDBValidKey>()
      try {
        const row = clone(value as StoreRow)
        const k = keyOf(row, def.keyPath)
        def.rows.set(k, row)
        tx._touch()
        req._succeed(k)
      } catch (e) {
        const err = e as DOMException
        req._fail(err)
        tx._fail(err)
      }
      return req
    },
    get(key: IDBValidKey) {
      const req = makeRequest<unknown>()
      const row = def.rows.get(key)
      tx._touch()
      req._succeed(row ? clone(row) : undefined)
      return req
    },
    getAll() {
      const req = makeRequest<unknown[]>()
      const rows = [...def.rows.values()].map((r) => clone(r))
      tx._touch()
      req._succeed(rows)
      return req
    },
    delete(key: IDBValidKey) {
      const req = makeRequest<undefined>()
      def.rows.delete(key)
      tx._touch()
      req._succeed(undefined)
      return req
    },
    createIndex(name: string, keyPath: string | string[]) {
      const kp = Array.isArray(keyPath) ? keyPath[0] : keyPath
      def.indexes.set(name, { name, keyPath: kp })
      return {}
    },
    index(name: string) {
      if (!def.indexes.has(name)) throw new Error(`index ${name} not found`)
      return {
        getAll() {
          const req = makeRequest<unknown[]>()
          req._succeed([...def.rows.values()].map((r) => clone(r)))
          return req
        },
      }
    },
  }
}

function makeTransaction(dbDef: DbDef): TxLike {
  let pending = 0
  let failed = false
  let completed = false
  let completeScheduled = false
  let oncomplete: ((ev: Event) => unknown) | null = null

  const tx: TxLike = {
    error: null,
    onerror: null,
    onabort: null,
    get oncomplete() {
      return oncomplete
    },
    set oncomplete(fn: ((ev: Event) => unknown) | null) {
      oncomplete = fn
      // offlineDb attaches oncomplete after awaiting request onsuccess.
      if (fn && completed) {
        queueMicrotask(() => fn(new Event('complete')))
      }
    },
    objectStore(name: string) {
      const def = dbDef.stores.get(name)
      if (!def) throw new Error(`store ${name} not found`)
      return makeStore(def, tx)
    },
    _touch() {
      pending++
      queueMicrotask(() => {
        pending--
        maybeComplete()
      })
    },
    _fail(err: DOMException) {
      failed = true
      tx.error = err
      tx.onerror?.(new Event('error'))
    },
  }

  function maybeComplete() {
    if (failed || pending > 0 || completed || completeScheduled) return
    completeScheduled = true
    setTimeout(() => {
      if (failed || pending > 0 || completed) {
        completeScheduled = false
        if (!failed && pending === 0 && !completed) maybeComplete()
        return
      }
      completed = true
      oncomplete?.(new Event('complete'))
    }, 0)
  }

  setTimeout(() => maybeComplete(), 0)
  return tx
}

function makeDb(name: string, version: number, def: DbDef): DbLike {
  return {
    name,
    version,
    objectStoreNames: {
      contains: (n: string) => def.stores.has(n),
    },
    createObjectStore(storeName: string, options?: { keyPath?: string }) {
      const keyPath = options?.keyPath ?? 'id'
      const storeDef: StoreDef = {
        keyPath,
        indexes: new Map(),
        rows: new Map(),
      }
      def.stores.set(storeName, storeDef)
      return makeStore(storeDef, makeTransaction(def))
    },
    transaction(_storeNames: string | string[], _mode?: string) {
      return makeTransaction(def)
    },
    close() {},
  }
}

type OpenReq = RequestLike<DbLike> & {
  onupgradeneeded: ((ev: Event) => unknown) | null
}

function makeFactory(): IDBFactory {
  const factory = {
    open(name: string, version?: number): IDBOpenDBRequest {
      const ver = version ?? 1
      const req = makeRequest<DbLike>() as OpenReq
      req.onupgradeneeded = null
      let def = databases.get(name)
      const upgrading = !def || def.version < ver
      if (!def) {
        def = { version: ver, stores: new Map() }
        databases.set(name, def)
      } else if (upgrading) {
        def.version = ver
      }
      const db = makeDb(name, ver, def)
      queueMicrotask(() => {
        if (upgrading && req.onupgradeneeded) {
          const ev = new Event('upgradeneeded') as IDBVersionChangeEvent
          Object.defineProperty(ev, 'oldVersion', { value: 0 })
          Object.defineProperty(ev, 'newVersion', { value: ver })
          req.result = db
          req.onupgradeneeded(ev)
        }
        req._succeed(db)
      })
      return req as unknown as IDBOpenDBRequest
    },
    deleteDatabase(name: string): IDBOpenDBRequest {
      databases.delete(name)
      const req = makeRequest<DbLike>()
      req._succeed(undefined as unknown as DbLike)
      return req as unknown as IDBOpenDBRequest
    },
    cmp(a: IDBValidKey, b: IDBValidKey): number {
      if (a < b) return -1
      if (a > b) return 1
      return 0
    },
    databases(): Promise<IDBDatabaseInfo[]> {
      return Promise.resolve(
        [...databases.entries()].map(([n, d]) => ({
          name: n,
          version: d.version,
        })),
      )
    },
  }
  return factory as unknown as IDBFactory
}

/** Install the polyfill on `globalThis` (idempotent). */
export function installFakeIndexedDb(): void {
  const g = globalThis as typeof globalThis & {
    indexedDB?: IDBFactory & { __vulykFake?: boolean }
  }
  if (g.indexedDB?.__vulykFake) return
  const factory = makeFactory() as IDBFactory & { __vulykFake?: boolean }
  Object.defineProperty(factory, '__vulykFake', { value: true })
  g.indexedDB = factory
}

/** Wipe all in-memory DBs (call from afterEach). */
export function resetFakeIndexedDb(): void {
  databases.clear()
}
