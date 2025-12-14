import {
  RotateCwIcon,
  RotateCcwIcon,
  ArrowUpLeftIcon,
  ArrowUpRightIcon,
  ArrowDownLeftIcon,
  ArrowDownRightIcon,
} from "@/components/shared/icons"
import { Label } from "@/components/ui/label"
import { Input } from "@/components/ui/input"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { StartCorner, Direction } from "../api/types"
import type { LedsConfigRequest } from "../api/types"

interface LedsConfigTabProps {
  config: LedsConfigRequest
  onChange: (updates: Partial<LedsConfigRequest>) => void
}

export function LedsConfigTab({ config, onChange }: LedsConfigTabProps) {
  const handleNumberChange = (
    field: keyof Pick<LedsConfigRequest, "top" | "right" | "bottom" | "left">,
  ) => {
    return (e: React.ChangeEvent<HTMLInputElement>) => {
      const value = parseInt(e.target.value, 10)
      if (!isNaN(value) && value >= 0) {
        onChange({ [field]: value })
      }
    }
  }

  return (
    <div className="flex flex-col gap-6">
      {/* LED Count */}
      <div className="flex flex-col gap-2">
        <Label>LED Count</Label>
        <p className="text-xs text-[var(--muted-foreground)]">
          Number of LEDs on each edge of your screen.
        </p>
        <div className="grid grid-cols-[1fr_auto_1fr] grid-rows-3 gap-2 items-center justify-items-center">
          {/* Top row */}
          <div />
          <Input
            id="leds-top"
            type="number"
            min={0}
            value={config.top}
            onChange={handleNumberChange("top")}
            className="w-20 text-center"
            aria-label="Top LEDs"
          />
          <div />

          {/* Middle row */}
          <Input
            id="leds-left"
            type="number"
            min={0}
            value={config.left}
            onChange={handleNumberChange("left")}
            className="w-20 text-center justify-self-end"
            aria-label="Left LEDs"
          />
          <div className="flex items-center justify-center text-sm text-[var(--muted-foreground)] px-4">
            {config.top + config.right + config.bottom + config.left} LEDs
          </div>
          <Input
            id="leds-right"
            type="number"
            min={0}
            value={config.right}
            onChange={handleNumberChange("right")}
            className="w-20 text-center justify-self-start"
            aria-label="Right LEDs"
          />

          {/* Bottom row */}
          <div />
          <Input
            id="leds-bottom"
            type="number"
            min={0}
            value={config.bottom}
            onChange={handleNumberChange("bottom")}
            className="w-20 text-center"
            aria-label="Bottom LEDs"
          />
          <div />
        </div>
      </div>

      {/* Start Corner */}
      <div className="flex flex-col gap-2">
        <Label>Start Corner</Label>
        <p className="text-xs text-[var(--muted-foreground)]">
          Where the first LED of your strip is physically located.
        </p>
        <ToggleGroup
            type="single"
            variant="outline"
            value={config.start_corner}
            onValueChange={(value) => {
              if (value) {
                onChange({ start_corner: value as StartCorner })
              }
            }}
            className="grid grid-cols-2 gap-0"
          >
            <ToggleGroupItem
              value={StartCorner.TopLeft}
              aria-label="Top Left"
              className="rounded-none rounded-tl-md border-r-0 border-b-0"
            >
              <ArrowUpLeftIcon className="h-4 w-4" />
            </ToggleGroupItem>
            <ToggleGroupItem
              value={StartCorner.TopRight}
              aria-label="Top Right"
              className="rounded-none rounded-tr-md border-b-0"
            >
              <ArrowUpRightIcon className="h-4 w-4" />
            </ToggleGroupItem>
            <ToggleGroupItem
              value={StartCorner.BottomLeft}
              aria-label="Bottom Left"
              className="rounded-none rounded-bl-md border-r-0"
            >
              <ArrowDownLeftIcon className="h-4 w-4" />
            </ToggleGroupItem>
            <ToggleGroupItem
              value={StartCorner.BottomRight}
              aria-label="Bottom Right"
              className="rounded-none rounded-br-md"
            >
              <ArrowDownRightIcon className="h-4 w-4" />
            </ToggleGroupItem>
        </ToggleGroup>
      </div>

      {/* Direction */}
      <div className="flex flex-col gap-2">
        <Label>Direction</Label>
        <p className="text-xs text-[var(--muted-foreground)]">
          Which way the LEDs are wired around the screen.
        </p>
        <ToggleGroup
          type="single"
          variant="outline"
          value={config.direction}
          onValueChange={(value) => {
            if (value) {
              onChange({ direction: value as Direction })
            }
          }}
          className="w-full gap-0"
        >
          <ToggleGroupItem
            value={Direction.Clockwise}
            aria-label="Clockwise"
            className="flex-1 rounded-r-none border-r-0"
          >
            <RotateCwIcon className="mr-2 h-4 w-4" />
            Clockwise
          </ToggleGroupItem>
          <ToggleGroupItem
            value={Direction.CounterClockwise}
            aria-label="Counter-Clockwise"
            className="flex-1 rounded-l-none"
          >
            <RotateCcwIcon className="mr-2 h-4 w-4" />
            Counter-CW
          </ToggleGroupItem>
        </ToggleGroup>
      </div>
    </div>
  )
}
