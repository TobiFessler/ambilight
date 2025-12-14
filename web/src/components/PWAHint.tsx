import { useState } from "react"
import { CloseIcon, ShareIcon, ArrowUpIcon } from "@/components/shared/icons"
import { useIsPWA } from "@/hooks/useIsPWA"
import { useIsSafari } from "@/hooks/useIsSafari"

export function PWAHint() {
  const isPWA = useIsPWA()
  const isSafari = useIsSafari()
  const [dismissed, setDismissed] = useState(false)

  // Don't show if already in PWA mode or dismissed
  if (isPWA || dismissed) {
    return null
  }

  // Safari: Show arrow pointing to share button
  if (isSafari) {
    return (
      <div className="fixed top-4 right-4 z-50 flex flex-col items-end gap-2">
        <ArrowUpIcon className="mr-[75px] h-6 w-6 text-[var(--muted-foreground)] animate-bounce" />
        <div className="flex items-start gap-2 rounded-lg border border-[var(--border)] bg-[var(--card)] p-3 shadow-lg max-w-[280px]">
          <ShareIcon className="h-5 w-5 text-[var(--muted-foreground)] shrink-0 mt-0.5" />
          <div className="flex flex-col gap-1">
            <p className="text-sm text-[var(--foreground)]">
              Tap <span className="font-medium">Share</span> and select{" "}
              <span className="font-medium">Add to Dock</span> for the full app
              experience.
            </p>
          </div>
          <button
            onClick={() => { setDismissed(true); }}
            className="text-[var(--muted-foreground)] hover:text-[var(--foreground)] shrink-0"
            aria-label="Dismiss"
          >
            <CloseIcon className="h-4 w-4" />
          </button>
        </div>
      </div>
    )
  }

  // Non-Safari: Recommend opening in Safari
  return (
    <div className="fixed bottom-4 left-4 right-4 z-50 flex justify-center">
      <div className="flex items-center gap-3 rounded-lg border border-[var(--border)] bg-[var(--card)] p-3 shadow-lg max-w-md">
        <div className="flex flex-col gap-1">
          <p className="text-sm text-[var(--foreground)]">
            Open in <span className="font-medium">Safari</span> to install this
            as an app on your Mac.
          </p>
        </div>
        <button
          onClick={() => { setDismissed(true); }}
          className="text-[var(--muted-foreground)] hover:text-[var(--foreground)] shrink-0"
          aria-label="Dismiss"
        >
          <CloseIcon className="h-4 w-4" />
        </button>
      </div>
    </div>
  )
}
