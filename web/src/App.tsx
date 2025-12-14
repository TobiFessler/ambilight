import { useState } from "react"
import { ControlPanel } from "@/features/control/ControlPanel"
import { ConfigDialog } from "@/features/config/ConfigDialog"
import { PWAHint } from "@/components/PWAHint"

export function App() {
  const [configOpen, setConfigOpen] = useState(false)

  return (
    <main className="flex min-h-screen items-center justify-center p-4">
      <PWAHint />
      <ControlPanel
        onOpenConfig={() => {
          setConfigOpen(true)
        }}
      />
      <ConfigDialog open={configOpen} onOpenChange={setConfigOpen} />
    </main>
  )
}
