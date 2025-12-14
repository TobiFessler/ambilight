import { useState, useEffect } from "react"

/**
 * Checks if running in standalone/PWA mode
 */
function checkIsStandalone(): boolean {
  if (typeof window === "undefined") return false

  // Check display-mode: standalone (Chrome, Edge, Firefox, Safari 17+)
  const standaloneMedia = window.matchMedia("(display-mode: standalone)")

  // Check Safari iOS standalone property
  const safariStandalone = (navigator as Navigator & { standalone?: boolean })
    .standalone

  // Check display-mode: fullscreen (some PWAs use this)
  const fullscreenMedia = window.matchMedia("(display-mode: fullscreen)")

  return (
    standaloneMedia.matches || safariStandalone === true || fullscreenMedia.matches
  )
}

/**
 * Detects if the app is running as an installed PWA (standalone mode)
 * or in a regular browser window.
 */
export function useIsPWA(): boolean {
  const [isPWA, setIsPWA] = useState(checkIsStandalone)

  useEffect(() => {
    const standaloneQuery = window.matchMedia("(display-mode: standalone)")
    const fullscreenQuery = window.matchMedia("(display-mode: fullscreen)")

    const handleChange = () => {
      setIsPWA(checkIsStandalone())
    }

    standaloneQuery.addEventListener("change", handleChange)
    fullscreenQuery.addEventListener("change", handleChange)

    return () => {
      standaloneQuery.removeEventListener("change", handleChange)
      fullscreenQuery.removeEventListener("change", handleChange)
    }
  }, [])

  return isPWA
}
