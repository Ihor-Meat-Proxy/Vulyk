/**
 * Minimal in-memory IndexedDB polyfill for Vitest (jsdom has no IDB).
 * Covers the subset used by `src/pwa/offlineDb.ts` — open / upgrade,
 * object stores with keyPath, put / get / getAll / delete, and
 * transaction complete/error. Prefer this over adding `fake-indexeddb`
 * (supply-chain gate) unless the owner has reviewed that package.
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

class FakeIDBRequest<T = unknown> implements IDBRequest<T> {
  result = undefined as T
  error: DOMException | null = null
  source: IDBObjectStore | IDBIndex | IDBCursor | null = null
  transaction: IDBTransaction | null = null
  readyState: IDBRequestReadyState = 'pending'
  onsuccess: ((this: IDBRequest<T>, ev: Event) => unknown) | null = null
  onerror: ((this: IDBRequest<T>, ev: Event) => unknown) | null = null
  readonly ON_SUCCESS = 'success'
  readonly ON_ERROR = 'error'

  addEventListener(): void {}
  removeEventListener(): void {}
  dispatchEvent(): boolean {
    return false
  }

  _succeed(value: T): void {
    this.result = value
    this.readyState = 'done'
    queueMicrotask(() => {
      this.onsuccess?.call(this, new Event('success'))
    })
  }

  _fail(err: DOMException): void {
    this.error = err
    this.readyState = 'done'
    queueMicrotask(() => {
      this.onerror?.call(this, new Event('error'))
    })
  }
}

class FakeIDBIndex implements IDBIndex {
  constructor(
    readonly objectStore: FakeIDBObjectStore,
    readonly name: string,
    readonly keyPath: string | string[],
    readonly multiEntry = false,
    readonly unique = false,
  ) {}

  getAll(
    _query?: IDBValidKey | IDBKeyRange | null,
    _count?: number,
  ): IDBRequest<unknown[]> {
    const req = new FakeIDBRequest<unknown[]>()
    const rows = [...this.objectStore._def.rows.values()].map((r) => clone(r))
    req._succeed(rows)
    return req as unknown as IDBRequest<unknown[]>
  }

  // Unused IDBIndex members — stubbed for type compatibility.
  get(): IDBRequest {
    throw new Error('not implemented')
  }
  getKey(): IDBRequest {
    throw new Error('not implemented')
  }
  getAllKeys(): IDBRequest {
    throw new Error('not implemented')
  }
  count(): IDBRequest {
    throw new Error('not implemented')
  }
  openCursor(): IDBRequest {
    throw new Error('not implemented')
  }
  openKeyCursor(): IDBRequest {
    throw new Error('not implemented')
  }
}

class FakeIDBObjectStore implements IDBObjectStore {
  autoIncrement = false
  indexNames = {
    contains: (n: string) => this._def.indexes.has(n),
  } as DOMStringList
  transaction!: FakeIDBTransaction
  name: string
  keyPath: string | string[]

  constructor(
    readonly _def: StoreDef,
    name: string,
    readonly _db: FakeIDBDatabase,
  ) {
    this.name = name
    this.keyPath = _def.keyPath
  }

  createIndex(
    name: string,
    keyPath: string | string[],
    _options?: IDBIndexParameters,
  ): IDBIndex {
    const kp = Array.isArray(keyPath) ? keyPath[0] : keyPath
    this._def.indexes.set(name, { name, keyPath: kp })
    return new FakeIDBIndex(this, name, keyPath)
  }

  index(name: string): IDBIndex {
    const def = this._def.indexes.get(name)
    if (!def) throw new Error(`index ${name} not found`)
    return new FakeIDBIndex(this, def.name, def.keyPath)
  }

  put(value: unknown): IDBRequest<IDBValidKey> {
    const req = new FakeIDBRequest<IDBValidKey>()
    try {
      const row = clone(value as StoreRow)
      const k = keyOf(row, this._def.keyPath)
      this._def.rows.set(k, row)
      this.transaction._touch()
      req._succeed(k)
    } catch (e) {
      req._fail(e as DOMException)
      this.transaction._fail(e as DOMException)
    }
    return req as unknown as IDBRequest<IDBValidKey>
  }

  get(key: IDBValidKey): IDBRequest {
    const req = new FakeIDBRequest()
    const row = this._def.rows.get(key)
    this.transaction._touch()
    req._succeed(row ? clone(row) : undefined)
    return req as unknown as IDBRequest
  }

  getAll(
    _query?: IDBValidKey | IDBKeyRange | null,
    _count?: number,
  ): IDBRequest {
    const req = new FakeIDBRequest()
    const rows = [...this._def.rows.values()].map((r) => clone(r))
    this.transaction._touch()
    req._succeed(rows)
    return req as unknown as IDBRequest
  }

  delete(key: IDBValidKey): IDBRequest {
    const req = new FakeIDBRequest()
    this._def.rows.delete(key)
    this.transaction._touch()
    req._succeed(undefined)
    return req as unknown as IDBRequest
  }

  add(): IDBRequest {
    throw new Error('not implemented')
  }
  clear(): IDBRequest {
    throw new Error('not implemented')
  }
  count(): IDBRequest {
    throw new Error('not implemented')
  }
  getKey(): IDBRequest {
    throw new Error('not implemented')
  }
  getAllKeys(): IDBRequest {
    throw new Error('not implemented')
  }
  openCursor(): IDBRequest {
    throw new Error('not implemented')
  }
  openKeyCursor(): IDBRequest {
    throw new Error('not implemented')
  }
  deleteIndex(): void {
    throw new Error('not implemented')
  }
}

class FakeIDBTransaction implements IDBTransaction {
  mode: IDBTransactionMode
  db: FakeIDBDatabase
  durability: IDBTransactionDurability = 'default'
  error: DOMException | null = null
  objectStoreNames = { contains: () => true } as DOMStringList
  onabort: ((this: IDBTransaction, ev: Event) => unknown) | null = null
  onerror: ((this: IDBTransaction, ev: Event) => unknown) | null = null
  private _oncomplete: ((this: IDBTransaction, ev: Event) => unknown) | null =
    null
  private _pending = 0
  private _failed = false
  private _completed = false
  private _completeScheduled = false

  constructor(
    db: FakeIDBDatabase,
    readonly _storeNames: string[],
    mode: IDBTransactionMode,
  ) {
    this.db = db
    this.mode = mode
    // Defer idle completion so callers can attach oncomplete after requests.
    setTimeout(() => this._maybeComplete(), 0)
  }

  get oncomplete(): ((this: IDBTransaction, ev: Event) => unknown) | null {
    return this._oncomplete
  }

  set oncomplete(fn: ((this: IDBTransaction, ev: Event) => unknown) | null) {
    this._oncomplete = fn
    // offlineDb attaches oncomplete after awaiting request onsuccess; if the
    // transaction already finished, deliver complete immediately.
    if (fn && this._completed) {
      queueMicrotask(() => fn.call(this, new Event('complete')))
    }
  }

  objectStore(name: string): IDBObjectStore {
    const def = this.db._def.stores.get(name)
    if (!def) throw new Error(`store ${name} not found`)
    const store = new FakeIDBObjectStore(def, name, this.db)
    store.transaction = this
    return store
  }

  abort(): void {
    this._failed = true
    this.onabort?.call(this, new Event('abort'))
  }

  commit(): void {
    this._maybeComplete()
  }

  _touch(): void {
    this._pending++
    queueMicrotask(() => {
      this._pending--
      this._maybeComplete()
    })
  }

  _fail(err: DOMException): void {
    this._failed = true
    this.error = err
    this.onerror?.call(this, new Event('error'))
  }

  private _maybeComplete(): void {
    if (this._failed || this._pending > 0 || this._completed) return
    if (this._completeScheduled) return
    this._completeScheduled = true
    // After request success microtasks so handlers can attach oncomplete.
    setTimeout(() => {
      if (this._failed || this._pending > 0 || this._completed) {
        this._completeScheduled = false
        if (!this._failed && this._pending === 0 && !this._completed) {
          this._maybeComplete()
        }
        return
      }
      this._completed = true
      this._oncomplete?.call(this, new Event('complete'))
    }, 0)
  }

  addEventListener(): void {}
  removeEventListener(): void {}
  dispatchEvent(): boolean {
    return false
  }
}

class FakeIDBDatabase implements IDBDatabase {
  name: string
  version: number
  objectStoreNames: DOMStringList
  onabort: ((this: IDBDatabase, ev: Event) => unknown) | null = null
  onclose: ((this: IDBDatabase, ev: Event) => unknown) | null = null
  onerror: ((this: IDBDatabase, ev: Event) => unknown) | null = null
  onversionchange:
    ((this: IDBDatabase, ev: IDBVersionChangeEvent) => unknown) | null = null

  constructor(
    name: string,
    version: number,
    readonly _def: DbDef,
  ) {
    this.name = name
    this.version = version
    this.objectStoreNames = {
      contains: (n: string) => _def.stores.has(n),
    } as DOMStringList
  }

  createObjectStore(
    name: string,
    options?: IDBObjectStoreParameters,
  ): IDBObjectStore {
    const keyPath = (options?.keyPath as string) ?? 'id'
    const def: StoreDef = {
      keyPath,
      indexes: new Map(),
      rows: new Map(),
    }
    this._def.stores.set(name, def)
    const store = new FakeIDBObjectStore(def, name, this)
    store.transaction = new FakeIDBTransaction(this, [name], 'versionchange')
    return store
  }

  transaction(
    storeNames: string | string[],
    mode?: IDBTransactionMode,
  ): IDBTransaction {
    const names = Array.isArray(storeNames) ? storeNames : [storeNames]
    return new FakeIDBTransaction(this, names, mode ?? 'readonly')
  }

  close(): void {}

  deleteObjectStore(): void {
    throw new Error('not implemented')
  }

  addEventListener(): void {}
  removeEventListener(): void {}
  dispatchEvent(): boolean {
    return false
  }
}

class FakeIDBOpenDBRequest extends FakeIDBRequest<IDBDatabase> {
  onupgradeneeded:
    ((this: IDBOpenDBRequest, ev: IDBVersionChangeEvent) => unknown) | null =
    null
  onblocked: ((this: IDBOpenDBRequest, ev: Event) => unknown) | null = null
}

class FakeIDBFactory implements IDBFactory {
  open(name: string, version?: number): IDBOpenDBRequest {
    const req = new FakeIDBOpenDBRequest()
    const ver = version ?? 1
    let def = databases.get(name)
    const upgrading = !def || def.version < ver
    if (!def) {
      def = { version: ver, stores: new Map() }
      databases.set(name, def)
    } else if (upgrading) {
      def.version = ver
    }
    const db = new FakeIDBDatabase(name, ver, def)
    queueMicrotask(() => {
      if (upgrading && req.onupgradeneeded) {
        const ev = new Event('upgradeneeded') as IDBVersionChangeEvent
        Object.defineProperty(ev, 'oldVersion', { value: 0 })
        Object.defineProperty(ev, 'newVersion', { value: ver })
        req.result = db as unknown as IDBDatabase
        req.onupgradeneeded.call(req as unknown as IDBOpenDBRequest, ev)
      }
      req._succeed(db as unknown as IDBDatabase)
    })
    return req as unknown as IDBOpenDBRequest
  }

  deleteDatabase(name: string): IDBOpenDBRequest {
    databases.delete(name)
    const req = new FakeIDBOpenDBRequest()
    req._succeed(undefined as unknown as IDBDatabase)
    return req as unknown as IDBOpenDBRequest
  }

  cmp(a: IDBValidKey, b: IDBValidKey): number {
    if (a < b) return -1
    if (a > b) return 1
    return 0
  }

  databases(): Promise<IDBDatabaseInfo[]> {
    return Promise.resolve(
      [...databases.entries()].map(([name, def]) => ({
        name,
        version: def.version,
      })),
    )
  }
}

/** Install the polyfill on `globalThis` (idempotent). */
export function installFakeIndexedDb(): void {
  const g = globalThis as typeof globalThis & { indexedDB?: IDBFactory }
  if (g.indexedDB && (g.indexedDB as { __vulykFake?: boolean }).__vulykFake) {
    return
  }
  const factory = new FakeIDBFactory()
  Object.defineProperty(factory, '__vulykFake', { value: true })
  g.indexedDB = factory
}

/** Wipe all in-memory DBs (call from afterEach). */
export function resetFakeIndexedDb(): void {
  databases.clear()
}
