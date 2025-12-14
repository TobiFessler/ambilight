import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { useGetDisplaysQuery } from "../api/configApi"
import type { DisplayConfigRequest } from "../api/types"

interface DisplayConfigTabProps {
  config: DisplayConfigRequest
  onChange: (updates: Partial<DisplayConfigRequest>) => void
}

export function DisplayConfigTab({ config, onChange }: DisplayConfigTabProps) {
  const { data: displays, isLoading } = useGetDisplaysQuery()

  const handleDisplaySelect = (value: string) => {
    if (value === "auto") {
      onChange({
        enabled: false,
        vendor_number: null,
        model_number: null,
        serial_number: null,
      })
    } else {
      const display = displays?.find((d) => d.id.toString() === value)
      if (display) {
        onChange({
          enabled: true,
          vendor_number: display.vendor_number,
          model_number: display.model_number,
          serial_number: display.serial_number,
        })
      }
    }
  }

  // Find currently selected display
  const selectedDisplayId = config.enabled
    ? displays?.find(
        (d) =>
          d.vendor_number === config.vendor_number &&
          d.model_number === config.model_number &&
          d.serial_number === config.serial_number
      )?.id
    : undefined

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between">
        <div className="flex flex-col gap-0.5">
          <Label>Display Monitoring</Label>
          <p className="text-sm text-[var(--muted-foreground)]">
            Pause capture when a specific display disconnects
          </p>
        </div>
        <Switch
          checked={config.enabled}
          onCheckedChange={(checked) => {
            onChange({ enabled: checked })
          }}
        />
      </div>

      {config.enabled && (
        <div className="flex flex-col gap-2">
          <Label>Target Display</Label>
          <Select
            value={selectedDisplayId?.toString() ?? ""}
            onValueChange={handleDisplaySelect}
            disabled={isLoading}
          >
            <SelectTrigger className="py-6 px-4">
              <SelectValue placeholder="Select a display..." />
            </SelectTrigger>
            <SelectContent>
              {displays?.map((display) => (
                <SelectItem key={display.id} value={display.id.toString()}>
                  <div className="flex flex-col">
                    <span>
                      {display.name}
                    </span>
                    <span className="text-xs text-[var(--muted-foreground)]">
                      {display.width}x{display.height}
                    </span>
                  </div>
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          {selectedDisplayId && (
            <p className="text-xs text-[var(--muted-foreground)]">
              Vendor: {config.vendor_number}, Model: {config.model_number},
              Serial: {config.serial_number}
            </p>
          )}
        </div>
      )}

      {!config.enabled && (
        <p className="text-sm text-[var(--muted-foreground)]">
          When disabled, the main display (ID 0) is always used.
        </p>
      )}
    </div>
  )
}
