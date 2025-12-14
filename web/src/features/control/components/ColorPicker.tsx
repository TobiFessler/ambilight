import type { ChangeEvent } from "react"
import { useState, useEffect } from "react"
import { ColorIcon } from "@/components/shared/icons"
import { Label } from "@/components/ui/label"
import { Button } from "@/components/ui/button"
import { useSetSolidColorMutation } from "../api/controlApi"
import { cn } from "@/lib/utils"

interface RGB {
  r: number
  g: number
  b: number
}

interface ColorPickerProps {
  color: RGB
  disabled?: boolean
}

const PRESET_COLORS: RGB[] = [
  { r: 255, g: 0, b: 0 }, // Red
  { r: 255, g: 165, b: 0 }, // Orange
  { r: 255, g: 255, b: 0 }, // Yellow
  { r: 0, g: 255, b: 0 }, // Green
  { r: 0, g: 255, b: 255 }, // Cyan
  { r: 0, g: 0, b: 255 }, // Blue
  { r: 128, g: 0, b: 255 }, // Purple
  { r: 255, g: 0, b: 255 }, // Magenta
  { r: 255, g: 255, b: 255 }, // White
  { r: 255, g: 109, b: 20 }, // Warm White
]

function rgbToHex(rgb: RGB): string {
  return `#${rgb.r.toString(16).padStart(2, "0")}${rgb.g.toString(16).padStart(2, "0")}${rgb.b.toString(16).padStart(2, "0")}`
}

function hexToRgb(hex: string): RGB {
  const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex)
  return result
    ? {
        r: parseInt(result[1] ?? "0", 16),
        g: parseInt(result[2] ?? "0", 16),
        b: parseInt(result[3] ?? "0", 16),
      }
    : { r: 255, g: 255, b: 255 }
}

export function ColorPicker({ color, disabled }: ColorPickerProps) {
  const [setSolidColor, { isLoading }] = useSetSolidColorMutation()
  const [localColor, setLocalColor] = useState<string>(rgbToHex(color))

  useEffect(() => {
    setLocalColor(rgbToHex(color))
  }, [color])

  const handleColorChange = (e: ChangeEvent<HTMLInputElement>) => {
    const newHex = e.target.value
    setLocalColor(newHex)
    const rgb = hexToRgb(newHex)
    void setSolidColor(rgb)
  }

  const handlePresetClick = (preset: RGB) => {
    setLocalColor(rgbToHex(preset))
    void setSolidColor(preset)
  }

  return (
    <div className="space-y-3">
      <div className="flex items-center gap-2">
        <ColorIcon className="h-5 w-5 text-[var(--primary)]" />
        <Label className="text-base">Solid Color</Label>
      </div>

      <div className="flex items-center gap-3">
        <div className="relative">
          <input
            type="color"
            value={localColor}
            onChange={handleColorChange}
            disabled={(disabled ?? false) || isLoading}
            className="h-10 w-16 cursor-pointer rounded-md border border-[var(--border)] bg-transparent"
          />
        </div>
        <span className="text-sm text-[var(--muted-foreground)] uppercase">
          {localColor}
        </span>
      </div>

      <div className="flex flex-wrap gap-2">
        {PRESET_COLORS.map((preset, index) => (
          <Button
            key={index}
            variant="outline"
            size="icon"
            className={cn(
              "h-8 w-8 rounded-full border-2 p-0",
              rgbToHex(preset) === localColor &&
                "ring-offset-background ring-2 ring-white ring-offset-2",
            )}
            style={{ backgroundColor: rgbToHex(preset) }}
            onClick={() => {
              handlePresetClick(preset)
            }}
            disabled={(disabled ?? false) || isLoading}
          />
        ))}
      </div>
    </div>
  )
}
