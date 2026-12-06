import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useState,
  type ReactNode,
} from 'react'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Toast = {
  id: number
  message: string
  actionLabel?: string
  onAction?: () => void
}

export type ToastOptions = {
  actionLabel?: string
  onAction?: () => void
  /** Defaults to 2200; use a longer window when offering Undo. */
  durationMs?: number
}

type ToastContextValue = {
  toast: (message: string, opts?: ToastOptions) => void
}

const ToastContext = createContext<ToastContextValue | null>(null)

let nextId = 1

export function ToastProvider({ children }: { children: ReactNode }) {
  const [items, setItems] = useState<Toast[]>([])

  const dismiss = useCallback((id: number) => {
    setItems((prev) => prev.filter((t) => t.id !== id))
  }, [])

  const toast = useCallback(
    (message: string, opts?: ToastOptions) => {
      const id = nextId++
      setItems((prev) => [
        ...prev,
        {
          id,
          message,
          actionLabel: opts?.actionLabel,
          onAction: opts?.onAction,
        },
      ])
      window.setTimeout(() => dismiss(id), opts?.durationMs ?? 2200)
    },
    [dismiss],
  )

  const value = useMemo(() => ({ toast }), [toast])

  return (
    <ToastContext.Provider value={value}>
      {children}
      <div
        className="app-toasts"
        role="status"
        aria-live="polite"
        {...testIdProps(TestIds.appToasts)}
      >
        {items.map((item, index) => (
          <div
            key={item.id}
            className="app-toast"
            {...listItemProps(TestIds.appToast, {
              entityId: String(item.id),
              index,
            })}
          >
            <span className="app-toast-message">{item.message}</span>
            {item.actionLabel && item.onAction ? (
              <button
                type="button"
                className="app-toast-action"
                onClick={() => {
                  const run = item.onAction
                  dismiss(item.id)
                  run?.()
                }}
                {...testIdProps(TestIds.appToastUndo)}
              >
                {item.actionLabel}
              </button>
            ) : null}
          </div>
        ))}
      </div>
    </ToastContext.Provider>
  )
}

export function useToast(): ToastContextValue {
  const ctx = useContext(ToastContext)
  if (!ctx) {
    return {
      toast: (message: string) => {
        if (typeof window !== 'undefined') {
          // Fallback when provider is missing (tests).
          console.info(message)
        }
      },
    }
  }
  return ctx
}
