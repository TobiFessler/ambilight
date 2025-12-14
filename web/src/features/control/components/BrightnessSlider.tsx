import { BrightnessIcon } from "@/components/shared/icons"
import { Slider } from "@/components/ui/slider"
import { Label } from "@/components/ui/label"
import { useSetBrightnessMutation } from "../api/controlApi"

interface BrightnessSliderProps {
  brightness: number
  disabled?: boolean
}

export function BrightnessSlider({
  brightness,
  disabled,
}: BrightnessSliderProps) {
  const [setBrightness, { isLoading }] = useSetBrightnessMutation()

  const handleChange = (value: number[]) => {
    const newValue = value[0]
    if (newValue !== undefined) {
      void setBrightness({ value: newValue })
    }
  }

  const percentage = Math.round(brightness * 100)

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <BrightnessIcon className="h-5 w-5 text-[var(--primary)]" />
          <Label className="text-base">Brightness</Label>
        </div>
        <span className="text-sm text-[var(--muted-foreground)]">
          {percentage}%
        </span>
      </div>
      <Slider
        value={[brightness]}
        onValueChange={handleChange}
        min={0}
        max={2}
        step={0.1}
        disabled={(disabled ?? false) || isLoading}
      />
      <div className="flex justify-between text-xs text-[var(--muted-foreground)] select-none">
        <button
          type="button"
          onClick={() => {
            void setBrightness({ value: 0 })
          }}
          disabled={(disabled ?? false) || isLoading}
          className="transition-colors hover:text-[var(--foreground)] disabled:opacity-50"
        >
          0%
        </button>
        <button
          type="button"
          onClick={() => {
            void setBrightness({ value: 1 })
          }}
          disabled={(disabled ?? false) || isLoading}
          className="transition-colors hover:text-[var(--foreground)] disabled:opacity-50"
        >
          100%
        </button>
        <button
          type="button"
          onClick={() => {
            void setBrightness({ value: 2 })
          }}
          disabled={(disabled ?? false) || isLoading}
          className="transition-colors hover:text-[var(--foreground)] disabled:opacity-50"
        >
          200%
        </button>
      </div>
    </div>
  )
}
