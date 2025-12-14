/**
 * Detects if the browser is Safari (macOS or iOS)
 */
export function useIsSafari(): boolean {
  if (typeof window === "undefined") return false

  const ua = navigator.userAgent

  // Safari: contains "Safari" but NOT "Chrome" or "Chromium"
  // Chrome on iOS also reports Safari, so we need to check for Chrome
  return ua.includes('Safari') && !ua.includes('Chrome') && !ua.includes('Chromium')
}
