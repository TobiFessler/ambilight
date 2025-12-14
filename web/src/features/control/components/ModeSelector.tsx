import { MonitorIcon, SolidModeIcon } from "@/components/shared/icons"
import { Label } from "@/components/ui/label"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { useSetModeMutation } from "../api/controlApi"

interface ModeSelectorProps {
  mode: string
  disabled?: boolean
}

export function ModeSelector({ mode, disabled }: ModeSelectorProps) {
  const [setMode, { isLoading }] = useSetModeMutation()

  const handleChange = (value: string) => {
    if (value && (value === "ambilight" || value === "solid")) {
      void setMode({ mode: value })
    }
  }

  return (
    <div className="space-y-3">
      <Label className="block text-base">Mode</Label>
      <ToggleGroup
        type="single"
        value={mode}
        onValueChange={handleChange}
        disabled={(disabled ?? false) || isLoading}
        className="justify-start"
      >
        <ToggleGroupItem
          value="ambilight"
          aria-label="Ambilight mode"
          className="flex gap-2 px-4"
        >
          <MonitorIcon className="h-4 w-4" />
          Ambilight
        </ToggleGroupItem>
        <ToggleGroupItem
          value="solid"
          aria-label="Solid color mode"
          className="flex gap-2 px-4"
        >
          <SolidModeIcon className="h-4 w-4" />
          Solid
        </ToggleGroupItem>
      </ToggleGroup>
    </div>
  )
}
