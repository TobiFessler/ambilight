/**
 * Detects if the browser is Safari (macOS or iOS)
 */
export function useIsSafari(): boolean {
  if (typeof window === "undefined") return false

  const ua = navigator.userAgent

  // Safari: contains "Safari" but NOT "Chrome" or "Chromium"
  // Chrome on iOS also reports Safari, so we need to check for Chrome
  const isSafari =
    /Safari/.test(ua) && !/Chrome/.test(ua) && !/Chromium/.test(ua)

  return isSafari
}
